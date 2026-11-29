//! The respawn records and their state machine (`core2/1EE06E0.c`): wave 4a,
//! group 2 (`spawn_respawn.md` T6). **Step K0-D declares the records, the
//! kind's respawn table and the pool**; **step K0-g2 ports the leaf
//! functions** (below); step K1 ports the state machine (acquire, the five
//! states, `set_respawn_state`); **step 4a-rest-respawn ports the rest** (its
//! section follows the equivalence decisions' list).
//!
//! Ported here (step K0-g2):
//!
//! - [`RespawnRecords::release`] and [`release_respawn`]
//!   (`func_80106EE0`): the actor gives its record back to the pool and
//!   forgets its id. [`release_respawn`] replaces the stage-F bridge method
//!   `PhysicsWorld::release_respawn`, which the manager called.
//! - [`RespawnRecords::of_actor`] and [`RespawnRecords::of_actor_mut`]
//!   (`func_80106F30`): the actor's record, `None` for an actor without one.
//! - [`respawn_table`] (`func_80107388`): the respawn table of the actor's
//!   kind. The plan's `respawn_entry` (the table's entry of a state, with
//!   `func_801073F8` and `func_801073AC`) is the step K1's.
//! - [`respawn_delay`] (`func_80107A80`): the wait before an actor of the
//!   level respawns.
//!
//! Ported here (step K1): [`RespawnRecords::record_home`] and [`record_home`]
//! (`func_80107200`), [`RespawnRecords::acquire`] (`func_80107320`),
//! [`acquire_respawn`] (`func_80106E88`), [`has_respawn_option`]
//! (`func_801073F8`), `announce_state` (`func_801073AC`), `begin_wait`
//! (`func_80107448`), `restore_home` (`func_8010754C`), `begin_return`
//! (`func_801075E4`), `begin_vanish` (`func_80107750`) and
//! [`set_respawn_state`] (`func_80107070`). The two updates the plan names
//! `update_return` and `update_relocation`, and the burst, are the rest's.
//!
//! Ported here (step 4a-rest-respawn, 13 functions of the TU):
//!
//! - [`RespawnRecords::init`] (`func_80106DF0`) and [`RespawnRecords::free`]
//!   (`func_80106E18`) replace the bridge methods
//!   `PhysicsWorld::init_respawns` and `free_respawns`;
//!   `func_80106E50` (the defragmentation) is dropped (D-20, PORTING_GUIDE
//!   §6.6): a pool of the port is a `Vec`, so there is nothing to move.
//! - [`update_respawn`] (`func_80106F70`) replaces
//!   `PhysicsWorld::update_respawn`; the helpers it calls are
//!   [`update_relocation`] (`func_80107858`), [`update_return`]
//!   (`func_80107784`), [`wait_elapsed`] (`func_801078AC`) and [`emit_burst`]
//!   (`func_801078DC`, with [`emit_burst_from`]; [`update_relocation_with`] and
//!   [`update_return_with`] take the burst as an argument, as `emit_burst_from`
//!   takes the volume function). The plan has them private;
//!   they are `pub` for the oracle's adapter, as `begin_wait` and the others
//!   of step K1-c3b.
//! - [`RespawnRecords::in_cycle`] (`func_801072A8`),
//!   [`RespawnRecords::is_returning`] (`func_801072E4`),
//!   [`RespawnRecords::home_of`] (`func_80107B70`) and
//!   [`RespawnRecords::delay_factor`] (`func_80107C00`) read the record or
//!   the factor.
//! - [`init_respawn_delay_factor`] (`func_80107BB0`) replaces
//!   `PhysicsWorld::init_respawn_delay`.
//!
//! Step K1-c3b compares the five state-machine functions with the original
//! (`spawn_respawn_state.toml`): `announce_state`, `restore_home`, `begin_wait`
//! and `begin_return` are `pub` for the oracle's adapter (the plan has them
//! private; `begin_vanish` was made `pub` the same way). No difference was found.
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
//!
//! Equivalence decisions of the rest:
//!
//! - **\[E\]** `func_80106DF0` makes the pool with `freelist_new(0x18, 0xC)`;
//!   the port's `FreeListPool::new(RESPAWN_POOL_INITIAL)` has the same
//!   `RESPAWN_POOL_INITIAL + 1` slots. `func_80106E18` frees a pool that
//!   exists and clears the pointer; the port drops the pool (the heap is
//!   Rust ownership, D-20).
//! - **\[E\]** `func_80106F70` reads the record's state with the record's
//!   address in hand and switches on it: 1 (relocating), 2 (vanishing), 3
//!   (waiting) and 4 (returning) act, every other value does nothing. A
//!   state change is [`set_respawn_state`], which reads the record again.
//!   An actor without a record is a read through NULL in the original (the
//!   offset +0xA of address 0): the port panics.
//! - **\[E\]** The wait's test for the players (`func_8010CAC0`, the
//!   sense's `player_within`) has the home as floats and the radius 200.
//!   The pool's record is the original's (`func_800EE88C` widens the three
//!   halfwords of the home).
//! - **\[E\]** `func_801078DC` fills a buffer of twenty points with the
//!   volume function of group 1 (`subaddievolume_entrypoint_0`, three points
//!   per volume), stores the cursor it left into the record before the first
//!   particle call (X2) and, with points, plays the set-up script on the move
//!   group's emitter and then the particle script from each point towards
//!   the point mirrored through a spot 40 units from the centre. The plan's
//!   `emit_burst` calls the volume function directly;
//!   [`emit_burst_from`] takes it as an argument, so that the oracle compares
//!   the burst with a stubbed volume function (the volume function has its own
//!   specification), and [`emit_burst`] is the one-line call with
//!   [`surface_points`].
//! - **\[E\]** `func_80107BB0` asks the cube grid for the node props with the
//!   id [`DELAY_PROP_ID`], at most [`DELAY_SEARCH_LIMIT`], through a pointer
//!   to a one-word local (the original would overwrite its frame with more
//!   than one result: \[A\] the search finds at most one; the port takes the
//!   first of the list). The factor is the node's scale
//!   (`gspropmarker_entrypoint_3`), 1.0 where nothing is found.
//! - **\[E\]** `update_return` sets the lifecycle's bit 24 (a one-bit field in
//!   the original) from the second kind flag 1; each `func_80102F74` call is
//!   one `kind_info`, so the port asks [`kind_has`] three times.

