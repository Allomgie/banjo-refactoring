//! The respawn records and their state machine (`core2/1EE06E0.c`): wave 4a,
//! group 2 (`spawn_respawn.md` T6). **Step K0-D declares the records, the
//! kind's respawn table and the pool**; **step K0-g2 ports the leaf
//! functions** (below); the rest of the state machine (acquire, the five
//! states, `set_respawn_state`) is the unit's rest.
//!
//! Ported here (step K0-g2):
//!
//! - [`RespawnRecords::release`] and [`release_respawn`]
//!   (`func_80106EE0`): the actor gives its record back to the pool and
//!   forgets its id. [`release_respawn`] replaces the stage-F bridge method
//!   `PendingFramework::release_respawn`, which the manager called.
//! - [`RespawnRecords::of_actor`] and [`RespawnRecords::of_actor_mut`]
//!   (`func_80106F30`): the actor's record, `None` for an actor without one.
//! - [`respawn_table`] (`func_80107388`): the respawn table of the actor's
//!   kind. The plan's `respawn_entry` (the table's entry of a state, with
//!   `func_801073F8` and `func_801073AC`) is the step K1's.
//! - [`respawn_delay`] (`func_80107A80`): the wait before an actor of the
//!   level respawns.
//!
//! Equivalence decisions:
//!
//! - **\[E\]** The pool is `Option<FreeListPool<RespawnRecord>>`
//!   (`D_80136F00`, NULL before the set-up and after the tear-down). The
//!   original passes the pointer on without a test, so a record id with no
//!   pool is a read through NULL: the port panics ("the respawn pool
//!   exists"). A record id at or past the pool's capacity is an access
//!   beside the block: the port panics ("a respawn record id lies inside
//!   the pool"). Both are latent: the id is stored by the pool's own
//!   allocation (DEVIATIONS, glitch candidates).
//! - **\[E\]** The original clears the ten id bits of the actor's
//!   components word with a mask of its upper halfword; the port stores
//!   `None` through
//!   [`ComponentFlags::set_respawn_record`](super::flags::ComponentFlags::set_respawn_record),
//!   the same ten bits.
//! - **\[E\]** `func_80107A80` reads the level `D_8012762C` as a global;
//!   the port takes it as an argument (the caller reads
//!   `SceneWorld::current_level`). The original subtracts 15 first and
//!   switches on the result; levels below 15 reach the default, as in the
//!   port's `match` on the level itself.
//! - **\[A\]** The records of the pool that a record id names are those
//!   `acquire` handed out; nothing else writes the id bits of an actor's
//!   components word.

use super::array::{Actor, ActorIndex};
use super::kind::actor_info;
use super::kit::audio::SoundDesc;
use super::world::{ActorWorld, Framework};
use bt_core::collections::FreeListPool;
use bt_core::math::vec3::ShortVec3;

/// The slots the pool starts with (`freelist_new(0x18, 0xC)`); the pool
/// grows.
pub const RESPAWN_POOL_INITIAL: i32 = 12;

/// The number of states a respawn table has an entry for.
pub const RESPAWN_STATES: usize = 5;

/// The most points one burst takes from the actor's volumes (R-4.11: the
/// original's buffer holds twenty).
pub const BURST_POINTS: usize = 20;

/// The state of a respawn record (+0x0A; O2: a newtype, the values pass
/// through and the switch has other paths).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RespawnState(pub i16);

impl RespawnState {
    /// 0: the actor is alive.
    pub const ALIVE: RespawnState = RespawnState(0);
    /// 1: the actor relocates to its home.
    pub const RELOCATING: RespawnState = RespawnState(1);
    /// 2: the actor vanishes.
    pub const VANISHING: RespawnState = RespawnState(2);
    /// 3: the actor waits to return.
    pub const WAITING: RespawnState = RespawnState(3);
    /// 4: the actor returns.
    pub const RETURNING: RespawnState = RespawnState(4);
}

/// The record's word at +0x0C: the actor's home territory. Bits 31 to 20 are
/// the group, bits 19 to 8 the volume; bits 7 to 0 stay in the word (O3).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HomeTerritory(pub u32);

impl HomeTerritory {
    /// The territory group, bits 31 to 20.
    pub fn group(self) -> u32 {
        self.0 >> 20
    }

