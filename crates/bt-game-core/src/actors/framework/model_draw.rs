//! The draw of an actor's model (`core2/1EDAEA0.c`): the standard pre-draw,
//! the draw with a hook, the draw offset, the draw modes and the eye blink's
//! draw. Wave 4a, group 1 (`model_draw.md`, §6, which names the file
//! `draw.rs`; group 3's [`draw`](super::draw) holds the kind's draw hook and
//! the actors' entry into the draw, so this file has another name).
//!
//! Step K1 ports `func_801015D0` ([`standard_pre_draw`]) and declares the bound
//! bundle [`DrawWorld`] (T2 of the plan; without `DialogWorld`, which only
//! the expression's update, not this unit's draw, reaches).
//!
//! Step K0-g1 ports `func_80101918` ([`draw_offset`]), `func_80101934`
//! ([`run_draw_mode`]) and, with it, the two hooks of the draw-mode table
//! `D_801243E8` that it calls, `func_80101A50` ([`blink_eyes`]) and
//! `func_80101BA0` ([`shut_eyes`]). The plan leaves the two hooks to the
//! unit's rest, but the original reaches them only through the table (data,
//! not a call in `func_80101934`), so the dependency scan did not see them
//! and `run_draw_mode` cannot be compared without them (see the report's
//! deviations). The accessors of the route block (`func_801015B0`,
//! `func_801015BC`) are merged into
//! [`KitState::routes`](super::state::KitState).
//!
//! The rest of the unit (step R-model-draw) ports `func_801017D0`
//! ([`pre_draw_by_message`]), `func_80101808` ([`draw_with_hook`]),
//! `func_80101870` ([`set_standard_draw`]), `func_801018A4`
//! ([`draw_with_message_setup`]), `func_801018D8` ([`draw_offset_of`]) and
//! `func_80101970` ([`set_draw_distance_of`], a K&R definition with an
//! implicit `int` result that nothing reads). `func_801015C8` (the empty
//! defragmentation hook, which only the pass over the pools of
//! `core2/1E80A70.c` calls) is dropped with the pass (D-20, as
//! `func_800FFE08`); no Rust item stands for it.
//!
//! - **\[E\]** The hooks of the model draw (`func_801015D0`, `func_801017D0`)
//!   return an `int` in the original (the pre-draw message's result or the
//!   value of the last call); the renderer's hook slot is an
//!   [`ActorHook`], which returns nothing, and no
//!   caller of the original reads the value, so the port drops it.
//! - **\[E\]** `func_80101970` tests whether the marker lies outside the cube
//!   grid with the original's word at marker +0x10 (`& 1`): that is bit 0 of
//!   the marker's stamp (+0x12, [`MarkerStamp::outside_cubes`](super::markers::MarkerStamp::outside_cubes)); the port
//!   reads it through the stamp.
//! - **\[E\]** The draw functions need the map's option test
//!   (`ManagerWorld::map_has`, the original's section flag `func_800EA068`),
//!   which [`DrawWorld`] does not include: [`set_draw_distance_of`],
//!   [`set_standard_draw`] and [`draw_with_message_setup`] add the bound
//!   `ManagerWorld` (a deviation from the plan, T2).
//!
//! - **\[E\]** The draw-mode table `D_801243E8` of the original has six
//!   entries, `{ none, blink, eyes shut, none, none, none }`, and the draw mode
//!   is four bits of the behaviour word; the call is made for every mode
//!   except 0. The port's [`DrawMode`] has the three modes with a hook; any
//!   other mode panics with a message.
//! - **\[G\]** Draw modes 3 to 5 call a NULL entry and 6 to 15 an entry
//!   behind the table (whatever data lies there); no actor of the game has such
//!   a mode (the setter, group 3's `func_8010A85C`, is called with the
//!   constants of the kinds). Latent; the port panics (DEVIATIONS §1).

use super::animation::pool::with_controller;
use super::array::ActorIndex;
use super::expression::{ExpressionWorld, apply_look_at, morph::apply_morph};
use super::kind::{ActorHook, actor_info};
use super::kit::skeleton::point_buffer_of;
use super::messages::{Message, send_message};
use super::metrics::prepare_model_override;
use super::model::{model_of, set_model_hold};
use super::resources::ResourceWorld;
use super::vertices::vertices_for;
use super::world::{
    ActorWorld, EngineWorld, Framework, ManagerWorld, ModelRenderWorld, ModelSectionRef,
    SceneWorld, SpatialWorld,
};
use crate::world::manager::MapOptions;
use bt_assets::model::Section;
use bt_render::animation::PosedModelDrawing;
use bt_render::gfx::display_list::DisplayList;

