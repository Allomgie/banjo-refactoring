//! What a player hands over to the next map.
//!
//! Provenance: `core2/1E78170.c` (the hand-over record `D_80127040` to `D_80127083`), plan
//! `4c/g2/handover.md` F1 to F7: all 35 functions. Step K0-a ported the record's 21 accessors; the
//! rest (this step) adds the other 7 accessors, the reset of a freed player
//! ([`PlayerHandover::reset_for_free`]), the resets of a new session and a new game
//! ([`reset_for_session`], [`reset_for_game`]), the shoes' reset
//! ([`PlayerHandover::clear_shoe_times`]), the level's empty entry ([`level_entered`]) and the
//! game flag of the dragon Kazooie ([`is_dragon_kazooie`], [`set_dragon_kazooie`]).
//!
//! Equivalence decisions:
//! - The record is one field per global; the byte setters store the low byte of the `int`/`u32`
//!   they get (`as u8`), `func_8009EAE8` stores the low half of its argument (`as i16`), and the
//!   getter of the ride sign-extends the `s16` (C1).
//! - Typed ids narrow the oracle domain (`TransformationId`, `Arrival` are bytes): the spec draws
//!   the byte's whole domain.
//! - `func_8009EADC` and `func_8009EAAC` are declared `int` without a `return` (the plan's D): the
//!   port returns nothing; no caller reads the value.
//! - The resets that call other subsystems go through the world: the ability resets and the
//!   game flag through [`ProgressWorld`], the session's starting transformation and the starting
//!   abilities through the narrow [`HandoverWorld`] (the original's `func_800D3B60` and
//!   `func_800C6E60`, which no service trait carried yet).
//! - `func_8009E9A0` is an empty function the level's entry still calls; it is kept (C5).
//! - The padding bytes `D_80127079` to `D_8012707B` have no reader and no writer: no field (O10).

use crate::actors::player::{PlayersState, TransformationId};
use crate::subsystems::progress::{GameFlag, ProgressWorld};

/// The game flag of the dragon Kazooie (`FLAG_3EC_ABILITY_DRAGON_KAZOOIE`).
const DRAGON_KAZOOIE: GameFlag = GameFlag(0x3EC);

