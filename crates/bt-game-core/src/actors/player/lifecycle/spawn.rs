//! A player's birth and placing: the spawn block and its functions (`overlays/ba/setup.c`).
//!
//! Wave 4c's rest of `g2/spawn` (layer L6) ports the twelve functions of the overlay `basetup`
//! that the lifecycle's two steps `SpawnInit` and `SpawnFree` (empty, already on main as
//! [`LifecycleStep`](crate::actors::player::lifecycle::LifecycleStep)) leave: [`enter_map`] (the map's
//! entry: where the player appears and in which state) and the eleven helpers it calls. The size
//! getter `basetup_entrypoint_0` is dropped (D-20).
//!
//! The helpers' bounds are the narrowest that serve each; [`SpawnBounds`] bundles what
//! [`enter_map`] and its arrival hook [`arrive`] need together. What no ported item serves yet is
//! asked of [`SpawnServices`] (a narrow trait, one required method each).
//!
//! Equivalence decisions:
//! - The original's `int` functions without a `return` (`func_80800008_basetup`,
//!   `func_80800194_basetup`) give nothing back; nobody reads the register (O5).
//! - `func_80800140_basetup` writes the hit point through its pointer; [`drop_to_floor`] returns
//!   the point (a miss leaves the point lowered by 1000, as the original does).
//! - The place [`enter_map`] works with is one local `Vec3` (the original addresses a local).
//! - [`find_entrance_marker`] hands the entrance on (the original's K&R register passes it
//!   through to the marker lookup).

use crate::actors::framework::props::node::NodePropRef;
use crate::actors::player::AbilityId;
use crate::actors::player::ControlLock;
use crate::actors::player::PartyMode;
use crate::actors::player::PlayerSlot;
use crate::actors::player::PlayerStateId;
use crate::actors::player::PlayerStateTimerId;
use crate::actors::player::PlayersState;
use crate::actors::player::ShoesMode;
use crate::actors::player::TransformationId;
use crate::actors::player::TransformationMask;
use crate::actors::player::abilities::AbilitiesWorld;
use crate::actors::player::api::PlayerWorld;
use crate::actors::player::api::main_player::BySlotWorld;
use crate::actors::player::appearance::AppearanceWorld;
use crate::actors::player::lifecycle::LifecycleWorld;
use crate::actors::player::lifecycle::handover::Arrival;
use crate::actors::player::party::PartyWorld;
use crate::actors::player::state_machine::DroneRequest;
use crate::actors::player::state_machine::StateMachineWorld;
use crate::actors::player::state_machine::WalkPace;
use crate::session::SessionWorld;
use crate::subsystems::collision::CollisionWorld;
use crate::subsystems::cutscene::CutsceneWorld;
use crate::subsystems::progress::{GameFlag, ProgressWorld};
use crate::world::manager::{LevelId, ManagerState, ManagerWorld, MapId, MapOptions};
use crate::world::spatial::GridWorld;
use crate::world::spatial::SurfaceFlags;
use crate::world::transit::entrance_marker_id;
use bt_core::math::vec3::Vec3;

/// The spawn's block (+0x100, 4 bytes): the spawn stores -1 in it; no function reads it
/// (spawn.md §3: kept as a field, the store is O7).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SpawnState {
    pub word: i32,
}

