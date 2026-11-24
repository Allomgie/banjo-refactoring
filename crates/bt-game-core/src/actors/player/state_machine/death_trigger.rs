//! The death trigger (`DeathTrigger`).
//!
//! Declared by wave 4c's step K0-D as an empty file; the plan `4c/g3/control.md` fills it in
//! its own step (nothing is ported here yet).

/// control T2. +0x4C, 1 byte.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct DeathTrigger {
    pub state: DeathTriggerState,
}

/// control T2. The byte of the block +0x4C \[O2: closed, the four writers store literals\].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
#[repr(u8)]
pub enum DeathTriggerState {
    #[default]
    Released = 0,
    Idle = 1,
    AwaitingCutsceneEnd = 2,
    Fired = 3,
}
