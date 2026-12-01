//! The player object, the order in which its subsystems are set up and updated,
//! and its flags.
//!
//! The driver (`core2/1E72180.c`, `core2/1ECD170.c`): [`init_player`], [`free_player_blocks`],
//! [`update_player_blocks`], [`defer_call`], [`draw_player`], [`free_player`] and
//! [`update_player`]. The three lists of calls are `const` slices of [`LifecycleStep`] that
//! [`LifecycleWorld::run_step`] dispatches; the tests, the hand-over's setters and the state
//! change between them are the driver's own and go through the trait [`DriverWorld`].
//!
//! The TUs this module receives are listed under
//! `bt_game::actors::player::lifecycle` in `docs/TU_MAP.md` and `docs/TU_MAP_OVERLAYS.md`.

pub mod attach;
pub mod common;
pub mod flags;
pub mod handover;
pub mod queries;
pub mod spawn;
pub mod switches;

use crate::actors::framework::world::GfxWorld;
use crate::actors::player::ControlLock;
use crate::actors::player::ControlMask;
use crate::actors::player::MediumClass;
use crate::actors::player::MovementClass;
use crate::actors::player::OptionalComponent;
use crate::actors::player::Player;
use crate::actors::player::PlayerExtent;
use crate::actors::player::PlayerFlagId;
use crate::actors::player::PlayerSlot;
use crate::actors::player::PlayerStateId;
use crate::actors::player::PlayerStateTimerId;
use crate::actors::player::PlayersState;
use crate::actors::player::ShoesMode;
use crate::actors::player::StateClass;
use crate::actors::player::StateTraits;
use crate::actors::player::TransformationId as Transformation;
use crate::actors::player::TransformationId;
use crate::actors::player::abilities::AbilitiesWorld;
use crate::actors::player::appearance::AppearanceWorld;
use crate::actors::player::input::PlayerInputWorld;
use crate::actors::player::lifecycle::handover::Arrival;
use crate::actors::player::party::PartyWorld;
use crate::actors::player::state_machine::{StateMachineWorld, state_class};
use crate::subsystems::camera::CameraState;
use crate::subsystems::camera::CameraWorld;
use crate::subsystems::camera::controller::ControllerMode;
use crate::subsystems::camera::views::view_is_shown;
use crate::subsystems::cheats::{Cheat, CheatTablesQuery, cheat_active};
use crate::subsystems::progress::{GameFlag, ProgressWorld};
use crate::world::manager::{ManagerState, ManagerWorld, MapOptions, WorldState, map_has};
use crate::world::transit::warp_request::warp_changes_level;
use bt_core::math::vec3;
use bt_core::math::vec3::Vec3;
use bt_render::animation::AnimationEvaluator;
use bt_render::gfx::display_list::DisplayList;

/// The call the update makes once after every block, with its argument.
pub type DeferredCall<W> = (fn(&mut W, i32), i32);

/// The lifecycle's block (+0xB8, 0xC bytes).
pub struct Lifecycle<W> {
    /// +0x00, +0x04: the call the update makes once, after every block, and its argument. The
    /// update and the init clear only the word +0x00; the argument left behind is not state
    /// (O10, lifecycle.md §3).
    pub deferred: Option<DeferredCall<W>>,
    /// +0x08: set by the init, cleared by the free \[O1: both store a literal\].
    pub alive: bool,
}

impl<W> Default for Lifecycle<W> {
    /// The block as the original's allocation leaves it (zeroed; step K0-E).
    fn default() -> Self {
        Self {
            deferred: Default::default(),
            alive: Default::default(),
        }
    }
}

/// Puts a player in play or out of it: stores the word `active` as it comes \[O1\] and shows
/// (not 0) or hides (0) the player's camera view, by the camera's mode 2 (dynamic) or 1 (none).
///
/// # Panics
///
/// "set_active: the player's view slot holds no camera" where the original asks the lookup of
/// `func_800A4C88`, which has no return statement, for a camera that is not there (glitch
/// candidate; `new_player` calls it right after the view is bound).
#[doc(alias = "func_800F44DC")]
pub fn set_active<W: PlayersState + CameraWorld>(world: &mut W, player: PlayerSlot, active: i32) {
    world.player_mut(player).active = active;
    let camera = world
        .player_camera(player)
        .expect("set_active: the player's view slot holds no camera");
    let mode = if active != 0 {
        ControllerMode::DYNAMIC
    } else {
        ControllerMode::NONE
    };
    world.set_camera_mode(camera, mode);
}