/// What the spawn asks of other groups and no ported item or service trait carries: the
/// death-match's spawn point (4d), the camera's turn (group 5), the node props' place and
/// parameter words (4a's `prop_control`), the two states of the form data (4c-3's
/// [`arrival_resting_state`](crate::actors::player::state_machine::form_data::arrival_resting_state)
/// and [`riding_state`](crate::actors::player::state_machine::form_data::riding_state)) and three
/// getters of the party. The concrete world forwards each to its owner's item.
pub trait SpawnServices {
    /// `_sudeathmatch_entrypoint_0`. The slot's death-match spawn point: the place, and a second
    /// vector whose `y` is the yaw; `None` without one.
    fn deathmatch_spawn_point(&mut self, player: PlayerSlot) -> Option<(Vec3, Vec3)>;
    /// `_plcamera_entrypoint_13`. Turns the slot's camera to a yaw.
    fn turn_camera(&mut self, player: PlayerSlot, yaw: f32);
    /// `_gspropctrl_entrypoint_11`. Where a node prop stands (the original writes it into the
    /// caller's vector).
    fn prop_place(&mut self, prop: NodePropRef) -> Vec3;
    /// `_gspropctrl_entrypoint_12`. The high part of a node prop's parameter: the yaw of a spawn.
    fn prop_yaw(&mut self, prop: NodePropRef) -> i32;
    /// `_gspropctrl_entrypoint_13`. The low part of a node prop's parameter: the scale of a node.
    fn prop_scale(&mut self, prop: NodePropRef) -> i32;
    /// `_badata_entrypoint_35`. The state the player rests in when it arrives.
    fn arrival_state(&mut self, player: PlayerSlot) -> PlayerStateId;
    /// `_badata_entrypoint_33`. The state the player rides in (the original takes the player and
    /// does not read it).
    fn riding_state(&mut self, player: PlayerSlot) -> PlayerStateId;
    /// `func_800F99FC`. Whether the party's swap is at its end.
    fn swap_at_end(&mut self) -> bool;
    /// `func_800F8B7C`. The party's byte "entered where left".
    fn entered_where_left(&mut self) -> bool;
    /// `func_800F8A50`. The yaw kept with the places the party was left at.
    fn party_left_yaw(&mut self) -> f32;
}

/// Everything [`enter_map`] and the hook [`arrive`] ask of a world, bundled.
pub trait SpawnBounds:
    PlayersState
    + LifecycleWorld
    + PartyWorld
    + ManagerState
    + ManagerWorld
    + ProgressWorld
    + CutsceneWorld
    + SessionWorld
    + GridWorld
    + CollisionWorld
    + StateMachineWorld
    + AbilitiesWorld
    + AppearanceWorld
    + PlayerWorld
    + BySlotWorld
    + SpawnServices
{
}

impl<W> SpawnBounds for W where
    W: PlayersState
        + LifecycleWorld
        + PartyWorld
        + ManagerState
        + ManagerWorld
        + ProgressWorld
        + CutsceneWorld
        + SessionWorld
        + GridWorld
        + CollisionWorld
        + StateMachineWorld
        + AbilitiesWorld
        + AppearanceWorld
        + PlayerWorld
        + BySlotWorld
        + SpawnServices
{
}

