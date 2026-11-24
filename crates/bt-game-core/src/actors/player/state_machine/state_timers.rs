//! The ten state timers (`StateTimers`).
//!
//! Declared by wave 4c's step K0-D as an empty file; the plan `4c/g3/timers.md` fills it in
//! its own step (nothing is ported here yet).

use crate::actors::player::PlayerStateTimerId;

/// timers T1. +0x3C, 0x78 bytes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StateTimers {
    pub timers: [StateTimer; PlayerStateTimerId::COUNT],
}

/// timers T1. One state timer (0xC bytes).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StateTimer {
    pub now: f32,                 // +0x00
    pub previous: f32,            // +0x04
    pub holds_while_hidden: bool, // +0x08 [O1]
}