use super::animation::playback::{AnimationIndex, play_animation};
use super::array::{Actor, ActorIndex};
use super::body::sync_marker_rotation;
use super::components::RespawnId;
use super::flags::FadeState;
use super::floor::invalidate_floor;
use super::kind::{KindFlag, actor_info, kind_has};
use super::kit::audio::{SoundDesc, play_one_shot};
use super::kit::volume::{HitVolumeWorld, surface_points};
use super::markers::{clear_prop_flag, set_collidable, set_prop_flag};
use super::messages::{Message, send_message};
use super::metrics::sphere_centre;
use super::world::{
    ActorWorld, AnimationWorld, EngineWorld, Framework, ManagerWorld, ModelRenderWorld, ModelWorld,
    ParticleScriptRef, ParticleWorld, PhysicsWorld, SoundWorld, SpatialWorld, TriggerWorld,
};
use bt_core::collections::FreeListPool;
use bt_core::math::float::truncate_to_i32;
use bt_core::math::vec3::{
    ShortVec3, Vec3, add, add_assign, float_to_short, scale_assign, set_length, short_to_float,
    subtract,
};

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
    /// The particle burst's set-up script (`D_80124508`; ROM content, a
    /// place in the table the world loads, as the sounds are).
    pub burst_setup: ParticleScriptRef,
    /// The particle burst's script (`D_80124538`).
    pub burst_particle: ParticleScriptRef,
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
/// `PhysicsWorld::release_respawn`.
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

impl RespawnRecords {
    /// Stores the actor's home in its record: the position (each component
    /// converted to whole units and stored before the next), the territory
    /// (the group and the volume, as the actor stores them), clears the state
    /// and the timer, and stores the yaw (truncated, then its low 16 bits).
    /// An actor without a record is left as it is.
    ///
    /// The order is the machine code's, not the C's (`spawn_respawn.md` X1
    /// has the yaw's conversion before the state and the timer): the compiler
    /// schedules the two stores before the conversion's instruction. A stop
    /// in a conversion leaves the fields stored before it (the position's
    /// `y`: the new `x` is stored; the yaw: the new home, the territory, the
    /// cleared state and timer are stored, the old yaw stays).
    ///
    /// # Panics
    ///
    /// If a component of the position or the yaw does not fit an `i32` (the
    /// console stops there), and as [`of_actor_mut`](Self::of_actor_mut).
    #[doc(alias = "func_80107200")]
    pub fn record_home(&mut self, actor: &Actor) {
        let Some(record) = self.of_actor_mut(actor) else {
            return;
        };
        float_to_short(&mut record.home, &actor.position);
        let territory = actor.territory.0;
        record.home_territory.set_volume((territory >> 4) & 0x3F);
        record.home_territory.set_group(territory >> 25);
        record.state = RespawnState::ALIVE;
        record.timer = 0.0;
        record.home_yaw = truncate_to_i32(actor.rotation.y) as i16;
    }

    /// Takes a record from the pool for the actor: cleared, its id stored in
    /// the actor's components (the low ten bits of the slot), its home
    /// recorded ([`record_home`](Self::record_home)). Returns the slot.
    ///
    /// # Panics
    ///
    /// If the pool does not exist, and as [`record_home`](Self::record_home).
    #[doc(alias = "func_80107320")]
    pub fn acquire(&mut self, actor: &mut Actor) -> RespawnId {
        let pool = self.pool.as_mut().expect("the respawn pool exists");
        let (slot, record) = pool.take_slot();
        *record = RespawnRecord::default();
        let id = RespawnId::from_raw(slot as u16).expect("a taken slot is never the head");
        actor.components.set_respawn_record(Some(id));
        self.record_home(actor);
        id
    }
}

