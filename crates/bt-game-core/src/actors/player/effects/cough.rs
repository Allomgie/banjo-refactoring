//! The cough (`Cough`).
//!
//! Declared by wave 4c's step K0-D as an empty file; the plan `4c/g5/sounds.md` fills it in
//! its own step (nothing is ported here yet).

/// T4. The cough (`BaCough`, 8 bytes).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cough {
    pub state: CoughState, // +0x00 [O2]
    /// +0x04: the time to the next cough.
    pub wait: f32,
}

/// T5. The cough's state \[O2: the setter stores the argument's low byte; 0 to 2 are passed\].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CoughState(pub u8);
impl CoughState {
    pub const RESET: Self = Self(0);
    pub const OFF: Self = Self(1);
    pub const ON: Self = Self(2);
}
