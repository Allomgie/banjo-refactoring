//! The ledge mode.
//!
//! Declared by wave 4c's step K0-D; the plan `4c/g4/movement_physics.md` fills it in step by step.
//! Step K0-b (core, level 0) ported `bamoveledge_entrypoint_1` (leave) and `bamoveledge_entrypoint_2`
//! (enter), which do nothing; the rest is the plan's rest.

/// Leaves the mode: the original does nothing (`bamoveledge_entrypoint_1`; kept as the entry point,
/// the mode change calls it).
#[doc(alias = "bamoveledge_entrypoint_1")]
pub fn leave_ledge() {}

/// Enters the mode: the original does nothing (`bamoveledge_entrypoint_2`; kept as the entry point).
#[doc(alias = "bamoveledge_entrypoint_2")]
pub fn enter_ledge() {}