    /// Stores the group: its low twelve bits.
    pub fn set_group(&mut self, group: u32) {
        self.0 = (self.0 & 0x000F_FFFF) | (group & 0xFFF) << 20;
    }

    /// The territory volume, bits 19 to 8.
    pub fn volume(self) -> u32 {
        (self.0 >> 8) & 0xFFF
    }

    /// Stores the volume: its low twelve bits.
    pub fn set_volume(&mut self, volume: u32) {
        self.0 = (self.0 & !(0xFFF << 8)) | (volume & 0xFFF) << 8;
    }
}

/// A respawn record, 0x18 bytes in the original. The padding bytes travel
/// with the record (the snapshot copies the whole record, O10).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RespawnRecord {
    /// The wait, then the return's delay, in seconds (+0x00).
    pub timer: f32,
    /// Where the actor's home is, in whole units (+0x04).
    pub home: ShortVec3,
    /// The record's state (+0x0A).
    pub state: RespawnState,
    /// The home territory (+0x0C).
    pub home_territory: HomeTerritory,
    /// Two bytes the original leaves alone (+0x10).
    pub padding: [u8; 2],
    /// The actor's home yaw (+0x12).
    pub home_yaw: i16,
    /// The next volume of the particle burst (+0x14).
    pub burst_cursor: i16,
    /// Two bytes the original leaves alone (+0x16).
    pub tail_padding: [u8; 2],
}

/// The options of a respawn table's entry (+0x02).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RespawnOptions(pub i16);

impl RespawnOptions {
    /// The actor stays active.
    pub const STAYS_ACTIVE: RespawnOptions = RespawnOptions(1);
    /// The state starts no particle burst.
    pub const NO_BURST: RespawnOptions = RespawnOptions(2);
    /// The actor keeps its presence.
    pub const KEEPS_PRESENCE: RespawnOptions = RespawnOptions(4);

    /// Whether any bit of the option is set.
    pub fn has(self, option: RespawnOptions) -> bool {
        self.0 & option.0 != 0
    }
}

/// One entry of a kind's respawn table (ROM content of the kind): the
/// animation index the state plays and its options.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RespawnEntry {
    /// The animation entry the state starts (+0x00).
    pub animation: i16,
    /// The entry's options (+0x02).
    pub options: RespawnOptions,
}

/// A kind's respawn table: one entry per state.
pub type RespawnTable = [RespawnEntry; RESPAWN_STATES];

/// A kind's respawn table: its place in [`RespawnRecords::tables`] (O14).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct RespawnTableRef(pub u16);

/// The initialised data of `core2/1EE06E0.c` (ROM content, loaded at run
/// time by the loader of `bt_game`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RespawnData {
    /// The sound the vanish plays (`D_801244F0`).
    pub vanish_sound: SoundDesc,
    /// The sound the return plays (`D_801244FC`).
    pub return_sound: SoundDesc,
    /// The particle burst's set-up script (`D_80124508`).
    pub burst_setup: Vec<i16>,
    /// The particle burst's script (`D_80124538`).
    pub burst_particle: Vec<i16>,
}

/// The respawn records (`D_80136F00`), the map's delay factor
/// (`D_80136F10`) and the kinds' tables. A field of `Framework`
/// (`respawns`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RespawnRecords {
    /// The pool of records; `None` before `init` and after `free` (the
    /// original's NULL pointer).
    pub pool: Option<FreeListPool<RespawnRecord>>,
    /// The map's delay factor (`D_80136F10`); starts at 0.0.
    pub delay_factor: f32,
    /// The kinds' respawn tables, by [`RespawnTableRef`].
    pub tables: Vec<RespawnTable>,
    /// The initialised data.
    pub data: RespawnData,
}

impl RespawnRecords {
    /// The pool, which the original reads without a test.
    fn pool(&self) -> &FreeListPool<RespawnRecord> {
        self.pool.as_ref().expect("the respawn pool exists")
    }

    /// The slot of the actor's record, `None` for an actor without one.
    /// The slot lies inside the pool.
    fn slot_of(&self, actor: &Actor) -> Option<i32> {
        let id = i32::from(actor.components.respawn_record()?.0.get());
        assert!(
            id < i32::from(self.pool().capacity()),
            "a respawn record id lies inside the pool"
        );
        Some(id)
    }