/// The eye blink's state 0: waiting for the next blink (presentation bits 13
/// and 12).
const BLINK_WAITING: u32 = 0;
/// The eye blink's state 1: closing (the step counts up to 3).
const BLINK_CLOSING: u32 = 1;
/// The eye blink's state 2: opening (the step counts down to 0).
const BLINK_OPENING: u32 = 2;
/// The step at which a closing blink turns to opening.
const BLINK_LAST_STEP: u32 = 3;
/// The random number under which a waiting blink starts.
const BLINK_CHANCE: f32 = 0.03;
/// The map option under which the draw distance is fixed (the original's
/// section flag 0x200).
const FIXED_DRAW_DISTANCE_OPTION: MapOptions = MapOptions(0x200);
/// The draw distance of a map with [`FIXED_DRAW_DISTANCE_OPTION`].
const FIXED_DRAW_DISTANCE: f32 = 29999.0;

/// The hook of an actor's draw mode (behaviour bits 3 to 0, O2: the field is
/// four raw bits that group 3 sets; the mode is derived at the point of use).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DrawMode {
    /// 0: no hook.
    Plain,
    /// 1: the eyes blink ([`blink_eyes`]).
    Blinking,
    /// 2: the eyes are shut ([`shut_eyes`]).
    EyesShut,
    /// 3 to 15: no hook (a NULL or a stray entry of the original's table).
    Invalid(u32),
}

impl DrawMode {
    /// The mode of the four bits of the behaviour word.
    pub fn of(bits: u32) -> DrawMode {
        match bits & 0xF {
            0 => DrawMode::Plain,
            1 => DrawMode::Blinking,
            2 => DrawMode::EyesShut,
            other => DrawMode::Invalid(other),
        }
    }
}

/// The draw offset of an actor that has one: [`draw_offset`] for the actor's
/// scale; `None` (the original returns NULL) for an actor without the flag
/// (components bit 16), which leaves the draw offset alone.
#[doc(alias = "func_801018D8")]
pub fn draw_offset_of(framework: &mut Framework, actor: ActorIndex) -> Option<[f32; 2]> {
    let this = framework.actors.get(actor);
    if !this.components.has_draw_offset() {
        return None;
    }
    let scale = this.scale;
    Some(draw_offset(framework, scale))
}

/// The draw offset: sets its second number to -4 over the scale and returns
/// both numbers (the first is the offset the world loaded, 0 in the game's
/// data).
///
/// A scale of 0 gives infinity, as the original's float division does.
#[doc(alias = "func_80101918")]
pub fn draw_offset(framework: &mut Framework, scale: f32) -> [f32; 2] {
    framework.body.draw_offset[1] = -4.0 / scale;
    framework.body.draw_offset
}

/// Runs the hook of the actor's draw mode: nothing for a plain actor, the
/// eye blink or the shut eyes.
///
/// # Panics
///
/// For a draw mode of 3 to 15 ("draw mode N has no hook"): the original
/// calls a NULL entry of its table or an entry behind it.
#[doc(alias = "func_80101934")]
pub fn run_draw_mode<W>(world: &mut W, actor: ActorIndex)
where
    W: ActorWorld + EngineWorld + ModelRenderWorld,
{
    match DrawMode::of(world.actors().get(actor).behaviour.draw_mode()) {
        DrawMode::Plain => {}
        DrawMode::Blinking => blink_eyes(world, actor),
        DrawMode::EyesShut => shut_eyes(world),
        DrawMode::Invalid(mode) => no_hook(mode),
    }
}

/// The stop of a draw mode without a hook.
fn no_hook(mode: u32) -> ! {
    panic!(
        "run_draw_mode: draw mode {mode} has no hook (the original calls an empty or stray entry of its table)"
    )
}

