//! `actors::player::states::fly` (TU `bs/bfly.c`, overlay `bsbfly`): Banjo-Kazooie's flight states
//! (take-off, free flight with the boost and the flaps, the beak bomb, the recovery, the crash,
//! the bonk and the hit, the bounce, the locked flight and the drone flight) and the shared part
//! of the flight families, which `kazooie::fly` calls (plan `4d/s3/fly.md`).
//!
//! Equivalence decisions:
//! - The ten states share one session (class 9, [`enter_flight_session`] and
//!   [`leave_flight_session`]) that holds the 0x20-byte flight memory ([`FlightMemory`]); the
//!   allocation leaves the block uninitialised, every reader runs after a writer of the same
//!   session, so the default stands for it \[A\].
//! - The scratch words are views: +0x15C is the boost the fly state starts on its first frames
//!   ([`boost_pending`]), +0x160 the phase of the state ([`phase_word`]; [`DivePhase`],
//!   [`ClimbPhase`], [`CrashPhase`], [`RecoveryPhase`]).
//! - K&R calls without arguments (`func_80800128_bsbfly()` in the beak bomb's, the bounce's, the
//!   locked flight's and the drone's enter, `func_80800188_bsbfly()` in the locked exit, the
//!   drone's and the animation's accessors) are each the hook's first call: the register still
//!   holds the player, so the port passes the player (category D of the plan).
//! - The raw words of the K&R calls (the rates of [`set_up_flight_movement`], the knocked
//!   states' duration, the locked flight's sound) are float bit patterns the callee reads as
//!   floats: the port passes the floats.
//! - The crash's first phase tests the animation at 0.2 and the 0.92 test is its `else`: the
//!   death check runs only on the frame the animation passes 0.2.
//! - `_bafly_entrypoint_17`'s pointer argument is the boost word (+0x15C): the landing sets it.
//! - The helpers that two states share (the take-off's body, the fly state's three parts, the
//!   beak bomb's step, the recovery's and the crash's) take a [`FlightProfile`]: the literals in
//!   which the Banjo-Kazooie family and Kazooie's differ are code, not data.
//! - The interrupt entries of the state tables are [`flight_interrupt`] (the fly state's
//!   [`fly_interrupt`] adds a call of no effect), the default answers (`func_80099B94`,
//!   `func_80099AA8`), and the drone state's own ([`flight_drone_interrupt`]).
//! - Where the original reads the physics' velocity into a local it never uses
//!   (`func_8009BB24` in the recovery's update), the port omits the read: the callee has no
//!   effect.

use super::beak_barge::AttackServices;
use super::feathery_flap::{FlightCalls, FlightServices};
use super::kazooie::hook_of;
use super::memory::{FlightMemory, StateMemory};
use crate::actors::framework::world::ParticleScriptRef;
use crate::actors::player::collision::CollisionMode;
use crate::actors::player::input::{Intent, RumbleRequest};
use crate::actors::player::movement::MovementDataAccess;
use crate::actors::player::movement::flight::{
    FlightWorld, crash_launch, end_launch, enter_flight_first_person, flight_aim,
    flight_next_state, landing_next_state, leave_flight, red_feathers, start_flight, steer_flight,
    stop_wing_sound, take_off, update_wing_sound,
};
use crate::actors::player::movement::physics::{
    reset_gravity, reset_terminal_velocity, set_physics_mode,
};
use crate::actors::player::state_machine::StateScratch;
use crate::actors::player::states::answers::StateAnswers;
use crate::actors::player::{
    FirstPersonMode, InterruptId, InterruptReply, PlayerAnimUpdateMode, PlayerFlagId,
    PlayerPhysicsMode, PlayerSlot, PlayerStateId, PlayersState, StateClass, StateHook, StateScript,
    StepTimerId, TurnMode, YawUpdateMode,
};
use bt_core::math::scalar::{abs_f32, max_f32, remap_clamped};
use bt_core::math::trig::normalize_degrees;
use bt_core::math::vec3::{self, Vec3};
use bt_input::mapping::ControllerButton;
use bt_render::animation::controller::PlaybackType;

/// What the flight states ask of other owners' code besides what the attack states
/// ([`AttackServices`]), the flap's ([`FlightServices`]) and the flight helpers
/// ([`FlightWorld`]) ask: one method per original callee (the verification adapter answers each by
/// a stub at the callee's address). A narrow trait of group S3 (note 12); the player's own blocks
/// are used directly.
pub trait FlightStateServices {
    /// `func_80093360`. Sets the height the model is lifted by.
    fn set_offset_height(&mut self, player: PlayerSlot, height: f32);
    /// `func_800959C8`. Sets the collision's lift and radius.
    fn set_collision_size(&mut self, player: PlayerSlot, lift: f32, radius: f32);
    /// `func_80095A40`. Gives the collision its default size back.
    fn reset_collision_size(&mut self, player: PlayerSlot);
    /// `func_800961AC`. Sets the collision's mode.
    fn set_collision_mode(&mut self, player: PlayerSlot, mode: CollisionMode);
    /// `func_800A042C`. Levels the player out (the pitch and the roll to 0).
    fn level_out(&mut self, player: PlayerSlot);
    /// `func_8009D3A8`. Turns the player to the floor's slope.
    fn align_to_floor(&mut self, player: PlayerSlot, reversed: bool);
    /// `func_800A34AC`. Sets where the last hit came from.
    fn set_hit_origin(&mut self, player: PlayerSlot, origin: &Vec3);
    /// `func_800BBCB8`. One burst of a particle script at a point.
    fn burst_from_script(&mut self, at: &Vec3, script: ParticleScriptRef);
    /// `_chusefeather_entrypoint_1`. Uses a red feather (kind 0).
    fn use_feather(&mut self, player: PlayerSlot);
    /// `_bafpctrl_entrypoint_5`. Whether the first person aims with eggs.
    fn is_aiming_eggs(&mut self, player: PlayerSlot) -> bool;
    /// `_bafpctrl_entrypoint_17`. Ends the first person where it may end.
    fn first_person_off(&mut self, player: PlayerSlot);
    /// `func_8008D0E0`. Whether the player may start a beak bomb.
    fn can_beak_bomb(&mut self, player: PlayerSlot) -> bool;
    /// `func_800A4CA8` and `_ncbadive_entrypoint_4`. Gives the dive camera the dive's direction.
    fn set_dive_camera(&mut self, player: PlayerSlot, direction: &Vec3);
    /// `func_800A4CA8` and `_ncbafly_entrypoint_5`. Sets the flying camera's flag.
    fn set_flying_camera_flag(&mut self, player: PlayerSlot, flag: i32);
    /// `func_800A4CA8` and `_ncbadie_entrypoint_3`. Gives the death camera its height.
    fn set_death_camera(&mut self, player: PlayerSlot, height: f32);
    /// `func_800A4DFC`. Sets the state camera's mode.
    fn set_state_camera(&mut self, player: PlayerSlot, mode: i32);
    /// `func_8009DFD4`. A sound on the effect source with a random pitch and volume.
    fn play_effect_random(
        &mut self,
        player: PlayerSlot,
        sound: i32,
        pitch_min: f32,
        pitch_max: f32,
        volume_min: i32,
        volume_max: i32,
    );
    /// `func_8009DEC0`. A voice with a random pitch and volume.
    fn play_voice_random(
        &mut self,
        player: PlayerSlot,
        sound: i32,
        pitch_min: f32,
        pitch_max: f32,
        volume_min: i32,
        volume_max: i32,
    );
    /// `func_8009D820`. A random cry at a pitch.
    fn play_random_cry(&mut self, player: PlayerSlot, pitch: f32);
    /// `func_8009DDDC`. Puts the effect source where the player is.
    fn place_effect_source(&mut self, player: PlayerSlot);
    /// `func_8009E0DC`. Stops the voice.
    fn stop_voice(&mut self, player: PlayerSlot);
    /// `func_8009E100`. Stops the effect source.
    fn stop_effect_source(&mut self, player: PlayerSlot);
    /// `_badust_entrypoint_5`. A low puff of dust in a direction.
    fn puff_low(&mut self, player: PlayerSlot, yaw: f32, speed: f32);
    /// `_badust_entrypoint_9`. The dust of a cycle.
    fn puff_cycle(&mut self, player: PlayerSlot);
    /// `func_800A17A8`. Changes the player's health.
    fn change_health(&mut self, player: PlayerSlot, delta: i32);
    /// `func_800A1718`. The player's health.
    fn health(&mut self, player: PlayerSlot) -> i32;
    /// `_basudie_entrypoint_1`. Announces that the player died.
    fn announce_death(&mut self, player: PlayerSlot);
    /// `_basudie_entrypoint_0`. Lets the death run.
    fn trigger_death(&mut self, player: PlayerSlot);
    /// `func_800A0180`. Plays the death's music.
    fn play_death_music(&mut self, player: PlayerSlot);
    /// `func_800F8B64`. The party's byte that says a member died.
    fn member_died(&mut self) -> i32;
    /// `func_800963C0`. The floor's normal.
    fn floor_normal(&mut self, player: PlayerSlot) -> Vec3;
    /// `func_80096440`. The normal of what the player touches.
    fn contact_normal(&mut self, player: PlayerSlot) -> Vec3;
    /// `func_80096434`. The flags of what the player touches.
    fn contact_flags(&mut self, player: PlayerSlot) -> u32;
    /// `func_800A0024`. Turns the player to the control lock's target.
    fn face_control_lock_target(&mut self, player: PlayerSlot);
    /// `func_8009CC68`. Whether a control lock is in force.
    fn control_lock_active(&mut self, player: PlayerSlot) -> bool;
    /// `func_800A046C`. Cancels the jiggy dance held for the player.
    fn cancel_held_jiggy_dance(&mut self, player: PlayerSlot);
    /// `_bsdrone_entrypoint_0`. The drone state's enter hook.
    fn drone_enter(&mut self, player: PlayerSlot);
    /// `_bsdrone_entrypoint_1`. The drone state's update hook.
    fn drone_update(&mut self, player: PlayerSlot);
    /// `_bsdrone_entrypoint_2`. The drone state's exit hook.
    fn drone_exit(&mut self, player: PlayerSlot);
    /// `_bsdrone_entrypoint_3`. The drone state's interrupt hook.
    fn drone_interrupt(&mut self, player: PlayerSlot);
    /// `_badrone_entrypoint_3`. The drone's mode.
    fn drone_mode(&mut self, player: PlayerSlot) -> i32;
    /// `func_80099AA8`. The default answer that defers.
    fn answer_interrupt_later(&mut self, player: PlayerSlot);
}

