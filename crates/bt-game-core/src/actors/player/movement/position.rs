//! The position block (`Position`).
//!
//! Declared by wave 4c's step K0-D as an empty file; the plan `4c/g4/movement_pose.md` fills it in
//! its own step (nothing is ported here yet).

use bt_core::math::vec3::Vec3;

/// T5. +0xE4.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Position {
    pub current: Vec3,
    pub previous: Vec3,
    pub before_previous: Vec3,
    pub pending: Vec3,
}