/// Stores the actor's home in its record ([`RespawnRecords::record_home`]).
///
/// # Panics
///
/// As [`RespawnRecords::record_home`].
#[doc(alias = "func_80107200")]
pub fn record_home(framework: &mut Framework, actor: ActorIndex) {
    framework.respawns.record_home(framework.actors.get(actor));
}

/// Gives the actor a respawn record, if its kind has a respawn table and the
/// actor a placement number ([`RespawnRecords::acquire`]); `None` otherwise.
///
/// # Panics
///
/// If the actor has no kind, and as [`RespawnRecords::acquire`].
#[doc(alias = "func_80106E88")]
pub fn acquire_respawn<W: ActorWorld>(world: &mut W, actor: ActorIndex) -> Option<RespawnId> {
    let wants = actor_info(world, actor).respawn.is_some()
        && world.actors().get(actor).ids.placement() != 0;
    if !wants {
        return None;
    }
    let framework = world.framework_mut();
    Some(framework.respawns.acquire(framework.actors.get_mut(actor)))
}

/// The entry of the actor's respawn table for a state: the animation the
/// state plays and its options.
///
/// # Panics
///
/// If the actor has no kind or its kind no respawn table (the original reads
/// through NULL), and for a state without an entry ("respawn state N has no
/// table entry").
fn respawn_entry<W: ActorWorld>(world: &mut W, actor: ActorIndex, state: i32) -> RespawnEntry {
    let table = respawn_table(world, actor).expect("the kind of a respawning actor has a table");
    usize::try_from(state)
        .ok()
        .and_then(|state| world.framework().respawns.tables[usize::from(table.0)].get(state))
        .copied()
        .unwrap_or_else(|| panic!("respawn state {state} has no table entry"))
}

/// Whether the actor's respawn table has an option for a state.
///
/// # Panics
///
/// As `respawn_entry`.
#[doc(alias = "func_801073F8")]
pub fn has_respawn_option<W: ActorWorld>(
    world: &mut W,
    actor: ActorIndex,
    state: RespawnState,
    option: RespawnOptions,
) -> bool {
    respawn_entry(world, actor, i32::from(state.0))
        .options
        .has(option)
}

/// Plays the state's animation and tells the actor its respawn state
/// ([`Message::RESPAWN_STATE`]).
///
/// # Panics
///
/// As `respawn_entry`.
#[doc(alias = "func_801073AC")]
pub fn announce_state<W>(world: &mut W, actor: ActorIndex, state: RespawnState)
where
    W: AnimationWorld + EngineWorld,
{
    let entry = respawn_entry(world, actor, i32::from(state.0));
    play_animation(
        world,
        actor,
        AnimationIndex(i32::from(entry.animation) as u32),
    );
    send_message(world, actor, Message::RESPAWN_STATE, i32::from(state.0));
}

/// Restores the actor's home from its record: the position, the territory
/// (group and volume), the yaw; then moves the marker to the actor.
///
/// # Panics
///
/// If the actor has no record or marker.
#[doc(alias = "func_8010754C")]
pub fn restore_home<W>(world: &mut W, actor: ActorIndex)
where
    W: ActorWorld + PhysicsWorld + SpatialWorld + TriggerWorld + EngineWorld,
{
    let framework = world.framework_mut();
    let record = *framework
        .respawns
        .of_actor(framework.actors.get(actor))
        .expect("an actor that restores its home has a record");
    let this = framework.actors.get_mut(actor);
    short_to_float(&mut this.position, &record.home);
    this.territory
        .set_territory_volume((record.home_territory.volume() & 0x3F) as i32 - 1);
    this.territory
        .set_territory_group((record.home_territory.group() & 0x7F) as i32 - 1);
    this.rotation.y = f32::from(record.home_yaw);
    sync_marker_rotation(world, actor);
}

/// Clears the bit of a flag word.
fn clear_bit(word: &mut u32, bit: u32) {
    *word &= !(1 << bit);
}

/// The record of the actor, to change it.
///
/// # Panics
///
/// If the actor has no record.
fn record_of(framework: &mut Framework, actor: ActorIndex) -> &mut RespawnRecord {
    framework
        .respawns
        .of_actor_mut(framework.actors.get(actor))
        .expect("an actor in the respawn cycle has a record")
}

