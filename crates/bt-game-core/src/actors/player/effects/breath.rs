//! The breath bubbles (`BreathBubbles`).
//!
//! Declared by wave 4c's step K0-D as an empty file; the plan `4c/g5/breath_and_dust.md` fills it in
//! its own step (nothing is ported here yet).

/// T1. The breath bubbles (0x18 bytes).
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct BreathBubbles {
    /// +0x00: the bubble sound's cooldown (counted down by `FrameTime::step_timer`).
    pub sound_cooldown: f32,
    /// +0x04: the time to the next burst.
    pub burst_wait: f32,
    /// +0x08: the time to the next bubble of the burst.
    pub bubble_wait: f32,
    /// +0x0C: the bubbles left in the burst.
    pub bubbles_left: u8,
    /// +0x0D: the burst comes from Kazooie's mouth \[O1: 0 and 1\].
    pub from_kazooie: bool,
    pub mode: BubbleMode, // +0x0E [O2]
    /// +0x0F: the bubbles sound \[O1: the setter stores the argument's low byte\].
    pub sounds_on: u8,
    /// +0x10, +0x14: the fractions of the trail's two counts (the second count is computed and unused).
    pub trail_remainder: f32,
    pub second_remainder: f32,
}

/// T2. How the bubbles come (+0x0E) \[O2: the setter stores the argument's low byte\].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct BubbleMode(pub u8);
impl BubbleMode {
    /// 1: random bursts from either mouth (the init's).
    pub const RANDOM: Self = Self(1);
    /// 2: every burst from Kazooie's mouth.
    pub const KAZOOIE: Self = Self(2);
    /// 3: one bubble at every wait.
    pub const SINGLE: Self = Self(3);
    /// 4: no bubbles (the trail's mode); leaving it clears the timers.
    pub const OFF: Self = Self(4);
}
