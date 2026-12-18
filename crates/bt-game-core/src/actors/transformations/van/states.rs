//! `actors::transformations::van::states` (TU `bs/van.c`, overlay `bsvan`): the states of the van
//! (Witchyworld's transformation, class 13): die, drone, fall, jump, drive, knockback, bounce,
//! rest, idle and the feed of a coin box. The family's session (the memory, the collision size,
//! the shadow, the stick zones, the hit spheres and the van's engine), the step's dust, the
//! exhaust and the feed's coin are here too. The van's swim states (`bs/vanswim.c`) are the
//! next unit's: it calls the session, the interrupt and the update below.
//!
//! The shape is wave 4d's family pattern (INTERFACE §4.1): the hooks are `<state>_<script>`
//! functions over the family's bounds, the state table's getters are `<state>_hook`, and each
//! hook ends in at most one `set_state`.
//!
//! Equivalence decisions:
//! - The states' phase words stay raw in the scratch (G1): a phase is an enum with `of(word)`
//!   (the feed's `FeedPhase` and the setters the oracle reaches are public); a word outside it
//!   runs no arm (the original's `switch` has no `default`).
//! - A float the C passes as its bit pattern through an `int` is the float it stands for (G3).
//! - A call without arguments (`bsvan_entrypoint_1()`, `_babounce_entrypoint_3()`, …) passes the
//!   player still in `$a0` (G4); a hook declared `int` or `s32` without `return` returns nothing
//!   (G5).
//! - The van's fall and jump phases are the detonator's (the same words and the same meaning).
//! - The interrupt hooks the table names (`func_80099AA8`, `_basudie_entrypoint_11`,
//!   `_bsdrone_entrypoint_3`) are the detonator's thin hooks; the van's interrupt takes the
//!   hook it falls back to as a parameter, as the original does.
//! - The services the states call on other owners' code are the narrow traits of the
//!   detonator's family and [`VanServices`]; the coin box is wave 5's: [`CoinBoxWorld`] (no
//!   deferred entry).
//! - The point of the model (the exhaust's and the idle's smoke) is a service ([`VanServices`]):
//!   the point buffer of the model is the appearance's, and the oracle's world has none.
//! - The coin of the feed is spawned by a deferred call ([`spawn_coin_for_box`]); the queue runs
//!   in the frame it was filled, while the van's memory is held (§3 of the plan).
//!
//! Glitch candidates (a panic, one row in DEVIATIONS each): a van state that runs without the
//! family's memory ("van without its memory": the original reads through a null pointer; the
//! deferred coin's is "coin for a van without its memory"). The feed state of a box that sends
//! no coins (0) counts through the whole range of `i32` before it ends, as the original.

use super::coin::{CoinBounds, spawn_coin};
use super::component::{start_van_engine, stop_van_engine, update_van_form};
use crate::actors::framework::markers::MarkerId;
use crate::actors::framework::messages::Message;
use crate::actors::framework::world::{
    BoneOverridesRef, DeferredWorld, EmitterSetting, ParticleScriptRef,
};
use crate::actors::player::abilities::egg_selection::EggOptions;
use crate::actors::player::input::stick::StickZone;
use crate::actors::player::state_machine::StateScratch;
use crate::actors::player::state_machine::drone::DroneRequest;
use crate::actors::player::states::memory::StateMemory;
use crate::actors::player::states::rest::{
    RestBounds, enter_rest, leave_rest, state_after_rest, update_rest,
};
use crate::actors::player::{
    InterruptId, InterruptReply, PlayerAnimUpdateMode, PlayerFlagId, PlayerPhysicsMode, PlayerSlot,
    PlayerStateId, StateClass, StateHook, StateScript, StepTimerId, TurnMode, YawUpdateMode,
};
use crate::actors::transformations::detonator::states::{
    DetonatorBounds, DetonatorStates, FallPhase, JumpPhase, answer_interrupt_later_hook,
    death_interrupt_hook, drone_interrupt_hook,
};
use bt_core::math::angle::{pitch_and_yaw_of_vector, signed_angle_difference, yaw_between_points};
use bt_core::math::float::truncate_to_i32;
use bt_core::math::scalar::{lerp, max_f32, min_f32, remap_clamped};
use bt_core::math::vec3::{self, Vec3};
use bt_input::mapping::ControllerButton;
use bt_render::animation::controller::PlaybackType;
use bt_render::particles::emitter::VelocityCone;
use bt_render::particles::manager::EmitterId;

// ===================================================================== names

impl PlayerStateId {
    /// 4c-3's block for T1's states (P1-04: the first ported unit of the group declares them).
    /// The van's death.
    pub const VAN_DIE: Self = Self(0x112);
    /// The van's drone.
    pub const VAN_DRONE: Self = Self(0x113);
    /// The van's fall.
    pub const VAN_FALL: Self = Self(0x114);
    /// The van's jump.
    pub const VAN_JUMP: Self = Self(0x115);
    /// The van's drive (its walk).
    pub const VAN_DRIVE: Self = Self(0x116);
    /// The van's knockback.
    pub const VAN_KNOCKBACK: Self = Self(0x117);
    /// The van's bounce.
    pub const VAN_BOUNCE: Self = Self(0x118);
    /// The van's rest.
    pub const VAN_REST: Self = Self(0x119);
    /// The van's idle.
    pub const VAN_IDLE: Self = Self(0x11A);
    /// The van's treading water (`bs/vanswim.c`, the next unit's name).
    pub const VAN_TREAD_WATER: Self = Self(0x11B);
    /// The van's swim (`bs/vanswim.c`).
    pub const VAN_SWIM: Self = Self(0x11C);
    /// The van's sinking (`bs/vanswim.c`).
    pub const VAN_SINK: Self = Self(0x11D);
    /// The van's feed of a coin box (it spits its coins in).
    pub const VAN_FEED_COIN_BOX: Self = Self(0x121);
}

impl InterruptId {
    /// A coin box asks the van to pay: its marker comes in the arguments (wave 5's box sends it).
    pub const COIN_BOX: Self = Self(0x46);
}

/// The interrupt codes the van's interrupt leaves unanswered (other owners' codes: the hits, the
/// shot, the bite and the swallowing).
const IGNORED_INTERRUPTS: [InterruptId; 7] = [
    InterruptId::HIT,
    InterruptId::HIT_FROM_POINT,
    InterruptId::HIT_FROM_MARKER,
    InterruptId::HIT_FROM_POINT_UNGUARDED,
    InterruptId::SHOT,
    InterruptId::BITTEN_UNLESS_SHRUGGED,
    InterruptId::SWALLOWED,
];

/// Step timer 2 is cleared by the session (the family's meaning of a shared timer).
const SESSION_TIMER: StepTimerId = StepTimerId(2);
/// Step timer 3 is the interval of the feed's coins.
pub const COIN_INTERVAL: StepTimerId = StepTimerId(3);

/// The sounds of the crash (the death's two voices) and the coin's spit.
const CRASH_SOUND: i32 = 0x417;
const CRASH_VOICE: i32 = 0x428;
const COIN_SPIT_SOUND: i32 = 0x56D;
/// The volume of the crash voices and of the coin's spit.
const CRASH_VOLUME: i32 = 0x4650;
const COIN_SPIT_VOLUME: i32 = 0x55F0;

