//! The player object, the order in which its subsystems are set up and updated,
//! and its flags.
//!
//! Nothing is ported here yet. The TUs this module receives are listed under
//! `bt_game::actors::player::lifecycle` in `docs/TU_MAP.md` and `docs/TU_MAP_OVERLAYS.md`.

pub mod attach;
pub mod common;
pub mod flags;
pub mod handover;
pub mod queries;
pub mod spawn;
pub mod switches;

use crate::actors::player::MediumClass;
use crate::actors::player::MovementClass;
use crate::actors::player::PlayerExtent;
use crate::actors::player::PlayerSlot;
use crate::actors::player::PlayersState;
use crate::actors::player::TransformationId;
use crate::subsystems::camera::CameraWorld;
use crate::subsystems::camera::controller::ControllerMode;
use bt_core::math::vec3::Vec3;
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
