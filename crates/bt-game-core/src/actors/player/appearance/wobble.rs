//! The wobble (`Wobble`).
//!
//! Declared by wave 4c's step K0-D as an empty file; the plan `4c/g5/pose.md` fills it in
//! its own step (nothing is ported here yet).

/// T6. The wobble (`BaWobble`, 0x20 bytes).
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Wobble {
    pub min_scale: f32,     // +0x00
    pub max_scale: f32,     // +0x04
    pub phase: f32,         // +0x08
    pub mode: WobbleMode,   // +0x0C [O2]
    pub ramp_in_time: f32,  // +0x10
    pub ramp_out_time: f32, // +0x14
    pub ramp_timer: f32,    // +0x18
    pub ramp: WobbleRamp,   // +0x1C [O2]
    /// +0x1D: ramp out as soon as the ramp in is full \[O1: 0 and 1\].
    pub ramp_out_when_full: bool,
}

/// T7. Whether the wobble runs (+0x0C) \[O2: 0, 1, 2 are written; only 2 runs\].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct WobbleMode(pub u8);
impl WobbleMode {
    pub const CLEARED: Self = Self(0);
    pub const OFF: Self = Self(1);
    pub const ON: Self = Self(2);
}

/// T8. The ramp (+0x1C) \[O2: 1, 2, 3 are written; the update reacts to 2 and 3\].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct WobbleRamp(pub u8);
impl WobbleRamp {
    pub const NONE: Self = Self(1);
    pub const IN: Self = Self(2);
    pub const OUT: Self = Self(3);
}