/// The particle scripts, by symbol (G10): places in the table the world loads.
pub mod scripts {
    use super::ParticleScriptRef;
    /// `D_80801B90_bsvan`: the dust of a step.
    pub const STEP_DUST: ParticleScriptRef = ParticleScriptRef(0);
    /// `D_80801C40_bsvan`: the exhaust.
    pub const EXHAUST: ParticleScriptRef = ParticleScriptRef(1);
    /// `D_80801D0C_bsvan`: the idle's puff.
    pub const IDLE_PUFF: ParticleScriptRef = ParticleScriptRef(2);
}

/// The animations of the states (animation assets by number).
const DIE_ANIMATION: i32 = 0xD7;
const FALL_ANIMATION: i32 = 0xED;
const DRIVE_ANIMATION: i32 = 0xEC;
const IDLE_ANIMATION: i32 = 0xEE;
const KNOCKBACK_ANIMATION: i32 = 0xEF;
const FEED_OPEN_ANIMATION: i32 = 0xF1;
const FEED_CLOSE_ANIMATION: i32 = 0xF2;

/// The buttons the states read: the jump button (`bakey_pressed(player, 8)`) and the horn's
/// button (`bakey_pressed(player, 9)`).
const JUMP_BUTTON: ControllerButton = ControllerButton::A;
const HORN_BUTTON: ControllerButton = ControllerButton::B;

/// The bird's-eye bone of the model's point buffer the exhaust and the idle's puff come from.
const EXHAUST_POINT: i32 = 4;

// ================================================================== services

/// T2 [fixed; 4d T15, named here]. The van's memory (0x14 bytes): held while the player is in a
/// state of the class.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct VanMemory {
    /// +0x00 \[O4, O14\]: the coin box that asked (interrupt 0x46's marker).
    pub coin_box: Option<MarkerId>,
    /// +0x04: where the coins fly to (written by the box, wave 5).
    pub target: Vec3,
    /// +0x10: coins still to pay (from the box; counts down in the feed state).
    pub coins_left: i32,
}

/// The services of other owners' code the van's states and form call (level 4).
pub trait VanServices {
    /// `func_8009DE38`. A sound on the voice source at the plain volume.
    fn play_voice(&mut self, player: PlayerSlot, sound: i32, pitch: f32);
    /// `func_8009DF18`. A sound on the voice source at a volume.
    fn play_voice_with_volume(&mut self, player: PlayerSlot, sound: i32, pitch: f32, volume: i32);
    /// `func_8009D820`. One of two cries on the voice.
    fn play_random_cry(&mut self, player: PlayerSlot, pitch: f32);
    /// `func_801013A8`. A message to the props near a position.
    fn send_message_around(&mut self, position: &Vec3, message: Message, argument: i32) -> i32;
    /// `func_800C368C`. Makes a sound source positional or not.
    fn set_source_positional(&mut self, source: bt_audio::sfx::SourceId, positional: bool);
    /// `func_800C334C`. Sets a source's fixed pan.
    fn set_source_fixed_pan(&mut self, source: bt_audio::sfx::SourceId, pan: i32);
    /// `func_800C31DC`. Sets a source's pitch.
    fn set_source_pitch(&mut self, source: bt_audio::sfx::SourceId, pitch: f32);
    /// `func_800C3BDC`. Plays a source.
    fn play_source(&mut self, source: bt_audio::sfx::SourceId);
    /// `func_80092AD8`. The list of bone overrides of the player's model.
    ///
    /// # Panics
    ///
    /// For a model without a list.
    fn van_bone_overrides(&mut self, player: PlayerSlot) -> BoneOverridesRef;
    /// `func_800E0AF0`. Sets the list's weight.
    fn van_set_bone_weight(&mut self, overrides: BoneOverridesRef, weight: f32);
    /// `func_800E0AFC`. Adds a rotation of a bone.
    fn van_add_bone_rotation(
        &mut self,
        overrides: BoneOverridesRef,
        bone: u8,
        weight: f32,
        rotation: Vec3,
    );
    /// `func_80092C90` (`model_point_by_number`). A point of the model's buffer.
    fn model_point(&mut self, player: PlayerSlot, point: i32) -> Vec3;
    /// `func_800BA77C`. Sets the rotation of a new particle.
    fn set_initial_rotation(&mut self, emitter: EmitterId, x: i16, y: i16, z: i16);
    /// `_basudie_entrypoint_2`. Starts a death with a knock away (speed, vertical velocity,
    /// gravity).
    fn start_death(&mut self, player: PlayerSlot, speed: f32, vertical_velocity: f32, gravity: f32);
    /// `_basudie_entrypoint_5`. A frame of a death.
    fn update_death(&mut self, player: PlayerSlot);
    /// `_basudie_entrypoint_6`. The end of a death state.
    fn leave_death(&mut self, player: PlayerSlot);
    /// `func_800A02DC`. The state the player's flags ask for instead of `state`.
    fn state_from_flags(&mut self, player: PlayerSlot, state: PlayerStateId) -> PlayerStateId;
}

/// Wave 5 (`interactables::coin_box`, R-outside; Q-4dT1-12): what the van asks of a coin box.
pub trait CoinBoxWorld {
    /// `chfaircoinbox_entrypoint_0`: the box's coin count and the coins' target.
    fn coin_box_target(&mut self, coin_box: Option<MarkerId>) -> (i32, Vec3);
    /// `chfaircoinbox_entrypoint_1`: the van has paid.
    fn coin_box_done(&mut self, coin_box: Option<MarkerId>);
}

/// The family's bounds (T5): the detonator's bundle, the van's services, the coin box and the
/// deferred queue.
pub trait VanBounds:
    DetonatorBounds + VanServices + CoinBounds + CoinBoxWorld + DeferredWorld
{
}

impl<W> VanBounds for W where
    W: DetonatorBounds + VanServices + CoinBounds + CoinBoxWorld + DeferredWorld
{
}

// ================================================================ the scratch

/// T2. The phase word (+0x15C).
fn phase(scratch: &StateScratch) -> u32 {
    scratch.words[0]
}

/// +0x16C: the death's speed.
const DEATH_SPEED_SLOT: usize = 0;
/// +0x174: written by the session, read by nothing.
const UNREAD_FLOAT_SLOT: usize = 2;

/// The van's memory of the player.
///
/// # Panics
///
/// "van without its memory": the original reads through a null pointer (glitch candidate).
fn memory<W: VanBounds>(world: &W, player: PlayerSlot) -> &VanMemory {
    match &world.player(player).state_memory {
        Some(StateMemory::Van(memory)) => memory,
        _ => panic!("van without its memory"),
    }
}

/// As [`memory`], to change.
fn memory_mut<W: VanBounds>(world: &mut W, player: PlayerSlot) -> &mut VanMemory {
    match &mut world.player_mut(player).state_memory {
        Some(StateMemory::Van(memory)) => memory,
        _ => panic!("van without its memory"),
    }
}

// =================================================================== phases

/// T4. The death's phases (G1).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum DiePhase {
    Rolling = 0,
    Bounced = 1,
    Landed = 2,
    Sliding = 3,
}

impl DiePhase {
    fn of(word: u32) -> Option<Self> {
        match word {
            0 => Some(Self::Rolling),
            1 => Some(Self::Bounced),
            2 => Some(Self::Landed),
            3 => Some(Self::Sliding),
            _ => None,
        }
    }
}

/// T4. The feed's phases (the first, 1, is the first one the state enters).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FeedPhase {
    Turn = 1,
    Open = 2,
    Pay = 3,
    Close = 4,
    TurnBack = 5,
}

impl FeedPhase {
    /// The phase of a word of the state (`None` beyond the five).
    pub fn of(word: u32) -> Option<Self> {
        match word {
            1 => Some(Self::Turn),
            2 => Some(Self::Open),
            3 => Some(Self::Pay),
            4 => Some(Self::Close),
            5 => Some(Self::TurnBack),
            _ => None,
        }
    }
}