/// The bound of the flight states' functions.
pub trait FlightBounds:
    PlayersState
    + MovementDataAccess
    + FlightWorld
    + AttackServices
    + FlightServices
    + FlightStateServices
{
}

impl<W> FlightBounds for W where
    W: PlayersState
        + MovementDataAccess
        + FlightWorld
        + AttackServices
        + FlightServices
        + FlightStateServices
{
}

// ----------------------------------------------------------------------- the profile

/// T22. The flight's speeds (the fly state's enter and the climb).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FlightTuning {
    /// The speed the flight starts at.
    pub speed: f32,
    /// The terminal velocity of the flight's start.
    pub terminal_velocity: f32,
    /// What a boost's count is multiplied by while the player climbs.
    pub boost_lift: f32,
}

/// T23. Where a beak bomb ends (`func_80800D80_bsbfly`'s literals).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DiveEnds {
    /// The state a dive that is let go or runs out ends in.
    pub recovery: PlayerStateId,
    /// The state in water.
    pub plunge: PlayerStateId,
    /// The state of a hit of the floor's flag 8 or its surface bit 0x80.
    pub bounce: PlayerStateId,
    /// The state of a hard hit that leaves health.
    pub bonk: PlayerStateId,
    /// The state of a hard hit that leaves none.
    pub knocked_out: PlayerStateId,
    /// The state of a soft hit.
    pub crash: PlayerStateId,
}

/// T21. The literals in which the Banjo-Kazooie family's shared helpers and Kazooie's differ.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FlightProfile {
    pub take_off_animation: i32,
    pub take_off_duration: f32,
    /// The animation's mark at which the take-off launches.
    pub launch_at: f32,
    pub fly: PlayerStateId,
    pub fly_animation: i32,
    pub fly_animation_duration: f32,
    pub tuning: FlightTuning,
    /// The states a first-person aim carries over (the flag 0x2F).
    pub aiming_states: [PlayerStateId; 3],
    pub dive_animation: i32,
    pub dive_loop_animation: i32,
    pub dive_sound: i32,
    pub sparkle: ParticleScriptRef,
    pub dive_ends: DiveEnds,
    pub recovery_animation: i32,
    pub recovery_animation_duration: f32,
    pub recovery_sound: i32,
    pub recovery_exit_states: [PlayerStateId; 3],
    pub recovery_exit_sound: i32,
    pub crash_animation: i32,
    pub crash_animation_duration: f32,
    pub crash_second_thud: i32,
    pub get_up_animation: i32,
    pub get_up_duration: f32,
}

/// The state ids of this unit's states (the table `D_80117F30` names them; 4c-3 declares only some).
pub mod ids {
    use crate::actors::player::PlayerStateId;
    pub const SLOW_WALK: PlayerStateId = PlayerStateId(1);
    pub const BOUNCE: PlayerStateId = PlayerStateId(0x18);
    pub const WALK_LANDING: PlayerStateId = PlayerStateId(0x20);
    pub const BEAK_BUSTER: PlayerStateId = PlayerStateId(0xF);
    pub const FALL: PlayerStateId = PlayerStateId(0x2F);
    pub const BEAK_BOMB: PlayerStateId = PlayerStateId(0x2A);
    pub const FLIGHT_HIT: PlayerStateId = PlayerStateId(0x91);
    pub const DEAD: PlayerStateId = PlayerStateId(0x41);
    pub const WATER: PlayerStateId = PlayerStateId(0x4C);
    pub const RECOVERY: PlayerStateId = PlayerStateId(0x57);
    pub const CRASH: PlayerStateId = PlayerStateId(0x58);
    pub const BONK: PlayerStateId = PlayerStateId(0x59);
}
use ids::*;

impl FlightProfile {
    /// Banjo-Kazooie (`bs/bfly.c`).
    pub const BANJO_KAZOOIE: FlightProfile = FlightProfile {
        take_off_animation: 0x45,
        take_off_duration: 1.4,
        launch_at: 0.2416,
        fly: PlayerStateId::FLY,
        fly_animation: 0x38,
        fly_animation_duration: 0.62,
        tuning: FlightTuning {
            speed: 600.0,
            terminal_velocity: -99.9,
            boost_lift: 400.0,
        },
        aiming_states: [BOUNCE, BEAK_BOMB, FLIGHT_HIT],
        dive_animation: 0x43,
        dive_loop_animation: 0x47,
        dive_sound: 0x439,
        sparkle: FLIGHT_SPARKLE,
        dive_ends: DiveEnds {
            recovery: RECOVERY,
            plunge: WATER,
            bounce: BOUNCE,
            bonk: BONK,
            knocked_out: DEAD,
            crash: CRASH,
        },
        recovery_animation: 0xCC,
        recovery_animation_duration: 0.38,
        recovery_sound: 0x420,
        recovery_exit_states: [WALK_LANDING, PlayerStateId::FLY, PlayerStateId::SWIM],
        recovery_exit_sound: 0x3EA,
        crash_animation: 0x3E,
        crash_animation_duration: 1.4,
        crash_second_thud: 0x427,
        get_up_animation: 0xD2,
        get_up_duration: 2.25,
    };
}

/// T28. The sparkles' particle script of `bs/bfly.c` (ROM content; the number is the registry's
/// of 4a group 1).
#[doc(alias = "D_80801D20_bsbfly")]
pub const FLIGHT_SPARKLE: ParticleScriptRef = ParticleScriptRef(0);

// ------------------------------------------------------------------------ the phase types

/// T24. The beak bomb's phase, word +0x160 (`func_80800A24_bsbfly`'s argument).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DivePhase {
    Ending = 0,
    Aiming = 1,
    Diving = 2,
    Holding = 3,
}

impl DivePhase {
    /// `None` for another word: the update then only decides the state.
    #[must_use]
    pub fn of(word: u32) -> Option<DivePhase> {
        match word {
            0 => Some(DivePhase::Ending),
            1 => Some(DivePhase::Aiming),
            2 => Some(DivePhase::Diving),
            3 => Some(DivePhase::Holding),
            _ => None,
        }
    }
}

