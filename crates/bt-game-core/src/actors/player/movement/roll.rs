//! The roll (`Roll`).
//!
//! Declared by wave 4c's step K0-D as an empty file; the plan `4c/g4/movement_pose.md` fills it in
//! its own step (nothing is ported here yet).

/// T2. +0xF4 (`BaRoll`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Roll {
    pub angle: f32,
    pub ideal: f32,
    pub limit: f32,
    pub rate: f32,
}