// ============================================================ the table's rows

/// The state table's four hooks of a state, as the getters hand them out.
fn row<W>(
    script: StateScript,
    exit: StateHook<W>,
    enter: StateHook<W>,
    update: StateHook<W>,
    interrupt: StateHook<W>,
) -> Option<StateHook<W>> {
    Some(match script {
        StateScript::Exit => exit,
        StateScript::Enter => enter,
        StateScript::Update => update,
        StateScript::Interrupt => interrupt,
    })
}

// ================================================================== the session

/// Leaves the family (`bsvan_entrypoint_0`, K&R; every exit hook of the family, `bs/vanswim.c`'s
/// too): unless the next state is of the class too, the memory is let go and the shadow, the
/// egg option, the pitch's and roll's targets and rates, the stick's zones, the collision size,
/// the hit spheres and the two floor flags are put back; the engine stops.
#[doc(alias = "bsvan_entrypoint_0")]
pub fn leave_van_session<W: VanBounds>(world: &mut W, player: PlayerSlot) {
    if world
        .player(player)
        .state
        .next_is(&world.players().state_table, StateClass::VAN)
    {
        return;
    }
    let block = world.player_mut(player);
    block.release_state_memory();
    block.model.set_shadow_scale(1.0);
    block.egg_selection.set_option(EggOptions::NO_CYCLE, false);
    block.pitch.set_ideal(0.0);
    block.roll.set_ideal(0.0);
    block.pitch.reset_rate();
    block.roll.reset_rate();
    block.stick.pop_zones();
    block.collision.reset_size();
    block.hit_spheres.restore();
    block.flags.clear(PlayerFlagId::DAMAGE_FLOOR_SAFE);
    block.flags.clear(PlayerFlagId::SLIPPERY_FLOOR_SAFE);
    stop_van_engine(world, player);
}

/// Enters the family (`bsvan_entrypoint_1`, K&R; every enter hook of the family): unless the
/// previous state is of the class too, the memory is held (no coin box), the engine starts and
/// the shadow, the pitch's and roll's rates, the stick's zones, the collision size, the hit
/// spheres, the two floor flags and the egg option are set.
#[doc(alias = "bsvan_entrypoint_1")]
pub fn enter_van_session<W: VanBounds>(world: &mut W, player: PlayerSlot) {
    if world
        .player(player)
        .state
        .previous_is(&world.players().state_table, StateClass::VAN)
    {
        return;
    }
    world
        .player_mut(player)
        .hold_state_memory(StateMemory::Van(VanMemory::default()));
    start_van_engine(world, player);
    let block = world.player_mut(player);
    block.scratch.floats[UNREAD_FLOAT_SLOT] = 1.0;
    block.step_timers.set(SESSION_TIMER, 0.0);
    block.model.set_shadow_scale(2.2999878);
    block.pitch.set_rate(1000.0, 12.0);
    block.roll.set_rate(1000.0, 12.0);
    block.stick.push_zones();
    block.stick.set_zone_max(0, 0.12);
    block.stick.set_zone_max(1, 1.0);
    block.collision.set_size(110.0, 65.0);
    block.collision.set_probe_top(110.0);
    block.hit_spheres.save();
    block.hit_spheres.set_radius(0, 70.0);
    block.hit_spheres.set_radius(1, 78.0);
    block.flags.set(PlayerFlagId::DAMAGE_FLOOR_SAFE);
    block.flags.set(PlayerFlagId::SLIPPERY_FLOOR_SAFE);
    block.egg_selection.set_option(EggOptions::NO_CYCLE, true);
}

/// The family's update (`bsvan_entrypoint_3`, K&R; every update hook of the family but the
/// knockback's and the bounce's): the steering follows the yaw's difference, the wheels turn
/// with the horizontal speed, the engine's pitch follows it too (higher in the air); then the
/// block's frame.
#[doc(alias = "bsvan_entrypoint_3")]
pub fn update_van_session<W: VanBounds>(world: &mut W, player: PlayerSlot) {
    let block = world.player_mut(player);
    let difference = signed_angle_difference(block.yaw.ideal(), block.yaw.get());
    block.van.set_target_steer(difference);
    let speed = block.physics.horizontal_speed();
    let wheel_speed = if speed > 1.0 {
        remap_clamped(speed, 30.0, 900.0, 45.0, 1350.0)
    } else {
        0.0
    };
    block.van.set_wheel_speed(wheel_speed);
    let speed = block.physics.horizontal_speed();
    let mut pitch = if speed > 0.0 {
        remap_clamped(speed, 30.0, 900.0, 0.8, 1.25)
    } else {
        0.8
    };
    if !block.is_stable() {
        pitch = min_f32(1.9, pitch + 0.3);
    }
    block.van.set_engine_pitch(pitch);
    update_van_form(world, player);
}

// ============================================================== shared helpers

/// The stick's push on the target speed (`func_80800000_bsvan`): 0 in the dead zone, else the
/// zone's position over 30 to 900.
#[doc(alias = "func_80800000_bsvan")]
pub fn apply_stick_speed<W: VanBounds>(world: &mut W, player: PlayerSlot) {
    let block = world.player_mut(player);
    let position = block.stick.zone_position();
    if block.stick.zone() == StickZone::Dead {
        block.physics.set_target_speed(0.0);
    } else {
        block.physics.set_target_speed(lerp(position, 30.0, 900.0));
    }
}

/// The state the first person or the jump button asks for on the ground
/// (`func_80800064_bsvan`); the last asked wins.
#[doc(alias = "func_80800064_bsvan")]
pub fn ground_next_state<W: VanBounds>(
    world: &mut W,
    player: PlayerSlot,
    state: PlayerStateId,
) -> PlayerStateId {
    let mut next = state;
    if world.first_person_requested(player) {
        next = world.request_drone(player, DroneRequest::Look);
    }
    if world.button_pressed(player, JUMP_BUTTON) {
        next = PlayerStateId::VAN_JUMP;
    }
    next
}

/// The horn on its button (`func_808000BC_bsvan`; declared `int` without a `return`: nothing).
#[doc(alias = "func_808000BC_bsvan")]
pub fn honk_on_request<W: VanBounds>(world: &mut W, player: PlayerSlot) {
    if world.button_pressed(player, HORN_BUTTON) {
        super::component::honk(world, player);
    }
}

/// The dust of one step (`bsvan_entrypoint_2`; the step callback of 4c-5): a shared emitter runs
/// the dust's script at the player's position.
#[doc(alias = "bsvan_entrypoint_2")]
pub fn spawn_van_step_dust<W: VanBounds>(world: &mut W, player: PlayerSlot) {
    let emitter = world.slot_emitter(8);
    let position = world.player(player).position.get();
    world.run_particle_script(emitter, &position, 1.0, scripts::STEP_DUST);
}

/// The exhaust's puff (`func_8080032C_bsvan`): the script at the model's point, a random
/// rotation (0 to 359) and one particle.
///
/// The float-to-`s16` conversion of the draw cannot stop the game: the draw lies in 0 to 359.
#[doc(alias = "func_8080032C_bsvan")]
pub fn puff_exhaust<W: VanBounds>(world: &mut W, player: PlayerSlot) {
    let point = world.model_point(player, EXHAUST_POINT);
    let emitter = world.slot_emitter(8);
    world.run_particle_script(emitter, &point, 1.0, scripts::EXHAUST);
    let angle = world.random_in(0.0, 359.0);
    world.set_initial_rotation(emitter, 0, 0, truncate_to_i32(angle) as i16);
    world.spawn_particles(emitter, 1);
}