/// The map of the cloud cuckooland fix (`func_80800008_basetup`) and its two entrances.
const CLOUD_MAP_A: MapId = MapId(0x13A);
const CLOUD_ENTRANCE_A: i16 = 14;
const CLOUD_MAP_B: MapId = MapId(0x136);
const CLOUD_ENTRANCE_B: i16 = 27;
/// The game flag the fix asks for.
const CLOUD_FLAG: GameFlag = GameFlag(0x327);
/// The two maps with a small T-rex's entrance and their entrances.
const TREX_MAP_A: MapId = MapId(0x112);
const TREX_ENTRANCE_A: i16 = 15;
const TREX_MAP_B: MapId = MapId(0x116);
const TREX_ENTRANCE_B: i16 = 2;
/// The map options the clockwork switch asks for (`func_800EA068(8)`).
const CLOCKWORK_SWITCH_MAP: MapOptions = MapOptions(8);
/// The map options that make the walk's factor come from the prop (`func_800EA068(4)`).
const PROP_WALK_FACTOR_MAP: MapOptions = MapOptions(4);
/// The ability the clockwork switch asks for.
const CLOCKWORK_SWITCH_ABILITY: AbilityId = AbilityId::BREEGULL_BLASTER;
/// The map the first person's mark is cleared on, and the maps of the arrival transformations.
const MARK_CLEARING_MAP: MapId = MapId(0x116);
const SNOW_CASTLE_MAP: MapId = MapId(0x182);
const SUBMARINE_MAP: MapId = MapId(0x188);
/// The level in which the first person's interrupt flag is set (`D_8012762C == 0x1B`).
const FIRST_PERSON_LEVEL: LevelId = LevelId(0x1B);
/// The transformation with no spawn (`enter_map` leaves the player out of play).
const NO_SPAWN_TRANSFORMATION: TransformationId = TransformationId(4);
/// The level feature that keeps the player out of play (`_gclevel_entrypoint_4(1)`).
const NO_PLAYER_LEVEL_FEATURE: i32 = 1;
/// The marker kind of the entrance props and the offset of an entrance's own kind.
const ENTRANCE_PROP_KIND: i32 = 0x52;
/// The state of a player that arrives while Mumbo casts (`bs_setState(0x11E)`).
const MUMBO_CASTING_STATE: PlayerStateId = PlayerStateId(0x11E);
/// The state a swapped-in player waits in (`bs_setState(0xED)`).
const SWAPPING_STATE: PlayerStateId = PlayerStateId(0xED);
/// The arrival states of the drone's hook: Banjo-Kazooie with the switch, the first person
/// without and with the switch.
const ARRIVAL_STATE_SWITCH: PlayerStateId = PlayerStateId(200);
pub const ARRIVAL_STATE_FIRST_PERSON: PlayerStateId = PlayerStateId(201);
pub const ARRIVAL_STATE_FIRST_PERSON_SWITCH: PlayerStateId = PlayerStateId(203);
/// The surfaces the floor probe skips (the original's literal 0x420025).
const FLOOR_SKIP: SurfaceFlags = SurfaceFlags(0x42_0025);
/// The probe's drop below the point.
const FLOOR_PROBE_DROP: f32 = 1000.0;
/// The turn of the arrival `TURNED`.
const TURN_AROUND: f32 = 180.0;
/// The walk factor's scale (`0.1f`, the overlay's literal).
const WALK_FACTOR_SCALE: f32 = 0.1;

/// Clears the water state of the player at two entrances of the cloud cuckooland maps when the
/// game flag 0x327 is set and no cutscene runs (`func_80800008_basetup`; the original has no
/// `return`, \[D\]: nothing reads the register).
#[doc(alias = "func_80800008_basetup")]
pub fn fix_cloud_cuckooland<W: PlayersState + ManagerState + CutsceneWorld + ProgressWorld>(
    world: &mut W,
    player: PlayerSlot,
) {
    let map = world.manager().current_map();
    let entrance = world.manager().map_entrance();
    if !world.in_cutscene()
        && ((map == CLOUD_MAP_A && entrance == CLOUD_ENTRANCE_A)
            || (map == CLOUD_MAP_B && entrance == CLOUD_ENTRANCE_B))
        && world.progress_flag(CLOUD_FLAG)
    {
        world.player_mut(player).water.reset();
    }
}

/// Takes the shoes off a player that arrives under water in shoes: Banjo-Kazooie in the shoes 2
/// to 5 loses them (mode 1), Kazooie in the shoes 3 to 5 gets mode 2 (`func_80800080_basetup`).
#[doc(alias = "func_80800080_basetup")]
pub fn take_off_shoes_in_water<W: PlayersState + LifecycleWorld + AbilitiesWorld>(
    world: &mut W,
    player: PlayerSlot,
) {
    let mode = world.player(player).shoes.mode();
    if world.medium_class(player).0 == 0 {
        return;
    }
    let transformation = world.player(player).common.transformation();
    if let Some(shoes) = shoes_under_water(transformation, mode) {
        world.set_shoes(player, shoes);
    }
}

