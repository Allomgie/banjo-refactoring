//! Flight (`Flight`).
//!
//! Declared by wave 4c's step K0-D as an empty file; the plan `4c/g4/movement_flight.md` fills it in
//! its own step (nothing is ported here yet).

// ---------------------------------------------------------------- movement_flight
/// T1. +0x8C.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Flight {
    pub climb_bias: f32,
    pub wing_pitch: f32,
    pub fast: u8,
    pub wing_sound: Option<SfxHandle>,
    pub unlimited_feathers: bool,
}

/// 4b `bt_audio::sfx`'s handle (a byte; 0 is none).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SfxHandle(pub core::num::NonZeroU8);
