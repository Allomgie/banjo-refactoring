//! The per-transformation tables (`FormData`, `ba/data`, `overlays/ba/data.c`) and the form
//! profiles.
//!
//! This step (4c K0-a) ports [`death_track`] (`badata_entrypoint_16`), the music track of a
//! player's death: a literal of the code. Step K1a adds [`riding_state`]. Step K1b adds the two
//! classifiers ([`form_profile`] for the running state, [`arrival_form_profile`] for the
//! handover's arrival) and the look-ups that read a row of one table by the profile of the
//! classifier ([`state_animation`], [`fall_die_state`], [`death_state`], [`hurt_state`],
//! [`falling_state`], [`resting_state`], [`knocked_state`], [`speed_animation`],
//! [`arrival_resting_state`]). The rest of the plan (wave 4c) adds the other look-ups that read a
//! row by the profile: the rest of [`state_animation`]'s originals (only their aliases), the
//! rows of the fall-die, jump and slide modes ([`fall_die_profile`], [`jump_profile`],
//! [`slide_animations`]), the two flag tables ([`walks_on_ground`], [`turns_in_rest`]),
//! [`jumping_state`], [`locked_rest_state`] and the step sounds ([`step_sound`],
//! [`step_pitch_offset`]).
//!
//! The step sounds answer group 5's `StepSoundWorld` (`effects::sounds`): [`step_sound`] is a
//! free function over [`FormBounds`], and [`StepSoundChoice::into_step_sound`] converts its answer
//! to the trait's. No blanket `impl StepSoundWorld for W` is made: a world that implements the
//! trait for itself (the oracle adapters of the sounds do) would overlap it. The concrete world
//! implements the trait with one call, [`step_sound_played`].
//!
//! Equivalence decisions:
//!
//! * The classifier's tests are an ordered chain and the first that holds decides, as in the
//!   original: two of them ask the lifecycle (`LifecycleWorld::movement_class` and `medium_class`),
//!   so the order is the order of the stub log.
//! * A transformation the classifier has no case for takes the pair's branch (the original's
//!   `default:` falls into the pair's case).
//! * The profile is read from the tables as the index of a row: the enum cannot leave the table.
//! * `badata_entrypoint_27` classifies twice (the original drops the first result: \[A\]); the
//!   second call is kept, so that the up-calls are made twice, as in the original.

use crate::actors::framework::world::EngineWorld;
use crate::actors::player::ControlLock;
use crate::actors::player::DroneMode;
use crate::actors::player::MediumClass;
use crate::actors::player::MovementClass;
use crate::actors::player::PartyMode;
use crate::actors::player::PlayerSlot;
use crate::actors::player::PlayerStateId;
use crate::actors::player::PlayerStateTimerId;
use crate::actors::player::PlayersState;
use crate::actors::player::StateClass;
use crate::actors::player::StateTraits;
use crate::actors::player::TransformationId;
use crate::actors::player::effects::sounds::StepSound as PlayedStepSound;
use crate::actors::player::lifecycle::LifecycleWorld;
use crate::actors::player::lifecycle::handover::Arrival;
use crate::actors::player::state_machine::{state_class, state_has};

/// form_data T10. The tables of `ba/data` and the drone's mode table: ROM content.
pub struct FormData {
    pub drone_mode_takes_hits: [u8; DroneMode::COUNT], // `D_80800630_badrone`
    pub step_sound_sets: Vec<Vec<StepSound>>, // `D_80801060` to `D_808010B0`, `D_80801278` to `D_80801288`
    pub step_sounds: [StepSoundList; FormProfile::COUNT], // `D_808010C8`
    pub step_sounds_alternate: [StepSoundList; FormProfile::COUNT], // `D_80801298`
    pub knocked_states: [i16; FormProfile::COUNT], // `D_80801448`
    pub resting_states: [i16; FormProfile::COUNT], // `D_80801490`
    pub falling_states: [i16; FormProfile::COUNT], // `D_808014D8`
    pub jumping_states: [i16; FormProfile::COUNT], // `D_80801520`
    pub hurt_states: [HurtStates; FormProfile::COUNT], // `D_80801568`
    pub walks_on_ground: [u8; FormProfile::COUNT], // `D_80801640`
    pub turns_in_rest: [u8; FormProfile::COUNT], // `D_80801664`
    pub fall_die: [FallDieProfile; FormProfile::COUNT], // `D_80801718`
    pub fired: [StateAnimation; FormProfile::COUNT], // `D_80801958`
    pub walk: [StateAnimation; FormProfile::COUNT], // `D_80801A78`
    pub transform: [StateAnimation; FormProfile::COUNT], // `D_80801B98`
    pub transform_end: [StateAnimation; FormProfile::COUNT], // `D_80801CB8`
    pub look: [StateAnimation; FormProfile::COUNT], // `D_80801DD8`
    pub bubbled: [StateAnimation; FormProfile::COUNT], // `D_80801EF8`
    pub bitten: [StateAnimation; FormProfile::COUNT], // `D_80802018`
    pub rest_locked: [StateAnimation; FormProfile::COUNT], // `D_80802138`
    pub rest_listening: [StateAnimation; FormProfile::COUNT], // `D_80802258`
    pub rest_waiting: [StateAnimation; FormProfile::COUNT], // `D_80802378`
    pub slide: [AnimationPair; FormProfile::COUNT], // `D_80802498`
    pub jump: [JumpProfile; FormProfile::COUNT], // `D_80802648`
}

