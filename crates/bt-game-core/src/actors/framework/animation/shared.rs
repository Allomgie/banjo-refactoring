//! The shared animations of `core2/1EE73D0.c` (`animation.md` T6 to T9;
//! F39 to F46): eleven animations that many actors of one kind draw from,
//! each a slot of reference-counted state. The table of the slots is
//! [`BodyState::shared_animations`](super::super::state::BodyState); the
//! table that says what each plays (`D_80124740`, 12 entries of 8 bytes) is
//! ROM content, read through [`SharedAnimationTable`].
//!
//! Step K0-g1 declared the types; the rest step ports the functions:
//! [`configure_shared`] (`func_8010DAE0`), [`acquire_shared`]
//! (`func_8010DC50`), [`release_shared`] (`func_8010DCB4`), [`apply_shared`]
//! (`func_8010DD20`), [`reset_shared_applied`] (`func_8010DEFC`),
//! [`update_shared`] (`func_8010DF3C`) and [`free_shared`] (`func_8010DF98`).
//! `func_80104148` (the slot of an index, in `core2/1EDD9C0.c`) is merged
//! into the indexing of `BodyState::shared_animations` (an index beyond eleven
//! panics: R-4.11).
//!
//! - **\[E\]** The original's table entry packs the animation (14 bits), the
//!   vertex mode (2 bits) and the flags (16 bits) in one word; the port reads
//!   them as the fields of [`SharedAnimationEntry`].
//! - **\[A\]** [`release_shared`] frees the slot's bone matrices without a test,
//!   as the original does; a slot with users and without matrices (only a
//!   failed `new_bone_matrices` in [`acquire_shared`] leaves one) makes the
//!   original read through NULL: a glitch candidate, the port panics with a
//!   message of its own.
//! - **\[A\]** [`apply_shared`] takes the skeleton of the model for the bone
//!   matrices; a model without one makes the original read through NULL, and
//!   the port panics with a message of its own (glitch candidate).
//! - **O8 (alias).** [`apply_shared`] writes the word at +0x28 of the model
//!   asset (the cache's block): the saved word when the slot was not applied
//!   in this frame, 0 when it was. The port writes it through
//!   [`SharedAnimationTable::set_model_skinning_word`], an accessor of the
//!   world over the asset, not a logged call.

use crate::actors::framework::animation::playback::{AnimationEntryFlags, apply_entry_flags};
use crate::actors::framework::animation::pool::{
    acquire_controller, release_controller, with_controller,
};
use crate::actors::framework::array::ActorIndex;
use crate::actors::framework::components::{AnimationId, BoneMatricesId};
use crate::actors::framework::model_draw::{DrawWorld, standard_pre_draw};
use crate::actors::framework::world::{
    ActorWorld, AnimationWorld, AssetRef, EngineWorld, Framework, GfxWorld, ModelRenderWorld,
};
use bt_assets::anim::AnimationSettings;
use bt_assets::model::Section;
use bt_core::math::rng::Rng;
use bt_render::animation::controller::AnimationController;
use bt_render::animation::{AnimationEvaluator, ControllerTiming};
use bt_render::camera::current::MatrixSlot;
use bt_render::model::vertex_instances::InstanceId;

/// The number of shared animations (R-4.11: a fixed table; an index beyond
/// it panics).
pub const SHARED_ANIMATION_COUNT: usize = 11;

/// How a shared animation reaches the vertices (bits 17 and 16 of the table
/// entry's second word; O2: all four values exist in the type).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SharedVertexMode {
    /// 0: the animation poses no vertices.
    None,
    /// 1: the animation uses its own vertex instance.
    OwnInstance,
    /// 2: the animation shares the bone matrices.
    SharedMatrices,
    /// 3: no table entry has it; neither branch runs.
    Unused,
}

/// An entry of the table of shared animations (`D_80124740`, 8 bytes; ROM
/// content, loaded at run time).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SharedAnimationEntry {
    /// The animation's duration.
    pub duration: f32,
    /// The animation asset (14 bits).
    pub animation: u16,
    /// How the animation reaches the vertices.
    pub vertex_mode: SharedVertexMode,
    /// The entry's flags, as the animation table's
    /// ([`AnimationEntryFlags`]).
    pub flags: AnimationEntryFlags,
}

