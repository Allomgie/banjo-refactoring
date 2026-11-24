//! The thrust mode.
//!
//! Declared by wave 4c's step K0-D; the plan `4c/g4/movement_physics.md` fills it in step by step.
//! Step K0-b (core, level 0) ported `bamovethrust_entrypoint_0` (leave: nothing) and
//! `bamovethrust_entrypoint_1` (enter); the rest is the plan's rest.

use crate::actors::player::movement::physics::ThrustMove;

/// Leaves the mode: the original does nothing (`bamovethrust_entrypoint_0`; kept as the entry point,
/// the mode change calls it).
#[doc(alias = "bamovethrust_entrypoint_0")]
pub fn leave_thrust() {}

impl ThrustMove {
    /// Enters the mode: the drag, the spare factor and the speed are 1 (`bamovethrust_entrypoint_1`).
    #[doc(alias = "bamovethrust_entrypoint_1")]
    pub fn enter(&mut self) {
        self.speed = 1.0;
        self.drag = 1.0;
        self.spare_factor = 1.0;
    }
}
