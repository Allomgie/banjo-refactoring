//! What a player hands over to the next map.
//!
//! Provenance: `core2/1E78170.c` (the hand-over record `D_80127040` to `D_80127083`), plan
//! `4c/g2/handover.md` F1. This step (4c K0-a) ports the record's 21 accessors of the plan's 28
//! (the rest are the other steps' or are the reset/free functions, which need world traits).
//!
//! Equivalence decisions:
//! - The record is one field per global; the byte setters store the low byte of the `int`/`u32`
//!   they get (`as u8`), `func_8009EAE8` stores the low half of its argument (`as i16`), and the
//!   getter of the ride sign-extends the `s16` (C1).
//! - Typed ids narrow the oracle domain (`TransformationId`, `Arrival` are bytes): the spec draws
//!   the byte's whole domain.
//! - `func_8009EADC` is declared `int` without a `return` (the plan's D): the port returns
//!   nothing; no caller reads the value.

use crate::actors::player::TransformationId;

/// T34. The player's hand-over (`D_80127040` to `D_80127083`; game state, all zero at boot).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PlayerHandover {
    /// `D_80127040`, `D_80127044`: the wading boots' and the turbo trainers' time left.
    pub boots_time: f32,
    pub trainers_time: f32,
    /// `D_80127048`: the time left of the unlimited eggs.
    pub egg_time: f32,
    /// `D_8012704C`: the transformation the next player starts as \[O1: the byte as stored\].
    pub transformation: u8,
    /// `D_80127068`: the statue state's value (`bs/statue`).
    pub statue_value: f32,
    /// `D_8012706C`: the clockwork Kazooie's value (`ba/bykaz`).
    pub clockwork_value: f32,
    /// `D_80127070`: the talon torpedo's time (`ba/kaztorpedo`; Q-4c6-14).
    pub torpedo_time: f32,
    pub arrival: Arrival, // D_80127074
    /// `D_80127075`: the first person was on when the player left (the free stores it) \[O1\].
    pub first_person_mark: u8,
    /// `D_80127076`: the shoes' mode at the free (`_bashoes_entrypoint_1`) \[O1: group 6's mode\].
    pub shoes_mode: u8,
    /// `D_80127077`: Mumbo's spell runs (`bs/mum/cast`) \[O1\].
    pub mumbo_casting: u8,
    /// `D_80127078`: the egg kind (group 6's `EggKind` as a byte).
    pub egg: u8,
    /// `D_8012707C`: the actor the player rides (`bs/ride`; the setter's argument is unsigned).
    pub ride_actor: i16,
    /// `D_80127080`: the backpack was occupied (`ba/packctrl`) \[O1\].
    pub backpack_occupied: i32,
}

/// How the player arrives in the next map (`D_80127074`) [O2: a newtype; the setters store
/// the literals 1 to 7 and the readers compare 2 and 5].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Arrival(pub u8);
impl Arrival {
    /// The game's reset.
    pub const NONE: Self = Self(0);
    /// The free of a controlled player (`func_8009E880`), and the spawn's clockwork switch.
    pub const PLAIN: Self = Self(1);
    /// In shoes, or in a state with the trait 0x40: the spawn turns the player round.
    pub const TURNED: Self = Self(2);
    /// The free in the movement classes 0x12, 0x13, 0x14 and the bee in class 9 (handover.md §4).
    pub const CLASS_18: Self = Self(3);
    pub const BEE_CLASS_9: Self = Self(4);
    /// Read by `ba/data` (form_data); no setter of the game stores it.
    pub const DATA_5: Self = Self(5);
    pub const CLASS_19: Self = Self(6);
    pub const CLASS_20: Self = Self(7);
}

impl PlayerHandover {
    /// The transformation the next player starts as.
    #[doc(alias = "func_8009E958")]
    pub fn transformation(&self) -> TransformationId {
        TransformationId(self.transformation)
    }

    /// Stores the transformation's byte.
    #[doc(alias = "func_8009E9D8")]
    pub fn set_transformation(&mut self, transformation: TransformationId) {
        self.transformation = transformation.0;
    }

    /// The egg kind, as the byte stored.
    #[doc(alias = "func_8009E964")]
    pub fn egg(&self) -> u8 {
        self.egg
    }

    /// Stores the low byte of the egg kind.
    #[doc(alias = "func_8009E9E4")]
    pub fn set_egg(&mut self, egg: u32) {
        self.egg = egg as u8;
    }

    /// The time left of the unlimited eggs.
    #[doc(alias = "func_8009E970")]
    pub fn egg_time(&self) -> f32 {
        self.egg_time
    }

