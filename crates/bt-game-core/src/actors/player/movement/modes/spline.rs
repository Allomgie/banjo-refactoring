//! The spline mode.
//!
//! Declared by wave 4c's step K0-D; the plan `4c/g4/movement_physics.md` fills it in step by step.
//! Step K0-b (core, level 0) ported `bamovespline_entrypoint_4` (on the path), `_5` (leave: nothing) and
//! `_7` (set the path); the rest is the plan's rest.

use crate::actors::player::movement::physics::{SplineMove, SplinePhase};

/// Leaves the mode: the original does nothing (`bamovespline_entrypoint_5`; kept as the entry point,
/// the mode change calls it).
#[doc(alias = "bamovespline_entrypoint_5")]
pub fn leave_spline() {}

impl SplineMove {
    /// Whether the movement follows the path (phase 4).
    #[doc(alias = "bamovespline_entrypoint_4")]
    pub fn on_path(&self) -> bool {
        self.phase == SplinePhase::Follow
    }

    /// Sets the path to move along (the identifier of 4b's paths).
    #[doc(alias = "bamovespline_entrypoint_7")]
    pub fn set_path(&mut self, path: i16) {
        self.path = path;
    }
}