/// Starts the wait: unless the state keeps the actor present, its shadow, its
/// blob-shadow bit and its drawn bit are cleared; the actor's flags that
/// show it (the lifecycle, the territory, the fade) are cleared; it stops
/// colliding and is made invalid for the floor; the home is restored; the
/// three health counters are 99; and the timer is the level's respawn delay.
///
/// # Panics
///
/// As `respawn_entry`, [`restore_home`] and [`respawn_delay`].
#[doc(alias = "func_80107448")]
pub fn begin_wait<W>(world: &mut W, actor: ActorIndex)
where
    W: PhysicsWorld + AnimationWorld + EngineWorld + ManagerWorld + SpatialWorld + TriggerWorld,
{
    if !has_respawn_option(
        world,
        actor,
        RespawnState::WAITING,
        RespawnOptions::KEEPS_PRESENCE,
    ) {
        let this = world.actors_mut().get_mut(actor);
        this.behaviour.set_has_blob_shadow(false);
        this.lifecycle.set_shadow_on_floor(false);
        this.activity.set_drawn_this_frame(false);
    }
    {
        let this = world.actors_mut().get_mut(actor);
        clear_bit(&mut this.behaviour.0, 24);
        clear_bit(&mut this.lifecycle.0, 24);
        this.presentation.set_fade_state(FadeState::None);
        this.lifecycle.set_blocks_routes(false);
        this.lifecycle.set_chases(false);
        this.territory.0 &= !(1 << 16);
    }
    set_collidable(world, actor, false);
    clear_prop_flag(world, actor);
    invalidate_floor(world.framework_mut(), actor);
    restore_home(world, actor);
    world.actors_mut().get_mut(actor).health = [99; 3];
    let level = world.current_level().0;
    record_of(world.framework_mut(), actor).timer = respawn_delay(level);
}

/// Starts the return: restores the home; unless the state keeps the actor
/// present, starts the fade in, shows the actor and gives it its blob
/// shadow as its kind says, and the timer is 0 (else 1.8); the actor's
/// flags that follow its kind's are set from the descriptor, the collision
/// filter gets bit 19, the burst's cursor is 0, and unless the return has no
/// burst the return's sound is played.
///
/// # Panics
///
/// As `respawn_entry` and [`restore_home`].
#[doc(alias = "func_801075E4")]
pub fn begin_return<W>(world: &mut W, actor: ActorIndex)
where
    W: PhysicsWorld + AnimationWorld + EngineWorld + SoundWorld + SpatialWorld + TriggerWorld,
{
    let info = actor_info(world, actor);
    restore_home(world, actor);
    let present = has_respawn_option(
        world,
        actor,
        RespawnState::WAITING,
        RespawnOptions::KEEPS_PRESENCE,
    );
    let timer = if present {
        1.8
    } else {
        let this = world.actors_mut().get_mut(actor);
        this.start_fade_in();
        this.lifecycle.set_visible(true);
        this.behaviour.set_has_blob_shadow(info.shadow_scale != 0.0);
        0.0
    };
    record_of(world.framework_mut(), actor).timer = timer;
    let second = |bit: u32| info.flags.has(KindFlag(0x8000_0000 | bit));
    {
        let this = world.actors_mut().get_mut(actor);
        this.lifecycle.set_blocks_routes(second(4));
        this.lifecycle.set_chases(second(8));
        this.collision_filter |= 0x8_0000;
        this.territory.0 = (this.territory.0 & !(1 << 16)) | u32::from(second(0x1000)) << 16;
    }
    record_of(world.framework_mut(), actor).burst_cursor = 0;
    if !has_respawn_option(
        world,
        actor,
        RespawnState::RETURNING,
        RespawnOptions::NO_BURST,
    ) {
        let position = world.actors().get(actor).position;
        let sound = world.framework().respawns.data.return_sound;
        play_one_shot(world, actor, Some(&position), sound);
    }
}

/// Starts the vanish: the fade out, and the actor stops colliding.
///
/// # Panics
///
/// If the actor has no marker or the marker no prop.
#[doc(alias = "func_80107750")]
pub fn begin_vanish<W: ActorWorld>(world: &mut W, actor: ActorIndex) {
    world.actors_mut().get_mut(actor).start_fade_out();
    set_collidable(world, actor, false);
    clear_prop_flag(world, actor);
}

/// Changes the respawn state of the actor, with what the state does: an actor
/// whose record is in the state already stays as it is. Returns false without
/// a record, true otherwise. Every state sets the active bit
/// the table's `STAYS_ACTIVE` option says (state 0 sets it unconditionally),
/// plays the vanish sound (state 1) and begins its phase; at the end the
/// state's animation is played, the actor is told its state and the record
/// holds it.
///
/// # Panics
///
/// For a state without a table entry, and as the phases do.
#[doc(alias = "func_80107070")]
pub fn set_respawn_state<W>(world: &mut W, actor: ActorIndex, state: RespawnState) -> bool
where
    W: PhysicsWorld
        + AnimationWorld
        + EngineWorld
        + ManagerWorld
        + SoundWorld
        + SpatialWorld
        + TriggerWorld,
{
    let framework = world.framework();
    let Some(record) = framework.respawns.of_actor(framework.actors.get(actor)) else {
        return false;
    };
    if record.state == state {
        return true;
    }
    let stays_active =
        |world: &mut W| has_respawn_option(world, actor, state, RespawnOptions::STAYS_ACTIVE);
    match state.0 {
        0 => world.actors_mut().get_mut(actor).set_active(true),
        1 => {
            let position = world.actors().get(actor).position;
            let sound = world.framework().respawns.data.vanish_sound;
            play_one_shot(world, actor, Some(&position), sound);
            if !stays_active(world) {
                world.actors_mut().get_mut(actor).set_active(false);
            }
            begin_vanish(world, actor);
        }
        2 => {
            if !stays_active(world) {
                world.actors_mut().get_mut(actor).set_active(false);
            }
            begin_vanish(world, actor);
        }
        3 => {
            if !stays_active(world) {
                world.actors_mut().get_mut(actor).set_active(false);
            }
            begin_wait(world, actor);
        }
        4 => {
            if !stays_active(world) {
                world.actors_mut().get_mut(actor).set_active(false);
            }
            restore_home(world, actor);
            begin_return(world, actor);
        }
        _ => {}
    }
    announce_state(world, actor, state);
    record_of(world.framework_mut(), actor).state = state;
    true
}

