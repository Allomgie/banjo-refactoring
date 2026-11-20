//! The shadow kind (`overlays/ch/bad/shad.c`): wave 4a, group 1
//! (`presentation.md`). The kind lives in the framework, generic over the
//! world, and `bt_game` registers its [`info`]. Step K0-g1 ports
//! `func_8080082C_chbadshad` ([`remove`]); step K1 ports `func_8080078C`
//! ([`settles_this_frame`]), `func_8080086C` ([`cast_to_floor`]),
//! `func_8080028C` ([`settle_on_floor`]), `chbadshad_entrypoint_1`
//! ([`place_shadow`]), `chbadshad_entrypoint_4` ([`spawn_deferred`], with
//! [`spawn`]) and `func_80800664` ([`refresh`]); the rest of the plan's part
//! `sound_shadow` ports the kind's descriptor and hooks
//! (`chbadshad_entrypoint_0`: [`info`]; `func_8080000C`: [`first_update`];
//! `func_80800090`: [`update`]; `func_808000E0`: [`draw`]) and the two
//! placement entries that take a bone (`chbadshad_entrypoint_2`:
//! [`place_shadow_at_bone`]; `_3`: [`place_shadow_by_state`]).
//!
//! - **\[E\]** The shadow's own state is three words of its actor's local block
//!   (`local` +0: the frame it was last placed in; +4: the flags of the floor it
//!   stands on; +0xC: its height above the floor), read and stored through
//!   private views (Q-g1-1).
//! - **\[A\]** The deferred spawn carries the owner's marker as a word (its slot
//!   plus one, [`marker_word`]), the scale and the position as the bit patterns
//!   of floats ([`float_word`]).
//! - **\[E\]** The descriptor ([`info`]) holds the kind's hooks; its data (the
//!   ids, the model, the flags, the generic spawn hook `func_80107C2C` of
//!   group 2) is initialised data of the overlay and the registry's, hence
//!   ROM content that `bt_game`'s registration fills in (Q-g1-9, option a).
//! - **\[E\]** The bound of the kind ([`ShadowKindWorld`]) is
//!   [`ShadowWorld`] and [`ResourceWorld`]: the draw reaches the model's
//!   resources and the renderer only, so the plan's `DrawWorld` (which
//!   contains `ResourceWorld`) is narrowed.
//! - **\[E\]** The skeleton's bone position (`_subaddieskeleton_entrypoint_0`)
//!   is the other part of the plan's (`kit::skeleton`, F62) and was not on
//!   main when this unit was ported: [`BonePositions`] stands for it in
//!   [`place_shadow_at_bone`] and [`place_shadow_by_state`], and the
//!   coordinator replaces the bound by the function at integration.

use super::array::{Actor, ActorIndex};
use super::deferred::{float_word, marker_word, word_float, word_marker};
use super::floor::{floor_collision_flags, floor_placement, store_floor_hit};
use super::kind::{ActorId, ActorInfo};
use super::kind::{KindFlag, kind_has};
use super::markers::{MarkerId, replace_prop_flag, set_target_class};
use super::model::model_of;
use super::model_draw::draw_offset;
use super::resources::ResourceWorld;
use super::spawn::spawn_at_actor;
use super::world::{
    ActorWorld, CollisionWorld, CutsceneWorld, DeferredWorld, EngineWorld, PathWorld,
    PendingFramework, SpatialWorld,
};
use crate::world::scene::DrawLayer;
use crate::world::spatial::{SurfaceFlags, TriangleHit};
use bt_core::math::angle::yaw_and_tilt_of_vector;
use bt_core::math::float::truncate_to_i32;
use bt_core::math::scalar::{max_f32, remap_clamped};
use bt_core::math::vec3::Vec3;
use bt_render::gfx::display_list::DisplayList;

/// What the shadow kind reaches: the collision casts, the cutscene, the path
/// followers, the deferred calls and the floor.
pub trait ShadowWorld:
    ActorWorld
    + EngineWorld
    + CollisionWorld
    + CutsceneWorld
    + PathWorld
    + DeferredWorld
    + PendingFramework
    + SpatialWorld
{
}

