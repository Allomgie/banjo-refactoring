//! The knockback block (`Knockback`) and its functions.
//!
//! Declared by wave 4c's step K0-D as an empty file; the plan `4c/g4/collision_knockback.md` fills it in
//! its own step (nothing is ported here yet).

pub mod reaction;
pub mod spin_out;

use crate::actors::framework::markers::MarkerId;

/// T2. +0x28.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Knockback {
    pub duration: f32,
    pub landing_duration: f32,
    pub flight_time: f32,
    pub phase: KnockbackPhase,
    pub mode: u8,
    pub attacker: Option<MarkerId>,
    pub saved_gravity: f32,
    pub saved_terminal: f32,
    pub gravity: f32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct KnockbackPhase(pub u8);
