//! The fifteen stepped timers (`StepTimers`).
//!
//! Declared by wave 4c's step K0-D as an empty file; the plan `4c/g3/timers.md` fills it in
//! its own step (nothing is ported here yet).

/// timers T2. +0x13C, 0x78 bytes: two arrays, as the original keeps them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StepTimers {
    pub now: [f32; StepTimers::COUNT],      // +0x00
    pub previous: [f32; StepTimers::COUNT], // +0x3C
}
impl StepTimers {
    pub const COUNT: usize = 15;
}
