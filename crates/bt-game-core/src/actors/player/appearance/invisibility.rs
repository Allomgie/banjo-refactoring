//! The invisibility (`Invisibility`).
//!
//! Declared by wave 4c's step K0-D as an empty file; the plan `4c/g5/invisibility.md` fills it in
//! its own step (nothing is ported here yet).

use bt_core::math::vec3::Vec3;

/// T1. The invisibility (0x7C bytes).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Invisibility {
    /// +0x00, +0x0C: the position and the yaw at the last update of the activity.
    pub last_position: Vec3,
    pub last_yaw: f32,
    /// +0x10: how much the player moves or turns, 0 to 1.
    pub activity: f32,
    /// +0x14, +0x18: the speed and the turn rate at which the activity is full.
    pub full_speed: f32,
    pub full_turn_rate: f32,
    /// +0x1C, +0x4C: the model's two parts (the first is the one that sounds).
    pub parts: [InvisiblePart; 2],
}

/// T2. One part's fade (0x30 bytes).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct InvisiblePart {
    pub state: FadeState, // +0x00 [O2]
    /// +0x04: the time before the fade out starts.
    pub delay: f32,
    pub target_alpha: f32, // +0x08
    pub alpha: f32,        // +0x0C
    pub min_alpha: f32,    // +0x10
    pub max_alpha: f32,    // +0x14
    /// +0x18: the time the limits hold.
    pub limit_time: f32,
    /// +0x1C: the limits hold \[O1: 0 and 1\].
    pub limited: bool,
    /// +0x20 to +0x2C: the forced fade: its alpha, where it started, its timer, its duration.
    pub forced_alpha: f32,
    pub forced_from: f32,
    pub forced_timer: f32,
    pub forced_duration: f32,
}

/// T3. A part's state \[O2: 0 to 4 are written, all literals\].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FadeState(pub u8);
impl FadeState {
    pub const VISIBLE: Self = Self(0);
    pub const FADING_IN: Self = Self(1);
    pub const STARTING: Self = Self(2);
    pub const INVISIBLE: Self = Self(3);
    pub const FORCED: Self = Self(4);
}
