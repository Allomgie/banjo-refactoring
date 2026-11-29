//! The proximity egg: its launch (`overlays/ch/egg/proximity.c`).
//!
//! Step K1b ports the launch; the mine's states follow with their own step (plan
//! `4c/g6/egg_kinds.md`).

use super::common::{EggLaunchBounds, set_sprite_speed, spawn_egg};
use super::motion::{clip_launch, set_bounces, set_fall, set_velocity};
use super::plain::SPRITE_SPEED;
use crate::actors::framework::array::ActorIndex;
use crate::actors::framework::kind::ActorId;
use crate::actors::player::PlayerSlot;
use bt_core::math::trig::atan2_degrees;
use bt_core::math::vec3::Vec3;

/// The proximity egg's actor id.
const ACTOR_ID: ActorId = ActorId(0x160);

/// Launches a proximity egg for a player: the end point is clipped against the map (`from` to
/// `at`), the egg spawns there facing the way it flies, falls without bouncing and keeps the
/// state the spawn gave it (`cheggproximity_entrypoint_1`).
///
/// # Panics
/// As [`spawn_egg`].
#[doc(alias = "cheggproximity_entrypoint_1")]
pub fn launch<W: EggLaunchBounds>(
    world: &mut W,
    from: &Vec3,
    at: &Vec3,
    velocity: &Vec3,
    owner: PlayerSlot,
) -> ActorIndex {
    let end = clip_launch(world, from, *at);
    let egg = spawn_egg(world, ACTOR_ID, &end, owner);
    let this = world.actors_mut().get_mut(egg);
    this.scale = 0.25;
    this.rotation.y = atan2_degrees(velocity.x, velocity.z);
    set_bounces(world, egg, 0);
    set_fall(world, egg, 0.0, -22_000.0);
    set_velocity(world, egg, velocity);
    set_sprite_speed(world, egg, SPRITE_SPEED);
    egg
}
