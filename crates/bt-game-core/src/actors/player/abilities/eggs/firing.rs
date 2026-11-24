//! The egg fire (`EggFire`).
//!
//! Declared by wave 4c's step K0-D as an empty file; the plan `4c/g6/first_person.md` fills it in
//! its own step (nothing is ported here yet).

use crate::actors::player::EggKind;

/// U3 T4. +0x6C (0x14 bytes).
pub struct EggFire {
    pub cooldown: f32,
    pub burst_count: i32,
    pub state: EggFireState,
    pub requested: bool,
    pub kind: EggKind,
    pub kind_sounds: u8,
    pub launch_sounds: u8,
    pub sound_timer_running: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EggFireState(pub i32);
