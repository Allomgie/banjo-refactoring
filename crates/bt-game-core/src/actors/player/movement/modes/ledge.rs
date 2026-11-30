//! The ledge mode.
//!
//! Declared by wave 4c's step K0-D; the plan `4c/g4/movement_physics.md` fills it in step by step.
//! Step K0-b (core, level 0) ported `bamoveledge_entrypoint_1` (leave) and `bamoveledge_entrypoint_2`
//! (enter), which do nothing; the rest of the plan (wave 4c, `g4/movement_physics`) ports the step
//! (`bamoveledge_entrypoint_3`). `bamoveledge_entrypoint_0` (the size of the block at +0xCC) is dropped
//! with the block (plan F9).

use crate::actors::player::movement::physics::Physics;
use bt_core::math::vec3;

/// Leaves the mode: the original does nothing (`bamoveledge_entrypoint_1`; kept as the entry point,
/// the mode change calls it).
#[doc(alias = "bamoveledge_entrypoint_1")]
pub fn leave_ledge() {}

/// Enters the mode: the original does nothing (`bamoveledge_entrypoint_2`; kept as the entry point).
#[doc(alias = "bamoveledge_entrypoint_2")]
pub fn enter_ledge() {}

impl<W> Physics<W> {
    /// The frame's step of the ledge: the work position moves on with the velocity
    /// (`bamoveledge_entrypoint_3`).
    #[doc(alias = "bamoveledge_entrypoint_3")]
    pub fn ledge_step(&mut self, delta: f32) {
        let mut position = self.work_position();
        let mut step = self.velocity();
        vec3::scale_assign(&mut step, delta);
        vec3::add_assign(&mut position, &step);
        self.set_work_position(&position);
    }
}
