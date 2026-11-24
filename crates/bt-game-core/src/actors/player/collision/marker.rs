//! The player's marker (`PlayerMarker`) and its handlers.
//!
//! Declared by wave 4c's step K0-D as an empty file; the plan `4c/g4/collision_contact.md` fills it in
//! its own step (nothing is ported here yet).

use crate::actors::framework::markers::MarkerId;

/// T1. The player's marker (+0x0C).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PlayerMarker {
    pub marker: Option<MarkerId>,
    pub carried_item: i32,
    pub sphere_radii: [i32; 3],
    pub hit_sphere: Option<u8>,
}
