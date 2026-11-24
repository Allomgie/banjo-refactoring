//! The traction override (`TractionOverride`).
//!
//! Declared by wave 4c's step K0-D as an empty file; the plan `4c/g4/movement_physics.md` fills it in
//! its own step (nothing is ported here yet).

/// T6 (+0x74).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TractionOverride {
    pub enabled: [u8; 5],
    pub factors: [f32; 5],
}