/// What the resets of the hand-over ask of other subsystems and no other service trait carries.
pub trait HandoverWorld {
    /// `func_800C6E60` (4b-4's `Progress::grant_starting_abilities`). Learns and marks used the
    /// abilities a new game starts with.
    fn grant_starting_abilities(&mut self);
    /// `func_800D3B60` (`core2/1EAD060.c`). The transformation the session starts a game as: the
    /// byte `D_8012B3F3`.
    fn session_start_transformation(&mut self) -> TransformationId;
}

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

    #[doc(alias = "func_8009E9FC")]
    pub fn set_boots_time(&mut self, time: f32) {
        self.boots_time = time;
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

    /// The clockwork Kazooie's value.
    #[doc(alias = "func_8009EA14")]
    pub fn clockwork_value(&self) -> f32 {
        self.clockwork_value
    }

    #[doc(alias = "func_8009EA94")]
    pub fn set_clockwork_value(&mut self, value: f32) {
        self.clockwork_value = value;
    }

    /// The statue state's value.
    #[doc(alias = "func_8009EA7C")]
    pub fn statue_value(&self) -> f32 {
        self.statue_value
    }

    #[doc(alias = "func_8009EB00")]
    pub fn set_statue_value(&mut self, value: f32) {
        self.statue_value = value;
    }

    /// Whether Mumbo's spell runs, as the byte stored.
    #[doc(alias = "func_8009EA20")]
    pub fn mumbo_casting(&self) -> u8 {
        self.mumbo_casting
    }

    /// Stores the low byte of the casting flag.
    #[doc(alias = "func_8009EAA0")]
    pub fn set_mumbo_casting(&mut self, casting: i32) {
        self.mumbo_casting = casting as u8;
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

    /// Stores the low byte of the shoes' mode.
    #[doc(alias = "func_8009EAF4")]
    pub fn set_shoes_mode(&mut self, mode: u32) {
        self.shoes_mode = mode as u8;
    }

    /// The free of a player: it arrives plain, as the first transformation, with no first person
    /// mark and no time left on the boots, the trainers and the eggs.
    #[doc(alias = "func_8009E880")]
    pub fn reset_for_free(&mut self) {
        self.arrival = Arrival::PLAIN;
        self.first_person_mark = 0;
        self.transformation = 1;
        self.boots_time = 0.0;
        self.trainers_time = 0.0;
        self.egg_time = 0.0;
    }

    /// Ends the time left on the boots and the trainers.
    #[doc(alias = "func_8009E9A8")]
    pub fn clear_shoe_times(&mut self) {
        self.set_boots_time(0.0);
        self.set_trainers_time(0.0);
    }

    /// The stores of a new game, in the original's order: the transformation the session starts
    /// as, then every other field but the ride (the caller sets it last).
    fn begin_new_game(&mut self, transformation: TransformationId) {
        self.set_transformation(transformation);
        self.boots_time = 0.0;
        self.trainers_time = 0.0;
        self.egg_time = 0.0;
        self.backpack_occupied = 0;
        self.arrival = Arrival::NONE;
        self.first_person_mark = 0;
        self.shoes_mode = 0;
        self.mumbo_casting = 0;
        self.egg = 1;
        self.statue_value = 0.0;
        self.clockwork_value = 0.0;
        self.torpedo_time = 0.0;
    }
}

/// A new session: the abilities' reset hook (empty in the game, kept as the entry).
#[doc(alias = "func_8009E8B4")]
pub fn reset_for_session<W: ProgressWorld>(world: &mut W) {
    world.abilities_hook();
}

/// A new game: the starting abilities, then the whole record (the session's transformation, the
/// times, the counters, the egg kind 1), the dragon Kazooie off, and last the ride through its
/// setter. The flag's call sits between the stores and the ride (O7).
#[doc(alias = "func_8009E8D4")]
pub fn reset_for_game<W: PlayersState + ProgressWorld + HandoverWorld>(world: &mut W) {
    world.grant_starting_abilities();
    let transformation = world.session_start_transformation();
    world.players_mut().handover.begin_new_game(transformation);
    world.clear_progress_flag(DRAGON_KAZOOIE);
    world.players_mut().handover.set_ride_actor(0);
}

/// The level's entry. The original does nothing and the level still calls it.
#[doc(alias = "func_8009E9A0")]
pub fn level_entered<W>(_world: &mut W) {}

/// Whether Kazooie is a dragon (a game flag).
#[doc(alias = "func_8009EA2C")]
pub fn is_dragon_kazooie<W: ProgressWorld>(world: &mut W) -> bool {
    world.progress_flag(DRAGON_KAZOOIE)
}

/// Stores the raw value of the dragon Kazooie's flag.
#[doc(alias = "func_8009EAAC")]
pub fn set_dragon_kazooie<W: ProgressWorld>(world: &mut W, value: i32) {
    world.store_progress_flag(DRAGON_KAZOOIE, value);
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

    #[test]
    fn the_free_resets_arrival_transformation_and_times() {
        let mut record = PlayerHandover {
            boots_time: 3.0,
            trainers_time: 4.0,
            egg_time: 5.0,
            transformation: 9,
            arrival: Arrival::TURNED,
            first_person_mark: 1,
            torpedo_time: 6.0,
            ..PlayerHandover::default()
        };
        record.reset_for_free();
        assert_eq!(record.arrival(), Arrival::PLAIN);
        assert_eq!(record.transformation(), TransformationId(1));
        assert_eq!((record.first_person_mark(), record.boots_time()), (0, 0.0));
        assert_eq!((record.trainers_time(), record.egg_time()), (0.0, 0.0));
        assert_eq!(record.torpedo_time(), 6.0);
    }

    #[test]
    fn the_shoes_reset_keeps_the_rest() {
        let mut record = PlayerHandover {
            boots_time: 1.0,
            trainers_time: 2.0,
            egg_time: 3.0,
            ..PlayerHandover::default()
        };
        record.clear_shoe_times();
        assert_eq!((record.boots_time, record.trainers_time), (0.0, 0.0));
        assert_eq!(record.egg_time, 3.0);
    }

    #[test]
    fn a_new_game_starts_with_egg_kind_one_and_the_given_transformation() {
        let mut record = PlayerHandover {
            backpack_occupied: -1,
            shoes_mode: 3,
            mumbo_casting: 1,
            statue_value: 2.0,
            clockwork_value: 3.0,
            torpedo_time: 4.0,
            ride_actor: 5,
            ..PlayerHandover::default()
        };
        record.begin_new_game(TransformationId(7));
        let expected = PlayerHandover {
            transformation: 7,
            egg: 1,
            ride_actor: 5,
            ..PlayerHandover::default()
        };
        assert_eq!(record, expected);
    }

    #[test]
    fn the_new_setters_store_their_own_fields() {
        let mut record = PlayerHandover::default();
        record.set_boots_time(1.5);
        record.set_clockwork_value(2.5);
        record.set_statue_value(3.5);
        record.set_mumbo_casting(0x1FF);
        record.set_shoes_mode(0x100);
        assert_eq!(
            (
                record.boots_time(),
                record.clockwork_value(),
                record.statue_value()
            ),
            (1.5, 2.5, 3.5)
        );
        assert_eq!((record.mumbo_casting(), record.shoes_mode()), (0xFF, 0));
    }
}
