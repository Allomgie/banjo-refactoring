//! The bone overrides (`BoneOverrides`).
//!
//! Declared by wave 4c's step K0-D as an empty file; the plan `4c/g5/pose.md` fills it in
//! its own step (nothing is ported here yet).

use bt_core::math::vec3::Vec3;

/// T1. The bone overrides (0x30 bytes).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BoneOverrides {
    /// +0x00: the x rotations of the four bones of the backpack's straps.
    pub angles: [f32; 4],
    /// +0x10: the scale of the backpack's bone.
    pub scale: Vec3,
    /// +0x1C: the translation of the backpack's bone.
    pub translation: Vec3,
    /// +0x28, +0x29, +0x2A \[O1: the setters store their argument's low byte; the hook stores 0\].
    pub angles_on: u8,
    pub scale_on: u8,
    pub translation_on: u8,
    /// +0x2C: the factor on the translation of Kazooie's head bone.
    pub neck_stretch: f32,
}

/// T2. The two vectors of the init (`D_80117E90`, `D_80117E9C`: ROM content).
#[derive(Clone, Copy, Debug, Default)]
pub struct BoneOverrideDefaults {
    pub translation: Vec3,
    pub scale: Vec3,
}