impl<W> ShadowWorld for W where
    W: ActorWorld
        + EngineWorld
        + CollisionWorld
        + CutsceneWorld
        + PathWorld
        + DeferredWorld
        + PendingFramework
        + SpatialWorld
{
}

/// What the whole kind reaches: [`ShadowWorld`] and the resources and the
/// renderer of the draw hook.
pub trait ShadowKindWorld: ShadowWorld + ResourceWorld {}

impl<W> ShadowKindWorld for W where W: ShadowWorld + ResourceWorld {}

/// The skeleton's bone position, as the shadow's bone placement asks for it
/// (`kit::skeleton::bone_position`, F62 of the plan, owned by the part
/// `fade_draw` of `presentation.md`, which is not on main yet; see the module's
/// \[E\]). The original's `_subaddieskeleton_entrypoint_0`; the answer is `None`
/// for an actor without such a bone.
pub trait BonePositions {
    /// The position of a bone of the actor's model in the world.
    fn bone_position_of(&mut self, actor: ActorIndex, bone: i32) -> Option<Vec3>;
}

/// The actor id of the shadow kind.
pub const ACTOR_ID: ActorId = ActorId(0x243);

/// The state of a shadow actor in its local block.
trait ShadowLocal {
    /// The frame the shadow was last placed in (read by the shadow's update).
    fn placed_frame(&self) -> i32;
    fn set_placed_frame(&mut self, frame: i32);
    fn floor_flags(&self) -> u32;
    fn set_floor_flags(&mut self, flags: u32);
    /// The shadow's height above the floor (read by the shadow's draw).
    fn height_above(&self) -> f32;
    fn set_height_above(&mut self, height: f32);
}

impl ShadowLocal for Actor {
    fn placed_frame(&self) -> i32 {
        i32::from_be_bytes(self.local[0..4].try_into().expect("four bytes"))
    }

    fn set_placed_frame(&mut self, frame: i32) {
        self.local[0..4].copy_from_slice(&frame.to_be_bytes());
    }

    fn floor_flags(&self) -> u32 {
        u32::from_be_bytes(self.local[4..8].try_into().expect("four bytes"))
    }

    fn set_floor_flags(&mut self, flags: u32) {
        self.local[4..8].copy_from_slice(&flags.to_be_bytes());
    }

    fn height_above(&self) -> f32 {
        f32::from_be_bytes(self.local[0xC..0x10].try_into().expect("four bytes"))
    }

    fn set_height_above(&mut self, height: f32) {
        self.local[0xC..0x10].copy_from_slice(&height.to_be_bytes());
    }
}

/// The descriptor of the shadow kind: its hooks (`chbadshad_entrypoint_0`
/// hands out the original's descriptor, whose data is ROM content, see the
/// module's \[E\]). The update removes a shadow that was not placed in the last
/// frame ([`update`]), the alternative update (for an owner on a path)
/// follows the path, the draw is [`draw`] and the first update
/// [`first_update`].
#[doc(alias = "chbadshad_entrypoint_0")]
pub fn info<W: ShadowKindWorld>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(update::<W>),
        alternative_update: Some(follow_path::<W>),
        draw: Some(draw::<W>),
        first_update: Some(first_update::<W>),
        ..ActorInfo::default()
    }
}

/// The shadow's alternative update: it follows its path like any actor
/// (`func_80105834` of the descriptor, [`PathWorld::follow_path`]).
fn follow_path<W: PathWorld>(world: &mut W, actor: ActorIndex) {
    world.follow_path(actor);
}

/// The shadow's first update: it is drawn with the target class 5, and with
/// an owner (the actor of its link) its render mode is 3 for an owner whose
/// kind has the unlit-shadow flag and 2 otherwise. A shadow without a link
/// keeps its mode.
///
/// # Panics
///
/// If the shadow has no marker, or its owner has no kind.
#[doc(alias = "func_8080000C_chbadshad")]
pub fn first_update<W: ActorWorld>(world: &mut W, shadow: ActorIndex) {
    set_target_class(world.framework_mut(), shadow, DrawLayer(5));
    let Some(link) = world.actors().get(shadow).link else {
        return;
    };
    let owner = world.actors().of_marker(world.markers(), link);
    let mode = if kind_has(world, owner, KindFlag::UNLIT_SHADOW) {
        3
    } else {
        2
    };
    world
        .actors_mut()
        .get_mut(shadow)
        .presentation
        .set_render_mode(mode);
}