    /// The actor's respawn record, `None` for an actor without one.
    ///
    /// # Panics
    ///
    /// If the actor has a record and the pool is absent, or the id lies
    /// outside the pool (the original computes the address of the record
    /// without a test, and its callers read it).
    #[doc(alias = "func_80106F30")]
    pub fn of_actor(&self, actor: &Actor) -> Option<&RespawnRecord> {
        let slot = self.slot_of(actor)?;
        Some(self.pool().at(slot))
    }

    /// The actor's respawn record, to change it ([`of_actor`](Self::of_actor)).
    ///
    /// # Panics
    ///
    /// As [`of_actor`](Self::of_actor).
    #[doc(alias = "func_80106F30")]
    pub fn of_actor_mut(&mut self, actor: &Actor) -> Option<&mut RespawnRecord> {
        let slot = self.slot_of(actor)?;
        Some(
            self.pool
                .as_mut()
                .expect("the respawn pool exists")
                .at_mut(slot),
        )
    }

    /// Gives the actor's record back to the pool (it becomes the next slot
    /// to be handed out) and clears the actor's record id. An actor without
    /// a record is left alone.
    ///
    /// # Panics
    ///
    /// As [`of_actor`](Self::of_actor).
    #[doc(alias = "func_80106EE0")]
    pub fn release(&mut self, actor: &mut Actor) {
        let Some(slot) = self.slot_of(actor) else {
            return;
        };
        self.pool
            .as_mut()
            .expect("the respawn pool exists")
            .erase(slot);
        actor.components.set_respawn_record(None);
    }
}

/// Releases the respawn record of an actor of the array
/// ([`RespawnRecords::release`]); the manager calls it when it releases an
/// actor's components. Replaces the bridge method
/// `PendingFramework::release_respawn`.
///
/// # Panics
///
/// As [`RespawnRecords::of_actor`], and if the actor does not exist.
#[doc(alias = "func_80106EE0")]
pub fn release_respawn(framework: &mut Framework, actor: ActorIndex) {
    let Framework {
        actors, respawns, ..
    } = framework;
    respawns.release(actors.get_mut(actor));
}

/// The respawn table of the actor's kind (+0x44 of its descriptor), `None`
/// for a kind without one. One `kind_info` call, as the original calls the
/// kind's getter once.
///
/// # Panics
///
/// If the actor has no kind.
#[doc(alias = "func_80107388")]
pub fn respawn_table<W: ActorWorld>(world: &mut W, actor: ActorIndex) -> Option<RespawnTableRef> {
    actor_info(world, actor).respawn
}