/// The eye blink's state machine of the actor's draw, then the two eye parts
/// are set to the frame of the step. The state changes only for an actor that
/// was not drawn in this frame: waiting starts a blink when the next random
/// number is below 0.03, closing counts the step up to 3 and turns to opening,
/// opening counts it down (three bits) and turns to waiting at 0.
#[doc(alias = "func_80101A50")]
pub fn blink_eyes<W>(world: &mut W, actor: ActorIndex)
where
    W: ActorWorld + EngineWorld + ModelRenderWorld,
{
    let this = world.actors().get(actor);
    let mut presentation = this.presentation;
    if !this.activity.drawn_this_frame() {
        match presentation.blink_state() {
            BLINK_WAITING => {
                if world.rng_mut().next_unit() < BLINK_CHANCE {
                    presentation.set_blink_state(BLINK_CLOSING);
                }
            }
            BLINK_CLOSING => {
                if presentation.blink_step() == BLINK_LAST_STEP {
                    presentation.set_blink_state(BLINK_OPENING);
                } else {
                    presentation.set_blink_step(presentation.blink_step() + 1);
                }
            }
            BLINK_OPENING => {
                presentation.set_blink_step(presentation.blink_step().wrapping_sub(1));
                if presentation.blink_step() == 0 {
                    presentation.set_blink_state(BLINK_WAITING);
                }
            }
            _ => {}
        }
        world.actors_mut().get_mut(actor).presentation = presentation;
    }
    let frame = presentation.blink_step() as i32 + 1;
    world.set_part_selector(1, frame);
    world.set_part_selector(2, frame);
}

/// Sets both eye parts to the shut frame (4).
#[doc(alias = "func_80101BA0")]
pub fn shut_eyes<W: ModelRenderWorld>(world: &mut W) {
    world.set_part_selector(1, 4);
    world.set_part_selector(2, 4);
}

/// What the draw of an actor can reach: the resources, the skeleton's
/// matrices, the world's volumes and the expression's tables.
pub trait DrawWorld:
    ResourceWorld
    + PosedModelDrawing<Skeleton = ModelSectionRef>
    + SpatialWorld
    + SceneWorld
    + ExpressionWorld
{
}

impl<W> DrawWorld for W where
    W: ResourceWorld
        + PosedModelDrawing<Skeleton = ModelSectionRef>
        + SpatialWorld
        + SceneWorld
        + ExpressionWorld
{
}

/// The standard pre-draw hook of the model draw: loads the actor's model,
/// holds it, poses it and hands the actor's state to the renderer, in this
/// order: the animation controller evaluates (unless the actor was drawn in this
/// frame) and its current pose becomes the bone matrices' variant; the
/// expression's look-at ([`apply_look_at`]); with bone matrices, the kind's
/// pose message ([`Message::POSE`]) and the matrices built from the pose
/// (unless drawn already) or resized to the skeleton, and the expression's morph
/// ([`apply_morph`]); the alpha, the render mode, the point buffer, the vertex
/// block (for an instance with one or two buffers), the actor's lighting, the
/// draw mode ([`run_draw_mode`]), and the model's texture slot; the hold on the
/// model is released and the actor is marked as drawn in this frame.
///
/// # Panics
///
/// If the actor has no marker, a kind or a model (the original reads
/// through NULL), if its controller's slot holds no controller, and as
/// [`run_draw_mode`].
#[doc(alias = "func_801015D0")]
pub fn standard_pre_draw<W: DrawWorld>(world: &mut W, actor: ActorIndex) {
    let marker = world
        .actors()
        .get(actor)
        .marker
        .expect("the actor has a marker");
    let model = model_of(world, marker);
    set_model_hold(world, actor, true);
    if let Some(id) = world.actors().get(actor).animation {
        let drawn = world.actors().get(actor).activity.drawn_this_frame();
        with_controller(world, id, |controller, cache, world| {
            if !drawn {
                controller.evaluate(cache, world);
            }
            let pose = controller.current_pose(cache, world);
            world.set_bone_matrix_variant(pose);
        });
    }
    let has_expression = world.actors_mut().get_mut(actor).expression().is_some();
    if has_expression {
        apply_look_at(world, actor);
    }
    if let Some(matrices) = world.markers().get(marker).bone_matrices {
        let controller = world.actors().get(actor).animation;
        let skeleton = world.model_section(
            model.expect("pre-draw: an actor with bone matrices has a model"),
            Section::Skeleton,
        );
        send_message(
            world,
            actor,
            Message::POSE,
            model.map_or(0, |asset| asset.0 as i32),
        );
        match (controller, skeleton) {
            (Some(id), Some(skeleton)) => {
                if !world.actors().get(actor).activity.drawn_this_frame() {
                    with_controller(world, id, |controller, cache, world| {
                        controller.animation().build_bone_matrices_with_overrides(
                            matrices.0.get() as i16,
                            skeleton,
                            cache,
                            world,
                        );
                    });
                }
                world.set_bone_matrices(Some(matrices));
            }
            (None, Some(skeleton)) => world.resize_bone_matrices(matrices, skeleton),
            _ => {}
        }
    }
    if has_expression {
        apply_morph(world, actor);
    }
    let this = world.actors().get(actor);
    let (alpha, render_mode, territory) =
        (this.alpha, this.presentation.render_mode(), this.territory);
    world.set_env_alpha(i32::from(alpha));
    world.set_render_mode(render_mode);
    let points = point_buffer_of(world, actor);
    world.set_point_buffer(points);
    if territory.alternates() || territory.has_single_buffer() {
        let vertices = vertices_for(world, actor, model);
        world.set_vertex_block(vertices);
    }
    world.light_actor(actor, model);
    run_draw_mode(world, actor);
    let model_id = world.markers().get(marker).model;
    let slot = world.texture_slot_of(model_id);
    if slot != 0 {
        world.set_anim_texture_slot(slot);
    }
    set_model_hold(world, actor, false);
    world
        .actors_mut()
        .get_mut(actor)
        .activity
        .set_drawn_this_frame(true);
}