/// The mode the shoes are set to under water, if they change: Banjo-Kazooie in the shoes 2 to 5
/// gets none, Kazooie in the shoes 3 to 5 the mode 2.
fn shoes_under_water(transformation: TransformationId, mode: ShoesMode) -> Option<ShoesMode> {
    let shoes_on = |lowest: ShoesMode| (lowest..=ShoesMode::SPRINGY_STEP_SHOES).contains(&mode);
    match transformation {
        TransformationId::BANJO_KAZOOIE if shoes_on(ShoesMode::AVAILABLE) => Some(ShoesMode::NONE),
        TransformationId::KAZOOIE if shoes_on(ShoesMode::TURBO_TRAINERS) => {
            Some(ShoesMode::AVAILABLE)
        }
        _ => None,
    }
}

/// Casts a ray 1000 down from a point and returns where it hits; a miss gives the point lowered
/// by 1000 (`func_80800140_basetup`: the original writes the result through its pointer).
#[doc(alias = "func_80800140_basetup")]
pub fn drop_to_floor<W: CollisionWorld>(world: &mut W, point: &Vec3) -> Vec3 {
    let mut to = Vec3 {
        y: point.y - FLOOR_PROBE_DROP,
        ..*point
    };
    let mut normal = Vec3::ZERO;
    world.segment_hit(point, &mut to, &mut normal, FLOOR_SKIP);
    to
}

/// Drops the two points of the small T-rex's entrances to the floor: outside a cutscene, at the
/// map 0x112 entrance 0xF or the map 0x116 entrance 2, for the transformation 0x12
/// (`func_80800194_basetup`; the original has no `return`, \[D\]).
#[doc(alias = "func_80800194_basetup")]
pub fn fix_small_trex<W: PlayersState + ManagerState + CutsceneWorld + CollisionWorld>(
    world: &mut W,
    player: PlayerSlot,
    a: &mut Vec3,
    b: &mut Vec3,
) {
    let transformation = world.player(player).common.transformation();
    let map = world.manager().current_map();
    let entrance = world.manager().map_entrance();
    if !world.in_cutscene()
        && ((map == TREX_MAP_A && entrance == TREX_ENTRANCE_A)
            || (map == TREX_MAP_B && entrance == TREX_ENTRANCE_B))
        && transformation == TransformationId::TREX_SMALL
    {
        *a = drop_to_floor(world, a);
        *b = drop_to_floor(world, b);
    }
}

/// The marker of an entrance: the first node prop with the entrance's marker kind
/// (`func_808006F0_basetup`; the original has no `return` and hands the search's result through,
/// \[D\]; its K&R argument is the entrance the marker lookup reads).
#[doc(alias = "func_808006F0_basetup")]
pub fn find_entrance_marker<W: SessionWorld + GridWorld>(
    world: &mut W,
    entrance: i32,
) -> Option<NodePropRef> {
    let kind = entrance_marker_id(world, entrance);
    world.first_prop_with_id(kind, None)
}

/// The prop of an entrance: none while a special sequence runs; else the first node prop of the
/// kind 0x52, plus the entrance when it is 1 to 0x28 (`func_8080071C_basetup`).
#[doc(alias = "func_8080071C_basetup")]
pub fn find_entrance_prop<W: SessionWorld + GridWorld>(
    world: &mut W,
    entrance: i32,
) -> Option<NodePropRef> {
    if world.in_special_sequence() {
        return None;
    }
    world.first_prop_with_id(entrance_prop_kind(entrance), None)
}

/// The kind of the prop of an entrance: 0x52, plus the entrance when it is 1 to 0x28.
fn entrance_prop_kind(entrance: i32) -> i32 {
    if entrance > 0 && entrance < 0x29 {
        ENTRANCE_PROP_KIND + entrance
    } else {
        ENTRANCE_PROP_KIND
    }
}