impl Default for FormData {
    /// Every table zeroed or empty: the original's tables are ROM content, which the game loads
    /// at run time (K0-E: the constructor's state before that).
    fn default() -> Self {
        /// A zeroed table of the original's profile count (arrays beyond 32 entries have no
        /// `Default` of their own).
        fn table<T: Default, const N: usize>() -> [T; N] {
            std::array::from_fn(|_| T::default())
        }
        Self {
            drone_mode_takes_hits: table(),
            step_sound_sets: Default::default(),
            step_sounds: table(),
            step_sounds_alternate: table(),
            knocked_states: table(),
            resting_states: table(),
            falling_states: table(),
            jumping_states: table(),
            hurt_states: table(),
            walks_on_ground: table(),
            turns_in_rest: table(),
            fall_die: table(),
            fired: table(),
            walk: table(),
            transform: table(),
            transform_end: table(),
            look: table(),
            bubbled: table(),
            bitten: table(),
            rest_locked: table(),
            rest_listening: table(),
            rest_waiting: table(),
            slide: table(),
            jump: table(),
        }
    }
}

/// form_data T6. A row of `D_80802498` (0xC bytes).
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct AnimationPair {
    pub animations: [i16; 2], // +0x00, +0x02
    pub durations: [f32; 2],  // +0x04, +0x08
}

/// form_data T5. A row of `D_80801718` (0x10 bytes).
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct FallDieProfile {
    pub state: i16,       // +0x00
    pub animation: i16,   // +0x02
    pub values: [f32; 3], // +0x04, +0x08, +0x0C: the fall-die mode's (4d names them)
}

/// form_data T1. The row of the tables `ba/data` keeps per transformation and situation.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum FormProfile {
    WashingMachine = 0x00,
    KazooieWadingBoots = 0x01,
    Snowball = 0x02,
    KazooieFlying = 0x03,
    Swimming = 0x04,
    Diving = 0x05,
    Pair = 0x06,
    PairFlying = 0x07,
    PairTalonTrot = 0x08,
    PairWadingBoots = 0x09,
    BanjoSackPack = 0x0A,
    Bee = 0x0B,
    PairClimbing = 0x0C,
    PairWonderwing = 0x0D,
    Stony = 0x0E,
    Banjo = 0x0F,
    Kazooie = 0x10,
    Mumbo = 0x11,
    MumboSwimming = 0x12,
    GoldenGoliath = 0x13,
    Detonator = 0x14,
    Van = 0x15,
    Submarine = 0x16,
    ClockworkKazooie = 0x17,
    TRexSmall = 0x18,
    TRexLarge = 0x19,
    KazooieSwapping = 0x1A,
    KazooieSwimming = 0x1B,
    Carrying = 0x1C,
    FirstPerson = 0x1D,
    BeeFlying = 0x1E,
    BanjoShackPack = 0x1F,
    BanjoSnoozePack = 0x20,
    BanjoSwappingInWater = 0x21,
    KazooieGliding = 0x22,
    PairLedgeHang = 0x23,
}
impl FormProfile {
    pub const COUNT: usize = 0x24;
}

/// form_data T4. A row of `D_80801568` (6 bytes).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct HurtStates {
    pub hurt: i16,       // +0x00
    pub death: [i16; 2], // +0x02, +0x04
}

/// form_data T6. A row of `D_80802648` (0xC bytes; nothing reads the halfword +0x02).
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct JumpProfile {
    pub animation: i16,   // +0x00
    pub values: [f32; 2], // +0x04, +0x08: the jump mode's (4d names them)
}

/// form_data T2. A row of the ten tables of a state, an animation and its duration (8 bytes).
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct StateAnimation {
    pub state: i16,     // +0x00
    pub animation: i16, // +0x02
    pub duration: f32,  // +0x04
}

/// form_data T7. An entry of a step-sound set (8 bytes).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StepSound {
    pub sound: i16,  // +0x00
    pub volume: i16, // +0x02
    pub pitch: f32,  // +0x04
}

/// form_data T7. A row of `D_808010C8` and `D_80801298` (0xC bytes) \[O14: the set by its index\].
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct StepSoundList {
    pub set: usize, // +0x00: the pointer, as an index into `FormData::step_sound_sets`
    pub count: i32, // +0x04: as stored
    pub pitch_offset: f32, // +0x08
}

/// What the look-ups and classifiers of this module ask of the world: the roster and the
/// lifecycle's two classes (the classifier makes two up-calls, Q-4c3-1).
pub trait FormBounds: PlayersState + LifecycleWorld {}
impl<W: PlayersState + LifecycleWorld> FormBounds for W {}