/// T36. One call of the lifecycle's init, free and update lists (`<Block><Phase>`, in the
/// lists' order; R-lifecycle §3.4). The draw calls and the defragmentation are not steps
/// (lifecycle.md §6).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LifecycleStep {
    // ---- init (`func_80098C48`), 61 calls
    SwitchesInit,
    DroneMemoryInit,
    StateMemoryInit,
    CommonInit,
    ButtonsInit,
    StateHelpersInit,
    PositionInit,
    DroneInit,
    DustInit,
    FallDamageInit,
    FlagsInit,
    WaterInit,
    StickInit,
    ActionInputInit,
    InvisibilityInit,
    BoneOverridesInit,
    StateTableInit,
    StateInit,
    RegenerationInit,
    ControlMaskInit,
    EggSelectionInit,
    EggCursorInit,
    FirstPersonInit,
    BackpackPoseInit,
    EggFuseInit,
    CameraInit,
    CoughInit,
    DeathTriggerInit,
    DeathmatchInit,
    DuoInit,
    AttachInit,
    WorldBoundsInit,
    InterruptInit,
    PhysicsInit,
    InvulnerabilityInit,
    PitchInit,
    ClimbTargetInit,
    ControlLocksInit,
    RollInit,
    TurnControlInit,
    TractionOverrideInit,
    AppearanceInit,
    EyeBlinkInit,
    FaceSequenceInit,
    BreathBubblesInit,
    StateTimersInit,
    CarryInit,
    CollisionInit,
    MumboInit,
    AnimationInit,
    LightQueryInit,
    ModelInit,
    MarkerInit,
    #[doc(alias = "_basetup_entrypoint_4")]
    #[doc(alias = "basetup_entrypoint_4")]
    SpawnInit,
    SoundsInit,
    FloorTintInit,
    ShoesInit,
    HitSpheresInit,
    SquashInit,
    FootstepsInit,
    RootMotionInit,
    // ---- free (`func_80098E64`), 34 block calls after `bs_setState(0x5A)`
    AttachFree,
    MarkerFree,
    BreathBubblesFree,
    EggFuseFree,
    StateTimersFree,
    EggCursorFree,
    EggSelectionFree,
    ModelFree,
    LightQueryFree,
    AnimationFree,
    CollisionFree,
    CarryFree,
    MumboFree,
    #[doc(alias = "_basetup_entrypoint_3")]
    #[doc(alias = "basetup_entrypoint_3")]
    SpawnFree,
    SoundsFree,
    FloorTintFree,
    ShoesFree,
    SquashFree,
    FootstepsFree,
    RootMotionFree,
    StateMemoryFree,
    DroneMemoryFree,
    BackpackPoseFree,
    DuoFree,
    HitSpheresFree,
    FirstPersonFree,
    ControlMaskFree,
    ButtonsFree,
    CoughFree,
    DeathmatchFree,
    DeathTriggerFree,
    InvisibilityFree,
    SwitchesFree,
    CameraFree,
    // ---- update (`func_800991B0`), 46 block calls
    ModelUpdate,
    InterruptUpdate,
    ControlLocksUpdate,
    StateTimersUpdate,
    AppearanceUpdate,
    ButtonsUpdate,
    StickUpdate,
    ActionInputUpdate,
    DuoUpdate,
    StateUpdate,
    PhysicsUpdate,
    RootMotionUpdate,
    PositionUpdate,
    FallDamageUpdate,
    CollisionUpdate,
    PitchUpdate,
    RollUpdate,
    TurnControlUpdate,
    BreathBubblesUpdate,
    AnimationUpdate,
    FloorTintUpdate,
    ClimbTargetUpdate,
    FaceSequenceUpdate,
    EyeBlinkUpdate,
    DustUpdate,
    PositionUpdateLate,
    MarkerUpdate,
    CarryUpdate,
    WaterUpdate,
    InvulnerabilityUpdate,
    CommonUpdate,
    CameraUpdate,
    EggSelectionUpdate,
    DeathmatchUpdate,
    CoughUpdate,
    EggCursorUpdate,
    InvisibilityUpdate,
    MumboUpdate,
    FirstPersonUpdate,
    SquashUpdate,
    ShoesUpdate,
    ModelUpdateLate,
    LightQueryUpdate,
    HealthRegeneration,
    DeathTriggerUpdate,
    WorldBoundsUpdate,
}

/// F7. `player::lifecycle`.
pub trait LifecycleWorld {
    /// The lifecycle's own calls of the blocks' init, free, update, draw and defragmentation functions, in the original's order (R-lifecycle, §3.4). One stub per step, at the step's original.
    fn run_step(&mut self, player: PlayerSlot, step: LifecycleStep);
    /// `func_800F43A8`. A new player for a slot: every block zeroed, then initialised; in play.
    fn new_player(&mut self, slot: PlayerSlot);
    /// `func_800F3880`, `func_80098E64`. Hands the player's state over to the next map, leaves the state (state 0x5A), frees every block and the player.
    fn free_player(&mut self, player: PlayerSlot);
    /// `func_800F468C`, `func_800991B0`. A frame of a player that is in play and not held, while the world plays.
    fn update_player(&mut self, player: PlayerSlot);
    /// `func_80098BA8`. Draws the player's model if the control mask lets it.
    fn draw_player(&mut self, player: PlayerSlot, list: &mut DisplayList);
    /// `func_80098BE0`. The player's overlays in its own pane.
    fn draw_overlays(&mut self, player: PlayerSlot);
    /// `func_800F44DC`. Sets "in play" and shows or hides the player's camera pane.
    fn set_active(&mut self, player: PlayerSlot, active: i32);
    /// `_basetup_entrypoint_2`. Places a new player where the map is entered and in the state its arrival asks for; out of play without an entrance.
    fn enter_map(&mut self, player: PlayerSlot);
    /// `func_800A3410`. Makes the player a transformation (the common state's byte and what follows from it); group 2 fixes the contract.
    fn set_transformation(&mut self, player: PlayerSlot, transformation: TransformationId);
    /// `func_800F40EC`. 0, 1 or 2: in the air or under water, from the state's traits (the submarine: from the water's depth; the jump state asks its own function).
    fn medium_class(&mut self, player: PlayerSlot) -> MediumClass;
    /// `func_800F3ED0`, `func_800F5C94`. The movement class, 0 to 0x10: from two flags, the state's class, the shoes, the state, and at last whether the player attacks.
    fn movement_class(&mut self, player: PlayerSlot) -> MovementClass;
    /// `func_800A3048`. The player's size factor (the cheat 7).
    fn size_factor(&mut self, player: PlayerSlot) -> f32;
    /// `func_800A3148`. The cylinder others push the player out of.
    fn extent(&mut self, player: PlayerSlot) -> PlayerExtent;
    /// `func_800A30B4`. The box of that cylinder, as two corners relative to the player.
    fn extent_box(&mut self, player: PlayerSlot) -> (Vec3, Vec3);
    /// `func_800A3970`. Plays the hurt sound (0: the transformation's own) unless one played a short while ago; a clockwork Kazooie gets the interrupt 0x1F.
    fn hurt_sound(&mut self, player: PlayerSlot, sound: i32) -> bool;
    /// `func_8009EA2C`. Whether Kazooie is a dragon (a game flag).
    fn is_dragon_kazooie(&mut self) -> bool;
    /// `func_8009919C`. Sets the call the next update makes once after every block.
    fn defer_call(&mut self, player: PlayerSlot, hook: fn(&mut Self, i32), argument: i32)
    where
        Self: Sized;
    /// new: `func_800A3200` (4b-2's collision volumes; `sphere_extent` (P), P2-39).
    fn sphere_extent(&mut self, player: PlayerSlot) -> (f32, f32);
    /// new: `func_8009EA94`, `func_8009EA14`, `func_800A33F8` (4d), `func_8009E8B4`, `func_8009E8D4`,
    /// `func_8009E9A0`, `func_8009E9A8` (gc/game, gc/level): handover.md §5.
    fn reset_handover_for_game(&mut self);
    fn reset_handover_for_session(&mut self);
    fn clear_shoe_times(&mut self);
    /// The transformation the player starts the map with
    /// (`func_8009E958`; 4c's `PlayerHandover::transformation`). Added by
    /// `subsystems::ui` (D-4b-5).
    fn starting_transformation(&mut self) -> TransformationId;
}

