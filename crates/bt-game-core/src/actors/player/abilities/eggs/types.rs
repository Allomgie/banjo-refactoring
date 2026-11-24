//! The table of the egg kinds (`EggTypes`).
//!
//! Declared by wave 4c's step K0-D as an empty file; the plan `4c/g6/eggs.md` fills it in
//! its own step (nothing is ported here yet).

use crate::actors::player::EggKind;

/// T4. The egg table (`gc/egg`).
pub struct EggTypes {
    pub rows: Vec<EggTypeRow>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EggTypeRow {
    pub marker_id: i16,
    pub selection_sound: i16,
    pub actor_id: i16,
    pub jingle: i16,
    pub kind: EggKind,
    pub item: u8,
    pub ability: u8,
    pub hit_kind: u8,
    pub sparkle_colour: u8,
}
