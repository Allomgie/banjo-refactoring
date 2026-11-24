//! The talon torpedo (`TalonTorpedo`).
//!
//! Declared by wave 4c's step K0-D as an empty file; the plan `4c/g6/shoes.md` fills it in
//! its own step (nothing is ported here yet).

use bt_audio::sfx::SourceId;

/// U2 T3. +0xB0 (0x20 bytes).
pub struct TalonTorpedo {
    pub tail_bend: f32,
    pub tail_bend_target: f32,
    pub body_bend: f32,
    pub mode: u8,
    pub time_left: f32,
    pub spin_angle: f32,
    pub spin_rate: f32,
    pub motor_sound: SourceId,
}