/// The shadow's update: a shadow that is not marked for deletion and was not
/// placed in the last frame or the one before ([`place_shadow`] stamps it)
/// is removed ([`remove`]).
///
/// # Panics
///
/// As [`remove`].
#[doc(alias = "func_80800090_chbadshad")]
pub fn update<W: ActorWorld + EngineWorld>(world: &mut W, shadow: ActorIndex) {
    let this = world.actors().get(shadow);
    let (pending, placed) = (this.lifecycle.pending_delete(), this.placed_frame());
    if !pending && placed < world.frame_counter().frames().wrapping_sub(1) {
        remove(world, shadow);
    }
}

/// Draws the shadow's model: nothing for a shadow marked for deletion; else
/// the owner's alpha is the draw's (with an owner), the scale is half for an
/// owner that keeps the shadow's size and otherwise shrinks with the height
/// above the floor (0.53 at the floor to 0.18 at 800), and the model of the
/// shadow's marker is drawn flat with the distance fade on and a draw
/// distance of 4000. The draw's result is stored as the drawn-this-frame
/// flag. In render mode 3 the model is drawn without the draw offset.
///
/// # Panics
///
/// If the shadow has no marker, and as [`model_of`].
#[doc(alias = "func_808000E0_chbadshad")]
pub fn draw<W: ShadowKindWorld>(world: &mut W, shadow: ActorIndex, list: &mut DisplayList) {
    let this = world.actors().get(shadow);
    if this.lifecycle.pending_delete() {
        return;
    }
    let (mut scale, link, height) = (this.scale, this.link, this.height_above());
    let owner = link.map(|link| world.actors().of_marker(world.markers(), link));
    if let Some(owner) = owner {
        let alpha = world.actors().get(owner).alpha();
        world.set_env_alpha(i32::from(alpha));
    }
    let keeps_size =
        owner.is_some_and(|owner| world.actors().get(owner).behaviour.shadow_keeps_size());
    scale = drawn_scale(scale, keeps_size, height);
    world.set_distance_fade(true);
    world.set_draw_distance(4000.0);
    let this = world.actors().get(shadow);
    let (mode, position, rotation) = (
        this.presentation.shadow_mode(),
        this.position,
        this.rotation,
    );
    let marker = this.marker;
    world.set_render_mode(mode);
    let marker = marker.expect("the shadow has a marker");
    let drawn = if mode == 3 {
        let model = model_of(world, marker);
        world.draw_model(list, &position, &rotation, scale, None, model)
    } else {
        let offset = draw_offset(world.framework_mut(), scale);
        let model = model_of(world, marker);
        world.draw_model(list, &position, &rotation, scale, Some(offset), model)
    };
    world
        .actors_mut()
        .get_mut(shadow)
        .activity
        .set_drawn_this_frame(drawn);
}

/// The scale the shadow is drawn at: half for an owner that keeps the
/// shadow's size, else shrinking with the height above the floor (0.53 at the
/// floor to 0.18 at 800 and above).
fn drawn_scale(scale: f32, keeps_size: bool, height: f32) -> f32 {
    if keeps_size {
        scale * 0.5
    } else {
        scale * remap_clamped(height, 0.0, 800.0, 0.53, 0.18)
    }
}

/// Unlinks the shadow from its owner and marks it for deletion: the owner (the
/// actor of the shadow's link) loses its link, then the shadow is marked
/// ([`Framework::mark_for_deletion`](super::world::Framework::mark_for_deletion)).
///
/// # Panics
///
/// If the link's marker holds an index outside the actor array.
#[doc(alias = "func_8080082C_chbadshad")]
pub fn remove<W: ActorWorld>(world: &mut W, shadow: ActorIndex) {
    let framework = world.framework_mut();
    if let Some(owner_marker) = framework.actors.get(shadow).link {
        let owner = framework.actors.of_marker(&framework.markers, owner_marker);
        framework.actors.get_mut(owner).link = None;
    }
    framework.mark_for_deletion(shadow);
}

