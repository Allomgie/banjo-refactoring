//! The common block of a player (`CommonState`), its tables and functions.
//!
//! This step (4c K0-a) ports the block's accessors: the getters [`CommonState::transformation`]
//! (`func_800A3274`), [`CommonState::hit_origin`] (`func_800A32C4`), [`CommonState::hit_kind`]
//! (`func_800A32EC`), [`CommonState::pushable`] (`func_800A3354`), [`CommonState::pushes_others`]
//! (`func_800A3360`), [`CommonState::casts_shadow`] (`func_800A336C`), [`CommonState::slip`]
//! (`func_800A3378`) and [`CommonState::first_person_by_interrupt`] (`func_800A3404`); the
//! setters [`CommonState::set_hit_origin`] (`func_800A34AC`), [`CommonState::set_hit_kind`]
//! (`func_800A34CC`), [`CommonState::set_throw_target`] (`func_800A3514`),
//! [`CommonState::set_wanted_transformation`] (`func_800A3538`),
//! [`CommonState::set_first_person_by_interrupt`] (`func_800A3544`),
//! [`CommonState::set_push_switches`] (`func_800A38F0`), [`CommonState::set_rejoined`]
//! (`func_800A3904`) and [`CommonState::set_boots_time`] (`func_800A391C`); and
//! [`CommonState::reset_slip`] (`func_800A380C`). The rest of the block's functions belong to
//! later steps. [`pair_together`] (`func_800A3304`) is here too, ahead of its step, because the
//! moves' conditions call it (no unit test: a `PartyWorld` mock has about seventy methods and the
//! stub macros are private to `actors::framework`; the oracle covers it).
//!
//! Equivalence decisions:
//!
//! * A byte setter stores the low byte of its `int` (O1, `as u8`); a getter hands the byte out as
//!   it is.
//! * The vector setters of the original (`func_800A34F0`, `func_800A3514`) and the float setter
//!   (`func_800A391C`) read their argument from the register of the second argument (\[D\]: the
//!   callers are K&R); the port takes it explicitly.
//! * [`CommonState::slip`] keeps the multiplication by the converted 1.5 (`1.5 as u32` is 1) that
//!   the original does (R-4.5a).

use crate::actors::player::abilities::egg_selection::EggOptions;
use crate::actors::player::party::PartyWorld;
use crate::actors::player::{PartyMode, Player, TransformationId};
use bt_core::math::float::truncate_to_u32;
use bt_core::math::vec3::Vec3;
use bt_render::animation::AnimationEvaluator;

/// The common block (+0xA0, 0x58 bytes; +0x51 to +0x53 and +0x56, +0x57 are padding \[O10\]).
#[derive(Clone, Copy, Debug, PartialEq, Default)]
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

/// Whether Banjo and Kazooie are together: the party's mode is 1. The player is not used.
#[doc(alias = "func_800A3304")]
pub fn pair_together<W: PartyWorld>(world: &mut W) -> bool {
    world.party_mode() == PartyMode::TOGETHER
}

impl<W: AnimationEvaluator> Player<W> {
    /// Makes the player a transformation (`func_800A3410`; the byte takes the low byte of the id
    /// \[O1\]). Leaving Banjo (0xA) clears the egg selection's "no cycle" option and the
    /// appearance's "Banjo alone" switch; entering Banjo sets both; Banjo to Banjo clears and
    /// sets again (the same end state).
    #[doc(alias = "func_800A3410")]
    pub fn set_transformation(&mut self, id: i32) {
        let banjo = |player: &mut Self, on: bool| {
            player.egg_selection.set_option(EggOptions::NO_CYCLE, on);
            player.appearance.set_banjo_alone(i32::from(on));
        };
        if self.common.transformation() == TransformationId::BANJO {
            banjo(self, false);
        }
        self.common.transformation = TransformationId(id as u8);
        if self.common.transformation() == TransformationId::BANJO {
            banjo(self, true);
        }
    }
}

impl CommonState {
    /// What the player is at the moment.
    #[doc(alias = "func_800A3274")]
    pub fn transformation(&self) -> TransformationId {
        self.transformation
    }

    /// Where the last hit came from.
    #[doc(alias = "func_800A32C4")]
    pub fn hit_origin(&self) -> Vec3 {
        self.hit_origin
    }

    /// The kind of the last hit.
    #[doc(alias = "func_800A32EC")]
    pub fn hit_kind(&self) -> u8 {
        self.hit_kind
    }

    /// Whether others may push the player.
    #[doc(alias = "func_800A3354")]
    pub fn pushable(&self) -> u8 {
        self.pushable
    }

    /// Whether the player pushes others.
    #[doc(alias = "func_800A3360")]
    pub fn pushes_others(&self) -> u8 {
        self.pushes_others
    }

    /// Whether the player casts its shadow.
    #[doc(alias = "func_800A336C")]
    pub fn casts_shadow(&self) -> u8 {
        self.casts_shadow
    }