/// The id of the node prop that sets the map's respawn delay factor
/// (`func_80107BB0`).
pub const DELAY_PROP_ID: i32 = 0x4F0;

/// The most node props `func_80107BB0` asks the search for.
pub const DELAY_SEARCH_LIMIT: usize = 4;

/// How many volumes' points one burst asks for per volume (`func_801078DC`).
const BURST_POINTS_PER_VOLUME: i32 = 3;

/// The move group's slot whose emitter plays the burst.
const BURST_EMITTER_SLOT: u32 = 0x11;

/// How far from the centre, in units, a burst particle starts.
const BURST_SPREAD: f32 = 40.0;

/// The distance, in units, within which a player keeps a waiting actor from
/// returning.
const RETURN_BLOCK_RADIUS: u32 = 200;

/// The alpha of a fully faded-in actor.
const OPAQUE: u8 = 0xFF;

impl RespawnRecords {
    /// Makes the pool of records (`RESPAWN_POOL_INITIAL` of them, all free).
    /// Replaces the bridge method `PhysicsWorld::init_respawns`.
    #[doc(alias = "func_80106DF0")]
    pub fn init(&mut self) {
        self.pool = Some(FreeListPool::new(RESPAWN_POOL_INITIAL));
    }

    /// Frees the pool of records; without a pool nothing happens. Replaces
    /// the bridge method `PhysicsWorld::free_respawns`.
    #[doc(alias = "func_80106E18")]
    pub fn free(&mut self) {
        if let Some(pool) = self.pool.take() {
            pool.free();
        }
    }

    /// Whether the actor is in the respawn cycle: it has a record whose state
    /// is not alive.
    ///
    /// # Panics
    ///
    /// As [`of_actor`](Self::of_actor).
    #[doc(alias = "func_801072A8")]
    pub fn in_cycle(&self, actor: &Actor) -> bool {
        self.of_actor(actor)
            .is_some_and(|record| record.state != RespawnState::ALIVE)
    }

    /// Whether the actor is returning: it has a record whose state is
    /// [`RespawnState::RETURNING`].
    ///
    /// # Panics
    ///
    /// As [`of_actor`](Self::of_actor).
    #[doc(alias = "func_801072E4")]
    pub fn is_returning(&self, actor: &Actor) -> bool {
        self.of_actor(actor)
            .is_some_and(|record| record.state == RespawnState::RETURNING)
    }

    /// The home the actor returns to, as floats; `None` for an actor without
    /// a record. (The original stores it through a pointer and returns
    /// whether it did.)
    ///
    /// # Panics
    ///
    /// As [`of_actor`](Self::of_actor).
    #[doc(alias = "func_80107B70")]
    pub fn home_of(&self, actor: &Actor) -> Option<Vec3> {
        let record = self.of_actor(actor)?;
        let mut home = Vec3::default();
        short_to_float(&mut home, &record.home);
        Some(home)
    }

    /// The map's respawn delay factor: 0.0 until
    /// [`init_respawn_delay_factor`] has run.
    #[doc(alias = "func_80107C00")]
    pub fn delay_factor(&self) -> f32 {
        self.delay_factor
    }
}

/// Reads the map's respawn delay factor: the scale of the first node prop with
/// the id [`DELAY_PROP_ID`], 1.0 where the map has none. Replaces the bridge
/// method `PhysicsWorld::init_respawn_delay`.
///
/// # Panics
///
/// If the node prop array does not exist and a node is found.
#[doc(alias = "func_80107BB0")]
pub fn init_respawn_delay_factor<W: ActorWorld + SpatialWorld>(world: &mut W) {
    let found = world.props_with_id(DELAY_PROP_ID, DELAY_SEARCH_LIMIT);
    let factor = match found.first() {
        Some(node) => world.framework().props.node(*node).scale(),
        None => 1.0,
    };
    world.framework_mut().respawns.delay_factor = factor;
}

/// Counts the record's timer down by the frame's time step; true when it has
/// run out (a timer that is not positive is set to 0 and has run out).
///
/// # Panics
///
/// If the actor has no record.
#[doc(alias = "func_801078AC")]
pub fn wait_elapsed<W: ActorWorld + EngineWorld>(world: &mut W, actor: ActorIndex) -> bool {
    let time = *world.frame_time();
    let record = record_of(world.framework_mut(), actor);
    time.step_timer_or_expire(&mut record.timer)
}

