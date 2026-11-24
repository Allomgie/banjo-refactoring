//! The hit spline.
//!
//! Declared by wave 4c's step K0-D; the plan `4c/g4/collision_contact.md` fills it in step by step.
//! Step K0-b (core, level 0) ported the two entry points that do nothing (`bahitspline_entrypoint_1`,
//! `_2`); the push out is the plan's rest.

/// Enters the collision mode 10 (the hit spline): the original does nothing
/// (`bahitspline_entrypoint_1`; kept as the entry point, the mode setter calls it).
#[doc(alias = "bahitspline_entrypoint_1")]
pub fn enter_hit_spline() {}

/// The update of the collision mode 10: the original does nothing (`bahitspline_entrypoint_2`; the
/// mode's work is in its leave function).
#[doc(alias = "bahitspline_entrypoint_2")]
pub fn update_hit_spline() {}