    #[doc(alias = "func_8009E9F0")]
    pub fn set_egg_time(&mut self, time: f32) {
        self.egg_time = time;
    }

    /// The wading boots' time left.
    #[doc(alias = "func_8009E97C")]
    pub fn boots_time(&self) -> f32 {
        self.boots_time
    }

    /// The turbo trainers' time left.
    #[doc(alias = "func_8009E988")]
    pub fn trainers_time(&self) -> f32 {
        self.trainers_time
    }

    #[doc(alias = "func_8009EB0C")]
    pub fn set_trainers_time(&mut self, time: f32) {
        self.trainers_time = time;
    }

    /// The first person was on when the player left.
    #[doc(alias = "func_8009E994")]
    pub fn first_person_mark(&self) -> u8 {
        self.first_person_mark
    }

    /// Stores the low byte of the mark.
    #[doc(alias = "func_8009EB18")]
    pub fn set_first_person_mark(&mut self, mark: i32) {
        self.first_person_mark = mark as u8;
    }

    /// The talon torpedo's time.
    #[doc(alias = "func_8009EA88")]
    pub fn torpedo_time(&self) -> f32 {
        self.torpedo_time
    }

    #[doc(alias = "func_8009EA08")]
    pub fn set_torpedo_time(&mut self, time: f32) {
        self.torpedo_time = time;
    }

    /// Whether Mumbo's spell runs, as the byte stored.
    #[doc(alias = "func_8009EA20")]
    pub fn mumbo_casting(&self) -> u8 {
        self.mumbo_casting
    }

    /// How the player arrives in the next map.
    #[doc(alias = "func_8009EA4C")]
    pub fn arrival(&self) -> Arrival {
        self.arrival
    }

    #[doc(alias = "func_8009EAD0")]
    pub fn set_arrival(&mut self, arrival: Arrival) {
        self.arrival = arrival;
    }

    /// The backpack was occupied.
    #[doc(alias = "func_8009EA58")]
    pub fn backpack_occupied(&self) -> i32 {
        self.backpack_occupied
    }

    #[doc(alias = "func_8009EADC")]
    pub fn set_backpack_occupied(&mut self, occupied: i32) {
        self.backpack_occupied = occupied;
    }

    /// The actor the player rides, sign-extended from its half word.
    #[doc(alias = "func_8009EA64")]
    pub fn ride_actor(&self) -> i32 {
        i32::from(self.ride_actor)
    }

    /// Stores the low half of the actor.
    #[doc(alias = "func_8009EAE8")]
    pub fn set_ride_actor(&mut self, actor: u32) {
        self.ride_actor = actor as i16;
    }

    /// The shoes' mode at the free, as the byte stored.
    #[doc(alias = "func_8009EA70")]
    pub fn shoes_mode(&self) -> u8 {
        self.shoes_mode
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn byte_setters_store_the_low_byte() {
        let mut record = PlayerHandover::default();
        record.set_egg(0x1FF);
        record.set_first_person_mark(0x100);
        assert_eq!(record.egg(), 0xFF);
        assert_eq!(record.first_person_mark(), 0);
        record.set_first_person_mark(-1);
        assert_eq!(record.first_person_mark(), 0xFF);
    }

    #[test]
    fn ride_stores_the_low_half_and_reads_it_signed() {
        let mut record = PlayerHandover::default();
        record.set_ride_actor(0x18000);
        assert_eq!(record.ride_actor(), -0x8000);
        record.set_ride_actor(0xFFFF);
        assert_eq!(record.ride_actor(), -1);
        record.set_ride_actor(0x7FFF);
        assert_eq!(record.ride_actor(), 0x7FFF);
    }

    #[test]
    fn each_setter_reaches_its_own_getter_only() {
        let mut record = PlayerHandover::default();
        record.set_transformation(TransformationId(7));
        record.set_arrival(Arrival::TURNED);
        record.set_trainers_time(2.5);
        record.set_egg_time(1.5);
        record.set_torpedo_time(0.5);
        record.set_backpack_occupied(-3);
        assert_eq!(record.transformation(), TransformationId(7));
        assert_eq!(record.arrival(), Arrival::TURNED);
        assert_eq!(
            (
                record.trainers_time(),
                record.egg_time(),
                record.torpedo_time()
            ),
            (2.5, 1.5, 0.5)
        );
        assert_eq!(
            (record.boots_time(), record.egg(), record.shoes_mode()),
            (0.0, 0, 0)
        );
        assert_eq!(record.backpack_occupied(), -3);
    }
}