/// Plays an animation once with the smooth transition (`baanim_playForDuration_onceSmooth`).
fn play_once_smooth<W: VanBounds>(
    world: &mut W,
    player: PlayerSlot,
    animation: i32,
    duration: f32,
) {
    let settings = *world.animation_settings();
    world
        .player_mut(player)
        .animation
        .play_once_smooth(&settings, animation, duration);
}

/// Plays an animation as a loop with the smooth transition (`baanim_playForDuration_loopSmooth`).
fn play_loop_smooth<W: VanBounds>(
    world: &mut W,
    player: PlayerSlot,
    animation: i32,
    duration: f32,
) {
    let settings = *world.animation_settings();
    world
        .player_mut(player)
        .animation
        .play_loop_smooth(&settings, animation, duration);
}

/// Starts the animation controller on the jump's and the fall's animation (`anctrl_reset`,
/// `_setIndex`, `_start`, …): `smooth` is whether the transition is kept, `range` the sub-range
/// (or none), `start` the timer's start.
fn start_controller<W: VanBounds>(world: &mut W, player: PlayerSlot, setup: ControllerSetup) {
    let settings = *world.animation_settings();
    let controller = world.player_mut(player).animation.controller_mut();
    controller.reset(&settings);
    if !setup.smooth {
        controller.set_smooth_transition(false);
    }
    controller.set_animation_index(setup.animation as i16);
    if let Some((start, end)) = setup.subrange {
        controller.set_subrange(start, end);
    }
    if let Some(duration) = setup.duration_first {
        controller.set_duration(duration);
    }
    if let Some(start) = setup.start {
        controller.set_start(start);
    }
    if let Some(duration) = setup.duration_last {
        controller.set_duration(duration);
    }
    controller.set_playback_type(setup.playback);
    controller.start();
}

/// What a state sets on the animation controller, in the original's order: the subrange, the
/// duration (before the start), the start, the duration (after the start), the playback.
struct ControllerSetup {
    animation: i32,
    smooth: bool,
    subrange: Option<(f32, f32)>,
    duration_first: Option<f32>,
    start: Option<f32>,
    duration_last: Option<f32>,
    playback: PlaybackType,
}

/// Whether the player's animation has stopped (`anctrl_isStopped` on `baanim_getAnimCtrlPtr`).
fn animation_stopped<W: VanBounds>(world: &W, player: PlayerSlot) -> bool {
    world.player(player).animation.controller().is_stopped()
}

/// The ideal pitch and roll to 0 (`func_8009BF5C(player, 0)`, `baroll_setIdeal(player, 0)`).
fn level_out<W: VanBounds>(world: &mut W, player: PlayerSlot) {
    let block = world.player_mut(player);
    block.pitch.set_ideal(0.0);
    block.roll.set_ideal(0.0);
}

/// The ideal yaw follows the stick when it is pushed (`bastick_distance`).
fn steer_by_stick<W: VanBounds>(world: &mut W, player: PlayerSlot) {
    if world.player(player).stick.distance() != 0.0 {
        let angle = world.stick_angle_in_view(player);
        world.player_mut(player).yaw.set_ideal(angle);
    }
}

// ================================================================== the states

// ---------------------------------------------------------- death (0x112)

/// The death's exit (`func_808004F8_bsvan`).
#[doc(alias = "func_808004F8_bsvan")]
pub fn die_exit<W: VanBounds>(world: &mut W, player: PlayerSlot) {
    world.leave_death(player);
    leave_van_session(world, player);
}

/// The death's enter (`func_80800520_bsvan`): the death with a knock away (speed 250, 420 up,
/// gravity −1200), the animation 0xD7 played once on its first part, the cry; the phase 0.
#[doc(alias = "func_80800520_bsvan")]
pub fn die_enter<W: VanBounds>(world: &mut W, player: PlayerSlot) {
    enter_van_session(world, player);
    world.player_mut(player).scratch.floats[DEATH_SPEED_SLOT] = 250.0;
    world.start_death(player, 250.0, 420.0, -1200.0);
    start_controller(
        world,
        player,
        ControllerSetup {
            animation: DIE_ANIMATION,
            smooth: false,
            subrange: Some((0.0, 0.3966)),
            duration_first: Some(1.7),
            start: None,
            duration_last: None,
            playback: PlaybackType::Once,
        },
    );
    world.play_random_cry(player, 1.8);
    world.player_mut(player).scratch.words[0] = DiePhase::Rolling as u32;
}

/// The two voices of the crash.
fn crash_voices<W: VanBounds>(world: &mut W, player: PlayerSlot) {
    world.play_voice_with_volume(player, CRASH_SOUND, 0.8, CRASH_VOLUME);
    world.play_voice_with_volume(player, CRASH_VOICE, 1.8, CRASH_VOLUME);
}

/// The death's update (`func_808005E4_bsvan`): the target speed is the death's; the phases
/// follow the landings (the first throws the van up again) and the last slows it by 10.
#[doc(alias = "func_808005E4_bsvan")]
pub fn die_update<W: VanBounds>(world: &mut W, player: PlayerSlot) {
    world.update_death(player);
    let speed = world.player(player).scratch.floats[DEATH_SPEED_SLOT];
    world.player_mut(player).physics.set_target_speed(speed);
    match DiePhase::of(phase(&world.player(player).scratch)) {
        Some(DiePhase::Rolling) => {
            if world.player(player).is_stable() {
                world.player_mut(player).animation.set_end(0.7453);
                crash_voices(world, player);
                let block = world.player_mut(player);
                block.physics.set_vertical_velocity(400.0);
                block.scratch.words[0] = DiePhase::Bounced as u32;
            }
        }
        Some(DiePhase::Bounced) => {
            if world.player(player).is_stable() {
                world.player_mut(player).animation.set_end(1.0);
                crash_voices(world, player);
                world.player_mut(player).scratch.words[0] = DiePhase::Landed as u32;
            }
        }
        Some(DiePhase::Landed) => {
            world.player_mut(player).scratch.words[0] = DiePhase::Sliding as u32;
        }
        Some(DiePhase::Sliding) => {
            let scratch = &mut world.player_mut(player).scratch;
            if scratch.floats[DEATH_SPEED_SLOT] > 0.0 {
                scratch.floats[DEATH_SPEED_SLOT] =
                    max_f32(0.0, scratch.floats[DEATH_SPEED_SLOT] - 10.0);
            }
        }
        None => {}
    }
    update_van_session(world, player);
    world.set_state(player, PlayerStateId::NONE);
}

/// The death's row of the state table (`bsvan_entrypoint_4`).
#[doc(alias = "bsvan_entrypoint_4")]
pub fn die_hook<W: VanBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        die_exit,
        die_enter,
        die_update,
        death_interrupt_hook,
    )
}

// ---------------------------------------------------------- drone (0x113)

/// The drone's exit (`func_80800760_bsvan`).
#[doc(alias = "func_80800760_bsvan")]
pub fn drone_exit<W: VanBounds>(world: &mut W, player: PlayerSlot) {
    DetonatorStates::drone_exit(world, player);
    leave_van_session(world, player);
}

/// The drone's enter (`func_80800788_bsvan`).
#[doc(alias = "func_80800788_bsvan")]
pub fn drone_enter<W: VanBounds>(world: &mut W, player: PlayerSlot) {
    enter_van_session(world, player);
    DetonatorStates::drone_enter(world, player);
}