/// What the player's overlays ask of other groups: the egg cursor's draw (group 6) and the first
/// person's overlay (4d). The concrete world forwards each to its owner's item once that is
/// ported.
pub trait OverlayWorld {
    /// `_baeggcursor_entrypoint_1`. Draws the player's egg cursor.
    fn draw_egg_cursor(&mut self, player: PlayerSlot);
    /// `_bsfirstp_entrypoint_37`. Draws the first person's overlay of the player.
    fn draw_first_person_overlay(&mut self, player: PlayerSlot);
}

/// Draws the player's overlays in its own pane (`func_80098BE0`): if the view of the slot the
/// player holds is the one its pane shows, the egg cursor if its switch is on and then the first
/// person's overlay if its switch is on (each switch is read as the call before it left it).
///
/// # Panics
///
/// "view slot out of range" for a slot outside 0 to 7 (see [`view_is_shown`]).
#[doc(alias = "func_80098BE0")]
pub fn draw_overlays<W: PlayersState + CameraState + GfxWorld + OverlayWorld>(
    world: &mut W,
    player: PlayerSlot,
) {
    let slot = world.player(player).slot;
    if !view_is_shown(world, slot.0 as usize) {
        return;
    }
    if world
        .player(player)
        .switches
        .get(OptionalComponent::EggCursor)
        != 0
    {
        world.draw_egg_cursor(player);
    }
    if world
        .player(player)
        .switches
        .get(OptionalComponent::FirstPersonDraw)
        != 0
    {
        world.draw_first_person_overlay(player);
    }
}

/// Puts the player at a position and brings what depends on it up to date (`func_800F452C`;
/// the original takes the position in the register of its second argument, the callers are K&R
/// \[D\]): the position and the one before it, the collision, the water, the camera's reset and
/// update, and the slip's reset.
#[doc(alias = "func_800F452C")]
#[doc(alias = "func_800F8294")]
pub fn place<W: PlayersState + LifecycleWorld + CameraWorld>(
    world: &mut W,
    player: PlayerSlot,
    position: &Vec3,
) {
    world.player_mut(player).position.place(position);
    world.run_step(player, LifecycleStep::CollisionUpdate);
    world.run_step(player, LifecycleStep::WaterUpdate);
    camera_call(world, player, CameraWorld::reset_player_camera);
    camera_call(world, player, CameraWorld::update_player_camera);
    world.player_mut(player).common.reset_slip();
}

/// What the driver's own tests and calls ask of the world besides the steps: the party's test,
/// the shoes' change, the input's movement test, the model's draw, the state change, the game's
/// flags and cheats, and the map's options and state. One narrow trait for the wide ones, as the
/// other drivers do.
pub trait DriverWorld {
    /// `func_8008DAA8`. Whether the player is the main player (in the level 0x1B every player is).
    fn is_controlled(&mut self, player: PlayerSlot) -> bool;
    /// `_bashoes_entrypoint_6`. Changes the shoes' mode.
    fn set_shoes(&mut self, player: PlayerSlot, mode: ShoesMode);
    /// `func_8008E454`. Whether the player may move.
    fn may_move(&mut self, player: PlayerSlot) -> bool;
    /// `func_80092444`. Draws the model.
    fn draw_model(&mut self, player: PlayerSlot, list: &mut DisplayList);
    /// `bs_setState`. Changes the player's state.
    fn set_state(&mut self, player: PlayerSlot, state: PlayerStateId);
    /// `func_800DA298`. A game flag.
    fn game_flag(&mut self, flag: GameFlag) -> bool;
    /// `func_800D3E40`. Whether a cheat is on.
    fn cheat_on(&mut self, cheat: Cheat) -> bool;
    /// `func_800EA068`. Whether the map's record has the options.
    fn map_has(&mut self, options: MapOptions) -> bool;
    /// `func_800A81C4`. Whether the requested warp leaves the level.
    fn warp_leaves_level(&mut self) -> bool;
    /// `func_800EA09C`. The world's state.
    fn world_state(&mut self) -> WorldState;
    /// `func_800F8EBC`. Lets go of the parked member of the transformation of a slot's player.
    fn unpark_player(&mut self, player: PlayerSlot);
}

impl<W> DriverWorld for W
where
    W: PartyWorld
        + AbilitiesWorld
        + PlayerInputWorld
        + AppearanceWorld
        + StateMachineWorld
        + ProgressWorld
        + CheatTablesQuery
        + ManagerState
        + ManagerWorld,
{
    fn is_controlled(&mut self, player: PlayerSlot) -> bool {
        PartyWorld::is_controlled(self, player)
    }
    fn set_shoes(&mut self, player: PlayerSlot, mode: ShoesMode) {
        AbilitiesWorld::set_shoes(self, player, mode);
    }
    fn may_move(&mut self, player: PlayerSlot) -> bool {
        PlayerInputWorld::may_move(self, player)
    }
    fn draw_model(&mut self, player: PlayerSlot, list: &mut DisplayList) {
        AppearanceWorld::draw_model(self, player, list);
    }
    fn set_state(&mut self, player: PlayerSlot, state: PlayerStateId) {
        StateMachineWorld::set_state(self, player, state);
    }
    fn game_flag(&mut self, flag: GameFlag) -> bool {
        self.progress_flag(flag)
    }
    fn cheat_on(&mut self, cheat: Cheat) -> bool {
        cheat_active(self, cheat)
    }
    fn map_has(&mut self, options: MapOptions) -> bool {
        map_has(self, options)
    }
    fn warp_leaves_level(&mut self) -> bool {
        warp_changes_level(self)
    }
    fn world_state(&mut self) -> WorldState {
        ManagerWorld::world_state(self)
    }
    fn unpark_player(&mut self, player: PlayerSlot) {
        PartyWorld::unpark_player(self, player);
    }
}

/// The map option of `func_800EA068(8)` (provisional: the bit has no name yet).
const MAP_OPTION_8: MapOptions = MapOptions(8);
/// The game flag the update's second value reads (`func_800DA298(0x6B5)`).
const UPDATE_GAME_FLAG: GameFlag = GameFlag(0x6B5);
/// The cheat the health regeneration asks for (`func_800D3E40(4)`; the cheat has no name yet).
const REGENERATION_CHEAT: Cheat = Cheat(4);
/// The state the free puts the player in before it frees the blocks (`bs_setState(player, 0x5A)`).
const FREED_STATE: PlayerStateId = PlayerStateId(0x5A);

