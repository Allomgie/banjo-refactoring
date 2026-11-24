//! The climb target (`ClimbTarget`).
//!
//! Declared by wave 4c's step K0-D as an empty file; the plan `4c/g4/movement_ground.md` fills it in
//! its own step (nothing is ported here yet).

use bt_core::math::vec3::Vec3;

/// T4. +0xE0.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ClimbTarget {
    pub bottom: Vec3,
    pub top: Vec3,
    pub radius: f32,
    pub released_bottom: Vec3,
    pub cooldown: f32,
    pub offered: bool,
    pub top_exit: u8,
    pub kind: ClimbKind,
    pub surface: u8,
    pub facing: f32,
}

/// T4's kind \[O2 newtype\].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ClimbKind(pub u8);
impl ClimbKind {
    pub const POLE: Self = Self(1);
    pub const WALL: Self = Self(2);
}