/// T25. The fly state's climb, word +0x160.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClimbPhase {
    Gliding = 0,
    Climbing = 1,
}

impl ClimbPhase {
    /// `None` for another word: the switch has no arm for it.
    #[must_use]
    pub fn of(word: u32) -> Option<ClimbPhase> {
        match word {
            0 => Some(ClimbPhase::Gliding),
            1 => Some(ClimbPhase::Climbing),
            _ => None,
        }
    }
}

/// T26. The crash's phase, word +0x160.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CrashPhase {
    Tumbling = 0,
    GettingUp = 1,
    Dying = 2,
}

impl CrashPhase {
    /// `None` for another word: the switch has no arm for it.
    #[must_use]
    pub fn of(word: u32) -> Option<CrashPhase> {
        match word {
            0 => Some(CrashPhase::Tumbling),
            1 => Some(CrashPhase::GettingUp),
            2 => Some(CrashPhase::Dying),
            _ => None,
        }
    }
}

/// T27. The recovery's phase, word +0x160.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RecoveryPhase {
    Falling = 0,
    Landing = 1,
}

impl RecoveryPhase {
    /// `None` for another word: the switch has no arm for it.
    #[must_use]
    pub fn of(word: u32) -> Option<RecoveryPhase> {
        match word {
            0 => Some(RecoveryPhase::Falling),
            1 => Some(RecoveryPhase::Landing),
            _ => None,
        }
    }
}

// ------------------------------------------------------------------------ views [O3]

/// +0x15C: a boost the fly state starts on its first frames (written by the recovery and by the
/// bounce's landing, cleared by the take-off and the fly update).
#[must_use]
pub fn boost_pending(scratch: &StateScratch) -> u32 {
    scratch.words[0]
}

/// Stores the pending boost.
pub fn set_boost_pending(scratch: &mut StateScratch, value: u32) {
    scratch.words[0] = value;
}

/// +0x160: the take-off's "launched", the fly state's climb, the dive's, the crash's and the
/// recovery's phase.
#[must_use]
pub fn phase_word(scratch: &StateScratch) -> u32 {
    scratch.words[1]
}

/// Stores the phase word.
pub fn set_phase_word(scratch: &mut StateScratch, value: u32) {
    scratch.words[1] = value;
}

/// The flight memory of the running session.
pub(super) fn memory<W: PlayersState>(world: &mut W, player: PlayerSlot) -> &mut FlightMemory {
    world
        .player_mut(player)
        .state_memory
        .as_mut()
        .expect("the flight's memory is held in the session")
        .flight_mut()
}

pub(super) fn phase_of<W: PlayersState>(world: &W, player: PlayerSlot) -> u32 {
    phase_word(&world.player(player).scratch)
}

pub(super) fn set_phase<W: PlayersState>(world: &mut W, player: PlayerSlot, value: u32) {
    set_phase_word(&mut world.player_mut(player).scratch, value);
}

/// The original's `anctrl_isAt` on the player's controller.
pub(super) fn animation_at<W: PlayersState>(world: &W, player: PlayerSlot, mark: f32) -> bool {
    world.player(player).animation.controller().has_passed(mark)
}

pub(super) fn set_state<W: FlightBounds>(world: &mut W, player: PlayerSlot, state: PlayerStateId) {
    <W as AttackServices>::set_state(world, player, state);
}

pub(super) fn set_modes<W: FlightBounds>(
    world: &mut W,
    player: PlayerSlot,
    animation: i32,
    yaw: i32,
    turn: i32,
    physics: i32,
) {
    <W as AttackServices>::set_modes(
        world,
        player,
        PlayerAnimUpdateMode(animation),
        YawUpdateMode(yaw),
        TurnMode(turn),
        PlayerPhysicsMode(physics),
    );
}

fn rumble_fading<W: FlightBounds>(
    world: &mut W,
    player: PlayerSlot,
    start: f32,
    end: f32,
    duration: f32,
) {
    <W as AttackServices>::rumble(
        world,
        player,
        RumbleRequest::Fading {
            start,
            end,
            duration,
        },
    );
}

/// The flag of a beak bomb's dive (flag 0x1C).
const DIVING_FLAG: PlayerFlagId = PlayerFlagId(0x1C);
/// The flags the dive reads and the first person's aim keeps (8, 9, 7, 0x2F, 0x30).
const DIVE_BOUNCE_FLAG: PlayerFlagId = PlayerFlagId(8);
const FLY_STILL_FLAG: PlayerFlagId = PlayerFlagId(9);
const JIGGY_REQUEST_FLAG: PlayerFlagId = PlayerFlagId(7);
const AIM_EGGS_IN_FLIGHT: PlayerFlagId = PlayerFlagId(0x2F);
const AIM_EGGS_ZOOMED: PlayerFlagId = PlayerFlagId(0x30);
/// The step timers: the dive's feather timer and the crash's death timer.
const DIVE_TIMER: StepTimerId = StepTimerId(1);
const DEATH_TIMER: StepTimerId = StepTimerId(0);
/// The ability the take-off uses up.
const TAKE_OFF_ABILITY: crate::actors::player::AbilityId = crate::actors::player::AbilityId(0x44);
/// The interrupts the flight answers.
pub(super) const JIGGY_DANCE_REQUEST: InterruptId = InterruptId(9);
const UPDRAFT: InterruptId = InterruptId(0x18);

// -------------------------------------------------------------------- the session (shared)

/// F1. The flight's movement set-up: the model's lift, the yaw's and the roll's rates, the
/// pitch's rate, the collision's size and mode.
#[doc(alias = "func_808000AC_bsbfly")]
#[doc(alias = "func_808000AC_bskazfly")]
pub fn set_up_flight_movement<W: FlightBounds>(world: &mut W, player: PlayerSlot) {
    world.set_offset_height(player, 60.0);
    let this = world.player_mut(player);
    this.yaw.set_update_mode(YawUpdateMode(3));
    this.yaw.set_bounded_speed(500.0, 2.0);
    this.roll.set_rate(500.0, 2.0);
    this.flight_pitch_rate();
    world.set_collision_size(player, 65.0, 50.0);
    world.set_collision_mode(player, CollisionMode(4));
}

/// F2. Unless the state before is of the flight's class: the memory, the wing sound, F1, the
/// boost cleared and enabled.
#[doc(alias = "func_80800128_bsbfly")]
#[doc(alias = "func_80800128_bskazfly")]
pub fn enter_flight_session<W: FlightBounds>(world: &mut W, player: PlayerSlot) {
    let previous_flies = world
        .player(player)
        .state
        .previous_is(&world.players().state_table, StateClass::FLY);
    if !previous_flies {
        world.player_mut(player).state_memory = Some(StateMemory::Flight(FlightMemory::default()));
        start_flight(world, player);
        set_up_flight_movement(world, player);
        let boost = &mut world.player_mut(player).boost;
        boost.clear();
        boost.set_enabled(1);
    }
}

/// F3. Unless the state after is of the flight's class: the session's end.
#[doc(alias = "func_80800188_bsbfly")]
#[doc(alias = "func_80800188_bskazfly")]
pub fn leave_flight_session<W: FlightBounds>(world: &mut W, player: PlayerSlot) {
    let next_flies = world
        .player(player)
        .state
        .next_is(&world.players().state_table, StateClass::FLY);
    if !next_flies {
        stop_wing_sound(world, player);
        world.player_mut(player).state_memory = None;
        reset_gravity(world, player);
        reset_terminal_velocity(world, player);
        <W as AttackServices>::set_expression(world, player, 0);
        world.set_offset_height(player, 0.0);
        world.level_out(player);
        world
            .player_mut(player)
            .yaw
            .set_update_mode(YawUpdateMode(1));
        world.clear_forced_camera(player);
        world.reset_collision_size(player);
        world.set_collision_mode(player, CollisionMode(1));
        world.player_mut(player).boost.set_enabled(0);
        let flags = &mut world.player_mut(player).flags;
        flags.clear(AIM_EGGS_IN_FLIGHT);
        flags.clear(AIM_EGGS_ZOOMED);
    }
}

// -------------------------------------------------------------------------- shared helpers

