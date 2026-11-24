//! The knockback block (`Knockback`) and its functions.
//!
//! Declared by wave 4c's step K0-D; the plan `4c/g4/collision_knockback.md` fills it in step by step.
//! Step K0-b (core, level 0) ported the setter of the attacker (`babounce_entrypoint_7`); the rest is
//! the plan's rest.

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

impl Knockback {
    /// Stores the marker that hit the player (`babounce_entrypoint_7`).
    #[doc(alias = "babounce_entrypoint_7")]
    pub fn set_attacker(&mut self, attacker: Option<MarkerId>) {
        self.attacker = attacker;
    }
}
