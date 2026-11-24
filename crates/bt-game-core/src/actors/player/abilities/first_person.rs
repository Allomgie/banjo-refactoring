//! The first-person control (`FirstPerson`).
//!
//! Declared by wave 4c's step K0-D as an empty file; the plan `4c/g6/first_person.md` fills it in
//! its own step (nothing is ported here yet).

use crate::actors::player::FirstPersonMode;
use bt_core::math::vec3::Vec3;

/// U3 T1. +0x90 (0x1C bytes).
pub struct FirstPerson {
    pub options: FirstPersonOptions,
    pub fixed_angles: Vec3,
    pub mode: FirstPersonMode,
    pub follows_body: u8,
    pub eggs_blocked: u8,
    pub allowed: u8,
    pub view: FirstPersonView,
    pub aim_armed: bool,
    pub aim_entered: u8,
    pub field_of_view: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FirstPersonOptions(pub u32);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum FirstPersonView {
    None = 0,
    Look = 1,
    EggAim = 2,
}
