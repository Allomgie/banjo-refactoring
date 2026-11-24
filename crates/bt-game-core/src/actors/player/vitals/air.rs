//! The air meter under water (`AirMeter`).
//!
//! Declared by wave 4c's step K0-D as an empty file; the plan `4c/g2/air.md` fills it in
//! its own step (nothing is ported here yet).

/// The air (`D_8012B160`, 0x20 bytes; game state).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct AirMeter {
    /// +0x00: the waters entered. The original indexes it with "the timer is enabled" (0 or 1),
    /// not with a depth: an entry reads place 0, a nested entry writes place 1, a leave writes
    /// 9 into place 1; places 2 and 3 are written by the init only (air.md §7, Q-4c2-10).
    pub water_stack: [WaterType; 4],
    /// +0x08: leaves of water still to ignore after the air ran out.
    pub pending_leaves: i16,
    /// +0x0A: the meter's pieces at the last sound.
    pub last_display: i16,
    /// +0x0C: drowning \[O1\].
    pub drowning: u8,
    /// +0x10: the air kept over a map change.
    pub saved_air: f32,
    /// +0x14, +0x18: the drowning's interval and countdown; +0x1C: its interrupt.
    pub drown_interval: f32,
    pub drown_countdown: f32,
    pub drown_interrupt: i32,
}

/// A kind of water (`D_8011AA80`'s row) [O2: callers pass the literals 1 to 8; 9 marks a free
/// place of the stack; 0 is the air outside water].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct WaterType(pub i16);
impl WaterType {
    pub const NONE: Self = Self(0);
    pub const PLAIN: Self = Self(1);
    pub const EMPTY_SLOT: Self = Self(9);
}