/// The drone's update (`func_808007B0_bsvan`).
#[doc(alias = "func_808007B0_bsvan")]
pub fn drone_update<W: VanBounds>(world: &mut W, player: PlayerSlot) {
    DetonatorStates::drone_update(world, player);
    update_van_session(world, player);
}

/// The drone's row of the state table (`bsvan_entrypoint_5`); the interrupt is the van's with the
/// drone's answer as the fallback.
#[doc(alias = "bsvan_entrypoint_5")]
pub fn drone_hook<W: VanBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        drone_exit,
        drone_enter,
        drone_update,
        van_drone_interrupt,
    )
}

// ----------------------------------------------------------- fall (0x114)

/// The fall's exit (`func_808007EC_bsvan`; declared `s32` without a `return`: nothing).
#[doc(alias = "func_808007EC_bsvan")]
pub fn fall_exit<W: VanBounds>(world: &mut W, player: PlayerSlot) {
    level_out(world, player);
    leave_van_session(world, player);
}

/// The fall's enter (`func_80800824_bsvan`): the animation 0xED stopped at its start, the modes,
/// the phase 0.
#[doc(alias = "func_80800824_bsvan")]
pub fn fall_enter<W: VanBounds>(world: &mut W, player: PlayerSlot) {
    enter_van_session(world, player);
    start_controller(
        world,
        player,
        ControllerSetup {
            animation: FALL_ANIMATION,
            smooth: true,
            subrange: None,
            duration_first: None,
            start: Some(0.359),
            duration_last: Some(0.7),
            playback: PlaybackType::Stopped,
        },
    );
    world.set_modes(
        player,
        PlayerAnimUpdateMode::NORMAL,
        YawUpdateMode(3),
        TurnMode(3),
        PlayerPhysicsMode(6),
    );
    let block = world.player_mut(player);
    block.yaw.set_bounded_speed(300.0, 6.5);
    block.scratch.words[0] = FallPhase::Falling as u32;
}

/// The fall's update (`func_808008D4_bsvan`): the phases wait for the landing and let the
/// animation play out; on the ground the drone's transformation or the idle, in water the sinking
/// state.
#[doc(alias = "func_808008D4_bsvan")]
pub fn fall_update<W: VanBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    world.align_to_floor(player);
    apply_stick_speed(world, player);
    match FallPhase::of(phase(&world.player(player).scratch)) {
        Some(FallPhase::Falling) => {
            if world.about_to_land(player, 0x82) {
                let block = world.player_mut(player);
                block.animation.set_end(0.6939);
                block.scratch.words[0] = FallPhase::Landing as u32;
            }
        }
        Some(FallPhase::Landing) => {
            if world.player(player).is_stable() {
                world.settle_steps(player);
                let block = world.player_mut(player);
                block.physics.set_target_speed(0.0);
                block.animation.set_end_and_duration(1.0, 1.0);
                block.scratch.words[0] = FallPhase::Landed as u32;
            }
        }
        // The original's `case 1` falls into `case 2`, which does nothing.
        Some(FallPhase::Landed) | None => {}
    }
    let block = world.player(player);
    if block.is_stable()
        && (block.stick.zone() > StickZone::Dead
            || (phase(&block.scratch) == FallPhase::Landed as u32
                && animation_stopped(world, player)))
    {
        next = if world.player(player).flags.get(PlayerFlagId::SQUASH_IMMUNE) != 0 {
            world.request_drone(player, DroneRequest::Transform)
        } else {
            PlayerStateId::VAN_IDLE
        };
    }
    if world.player(player).in_water() != 0 {
        next = PlayerStateId::VAN_SINK;
    }
    honk_on_request(world, player);
    update_van_session(world, player);
    world.set_state(player, next);
}

/// The fall's row of the state table (`bsvan_entrypoint_6`).
#[doc(alias = "bsvan_entrypoint_6")]
pub fn fall_hook<W: VanBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(script, fall_exit, fall_enter, fall_update, van_interrupt)
}

// ----------------------------------------------------------- jump (0x115)

/// The jump's enter (`func_80800A5C_bsvan`): the animation 0xED played once from its start, the
/// stick's heading, the speed the stick asks for and a jump of 693.5; the wheels stop turning.
#[doc(alias = "func_80800A5C_bsvan")]
pub fn jump_enter<W: VanBounds>(world: &mut W, player: PlayerSlot) {
    enter_van_session(world, player);
    start_controller(
        world,
        player,
        ControllerSetup {
            animation: FALL_ANIMATION,
            smooth: false,
            subrange: Some((0.0, 0.359)),
            duration_first: Some(1.0),
            start: Some(0.15),
            duration_last: None,
            playback: PlaybackType::Once,
        },
    );
    world.set_modes(
        player,
        PlayerAnimUpdateMode::NORMAL,
        YawUpdateMode(3),
        TurnMode(1),
        PlayerPhysicsMode(6),
    );
    world.player_mut(player).yaw.set_bounded_speed(300.0, 6.5);
    steer_by_stick(world, player);
    let ideal = world.player(player).yaw.ideal();
    world.player_mut(player).physics.set_target_yaw(ideal);
    apply_stick_speed(world, player);
    let block = world.player_mut(player);
    let yaw = block.yaw.ideal();
    let speed = block.physics.target_speed();
    block.physics.set_horizontal_velocity(yaw, speed);
    block.physics.set_vertical_velocity(693.5);
    block.physics.set_gravity(-1200.0);
    world.play_hop_cycle(player, 1.35, 1.45);
    let block = world.player_mut(player);
    block.van.set_wheel_angle(0.0);
    block.scratch.words[0] = JumpPhase::Rising as u32;
}

/// The jump's update (`func_80800BDC_bsvan`): the gravity is let go when the button is; the
/// phases follow the animation to the landing; on the ground the drive or the idle follow and the
/// button jumps again; falling into water sinks.
#[doc(alias = "func_80800BDC_bsvan")]
pub fn jump_update<W: VanBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    puff_exhaust(world, player);
    apply_stick_speed(world, player);
    if world.button_released(player, JUMP_BUTTON)
        && world.player(player).physics.vertical_velocity() > 0.0
    {
        world.reset_gravity(player);
    }
    match JumpPhase::of(phase(&world.player(player).scratch)) {
        Some(JumpPhase::Rising) => {
            if world.about_to_land(player, 0x82) {
                let block = world.player_mut(player);
                block.animation.set_end_and_duration(1.0, 0.7);
                block.scratch.words[0] = JumpPhase::Landing as u32;
            } else if animation_stopped(world, player) {
                let block = world.player_mut(player);
                block.animation.set_end_and_duration(0.69, 3.0);
                block.scratch.words[0] = JumpPhase::Hanging as u32;
            }
        }
        Some(JumpPhase::Hanging) => {
            if world.about_to_land(player, 0x82) {
                let block = world.player_mut(player);
                block.animation.set_end_and_duration(1.0, 1.0);
                block.scratch.words[0] = JumpPhase::Landing as u32;
            }
        }
        Some(JumpPhase::Landing) => {
            world.align_to_floor(player);
            if world.player(player).is_stable() {
                world.settle_steps(player);
                let block = world.player_mut(player);
                block.animation.set_end_and_duration(1.0, 1.0);
                block.scratch.words[0] = JumpPhase::Landed as u32;
            }
        }
        Some(JumpPhase::Landed) => {
            world.player_mut(player).turn_control.set_mode(TurnMode(3));
            world.align_to_floor(player);
            if world.player(player).physics.horizontal_speed() > 0.0 {
                next = PlayerStateId::VAN_DRIVE;
            } else if animation_stopped(world, player) {
                next = PlayerStateId::VAN_IDLE;
            }
            if world.button_pressed(player, JUMP_BUTTON) {
                next = PlayerStateId::VAN_JUMP;
            }
        }
        None => {}
    }
    let block = world.player(player);
    if block.physics.vertical_velocity() < 0.0 && block.in_water() != 0 {
        next = PlayerStateId::VAN_SINK;
    }
    honk_on_request(world, player);
    update_van_session(world, player);
    world.set_state(player, next);
}