/// form_data T3. One of the ten tables whose rows hold a state, an animation and a duration.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AnimationTable {
    /// `D_80801EF8`: the bubbled mode (`badata_entrypoint_0`).
    Bubbled,
    /// `D_80801A78`: the walk (`_1`, state: `_21`).
    Walk,
    /// `D_80801B98`: the transformation (`_2`).
    Transform,
    /// `D_80801DD8`: the look (`_3`).
    Look,
    /// `D_80802018`: the bitten (`_4`, state: `_23`).
    Bitten,
    /// `D_80801CB8`: the end of the transformation (`_5`).
    TransformEnd,
    /// `D_80801958`: the fired (`_7`).
    Fired,
    /// `D_80802138`: the rest under a control lock (`_9`, state: `_29`).
    RestLocked,
    /// `D_80802378`: the rest, waiting (`_10`, state: `_31`).
    RestWaiting,
    /// `D_80802258`: the rest, listening (`_11`, state: `_32`).
    RestListening,
}

/// form_data T9. Who chooses the animation of a walk from its speed (the two functions of the
/// original's table `D_80801688`, both of another module; a closed set, R-4.3).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpeedAnimation {
    /// `_bswalk_entrypoint_22`: the pair's walk, Banjo's, and the pair on a ledge.
    Walk,
    /// `_bsfirstp_entrypoint_25`: the first person.
    FirstPerson,
}

impl FormData {
    /// The row of a table of states and animations for a profile.
    pub fn state_animation(&self, table: AnimationTable, profile: FormProfile) -> StateAnimation {
        let rows = match table {
            AnimationTable::Bubbled => &self.bubbled,
            AnimationTable::Walk => &self.walk,
            AnimationTable::Transform => &self.transform,
            AnimationTable::Look => &self.look,
            AnimationTable::Bitten => &self.bitten,
            AnimationTable::TransformEnd => &self.transform_end,
            AnimationTable::Fired => &self.fired,
            AnimationTable::RestLocked => &self.rest_locked,
            AnimationTable::RestWaiting => &self.rest_waiting,
            AnimationTable::RestListening => &self.rest_listening,
        };
        rows[profile as usize]
    }

    /// The entry at `index` of the step-sound list of a profile, as [`step_sound`] hands it out.
    ///
    /// # Panics
    ///
    /// As [`step_sound`].
    pub fn step_sound(
        &self,
        table: StepSoundTable,
        profile: FormProfile,
        index: i32,
    ) -> StepSoundChoice {
        let lists = match table {
            StepSoundTable::Primary => &self.step_sounds,
            StepSoundTable::Alternate => &self.step_sounds_alternate,
        };
        let list = lists[profile as usize];
        let in_range = index < list.count;
        let index = if in_range { index } else { 0 };
        let at = usize::try_from(index)
            .unwrap_or_else(|_| panic!("step_sound: a negative index {index}"));
        let entry = self.step_sound_sets[list.set]
            .get(at)
            .unwrap_or_else(|| panic!("step_sound: the list has no entry {at}"));
        StepSoundChoice {
            sound: entry.sound,
            pitch: entry.pitch + list.pitch_offset,
            volume: entry.volume,
            in_range,
        }
    }
}

/// The movement class 3: the Wonderwing (the classifier's test of the pair's branch).
const WONDERWING: MovementClass = MovementClass(3);
/// The state timer of the wading boots (`BA_STATE_TIMER_ID_2_LONGLEG`).
const LONG_LEGS: PlayerStateTimerId = PlayerStateTimerId::WADING_BOOTS;

/// The profile of the transformations whose profile no situation changes (the arms the two
/// classifiers share), `None` for the others.
fn plain_profile(who: TransformationId) -> Option<FormProfile> {
    Some(match who {
        TransformationId::SNOWBALL => FormProfile::Snowball,
        TransformationId::WASHING_MACHINE => FormProfile::WashingMachine,
        TransformationId::STONY => FormProfile::Stony,
        TransformationId::GOLDEN_GOLIATH => FormProfile::GoldenGoliath,
        TransformationId::DETONATOR => FormProfile::Detonator,
        TransformationId::VAN => FormProfile::Van,
        TransformationId::SUBMARINE => FormProfile::Submarine,
        TransformationId::CLOCKWORK_KAZOOIE => FormProfile::ClockworkKazooie,
        TransformationId::TREX_SMALL => FormProfile::TRexSmall,
        TransformationId::TREX_LARGE => FormProfile::TRexLarge,
        TransformationId::FIRST_PERSON => FormProfile::FirstPerson,
        _ => return None,
    })
}

/// Under water a player dives when the lifecycle says it is under water, else it swims.
fn swimming_profile<W: FormBounds>(world: &mut W, player: PlayerSlot) -> FormProfile {
    if world.medium_class(player) == MediumClass::UNDERWATER {
        FormProfile::Diving
    } else {
        FormProfile::Swimming
    }
}

