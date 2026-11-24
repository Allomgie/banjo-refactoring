//! The turn control (`TurnControl`).
//!
//! Declared by wave 4c's step K0-D; the plan `4c/g4/movement_pose.md` fills it in step by step.
//! Step K0-b (core, level 0) ported the turn mode setter (`func_8009D2D8`); the rest is the plan's rest.

use crate::actors::player::TurnMode;

/// T4. +0xFC.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct TurnControl {
    pub mode: TurnMode,
    pub threshold: f32,
}

impl TurnControl {
    /// Chooses how the stick turns the player (any value is stored; the update does nothing for one it
    /// does not know).
    #[doc(alias = "func_8009D2D8")]
    pub fn set_mode(&mut self, mode: TurnMode) {
        self.mode = mode;
    }
}