/// Whether the shadow settles on the floor in this frame: always when it was not
/// activated yet, when its owner has a valid floor record, in a cutscene, or with
/// render mode 3; else every fourth frame, by the index of the shadow's
/// actor (the frame counter xor the marker's actor index, low two bits 0).
///
/// # Panics
///
/// If the shadow has no marker, and as [`FloorRecords::has_valid`](super::floor::FloorRecords::has_valid).
#[doc(alias = "func_8080078C_chbadshad")]
pub fn settles_this_frame<W>(world: &mut W, shadow: ActorIndex, owner: ActorIndex) -> bool
where
    W: ActorWorld + EngineWorld + CutsceneWorld,
{
    let this = world.actors().get(shadow);
    if !this.activity.activated() {
        return true;
    }
    let framework = world.framework();
    if framework.floors.has_valid(framework.actors.get(owner)) {
        return true;
    }
    if world.in_cutscene() {
        return true;
    }
    let this = world.actors().get(shadow);
    if this.presentation.render_mode() == 3 {
        return true;
    }
    let marker = this.marker.expect("the shadow has a marker");
    let index = world.markers().get(marker).actor_index().0 as i32;
    (world.frame_counter().frames() ^ index) & 3 == 0
}

/// Casts a ray down from 80 above the position to 100 below, and from 2000
/// below again after a miss, with the owner's prop not solid; on a hit stores the
/// hit's flags in the shadow's local block, puts the shadow at the hit and turns it
/// to the floor's yaw and tilt, stores the hit in the owner's floor record if it
/// has one, and returns the height of the position above the hit (0 at the
/// least); on a miss clears the flags and returns `None`.
///
/// # Panics
///
/// If the owner has no marker or prop, and as [`store_floor_hit`].
#[doc(alias = "func_8080086C_chbadshad")]
pub fn cast_to_floor<W: ShadowWorld>(
    world: &mut W,
    shadow: ActorIndex,
    owner: ActorIndex,
    position: &Vec3,
) -> Option<f32> {
    let saved = replace_prop_flag(world, owner, false);
    let filter = SurfaceFlags(world.actors().get(shadow).collision_filter);
    let cast = cast_down(position, |from, to, normal| {
        world.segment_hit(from, to, normal, filter)
    });
    let Some((hit, end, normal)) = cast else {
        world.actors_mut().get_mut(shadow).set_floor_flags(0);
        replace_prop_flag(world, owner, saved);
        return None;
    };
    let flags = hit.triangle.flags.0;
    world.actors_mut().get_mut(shadow).set_floor_flags(flags);
    replace_prop_flag(world, owner, saved);
    let this = world.actors_mut().get_mut(shadow);
    this.position = end;
    let height = max_f32(0.0, position.y - this.position.y);
    let split = yaw_and_tilt_of_vector(&normal).unwrap_or_default();
    this.set_rotation(&Vec3 {
        x: split.tilt,
        y: split.yaw,
        z: 0.0,
    });
    if world.actors().get(owner).floor.is_some() {
        let shadow_position = world.actors().get(shadow).position;
        store_floor_hit(world, owner, &normal, &shadow_position, flags);
    }
    Some(height)
}

/// The shadow's two casts: down from 80 above the position to 100 below it,
/// and, after a miss, again to 2000 below it. Returns the hit with the hit
/// point and the normal.
fn cast_down(
    position: &Vec3,
    mut cast: impl FnMut(&Vec3, &mut Vec3, &mut Vec3) -> Option<TriangleHit>,
) -> Option<(TriangleHit, Vec3, Vec3)> {
    let mut start = *position;
    let mut end = *position;
    start.y += 80.0;
    end.y -= 100.0;
    let mut normal = Vec3::ZERO;
    let mut hit = cast(&start, &mut end, &mut normal);
    if hit.is_none() {
        end.y = position.y - 2000.0;
        hit = cast(&start, &mut end, &mut normal);
    }
    hit.map(|hit| (hit, end, normal))
}