/// The profile of a state the player is in: the class and traits of the state, the water, the
/// timers and the party's mode decide, by the transformation (`func_80800000_badata`). Any
/// transformation without a case of its own is the pair's.
#[doc(alias = "func_80800000_badata")]
pub fn form_profile<W: FormBounds>(world: &mut W, player: PlayerSlot) -> FormProfile {
    let who = world.player(player).common.transformation();
    if let Some(profile) = plain_profile(who) {
        return profile;
    }
    match who {
        TransformationId::BEE => {
            if state_traits(world, player, StateTraits::BEE_FLYING) {
                FormProfile::BeeFlying
            } else {
                FormProfile::Bee
            }
        }
        TransformationId::BANJO => banjo_profile(world, player),
        TransformationId::KAZOOIE => kazooie_profile(world, player),
        TransformationId::MUMBO => {
            if world.player(player).in_water() != 0 {
                FormProfile::MumboSwimming
            } else {
                FormProfile::Mumbo
            }
        }
        _ => pair_profile(world, player),
    }
}

/// Whether the player's current state has one of the traits.
fn state_traits<W: PlayersState>(world: &W, player: PlayerSlot, traits: StateTraits) -> bool {
    let block = world.player(player);
    state_has(&world.players().state_table, block.state.current(), traits)
}

/// Whether the player's current state is of the class.
fn state_is<W: PlayersState>(world: &W, player: PlayerSlot, class: StateClass) -> bool {
    let block = world.player(player);
    state_class(&world.players().state_table, block.state.current()) == class
}

/// Whether a state timer of the player runs.
fn timer_runs<W: PlayersState>(world: &W, player: PlayerSlot, timer: PlayerStateTimerId) -> bool {
    world.player(player).state_timers.get(timer) != 0.0
}

/// Whether the party is swapping (its mode 3).
fn party_swaps<W: PlayersState>(world: &W) -> bool {
    world.players().party.mode() == PartyMode::SWAPPING
}

/// Banjo's profile: the packs, carrying, the water, else his own.
fn banjo_profile<W: FormBounds>(world: &mut W, player: PlayerSlot) -> FormProfile {
    if state_is(world, player, StateClass::SACK_PACK) {
        FormProfile::BanjoSackPack
    } else if state_is(world, player, StateClass::SHACK_PACK) {
        FormProfile::BanjoShackPack
    } else if state_is(world, player, StateClass::SNOOZE_PACK) {
        FormProfile::BanjoSnoozePack
    } else if state_traits(world, player, StateTraits::CARRYING) {
        FormProfile::Carrying
    } else if world.player(player).in_water() != 0 {
        if party_swaps(world) {
            FormProfile::BanjoSwappingInWater
        } else {
            swimming_profile(world, player)
        }
    } else {
        FormProfile::Banjo
    }
}

/// Kazooie's profile: gliding, flying, the wading boots, the swap, the water, else her own.
fn kazooie_profile<W: FormBounds>(world: &mut W, player: PlayerSlot) -> FormProfile {
    if state_traits(world, player, StateTraits::KAZOOIE_GLIDE) {
        FormProfile::KazooieGliding
    } else if state_is(world, player, StateClass::FLY) {
        FormProfile::KazooieFlying
    } else if timer_runs(world, player, LONG_LEGS) {
        FormProfile::KazooieWadingBoots
    } else if party_swaps(world) {
        FormProfile::KazooieSwapping
    } else if world.player(player).in_water() != 0 {
        FormProfile::KazooieSwimming
    } else {
        FormProfile::Kazooie
    }
}

/// The pair's profile (and that of any transformation without a case): the ledge, climbing, flying,
/// the talon trot, carrying, the wading boots, the arrival, the Wonderwing, the water, else
/// plain. The two up-calls come last, as in the original.
fn pair_profile<W: FormBounds>(world: &mut W, player: PlayerSlot) -> FormProfile {
    if state_is(world, player, StateClass::LEDGE_HANG) {
        FormProfile::PairLedgeHang
    } else if state_is(world, player, StateClass::CLIMB) {
        FormProfile::PairClimbing
    } else if state_is(world, player, StateClass::FLY) {
        FormProfile::PairFlying
    } else if state_traits(world, player, StateTraits::TALON_TROT) {
        FormProfile::PairTalonTrot
    } else if state_traits(world, player, StateTraits::CARRYING) {
        FormProfile::Carrying
    } else if timer_runs(world, player, LONG_LEGS) {
        FormProfile::PairWadingBoots
    } else if world.players().handover.arrival() == Arrival::DATA_5 {
        FormProfile::Diving
    } else if world.movement_class(player) == WONDERWING {
        FormProfile::PairWonderwing
    } else if world.player(player).in_water() != 0 {
        swimming_profile(world, player)
    } else {
        FormProfile::Pair
    }
}

/// Whether the player is above the water's surface less `depth`: the arrival's test for swimming
/// (a player that is not above it dives).
fn at_surface<W: PlayersState>(world: &W, player: PlayerSlot, depth: f32) -> bool {
    let block = world.player(player);
    block.collision.water_height() - depth < block.position.y()
}