/// The jump's exit (`func_80800E0C_bsvan`; `baphysics_reset_gravity()` gets the player in `$a0`).
#[doc(alias = "func_80800E0C_bsvan")]
pub fn jump_exit<W: VanBounds>(world: &mut W, player: PlayerSlot) {
    world.reset_gravity(player);
    level_out(world, player);
    leave_van_session(world, player);
}

/// The jump's row of the state table (`bsvan_entrypoint_7`).
#[doc(alias = "bsvan_entrypoint_7")]
pub fn jump_hook<W: VanBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(script, jump_exit, jump_enter, jump_update, van_interrupt)
}

// ------------------------------------------------------------ interrupts

/// The fallback for the interrupts the van does not handle: the answer of most states
/// (`func_80099B94`).
fn answer_interrupt_hook<W: VanBounds>(world: &mut W, player: PlayerSlot) {
    DetonatorStates::answer_interrupt(world, player);
}

/// The van's interrupt (`func_80800E60_bsvan`, K&R): a coin box (0x46) keeps its marker, asks
/// wave 5's box for the coins and where they go, is accepted and the van goes to the feed;
/// seven codes of other owners are left unanswered; any other goes to `fallback`.
#[doc(alias = "func_80800E60_bsvan")]
fn answer_van_interrupt<W: VanBounds>(world: &mut W, player: PlayerSlot, fallback: StateHook<W>) {
    let interrupt = world.player(player).state.interrupt();
    if interrupt == InterruptId::COIN_BOX {
        let marker = world.player(player).interrupt.marker();
        memory_mut(world, player).coin_box = marker;
        let (coins, target) = world.coin_box_target(marker);
        let memory = memory_mut(world, player);
        memory.coins_left = coins;
        memory.target = target;
        world
            .player_mut(player)
            .state
            .set_reply(InterruptReply::ACCEPTED);
        world.set_state(player, PlayerStateId::VAN_FEED_COIN_BOX);
    } else if !IGNORED_INTERRUPTS.contains(&interrupt) {
        fallback(world, player);
    }
}

/// The interrupt of most of the van's states (`bsvan_entrypoint_8`).
#[doc(alias = "bsvan_entrypoint_8")]
pub fn van_interrupt<W: VanBounds>(world: &mut W, player: PlayerSlot) {
    answer_van_interrupt(world, player, answer_interrupt_hook::<W>);
}

/// The interrupt of the van's drone state (`bsvan_entrypoint_9`).
#[doc(alias = "bsvan_entrypoint_9")]
pub fn van_drone_interrupt<W: VanBounds>(world: &mut W, player: PlayerSlot) {
    answer_van_interrupt(world, player, drone_interrupt_hook::<W>);
}

// ---------------------------------------------------------- drive (0x116)

/// The drive's exit (`func_80800F50_bsvan`; `bsvan_entrypoint_0()` gets the player in `$a0`).
#[doc(alias = "func_80800F50_bsvan")]
pub fn drive_exit<W: VanBounds>(world: &mut W, player: PlayerSlot) {
    leave_van_session(world, player);
}

/// The drive's enter (`func_80800F70_bsvan`): the animation 0xEC looped, its duration scaled by
/// the speed (0.3 to 1.5 over 30 to 900), the pitch's and roll's rates.
#[doc(alias = "func_80800F70_bsvan")]
pub fn drive_enter<W: VanBounds>(world: &mut W, player: PlayerSlot) {
    enter_van_session(world, player);
    play_loop_smooth(world, player, DRIVE_ANIMATION, 1.0);
    world.set_modes(
        player,
        PlayerAnimUpdateMode::SCALE_TO_HORIZONTAL_SPEED,
        YawUpdateMode(3),
        TurnMode(1),
        PlayerPhysicsMode(0xE),
    );
    let block = world.player_mut(player);
    block.animation.set_duration_range(0.3, 1.5);
    block.animation.set_speed_range(30.0, 900.0, 1.0, 0.4);
    block.animation.set_duration_scale(1.0);
    block.yaw.set_bounded_speed(300.0, 6.5);
    block.pitch.set_rate(1000.0, 12.0);
    block.roll.set_rate(1000.0, 12.0);
}

/// The drive's update (`func_80801034_bsvan`): the stick sets the speed; the dead zone stops
/// (the idle), a slide, a fall, the jump and water ask for their states.
#[doc(alias = "func_80801034_bsvan")]
pub fn drive_update<W: VanBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    world.align_to_floor(player);
    apply_stick_speed(world, player);
    puff_exhaust(world, player);
    if world.player(player).stick.zone() == StickZone::Dead {
        next = PlayerStateId::VAN_IDLE;
    }
    if world.player(player).slip_requested() {
        next = world.request_drone(player, DroneRequest::Slide);
    }
    if world.player(player).is_falling_far() {
        next = PlayerStateId::VAN_FALL;
    }
    honk_on_request(world, player);
    if world.button_pressed(player, JUMP_BUTTON) {
        next = PlayerStateId::VAN_JUMP;
    }
    if world.player(player).in_water() != 0 {
        next = PlayerStateId::VAN_TREAD_WATER;
    }
    update_van_session(world, player);
    world.set_state(player, next);
}

/// The drive's row of the state table (`bsvan_entrypoint_10`).
#[doc(alias = "bsvan_entrypoint_10")]
pub fn drive_hook<W: VanBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(script, drive_exit, drive_enter, drive_update, van_interrupt)
}

// ------------------------------------------------------ knockback (0x117)

/// The animation's range end and timer of the knockback and the bounce, the floats the original
/// passes as bit patterns through an `int` (G3).
const KNOCKBACK_RANGE_END: f32 = 0.5128;
const KNOCKBACK_TIMER: f32 = 0.1026;

/// The start of the knockback and of the bounce: the knock of a mode, the animation 0xEF and its
/// timer.
fn start_knock<W: VanBounds>(world: &mut W, player: PlayerSlot, mode: i32) {
    enter_van_session(world, player);
    world.start_knockback(player, mode);
    world.play_knockback_animation(player, KNOCKBACK_ANIMATION, KNOCKBACK_RANGE_END);
    world
        .player_mut(player)
        .animation
        .controller_mut()
        .set_animation_timer(KNOCKBACK_TIMER);
}

/// The knockback's exit (`func_80801118_bsvan`; `_babounce_entrypoint_3()` gets the player in
/// `$a0`).
#[doc(alias = "func_80801118_bsvan")]
pub fn knockback_exit<W: VanBounds>(world: &mut W, player: PlayerSlot) {
    world.end_knockback(player);
    leave_van_session(world, player);
}

/// The knockback's enter (`func_80801140_bsvan`; declared `int` without a `return`: nothing).
#[doc(alias = "func_80801140_bsvan")]
pub fn knockback_enter<W: VanBounds>(world: &mut W, player: PlayerSlot) {
    start_knock(world, player, 1);
}

