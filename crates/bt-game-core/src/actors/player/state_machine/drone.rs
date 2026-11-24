//! The drone state's request (`Drone`) and its functions.
//!
//! Declared by wave 4c's step K0-D as an empty file; the plan `4c/g3/drone.md` fills it in
//! its own step (nothing is ported here yet).

use crate::actors::framework::markers::MarkerId;
use crate::actors::player::DroneMode;
use crate::actors::player::PlayerSlot;
use bt_core::math::vec3::Vec3;

/// drone T1. +0x54, 0x4C bytes.
pub struct Drone<W> {
    pub mode: DroneMode,      // +0x00: the request that runs
    pub requested: DroneMode, // +0x01: the request that waits for the drone state
    pub pass_through: u8,     // +0x04 [O1]
    pub rest_on_arrival: u8,  // +0x05 [O1]
    pub duration: f32,        // +0x08
    pub speed: f32,           // +0x0C
    pub target: Vec3,         // +0x10
    /// +0x1C, +0x20: two fields (Q-4c3-9 (a), APPLY_DECISIONS #6); a `None` hook keeps the argument.
    pub on_arrival: Option<fn(&mut W, i32, PlayerSlot)>,
    pub on_arrival_argument: i32,
    pub look_point: Vec3,         // +0x24
    pub drag_kind: u8,            // +0x30
    pub destination: Vec3,        // +0x34
    pub unknown_40: [u8; 8],      // +0x40: the bubbled mode's (4d, group S1)
    pub captor: Option<MarkerId>, // +0x48
}

/// The drone's arrival hook (4c `Drone::on_arrival`, Q-4c3-9).
pub type ArrivalHook<W> = fn(&mut W, i32, PlayerSlot);