/// The profile of a player that has just entered a map, by the handover's arrival instead of the
/// running state (`func_80800388_badata`).
#[doc(alias = "func_80800388_badata")]
pub fn arrival_form_profile<W: PlayersState>(world: &W, player: PlayerSlot) -> FormProfile {
    let who = world.player(player).common.transformation();
    if let Some(profile) = plain_profile(who) {
        return profile;
    }
    let arrival = world.players().handover.arrival();
    match who {
        TransformationId::BEE => {
            if arrival == Arrival::BEE_CLASS_9 {
                FormProfile::BeeFlying
            } else {
                FormProfile::Bee
            }
        }
        TransformationId::BANJO => arrival_banjo_profile(world, player, arrival),
        TransformationId::KAZOOIE => arrival_kazooie_profile(world, player, arrival),
        TransformationId::MUMBO => {
            if world.player(player).in_water() != 0 {
                FormProfile::MumboSwimming
            } else {
                FormProfile::Mumbo
            }
        }
        _ => arrival_pair_profile(world, player, arrival),
    }
}

/// Banjo's profile by the arrival: the water, then the packs.
fn arrival_banjo_profile<W: PlayersState>(
    world: &W,
    player: PlayerSlot,
    arrival: Arrival,
) -> FormProfile {
    if world.player(player).in_water() != 0 {
        if party_swaps(world) {
            FormProfile::BanjoSwappingInWater
        } else if at_surface(world, player, 80.0) {
            FormProfile::Swimming
        } else {
            FormProfile::Diving
        }
    } else {
        match arrival {
            Arrival::CLASS_18 => FormProfile::BanjoSackPack,
            Arrival::CLASS_19 => FormProfile::BanjoShackPack,
            Arrival::CLASS_20 => FormProfile::BanjoSnoozePack,
            _ => FormProfile::Banjo,
        }
    }
}

/// Kazooie's profile by the arrival: flying, the timers, the swap, the water.
fn arrival_kazooie_profile<W: PlayersState>(
    world: &W,
    player: PlayerSlot,
    arrival: Arrival,
) -> FormProfile {
    if arrival == Arrival::BEE_CLASS_9 {
        FormProfile::KazooieFlying
    } else if timer_runs(world, player, PlayerStateTimerId::TURBO_TRAINERS) {
        FormProfile::Kazooie
    } else if timer_runs(world, player, LONG_LEGS) {
        FormProfile::KazooieWadingBoots
    } else if party_swaps(world) {
        FormProfile::KazooieSwapping
    } else if world.player(player).in_water() != 0 {
        FormProfile::KazooieSwimming
    } else {
        FormProfile::Kazooie
    }
}

/// The pair's profile by the arrival (also that of a transformation without a case).
fn arrival_pair_profile<W: PlayersState>(
    world: &W,
    player: PlayerSlot,
    arrival: Arrival,
) -> FormProfile {
    if world.player(player).in_water() != 0 {
        return if at_surface(world, player, 95.0) {
            FormProfile::Swimming
        } else {
            FormProfile::Diving
        };
    }
    if arrival == Arrival::BEE_CLASS_9 {
        FormProfile::PairFlying
    } else if arrival == Arrival::DATA_5 {
        FormProfile::Diving
    } else if arrival == Arrival::TURNED
        || timer_runs(world, player, PlayerStateTimerId::TURBO_TRAINERS)
    {
        FormProfile::PairTalonTrot
    } else if timer_runs(world, player, LONG_LEGS) {
        FormProfile::PairWadingBoots
    } else {
        FormProfile::Pair
    }
}

/// A row of one of the ten tables of states and animations, for the profile of the player's state
/// (`func_808006AC_badata`, the helper of `badata_entrypoint_0` to `_5`, `_7`, `_9` to `_11`; the
/// state column of `_21`, `_23`, `_29`, `_31`, `_32` is `.state`).
#[doc(alias = "func_808006AC_badata")]
#[doc(alias = "badata_entrypoint_0")]
#[doc(alias = "badata_entrypoint_1")]
#[doc(alias = "badata_entrypoint_2")]
#[doc(alias = "badata_entrypoint_3")]
#[doc(alias = "badata_entrypoint_4")]
#[doc(alias = "badata_entrypoint_5")]
#[doc(alias = "badata_entrypoint_7")]
#[doc(alias = "badata_entrypoint_9")]
#[doc(alias = "badata_entrypoint_10")]
#[doc(alias = "badata_entrypoint_11")]
#[doc(alias = "badata_entrypoint_21")]
#[doc(alias = "badata_entrypoint_23")]
#[doc(alias = "badata_entrypoint_29")]
#[doc(alias = "badata_entrypoint_31")]
#[doc(alias = "badata_entrypoint_32")]
pub fn state_animation<W: FormBounds>(
    world: &mut W,
    player: PlayerSlot,
    table: AnimationTable,
) -> StateAnimation {
    let profile = form_profile(world, player);
    world.players().form_data.state_animation(table, profile)
}

