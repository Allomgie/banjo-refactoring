//! The spline mode.
//!
//! Declared by wave 4c's step K0-D; the plan `4c/g4/movement_physics.md` fills it in step by step.
//! Step K0-b (core, level 0) ported `bamovespline_entrypoint_4` (on the path), `_5` (leave: nothing) and
//! `_7` (set the path); the rest is the plan's rest.

use crate::actors::player::Player;
use crate::actors::player::movement::physics::{SplineMove, SplinePhase};
use bt_render::animation::AnimationEvaluator;

impl<W: AnimationEvaluator> Player<W> {
    /// Sets the spline mode's phase: resetting clears the end and side flags and the step;
    /// approaching remembers where the approach starts (`func_808000F4_bamovespline`).
    #[doc(alias = "func_808000F4_bamovespline")]
    pub fn set_spline_phase(&mut self, phase: SplinePhase) {
        let position = self.position.get();
        let spline = &mut self.physics.spline;
        match phase {
            SplinePhase::Reset => {
                spline.at_end = false;
                spline.side_flag = false;
                spline.step = 0.0;
            }
            SplinePhase::Approach => spline.approach_from = position,
            _ => {}
        }
        spline.phase = phase;
    }
}

impl<W: AnimationEvaluator> Player<W> {
    /// Enters the mode: the phase is cleared, then reset (`bamovespline_entrypoint_6`).
    #[doc(alias = "bamovespline_entrypoint_6")]
    pub fn enter_spline(&mut self) {
        self.physics.spline.phase = SplinePhase::Off;
        self.set_spline_phase(SplinePhase::Reset);
    }

    /// Leaves the path: the movement looks for the nearest parameter again
    /// (`bamovespline_entrypoint_8`).
    #[doc(alias = "bamovespline_entrypoint_8")]
    pub fn leave_path(&mut self) {
        self.set_spline_phase(SplinePhase::Find);
    }

    /// Follows the path from a progress (`bamovespline_entrypoint_9`).
    #[doc(alias = "bamovespline_entrypoint_9")]
    pub fn enter_path_at(&mut self, progress: f32) {
        self.physics.spline.progress = progress;
        self.set_spline_phase(SplinePhase::Follow);
    }
}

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