/// The init's first four calls, before the deferred call is cleared.
const INIT_HEAD: [LifecycleStep; 4] = [
    LifecycleStep::SwitchesInit,
    LifecycleStep::DroneMemoryInit,
    LifecycleStep::StateMemoryInit,
    LifecycleStep::CommonInit,
];

/// The init's other 57 calls.
const INIT_TAIL: [LifecycleStep; 57] = [
    LifecycleStep::ButtonsInit,
    LifecycleStep::StateHelpersInit,
    LifecycleStep::PositionInit,
    LifecycleStep::DroneInit,
    LifecycleStep::DustInit,
    LifecycleStep::FallDamageInit,
    LifecycleStep::FlagsInit,
    LifecycleStep::WaterInit,
    LifecycleStep::StickInit,
    LifecycleStep::ActionInputInit,
    LifecycleStep::InvisibilityInit,
    LifecycleStep::BoneOverridesInit,
    LifecycleStep::StateTableInit,
    LifecycleStep::StateInit,
    LifecycleStep::RegenerationInit,
    LifecycleStep::ControlMaskInit,
    LifecycleStep::EggSelectionInit,
    LifecycleStep::EggCursorInit,
    LifecycleStep::FirstPersonInit,
    LifecycleStep::BackpackPoseInit,
    LifecycleStep::EggFuseInit,
    LifecycleStep::CameraInit,
    LifecycleStep::CoughInit,
    LifecycleStep::DeathTriggerInit,
    LifecycleStep::DeathmatchInit,
    LifecycleStep::DuoInit,
    LifecycleStep::AttachInit,
    LifecycleStep::WorldBoundsInit,
    LifecycleStep::InterruptInit,
    LifecycleStep::PhysicsInit,
    LifecycleStep::InvulnerabilityInit,
    LifecycleStep::PitchInit,
    LifecycleStep::ClimbTargetInit,
    LifecycleStep::ControlLocksInit,
    LifecycleStep::RollInit,
    LifecycleStep::TurnControlInit,
    LifecycleStep::TractionOverrideInit,
    LifecycleStep::AppearanceInit,
    LifecycleStep::EyeBlinkInit,
    LifecycleStep::FaceSequenceInit,
    LifecycleStep::BreathBubblesInit,
    LifecycleStep::StateTimersInit,
    LifecycleStep::CarryInit,
    LifecycleStep::CollisionInit,
    LifecycleStep::MumboInit,
    LifecycleStep::AnimationInit,
    LifecycleStep::LightQueryInit,
    LifecycleStep::ModelInit,
    LifecycleStep::MarkerInit,
    LifecycleStep::SpawnInit,
    LifecycleStep::SoundsInit,
    LifecycleStep::FloorTintInit,
    LifecycleStep::ShoesInit,
    LifecycleStep::HitSpheresInit,
    LifecycleStep::SquashInit,
    LifecycleStep::FootstepsInit,
    LifecycleStep::RootMotionInit,
];

/// The free's 34 block calls, after the player has left its state.
const FREE_STEPS: [LifecycleStep; 34] = [
    LifecycleStep::AttachFree,
    LifecycleStep::MarkerFree,
    LifecycleStep::BreathBubblesFree,
    LifecycleStep::EggFuseFree,
    LifecycleStep::StateTimersFree,
    LifecycleStep::EggCursorFree,
    LifecycleStep::EggSelectionFree,
    LifecycleStep::ModelFree,
    LifecycleStep::LightQueryFree,
    LifecycleStep::AnimationFree,
    LifecycleStep::CollisionFree,
    LifecycleStep::CarryFree,
    LifecycleStep::MumboFree,
    LifecycleStep::SpawnFree,
    LifecycleStep::SoundsFree,
    LifecycleStep::FloorTintFree,
    LifecycleStep::ShoesFree,
    LifecycleStep::SquashFree,
    LifecycleStep::FootstepsFree,
    LifecycleStep::RootMotionFree,
    LifecycleStep::StateMemoryFree,
    LifecycleStep::DroneMemoryFree,
    LifecycleStep::BackpackPoseFree,
    LifecycleStep::DuoFree,
    LifecycleStep::HitSpheresFree,
    LifecycleStep::FirstPersonFree,
    LifecycleStep::ControlMaskFree,
    LifecycleStep::ButtonsFree,
    LifecycleStep::CoughFree,
    LifecycleStep::DeathmatchFree,
    LifecycleStep::DeathTriggerFree,
    LifecycleStep::InvisibilityFree,
    LifecycleStep::SwitchesFree,
    LifecycleStep::CameraFree,
];

/// Initialises every block of a new player (`func_80098C48`): the player is alive from the first
/// call on; the first four steps (the switches, the drone's and the state's memory, the common
/// block) run before the deferred call is cleared, the other 57 after it.
#[doc(alias = "func_80098C48")]
pub fn init_player<W: PlayersState + LifecycleWorld>(world: &mut W, player: PlayerSlot) {
    world.player_mut(player).lifecycle.alive = true;
    for step in INIT_HEAD {
        world.run_step(player, step);
    }
    world.player_mut(player).lifecycle.deferred = None;
    for step in INIT_TAIL {
        world.run_step(player, step);
    }
}

/// The golden goliath whose time ran out becomes Mumbo and leaves the party's parked members
/// (the first test of `func_80098E64`). The party function reads the transformation of the slot
/// the player holds *after* the change, as the original does (it unparks Mumbo's member).
fn expire_golden_goliath<W: PlayersState + LifecycleWorld + DriverWorld>(
    world: &mut W,
    player: PlayerSlot,
) {
    let block = world.player(player);
    if block.common.transformation() != Transformation::GOLDEN_GOLIATH
        || block.flags.get(PlayerFlagId::GOLIATH_EXPIRED) == 0
    {
        return;
    }
    world.set_transformation(player, Transformation::MUMBO);
    let slot = world.player(player).slot;
    world.unpark_player(slot);
}