/// Asks the actor's kind to prepare its draw: loads the model
/// ([`model_of`], which acquires the actor's resources) and sends
/// [`Message::PRE_DRAW`] with the model asset (0 without one). Used as the
/// pre-draw hook of kinds that do their own set-up ([`draw_with_message_setup`]).
///
/// # Panics
///
/// If the actor has no marker or no kind, and as [`model_of`].
#[doc(alias = "func_801017D0")]
pub fn pre_draw_by_message<W: ResourceWorld>(world: &mut W, actor: ActorIndex) {
    let marker = world
        .actors()
        .get(actor)
        .marker
        .expect("the actor has a marker");
    let model = model_of(world, marker);
    send_message(
        world,
        actor,
        Message::PRE_DRAW,
        model.map_or(0, |asset| asset.0 as i32),
    );
}

/// Draws the actor's model with `hook` as the pre-draw hook of the draw:
/// registers the hook with the actor, takes the rotation the actor is drawn
/// with ([`Actor::drawn_rotation`](super::array::Actor::drawn_rotation)) and
/// the draw offset ([`draw_offset_of`]), overrides the model and its radii
/// ([`prepare_model_override`]) and draws at the actor's position and scale,
/// with no model of its own (the override names it).
///
/// # Panics
///
/// If the actor has no marker, and as [`prepare_model_override`].
#[doc(alias = "func_80101808")]
pub fn draw_with_hook<W: DrawWorld>(
    world: &mut W,
    actor: ActorIndex,
    list: &mut DisplayList,
    hook: ActorHook<W>,
) {
    world.set_pre_draw_hook(hook, actor);
    let rotation = world.actors().get(actor).drawn_rotation();
    let offset = draw_offset_of(world.framework_mut(), actor);
    let marker = world
        .actors()
        .get(actor)
        .marker
        .expect("the actor has a marker");
    prepare_model_override(world, marker);
    let this = world.actors().get(actor);
    let (position, scale) = (this.position, this.scale);
    world.draw_model(list, Some(&position), Some(&rotation), scale, offset, None);
}

/// The standard draw of an actor: sets the draw distance
/// ([`set_draw_distance_of`]) and draws with [`standard_pre_draw`] as the
/// hook ([`draw_with_hook`]). The original's second parameter is unused.
///
/// # Panics
///
/// As [`set_draw_distance_of`] and [`draw_with_hook`].
#[doc(alias = "func_80101870")]
pub fn set_standard_draw<W: DrawWorld + ManagerWorld>(
    world: &mut W,
    actor: ActorIndex,
    list: &mut DisplayList,
) {
    set_draw_distance_of(world, actor);
    draw_with_hook(world, actor, list, standard_pre_draw::<W>);
}