    /// How far the slip on a slope has built up: the field times the original's `(unsigned) 1.5`,
    /// which is 1.
    #[doc(alias = "func_800A3378")]
    pub fn slip(&self) -> f32 {
        self.slip * truncate_to_u32(1.5) as f32
    }

    /// Whether the first person was entered by the hit reaction or by its own state.
    #[doc(alias = "func_800A3404")]
    pub fn first_person_by_interrupt(&self) -> u8 {
        self.first_person_by_interrupt
    }

    /// Sets where the last hit came from.
    #[doc(alias = "func_800A34AC")]
    pub fn set_hit_origin(&mut self, origin: &Vec3) {
        self.hit_origin = *origin;
    }

    /// Sets the kind of the last hit (the low byte).
    #[doc(alias = "func_800A34CC")]
    pub fn set_hit_kind(&mut self, value: i32) {
        self.hit_kind = value as u8;
    }

    /// Sets where a throw aims.
    #[doc(alias = "func_800A3514")]
    pub fn set_throw_target(&mut self, target: &Vec3) {
        self.throw_target = *target;
    }

    /// Sets the transformation the drone's transform state changes to (the low byte).
    #[doc(alias = "func_800A3538")]
    pub fn set_wanted_transformation(&mut self, value: i32) {
        self.wanted_transformation = value as u8;
    }

    /// Sets whether the first person was entered by an interrupt (the low byte).
    #[doc(alias = "func_800A3544")]
    pub fn set_first_person_by_interrupt(&mut self, value: i32) {
        self.first_person_by_interrupt = value as u8;
    }

    /// Resets the slip to its start value.
    #[doc(alias = "func_800A380C")]
    pub fn reset_slip(&mut self) {
        self.slip = 0.98;
    }

    /// Sets whether others may push the player and whether it pushes others.
    #[doc(alias = "func_800A38F0")]
    pub fn set_push_switches(&mut self, pushable: u8, pushes_others: u8) {
        self.pushable = pushable;
        self.pushes_others = pushes_others;
    }

    /// Sets whether the pair joined again.
    #[doc(alias = "func_800A3904")]
    pub fn set_rejoined(&mut self, value: u8) {
        self.rejoined = value;
    }

    /// Sets the wading boots' time.
    #[doc(alias = "func_800A391C")]
    pub fn set_boots_time(&mut self, time: f32) {
        self.boots_time = time;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn common() -> CommonState {
        CommonState {
            hit_origin: Vec3::new(1.0, 2.0, 3.0),
            talk_target: Vec3::ZERO,
            throw_target: Vec3::ZERO,
            boots_time: 0.0,
            wanted_transformation: 0,
            transformation: TransformationId::BANJO,
            first_person_character: 0,
            hit_kind: 0,
            last_stable_position: Vec3::ZERO,
            slip: 0.5,
            casts_shadow: 1,
            slip_hold: 0,
            rejoined: 0,
            first_person_by_interrupt: 0,
            hurt_sound_cooldown: 0.0,
            dance_jiggy: 0,
            fall_start_height: 0.0,
            last_height: 0.0,
            footing: Footing::Unknown,
            pushable: 1,
            pushes_others: 1,
        }
    }

    #[test]
    fn the_byte_setters_store_the_low_byte() {
        let mut common = common();
        common.set_hit_kind(0x1_03);
        common.set_wanted_transformation(-1);
        common.set_first_person_by_interrupt(0x100);
        assert_eq!(common.hit_kind(), 3);
        assert_eq!(common.wanted_transformation, 0xFF);
        assert_eq!(common.first_person_by_interrupt(), 0);
    }

    #[test]
    fn the_vectors_and_the_float_are_stored_as_given() {
        let mut common = common();
        assert_eq!(common.hit_origin(), Vec3::new(1.0, 2.0, 3.0));
        common.set_hit_origin(&Vec3::new(4.0, 5.0, 6.0));
        common.set_throw_target(&Vec3::new(7.0, 8.0, 9.0));
        common.set_boots_time(2.5);
        assert_eq!(common.hit_origin(), Vec3::new(4.0, 5.0, 6.0));
        assert_eq!(common.throw_target, Vec3::new(7.0, 8.0, 9.0));
        assert_eq!(common.boots_time, 2.5);
    }

    #[test]
    fn the_slip_resets_to_its_literal_and_reads_back_unchanged() {
        let mut common = common();
        assert_eq!(common.slip(), 0.5);
        common.reset_slip();
        assert_eq!(common.slip(), 0.98);
    }

    #[test]
    fn the_switches_and_the_rejoin_byte_are_plain_bytes() {
        let mut common = common();
        common.set_push_switches(0, 7);
        common.set_rejoined(9);
        assert_eq!((common.pushable(), common.pushes_others()), (0, 7));
        assert_eq!(common.rejoined, 9);
        assert_eq!(common.casts_shadow(), 1);
        assert_eq!(common.transformation(), TransformationId::BANJO);
    }
}
