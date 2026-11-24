//! The water state (`WaterState`).
//!
//! Declared by wave 4c's step K0-D as an empty file; the plan `4c/g4/movement_ground.md` fills it in
//! its own step (nothing is ported here yet).

/// T2. +0x150.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct WaterState {
    pub below: u8,
    pub dived: u8,
    pub contact: u8,
    pub surface_offset: f32,
    pub float_depth: f32,
    pub saved_surface_offset: f32,
    pub saved_float_depth: f32,
}
