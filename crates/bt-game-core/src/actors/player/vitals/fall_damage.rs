//! Fall damage (`FallDamage`).
//!
//! Declared by wave 4c's step K0-D as an empty file; the plan `4c/g2/vitals.md` fills it in
//! its own step (nothing is ported here yet).

use bt_core::math::vec3::Vec3;

/// The fall damage's block (+0x7C, 0x18 bytes).
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct FallDamage {
    /// +0x00: where the fall started.
    pub start: Vec3,
    pub mode: FallMode, // +0x0C
    /// +0x10, +0x14: the damage's kind and amount of the fall so far.
    pub kind: i32,
    pub damage: i32,
}

/// How a fall is tracked (+0x0C) \[O2: the setter's callers store 1, 2, 3\].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FallMode(pub u8);
impl FallMode {
    pub const NONE: Self = Self(0);
    pub const TRACKING: Self = Self(1);
    /// Restart from here (the flap, the peck).
    pub const RESTART: Self = Self(2);
    /// Restart from here (the jump).
    pub const RESTART_JUMP: Self = Self(3);
}