/// How long, in seconds, an actor of the level waits before it respawns
/// (the original reads the level from `D_8012762C`; the caller passes
/// `SceneWorld::current_level`). The levels 15 and 18 to 25 have a delay of
/// their own; every other level (16, 17, 26, those above and those below 15)
/// waits 30 seconds.
#[doc(alias = "func_80107A80")]
pub fn respawn_delay(level: u8) -> f32 {
    match level {
        15 => 28.0,
        16 => 30.0,
        18 => 26.0,
        19 => 40.0,
        20 => 24.0,
        21 => 22.0,
        22 => 20.0,
        23 => 18.0,
        24 => 16.5,
        25 => 14.0,
        _ => 30.0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_five_states_are_numbered_from_zero() {
        let states = [
            RespawnState::ALIVE,
            RespawnState::RELOCATING,
            RespawnState::VANISHING,
            RespawnState::WAITING,
            RespawnState::RETURNING,
        ];
        for (number, state) in states.iter().enumerate() {
            assert_eq!(usize::try_from(state.0), Ok(number));
        }
        assert_eq!(states.len(), RESPAWN_STATES);
    }

    #[test]
    fn the_home_territory_is_a_group_and_a_volume() {
        let territory = HomeTerritory(0xABCD_EF12);
        assert_eq!(territory.group(), 0xABC);
        assert_eq!(territory.volume(), 0xDEF);
        assert_eq!(HomeTerritory(0xFF).group(), 0);
        assert_eq!(HomeTerritory(0xFFF0_00FF).volume(), 0);
        let mut territory = HomeTerritory(u32::MAX);
        territory.set_group(0x123);
        assert_eq!(territory.0, 0x123F_FFFF);
        territory.set_group(0xFFFF_F456);
        assert_eq!(territory.group(), 0x456, "the low twelve bits");
        let mut territory = HomeTerritory(u32::MAX);
        territory.set_volume(0x123);
        assert_eq!(territory.0, 0xFFF1_23FF);
        territory.set_volume(0xFFFF_F456);
        assert_eq!(territory.volume(), 0x456);
        assert_eq!(territory.0 >> 20, 0xFFF);
        assert_eq!(territory.0 & 0xFF, 0xFF, "bits 7 to 0 stay");
    }

    #[test]
    fn an_option_is_a_bit_of_the_entry() {
        let options =
            RespawnOptions(RespawnOptions::STAYS_ACTIVE.0 | RespawnOptions::KEEPS_PRESENCE.0);
        assert!(options.has(RespawnOptions::STAYS_ACTIVE));
        assert!(options.has(RespawnOptions::KEEPS_PRESENCE));
        assert!(!options.has(RespawnOptions::NO_BURST));
        assert!(!RespawnOptions(0).has(RespawnOptions::NO_BURST));
        assert_eq!(
            [
                RespawnOptions::STAYS_ACTIVE.0,
                RespawnOptions::NO_BURST.0,
                RespawnOptions::KEEPS_PRESENCE.0
            ],
            [1, 2, 4]
        );
    }

    #[test]
    fn the_records_start_without_a_pool_and_with_delay_factor_zero() {
        let records = RespawnRecords::default();
        assert!(records.pool.is_none());
        assert_eq!(records.delay_factor, 0.0);
        assert_eq!(RESPAWN_POOL_INITIAL, 12);
        assert_eq!(BURST_POINTS, 20);
    }

    use crate::actors::framework::array::Actor;
    use crate::actors::framework::components::RespawnId;
    use crate::actors::framework::kind::{ActorInfo, KindRef};
    use crate::actors::framework::world::ActorWorld;

    /// A pool of `capacity` slots, the head included, whose slot `i` holds
    /// a record with the timer `i`.
    fn pool_of(capacity: i32) -> FreeListPool<RespawnRecord> {
        let mut pool = FreeListPool::<RespawnRecord>::new(capacity - 1);
        for slot in 1..capacity {
            pool.at_mut(slot).timer = slot as f32;
        }
        pool
    }

    fn actor_with_record(id: u16) -> Actor {
        let mut actor = Actor::default();
        actor.components.set_respawn_record(RespawnId::from_raw(id));
        actor
    }

    #[test]
    fn a_record_goes_back_to_the_front_of_the_free_chain() {
        let mut records = RespawnRecords {
            pool: Some(pool_of(13)),
            ..RespawnRecords::default()
        };
        // Slots 1 and 2 are in use: the chain starts at 3.
        let pool = records.pool.as_mut().unwrap();
        pool.slots[0].next_free = 3;
        let mut actor = actor_with_record(2);
        records.release(&mut actor);
        let pool = records.pool.as_ref().unwrap();
        assert_eq!(pool.slots[0].next_free, 2, "the head names the new slot");
        assert_eq!(pool.slots[2].next_free, 3, "which links to the old head");
        assert_eq!(actor.components.respawn_record(), None);
        // The record itself is left in the slot.
        assert_eq!(pool.at(2).timer, 2.0);
    }

    #[test]
    fn releasing_clears_only_the_ten_id_bits() {
        let mut records = RespawnRecords {
            pool: Some(pool_of(13)),
            ..RespawnRecords::default()
        };
        let mut actor = actor_with_record(7);
        actor.components.0 |= 0xC00F_FFFF;
        actor.components.0 |= 0x0FF0_0000 & !(0x3FF << 20);
        let before = actor.components.0;
        records.release(&mut actor);
        assert_eq!(actor.components.0, before & !(0x3FF << 20));
    }

    #[test]
    fn an_actor_without_a_record_releases_nothing() {
        let mut records = RespawnRecords::default();
        let mut actor = Actor::default();
        actor.components.0 = 0xC00F_FFFF;
        records.release(&mut actor);
        assert_eq!(actor.components.0, 0xC00F_FFFF);
        assert!(records.pool.is_none(), "no pool is needed to release none");
        assert!(records.of_actor(&actor).is_none());
        assert!(records.of_actor_mut(&actor).is_none());
    }

    #[test]
    fn the_record_of_an_actor_is_its_slot() {
        let mut records = RespawnRecords {
            pool: Some(pool_of(13)),
            ..RespawnRecords::default()
        };
        for id in [1u16, 2, 12] {
            let actor = actor_with_record(id);
            assert_eq!(records.of_actor(&actor).unwrap().timer, f32::from(id));
            records.of_actor_mut(&actor).unwrap().state = RespawnState(i16::try_from(id).unwrap());
            assert_eq!(
                records.pool.as_ref().unwrap().at(i32::from(id)).state.0,
                id as i16
            );
        }
    }

    #[test]
    #[should_panic(expected = "the respawn pool exists")]
    fn a_record_id_without_a_pool_is_a_read_through_null() {
        let mut actor = actor_with_record(1);
        RespawnRecords::default().release(&mut actor);
    }

    #[test]
    #[should_panic(expected = "a respawn record id lies inside the pool")]
    fn a_record_id_past_the_pool_is_an_access_beside_the_block() {
        let records = RespawnRecords {
            pool: Some(pool_of(13)),
            ..RespawnRecords::default()
        };
        let _ = records.of_actor(&actor_with_record(13));
    }

    #[test]
    fn the_bridge_function_releases_the_record_of_an_actor_of_the_array() {
        let mut framework = Framework::default();
        framework.actors.init();
        let first = framework.actors.push();
        let second = framework.actors.push();
        *framework.actors.get_mut(second) = actor_with_record(5);
        framework.respawns.pool = Some(pool_of(13));
        release_respawn(&mut framework, first);
        assert_eq!(
            framework.respawns.pool.as_ref().unwrap().slots[0].next_free,
            1
        );
        release_respawn(&mut framework, second);
        let pool = framework.respawns.pool.as_ref().unwrap();
        assert_eq!(pool.slots[0].next_free, 5);
        assert_eq!(pool.slots[5].next_free, 1, "the old head");
        assert_eq!(
            framework.actors.get(second).components.respawn_record(),
            None
        );
    }

    struct KindWorld {
        framework: Framework,
        infos: Vec<ActorInfo<KindWorld>>,
    }

    impl ActorWorld for KindWorld {
        unreached_actor_world!("the unit tests of respawn");
        fn framework(&self) -> &Framework {
            &self.framework
        }
        fn framework_mut(&mut self) -> &mut Framework {
            &mut self.framework
        }
        fn kind_info(&mut self, kind: KindRef) -> &ActorInfo<Self> {
            &self.infos[usize::from(kind.0)]
        }
    }

    #[test]
    fn the_respawn_table_is_the_kinds() {
        let with = ActorInfo {
            respawn: Some(RespawnTableRef(7)),
            ..ActorInfo::default()
        };
        let mut world = KindWorld {
            framework: Framework::default(),
            infos: vec![ActorInfo::default(), with],
        };
        world.framework.actors.init();
        for kind in [0u16, 1] {
            let actor = world.framework.actors.push();
            world.framework.actors.get_mut(actor).kind = Some(KindRef(kind));
            let expected = (kind == 1).then_some(RespawnTableRef(7));
            assert_eq!(respawn_table(&mut world, actor), expected);
        }
    }

    #[test]
    #[should_panic(expected = "the actor has a kind")]
    fn the_respawn_table_of_an_actor_without_a_kind_is_a_call_through_null() {
        let mut world = KindWorld {
            framework: Framework::default(),
            infos: Vec::new(),
        };
        world.framework.actors.init();
        let actor = world.framework.actors.push();
        let _ = respawn_table(&mut world, actor);
    }

    #[test]
    fn each_level_waits_for_its_delay() {
        let delays = [
            (15, 28.0),
            (16, 30.0),
            (17, 30.0),
            (18, 26.0),
            (19, 40.0),
            (20, 24.0),
            (21, 22.0),
            (22, 20.0),
            (23, 18.0),
            (24, 16.5),
            (25, 14.0),
            (26, 30.0),
        ];
        for (level, delay) in delays {
            assert_eq!(respawn_delay(level), delay, "level {level}");
        }
        for level in (0..15).chain(27..=255) {
            assert_eq!(respawn_delay(level), 30.0, "level {level}");
        }
    }
}