/// The transformation the player enters the map as: the hand-over's, changed by the clockwork
/// switch (Banjo-Kazooie with the switch becomes 9), by the map 0x116 (9 becomes Banjo-Kazooie
/// and the first person's mark is cleared) and by a death-match map (0xC on the map 0x182, 6 on
/// the map 0x188, else 9), which is stored in the hand-over (`func_80800778_basetup`; the
/// original's argument is unused).
#[doc(alias = "func_80800778_basetup")]
pub fn choose_transformation<W: PlayersState + ManagerState + ManagerWorld + ProgressWorld>(
    world: &mut W,
    _player: PlayerSlot,
) -> TransformationId {
    let mut chosen = world.players().handover.transformation();
    if chosen == TransformationId::BANJO_KAZOOIE {
        if world.map_has(CLOCKWORK_SWITCH_MAP) && world.ability_learned(CLOCKWORK_SWITCH_ABILITY) {
            chosen = TransformationId(9);
        }
    } else if chosen == TransformationId(9) && world.manager().current_map() == MARK_CLEARING_MAP {
        world.players_mut().handover.set_first_person_mark(0);
        chosen = TransformationId::BANJO_KAZOOIE;
    }
    if world.map_has(MapOptions::DEATHMATCH) {
        chosen = match world.manager().current_map() {
            SNOW_CASTLE_MAP => TransformationId(12),
            SUBMARINE_MAP => TransformationId(6),
            _ => TransformationId(9),
        };
        world.players_mut().handover.set_transformation(chosen);
    }
    chosen
}

/// The state the player starts in: the timers of the wading boots and the turbo trainers from the
/// hand-over; a ride actor gives the riding state, Mumbo casting 0x11E, else the cloud
/// cuckooland's fix and the arrival's resting state; then the shoes' fix under water
/// (`func_808002D4_basetup`).
#[doc(alias = "func_808002D4_basetup")]
pub fn start_state<W>(world: &mut W, player: PlayerSlot)
where
    W: PlayersState
        + LifecycleWorld
        + AbilitiesWorld
        + ManagerState
        + CutsceneWorld
        + ProgressWorld
        + StateMachineWorld
        + SpawnServices,
{
    let handover = world.players().handover;
    let timers = &mut world.player_mut(player).state_timers;
    timers.set(PlayerStateTimerId::WADING_BOOTS, handover.boots_time());
    timers.set(PlayerStateTimerId::TURBO_TRAINERS, handover.trainers_time());
    if handover.ride_actor() != 0 {
        let state = world.riding_state(player);
        world.set_state(player, state);
    } else if handover.mumbo_casting() != 0 {
        world.set_state(player, MUMBO_CASTING_STATE);
    } else {
        fix_cloud_cuckooland(world, player);
        let state = world.arrival_state(player);
        world.set_state(player, state);
    }
    take_off_shoes_in_water(world, player);
}

/// Finishes a spawn that does not start a state of its own: the state 0 gets the start state;
/// a player that is not the main player takes its control lock or the drone's state (while the
/// main player is the clockwork Kazooie) and has its parked member's camera restored; the
/// controlled Kazooie that swaps, the golden goliath and the clockwork Kazooie become the main
/// player (`func_80800394_basetup`).
///
/// # Panics
///
/// As the world's own items do (a slot that holds no player).
#[doc(alias = "func_80800394_basetup")]
pub fn finish_spawn<W>(world: &mut W, player: PlayerSlot)
where
    W: PlayersState
        + LifecycleWorld
        + AbilitiesWorld
        + PartyWorld
        + PlayerWorld
        + ManagerState
        + CutsceneWorld
        + ProgressWorld
        + StateMachineWorld
        + SpawnServices,
{
    let swapping = world.party_mode() == PartyMode::SWAPPING;
    let controlled = PartyWorld::is_controlled(world, player);
    let transformation = world.player(player).common.transformation();
    if world.current_state(player).0 == 0 {
        start_state(world, player);
    }
    if controlled {
        let becomes_main = match transformation {
            TransformationId::KAZOOIE => swapping,
            TransformationId::GOLDEN_GOLIATH | TransformationId::CLOCKWORK_KAZOOIE => true,
            _ => false,
        };
        if becomes_main {
            world.set_main_player(player);
        }
        return;
    }
    let transformation = world.player(player).common.transformation();
    let main = world.main_player();
    if PlayerWorld::has_transformation_in(world, main, TransformationMask::CLOCKWORK_KAZOOIE) {
        if world.is_split_up() && transformation == TransformationId::BANJO {
            world.set_control_lock(player, ControlLock::LISTENING);
        } else {
            let state = world.drone_state(player, DroneRequest::WaitForClockwork);
            world.set_state(player, state);
        }
    } else if swapping {
        world.set_state(player, SWAPPING_STATE);
    } else {
        world.set_control_lock(player, ControlLock::LISTENING);
    }
    if world.member_is_parked(transformation) {
        world.restore_member_camera(player, transformation);
    }
}

