//! The egg spawn (`EggSpawn`) and the launch ways.
//!
//! Declared by wave 4c's step K0-D as an empty file; the plan `4c/g6/first_person.md` fills it in
//! its own step (nothing is ported here yet).

use crate::actors::player::EggKind;
use bt_core::math::vec3::Vec3;

/// U3 T5. +0x70 (0x28 bytes).
#[derive(Default)]
pub struct EggSpawn {
    pub origin: Vec3,
    pub position: Vec3,
    pub velocity: Vec3,
    pub kind: EggKind,
}