/// What the free of the main player hands over to the next map (the controlled branch of
/// `func_80098E64`): every store through its setter, in the original's order. `class` is the
/// class of the state the player was in.
fn hand_over<W: PlayersState + DriverWorld>(world: &mut W, player: PlayerSlot, class: StateClass) {
    world.players_mut().handover.reset_for_free();
    if world.warp_leaves_level() || world.map_has(MapOptions::MINIGAME) {
        world.set_shoes(player, ShoesMode::NONE);
    }
    let table = &world.players().state_table;
    let block = world.player(player);
    let mut timer = 0.0;
    let turned = if block.wears_shoes() {
        timer = block.state_timers.get(PlayerStateTimerId::TURBO_TRAINERS);
        true
    } else {
        block.state.current_has(table, StateTraits::TALON_TROT)
    };
    let boots_timer = block.state_timers.get(PlayerStateTimerId::WADING_BOOTS);
    let shoes = block.shoes.mode();
    let transformation = block.common.transformation();
    let handover = &mut world.players_mut().handover;
    if turned {
        handover.set_arrival(Arrival::TURNED);
    }
    handover.set_trainers_time(timer);
    handover.set_shoes_mode(u32::from(shoes.0));
    handover.set_transformation(transformation);
    handover.set_boots_time(0.0);
    match class {
        StateClass::WADING_BOOTS => handover.set_boots_time(boots_timer),
        StateClass::FLY => {
            if transformation == Transformation::BEE {
                handover.set_arrival(Arrival::BEE_CLASS_9);
            }
        }
        StateClass::SACK_PACK => handover.set_arrival(Arrival::CLASS_18),
        StateClass::SHACK_PACK => handover.set_arrival(Arrival::CLASS_19),
        StateClass::SNOOZE_PACK => handover.set_arrival(Arrival::CLASS_20),
        _ => {}
    }
}

/// Hands the player's state over to the next map and frees every block (`func_80098E64`): the
/// golden goliath that expired becomes Mumbo; the main player hands over what the next map
/// asks for; the first person's mark is stored; the player leaves its state (state 0x5A); the 34
/// blocks are freed in their order; the player is not alive any more.
///
/// # Panics
///
/// For a state beyond the state table (the original reads beside it).
#[doc(alias = "func_80098E64")]
pub fn free_player_blocks<W: PlayersState + LifecycleWorld + DriverWorld>(
    world: &mut W,
    player: PlayerSlot,
) {
    expire_golden_goliath(world, player);
    let state = world.player(player).state.current();
    let class = state_class(&world.players().state_table, state);
    if world.is_controlled(player) {
        hand_over(world, player, class);
    }
    let first_person = world
        .player(player)
        .state
        .current_is(&world.players().state_table, StateClass::FIRST_PERSON);
    let options = world.map_has(MAP_OPTION_8);
    world
        .players_mut()
        .handover
        .set_first_person_mark(i32::from(first_person & options));
    world.set_state(player, FREED_STATE);
    for step in FREE_STEPS {
        world.run_step(player, step);
    }
    world.player_mut(player).lifecycle.alive = false;
}

/// Sets the call the next update makes once after every block, and its argument
/// (`func_8009919C`).
#[doc(alias = "func_8009919C")]
pub fn defer_call<W: PlayersState>(
    world: &mut W,
    player: PlayerSlot,
    hook: fn(&mut W, i32),
    argument: i32,
) {
    world.player_mut(player).lifecycle.deferred = Some((hook, argument));
}

/// Draws the player's model if the control mask lets it (`func_80098BA8`).
#[doc(alias = "func_80098BA8")]
pub fn draw_player<W: PlayersState + DriverWorld>(
    world: &mut W,
    player: PlayerSlot,
    list: &mut DisplayList,
) {
    if world.player(player).control_mask.allows(ControlMask::DRAWN) {
        world.draw_model(player, list);
    }
}

/// Runs a step if the component's switch is on.
fn step_if_on<W: PlayersState + LifecycleWorld>(
    world: &mut W,
    player: PlayerSlot,
    component: OptionalComponent,
    step: LifecycleStep,
) {
    if world.player(player).switches.get(component) != 0 {
        world.run_step(player, step);
    }
}

/// Runs a step if the control mask lets it.
fn step_if_allowed<W: PlayersState + LifecycleWorld>(
    world: &mut W,
    player: PlayerSlot,
    bit: ControlMask,
    step: LifecycleStep,
) {
    if world.player(player).control_mask.allows(bit) {
        world.run_step(player, step);
    }
}

/// One frame of every block of the player (`func_800991B0`): nothing unless the control mask
/// has the bit 0x20. Two values come first (the map's option 8 absent, the game flag 0x6B5);
/// then the 42 steps in their order, some behind a mask bit, a switch, one of the two values or
/// a test; then the deferred call, once, with its argument (it is cleared after the call, as the
/// original does); the world bounds' update is last.
#[doc(alias = "func_800991B0")]
pub fn update_player_blocks<W: PlayersState + LifecycleWorld + DriverWorld>(
    world: &mut W,
    player: PlayerSlot,
) {
    use LifecycleStep as Step;
    use OptionalComponent as Component;
    let no_option = !world.map_has(MAP_OPTION_8);
    let flag = world.game_flag(UPDATE_GAME_FLAG);
    if !world
        .player(player)
        .control_mask
        .allows(ControlMask::UPDATE)
    {
        return;
    }
    for step in [
        Step::ModelUpdate,
        Step::InterruptUpdate,
        Step::ControlLocksUpdate,
        Step::StateTimersUpdate,
        Step::AppearanceUpdate,
        Step::ButtonsUpdate,
        Step::StickUpdate,
        Step::ActionInputUpdate,
    ] {
        world.run_step(player, step);
    }
    step_if_on(world, player, Component::Duo, Step::DuoUpdate);
    world.run_step(player, Step::StateUpdate);
    if world
        .player(player)
        .control_mask
        .allows(ControlMask::MOVEMENT)
        && world.may_move(player)
    {
        world.run_step(player, Step::PhysicsUpdate);
    }
    step_if_on(world, player, Component::RootMotion, Step::RootMotionUpdate);
    world.run_step(player, Step::PositionUpdate);
    if no_option {
        world.run_step(player, Step::FallDamageUpdate);
    }
    world.run_step(player, Step::CollisionUpdate);
    if world
        .player(player)
        .control_mask
        .allows(ControlMask::MOVEMENT)
    {
        world.run_step(player, Step::PitchUpdate);
        world.run_step(player, Step::RollUpdate);
        world.run_step(player, Step::TurnControlUpdate);
    }
    if flag {
        world.run_step(player, Step::BreathBubblesUpdate);
    }
    step_if_allowed(world, player, ControlMask::ANIMATION, Step::AnimationUpdate);
    world.run_step(player, Step::FloorTintUpdate);
    if no_option {
        world.run_step(player, Step::ClimbTargetUpdate);
    }
    step_if_on(
        world,
        player,
        Component::FaceSequence,
        Step::FaceSequenceUpdate,
    );
    if no_option {
        world.run_step(player, Step::EyeBlinkUpdate);
    }
    step_if_on(world, player, Component::Dust, Step::DustUpdate);
    world.run_step(player, Step::PositionUpdateLate);
    world.run_step(player, Step::MarkerUpdate);
    step_if_on(world, player, Component::Carry, Step::CarryUpdate);
    for step in [
        Step::WaterUpdate,
        Step::InvulnerabilityUpdate,
        Step::CommonUpdate,
        Step::CameraUpdate,
    ] {
        world.run_step(player, step);
    }
    if world.player(player).deathmatch.is_none() {
        world.run_step(player, Step::EggSelectionUpdate);
    } else {
        world.run_step(player, Step::DeathmatchUpdate);
    }
    step_if_on(world, player, Component::Cough, Step::CoughUpdate);
    step_if_on(world, player, Component::EggCursor, Step::EggCursorUpdate);
    step_if_on(
        world,
        player,
        Component::Invisibility,
        Step::InvisibilityUpdate,
    );
    step_if_on(world, player, Component::Mumbo, Step::MumboUpdate);
    step_if_on(
        world,
        player,
        Component::FirstPerson,
        Step::FirstPersonUpdate,
    );
    step_if_on(world, player, Component::Squash, Step::SquashUpdate);
    step_if_on(world, player, Component::Shoes, Step::ShoesUpdate);
    world.run_step(player, Step::ModelUpdateLate);
    world.run_step(player, Step::LightQueryUpdate);
    if world.cheat_on(REGENERATION_CHEAT)
        && world.is_controlled(player)
        && !world.player(player).is_locked()
    {
        world.run_step(player, Step::HealthRegeneration);
    }
    world.run_step(player, Step::DeathTriggerUpdate);
    if let Some((hook, argument)) = world.player(player).lifecycle.deferred {
        hook(world, argument);
        world.player_mut(player).lifecycle.deferred = None;
    }
    world.run_step(player, Step::WorldBoundsUpdate);
}