/// The knockback's update (`func_80801198_bsvan`): the eyes open at the middle of the animation;
/// in the air the stick sets the speed; when it is done, the idle. The session's update does not
/// run (reproduced).
#[doc(alias = "func_80801198_bsvan")]
pub fn knockback_update<W: VanBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    if world.player(player).animation.is_at(0.5) {
        world.open_eyes(player);
    }
    if world.knocked_into_air(player) {
        apply_stick_speed(world, player);
    }
    if world.knockback_done(player) {
        next = PlayerStateId::VAN_IDLE;
    }
    world.set_state(player, next);
}

/// The knockback's row of the state table (`bsvan_entrypoint_11`).
#[doc(alias = "bsvan_entrypoint_11")]
pub fn knockback_hook<W: VanBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        knockback_exit,
        knockback_enter,
        knockback_update,
        answer_interrupt_later_hook,
    )
}

// --------------------------------------------------------- bounce (0x118)

/// The bounce's exit (`func_80801224_bsvan`).
#[doc(alias = "func_80801224_bsvan")]
pub fn bounce_exit<W: VanBounds>(world: &mut W, player: PlayerSlot) {
    world.end_knockback(player);
    leave_van_session(world, player);
}

/// The bounce's enter (`func_8080124C_bsvan`; declared `int` without a `return`: nothing).
#[doc(alias = "func_8080124C_bsvan")]
pub fn bounce_enter<W: VanBounds>(world: &mut W, player: PlayerSlot) {
    start_knock(world, player, 2);
}

/// The bounce's update (`func_808012A4_bsvan`; declared `s32` without a `return`: nothing).
#[doc(alias = "func_808012A4_bsvan")]
pub fn bounce_update<W: VanBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    if world.knocked_into_air(player) {
        apply_stick_speed(world, player);
    }
    if world.knockback_done(player) {
        next = PlayerStateId::VAN_IDLE;
    }
    world.set_state(player, next);
}

/// The bounce's row of the state table (`bsvan_entrypoint_12`).
#[doc(alias = "bsvan_entrypoint_12")]
pub fn bounce_hook<W: VanBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        bounce_exit,
        bounce_enter,
        bounce_update,
        answer_interrupt_later_hook,
    )
}

// ------------------------------------------------------------ rest (0x119)

/// The rest's exit (`func_8080130C_bsvan`).
#[doc(alias = "func_8080130C_bsvan")]
pub fn rest_exit<W: VanBounds + RestBounds>(world: &mut W, player: PlayerSlot) {
    leave_rest(world, player);
    leave_van_session(world, player);
}

/// The rest's enter (`func_80801334_bsvan`).
#[doc(alias = "func_80801334_bsvan")]
pub fn rest_enter<W: VanBounds + RestBounds>(world: &mut W, player: PlayerSlot) {
    enter_van_session(world, player);
    enter_rest(world, player);
}

/// The rest's update (`func_8080135C_bsvan`; declared `s32` without a `return`: nothing).
#[doc(alias = "func_8080135C_bsvan")]
pub fn rest_update<W: VanBounds + RestBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    if update_rest(world, player) {
        next = state_after_rest(world, player);
    }
    update_van_session(world, player);
    DetonatorStates::set_state(world, player, next);
}

/// The rest's row of the state table (`bsvan_entrypoint_13`).
#[doc(alias = "bsvan_entrypoint_13")]
pub fn rest_hook<W: VanBounds + RestBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(script, rest_exit, rest_enter, rest_update, van_interrupt)
}

// ------------------------------------------------------------ idle (0x11A)

/// The idle's exit (`func_808013BC_bsvan`; the session's leave gets the player in `$a0`).
#[doc(alias = "func_808013BC_bsvan")]
pub fn idle_exit<W: VanBounds>(world: &mut W, player: PlayerSlot) {
    leave_van_session(world, player);
    world.stop_blink(player);
}

/// The idle's enter (`func_808013E4_bsvan`; declared `int` without a `return`: nothing): the
/// animation 0xEE looped, standing still, blinking.
#[doc(alias = "func_808013E4_bsvan")]
pub fn idle_enter<W: VanBounds>(world: &mut W, player: PlayerSlot) {
    enter_van_session(world, player);
    play_loop_smooth(world, player, IDLE_ANIMATION, 1.0);
    world.set_modes(
        player,
        PlayerAnimUpdateMode::NORMAL,
        YawUpdateMode(3),
        TurnMode(1),
        PlayerPhysicsMode(2),
    );
    let block = world.player_mut(player);
    block.yaw.set_bounded_speed(300.0, 6.5);
    block.physics.set_target_speed(0.0);
    world.start_idle_blink(player);
}

/// The idle's puff (the body of `func_8080145C_bsvan`'s two marks): a cone of particles from the
/// exhaust's point along the van's way, a random rotation and the script at the point.
///
/// The four float-to-integer conversions (the pitch twice as `s16`, the yaw minus 10 through the
/// `s16` parameter, the yaw plus 10 as `s32`) and the draw's cannot stop the game: the angles lie
/// within ±360.
fn puff_idle<W: VanBounds>(world: &mut W, player: PlayerSlot) {
    let emitter = world.slot_emitter(8);
    let position = world.player(player).position.get();
    let target = world.model_point(player, EXHAUST_POINT);
    let mut direction = Vec3::ZERO;
    vec3::subtract(&mut direction, &target, &position);
    let mut rotation = Vec3::ZERO;
    pitch_and_yaw_of_vector(&direction, &mut rotation);
    rotation.x = -rotation.x - 10.0;
    let pitch = truncate_to_i32(rotation.x) as i16;
    // The yaw's first end goes through an `s16` parameter, its second through an `s32` one: both
    // are stored as halfwords.
    let yaw_from = truncate_to_i32(rotation.y - 10.0);
    let yaw_to = truncate_to_i32(rotation.y + 10.0);
    world.configure_emitter(
        emitter,
        EmitterSetting::VelocityCone(VelocityCone {
            pitch: [pitch, pitch],
            yaw: [yaw_from as i16, yaw_to as i16],
            speed: [150, 200],
        }),
    );
    let angle = world.random_in(0.0, 359.0);
    world.set_initial_rotation(emitter, 0, 0, truncate_to_i32(angle) as i16);
    world.run_particle_script(emitter, &target, 1.0, scripts::IDLE_PUFF);
}

/// The idle's update (`func_8080145C_bsvan`): twice in the animation a puff; the horn; the stick
/// drives, a slide, water and the ground's choices (first person, jump, the flags') win in this
/// order.
#[doc(alias = "func_8080145C_bsvan")]
pub fn idle_update<W: VanBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    world.align_to_floor(player);
    let animation = &world.player(player).animation;
    if animation.is_at(0.0122) || animation.is_at(0.5122) {
        puff_idle(world, player);
    }
    honk_on_request(world, player);
    if world.player(player).stick.zone() > StickZone::Dead {
        next = PlayerStateId::VAN_DRIVE;
    }
    if world.player(player).slip_requested() {
        next = world.request_drone(player, DroneRequest::Slide);
    }
    if world.player(player).in_water() != 0 {
        next = PlayerStateId::VAN_SINK;
    }
    let asked = ground_next_state(world, player, next);
    next = world.state_from_flags(player, asked);
    update_van_session(world, player);
    world.set_state(player, next);
}

/// The idle's row of the state table (`bsvan_entrypoint_14`).
#[doc(alias = "bsvan_entrypoint_14")]
pub fn idle_hook<W: VanBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(script, idle_exit, idle_enter, idle_update, van_interrupt)
}

// ------------------------------------------------- feed a coin box (0x121)

