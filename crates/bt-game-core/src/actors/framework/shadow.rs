//! The shadow kind (`overlays/ch/bad/shad.c`): wave 4a, group 1
//! (`presentation.md`). Filled by that unit: the kind lives in the framework,
//! generic over the world, and `bt_game` registers its `info`. Step K0-g1 ports
//! `func_8080082C_chbadshad` ([`remove`]); step K1 ports `func_8080078C`
//! ([`settles_this_frame`]), `func_8080086C` ([`cast_to_floor`]),
//! `func_8080028C` ([`settle_on_floor`]), `chbadshad_entrypoint_1`
//! ([`place_shadow`]), `chbadshad_entrypoint_4` ([`spawn_deferred`], with
//! [`spawn`]) and `func_80800664` ([`refresh`]); the rest is later steps'.
//!
//! - **\[E\]** The shadow's own state is three words of its actor's local block
//!   (`local` +0: the frame it was last placed in; +4: the flags of the floor it
//!   stands on; +0xC: its height above the floor), read and stored through
//!   private views (Q-g1-1).
//! - **\[A\]** The deferred spawn carries the owner's marker as a word (its slot
//!   plus one, [`marker_word`]), the scale and the position as the bit patterns
//!   of floats ([`float_word`]).

use super::array::{Actor, ActorIndex};
use super::deferred::{float_word, marker_word, word_float, word_marker};
use super::floor::{floor_collision_flags, floor_placement, store_floor_hit};
use super::kind::ActorId;
use super::markers::{MarkerId, replace_prop_flag};
use super::spawn::spawn_at_actor;
use super::world::{
    ActorWorld, CollisionWorld, CutsceneWorld, DeferredWorld, EngineWorld, PathWorld,
    PendingFramework, SpatialWorld,
};
use crate::world::spatial::SurfaceFlags;
use bt_core::math::angle::yaw_and_tilt_of_vector;
use bt_core::math::float::truncate_to_i32;
use bt_core::math::scalar::max_f32;
use bt_core::math::vec3::Vec3;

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

/// The actor id of the shadow kind.
pub const ACTOR_ID: ActorId = ActorId(0x243);

/// The state of a shadow actor in its local block.
trait ShadowLocal {
    /// The frame the shadow was last placed in (read by the shadow's update).
    #[allow(dead_code)]
    fn placed_frame(&self) -> i32;
    fn set_placed_frame(&mut self, frame: i32);
    fn floor_flags(&self) -> u32;
    fn set_floor_flags(&mut self, flags: u32);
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

    fn set_height_above(&mut self, height: f32) {
        self.local[0xC..0x10].copy_from_slice(&height.to_be_bytes());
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
    let mut start = *position;
    let mut end = *position;
    start.y += 80.0;
    end.y -= 100.0;
    let filter = SurfaceFlags(world.actors().get(shadow).collision_filter);
    let mut normal = Vec3::ZERO;
    let mut hit = world.segment_hit(&start, &mut end, &mut normal, filter);
    if hit.is_none() {
        end.y = position.y - 2000.0;
        hit = world.segment_hit(&start, &mut end, &mut normal, filter);
    }
    let Some(hit) = hit else {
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
        x: split.yaw,
        y: split.tilt,
        z: 0.0,
    });
    if world.actors().get(owner).floor.is_some() {
        let shadow_position = world.actors().get(shadow).position;
        store_floor_hit(world, owner, &normal, &shadow_position, flags);
    }
    Some(height)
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
    let owner_has_floor = world.actors().get(owner).floor.is_some();
    let placed = if owner_has_floor && world.path_focus(owner) == 0 {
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