/// Frees a player (`func_800F3880`): every block (K&R: the original's call passes the player
/// through the register of its first argument), then the player's memory, which is the roster's
/// box (D-20): the slot is empty afterwards. The caller clears the slot's other records.
#[doc(alias = "func_800F3880")]
pub fn free_player<W: PlayersState + LifecycleWorld + DriverWorld>(
    world: &mut W,
    player: PlayerSlot,
) {
    free_player_blocks(world, player);
    world.players_mut().slots[player.index()] = None;
}

/// One frame of a player that is in play and not held, while the world plays
/// (`func_800F468C`).
#[doc(alias = "func_800F468C")]
pub fn update_player<W: PlayersState + LifecycleWorld + DriverWorld>(
    world: &mut W,
    player: PlayerSlot,
) {
    let block = world.player(player);
    if block.active != 0 && block.in_transition == 0 && world.world_state() == WorldState::PLAYING {
        update_player_blocks(world, player);
    }
}

/// Calls a camera function on the player's own blocks (the region tracker and the control): the
/// player lends them for the call.
fn camera_call<W: PlayersState + CameraWorld>(
    world: &mut W,
    player: PlayerSlot,
    call: fn(
        &mut W,
        PlayerSlot,
        &mut crate::subsystems::camera::region_tracker::RegionTracker,
        &mut crate::subsystems::camera::player_control::PlayerCameraControl,
    ),
) {
    let (mut tracker, mut control) = {
        let player = world.player_mut(player);
        (
            std::mem::take(&mut player.region_tracker),
            std::mem::take(&mut player.camera),
        )
    };
    call(world, player, &mut tracker, &mut control);
    let player = world.player_mut(player);
    player.region_tracker = tracker;
    player.camera = control;
}

impl<W: AnimationEvaluator> Player<W> {
    /// Stores the word the roster's update tests (`func_800F4524`; the argument as it comes
    /// \[O1\]).
    #[doc(alias = "func_800F4524")]
    #[doc(alias = "func_800F8200")]
    pub fn set_in_transition(&mut self, value: i32) {
        self.in_transition = value;
    }

    /// Lets go of the top control lock for no lock, else pushes `lock` (`func_800F457C`; the
    /// original's `0` is [`ControlLock::NONE`]).
    #[doc(alias = "func_800F457C")]
    #[doc(alias = "func_800F82D4")]
    pub fn set_control_lock(&mut self, lock: ControlLock) {
        if lock == ControlLock::NONE {
            self.pop_control_lock();
        } else {
            self.control_locks.push(lock);
        }
    }

    /// Pushes a control lock and gives it its target (`func_800F45B0`): the point is copied; the
    /// original's pointer is read as the caller's, never NULL here.
    #[doc(alias = "func_800F45B0")]
    #[doc(alias = "func_800F8300")]
    pub fn set_control_lock_at(&mut self, lock: ControlLock, target: &Vec3) {
        self.control_locks.push(lock);
        self.control_locks.set_target(Some(target));
    }

    /// Turns the player to the rotation (pitch, yaw, roll) at once (`func_800F45E0`): the three
    /// ideals are set, then the three are applied.
    #[doc(alias = "func_800F45E0")]
    #[doc(alias = "func_800F832C")]
    pub fn set_rotation(&mut self, rotation: &Vec3) {
        self.pitch.set_ideal(rotation.x);
        self.yaw.set_ideal(rotation.y);
        self.roll.set_ideal(rotation.z);
        self.pitch.apply_ideal();
        self.yaw.apply_ideal();
        self.roll.apply_ideal();
    }