/// Emits the burst of particles over the actor's volumes ([`emit_burst_from`]
/// with [`surface_points`]); true unless the volumes answered -1 (the actor is
/// not drawn).
///
/// # Panics
///
/// If the actor has no record, and as [`surface_points`] and
/// [`emit_burst_from`].
#[doc(alias = "func_801078DC")]
pub fn emit_burst<W>(world: &mut W, actor: ActorIndex) -> bool
where
    W: ActorWorld + EngineWorld + ModelWorld + ModelRenderWorld + HitVolumeWorld + ParticleWorld,
{
    emit_burst_from(world, actor, surface_points)
}

/// The burst of [`emit_burst`], with the function that picks the points as an
/// argument: it gets the world, the actor, the buffer of [`BURST_POINTS`]
/// points, the points asked for per volume and the cursor, and answers how
/// many points it wrote (-1 for none, the actor is not drawn). The cursor
/// starts as the record's and is stored back into the record before the first
/// particle call (X2; the record keeps its low 16 bits). See [`emit_burst_with`]
/// for the rest.
///
/// # Panics
///
/// If the actor has no record, and as [`emit_burst_with`].
#[doc(alias = "func_801078DC")]
pub fn emit_burst_from<W, F>(world: &mut W, actor: ActorIndex, points_of: F) -> bool
where
    W: ActorWorld + ModelWorld + ParticleWorld,
    F: FnOnce(&mut W, ActorIndex, &mut [Vec3], i32, &mut i32) -> i32,
{
    emit_burst_with(world, actor, |world, actor, points, per_volume| {
        let mut cursor = i32::from(record_of(world.framework_mut(), actor).burst_cursor);
        let count = points_of(world, actor, points, per_volume, &mut cursor);
        record_of(world.framework_mut(), actor).burst_cursor = cursor as i16;
        count
    })
}

/// The burst with the cursor kept by the caller (the original's second
/// argument `func_801078DC(actor, cursor)`: the respawn records pass their
/// own, the taxi pack's passengers the flight block's). `fill` writes the
/// points (at most [`BURST_POINTS`], `BURST_POINTS_PER_VOLUME` per volume), moves
/// the cursor and answers how many it wrote (-1 for none, the actor is not
/// drawn). With points the actor's sphere gives the centre, the move group's
/// emitter plays the set-up script, and for each point the particle script
/// runs from the point (moved `BURST_SPREAD` units away from the centre)
/// towards the point's mirror image through its old place. Returns whether
/// the count is not negative.
///
/// # Panics
///
/// If the count lies beyond [`BURST_POINTS`] (the original reads beside its
/// buffer) and as [`sphere_centre`].
#[doc(alias = "func_801078DC")]
pub fn emit_burst_with<W, F>(world: &mut W, actor: ActorIndex, fill: F) -> bool
where
    W: ActorWorld + ModelWorld + ParticleWorld,
    F: FnOnce(&mut W, ActorIndex, &mut [Vec3], i32) -> i32,
{
    let mut points = [Vec3::default(); BURST_POINTS];
    let count = fill(world, actor, &mut points, BURST_POINTS_PER_VOLUME);
    if count > 0 {
        let written = count as usize;
        assert!(
            written <= BURST_POINTS,
            "a burst has at most BURST_POINTS points (the original's buffer)"
        );
        let (setup, particle) = {
            let data = &world.framework().respawns.data;
            (data.burst_setup, data.burst_particle)
        };
        let mut centre = Vec3::default();
        sphere_centre(world, actor, Some(&mut centre));
        let emitter = world.slot_emitter(BURST_EMITTER_SLOT);
        world.run_particle_script(emitter, None, None, 1.0, setup);
        for point in &mut points[..written] {
            let mut offset = Vec3::default();
            subtract(&mut offset, point, &centre);
            set_length(&mut offset, BURST_SPREAD);
            add_assign(point, &offset);
            subtract(&mut offset, &centre, point);
            scale_assign(&mut offset, -1.0);
            let mut target = Vec3::default();
            add(&mut target, point, &offset);
            world.run_particle_script(emitter, Some(point), Some(&target), 1.0, particle);
        }
    }
    count >= 0
}

/// Runs the relocation's step: unless the state's table entry says no burst,
/// the burst; true when the actor has faded out completely (alpha 0).
///
/// # Panics
///
/// If the actor has no record, and as `respawn_entry` and [`emit_burst`].
#[doc(alias = "func_80107858")]
pub fn update_relocation<W>(world: &mut W, actor: ActorIndex) -> bool
where
    W: ActorWorld + EngineWorld + ModelWorld + ModelRenderWorld + HitVolumeWorld + ParticleWorld,
{
    update_relocation_with(world, actor, emit_burst)
}

/// The relocation's step ([`update_relocation`]) with the burst as an
/// argument, so that the oracle sees whether the burst runs.
///
/// # Panics
///
/// As [`update_relocation`].
#[doc(alias = "func_80107858")]
pub fn update_relocation_with<W, F>(world: &mut W, actor: ActorIndex, burst: F) -> bool
where
    W: ActorWorld,
    F: FnOnce(&mut W, ActorIndex) -> bool,
{
    let state = record_of(world.framework_mut(), actor).state;
    if !has_respawn_option(world, actor, state, RespawnOptions::NO_BURST) {
        burst(world, actor);
    }
    world.actors().get(actor).alpha() == 0
}