/// Starts a phase of the feed (`func_8080164C_bsvan`, K&R): the phase's own start, then the word
/// is stored (the pay's start reads the old one).
///
/// # Panics
///
/// "van without its memory" (the turns read the box's target from it).
#[doc(alias = "func_8080164C_bsvan")]
pub fn set_feed_phase<W: VanBounds>(world: &mut W, player: PlayerSlot, phase: FeedPhase) {
    let position = world.player(player).position.get();
    match phase {
        FeedPhase::Turn => {
            let target = memory(world, player).target;
            let yaw = yaw_between_points(&position, &target) + 180.0;
            world.player_mut(player).yaw.set_ideal(yaw);
        }
        FeedPhase::Open => play_once_smooth(world, player, FEED_OPEN_ANIMATION, 1.2),
        FeedPhase::Pay => {
            let block = world.player_mut(player);
            let interval = if block.scratch.words[0] == FeedPhase::Open as u32 {
                0.001
            } else {
                0.5
            };
            block.step_timers.set(COIN_INTERVAL, interval);
        }
        FeedPhase::Close => play_once_smooth(world, player, FEED_CLOSE_ANIMATION, 1.3),
        FeedPhase::TurnBack => {
            let target = memory(world, player).target;
            let yaw = yaw_between_points(&position, &target);
            world.player_mut(player).yaw.set_ideal(yaw);
        }
    }
    world.player_mut(player).scratch.words[0] = phase as u32;
}

/// The feed's exit (`func_80801770_bsvan`): the box is told the van has paid.
///
/// # Panics
///
/// "van without its memory".
#[doc(alias = "func_80801770_bsvan")]
pub fn feed_coin_box_exit<W: VanBounds>(world: &mut W, player: PlayerSlot) {
    let coin_box = memory(world, player).coin_box;
    world.coin_box_done(coin_box);
    leave_van_session(world, player);
}

/// The feed's enter (`func_808017A0_bsvan`): the animation 0xEE looped, standing, the first phase
/// (the turn to the box).
#[doc(alias = "func_808017A0_bsvan")]
pub fn feed_coin_box_enter<W: VanBounds>(world: &mut W, player: PlayerSlot) {
    enter_van_session(world, player);
    play_loop_smooth(world, player, IDLE_ANIMATION, 1.0);
    world.set_modes(
        player,
        PlayerAnimUpdateMode::NORMAL,
        YawUpdateMode(3),
        TurnMode(3),
        PlayerPhysicsMode(2),
    );
    let block = world.player_mut(player);
    block.yaw.set_bounded_speed(300.0, 6.5);
    block.scratch.words[0] = 0;
    set_feed_phase(world, player, FeedPhase::Turn);
}

/// Spawns one coin above the van, aimed at the coin box (`bsvan_entrypoint_15`): a deferred call
/// of the feed's pay phase; the first word is the paying player's slot (the original's
/// `func_800F53D0()` gets it in `$a0`).
///
/// # Panics
///
/// "coin for a van without its memory": the player is not in a state of the class (the
/// original reads the target through a null pointer).
#[doc(alias = "bsvan_entrypoint_15")]
pub fn spawn_coin_for_box<W: VanBounds>(world: &mut W, words: &[u32]) {
    let player = PlayerSlot(words[0] as i32);
    let mut position = world.player(player).position.get();
    let mut target = match &world.player(player).state_memory {
        Some(StateMemory::Van(memory)) => memory.target,
        _ => panic!("coin for a van without its memory"),
    };
    position.y += 20.0;
    target.y += 40.0;
    spawn_coin(world, &position, &target, 0.5);
}

/// The feed's update (`func_80801890_bsvan`): turn to the box, open, pay a coin each interval
/// (the coins are spawned by a deferred call), close, turn back; then the rest (a control lock)
/// or the idle.
///
/// A box that sends 0 coins never ends the pay phase: the count wraps through the `i32` range
/// (glitch candidate, as the original).
#[doc(alias = "func_80801890_bsvan")]
pub fn feed_coin_box_update<W: VanBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    world.align_to_floor(player);
    match FeedPhase::of(phase(&world.player(player).scratch)) {
        Some(FeedPhase::Turn) => {
            let block = world.player(player);
            if block.yaw.ideal() == block.yaw.get() {
                set_feed_phase(world, player, FeedPhase::Open);
            }
        }
        Some(FeedPhase::Open) => {
            if world.player(player).animation.is_at(0.08) {
                world.play_voice_with_volume(player, COIN_SPIT_SOUND, 1.0, COIN_SPIT_VOLUME);
            }
            if world.player(player).animation.is_at(0.5049) {
                set_feed_phase(world, player, FeedPhase::Pay);
            }
        }
        Some(FeedPhase::Pay) => {
            let frame_time = world.frame_time().delta();
            if world
                .player_mut(player)
                .step_timers
                .count_down(COIN_INTERVAL, frame_time)
            {
                world
                    .deferred_mut()
                    .push(spawn_coin_for_box::<W>, &[player.0 as u32]);
                let memory = memory_mut(world, player);
                memory.coins_left = memory.coins_left.wrapping_sub(1);
                if memory.coins_left != 0 {
                    set_feed_phase(world, player, FeedPhase::Pay);
                } else {
                    set_feed_phase(world, player, FeedPhase::Close);
                }
            }
        }
        Some(FeedPhase::Close) => {
            if world.player(player).animation.is_stopped() {
                set_feed_phase(world, player, FeedPhase::TurnBack);
            }
        }
        Some(FeedPhase::TurnBack) => {
            let block = world.player(player);
            if block.yaw.ideal() == block.yaw.get() {
                next = if block.is_locked() {
                    PlayerStateId::VAN_REST
                } else {
                    PlayerStateId::VAN_IDLE
                };
            }
        }
        None => {}
    }
    update_van_session(world, player);
    world.set_state(player, next);
}

/// The feed's row of the state table (`bsvan_entrypoint_16`).
#[doc(alias = "bsvan_entrypoint_16")]
pub fn feed_coin_box_hook<W: VanBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        feed_coin_box_exit,
        feed_coin_box_enter,
        feed_coin_box_update,
        van_interrupt,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_phases_know_their_words() {
        for word in 0..4 {
            assert_eq!(DiePhase::of(word).map(|phase| phase as u32), Some(word));
        }
        assert_eq!(DiePhase::of(4), None);
        for word in 1..=5 {
            assert_eq!(FeedPhase::of(word).map(|phase| phase as u32), Some(word));
        }
        assert_eq!(FeedPhase::of(0), None);
        assert_eq!(FeedPhase::of(6), None);
    }

    #[test]
    fn the_ignored_interrupts_are_seven_distinct_codes() {
        let mut codes: Vec<i32> = IGNORED_INTERRUPTS.iter().map(|code| code.0).collect();
        codes.sort_unstable();
        codes.dedup();
        assert_eq!(codes.len(), 7);
        assert!(!codes.contains(&InterruptId::COIN_BOX.0));
    }

    #[test]
    fn the_rows_hand_out_each_script_once() {
        fn exit(_: &mut (), _: PlayerSlot) {}
        fn enter(_: &mut (), _: PlayerSlot) {}
        fn update(_: &mut (), _: PlayerSlot) {}
        fn interrupt(_: &mut (), _: PlayerSlot) {}
        let get = |script| {
            row(script, exit, enter, update, interrupt).map(|hook| hook as *const () as usize)
        };
        assert_eq!(get(StateScript::Exit), Some(exit as *const () as usize));
        assert_eq!(get(StateScript::Enter), Some(enter as *const () as usize));
        assert_eq!(get(StateScript::Update), Some(update as *const () as usize));
        assert_eq!(
            get(StateScript::Interrupt),
            Some(interrupt as *const () as usize)
        );
    }
}
