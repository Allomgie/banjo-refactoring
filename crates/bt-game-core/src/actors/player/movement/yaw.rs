//! The yaw (`Yaw`).
//!
//! Declared by wave 4c's step K0-D as an empty file; the plan `4c/g4/movement_pose.md` fills it in
//! its own step (nothing is ported here yet).

use crate::actors::player::YawUpdateMode;

// ---- movement_pose
/// T1. +0xF8 (`BaYaw`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Yaw {
    pub angle: f32,
    pub ideal: f32,
    pub last_speed: f32,
    pub mode: YawUpdateMode,
    pub unbounded_speed: f32,
    pub bounded_limit: f32,
    pub bounded_rate: f32,
}