/// Whether the spawn is settled by what is going on and needs nothing more of [`enter_map`]:
/// during a cutscene or the director, [`finish_spawn`]; a player that is not the main player
/// finishes and (apart, not swapping, the party's byte set) has its camera turned to where the
/// others were left; at the swap's end Banjo starts its state; during a swap or while a ride actor
/// was handed over, [`finish_spawn`]; with the party apart and its byte set, the player is put
/// where it was left and turned the way it was (`func_80800534_basetup`).
#[doc(alias = "func_80800534_basetup")]
pub fn spawn_settled<W>(world: &mut W, player: PlayerSlot) -> bool
where
    W: PlayersState
        + LifecycleWorld
        + AbilitiesWorld
        + PartyWorld
        + PlayerWorld
        + ManagerState
        + CutsceneWorld
        + ProgressWorld
        + StateMachineWorld
        + SpawnServices,
{
    if world.in_cutscene() || world.cutscene_playing() {
        finish_spawn(world, player);
        return true;
    }
    if !PartyWorld::is_controlled(world, player) {
        finish_spawn(world, player);
        if !world.swap_at_end()
            && !world.swap_running()
            && world.entered_where_left()
            && world.is_split_up()
        {
            let yaw = world.party_left_yaw();
            world.turn_camera(player, yaw);
        }
        return true;
    }
    if world.swap_at_end() {
        if world.player(player).common.transformation() == TransformationId::BANJO {
            start_state(world, player);
        }
        return true;
    }
    if world.swap_running() {
        finish_spawn(world, player);
        return true;
    }
    if world.entered_where_left() && world.is_split_up() {
        let transformation = world.player(player).common.transformation();
        let (position, _) = world.left_at(transformation);
        PlayerWorld::place(world, player, &position);
        let yaw = world.party_left_yaw();
        let yaw_block = &mut world.player_mut(player).yaw;
        yaw_block.set_ideal(yaw);
        yaw_block.apply_ideal();
        let camera_yaw = world.party_left_yaw();
        world.turn_camera(player, camera_yaw);
        finish_spawn(world, player);
        return true;
    }
    if world.players().handover.ride_actor() != 0 {
        finish_spawn(world, player);
        return true;
    }
    false
}

/// The drone's arrival hook: the state the player rests in after it walked to its spawn: the
/// arrival's resting state, or 0xC8 for Banjo-Kazooie with the clockwork switch and 0xC9 or 0xCB
/// (with the switch's map) for the first person; the first person's interrupt flag is cleared
/// (`basetup_entrypoint_1`; the original's first argument is unused).
#[doc(alias = "basetup_entrypoint_1")]
#[doc(alias = "_basetup_entrypoint_1")]
pub fn arrive<W>(world: &mut W, _unused: i32, slot: PlayerSlot)
where
    W: PlayersState + ManagerWorld + ProgressWorld + StateMachineWorld + SpawnServices,
{
    let resting = world.arrival_state(slot);
    let switch_map = world.map_has(CLOCKWORK_SWITCH_MAP);
    let transformation = world.players().handover.transformation();
    // Only Banjo-Kazooie asks for the ability (the original's call order).
    let switch_learned = transformation == TransformationId::BANJO_KAZOOIE
        && switch_map
        && world.ability_learned(CLOCKWORK_SWITCH_ABILITY);
    let state = hook_state(resting, transformation, switch_map, switch_learned);
    world
        .player_mut(slot)
        .common
        .set_first_person_by_interrupt(0);
    world.set_state(slot, state);
}

