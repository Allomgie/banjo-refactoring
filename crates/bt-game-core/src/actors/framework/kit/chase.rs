//! `su/chase.c` (the nearest actor that chases the player): wave 4a, group 3
//! (`search_links.md`, rows C16 and C17). Step K0-D declared [`ChaseCache`];
//! the rest ports the three functions of the TU.
//!
//! "One chaser at a time": once a frame the actors of the cubes around the
//! player that chase (lifecycle bit 30) and are not driven by a player's
//! controller (bit 29, which the plan names `player_driven`, not "dead") are
//! searched for the one nearest to the player; an actor may chase only if
//! nobody does or it is that one.
//!
//! - [`nearest_chaser`] is `suchase_entrypoint_0`;
//! - [`may_chase`] is `suchase_entrypoint_1`;
//! - [`find_nearest_chaser`] is `func_808000A8_suchase`.
//!
//! **Original global to field.** `D_808001D0_suchase`, the frame and the
//! chaser's marker, is [`KitState::chase`](crate::actors::framework::state::KitState)
//! (`Framework::kit`).
//!
//! **Equivalence decisions.**
//!
//! - The cache's start value is the original's initialised data
//!   (`{-1, 0}`): the frame -1, which no frame has, and no chaser. This
//!   replaces K0-D's placeholder `Default`.
//! - The cache is refreshed once a frame: the frame counter is read first,
//!   and the player's position (the sense's copy,
//!   [`PlayerSense::position`](crate::actors::framework::player_sense::PlayerSense::position))
//!   only on a new frame. [`may_chase`] asks [`nearest_chaser`] every time.
//! - The search keeps the first actor found at the nearest distance (a later
//!   actor must be strictly nearer), starting at 1e10: an actor at or beyond
//!   that squared distance is not found. The chaser is stored only on a
//!   find (the caller has cleared it).

use crate::actors::framework::array::ActorIndex;
use crate::actors::framework::kit::find::markers_in_cube;
use crate::actors::framework::markers::MarkerId;
use crate::actors::framework::world::{ActorWorld, EngineWorld, PendingFramework, SpatialWorld};
use bt_core::math::vec3::{Vec3, distance_squared};

/// The squared distance the search starts at.
const START_DISTANCE: f32 = 1e10;

/// The nearest chaser of one frame (`D_808001D0_suchase`): the frame the
/// search ran in and the chaser it found.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ChaseCache {
    /// The frame the search ran in (+0x00).
    pub frame: i32,
    /// The chaser nearest to the player then (+0x04).
    pub chaser: Option<MarkerId>,
}

impl Default for ChaseCache {
    /// The original's initial values: a frame no frame has (-1) and no
    /// chaser.
    fn default() -> Self {
        ChaseCache {
            frame: -1,
            chaser: None,
        }
    }
}

/// The marker of the chaser nearest to the player; `None` if no actor chases.
/// Refreshed once a frame.
///
/// # Panics
///
/// As [`find_nearest_chaser`], on a new frame.
#[doc(alias = "suchase_entrypoint_0")]
pub fn nearest_chaser<W>(world: &mut W) -> Option<MarkerId>
where
    W: ActorWorld + EngineWorld + SpatialWorld + PendingFramework,
{
    let frame = world.frame_counter().frames();
    if frame != world.framework().kit.chase.frame {
        let position = world.framework().player_sense.position();
        let cache = &mut world.framework_mut().kit.chase;
        cache.frame = frame;
        cache.chaser = None;
        let found = find_nearest_chaser(world, &position);
        world.framework_mut().kit.chase.chaser = found;
    }
    world.framework().kit.chase.chaser
}

/// Whether an actor may chase the player: nobody chases, or the actor's
/// marker is the nearest chaser's. Asks [`nearest_chaser`] every time.
///
/// # Panics
///
/// As [`nearest_chaser`].
#[doc(alias = "suchase_entrypoint_1")]
pub fn may_chase<W>(world: &mut W, actor: ActorIndex) -> bool
where
    W: ActorWorld + EngineWorld + SpatialWorld + PendingFramework,
{
    let nearest = nearest_chaser(world);
    nearest.is_none() || nearest == world.actors().get(actor).marker
}

/// The marker of the actor that chases (bit 30 set, bit 29 clear) nearest to
/// a point, among the markers of the cubes around the point and the cube
/// outside the grid; the first one found wins a tie.
///
/// # Panics
///
/// As `markers_in_cube`.
#[doc(alias = "func_808000A8_suchase")]
pub fn find_nearest_chaser<W>(world: &mut W, point: &Vec3) -> Option<MarkerId>
where
    W: ActorWorld + SpatialWorld + PendingFramework,
{
    let mut best = START_DISTANCE;
    let mut found = None;
    for cube in world.cubes_around_and_outside(point) {
        for marker in markers_in_cube(world, cube) {
            let actor = world.actors().of_marker(world.markers(), marker);
            let actor = world.actors().get(actor);
            if actor.lifecycle.player_driven() || !actor.lifecycle.chases() {
                continue;
            }
            let squared = distance_squared(&actor.position, point);
            if squared < best {
                found = Some(marker);
                best = squared;
            }
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_cache_starts_with_a_frame_no_frame_has_and_no_chaser() {
        let cache = ChaseCache::default();
        assert_eq!((cache.frame, cache.chaser), (-1, None));
    }
}
