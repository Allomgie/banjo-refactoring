//! The pitch (`Pitch`).
//!
//! Declared by wave 4c's step K0-D as an empty file; the plan `4c/g4/movement_pose.md` fills it in
//! its own step (nothing is ported here yet).

/// T3. +0xDC.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pitch {
    pub angle: f32,
    pub ideal: f32,
    pub limit: f32,
    pub rate: f32,
}
