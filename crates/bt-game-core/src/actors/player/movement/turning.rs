//! The turn control (`TurnControl`).
//!
//! Declared by wave 4c's step K0-D as an empty file; the plan `4c/g4/movement_pose.md` fills it in
//! its own step (nothing is ported here yet).

use crate::actors::player::TurnMode;

/// T4. +0xFC.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TurnControl {
    pub mode: TurnMode,
    pub threshold: f32,
}