/// Puts the shadow under its owner and returns the height above the floor:
/// where the shadow already is (whole units of x and z) if the owner is not
/// bouncing and the shadow is activated on a floor without the two skip flags;
/// at the target if the owner's shadow stays put; at the owner's floor record's
/// floor if the owner has a record and no path follower; else by a cast
/// ([`cast_to_floor`]). The shadow is marked visible on a floor that is not
/// flagged against it.
///
/// # Panics
///
/// If the target does not fit an `i32` in the same-place test, and as
/// [`cast_to_floor`].
#[doc(alias = "func_8080028C_chbadshad")]
pub fn settle_on_floor<W: ShadowWorld>(
    world: &mut W,
    owner: ActorIndex,
    shadow: ActorIndex,
    target: &Vec3,
) -> f32 {
    let this = world.actors().get(shadow);
    let bouncing = world.actors().get(owner).presentation.bounces();
    if !bouncing
        && this.floor_flags() & 0x8000_8000 == 0
        && this.activity.activated()
        && truncate_to_i32(this.position.x) == truncate_to_i32(target.x)
        && truncate_to_i32(this.position.z) == truncate_to_i32(target.z)
    {
        let this = world.actors_mut().get_mut(shadow);
        this.position.x = target.x;
        this.position.z = target.z;
        return 0.0;
    }
    if world.actors().get(owner).territory.shadow_stays_put() {
        world.actors_mut().get_mut(shadow).position = *target;
        return 0.0;
    }
    let this = world.actors().get(owner);
    let placed = if this.floor.is_some() && this.activity.path_follower().is_none() {
        floor_placement(world.framework(), owner, target)
    } else {
        None
    };
    let height = if let Some(placement) = placed {
        let flags = floor_collision_flags(world.framework(), owner);
        let this = world.actors_mut().get_mut(shadow);
        this.position = placement.position;
        this.set_floor_flags(flags);
        this.set_rotation(&placement.rotation);
        placement.height_above
    } else {
        match cast_to_floor(world, shadow, owner, target) {
            Some(height) => height,
            None => {
                world
                    .actors_mut()
                    .get_mut(shadow)
                    .lifecycle
                    .set_shadow_on_floor(false);
                return 0.0;
            }
        }
    };
    let this = world.actors_mut().get_mut(shadow);
    let flagged = this.floor_flags() & 0x8000_0000 != 0;
    this.lifecycle.set_shadow_on_floor(!flagged);
    height
}

/// Places the shadow of the owner at a position, with the scale: the shadow
/// is refreshed ([`refresh`]) and, if there is one, takes the scale.
///
/// # Panics
///
/// As [`refresh`].
#[doc(alias = "chbadshad_entrypoint_1")]
pub fn place_shadow<W: ShadowWorld>(world: &mut W, owner: ActorIndex, position: &Vec3, scale: f32) {
    if let Some(shadow) = refresh(world, owner, position, scale) {
        world.actors_mut().get_mut(shadow).scale = scale;
    }
}