/// A shared animation (0x14 bytes; `D_80136D88`, eleven of them).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SharedAnimationSlot {
    /// The bone matrices (+0x00).
    pub matrices: Option<BoneMatricesId>,
    /// The animation's controller (+0x02).
    pub controller: Option<AnimationId>,
    /// The number of actors that use the animation (+0x04).
    pub users: u8,
    /// Whether the animation was applied this frame (+0x05; O1: only 0
    /// and 1 are stored, and the value is only tested).
    pub applied: bool,
    /// Which buffer of the instance is drawn (+0x06); nothing in the unit
    /// writes it.
    pub instance_buffer: u8,
    /// The vertex instance (+0x08).
    pub instance: Option<InstanceId>,
    /// The model's skinning word saved while the instance is used (+0x0C).
    pub saved_skinning: u32,
    /// The skin matrices (+0x10).
    pub skin_matrices: Option<MatrixSlot>,
}

/// Which shared animation: 0 to 10.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SharedAnimation(pub u8);

/// The table of shared animations and the model assets' skinning word: ROM
/// content and the asset cache's blocks, reached through the world. Owner:
/// this unit (`animation.md` §5.3, "`SharedAnimationTable`").
pub trait SharedAnimationTable {
    /// The entry of the table `D_80124740` for a shared animation (ROM
    /// content, loaded by `bt_game`).
    fn shared_animation_entry(&self, animation: SharedAnimation) -> SharedAnimationEntry;

    /// The word at +0x28 of a model asset (the section the skinning reads).
    fn model_skinning_word(&self, model: AssetRef) -> u32;

    /// Writes the word at +0x28 of a model asset (O8: the shared animation
    /// clears it in the asset while its instance is drawn, and puts the saved
    /// word back). An accessor, not a logged call.
    fn set_model_skinning_word(&mut self, model: AssetRef, word: u32);
}

/// The slot of a shared animation.
///
/// # Panics
///
/// If the index lies beyond the eleven slots (the original indexes past its
/// table).
fn slot_index(animation: SharedAnimation) -> usize {
    let index = usize::from(animation.0);
    assert!(
        index < SHARED_ANIMATION_COUNT,
        "shared animation {index} lies beyond the {SHARED_ANIMATION_COUNT} slots"
    );
    index
}

/// Sets a shared animation's controller up from its table entry: the
/// controller is reset (with the animation settings), gets the entry's
/// animation and duration, the playback set-up of the entry's flags
/// (`apply_entry_flags`; the flags 0x20 and 0x200 are not used here) and is
/// started.
#[doc(alias = "func_8010DAE0")]
pub fn configure_shared<E: AnimationEvaluator>(
    controller: &mut AnimationController<E>,
    entry: &SharedAnimationEntry,
    settings: &AnimationSettings,
    rng: &mut Rng,
) {
    controller.reset(settings);
    controller.set_animation_index(entry.animation as i16);
    controller.set_duration(entry.duration);
    apply_entry_flags(controller, entry.flags, rng);
    controller.start();
}

/// Takes a use of a shared animation. The first use makes the controller
/// (configured from the table, [`configure_shared`]) and the block of bone
/// matrices; the count is a byte and wraps at 256 as the original's.
///
/// # Panics
///
/// If the index lies beyond the eleven slots, or the pool does not exist
/// ([`ActorAnimations::acquire`](super::pool::ActorAnimations::acquire)).
#[doc(alias = "func_8010DC50")]
pub fn acquire_shared<W>(world: &mut W, animation: SharedAnimation)
where
    W: AnimationWorld + EngineWorld + ModelRenderWorld + SharedAnimationTable,
{
    let index = slot_index(animation);
    if world.framework().body.shared_animations[index].users == 0 {
        let id = acquire_controller(world);
        world.framework_mut().body.shared_animations[index].controller = Some(id);
        let entry = world.shared_animation_entry(animation);
        let settings = *world.animation_settings();
        with_controller(world, id, |controller, _, world| {
            configure_shared(controller, &entry, &settings, world.rng_mut());
        });
        let matrices = world.new_bone_matrices();
        world.framework_mut().body.shared_animations[index].matrices = matrices;
    }
    let slot = &mut world.framework_mut().body.shared_animations[index];
    slot.users = slot.users.wrapping_add(1);
}

