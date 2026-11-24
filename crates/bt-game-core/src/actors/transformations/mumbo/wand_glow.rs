//! The glow at Mumbo's wand (`WandGlow`).
//!
//! Declared by wave 4c's step K0-D as an empty file; the plan `4d/INTERFACE.md` fills it in
//! its own step (nothing is ported here yet).

use crate::actors::framework::markers::MarkerId;
use bt_core::math::vec3::Vec3;

/// T9. +0x148, `BaWandGlow` (0x14 bytes, `ba/wandglow.c`): the glow at Mumbo's wand. Owner: group T2; no other user.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct WandGlow {
    pub position: Vec3, // +0x00
    /// +0x0C: the glow actor \[O4: one test, NULL; O14: the marker, not a pointer\].
    pub glow: Option<MarkerId>,
    /// +0x10 [O1: a `bool`; the writers store 0 or 1, the one reader tests it].
    pub wanted: bool,
}