/// F4. Feather sparkles near the player: three draws (x, y, z), then the script's burst.
#[doc(alias = "func_80800000_bsbfly")]
#[doc(alias = "func_80800000_bskazfly")]
pub fn spawn_flight_sparkle<W: FlightBounds>(
    world: &mut W,
    player: PlayerSlot,
    script: ParticleScriptRef,
) {
    let mut at = world.player(player).position.get();
    at.x += <W as FlightServices>::next_float_in(world, -30.0, 30.0);
    at.y += 50.0 + <W as FlightServices>::next_float_in(world, 0.0, 30.0);
    at.z += <W as FlightServices>::next_float_in(world, -30.0, 30.0);
    world.burst_from_script(&at, script);
}

/// F5. The take-off's set-up (the hooks' shared body).
pub fn begin_take_off<W: FlightBounds>(world: &mut W, player: PlayerSlot, profile: &FlightProfile) {
    let settings = <W as AttackServices>::animation_settings(world);
    world.player_mut(player).animation.play_once(
        &settings,
        profile.take_off_animation,
        profile.take_off_duration,
    );
    set_modes(world, player, 1, 1, 3, 6);
    if world.player(player).stick.distance() != 0.0 {
        let angle = <W as FlightCalls>::stick_angle_in_view(world, player);
        world.player_mut(player).yaw.set_ideal(angle);
    }
    let this = world.player_mut(player);
    let ideal = this.yaw.ideal();
    this.physics.set_target_yaw(ideal);
    this.physics.set_velocity(None);
    this.physics.set_target_speed(0.0);
    this.physics.set_gravity(-1200.0);
    <W as AttackServices>::set_expression(world, player, 1);
    <W as AttackServices>::play_squawk(world, player);
    let scratch = &mut world.player_mut(player).scratch;
    set_phase_word(scratch, 0);
    set_boost_pending(scratch, 0);
}

/// F6. A frame of the take-off.
pub fn take_off_step<W: FlightBounds>(world: &mut W, player: PlayerSlot, profile: &FlightProfile) {
    let mut next = PlayerStateId(0);
    if phase_of(world, player) == 0 {
        if animation_at(world, player, profile.launch_at) {
            let this = world.player_mut(player);
            this.animation.controller_mut().set_duration(2.4);
            this.physics.set_vertical_velocity(1600.0);
            <W as AttackServices>::play_voice(world, player, 0x406, 0.7);
            set_phase(world, player, 1);
        }
    } else {
        spawn_flight_sparkle(world, player, profile.sparkle);
        if world.player(player).physics.vertical_velocity() < 0.0 {
            next = profile.fly;
        }
    }
    set_state(world, player, next);
}

/// F7. The fly state's set-up.
pub fn begin_fly<W: FlightBounds>(world: &mut W, player: PlayerSlot, profile: &FlightProfile) {
    let settings = <W as AttackServices>::animation_settings(world);
    world.player_mut(player).animation.play_loop_smooth(
        &settings,
        profile.fly_animation,
        profile.fly_animation_duration,
    );
    set_modes(world, player, 1, 1, 3, 3);
    let still = world.player(player).flags.get(FLY_STILL_FLAG) != 0;
    let this = world.player_mut(player);
    this.physics
        .set_target_speed(if still { 0.0 } else { profile.tuning.speed });
    let ideal = this.yaw.ideal();
    let speed = this.physics.target_speed();
    this.physics.set_horizontal_velocity(ideal, speed);
    this.physics.set_target_yaw(ideal);
    <W as AttackServices>::set_expression(world, player, 1);
    let this = world.player_mut(player);
    this.physics.set_gravity(-300.0);
    this.physics
        .set_terminal_velocity(profile.tuning.terminal_velocity);
    world.force_camera(player, 3);
    enter_flight_session(world, player);
    memory(world, player).countdown = 1.0;
    set_phase(world, player, 0);
    memory(world, player).flap_queued = 0;
    enter_flight_first_person(world, player);
}

/// F8. The flap A queued, taken on frames divisible by 3 and paid with a red feather, and the
/// boost a used feather or the pending boost starts; the boost's count after.
pub fn use_queued_flap<W: FlightBounds>(world: &mut W, player: PlayerSlot) -> i32 {
    let mut feather_used = 0;
    if <W as AttackServices>::button_pressed(world, player, ControllerButton::A) {
        memory(world, player).flap_queued = 1;
    }
    if memory(world, player).flap_queued != 0 && <W as FlightServices>::frame_number(world) % 3 == 0
    {
        memory(world, player).flap_queued = 0;
        feather_used = red_feathers(world, player);
    }
    let pending = boost_pending(&world.player(player).scratch) != 0;
    if feather_used != 0 || pending {
        if feather_used != 0 {
            world
                .player_mut(player)
                .animation
                .controller_mut()
                .set_duration(0.3);
            world.use_feather(player);
        }
        if pending {
            set_boost_pending(&mut world.player_mut(player).scratch, 0);
            world.player_mut(player).boost.start(0.35);
        } else {
            world.player_mut(player).boost.start(1.0);
        }
    }
    world.player(player).boost.running()
}

/// F9. The climb while a boost runs ([`ClimbPhase`]), then the wing beat's sound and the flight's
/// physics with the family's speeds.
pub fn climb_and_fly<W: FlightBounds>(
    world: &mut W,
    player: PlayerSlot,
    boost: i32,
    tuning: &FlightTuning,
) {
    world.player_mut(player).flight.set_fast(0);
    match ClimbPhase::of(phase_of(world, player)) {
        Some(ClimbPhase::Gliding) => {
            if boost != 0 {
                set_phase(world, player, ClimbPhase::Climbing as u32);
            }
        }
        Some(ClimbPhase::Climbing) => {
            let this = world.player_mut(player);
            this.flight.set_fast(1);
            let target = normalize_degrees(this.pitch.ideal() - 30.0);
            let mut ideal = target;
            if target > 80.0 && target < 300.0 {
                ideal = 300.0;
            }
            this.pitch.set_ideal(ideal);
            this.fast_flight_pitch_rate();
            if boost != 0 {
                this.physics
                    .set_vertical_velocity(boost as f32 * tuning.boost_lift);
            }
            if boost == 0 {
                this.animation.controller_mut().set_duration(0.62);
                this.flight_pitch_rate();
                set_phase(world, player, ClimbPhase::Gliding as u32);
            }
        }
        None => {}
    }
    if animation_at(world, player, 0.1358) {
        world.play_effect_random(player, 0x3FF, 0.6, 0.7, 10000, 12000);
    }
    world.player_mut(player).flight_physics(
        300.0,
        80.0,
        tuning.speed,
        -300.0,
        tuning.terminal_velocity,
        -700.0,
        -1000.0,
    );
}

/// F10. Whether B starts a beak bomb now, in the original's `&&` order: the cooldown is zero,
/// B went down, the player may, and the feather is used last.
pub fn beak_bomb_requested<W: FlightBounds>(world: &mut W, player: PlayerSlot) -> bool {
    memory(world, player).countdown == 0.0
        && <W as AttackServices>::button_pressed(world, player, ControllerButton::B)
        && world.can_beak_bomb(player)
        && red_feathers(world, player) != 0
}

/// F11. The fly state's end: the aim's flags for the three states, the first person off.
pub fn leave_fly<W: FlightBounds>(world: &mut W, player: PlayerSlot, profile: &FlightProfile) {
    let flags = &mut world.player_mut(player).flags;
    flags.clear(AIM_EGGS_IN_FLIGHT);
    flags.clear(AIM_EGGS_ZOOMED);
    let next = world.player(player).state.next();
    if profile.aiming_states.contains(&next)
        && world.player(player).first_person.mode() == FirstPersonMode(3)
    {
        world.player_mut(player).flags.set(AIM_EGGS_IN_FLIGHT);
        if world.is_aiming_eggs(player) {
            world.player_mut(player).flags.set(AIM_EGGS_ZOOMED);
        }
    }
    world.first_person_off(player);
    let flight = &mut world.player_mut(player).flight;
    flight.set_climb_bias(0.0);
    flight.set_fast(0);
    leave_flight_session(world, player);
}