/// Gives a use of a shared animation back. With none left the controller is
/// released, the bone matrices are freed and the vertex instance, if there is
/// one, is released. A slot with no users is left as it is (no underflow).
///
/// # Panics
///
/// If the index lies beyond the eleven slots, if the last user leaves a slot
/// that has no bone matrices (the original frees through NULL: glitch
/// candidate, "release_shared: the slot has no bone matrices"), and as
/// [`release_controller`].
#[doc(alias = "func_8010DCB4")]
pub fn release_shared<W>(world: &mut W, animation: SharedAnimation)
where
    W: AnimationWorld + EngineWorld + ModelRenderWorld,
{
    let index = slot_index(animation);
    let slot = &mut world.framework_mut().body.shared_animations[index];
    if slot.users == 0 {
        return;
    }
    slot.users -= 1;
    if slot.users != 0 {
        return;
    }
    let controller = slot.controller.take();
    release_controller(world, controller);
    let matrices = world.framework().body.shared_animations[index]
        .matrices
        .expect("release_shared: the slot has no bone matrices");
    world.free_bone_matrices(matrices);
    let slot = &mut world.framework_mut().body.shared_animations[index];
    slot.matrices = None;
    if let Some(instance) = slot.instance.take() {
        world.release_vertex_instance(instance);
    }
}

/// Poses the actor's model by a shared animation before the actor is drawn:
/// the standard pre-draw runs first; then, for an actor that animates, the
/// animation's controller evaluates and builds the bone matrices (once per
/// frame: the first actor to apply it), the matrices become the draw's, and
/// the vertex mode of the animation's table entry decides how the vertices
/// follow: [`SharedVertexMode::OwnInstance`] draws from the animation's own
/// vertex instance (made on first use, from `model` and the marker's model
/// and animation ids), with the model's skinning word cleared for the
/// instance in a frame in which the animation was applied already;
/// [`SharedVertexMode::SharedMatrices`] hands the draw the skin matrices (the
/// bone matrices copied to the frame's matrix pool in the frame's first
/// application). The animation is marked as applied. A shared animation
/// without a controller or without bone matrices poses nothing.
///
/// # Panics
///
/// If the index lies beyond the eleven slots; if the animation's controller
/// handle lies beyond the pool ([`ActorAnimations::get`](super::pool::ActorAnimations::get));
/// if the actor has no marker (the
/// original reads through NULL); if the model has no skeleton where the bone
/// matrices are built ("apply_shared: the model has no skeleton", glitch
/// candidate); and as [`standard_pre_draw`].
#[doc(alias = "func_8010DD20")]
pub fn apply_shared<W>(
    world: &mut W,
    actor: ActorIndex,
    animation: SharedAnimation,
    model: AssetRef,
) where
    W: DrawWorld + GfxWorld + SharedAnimationTable,
{
    let index = slot_index(animation);
    standard_pre_draw(world, actor);
    if !world.actors().get(actor).behaviour.animates() {
        return;
    }
    let slot = world.framework().body.shared_animations[index];
    let entry = world.shared_animation_entry(animation);
    let has_controller = world.animations().get(slot.controller).is_some();
    if let (Some(id), Some(matrices), true) = (slot.controller, slot.matrices, has_controller) {
        if !slot.applied {
            with_controller(world, id, |controller, cache, world| {
                controller.evaluate(cache, world);
                let skeleton = world
                    .model_section(model, Section::Skeleton)
                    .expect("apply_shared: the model has no skeleton");
                controller.animation().build_bone_matrices_with_overrides(
                    matrices.0.get() as i16,
                    skeleton,
                    cache,
                    world,
                );
            });
            if entry.vertex_mode == SharedVertexMode::SharedMatrices {
                let cursor = world.matrix_cursor();
                world.framework_mut().body.shared_animations[index].skin_matrices =
                    Some(MatrixSlot(cursor.0.wrapping_add(SKIN_MATRICES_OFFSET)));
                world.copy_bone_matrices_to_pool(matrices);
            }
        }
        world.set_bone_matrices(Some(matrices));
        draw_shared_vertices(world, actor, index, entry.vertex_mode, model);
    }
    world.framework_mut().body.shared_animations[index].applied = true;
}