/// The draw of an actor whose kind sets itself up by message: sets the draw
/// distance ([`set_draw_distance_of`]) and draws with [`pre_draw_by_message`]
/// as the hook ([`draw_with_hook`]). The original's second parameter is
/// unused.
///
/// # Panics
///
/// As [`set_draw_distance_of`] and [`draw_with_hook`].
#[doc(alias = "func_801018A4")]
pub fn draw_with_message_setup<W: DrawWorld + ManagerWorld>(
    world: &mut W,
    actor: ActorIndex,
    list: &mut DisplayList,
) {
    set_draw_distance_of(world, actor);
    draw_with_hook(world, actor, list, pre_draw_by_message::<W>);
}

/// Hands the model renderer the draw distance and the frustum test of the
/// actor: the distance fade (territory bit 20); the kind's draw distance, or,
/// for a kind without one, for a marker inside the cube grid, 29999 on a map
/// with the fixed-distance option and the map's far distance otherwise (a
/// marker outside the grid sets none); then, for an actor that skips the
/// frustum test (components bit 30), the test turned off.
///
/// # Panics
///
/// If the actor has no kind, and, for a kind without a draw distance, if it
/// has no marker.
#[doc(alias = "func_80101970")]
pub fn set_draw_distance_of<W: DrawWorld + ManagerWorld>(world: &mut W, actor: ActorIndex) {
    let fades = world.actors().get(actor).territory.fades_with_distance();
    world.set_distance_fade(fades);
    let draw_distance = actor_info(world, actor).draw_distance;
    if draw_distance != 0 {
        world.set_draw_distance(f32::from(draw_distance));
    } else {
        let marker = world
            .actors()
            .get(actor)
            .marker
            .expect("the actor has a marker");
        if !world.markers().get(marker).stamp.outside_cubes() {
            let distance = if world.map_has(FIXED_DRAW_DISTANCE_OPTION) {
                FIXED_DRAW_DISTANCE
            } else {
                world.far_distance() as f32
            };
            world.set_draw_distance(distance);
        }
    }
    if world.actors().get(actor).components.skips_frustum_test() {
        world.set_frustum_test(false);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_draw_mode_is_four_bits() {
        assert_eq!(DrawMode::of(0), DrawMode::Plain);
        assert_eq!(DrawMode::of(1), DrawMode::Blinking);
        assert_eq!(DrawMode::of(2), DrawMode::EyesShut);
        assert_eq!(DrawMode::of(3), DrawMode::Invalid(3));
        assert_eq!(DrawMode::of(0x1F), DrawMode::Invalid(15));
        assert_eq!(DrawMode::of(0x10), DrawMode::Plain);
    }

    #[test]
    #[should_panic(expected = "run_draw_mode: draw mode 7 has no hook")]
    fn a_draw_mode_without_a_hook_stops_with_its_number() {
        no_hook(7);
    }

    #[test]
    fn the_blink_steps_are_the_states_of_the_draw() {
        assert_eq!(
            (BLINK_WAITING, BLINK_CLOSING, BLINK_OPENING, BLINK_LAST_STEP),
            (0, 1, 2, 3)
        );
        assert_eq!(BLINK_CHANCE, 0.03);
    }

    #[test]
    fn an_actor_without_the_flag_has_no_draw_offset() {
        use super::super::array::Actor;
        let mut framework = Framework {
            actors: super::super::array::Actors::from_actors(vec![Actor::default()]),
            ..Framework::default()
        };
        framework.body.draw_offset = [1.5, 9.0];
        assert_eq!(draw_offset_of(&mut framework, ActorIndex(0)), None);
        assert_eq!(framework.body.draw_offset, [1.5, 9.0]);
        let actor = framework.actors.get_mut(ActorIndex(0));
        actor.components.set_has_draw_offset(true);
        actor.scale = 4.0;
        assert_eq!(
            draw_offset_of(&mut framework, ActorIndex(0)),
            Some([1.5, -1.0])
        );
        assert_eq!(framework.body.draw_offset, [1.5, -1.0]);
    }

    #[test]
    fn the_draw_offset_keeps_its_first_number_and_scales_the_second() {
        let mut framework = Framework::default();
        framework.body.draw_offset = [1.5, 9.0];
        assert_eq!(draw_offset(&mut framework, 2.0), [1.5, -2.0]);
        assert_eq!(framework.body.draw_offset, [1.5, -2.0]);
        assert_eq!(draw_offset(&mut framework, 0.0)[1], f32::NEG_INFINITY);
    }
}