/// Keeps the owner's shadow up to date: an owner marked for deletion has its
/// shadow removed ([`remove`]) and gets none; an owner without a shadow queues
/// the spawn of one ([`spawn_deferred`]) and gets none now; an owner with a
/// shadow has it settled on the floor in the frames that
/// [`settles_this_frame`] picks, or moved in x and z only, and its placed frame
/// and scale stored. Returns the shadow in the last case (unless it is marked
/// for deletion).
///
/// # Panics
///
/// If the owner has no marker, and as [`settle_on_floor`].
#[doc(alias = "func_80800664_chbadshad")]
pub fn refresh<W: ShadowWorld>(
    world: &mut W,
    owner: ActorIndex,
    position: &Vec3,
    scale: f32,
) -> Option<ActorIndex> {
    let this = world.actors().get(owner);
    let (pending_delete, link, owner_marker) =
        (this.lifecycle.pending_delete(), this.link, this.marker);
    if pending_delete {
        if let Some(link) = link {
            let shadow = world.actors().of_marker(world.markers(), link);
            remove(world, shadow);
        }
        return None;
    }
    let Some(link) = link else {
        let marker = owner_marker.expect("the owner has a marker");
        let words = [
            marker_word(marker),
            float_word(scale),
            float_word(position.x),
            float_word(position.y),
            float_word(position.z),
        ];
        world.deferred_mut().push(spawn_deferred::<W>, &words);
        return None;
    };
    let shadow = world.actors().of_marker(world.markers(), link);
    if world.actors().get(shadow).lifecycle.pending_delete() {
        return None;
    }
    if settles_this_frame(world, shadow, owner) {
        let height = settle_on_floor(world, owner, shadow, position);
        world.actors_mut().get_mut(shadow).set_height_above(height);
    } else {
        let this = world.actors_mut().get_mut(shadow);
        this.position.x = position.x;
        this.position.z = position.z;
    }
    let frame = world.frame_counter().frames();
    let this = world.actors_mut().get_mut(shadow);
    this.set_placed_frame(frame);
    this.scale = scale;
    Some(shadow)
}

/// The hook of the deferred spawn of a shadow: the owner's marker, the scale and
/// the position, as the words [`refresh`] queued them ([`spawn`]).
///
/// # Panics
///
/// If there are fewer than five words, or the first names no marker.
#[doc(alias = "chbadshad_entrypoint_4")]
pub fn spawn_deferred<W: ShadowWorld>(world: &mut W, words: &[u32]) {
    let [owner, scale, x, y, z, ..] = *words else {
        panic!(
            "a deferred shadow spawn has five words, not {}",
            words.len()
        );
    };
    let owner = word_marker(owner).expect("a deferred shadow spawn names its owner's marker");
    let position = Vec3 {
        x: word_float(x),
        y: word_float(y),
        z: word_float(z),
    };
    spawn(world, owner, word_float(scale), &position);
}

/// Spawns the shadow of the actor of a marker: unless the owner is marked for
/// deletion, makes the shadow actor where the owner is, gives it the owner's
/// collision filter and its height above the floor ([`settle_on_floor`]); if it
/// is not marked for deletion, links the two, gives it the scale and the frame
/// it was placed in.
///
/// # Panics
///
/// As [`settle_on_floor`] and [`spawn_at_actor`].
pub fn spawn<W: ShadowWorld>(world: &mut W, owner: MarkerId, scale: f32, position: &Vec3) {
    let owner = world.actors().of_marker(world.markers(), owner);
    if world.actors().get(owner).lifecycle.pending_delete() {
        return;
    }
    let Some(shadow) = spawn_at_actor(world, ACTOR_ID, owner) else {
        return;
    };
    let filter = world.actors().get(owner).collision_filter;
    world.actors_mut().get_mut(shadow).collision_filter = filter;
    let height = settle_on_floor(world, owner, shadow, position);
    world.actors_mut().get_mut(shadow).set_height_above(height);
    if world.actors().get(shadow).lifecycle.pending_delete() {
        return;
    }
    let shadow_marker = world.actors().get(shadow).marker;
    let owner_marker = world.actors().get(owner).marker;
    let frame = world.frame_counter().frames();
    world.actors_mut().get_mut(owner).link = shadow_marker;
    let this = world.actors_mut().get_mut(shadow);
    this.scale = scale;
    this.link = owner_marker;
    this.set_placed_frame(frame);
}

/// Places the owner's shadow under a bone of the owner's model: the bone's
/// position is where the shadow is placed ([`place_shadow`], with the
/// scale), and the position returned is the shadow's own if the owner has a
/// shadow after the placement, else the bone's. `None` for an owner without
/// that bone, which gets no shadow.
///
/// # Panics
///
/// As [`place_shadow`].
#[doc(alias = "chbadshad_entrypoint_2")]
pub fn place_shadow_at_bone<W: ShadowWorld + BonePositions>(
    world: &mut W,
    owner: ActorIndex,
    bone: i32,
    scale: f32,
) -> Option<Vec3> {
    let mut position = world.bone_position_of(owner, bone)?;
    place_shadow(world, owner, &position, scale);
    if let Some(link) = world.actors().get(owner).link {
        let shadow = world.actors().of_marker(world.markers(), link);
        position = world.actors().get(shadow).position;
    }
    Some(position)
}

