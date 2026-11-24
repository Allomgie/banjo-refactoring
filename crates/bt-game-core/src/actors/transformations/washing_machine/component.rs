//! The washing machine's block (`WasherForm`).
//!
//! Declared by wave 4c's step K0-D as an empty file; the plan `4d/INTERFACE.md` fills it in
//! its own step (nothing is ported here yet).

use bt_core::math::vec3::Vec3;

/// T10. +0x14C, `BaWasher` (0x34 bytes, `ba/washer.c`): the washing machine. Owner: group T1; no other user.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct WasherForm {
    pub lean: f32,        // +0x00
    pub target_lean: f32, // +0x04
    pub foot_angle: f32,  // +0x08
    pub foot_speed: f32,  // +0x0C
    /// +0x10, +0x1C, +0x28: the three vectors of the shot that waits for its deferred spawn.
    pub shot_from: Vec3,
    pub shot_to: Vec3,
    pub shot_velocity: Vec3,
}