/// F12. The impact's point (the position plus the dive's direction) as the hit's origin, and the
/// bonk's sound.
#[doc(alias = "func_808009D0_bsbfly")]
#[doc(alias = "func_80800974_bskazfly")]
pub fn mark_dive_impact<W: FlightBounds>(world: &mut W, player: PlayerSlot) {
    let mut at = world.player(player).position.get();
    let direction = memory(world, player).dive_direction;
    vec3::add_assign(&mut at, &direction);
    world.set_hit_origin(player, &at);
    <W as FlightServices>::play_effect(world, player, 0x40D, 1.0);
}

/// F13. Sets up a phase of the beak bomb and stores it ([`DivePhase`]).
#[doc(alias = "func_80800A24_bsbfly")]
#[doc(alias = "func_808009C8_bskazfly")]
pub fn set_dive_phase<W: FlightBounds>(
    world: &mut W,
    player: PlayerSlot,
    phase: DivePhase,
    profile: &FlightProfile,
) {
    match phase {
        DivePhase::Ending => {
            world.stop_voice(player);
            world.player_mut(player).flags.clear(DIVING_FLAG);
        }
        DivePhase::Aiming => {
            let settings = <W as AttackServices>::animation_settings(world);
            world.player_mut(player).animation.play_once_smooth(
                &settings,
                profile.dive_animation,
                1.0,
            );
            set_modes(world, player, 1, 1, 3, 7);
            let (direction, angles) = flight_aim(world, player, 4200.0);
            memory(world, player).dive_direction = direction;
            let this = world.player_mut(player);
            this.yaw.set_ideal(angles.y + 180.0);
            this.pitch.set_ideal(angles.x);
            this.roll.set_ideal(0.0);
            this.physics.set_velocity(Some(&direction));
            <W as AttackServices>::set_expression(world, player, 1);
            world.force_camera(player, 4);
            world.set_dive_camera(player, &direction);
            world.set_flying_camera_flag(player, 1);
            <W as AttackServices>::play_effect_with_volume(
                world,
                player,
                profile.dive_sound,
                1.0,
                28000,
            );
            let this = world.player_mut(player);
            this.flags.clear(DIVING_FLAG);
            let here = this.position.get();
            memory(world, player).dive_start = here;
            world.use_feather(player);
        }
        DivePhase::Diving => {
            set_physics_mode(world, player, PlayerPhysicsMode(8));
            world.force_camera(player, 4);
            let direction = memory(world, player).dive_direction;
            world.set_dive_camera(player, &direction);
            let this = world.player_mut(player);
            this.animation.controller_mut().set_duration(0.05);
            <W as AttackServices>::play_effect_with_volume(world, player, 0x4437, 1.3, 32767);
            let this = world.player_mut(player);
            this.flags.set(DIVING_FLAG);
            this.step_timers.set(DIVE_TIMER, 0.0001);
        }
        DivePhase::Holding => {}
    }
    set_phase(world, player, phase as u32);
}

/// F14. The dive's direction turned by the stick in the view's frame, and the velocity.
#[doc(alias = "func_80800C38_bsbfly")]
#[doc(alias = "func_80800BDC_bskazfly")]
pub fn steer_dive<W: FlightBounds>(world: &mut W, player: PlayerSlot) {
    let mut aim = Vec3::ZERO;
    let direction = memory(world, player).dive_direction;
    vec3::copy(&mut aim, &direction);
    let angles = world.view_angles(player);
    let stick = &world.player(player).stick;
    let (x, y) = (stick.x(), stick.y());
    let mut push = Vec3::ZERO;
    vec3::set(&mut push, x * 1000.0, 0.0, 0.0);
    let source = push;
    vec3::rotate_x(&mut push, &source, angles.x);
    let source = push;
    vec3::rotate_y(&mut push, &source, angles.y);
    vec3::add_assign(&mut aim, &push);
    vec3::set(&mut push, 0.0, -y * 1000.0, 0.0);
    let source = push;
    vec3::rotate_x(&mut push, &source, angles.x);
    let source = push;
    vec3::rotate_y(&mut push, &source, angles.y);
    vec3::add_assign(&mut aim, &push);
    world.player_mut(player).physics.set_velocity(Some(&aim));
}

/// F15. The state a contact ends the dive in, or `next` where there is none: the water first
/// (a contact may overwrite it).
#[doc(alias = "func_80800D80_bsbfly")]
#[doc(alias = "func_80800D24_bskazfly")]
pub fn dive_contact_state<W: FlightBounds>(
    world: &mut W,
    player: PlayerSlot,
    next: PlayerStateId,
    ends: &DiveEnds,
) -> PlayerStateId {
    let mut next = next;
    if <W as AttackServices>::in_water(world, player) {
        next = ends.plunge;
    }
    let stable = world.player(player).is_stable();
    if world.player(player).collision.contact() == 0 && !stable {
        return next;
    }
    let (normal, flags) = if stable {
        let normal = world.floor_normal(player);
        (normal, world.player(player).collision.floor_flags().0)
    } else {
        let normal = world.contact_normal(player);
        (normal, world.contact_flags(player))
    };
    let mut direction = Vec3::ZERO;
    let stored = memory(world, player).dive_direction;
    vec3::copy(&mut direction, &stored);
    vec3::normalize(&mut direction);
    let dot = abs_f32(vec3::dot(&normal, &direction));
    if world.player(player).flags.get(DIVE_BOUNCE_FLAG) != 0 || flags & 0x80 != 0 {
        mark_dive_impact(world, player);
        next = ends.bounce;
    } else if dot > 0.4 {
        if normal.y < 0.65 {
            mark_dive_impact(world, player);
            world.change_health(player, -1);
            next = if world.health(player) != 0 {
                ends.bonk
            } else {
                ends.knocked_out
            };
        } else {
            next = ends.crash;
        }
    } else if stable {
        next = ends.crash;
    }
    next
}

/// F16. A frame of the beak bomb (the hooks' shared body).
pub fn beak_bomb_step<W: FlightBounds>(world: &mut W, player: PlayerSlot, profile: &FlightProfile) {
    let mut next = PlayerStateId(0);
    update_wing_sound(world, player);
    world.place_effect_source(player);
    match DivePhase::of(phase_of(world, player)) {
        Some(DivePhase::Aiming) => {
            if animation_at(world, player, 0.6905) {
                set_dive_phase(world, player, DivePhase::Diving, profile);
            }
        }
        Some(DivePhase::Diving) => {
            steer_dive(world, player);
            if world.player(player).animation.controller().is_stopped() {
                let controller = world.player_mut(player).animation.controller_mut();
                controller.set_animation_index(profile.dive_loop_animation as i16);
                controller.set_duration(0.3);
                controller.set_playback_type(PlaybackType::Loop);
                controller.start();
            }
            let mut delta = world.player(player).position.get();
            let start = memory(world, player).dive_start;
            vec3::subtract_assign(&mut delta, &start);
            let distance = vec3::length_squared(&delta);
            world
                .player_mut(player)
                .flight
                .set_climb_bias(remap_clamped(distance, 0.0, 16_000_000.0, 0.2, 0.7));
            let distance = vec3::length_squared(&delta);
            if distance > 16_000_000.0 {
                if <W as AttackServices>::button_held(world, player, ControllerButton::B) {
                    set_dive_phase(world, player, DivePhase::Holding, profile);
                } else {
                    next = profile.dive_ends.recovery;
                }
            }
            spawn_flight_sparkle(world, player, profile.sparkle);
            next = dive_contact_state(world, player, next, &profile.dive_ends);
        }
        Some(DivePhase::Holding) => {
            steer_dive(world, player);
            if <W as AttackServices>::button_released(world, player, ControllerButton::B) {
                next = profile.dive_ends.recovery;
            } else {
                let delta = <W as AttackServices>::frame_delta(world);
                if world
                    .player_mut(player)
                    .step_timers
                    .count_down(DIVE_TIMER, delta)
                {
                    if red_feathers(world, player) != 0 {
                        world.use_feather(player);
                        world.player_mut(player).step_timers.set(DIVE_TIMER, 1.0);
                    } else {
                        next = profile.dive_ends.recovery;
                    }
                }
            }
            spawn_flight_sparkle(world, player, profile.sparkle);
            next = dive_contact_state(world, player, next, &profile.dive_ends);
        }
        Some(DivePhase::Ending) | None => {}
    }
    set_state(world, player, next);
}

