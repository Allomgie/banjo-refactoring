//! The spin-out (`SpinOut`).
//!
//! Declared by wave 4c's step K0-D as an empty file; the plan `4c/g4/collision_knockback.md` fills it in
//! its own step (nothing is ported here yet).

/// T3. +0x118.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SpinOut {
    pub turns: u8,
    pub first_person: u8,
    pub start_yaw: f32,
}
