//! The lobbed shot: a projectile thrown in an arc to where the player will be, which falls once
//! its flight time is over. The gargoyle's fireball and the eyeball plant's seed fly by it.
//!
//! The projectile's local block is [`Motion`], with its fields used as follows: `anchor` is the
//! point of the arc's base line, `speed` the seconds flown, `velocity` the velocity along the base
//! line and `vertical` the arc's height. The flight time is the projectile's timer.
//!
//! - **\[D\] A cut of two originals' bodies.** `func_80800394_chlavagargoyle` and
//!   `func_808006EC_chlavagargoyle` (and the plant's counterparts) hold this code inline, with the
//!   same calls in the same order; only the constants differ ([`LobArc`]).

use crate::kind::local_mut;
use bt_core::math::angle::pitch_and_yaw_between_points;
use bt_core::math::scalar::remap_clamped;
use bt_core::math::trig::sin_degrees;
use bt_core::math::vec3::{Vec3, add_assign_scaled, distance, set_direction_from_angles};
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::world::ActorWorld;
use bt_game_core::actors::player::PlayerSlot;
use bt_game_core::subsystems::physics::steps::Motion;

/// The anchor of the player a shot leads to: its position.
const TARGET_ANCHOR: i32 = 0;

/// What the lobbed shot reaches of the rest of the game: one method per callee that leaves the
/// content, with the port item and its bound.
pub trait LobServices: ActorWorld {
    /// `func_800F54E4`: the main player's slot (`PartyWorld::main_player`; bound `PartyWorld`).
    fn main_player(&mut self) -> PlayerSlot;
    /// `func_8010D12C`: where an anchor point of a player will be in some seconds
    /// (`player_sense::predicted_anchor_position`; bound `PlayerWorld + EngineWorld`).
    fn predicted_anchor_position(&mut self, slot: PlayerSlot, seconds: f32, anchor: i32) -> Vec3;
}

/// How a shooter lobs: the speed along the base line, and the distances between which the arc's
/// height goes from the lowest to the highest.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LobArc {
    /// Units per second along the base line.
    pub speed: f32,
    /// The distance up to which the arc is lowest.
    pub near: f32,
    /// The distance from which the arc is highest.
    pub far: f32,
    /// The arc's height for a near target.
    pub low: f32,
    /// The arc's height for a far target.
    pub high: f32,
}

/// Throws the projectile at the player who stands at `target`: aimed at where the player will be
/// after the time the flight to `target` takes.
pub fn launch<W: LobServices>(world: &mut W, projectile: ActorIndex, target: &Vec3, arc: &LobArc) {
    let from = world.actors().get(projectile).position;
    let lead = distance(&from, target) / arc.speed;
    let player = world.main_player();
    let target = world.predicted_anchor_position(player, lead, TARGET_ANCHOR);

    let length = distance(&from, &target);
    world.actors_mut().get_mut(projectile).timer = length / arc.speed;
    let mut angles = Vec3::ZERO;
    pitch_and_yaw_between_points(&from, &target, &mut angles);
    let motion = local_mut::<W, Motion>(world, projectile);
    motion.vertical = remap_clamped(length, arc.near, arc.far, arc.low, arc.high);
    set_direction_from_angles(&mut motion.velocity, &angles, arc.speed);
}

/// One frame of `dt` seconds of the flight: the new position. Within the flight time the
/// projectile is on the arc over its base line; afterwards it falls from `position`, where it is,
/// with the arc's velocity and `gravity`.
pub fn step(motion: &mut Motion, position: &Vec3, flight_time: f32, gravity: f32, dt: f32) -> Vec3 {
    if motion.speed <= flight_time {
        add_assign_scaled(&mut motion.anchor, &motion.velocity, dt);
        let half_turn = remap_clamped(motion.speed, 0.0, flight_time, 0.0, 180.0);
        let Vec3 { x, y, z } = motion.anchor;
        Vec3::new(x, y + motion.vertical * sin_degrees(half_turn), z)
    } else {
        motion.velocity.y += -gravity * dt;
        let mut fallen = *position;
        add_assign_scaled(&mut fallen, &motion.velocity, dt);
        fallen
    }
}