/// F17. The recovery's set-up.
pub fn begin_recovery<W: FlightBounds>(world: &mut W, player: PlayerSlot, profile: &FlightProfile) {
    let settings = <W as AttackServices>::animation_settings(world);
    let controller = world.player_mut(player).animation.controller_mut();
    controller.reset(&settings);
    controller.set_transition_duration(0.3);
    controller.set_animation_index(profile.recovery_animation as i16);
    controller.set_duration(profile.recovery_animation_duration);
    controller.set_playback_type(PlaybackType::Loop);
    controller.start();
    set_modes(world, player, 1, 1, 3, 3);
    <W as AttackServices>::set_expression(world, player, 1);
    enter_flight_session(world, player);
    world.reset_collision_size(player);
    world.set_collision_mode(player, CollisionMode(1));
    let this = world.player_mut(player);
    this.roll.set_ideal(0.0);
    this.pitch.set_ideal(0.0);
    reset_gravity(world, player);
    reset_terminal_velocity(world, player);
    world.set_offset_height(player, 0.0);
    <W as AttackServices>::play_effect_with_volume(
        world,
        player,
        profile.recovery_sound,
        1.0,
        0x7FFF,
    );
    <W as FlightCalls>::play_sound(world, player, 0x444, 1.0, 0x7FFF);
    memory(world, player).countdown = 0.35;
    set_phase(world, player, RecoveryPhase::Falling as u32);
}

/// F18. The recovery's end.
pub fn leave_recovery<W: FlightBounds>(world: &mut W, player: PlayerSlot, profile: &FlightProfile) {
    world.stop_voice(player);
    world.stop_effect_source(player);
    let next_flies = world
        .player(player)
        .state
        .next_is(&world.players().state_table, StateClass::FLY);
    if next_flies {
        set_up_flight_movement(world, player);
    }
    let next = world.player(player).state.next();
    if profile.recovery_exit_states.contains(&next) {
        <W as FlightServices>::play_sound_plain(world, player, profile.recovery_exit_sound, 1.0);
    }
    leave_flight_session(world, player);
    <W as AttackServices>::set_expression(world, player, 0);
}

/// F19. Eight puffs of dust around the player.
#[doc(alias = "func_8080145C_bsbfly")]
#[doc(alias = "func_808013BC_bskazfly")]
pub fn crash_dust_ring<W: FlightBounds>(world: &mut W, player: PlayerSlot) {
    let mut angle = 0.0_f32;
    while angle < 360.0 {
        world.puff_low(player, angle, 230.0);
        angle += 45.0;
    }
}

/// F20. The crash's set-up before the damage: the animation to the rumble.
pub fn begin_crash<W: FlightBounds>(world: &mut W, player: PlayerSlot, profile: &FlightProfile) {
    let settings = <W as AttackServices>::animation_settings(world);
    world.player_mut(player).animation.play_once_smooth(
        &settings,
        profile.crash_animation,
        profile.crash_animation_duration,
    );
    set_modes(world, player, 1, 1, 3, 3);
    <W as AttackServices>::set_expression(world, player, 1);
    <W as AttackServices>::play_voice_with_volume(world, player, 0x417, 0.8, 0x7FFF);
    world.play_random_cry(player, 1.8);
    rumble_fading(world, player, 1.0, 0.5, 0.5);
}

/// F21. The crash's set-up after the damage: the death's announcement, the dust, the marker
/// out of the collisions and the phase.
pub fn finish_crash_enter<W: FlightBounds>(world: &mut W, player: PlayerSlot) {
    world.change_health(player, -1);
    if world.health(player) == 0 {
        world.announce_death(player);
    }
    crash_dust_ring(world, player);
    world.disable_marker_collision(player);
    set_phase(world, player, CrashPhase::Tumbling as u32);
}

/// F22. The crash's sounds and dust by its animation; `second_thud` is the family's sound.
#[doc(alias = "func_808015C4_bsbfly")]
#[doc(alias = "func_80801550_bskazfly")]
pub fn crash_sounds<W: FlightBounds>(world: &mut W, player: PlayerSlot, second_thud: i32) {
    if animation_at(world, player, 0.3659) {
        <W as AttackServices>::play_voice_with_volume(world, player, 0x417, 1.0, 0x36B0);
        <W as AttackServices>::play_voice_with_volume(world, player, 0x4454, 1.0, 0x6D60);
    }
    if animation_at(world, player, 0.6862) {
        <W as AttackServices>::play_voice_with_volume(world, player, 0x417, 0.8, 0x4650);
        <W as AttackServices>::play_voice_with_volume(world, player, second_thud, 1.0, 0x55F0);
    }
    if animation_at(world, player, 0.92) {
        world.player_mut(player).physics.set_target_speed(0.0);
    }
    if world
        .player(player)
        .animation
        .controller()
        .animation_timer()
        < 0.8
    {
        world.puff_cycle(player);
    }
}

/// F23. The crash's phase 0 (the tumble, and the death when a member died) and phase 2 (the
/// dying: the timer and the death).
pub fn crash_tumble<W: FlightBounds>(world: &mut W, player: PlayerSlot, profile: &FlightProfile) {
    crash_sounds(world, player, profile.crash_second_thud);
    if animation_at(world, player, 0.2) {
        if world.member_died() != 0 {
            world.play_death_music(player);
            world.set_state_camera(player, 0xA);
            world.set_death_camera(player, 30.0);
            world.announce_death(player);
            world.player_mut(player).step_timers.set(DEATH_TIMER, 3.2);
            set_phase(world, player, CrashPhase::Dying as u32);
        }
    } else if animation_at(world, player, 0.92) {
        let settings = <W as AttackServices>::animation_settings(world);
        world.player_mut(player).animation.play_once_smooth(
            &settings,
            profile.get_up_animation,
            profile.get_up_duration,
        );
        set_phase(world, player, CrashPhase::GettingUp as u32);
    }
}

/// F23. The crash's phase 2: the sounds, and the death when the timer runs out.
pub fn crash_dying<W: FlightBounds>(world: &mut W, player: PlayerSlot, second_thud: i32) {
    crash_sounds(world, player, second_thud);
    let delta = <W as AttackServices>::frame_delta(world);
    if world
        .player_mut(player)
        .step_timers
        .count_down(DEATH_TIMER, delta)
    {
        world.trigger_death(player);
    }
}

// ----------------------------------------------------------- hooks shared by both families

/// F24. The take-off's exit.
#[doc(alias = "func_808003E0_bsbfly")]
#[doc(alias = "func_808003E0_bskazfly")]
pub fn take_off_exit<W: FlightBounds>(world: &mut W, player: PlayerSlot) {
    <W as AttackServices>::use_ability(world, TAKE_OFF_ABILITY);
    <W as AttackServices>::set_expression(world, player, 0);
    world.clear_forced_camera(player);
}

/// F25. The crash's exit.
#[doc(alias = "func_8080183C_bsbfly")]
#[doc(alias = "func_808017B0_bskazfly")]
pub fn crash_exit<W: FlightBounds>(world: &mut W, player: PlayerSlot) {
    world.clear_forced_camera(player);
    world.level_out(player);
    <W as AttackServices>::set_expression(world, player, 0);
    world.enable_marker_collision(player);
}

/// F26. The bounce's exit: the launch's end, then the session's.
#[doc(alias = "func_80801A44_bsbfly")]
#[doc(alias = "func_8080198C_bskazfly")]
pub fn flight_bounce_exit<W: FlightBounds>(world: &mut W, player: PlayerSlot) {
    end_launch(world, player);
    leave_flight_session(world, player);
}

/// F27. The locked flight's exit.
#[doc(alias = "func_80801B80_bsbfly")]
#[doc(alias = "func_80801ABC_bskazfly")]
pub fn flight_locked_exit<W: FlightBounds>(world: &mut W, player: PlayerSlot) {
    leave_flight_session(world, player);
}

/// F28. The drone state's enter: the session, the drone's, and the clockwork's wait in the fly
/// physics mode.
#[doc(alias = "func_80801C58_bsbfly")]
#[doc(alias = "func_80801B50_bskazfly")]
pub fn flight_drone_enter<W: FlightBounds>(world: &mut W, player: PlayerSlot) {
    enter_flight_session(world, player);
    world.drone_enter(player);
    if world.drone_mode(player) == 0xE {
        set_physics_mode(world, player, PlayerPhysicsMode(7));
    }
}

