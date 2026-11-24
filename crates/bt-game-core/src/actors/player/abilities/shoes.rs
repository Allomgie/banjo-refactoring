//! The shoes (`Shoes`) and the claw clamber boots' wall walk.
//!
//! Declared by wave 4c's step K0-D as an empty file; the plan `4c/g6/shoes.md` fills it in
//! its own step (nothing is ported here yet).

use crate::actors::player::PlayerSlot;
use crate::actors::player::ShoesMode;

/// U2 T1. +0x10C (0x18 bytes).
pub struct Shoes<W> {
    pub time: f32,
    pub mode: ShoesMode,
    pub alarm_muted: u8,
    pub on_change: Option<fn(&mut W, PlayerSlot, ShoesMode, ShoesMode)>,
    pub on_update: Option<fn(&mut W, PlayerSlot, ShoesMode)>,
    pub clamber_kind: u8,
    pub grip: f32,
}
