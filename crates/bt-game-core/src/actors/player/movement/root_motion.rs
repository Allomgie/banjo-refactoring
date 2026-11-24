//! The root motion (`RootMotion`).
//!
//! Declared by wave 4c's step K0-D as an empty file; the plan `4c/g4/movement_flight.md` fills it in
//! its own step (nothing is ported here yet).

use bt_core::math::vec3::Vec3;

/// T4. +0x140.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RootMotion {
    pub wait: u8,
    pub mode: i32,
    pub delta: Vec3,
    pub spare: Vec3,
}