/// The state of the drone's hook: the resting state, 0xC8 for Banjo-Kazooie with the switch (the
/// map's and the ability), 0xC9 or 0xCB for the first person (with the switch's map).
fn hook_state(
    resting: PlayerStateId,
    transformation: TransformationId,
    switch_map: bool,
    switch_learned: bool,
) -> PlayerStateId {
    if transformation == TransformationId::BANJO_KAZOOIE {
        if switch_learned {
            ARRIVAL_STATE_SWITCH
        } else {
            resting
        }
    } else if transformation == TransformationId(9) {
        if switch_map {
            ARRIVAL_STATE_FIRST_PERSON_SWITCH
        } else {
            ARRIVAL_STATE_FIRST_PERSON
        }
    } else {
        resting
    }
}

/// Places a player where the map is entered and starts it in the state its arrival asks for; out
/// of play without an entrance (`basetup_entrypoint_2`): the transformation 4 or the level's
/// feature 1 leave it out of play; [`spawn_settled`] may settle it; else the entrance's marker
/// and prop (or the death-match's spawn point) give the place and the yaw, [`choose_transformation`]
/// the transformation (the first person's gets its shoes off and its trainers' time cleared), the
/// player is made that transformation, its model reloaded and put at the place; the arrival
/// `TURNED` turns it around (or sets the clockwork switch's arrival); a prop makes the player walk
/// to the place as a drone, [`arrive`] its hook.
#[doc(alias = "basetup_entrypoint_2")]
#[doc(alias = "_basetup_entrypoint_2")]
pub fn enter_map<W: SpawnBounds>(world: &mut W, player: PlayerSlot) {
    let transformation = world.player(player).common.transformation();
    if transformation == NO_SPAWN_TRANSFORMATION
        || world.level_feature(NO_PLAYER_LEVEL_FEATURE) != 0
    {
        world.set_active(player, 0);
        return;
    }
    if spawn_settled(world, player) {
        return;
    }
    let entrance = i32::from(world.manager().map_entrance());
    let marker = find_entrance_marker(world, entrance);
    let mut spot = Vec3::ZERO;
    let mut yaw = 0.0;
    let prop = if marker.is_some() {
        find_entrance_prop(world, entrance)
    } else if let Some((point, turn)) = world.deathmatch_spawn_point(player) {
        spot = point;
        yaw = turn.y;
        None
    } else {
        world.set_active(player, 0);
        return;
    };
    let mut chosen = choose_transformation(world, player);
    if chosen == TransformationId(9) {
        world.set_shoes(player, ShoesMode::NONE);
        world.players_mut().handover.set_trainers_time(0.0);
        if prop.is_some() && world.players().handover.first_person_mark() == 0 {
            chosen = world.players().handover.transformation();
        } else {
            let by_interrupt = i32::from(world.manager().level == FIRST_PERSON_LEVEL);
            world
                .player_mut(player)
                .common
                .set_first_person_by_interrupt(by_interrupt);
        }
    }
    world.set_transformation(player, chosen);
    world.reload_model(player);
    world.set_active(player, 0);
    if let Some(marker) = marker {
        spot = world.prop_place(marker);
        yaw = world.prop_yaw(marker) as f32;
    }
    world.set_active(player, 1);
    world.player_mut(player).spawn.word = -1;
    if world.players().handover.arrival() == Arrival::TURNED {
        if world.map_has(CLOCKWORK_SWITCH_MAP) && world.ability_learned(CLOCKWORK_SWITCH_ABILITY) {
            world.players_mut().handover.set_arrival(Arrival::PLAIN);
        } else {
            yaw += TURN_AROUND;
        }
    }
    let yaw_block = &mut world.player_mut(player).yaw;
    yaw_block.set_ideal(yaw);
    yaw_block.apply_ideal();
    if let Some(prop) = prop {
        let mut factor = 1.0;
        if world.map_has(PROP_WALK_FACTOR_MAP) {
            factor = world.prop_scale(prop) as f32 * WALK_FACTOR_SCALE;
        }
        let mut at = world.prop_place(prop);
        fix_small_trex(world, player, &mut at, &mut spot);
        PlayerWorld::place(world, player, &at);
        start_state(world, player);
        world.reset_drone_walk_of(player);
        world.set_drone_on_arrival(player, Some(arrive::<W>), player.0);
        world.walk_to(player, &spot, WalkPace::Duration(factor));
    } else {
        PlayerWorld::place(world, player, &spot);
        start_state(world, player);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RESTING: PlayerStateId = PlayerStateId(0x50);

    #[test]
    fn banjo_kazooie_loses_the_shoes_2_to_5_under_water() {
        let bk = TransformationId::BANJO_KAZOOIE;
        for mode in [
            ShoesMode::AVAILABLE,
            ShoesMode::TURBO_TRAINERS,
            ShoesMode::SPRINGY_STEP_SHOES,
        ] {
            assert_eq!(shoes_under_water(bk, mode), Some(ShoesMode::NONE));
        }
        assert_eq!(shoes_under_water(bk, ShoesMode::NONE), None);
        assert_eq!(shoes_under_water(bk, ShoesMode(6)), None);
    }

    #[test]
    fn kazooie_keeps_the_shoes_2_and_takes_the_others_to_mode_2() {
        let kazooie = TransformationId::KAZOOIE;
        assert_eq!(shoes_under_water(kazooie, ShoesMode::AVAILABLE), None);
        assert_eq!(
            shoes_under_water(kazooie, ShoesMode::TURBO_TRAINERS),
            Some(ShoesMode::AVAILABLE)
        );
        assert_eq!(
            shoes_under_water(kazooie, ShoesMode::SPRINGY_STEP_SHOES),
            Some(ShoesMode::AVAILABLE)
        );
        assert_eq!(
            shoes_under_water(TransformationId::BANJO, ShoesMode::TURBO_TRAINERS),
            None
        );
    }

    #[test]
    fn the_entrance_prop_kind_adds_the_entrances_1_to_0x28() {
        assert_eq!(entrance_prop_kind(0), 0x52);
        assert_eq!(entrance_prop_kind(1), 0x53);
        assert_eq!(entrance_prop_kind(0x28), 0x52 + 0x28);
        assert_eq!(entrance_prop_kind(0x29), 0x52);
        assert_eq!(entrance_prop_kind(-1), 0x52);
        assert_eq!(entrance_prop_kind(i32::MAX), 0x52);
    }

    #[test]
    fn the_hook_state_of_banjo_kazooie_needs_the_map_and_the_ability() {
        let bk = TransformationId::BANJO_KAZOOIE;
        assert_eq!(hook_state(RESTING, bk, true, true), ARRIVAL_STATE_SWITCH);
        assert_eq!(hook_state(RESTING, bk, true, false), RESTING);
        assert_eq!(hook_state(RESTING, bk, false, false), RESTING);
    }

    #[test]
    fn the_hook_state_of_the_first_person_follows_the_map_alone() {
        let first = TransformationId(9);
        assert_eq!(
            hook_state(RESTING, first, false, false),
            ARRIVAL_STATE_FIRST_PERSON
        );
        assert_eq!(
            hook_state(RESTING, first, true, false),
            ARRIVAL_STATE_FIRST_PERSON_SWITCH
        );
    }

    #[test]
    fn the_hook_state_of_the_others_is_the_resting_state() {
        assert_eq!(
            hook_state(RESTING, TransformationId::BANJO, true, true),
            RESTING
        );
    }
}
