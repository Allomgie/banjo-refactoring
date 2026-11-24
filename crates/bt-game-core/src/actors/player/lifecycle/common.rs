//! The common block of a player (`CommonState`), its tables and functions.
//!
//! Declared by wave 4c's step K0-D as an empty file; the plan `4c/g2/common.md` fills it in
//! its own step (nothing is ported here yet).

use crate::actors::player::TransformationId;
use bt_core::math::vec3::Vec3;

/// The common block (+0xA0, 0x58 bytes; +0x51 to +0x53 and +0x56, +0x57 are padding \[O10\]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CommonState {
    /// +0x00: where the last hit came from.
    pub hit_origin: Vec3,
    /// +0x0C: what the player talks to (`bs/talk`).
    pub talk_target: Vec3,
    /// +0x18: where a throw aims (the interface's `hand_over_to` stores it).
    pub throw_target: Vec3,
    /// +0x24: the wading boots' time, stored by the interrupt 0x1B.
    pub boots_time: f32,
    /// +0x28: the transformation the drone's transform state changes to \[O1: the byte as stored\].
    pub wanted_transformation: u8,
    pub transformation: TransformationId, // +0x29
    /// +0x2A: the first person's character \[O1: 4d's index\].
    pub first_person_character: u8,
    /// +0x2B: the kind of the last hit \[O1: the bounce and the spin test 3\].
    pub hit_kind: u8,
    /// +0x2C: where the player was last stable.
    pub last_stable_position: Vec3,
    /// +0x38: how far the slip on a slope has built up, 0 to 1 (4c-4's `slip`, Q-4c4-13).
    pub slip: f32,
    /// +0x3C: the player casts its shadow (0 while riding or in the first person) \[O1\].
    pub casts_shadow: u8,
    /// +0x3D: holds the slip for one update (no caller stores it; the update clears it) \[O1\].
    pub slip_hold: u8,
    /// +0x3E: the pair joined again (the init, the rejoin interrupt and the torpedo store 1;
    /// nothing reads it) \[O1\].
    pub rejoined: u8,
    /// +0x3F: the first person was entered by the hit reaction or by the first-person state
    /// itself (P) \[O1\].
    pub first_person_by_interrupt: u8,
    /// +0x40: the time until the next hurt sound may play.
    pub hurt_sound_cooldown: f32,
    /// +0x44: the actor id of the jiggy the player dances with.
    pub dance_jiggy: i32,
    /// +0x48: the height a fall started at; +0x4C: the height of the last update.
    pub fall_start_height: f32,
    pub last_height: f32,
    pub footing: Footing, // +0x50
    /// +0x54: others may push the player; +0x55: the player pushes others (group 1's
    /// `ParkedMember::pushable`, `pushes_others`) \[O1\].
    pub pushable: u8,
    pub pushes_others: u8,
}

/// Whether the player was last on the ground or in the air (the byte +0x50) [O2: closed; the
/// init stores 0, the update 1 or 2].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(u8)]
pub enum Footing {
    #[default]
    Unknown = 0,
    Supported = 1,
    Airborne = 2,
}