/// Runs the return's step: unless the state's table entry says no burst, the
/// burst; when the actor has faded in completely (alpha 0xFF; only then is the
/// timer counted) and the timer has run out, the actor is back: the
/// lifecycle's bit 24 is set from the kind's second flag 1, the marker becomes
/// collidable unless the kind's second flag 2 is set, and the marker's prop
/// becomes solid if the kind has flag 0x800. Returns whether the actor is
/// back.
///
/// # Panics
///
/// If the actor has no record, no marker or no kind, and as `respawn_entry`
/// and [`emit_burst`].
#[doc(alias = "func_80107784")]
pub fn update_return<W>(world: &mut W, actor: ActorIndex) -> bool
where
    W: ActorWorld + EngineWorld + ModelWorld + ModelRenderWorld + HitVolumeWorld + ParticleWorld,
{
    update_return_with(world, actor, emit_burst)
}

/// The return's step ([`update_return`]) with the burst as an argument, so
/// that the oracle sees whether the burst runs.
///
/// # Panics
///
/// As [`update_return`].
#[doc(alias = "func_80107784")]
pub fn update_return_with<W, F>(world: &mut W, actor: ActorIndex, burst: F) -> bool
where
    W: ActorWorld + EngineWorld,
    F: FnOnce(&mut W, ActorIndex) -> bool,
{
    let state = record_of(world.framework_mut(), actor).state;
    if !has_respawn_option(world, actor, state, RespawnOptions::NO_BURST) {
        burst(world, actor);
    }
    if world.actors().get(actor).alpha() != OPAQUE || !wait_elapsed(world, actor) {
        return false;
    }
    let back = kind_has(world, actor, KindFlag(0x8000_0001));
    let lifecycle = &mut world.actors_mut().get_mut(actor).lifecycle;
    lifecycle.0 = (lifecycle.0 & !(1 << 24)) | u32::from(back) << 24;
    if !kind_has(world, actor, KindFlag(0x8000_0002)) {
        set_collidable(world, actor, true);
    }
    if kind_has(world, actor, KindFlag(0x800)) {
        set_prop_flag(world, actor);
    }
    true
}

/// Runs the actor's respawn record, once per frame. By the record's state:
/// relocating, when the actor has faded out ([`update_relocation`]) the state
/// becomes returning; vanishing, when the fade has ended (alpha 0) it becomes
/// waiting; waiting, when the wait has run out ([`wait_elapsed`]) and no player
/// is within 200 units of the home, it becomes returning; returning, when the
/// actor is back ([`update_return`]) it becomes alive. Any other state does
/// nothing. Replaces the bridge method `PhysicsWorld::update_respawn`.
///
/// # Panics
///
/// If the actor has no record (the original reads the state through NULL), and
/// as the steps do.
#[doc(alias = "func_80106F70")]
// The arms read as the original's switch: a step, then the state it leads to.
#[allow(clippy::collapsible_match)]
pub fn update_respawn<W>(world: &mut W, actor: ActorIndex)
where
    W: AnimationWorld
        + EngineWorld
        + ManagerWorld
        + ModelRenderWorld
        + ModelWorld
        + HitVolumeWorld
        + ParticleWorld
        + PhysicsWorld
        + SoundWorld
        + SpatialWorld
        + TriggerWorld,
{
    let state = record_of(world.framework_mut(), actor).state;
    match state {
        RespawnState::RELOCATING => {
            if update_relocation(world, actor) {
                set_respawn_state(world, actor, RespawnState::RETURNING);
            }
        }
        RespawnState::VANISHING => {
            if world.actors().get(actor).alpha() == 0 {
                set_respawn_state(world, actor, RespawnState::WAITING);
            }
        }
        RespawnState::WAITING => {
            if !wait_elapsed(world, actor) {
                return;
            }
            let mut home = Vec3::default();
            let framework = world.framework_mut();
            short_to_float(&mut home, &record_of(framework, actor).home);
            if framework
                .player_sense
                .player_within(&home, RETURN_BLOCK_RADIUS)
            {
                return;
            }
            set_respawn_state(world, actor, RespawnState::RETURNING);
        }
        RespawnState::RETURNING => {
            if update_return(world, actor) {
                set_respawn_state(world, actor, RespawnState::ALIVE);
            }
        }
        _ => {}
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

#[cfg(test)]
mod k1_tests {
    use super::*;

    use crate::actors::framework::array::Actors;
    use bt_core::math::vec3::Vec3;

    fn framework_with_pool() -> Framework {
        let mut framework = Framework::default();
        framework.respawns.pool = Some(FreeListPool::new(3));
        framework.actors = Actors::from_actors(vec![Actor::default()]);
        framework
    }

    #[test]
    fn acquiring_a_record_stores_its_id_and_the_home() {
        let mut framework = framework_with_pool();
        let actor = framework.actors.get_mut(ActorIndex(0));
        actor.position = Vec3 {
            x: 10.5,
            y: -3.2,
            z: 7.0,
        };
        actor.rotation.y = 123.9;
        actor.territory.0 = (5 << 25) | (9 << 4);
        let id = framework
            .respawns
            .acquire(framework.actors.get_mut(ActorIndex(0)));
        assert_eq!(id.0.get(), 1);
        let this = framework.actors.get(ActorIndex(0));
        assert_eq!(this.components.respawn_record(), Some(id));
        let record = framework.respawns.of_actor(this).expect("a record");
        assert_eq!(record.home, ShortVec3 { x: 10, y: -3, z: 7 });
        assert_eq!(record.home_yaw, 123);
        assert_eq!(record.home_territory.group(), 5);
        assert_eq!(record.home_territory.volume(), 9);
        assert_eq!((record.state, record.timer), (RespawnState::ALIVE, 0.0));
    }

    #[test]
    fn recording_the_home_of_an_actor_without_a_record_changes_nothing() {
        let mut framework = framework_with_pool();
        record_home(&mut framework, ActorIndex(0));
        assert_eq!(framework.respawns, framework_with_pool().respawns);
    }

    #[test]
    fn a_stop_in_the_yaw_clears_the_state_and_the_timer_first() {
        let mut framework = framework_with_pool();
        framework
            .respawns
            .acquire(framework.actors.get_mut(ActorIndex(0)));
        let id = framework.actors.get(ActorIndex(0)).floor;
        assert!(id.is_none());
        let record = framework
            .respawns
            .of_actor_mut(framework.actors.get(ActorIndex(0)))
            .unwrap();
        record.state = RespawnState::WAITING;
        record.timer = 2.0;
        let actor = framework.actors.get_mut(ActorIndex(0));
        actor.position = Vec3 {
            x: 4.0,
            y: 5.0,
            z: 6.0,
        };
        actor.rotation.y = f32::NAN;
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            record_home(&mut framework, ActorIndex(0));
        }));
        assert!(result.is_err());
        let record = framework
            .respawns
            .of_actor(framework.actors.get(ActorIndex(0)))
            .unwrap();
        assert_eq!(record.home, ShortVec3 { x: 4, y: 5, z: 6 });
        // The machine code stores the state and the timer before the yaw's
        // conversion stops (the oracle shows it).
        assert_eq!((record.state, record.timer), (RespawnState::ALIVE, 0.0));
    }
}