/// The state a player of the profile of its state falls in the fall-die mode with (`_22`: the
/// first halfword of the row).
#[doc(alias = "badata_entrypoint_22")]
pub fn fall_die_state<W: FormBounds>(world: &mut W, player: PlayerSlot) -> PlayerStateId {
    let profile = form_profile(world, player);
    PlayerStateId(i32::from(
        world.players().form_data.fall_die[profile as usize].state,
    ))
}

/// The state in which the player's transformation dies: one of two, by a random draw that comes
/// before the classifier (`badata_entrypoint_20`; the first if the draw is above one half).
#[doc(alias = "badata_entrypoint_20")]
pub fn death_state<W: FormBounds + EngineWorld>(
    world: &mut W,
    player: PlayerSlot,
) -> PlayerStateId {
    let first = 0.5 < world.rng_mut().next_unit();
    let profile = form_profile(world, player);
    let row = world.players().form_data.hurt_states[profile as usize];
    PlayerStateId(i32::from(row.death[usize::from(!first)]))
}

/// The state in which the player's transformation is hurt (`badata_entrypoint_26`).
#[doc(alias = "badata_entrypoint_26")]
pub fn hurt_state<W: FormBounds>(world: &mut W, player: PlayerSlot) -> PlayerStateId {
    let profile = form_profile(world, player);
    PlayerStateId(i32::from(
        world.players().form_data.hurt_states[profile as usize].hurt,
    ))
}

/// The state in which the player's transformation falls (`badata_entrypoint_24`).
#[doc(alias = "badata_entrypoint_24")]
pub fn falling_state<W: FormBounds>(world: &mut W, player: PlayerSlot) -> PlayerStateId {
    let profile = form_profile(world, player);
    PlayerStateId(i32::from(
        world.players().form_data.falling_states[profile as usize],
    ))
}

/// The state in which the player's transformation rests (`badata_entrypoint_34`).
#[doc(alias = "badata_entrypoint_34")]
pub fn resting_state<W: FormBounds>(world: &mut W, player: PlayerSlot) -> PlayerStateId {
    let profile = form_profile(world, player);
    PlayerStateId(i32::from(
        world.players().form_data.resting_states[profile as usize],
    ))
}

/// The state in which the player's transformation is knocked (`badata_entrypoint_27`). The
/// original classifies, drops the result and classifies again (the up-calls are made twice).
#[doc(alias = "badata_entrypoint_27")]
pub fn knocked_state<W: FormBounds>(world: &mut W, player: PlayerSlot) -> PlayerStateId {
    form_profile(world, player);
    let profile = form_profile(world, player);
    PlayerStateId(i32::from(
        world.players().form_data.knocked_states[profile as usize],
    ))
}

/// Who chooses the animation of a walk from its speed, for the profile of the player's state
/// (`badata_entrypoint_28`; `None` for the profiles that have none).
#[doc(alias = "badata_entrypoint_28")]
pub fn speed_animation<W: FormBounds>(world: &mut W, player: PlayerSlot) -> Option<SpeedAnimation> {
    match form_profile(world, player) {
        FormProfile::Pair | FormProfile::Banjo | FormProfile::PairLedgeHang => {
            Some(SpeedAnimation::Walk)
        }
        FormProfile::FirstPerson => Some(SpeedAnimation::FirstPerson),
        _ => None,
    }
}

/// The state in which a player that has just entered a map rests, by the profile of the arrival
/// (`badata_entrypoint_35`).
#[doc(alias = "badata_entrypoint_35")]
pub fn arrival_resting_state<W: PlayersState>(world: &W, player: PlayerSlot) -> PlayerStateId {
    let profile = arrival_form_profile(world, player);
    PlayerStateId(i32::from(
        world.players().form_data.resting_states[profile as usize],
    ))
}

/// The state a player arrives in, by the actor it rides (`badata_entrypoint_33`; the original
/// takes the player and does not read it): the actors 0x305, 0x171, 0x2A2 and 0x38A give the
/// third ride, the Chuffy ride, the fourth ride and the ride; any other actor the ride too.
#[doc(alias = "badata_entrypoint_33")]
pub fn riding_state<W: PlayersState>(world: &W) -> PlayerStateId {
    match world.players().handover.ride_actor() {
        0x305 => PlayerStateId::RIDE_THIRD,
        0x171 => PlayerStateId::RIDE_CHUFFY,
        0x2A2 => PlayerStateId::RIDE_FOURTH,
        _ => PlayerStateId::RIDE,
    }
}

/// The row of the fall-die mode's table for the profile of the player's state: the state, the
/// animation and three values (`badata_entrypoint_6`; `_22` is the state, [`fall_die_state`]).
#[doc(alias = "badata_entrypoint_6")]
pub fn fall_die_profile<W: FormBounds>(world: &mut W, player: PlayerSlot) -> FallDieProfile {
    let profile = form_profile(world, player);
    world.players().form_data.fall_die[profile as usize]
}

