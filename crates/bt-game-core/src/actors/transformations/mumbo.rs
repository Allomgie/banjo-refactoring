//! Mumbo's wand sparkles (`MumboForm`).
//!
//! Declared by wave 4c's step K0-D as an empty file; the plan `4d/INTERFACE.md` fills it in
//! its own step (nothing is ported here yet).

pub mod spells;
pub mod states;
pub mod wand_glow;

/// T4. +0xD0 (8 bytes, `ba/mum.c`): Mumbo's wand sparkles. Owner: group T2; no other user.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MumboForm {
    pub unknown_00: u32, // +0x00: no access found in `ba/mum.c`
    /// +0x04: 0.0 is off (the test of the update).
    pub intensity: f32,
}
