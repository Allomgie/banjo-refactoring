//! The van's block (`VanForm`).
//!
//! Declared by wave 4c's step K0-D as an empty file; the plan `4d/INTERFACE.md` fills it in
//! its own step (nothing is ported here yet).

use bt_audio::sfx::SourceId;

/// T8. +0x144, `BaVan` (0x18 bytes, `ba/van.c`): the van's wheels and engine. Owner: group T1; no other user.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct VanForm {
    pub steer: f32,        // +0x00
    pub target_steer: f32, // +0x04
    pub wheel_angle: f32,  // +0x08
    pub wheel_speed: f32,  // +0x0C
    /// +0x10: the engine's sound source \[O4: 0 is none\] (P2-122).
    pub engine_source: Option<SourceId>,
    pub engine_pitch: f32, // +0x14
}