/// Places the owner's shadow under a bone while the owner's state number is
/// one of a list ([`place_shadow_at_bone`]), else at the position given
/// ([`place_shadow`]). The original's list ends at -1: the slice ends there
/// too (a -1 inside it ends the list).
///
/// # Panics
///
/// As [`place_shadow`].
#[doc(alias = "chbadshad_entrypoint_3")]
pub fn place_shadow_by_state<W: ShadowWorld + BonePositions>(
    world: &mut W,
    owner: ActorIndex,
    position: &Vec3,
    bone: i32,
    scale: f32,
    bone_states: &[i16],
) {
    let state = world.actors().get(owner).territory.kind_state() as i32;
    for &listed in bone_states.iter().take_while(|&&listed| listed != -1) {
        if state == i32::from(listed) {
            place_shadow_at_bone(world, owner, bone, scale);
            return;
        }
    }
    place_shadow(world, owner, position, scale);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::spatial::CollisionTriangle;

    fn hit(flags: u32) -> TriangleHit {
        TriangleHit {
            index: 0,
            triangle: CollisionTriangle {
                flags: SurfaceFlags(flags),
                ..CollisionTriangle::default()
            },
        }
    }

    /// The casts a call makes: from, the end y it was given, and the answer.
    fn casts(answers: &[Option<u32>], position: &Vec3) -> (Option<u32>, Vec<(f32, f32)>) {
        let mut log = Vec::new();
        let mut answers = answers.iter();
        let found = cast_down(position, |from, to, normal| {
            log.push((from.y, to.y));
            let answer = *answers.next().expect("no more casts than answers");
            answer.map(|flags| {
                to.y -= 7.0;
                normal.y = 1.0;
                hit(flags)
            })
        });
        (found.map(|(hit, _, _)| hit.triangle.flags.0), log)
    }

    #[test]
    fn the_cast_goes_from_80_above_to_100_below() {
        let position = Vec3 {
            x: 1.0,
            y: 500.0,
            z: 2.0,
        };
        let (found, log) = casts(&[Some(5)], &position);
        assert_eq!(found, Some(5));
        assert_eq!(log, vec![(580.0, 400.0)]);
    }

    #[test]
    fn a_miss_casts_again_to_2000_below() {
        let position = Vec3 {
            x: 1.0,
            y: 500.0,
            z: 2.0,
        };
        let (found, log) = casts(&[None, Some(9)], &position);
        assert_eq!(found, Some(9));
        assert_eq!(log, vec![(580.0, 400.0), (580.0, -1500.0)]);
        let (found, log) = casts(&[None, None], &position);
        assert_eq!(found, None);
        assert_eq!(log.len(), 2);
    }

    #[test]
    fn the_second_cast_hit_point_and_normal_are_returned() {
        let position = Vec3::ZERO;
        let mut calls = 0;
        let found = cast_down(&position, |_, to, normal| {
            calls += 1;
            if calls == 1 {
                return None;
            }
            to.x = 3.0;
            normal.z = 0.5;
            Some(hit(1))
        });
        let (_, end, normal) = found.expect("the second cast hits");
        assert_eq!((end.x, end.y, normal.z), (3.0, -2000.0, 0.5));
    }

    #[test]
    fn the_drawn_scale_shrinks_with_the_height() {
        assert_eq!(drawn_scale(2.0, true, 0.0), 1.0);
        assert_eq!(drawn_scale(2.0, true, 1000.0), 1.0);
        assert_eq!(drawn_scale(1.0, false, 0.0), 0.53);
        assert_eq!(drawn_scale(1.0, false, 800.0), 0.18);
        assert_eq!(drawn_scale(1.0, false, 5000.0), 0.18);
        assert_eq!(drawn_scale(1.0, false, -50.0), 0.53);
        let middle = drawn_scale(1.0, false, 400.0);
        assert!(middle < 0.53 && middle > 0.18);
    }
}
