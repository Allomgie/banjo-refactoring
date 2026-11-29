//! The plain eggs (blue, fire, ice, golden, grenade): their launches
//! (`overlays/ch/egg/{normal,fire,ice,golden,grenade}.c`).
//!
//! Step K1b ports the ten launch functions; the kinds' updates and trails follow with their own step
//! (plan `4c/g6/egg_kinds.md`).
//!
//! Equivalence decisions:
//! - The ten launches differ in the actor id and in what the normal egg stores besides; they are one
//!   function over the kind and the way (the plan's F7).
//! - The original clips the end point in place in the caller's buffer; the port takes the point by
//!   reference and does not write the clip back (no caller reads the buffer afterwards).

use super::common::spawn_egg;
use super::common::{EggFlags, EggLaunchBounds, HomingMode, set_sprite_speed};
use super::motion::{clip_launch, set_bounces, set_fall, set_velocity};
use super::spawn::LaunchWay;
use crate::actors::framework::array::ActorIndex;
use crate::actors::framework::kind::ActorId;
use crate::actors::player::PlayerSlot;
use bt_core::math::vec3::Vec3;

/// The five plain egg kinds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlainEgg {
    Normal,
    Fire,
    Ice,
    Golden,
    Grenade,
}

impl PlainEgg {
    /// The kind's actor id.
    pub fn actor_id(self) -> ActorId {
        ActorId(match self {
            PlainEgg::Normal => 0x15A,
            PlainEgg::Fire => 0x15B,
            PlainEgg::Ice => 0x15C,
            PlainEgg::Grenade => 0x15D,
            PlainEgg::Golden => 0x15F,
        })
    }
}

/// How fast a launched egg's sprite runs.
pub(super) const SPRITE_SPEED: f32 = 30.0;
/// The scale of an egg that is laid, and of a fired one.
const LAID_SCALE: f32 = 0.134;
const FIRED_SCALE: f32 = 0.25;
/// The kind state of a laid egg and of a fired one.
const LAID_STATE: u32 = 2;
const FIRED_STATE: u32 = 1;

/// Launches an egg of a plain kind for a player: the end point is clipped against the map first
/// (`from` to `at`), the egg spawns there with the velocity. A laid egg bounces once, falls at 2200
/// and rests in its second state; a fired one does not bounce or fall and flies in its first. The
/// normal egg's trail follows its velocity when it is fired by a player in the first-person class
/// (`cheggnormal_entrypoint_1`, `_2`, `cheggfire_entrypoint_1`, `_2`, `cheggice_entrypoint_1`,
/// `_2`, `chegggolden_entrypoint_1`, `_2`, `chegggrenade_entrypoint_2`, `_3`).
///
/// # Panics
/// As [`spawn_egg`].
#[doc(alias = "cheggnormal_entrypoint_1")]
#[doc(alias = "cheggnormal_entrypoint_2")]
#[doc(alias = "cheggfire_entrypoint_1")]
#[doc(alias = "cheggfire_entrypoint_2")]
#[doc(alias = "cheggice_entrypoint_1")]
#[doc(alias = "cheggice_entrypoint_2")]
#[doc(alias = "chegggolden_entrypoint_1")]
#[doc(alias = "chegggolden_entrypoint_2")]
#[doc(alias = "chegggrenade_entrypoint_2")]
#[doc(alias = "chegggrenade_entrypoint_3")]
pub fn launch<W: EggLaunchBounds>(
    world: &mut W,
    kind: PlainEgg,
    way: LaunchWay,
    from: &Vec3,
    at: &Vec3,
    velocity: &Vec3,
    owner: PlayerSlot,
) -> ActorIndex {
    let end = clip_launch(world, from, *at);
    let egg = spawn_egg(world, kind.actor_id(), &end, owner);
    match way {
        LaunchWay::Laid => {
            if kind == PlainEgg::Normal {
                world.egg_state_mut(egg).homing_mode = HomingMode::Off;
            }
            world.actors_mut().get_mut(egg).scale = LAID_SCALE;
            set_sprite_speed(world, egg, SPRITE_SPEED);
            set_bounces(world, egg, 1);
            set_fall(world, egg, -2200.0, -22000.0);
            set_velocity(world, egg, velocity);
            world
                .actors_mut()
                .get_mut(egg)
                .territory
                .set_kind_state(LAID_STATE);
            if kind == PlainEgg::Normal {
                set_velocity_trail(world, egg, false);
            }
        }
        LaunchWay::Fired => {
            world.actors_mut().get_mut(egg).scale = FIRED_SCALE;
            set_bounces(world, egg, 0);
            set_fall(world, egg, 0.0, -100_000.0);
            set_sprite_speed(world, egg, SPRITE_SPEED);
            set_velocity(world, egg, velocity);
            world
                .actors_mut()
                .get_mut(egg)
                .territory
                .set_kind_state(FIRED_STATE);
            if kind == PlainEgg::Normal {
                let first_person = world.in_first_person_class_of(owner);
                set_velocity_trail(world, egg, first_person);
            }
        }
    }
    egg
}

/// Sets or clears the egg's flag for a trail that follows the velocity.
fn set_velocity_trail<W: EggLaunchBounds>(world: &mut W, egg: ActorIndex, on: bool) {
    let state = world.egg_state_mut(egg);
    let flag = EggFlags::VELOCITY_TRAIL.0;
    state.flags = EggFlags(if on {
        state.flags.0 | flag
    } else {
        state.flags.0 & !flag
    });
}