/// The offset of the skin matrices from the frame's matrix cursor: the first
/// matrix the copy writes is the model's own, the skin matrices follow it.
const SKIN_MATRICES_OFFSET: u32 = 0x40;

/// The vertex mode's part of [`apply_shared`]: the own instance's buffer for
/// the vertex block, or the skin matrices for the draw.
fn draw_shared_vertices<W>(
    world: &mut W,
    actor: ActorIndex,
    index: usize,
    mode: SharedVertexMode,
    model: AssetRef,
) where
    W: DrawWorld + SharedAnimationTable,
{
    match mode {
        SharedVertexMode::OwnInstance => {
            if world.framework().body.shared_animations[index]
                .instance
                .is_none()
            {
                let marker = world
                    .actors()
                    .get(actor)
                    .marker
                    .expect("apply_shared: the actor has no marker");
                let (model_id, animation_id) = {
                    let marker = world.markers().get(marker);
                    (marker.model, marker.animation)
                };
                let instance = world.create_vertex_instance(
                    Some(model),
                    model_id,
                    2,
                    false,
                    animation_id,
                    None,
                );
                let saved = world.model_skinning_word(model);
                let slot = &mut world.framework_mut().body.shared_animations[index];
                slot.instance = instance;
                slot.saved_skinning = saved;
            }
            let slot = world.framework().body.shared_animations[index];
            let buffer = world.instance_buffer(slot.instance, u32::from(slot.instance_buffer));
            world.set_vertex_block(buffer);
            let word = if slot.applied { 0 } else { slot.saved_skinning };
            world.set_model_skinning_word(model, word);
        }
        SharedVertexMode::SharedMatrices => {
            let matrices = world.framework().body.shared_animations[index].skin_matrices;
            world.set_skin_matrices(matrices);
        }
        SharedVertexMode::None | SharedVertexMode::Unused => {}
    }
}

/// Clears the applied mark of every shared animation (the start of a frame).
#[doc(alias = "func_8010DEFC")]
pub fn reset_shared_applied(framework: &mut Framework) {
    for slot in &mut framework.body.shared_animations {
        slot.applied = false;
    }
}

/// Updates the controller of every shared animation that has one, slots 0 to
/// 10 in order ([`AnimationController::update`]).
///
/// # Panics
///
/// If a slot's controller has no controller in its slot of the pool
/// ([`with_controller`]).
#[doc(alias = "func_8010DF3C")]
pub fn update_shared<W>(world: &mut W)
where
    W: AnimationWorld + EngineWorld + ControllerTiming,
{
    for index in 0..SHARED_ANIMATION_COUNT {
        if let Some(id) = world.framework().body.shared_animations[index].controller {
            with_controller(world, id, |controller, _, timing| controller.update(timing));
        }
    }
}

/// Resets every shared animation: a slot with users, a controller or an
/// instance loses all three (the controller and the instance are not
/// released: the pool and the instances are freed as a whole), and a block of
/// bone matrices is freed. Slots 0 to 10 in order.
#[doc(alias = "func_8010DF98")]
pub fn free_shared<W: ActorWorld + ModelRenderWorld>(world: &mut W) {
    for index in 0..SHARED_ANIMATION_COUNT {
        let slot = &mut world.framework_mut().body.shared_animations[index];
        if slot.users != 0 || slot.controller.is_some() || slot.instance.is_some() {
            slot.users = 0;
            slot.controller = None;
            slot.instance = None;
        }
        if let Some(matrices) = slot.matrices.take() {
            world.free_bone_matrices(matrices);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_applied_marks_of_all_eleven_slots_are_cleared() {
        let mut framework = Framework::default();
        for slot in &mut framework.body.shared_animations {
            slot.applied = true;
            slot.users = 3;
        }
        reset_shared_applied(&mut framework);
        assert!(
            framework
                .body
                .shared_animations
                .iter()
                .all(|slot| !slot.applied && slot.users == 3)
        );
    }

    #[test]
    fn the_slot_of_the_eleventh_animation_is_the_last() {
        assert_eq!(slot_index(SharedAnimation(0)), 0);
        assert_eq!(slot_index(SharedAnimation(10)), 10);
    }

    #[test]
    #[should_panic(expected = "shared animation 11 lies beyond the 11 slots")]
    fn the_twelfth_animation_is_beyond_the_slots() {
        slot_index(SharedAnimation(11));
    }
}