/// The row of the jump mode's table for the profile of the player's state: an animation and two
/// values (`badata_entrypoint_8`).
#[doc(alias = "badata_entrypoint_8")]
pub fn jump_profile<W: FormBounds>(world: &mut W, player: PlayerSlot) -> JumpProfile {
    let profile = form_profile(world, player);
    world.players().form_data.jump[profile as usize]
}

/// The row of the slide mode's table for the profile of the player's state: two animations and
/// their durations. The slide mode's first pair is `badata_entrypoint_13`'s answer, its second
/// `badata_entrypoint_12`'s.
#[doc(alias = "badata_entrypoint_12")]
#[doc(alias = "badata_entrypoint_13")]
pub fn slide_animations<W: FormBounds>(world: &mut W, player: PlayerSlot) -> AnimationPair {
    let profile = form_profile(world, player);
    world.players().form_data.slide[profile as usize]
}

/// Whether the profile of the player's state walks on the ground (`badata_entrypoint_14`: the byte
/// of the table, as it is).
#[doc(alias = "badata_entrypoint_14")]
pub fn walks_on_ground<W: FormBounds>(world: &mut W, player: PlayerSlot) -> u8 {
    let profile = form_profile(world, player);
    world.players().form_data.walks_on_ground[profile as usize]
}

/// Whether the profile of the player's state turns in rest (`badata_entrypoint_15`: the byte of
/// the table, as it is).
#[doc(alias = "badata_entrypoint_15")]
pub fn turns_in_rest<W: FormBounds>(world: &mut W, player: PlayerSlot) -> u8 {
    let profile = form_profile(world, player);
    world.players().form_data.turns_in_rest[profile as usize]
}

/// The state in which the player's transformation jumps (`badata_entrypoint_25`).
#[doc(alias = "badata_entrypoint_25")]
pub fn jumping_state<W: FormBounds>(world: &mut W, player: PlayerSlot) -> PlayerStateId {
    let profile = form_profile(world, player);
    PlayerStateId(i32::from(
        world.players().form_data.jumping_states[profile as usize],
    ))
}

/// The state of rest that a control lock puts the player in (`badata_entrypoint_30`; the original
/// takes the player and does not read it): locked, listening or waiting, the lock that faces
/// resting as the lock that listens; no state (0) for any other lock.
#[doc(alias = "badata_entrypoint_30")]
pub fn locked_rest_state(lock: ControlLock) -> PlayerStateId {
    match lock {
        ControlLock::LOCKED => PlayerStateId::REST_LOCKED,
        ControlLock::LISTENING | ControlLock::FACING => PlayerStateId::REST_LISTENING,
        ControlLock::WAITING => PlayerStateId::REST_WAITING,
        _ => PlayerStateId(0),
    }
}

/// One of the transformation's two lists of step sounds (`D_808010C8_badata`, `D_80801298_badata`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StepSoundTable {
    /// The first list (`badata_entrypoint_17`).
    Primary,
    /// The second list (`badata_entrypoint_19`).
    Alternate,
}

/// What [`step_sound`] hands out: the entry at the index (or entry 0 when the index is not below
/// the list's count), its pitch plus the list's pitch offset, and whether the index was in range.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StepSoundChoice {
    /// The sound of the entry.
    pub sound: i16,
    /// The entry's pitch plus the list's offset.
    pub pitch: f32,
    /// The entry's volume.
    pub volume: i16,
    /// Whether the index was below the list's count.
    pub in_range: bool,
}

impl StepSoundChoice {
    /// The answer in the form group 5's `StepSoundWorld` hands out: `more` is "in range".
    pub fn into_step_sound(self) -> PlayedStepSound {
        PlayedStepSound {
            sound: i32::from(self.sound),
            pitch: self.pitch,
            volume: i32::from(self.volume),
            more: self.in_range,
        }
    }
}

/// The entry at `index` of the step-sound list of the profile of the player's state, with the
/// list's pitch offset added (`func_80800AA4_badata`; `badata_entrypoint_17` reads
/// [`StepSoundTable::Primary`], `_19` [`StepSoundTable::Alternate`]). An index that is not below
/// the list's count (compared as signed numbers, with the count as stored) reads entry 0 and is
/// answered as out of range; the original writes the three values in that case too.
///
/// # Panics
///
/// "step_sound: a negative index" (glitch candidate: the original reads before the list) and
/// "step_sound: the list has no entry N" (a count beyond the list's length).
#[doc(alias = "func_80800AA4_badata")]
#[doc(alias = "badata_entrypoint_17")]
#[doc(alias = "badata_entrypoint_19")]
pub fn step_sound<W: FormBounds>(
    world: &mut W,
    player: PlayerSlot,
    table: StepSoundTable,
    index: i32,
) -> StepSoundChoice {
    let profile = form_profile(world, player);
    world.players().form_data.step_sound(table, profile, index)
}

