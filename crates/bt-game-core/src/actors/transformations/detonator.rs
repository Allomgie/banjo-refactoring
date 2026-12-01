//! The detonator's pulse (`DetonatorPulse`).
//!
//! Declared by wave 4c's step K0-D as an empty file; the plan `4d/INTERFACE.md` fills it in
//! its own step (nothing is ported here yet).

pub mod states;

/// T5. +0xE8 (0xC bytes, `ba/pulse.c`): the detonator's pulse. Owner: group T1; no other user.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DetonatorPulse {
    /// +0x00 [O1: a `bool`; the three writers store 0 or 1 and the one reader tests it].
    pub descending: bool,
    pub period: f32, // +0x04
    pub value: f32,  // +0x08
}