/// F28. The drone state's update.
#[doc(alias = "func_80801C9C_bsbfly")]
#[doc(alias = "func_80801B94_bskazfly")]
pub fn flight_drone_update<W: FlightBounds>(world: &mut W, player: PlayerSlot) {
    world.drone_update(player);
}

/// F28. The drone state's exit.
#[doc(alias = "func_80801CBC_bsbfly")]
#[doc(alias = "func_80801BB4_bskazfly")]
pub fn flight_drone_exit<W: FlightBounds>(world: &mut W, player: PlayerSlot) {
    world.drone_exit(player);
    leave_flight_session(world, player);
}

/// The drone state's interrupt hook (`_bsdrone_entrypoint_3`): a thin hook.
pub fn flight_drone_interrupt<W: FlightBounds>(world: &mut W, player: PlayerSlot) {
    world.drone_interrupt(player);
}

/// F29. Interrupt 9 in flight: accepted, flag 7 set, the held jiggy dance cancelled.
pub fn take_jiggy_dance_request<W: FlightBounds>(world: &mut W, player: PlayerSlot) {
    let this = world.player_mut(player);
    this.state.set_reply(InterruptReply::ACCEPTED);
    this.flags.set(JIGGY_REQUEST_FLAG);
    world.cancel_held_jiggy_dance(player);
}

/// F39. The default answer the state table names (`func_80099B94`).
pub fn answer_interrupt_hook<W: FlightBounds>(world: &mut W, player: PlayerSlot) {
    <W as StateAnswers>::answer_interrupt(world, player);
}

/// F39. The deferring default answer the crash names (`func_80099AA8`).
pub fn answer_interrupt_later_hook<W: FlightBounds>(world: &mut W, player: PlayerSlot) {
    <W as FlightStateServices>::answer_interrupt_later(world, player);
}

// ------------------------------------------------------------ Banjo and Kazooie's hooks

/// F30. The family's interrupt answer: 9; 0x18 in the fly state (a boost, accepted); else the
/// default.
#[doc(alias = "func_80801BB4_bsbfly")]
pub fn flight_interrupt<W: FlightBounds>(world: &mut W, player: PlayerSlot) {
    let interrupt = world.player(player).state.interrupt();
    if interrupt == JIGGY_DANCE_REQUEST {
        take_jiggy_dance_request(world, player);
    } else if interrupt == UPDRAFT {
        if world.player(player).state.current() == PlayerStateId::FLY {
            world.player_mut(player).boost.start(6.0);
            world
                .player_mut(player)
                .state
                .set_reply(InterruptReply::ACCEPTED);
        }
    } else {
        <W as StateAnswers>::answer_interrupt(world, player);
    }
}

/// F31. The take-off's enter.
#[doc(alias = "func_80800248_bsbfly")]
pub fn take_off_enter<W: FlightBounds>(world: &mut W, player: PlayerSlot) {
    begin_take_off(world, player, &FlightProfile::BANJO_KAZOOIE);
}

/// F31. The take-off's update.
#[doc(alias = "func_80800320_bsbfly")]
pub fn take_off_update<W: FlightBounds>(world: &mut W, player: PlayerSlot) {
    take_off_step(world, player, &FlightProfile::BANJO_KAZOOIE);
}

/// F32. The fly state's exit.
#[doc(alias = "func_80800454_bsbfly")]
pub fn fly_exit<W: FlightBounds>(world: &mut W, player: PlayerSlot) {
    leave_fly(world, player, &FlightProfile::BANJO_KAZOOIE);
}

/// F32. The fly state's enter.
#[doc(alias = "func_8080050C_bsbfly")]
pub fn fly_enter<W: FlightBounds>(world: &mut W, player: PlayerSlot) {
    begin_fly(world, player, &FlightProfile::BANJO_KAZOOIE);
}

/// F32. The fly state's update.
#[doc(alias = "func_80800624_bsbfly")]
pub fn fly_update<W: FlightBounds>(world: &mut W, player: PlayerSlot) {
    let profile = &FlightProfile::BANJO_KAZOOIE;
    let mut next = PlayerStateId(0);
    world.player_mut(player).flight_pitch_rate();
    steer_flight(world, player);
    world.player_mut(player).pitch_by_stick(300.0, 80.0);
    update_wing_sound(world, player);
    let boost = use_queued_flap(world, player);
    climb_and_fly(world, player, boost, &profile.tuning);
    if world.player(player).first_person.mode() != FirstPersonMode(3)
        && <W as FlightCalls>::wants(world, player, Intent::BeakBuster)
    {
        next = ids::BEAK_BUSTER;
    }
    let delta = <W as AttackServices>::frame_delta(world);
    let memory = memory(world, player);
    memory.countdown = max_f32(memory.countdown - delta, 0.0);
    if beak_bomb_requested(world, player) {
        next = BEAK_BOMB;
    }
    if <W as AttackServices>::in_water(world, player) {
        next = PlayerStateId::SWIM;
    }
    if world.player(player).can_land_from_flight() {
        next = SLOW_WALK;
    }
    let delta = <W as AttackServices>::frame_delta(world);
    world.player_mut(player).boost.update(delta);
    set_state(world, player, next);
}

/// F32. The fly state's interrupt: a call of no effect, then the family's answer.
#[doc(alias = "func_8080042C_bsbfly")]
pub fn fly_interrupt<W: FlightBounds>(world: &mut W, player: PlayerSlot) {
    flight_interrupt(world, player);
}

/// F33. The beak bomb's exit.
#[doc(alias = "func_80801138_bsbfly")]
pub fn beak_bomb_exit<W: FlightBounds>(world: &mut W, player: PlayerSlot) {
    set_dive_phase(
        world,
        player,
        DivePhase::Ending,
        &FlightProfile::BANJO_KAZOOIE,
    );
    leave_flight_session(world, player);
}

/// F33. The beak bomb's enter.
#[doc(alias = "func_80800D50_bsbfly")]
pub fn beak_bomb_enter<W: FlightBounds>(world: &mut W, player: PlayerSlot) {
    enter_flight_session(world, player);
    set_phase(world, player, 0);
    set_dive_phase(
        world,
        player,
        DivePhase::Aiming,
        &FlightProfile::BANJO_KAZOOIE,
    );
}

/// F33. The beak bomb's update.
#[doc(alias = "func_80800F10_bsbfly")]
pub fn beak_bomb_update<W: FlightBounds>(world: &mut W, player: PlayerSlot) {
    beak_bomb_step(world, player, &FlightProfile::BANJO_KAZOOIE);
}

/// F34. The recovery's exit.
#[doc(alias = "func_80801178_bsbfly")]
pub fn recovery_exit<W: FlightBounds>(world: &mut W, player: PlayerSlot) {
    leave_recovery(world, player, &FlightProfile::BANJO_KAZOOIE);
}

/// F34. The recovery's enter.
#[doc(alias = "func_80801208_bsbfly")]
pub fn recovery_enter<W: FlightBounds>(world: &mut W, player: PlayerSlot) {
    begin_recovery(world, player, &FlightProfile::BANJO_KAZOOIE);
}

/// F34. The recovery's update: the landing animation, the hover time (a pending boost and the
/// fly state when it runs out), the beak buster, the floor and the water.
#[doc(alias = "func_80801334_bsbfly")]
pub fn recovery_update<W: FlightBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId(0);
    if let Some(RecoveryPhase::Falling) = RecoveryPhase::of(phase_of(world, player))
        && <W as AttackServices>::about_to_land(world, player, 0x5A)
    {
        let settings = <W as AttackServices>::animation_settings(world);
        world
            .player_mut(player)
            .animation
            .play_once_smooth_from(&settings, 8, 2.0, 0.6667);
        set_phase(world, player, RecoveryPhase::Landing as u32);
    }
    let delta = <W as AttackServices>::frame_delta(world);
    let memory = memory(world, player);
    memory.countdown -= delta;
    if memory.countdown < 0.0 {
        set_boost_pending(&mut world.player_mut(player).scratch, 1);
        next = PlayerStateId::FLY;
    }
    if <W as FlightCalls>::wants(world, player, Intent::BeakBuster) {
        next = BEAK_BUSTER;
    }
    if world.player(player).is_stable() {
        <W as AttackServices>::refresh_footsteps(world, player);
        next = WALK_LANDING;
    }
    if <W as AttackServices>::in_water(world, player) {
        next = PlayerStateId::SWIM;
    }
    set_state(world, player, next);
}