/// [`step_sound`] in the form group 5's `StepSoundWorld` asks for: the list by the `second_list`
/// flag, the answer as the trait's `StepSound` (`more` is "in range"). A world's implementation of
/// the trait is this call: `form_data::step_sound_played(self, player, second_list, index)`.
///
/// # Panics
///
/// As [`step_sound`].
pub fn step_sound_played<W: FormBounds>(
    world: &mut W,
    player: PlayerSlot,
    second_list: bool,
    index: i32,
) -> PlayedStepSound {
    let table = if second_list {
        StepSoundTable::Alternate
    } else {
        StepSoundTable::Primary
    };
    step_sound(world, player, table, index).into_step_sound()
}

/// The pitch offset of the first step-sound list of the profile of the player's state
/// (`badata_entrypoint_18`).
#[doc(alias = "badata_entrypoint_18")]
pub fn step_pitch_offset<W: FormBounds>(world: &mut W, player: PlayerSlot) -> f32 {
    let profile = form_profile(world, player);
    world.players().form_data.step_sounds[profile as usize].pitch_offset
}

/// The music track played when a player dies (a literal of the code).
#[doc(alias = "badata_entrypoint_16")]
pub const fn death_track() -> i32 {
    11
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_death_track_is_the_literal_of_the_code() {
        assert_eq!(death_track(), 11);
    }

    /// A table with made-up rows (the original's tables are ROM content).
    fn made_up_data() -> FormData {
        let mut data = FormData {
            step_sound_sets: vec![
                vec![
                    StepSound {
                        sound: 10,
                        volume: 20,
                        pitch: 1.0,
                    },
                    StepSound {
                        sound: 11,
                        volume: 21,
                        pitch: 2.0,
                    },
                ],
                vec![StepSound {
                    sound: 30,
                    volume: 40,
                    pitch: 0.5,
                }],
            ],
            ..FormData::default()
        };
        data.step_sounds[FormProfile::Banjo as usize] = StepSoundList {
            set: 0,
            count: 2,
            pitch_offset: 0.25,
        };
        data.step_sounds_alternate[FormProfile::Banjo as usize] = StepSoundList {
            set: 1,
            count: 1,
            pitch_offset: -0.5,
        };
        data
    }

    #[test]
    fn a_step_sound_in_range_adds_the_lists_offset() {
        let data = made_up_data();
        let choice = data.step_sound(StepSoundTable::Primary, FormProfile::Banjo, 1);
        assert_eq!(
            choice,
            StepSoundChoice {
                sound: 11,
                pitch: 2.25,
                volume: 21,
                in_range: true
            }
        );
        let choice = data.step_sound(StepSoundTable::Alternate, FormProfile::Banjo, 0);
        assert_eq!(
            choice,
            StepSoundChoice {
                sound: 30,
                pitch: 0.0,
                volume: 40,
                in_range: true
            }
        );
    }

    #[test]
    fn an_index_not_below_the_count_reads_entry_zero_and_says_out_of_range() {
        let data = made_up_data();
        let choice = data.step_sound(StepSoundTable::Primary, FormProfile::Banjo, 2);
        assert_eq!(
            choice,
            StepSoundChoice {
                sound: 10,
                pitch: 1.25,
                volume: 20,
                in_range: false
            }
        );
        let choice = data.step_sound(StepSoundTable::Alternate, FormProfile::Banjo, 9);
        assert!(!choice.in_range);
        assert_eq!(choice.sound, 30);
    }

    #[test]
    #[should_panic(expected = "step_sound: a negative index -1")]
    fn a_negative_step_index_panics() {
        made_up_data().step_sound(StepSoundTable::Primary, FormProfile::Banjo, -1);
    }

    #[test]
    #[should_panic(expected = "step_sound: the list has no entry 2")]
    fn a_count_beyond_the_list_panics() {
        let mut data = made_up_data();
        data.step_sounds[FormProfile::Banjo as usize].count = 5;
        data.step_sound(StepSoundTable::Primary, FormProfile::Banjo, 2);
    }

    #[test]
    fn the_step_answer_converts_to_the_sounds_trait_form() {
        let choice = StepSoundChoice {
            sound: -3,
            pitch: 1.5,
            volume: 7,
            in_range: true,
        };
        let played = choice.into_step_sound();
        assert_eq!((played.sound, played.volume, played.more), (-3, 7, true));
        assert_eq!(played.pitch, 1.5);
    }

    #[test]
    fn a_control_lock_gives_the_rest_state_that_fits() {
        assert_eq!(
            locked_rest_state(ControlLock::LOCKED),
            PlayerStateId::REST_LOCKED
        );
        assert_eq!(
            locked_rest_state(ControlLock::LISTENING),
            PlayerStateId::REST_LISTENING
        );
        assert_eq!(
            locked_rest_state(ControlLock::FACING),
            PlayerStateId::REST_LISTENING
        );
        assert_eq!(
            locked_rest_state(ControlLock::WAITING),
            PlayerStateId::REST_WAITING
        );
        assert_eq!(locked_rest_state(ControlLock::NONE), PlayerStateId(0));
        assert_eq!(locked_rest_state(ControlLock(5)), PlayerStateId(0));
    }
}
