//! The dust (`Dust`).
//!
//! Declared by wave 4c's step K0-D as an empty file; the plan `4c/g5/breath_and_dust.md` fills it in
//! its own step (nothing is ported here yet).

/// T3. The dust (0xC bytes).
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Dust {
    pub mode: DustMode, // +0x00 [O2]
    /// +0x04: the side of the next puff: 0 and 1 for `puff_alternating`, 0 to 2 for `puff_cycle` (one counter).
    pub phase: i32,
    /// +0x08: the skid puff's side, 0 to 2.
    pub skid_side: u8,
    /// +0x09: the trail's side, 0 and 1 (the update's third case is never reached).
    pub trail_side: u8,
}

/// T4. The dust's mode \[O2: the setter stores any value; the switch knows 1 to 3\].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct DustMode(pub i32);
impl DustMode {
    /// 1: no dust; the component off.
    pub const OFF: Self = Self(1);
    /// 2: a trail of puffs (step timer 8 paces it).
    pub const TRAIL: Self = Self(2);
    /// 3: the component on, the update does nothing.
    pub const IDLE: Self = Self(3);
}
