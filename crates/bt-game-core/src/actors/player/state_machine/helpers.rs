//! The helpers of the states (`StateHelpers`): decisions, modes, turning, music.
//!
//! Declared by wave 4c's step K0-D as an empty file; the plan `4c/g3/helpers.md` fills it in
//! its own step (nothing is ported here yet).

/// helpers T1. +0x12C, 4 bytes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct StateHelpers {
    /// +0x00: cleared by the init; no reader in the game.
    pub spare: u32,
}