#[cfg(test)]
mod rest_tests {
    use super::*;

    fn with_record(state: RespawnState) -> (RespawnRecords, Actor) {
        let mut records = RespawnRecords::default();
        records.init();
        let mut actor = Actor::default();
        let id = records.acquire(&mut actor);
        assert_eq!(actor.components.respawn_record(), Some(id));
        records.of_actor_mut(&actor).unwrap().state = state;
        (records, actor)
    }

    #[test]
    fn the_pool_has_twelve_records_and_the_head() {
        let mut records = RespawnRecords::default();
        records.init();
        let pool = records.pool.as_ref().expect("a pool");
        assert_eq!(pool.slots.len(), 13);
        assert_eq!(pool.slots[0].next_free, 1);
    }

    #[test]
    fn freeing_drops_the_pool_and_twice_is_harmless() {
        let mut records = RespawnRecords::default();
        records.free();
        records.init();
        records.free();
        assert!(records.pool.is_none());
        records.free();
    }

    #[test]
    fn an_actor_is_in_the_cycle_unless_alive_or_without_a_record() {
        let mut records = RespawnRecords::default();
        records.init();
        assert!(!records.in_cycle(&Actor::default()));
        for (state, in_cycle, returning) in [
            (RespawnState::ALIVE, false, false),
            (RespawnState::RELOCATING, true, false),
            (RespawnState::WAITING, true, false),
            (RespawnState::RETURNING, true, true),
            (RespawnState(-1), true, false),
            (RespawnState(5), true, false),
        ] {
            let (records, actor) = with_record(state);
            assert_eq!(records.in_cycle(&actor), in_cycle, "{state:?}");
            assert_eq!(records.is_returning(&actor), returning, "{state:?}");
        }
    }

    #[test]
    fn the_home_is_the_records_as_floats() {
        let (mut records, actor) = with_record(RespawnState::ALIVE);
        records.of_actor_mut(&actor).unwrap().home = ShortVec3 {
            x: -3,
            y: 4,
            z: 32767,
        };
        assert_eq!(
            records.home_of(&actor),
            Some(Vec3 {
                x: -3.0,
                y: 4.0,
                z: 32767.0
            })
        );
        assert_eq!(records.home_of(&Actor::default()), None);
    }

    #[test]
    fn the_delay_factor_is_the_stored_one() {
        let mut records = RespawnRecords::default();
        assert_eq!(records.delay_factor(), 0.0);
        records.delay_factor = 2.5;
        assert_eq!(records.delay_factor(), 2.5);
    }
}
