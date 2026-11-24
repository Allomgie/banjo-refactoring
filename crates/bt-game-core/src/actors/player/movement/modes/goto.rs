//! The goto mode.
//!
//! Declared by wave 4c's step K0-D; the plan `4c/g4/movement_physics.md` fills it in step by step.
//! Step K0-b (core, level 0) ported `bamovegoto_entrypoint_6` (enter) and `bamovegoto_entrypoint_12`
//! (the destination); the rest is the plan's rest.

use crate::actors::player::movement::physics::{GotoMove, GotoPhase};
use bt_core::math::vec3::Vec3;

impl<W> GotoMove<W> {
    /// Enters the mode: the walk is idle (phase 0; `bamovegoto_entrypoint_6`).
    #[doc(alias = "bamovegoto_entrypoint_6")]
    pub fn enter(&mut self) {
        self.phase = GotoPhase::Idle;
    }

    /// Sets the point the walk goes to (`bamovegoto_entrypoint_12`; the original's definition omits the
    /// vector it copies: the caller's second argument).
    #[doc(alias = "bamovegoto_entrypoint_12")]
    pub fn set_destination(&mut self, point: &Vec3) {
        self.destination = *point;
    }
}
