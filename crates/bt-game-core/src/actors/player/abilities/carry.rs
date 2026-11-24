//! The carried item (`Carry`).
//!
//! Declared by wave 4c's step K0-D as an empty file; the plan `4c/g6/shoes.md` fills it in
//! its own step (nothing is ported here yet).

use crate::actors::framework::markers::MarkerId;

/// U2 T2. +0x9C (0x10 bytes).
pub struct Carry {
    pub height: f32,
    pub yaw_offset: f32,
    pub held: Option<MarkerId>,
    pub kept: bool,
}