    /// Sets the pending displacement that takes the player to the target (`func_800F4648`): the
    /// target less the position.
    #[doc(alias = "func_800F4648")]
    #[doc(alias = "func_800F8418")]
    pub fn move_to(&mut self, target: &Vec3) {
        let mut displacement = Vec3::ZERO;
        vec3::subtract(&mut displacement, target, &self.position.get());
        self.position.set_pending(&displacement);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::actors::player::Players;
    use bt_render::animation::{PoseBuffers, PoseHandle};

    /// A world that logs what the drivers ask of it: the steps with the state of the lifecycle
    /// block at the call, and the services by name.
    #[derive(Default)]
    struct Probe {
        players: Players<Probe>,
        log: Vec<String>,
        steps: Vec<(LifecycleStep, bool, bool)>,
        controlled: bool,
        map_options: Vec<u32>,
        flag: bool,
        cheat: bool,
        movable: bool,
        warp: bool,
        state: WorldState,
    }

    impl PoseBuffers for Probe {
        type Buffer = ();
        fn allocate_pose(&mut self) -> PoseHandle {
            unreachable!()
        }
        fn release_pose(&mut self, _: PoseHandle) {
            unreachable!()
        }
        fn pose_buffer(&mut self, _: PoseHandle) -> Self::Buffer {
            unreachable!()
        }
        fn reset_pose_to_identity(&mut self, _: Self::Buffer) {
            unreachable!()
        }
        fn blend_poses(&mut self, _: Self::Buffer, _: Self::Buffer, _: Self::Buffer, _: f32) {
            unreachable!()
        }
    }

    impl AnimationEvaluator for Probe {
        type Asset = ();
        fn animation_asset(&mut self, _: i16) -> Self::Asset {
            unreachable!()
        }
        fn evaluate_animation(&mut self, _: Self::Asset, _: f32, _: bool, _: Self::Buffer) {
            unreachable!()
        }
    }

    impl PlayersState for Probe {
        fn players(&self) -> &Players<Self> {
            &self.players
        }
        fn players_mut(&mut self) -> &mut Players<Self> {
            &mut self.players
        }
    }

    impl LifecycleWorld for Probe {
        fn run_step(&mut self, player: PlayerSlot, step: LifecycleStep) {
            let block = &self.player(player).lifecycle;
            let seen = (step, block.deferred.is_some(), block.alive);
            self.steps.push(seen);
        }
        fn set_transformation(&mut self, _: PlayerSlot, transformation: Transformation) {
            self.log
                .push(format!("set_transformation {}", transformation.0));
        }
        fn new_player(&mut self, _: PlayerSlot) {
            unreachable!()
        }
        fn free_player(&mut self, _: PlayerSlot) {
            unreachable!()
        }
        fn update_player(&mut self, _: PlayerSlot) {
            unreachable!()
        }
        fn draw_player(&mut self, _: PlayerSlot, _: &mut DisplayList) {
            unreachable!()
        }
        fn draw_overlays(&mut self, _: PlayerSlot) {
            unreachable!()
        }
        fn set_active(&mut self, _: PlayerSlot, _: i32) {
            unreachable!()
        }
        fn enter_map(&mut self, _: PlayerSlot) {
            unreachable!()
        }
        fn medium_class(&mut self, _: PlayerSlot) -> MediumClass {
            unreachable!()
        }
        fn movement_class(&mut self, _: PlayerSlot) -> MovementClass {
            unreachable!()
        }
        fn size_factor(&mut self, _: PlayerSlot) -> f32 {
            unreachable!()
        }
        fn extent(&mut self, _: PlayerSlot) -> PlayerExtent {
            unreachable!()
        }
        fn extent_box(&mut self, _: PlayerSlot) -> (Vec3, Vec3) {
            unreachable!()
        }
        fn hurt_sound(&mut self, _: PlayerSlot, _: i32) -> bool {
            unreachable!()
        }
        fn is_dragon_kazooie(&mut self) -> bool {
            unreachable!()
        }
        fn defer_call(&mut self, _: PlayerSlot, _: fn(&mut Self, i32), _: i32) {
            unreachable!()
        }
        fn sphere_extent(&mut self, _: PlayerSlot) -> (f32, f32) {
            unreachable!()
        }
        fn reset_handover_for_game(&mut self) {
            unreachable!()
        }
        fn reset_handover_for_session(&mut self) {
            unreachable!()
        }
        fn clear_shoe_times(&mut self) {
            unreachable!()
        }
        fn starting_transformation(&mut self) -> Transformation {
            unreachable!()
        }
    }

    impl DriverWorld for Probe {
        fn is_controlled(&mut self, _: PlayerSlot) -> bool {
            self.controlled
        }
        fn set_shoes(&mut self, _: PlayerSlot, mode: ShoesMode) {
            self.log.push(format!("set_shoes {}", mode.0));
        }
        fn may_move(&mut self, _: PlayerSlot) -> bool {
            self.movable
        }
        fn draw_model(&mut self, _: PlayerSlot, _: &mut DisplayList) {
            self.log.push("draw_model".to_string());
        }
        fn set_state(&mut self, _: PlayerSlot, state: PlayerStateId) {
            self.log.push(format!("set_state {}", state.0));
            let seen = self.steps.len();
            self.log.push(format!("steps before {seen}"));
        }
        fn game_flag(&mut self, flag: GameFlag) -> bool {
            assert_eq!(flag, GameFlag(0x6B5));
            self.flag
        }
        fn cheat_on(&mut self, cheat: Cheat) -> bool {
            assert_eq!(cheat, Cheat(4));
            self.cheat
        }
        fn map_has(&mut self, options: MapOptions) -> bool {
            self.map_options.push(options.0);
            options == MAP_OPTION_8
        }
        fn warp_leaves_level(&mut self) -> bool {
            self.warp
        }
        fn world_state(&mut self) -> WorldState {
            self.state
        }
        fn unpark_player(&mut self, player: PlayerSlot) {
            self.log.push(format!("unpark {}", player.0));
        }
    }

    /// A state table of one row: class 0, no traits.
    fn table() -> Vec<crate::actors::player::StateRow> {
        vec![crate::actors::player::StateRow {
            id: 0,
            class: StateClass(0),
            traits: StateTraits(0),
        }]
    }

    fn probe() -> Probe {
        let mut world = Probe {
            state: WorldState::PLAYING,
            ..Probe::default()
        };
        let mut player = Player::new(PlayerSlot(0));
        player.control_mask.masks[0] = ControlMask::ALL;
        player.control_mask.count = 1;
        world.players.slots[0] = Some(Box::new(player));
        world
    }

    fn steps_of(world: &Probe) -> Vec<LifecycleStep> {
        world.steps.iter().map(|&(step, _, _)| step).collect()
    }

    #[test]
    fn the_init_is_alive_first_and_clears_the_deferred_call_after_the_fourth_step() {
        let mut world = probe();
        world.player_mut(PlayerSlot(0)).lifecycle.deferred = Some((|_, _| {}, 7));
        init_player(&mut world, PlayerSlot(0));
        assert_eq!(world.steps.len(), 61);
        assert_eq!(world.steps[0].0, LifecycleStep::SwitchesInit);
        assert_eq!(world.steps[60].0, LifecycleStep::RootMotionInit);
        assert!(world.steps.iter().all(|&(_, _, alive)| alive));
        for (index, &(_, deferred, _)) in world.steps.iter().enumerate() {
            assert_eq!(deferred, index < 4, "step {index}");
        }
    }

    #[test]
    fn the_free_leaves_the_state_before_the_blocks_and_ends_not_alive() {
        let mut world = probe();
        world.player_mut(PlayerSlot(0)).lifecycle.alive = true;
        world.players.state_table = table();
        world.player_mut(PlayerSlot(0)).state.current = PlayerStateId(0);
        free_player_blocks(&mut world, PlayerSlot(0));
        assert_eq!(world.log, ["set_state 90", "steps before 0"]);
        assert_eq!(world.steps.len(), 34);
        assert_eq!(world.steps[0].0, LifecycleStep::AttachFree);
        assert_eq!(world.steps[33].0, LifecycleStep::CameraFree);
        assert!(world.steps.iter().all(|&(_, _, alive)| alive));
        assert!(!world.player(PlayerSlot(0)).lifecycle.alive);
    }

    #[test]
    fn an_expired_golden_goliath_becomes_mumbo_and_unparks_by_its_slot() {
        let mut world = probe();
        world.players.state_table = table();
        let block = world.player_mut(PlayerSlot(0));
        block.slot = PlayerSlot(0);
        block.common.transformation = Transformation::GOLDEN_GOLIATH;
        block.flags.set(PlayerFlagId::GOLIATH_EXPIRED);
        free_player_blocks(&mut world, PlayerSlot(0));
        assert_eq!(&world.log[..2], ["set_transformation 13", "unpark 0"]);
    }

    #[test]
    fn a_goliath_that_did_not_expire_stays() {
        let mut world = probe();
        world.players.state_table = table();
        world.player_mut(PlayerSlot(0)).common.transformation = Transformation::GOLDEN_GOLIATH;
        free_player_blocks(&mut world, PlayerSlot(0));
        assert!(
            !world
                .log
                .iter()
                .any(|line| line.starts_with("set_transformation"))
        );
    }

    #[test]
    fn the_controlled_free_hands_the_shoes_and_the_class_over() {
        let mut world = probe();
        world.controlled = true;
        world.warp = true;
        world.players.state_table = table();
        free_player_blocks(&mut world, PlayerSlot(0));
        assert_eq!(world.log[0], "set_shoes 1");
        assert_eq!(world.players.handover.transformation, 0);
        assert_eq!(world.map_options, [8]);
    }

    #[test]
    fn the_update_without_the_mask_bit_asks_the_two_values_only() {
        let mut world = probe();
        world.player_mut(PlayerSlot(0)).control_mask.masks[0] = ControlMask(0x1F);
        update_player_blocks(&mut world, PlayerSlot(0));
        assert!(world.steps.is_empty());
        assert_eq!(world.map_options, [8]);
    }

    #[test]
    fn the_update_runs_the_steps_the_switches_and_the_values_allow() {
        let mut world = probe();
        world.movable = true;
        update_player_blocks(&mut world, PlayerSlot(0));
        let steps = steps_of(&world);
        assert_eq!(steps.first(), Some(&LifecycleStep::ModelUpdate));
        assert_eq!(steps.last(), Some(&LifecycleStep::WorldBoundsUpdate));
        assert!(steps.contains(&LifecycleStep::PhysicsUpdate));
        assert!(steps.contains(&LifecycleStep::EggSelectionUpdate));
        // The map's option 8 is on: no fall damage, climb target or eye blink; no switch is on.
        assert!(!steps.contains(&LifecycleStep::FallDamageUpdate));
        assert!(!steps.contains(&LifecycleStep::DuoUpdate));
        assert!(!steps.contains(&LifecycleStep::HealthRegeneration));
    }

    #[test]
    fn the_deferred_call_is_made_once_with_its_argument_before_the_bounds() {
        fn hook(world: &mut Probe, argument: i32) {
            let seen = world.steps.len();
            world.log.push(format!("hook {argument} after {seen}"));
        }
        let mut world = probe();
        defer_call(&mut world, PlayerSlot(0), hook, 42);
        assert!(world.player(PlayerSlot(0)).lifecycle.deferred.is_some());
        update_player_blocks(&mut world, PlayerSlot(0));
        // Every step but the last (the world bounds) ran before the hook.
        let before = world.steps.len() - 1;
        assert_eq!(world.log, [format!("hook 42 after {before}")]);
        assert_eq!(world.steps[before].0, LifecycleStep::WorldBoundsUpdate);
        assert!(world.player(PlayerSlot(0)).lifecycle.deferred.is_none());
        update_player_blocks(&mut world, PlayerSlot(0));
        assert_eq!(world.log.len(), 1);
    }

    #[test]
    fn a_hook_that_defers_again_loses_the_new_call_as_the_original_clears_after_it() {
        fn hook(world: &mut Probe, _: i32) {
            defer_call(world, PlayerSlot(0), |_, _| {}, 9);
        }
        let mut world = probe();
        defer_call(&mut world, PlayerSlot(0), hook, 1);
        update_player_blocks(&mut world, PlayerSlot(0));
        assert!(world.player(PlayerSlot(0)).lifecycle.deferred.is_none());
    }

    #[test]
    fn the_roster_updates_a_player_that_is_active_free_and_while_the_world_plays() {
        for (active, transition, state, runs) in [
            (1, 0, WorldState::PLAYING, true),
            (0, 0, WorldState::PLAYING, false),
            (1, 1, WorldState::PLAYING, false),
            (1, 0, WorldState::HELD, false),
            (1, 0, WorldState::LOADING, false),
        ] {
            let mut world = probe();
            world.state = state;
            let block = world.player_mut(PlayerSlot(0));
            block.active = active;
            block.set_in_transition(transition);
            update_player(&mut world, PlayerSlot(0));
            assert_eq!(
                !world.steps.is_empty(),
                runs,
                "{active} {transition} {state:?}"
            );
        }
    }

    #[test]
    fn the_draw_asks_the_model_only_with_the_mask_bit() {
        let mut world = probe();
        draw_player(&mut world, PlayerSlot(0), &mut DisplayList::default());
        assert_eq!(world.log, ["draw_model"]);
        world.player_mut(PlayerSlot(0)).control_mask.masks[0] = ControlMask(0x7E);
        draw_player(&mut world, PlayerSlot(0), &mut DisplayList::default());
        assert_eq!(world.log.len(), 1);
    }

    #[test]
    fn freeing_the_player_empties_its_slot() {
        let mut world = probe();
        world.players.state_table = table();
        free_player(&mut world, PlayerSlot(0));
        assert!(world.players.slots[0].is_none());
    }
}