/// F35. The crash's enter.
#[doc(alias = "func_808014E8_bsbfly")]
pub fn crash_enter<W: FlightBounds>(world: &mut W, player: PlayerSlot) {
    begin_crash(world, player, &FlightProfile::BANJO_KAZOOIE);
    finish_crash_enter(world, player);
}

/// F35. The crash's update.
#[doc(alias = "func_808016B4_bsbfly")]
pub fn crash_update<W: FlightBounds>(world: &mut W, player: PlayerSlot) {
    let profile = &FlightProfile::BANJO_KAZOOIE;
    let mut next = PlayerStateId(0);
    world.align_to_floor(player, false);
    match CrashPhase::of(phase_of(world, player)) {
        Some(CrashPhase::Tumbling) => crash_tumble(world, player, profile),
        Some(CrashPhase::GettingUp) => {
            if animation_at(world, player, 0.63) {
                next = WALK_LANDING;
            }
            if world.player(player).animation.controller().is_stopped() {
                next = SLOW_WALK;
            }
            if world.player(player).is_falling_far() {
                next = FALL;
            }
        }
        Some(CrashPhase::Dying) => crash_dying(world, player, profile.crash_second_thud),
        None => {}
    }
    set_state(world, player, next);
}

/// F36. The bonk's enter (`crash_launch`'s mode 0).
#[doc(alias = "func_8080188C_bsbfly")]
pub fn bonk_enter<W: FlightBounds>(world: &mut W, player: PlayerSlot) {
    enter_flight_session(world, player);
    crash_launch(world, player, 0, 0xD3, 1.2);
    <W as AttackServices>::set_expression(world, player, 1);
}

/// F36. The hit's enter (`crash_launch`'s mode 1).
#[doc(alias = "func_8080193C_bsbfly")]
pub fn flight_hit_enter<W: FlightBounds>(world: &mut W, player: PlayerSlot) {
    enter_flight_session(world, player);
    crash_launch(world, player, 1, 0xD3, 1.2);
    <W as AttackServices>::set_expression(world, player, 1);
}

/// F36. The update of the bonk and of the hit (the two are one function).
#[doc(alias = "func_808018D0_bsbfly")]
#[doc(alias = "func_80801980_bsbfly")]
pub fn knocked_update<W: FlightBounds>(world: &mut W, player: PlayerSlot) {
    flight_next_state(world, player, PlayerStateId::FLY, PlayerStateId(2));
}

/// F36. The exit of the bonk and of the hit (the two are one function).
#[doc(alias = "func_808018F4_bsbfly")]
#[doc(alias = "func_808019A4_bsbfly")]
pub fn knocked_exit<W: FlightBounds>(world: &mut W, player: PlayerSlot) {
    <W as AttackServices>::set_expression(world, player, 0);
    leave_flight(world, player);
    leave_flight_session(world, player);
}

/// F37. The bounce's enter: the session, the take-off launch.
#[doc(alias = "func_808019EC_bsbfly")]
pub fn flight_bounce_enter<W: FlightBounds>(world: &mut W, player: PlayerSlot) {
    enter_flight_session(world, player);
    take_off(world, player, 0x10D, 1.0);
}

/// F37. The bounce's update: the landing sets the pending boost.
#[doc(alias = "func_80801A1C_bsbfly")]
pub fn flight_bounce_update<W: FlightBounds>(world: &mut W, player: PlayerSlot) {
    if landing_next_state(world, player, PlayerStateId::FLY, WALK_LANDING) {
        set_boost_pending(&mut world.player_mut(player).scratch, 1);
    }
}

/// F38. The locked flight's enter.
#[doc(alias = "func_80801A80_bsbfly")]
pub fn flight_locked_enter<W: FlightBounds>(world: &mut W, player: PlayerSlot) {
    let profile = &FlightProfile::BANJO_KAZOOIE;
    enter_flight_session(world, player);
    let settings = <W as AttackServices>::animation_settings(world);
    world.player_mut(player).animation.play_loop_smooth(
        &settings,
        profile.fly_animation,
        profile.fly_animation_duration,
    );
    set_modes(world, player, 1, 1, 3, 7);
    <W as AttackServices>::set_expression(world, player, 1);
    world.face_control_lock_target(player);
}

/// F38. The locked flight's update.
#[doc(alias = "func_80801AEC_bsbfly")]
pub fn flight_locked_update<W: FlightBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId(0);
    if animation_at(world, player, 0.1358) {
        world.play_voice_random(player, 0x3FF, 0.6, 0.7, 10000, 12000);
    }
    if !world.control_lock_active(player) {
        next = PlayerStateId::FLY;
    }
    world.face_control_lock_target(player);
    set_state(world, player, next);
}

// ------------------------------------------------------------------------ the getters (F40)

/// The take-off's table (`bsbfly_entrypoint_0`).
#[doc(alias = "bsbfly_entrypoint_0")]
#[must_use]
pub fn take_off_hook<W: FlightBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        take_off_exit::<W>,
        take_off_enter::<W>,
        take_off_update::<W>,
        flight_interrupt::<W>,
    )
}

/// The fly state's table (`bsbfly_entrypoint_1`).
#[doc(alias = "bsbfly_entrypoint_1")]
#[must_use]
pub fn fly_hook<W: FlightBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        fly_exit::<W>,
        fly_enter::<W>,
        fly_update::<W>,
        fly_interrupt::<W>,
    )
}

/// The beak bomb's table (`bsbfly_entrypoint_2`).
#[doc(alias = "bsbfly_entrypoint_2")]
#[must_use]
pub fn beak_bomb_hook<W: FlightBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        beak_bomb_exit::<W>,
        beak_bomb_enter::<W>,
        beak_bomb_update::<W>,
        flight_interrupt::<W>,
    )
}

/// The recovery's table (`bsbfly_entrypoint_3`).
#[doc(alias = "bsbfly_entrypoint_3")]
#[must_use]
pub fn recovery_hook<W: FlightBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        recovery_exit::<W>,
        recovery_enter::<W>,
        recovery_update::<W>,
        flight_interrupt::<W>,
    )
}

/// The crash's table (`bsbfly_entrypoint_4`): its interrupt entry defers (`func_80099AA8`).
#[doc(alias = "bsbfly_entrypoint_4")]
#[must_use]
pub fn crash_hook<W: FlightBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        crash_exit::<W>,
        crash_enter::<W>,
        crash_update::<W>,
        answer_interrupt_later_hook::<W>,
    )
}

/// The bonk's table (`bsbfly_entrypoint_5`).
#[doc(alias = "bsbfly_entrypoint_5")]
#[must_use]
pub fn bonk_hook<W: FlightBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        knocked_exit::<W>,
        bonk_enter::<W>,
        knocked_update::<W>,
        flight_interrupt::<W>,
    )
}

/// The hit's table (`bsbfly_entrypoint_6`).
#[doc(alias = "bsbfly_entrypoint_6")]
#[must_use]
pub fn flight_hit_hook<W: FlightBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        knocked_exit::<W>,
        flight_hit_enter::<W>,
        knocked_update::<W>,
        flight_interrupt::<W>,
    )
}

/// The bounce's table (`bsbfly_entrypoint_7`).
#[doc(alias = "bsbfly_entrypoint_7")]
#[must_use]
pub fn flight_bounce_hook<W: FlightBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        flight_bounce_exit::<W>,
        flight_bounce_enter::<W>,
        flight_bounce_update::<W>,
        answer_interrupt_hook::<W>,
    )
}

/// The locked flight's table (`bsbfly_entrypoint_8`).
#[doc(alias = "bsbfly_entrypoint_8")]
#[must_use]
pub fn flight_locked_hook<W: FlightBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        flight_locked_exit::<W>,
        flight_locked_enter::<W>,
        flight_locked_update::<W>,
        answer_interrupt_hook::<W>,
    )
}

/// The drone flight's table (`bsbfly_entrypoint_9`).
#[doc(alias = "bsbfly_entrypoint_9")]
#[must_use]
pub fn flight_drone_hook<W: FlightBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        flight_drone_exit::<W>,
        flight_drone_enter::<W>,
        flight_drone_update::<W>,
        flight_drone_interrupt::<W>,
    )
}

#[cfg(test)]
pub(crate) mod test_world;
#[cfg(test)]
mod tests;
