//! `actors::transformations::detonator::states` (TU `bs/tnt.c`, overlay `bstnt`): the states of
//! the detonator (Grunty Industries' TNT form, transformation 0xF, class 12): idle, hop, jump,
//! fall, self-detonation, detonation at a target, death, drone, knockback, bounce and rest. The
//! family's session (the collision size, the shadow, the stick zones, the egg option and the
//! pulsing tint of the fuse light) and the blast's effects are here too. `bs/tntswim.c` is the
//! swim states' unit; it calls the session, the interrupt and the detonation request below.
//!
//! The shape is wave 4d's family pattern (INTERFACE §4.1): the hooks are `<state>_<script>`
//! functions over the family's bounds, the state table's getters are `<state>_hook` (a `match`
//! over the script), and each hook ends in at most one `set_state`.
//!
//! Equivalence decisions:
//! - The states' phase words stay raw in the scratch (G1): a phase is a private enum with
//!   `of(word)`; a word outside it runs no arm (the original's `switch` has no `default`).
//! - A byte of the scratch is read and written through [`StateScratch::byte`] and
//!   [`StateScratch::set_byte`] (G2); the marker of the target is stored as `index + 1` (0 is none).
//! - A float the C passes as its bit pattern through an `int` is the float it stands for (G3).
//! - A call without arguments (`bstnt_entrypoint_3()`, `func_8009BC34()`, …) passes the player
//!   still in `$a0` (G4); a hook declared `int` without `return` returns nothing (G5).
//! - The empty original `func_80800060_bstnt` and the size function `bapulse_entrypoint_0` are
//!   dropped (G9); the call sites drop the call.
//! - The services the states call on other owners' code are the narrow traits
//!   [`DetonatorStates`], [`DetonatorEffects`] and [`DetonatorWorld`]: the existing traits of
//!   those owners are far wider than the thirty-odd calls made here (the concrete world
//!   implements these by calling the owners' functions; the verification adapter by stubs).
//! - The hit spheres' functions `func_8009E474` and `func_8009E4AC` are [`HitSpheres::restore`]
//!   and [`HitSpheres::save`] (the plan names them `reset` and `restore`).
//!
//! Glitch candidate (a panic, one row in DEVIATIONS): the target of the detonation at a target
//! is none ("detonator target without a marker": an interrupt 0x42 sent without a marker; the
//! original reads and sends through a null pointer).
//!
//! [`HitSpheres::restore`]: crate::actors::player::collision::hit_spheres::HitSpheres::restore
//! [`HitSpheres::save`]: crate::actors::player::collision::hit_spheres::HitSpheres::save

use crate::actors::framework::markers::MarkerId;
use crate::actors::framework::messages::Message;
use crate::actors::framework::world::{EmitterSetting, ParticleScriptRef, SoundScriptRef};
use crate::actors::player::abilities::egg_selection::EggOptions;
use crate::actors::player::appearance::animation::AnimationBounds;
use crate::actors::player::input::stick::StickZone;
use crate::actors::player::state_machine::StateScratch;
use crate::actors::player::state_machine::drone::DroneRequest;
use crate::actors::player::{
    InterruptId, InterruptReply, PlayerAnimUpdateMode, PlayerFlagId, PlayerPhysicsMode, PlayerSlot,
    PlayerStateId, StateClass, StateHook, StateScript, StepTimerId, TurnMode, YawUpdateMode,
};
use bt_audio::sfx::SourceId;
use bt_core::math::angle::yaw_towards_point;
use bt_core::math::float::truncate_to_i32;
use bt_core::math::scalar::{lerp, max_f32, remap_clamped, remap_cosine_eased};
use bt_core::math::trig::normalize_degrees;
use bt_core::math::vec3::{self, Vec3};
use bt_input::mapping::ControllerButton;
use bt_render::animation::controller::PlaybackType;
use bt_render::particles::emitter::VelocityCone;
use bt_render::particles::manager::EmitterId;

// ===================================================================== names

impl PlayerStateId {
    /// 4c-3's block for T1's states (Q-4dT1-3, P1-04: the first ported unit of the group declares
    /// them). The detonator's death.
    pub const DETONATOR_DIE: Self = Self(0x104);
    /// The detonator's drone.
    pub const DETONATOR_DRONE: Self = Self(0x105);
    /// The detonator's fall.
    pub const DETONATOR_FALL: Self = Self(0x106);
    /// The detonator's jump.
    pub const DETONATOR_JUMP: Self = Self(0x107);
    /// The detonator's hop (its walk).
    pub const DETONATOR_HOP: Self = Self(0x108);
    /// The detonator's knockback.
    pub const DETONATOR_KNOCKBACK: Self = Self(0x109);
    /// The detonator's bounce.
    pub const DETONATOR_BOUNCE: Self = Self(0x10A);
    /// The detonator's rest.
    pub const DETONATOR_REST: Self = Self(0x10B);
    /// The detonator's idle.
    pub const DETONATOR_IDLE: Self = Self(0x10C);
    /// The detonation at a target (the target asked by the interrupt 0x42).
    pub const DETONATOR_DETONATE_AT_TARGET: Self = Self(0x10D);
    /// The self-detonation (costs one health, needs two).
    pub const DETONATOR_DETONATE: Self = Self(0x10E);
    /// The detonator's swim state `0x111` (U2's name, `bs/tntswim.c`): in water the states go there.
    pub const DETONATOR_SINK: Self = Self(0x111);
}

impl InterruptId {
    /// A target asks to be detonated: its marker comes in the interrupt's arguments (G8).
    pub const DETONATE_AT_TARGET: Self = Self(0x42);
}

impl PlayerFlagId {
    /// Set while the blast reach is wide (P1-05: the flag's writer names it, 4c-2 declares it;
    /// not on main yet).
    pub const DETONATING: Self = Self(0x32);
}

/// Step timer 2 in this family: the fuse light (a per-family meaning of a shared timer; P1-05).
pub const FUSE_LIGHT: StepTimerId = StepTimerId(2);

/// The sound of the fuse's ignition.
pub const IGNITE_SOUND: i32 = 0x504;
/// The sound of the blast.
pub const BLAST_SOUND: i32 = 0x413;
/// The sound of the death.
pub const DEATH_SOUND: i32 = 0x693;
/// The sound of a hop.
pub const HOP_SOUND: i32 = 0x3F0;
/// The track (a jingle) that says "not enough health" to a detonation.
pub const DENIED_JINGLE: i32 = 0xF;

/// The fuse's hissing (`D_80802230_bstnt`): a place in the table of sound scripts the world loads
/// (O14, G10).
pub const FUSE_SOUND: SoundScriptRef = SoundScriptRef(0);

/// The particle scripts of the blast and the death, by symbol (G10): places in the table the
/// world loads, in the order of the symbols.
pub mod scripts {
    use super::ParticleScriptRef;
    /// `D_8080223C_bstnt`.
    pub const CLOUDS_SMALL: ParticleScriptRef = ParticleScriptRef(0);
    /// `D_80802284_bstnt`.
    pub const CLOUDS_LARGE: ParticleScriptRef = ParticleScriptRef(1);
    /// `D_808022CC_bstnt`.
    pub const RING: ParticleScriptRef = ParticleScriptRef(2);
    /// `D_808022FC_bstnt`.
    pub const FLASH: ParticleScriptRef = ParticleScriptRef(3);
    /// `D_80802328_bstnt`.
    pub const SMOKE_NEAR: ParticleScriptRef = ParticleScriptRef(4);
    /// `D_808023C8_bstnt`.
    pub const SMOKE_FAR: ParticleScriptRef = ParticleScriptRef(5);
    /// `D_80802418_bstnt`.
    pub const DEATH_A: ParticleScriptRef = ParticleScriptRef(6);
    /// `D_8080246C_bstnt`.
    pub const DEATH_B: ParticleScriptRef = ParticleScriptRef(7);
    /// `D_808024B8_bstnt`.
    pub const DEATH_C: ParticleScriptRef = ParticleScriptRef(8);
    /// `D_80802504_bstnt`.
    pub const DEATH_D: ParticleScriptRef = ParticleScriptRef(9);
}

/// The animations of the states (animation assets by number).
const HOP_ANIMATION: i32 = 0xE2;
const DETONATE_AT_ANIMATION: i32 = 0xE3;
const IDLE_ANIMATION: i32 = 0xE5;
const DETONATE_ANIMATION: i32 = 0xE6;
const KNOCKBACK_ANIMATION: i32 = 0xE9;

/// The buttons the states read: the jump button (`bakey_pressed(player, 8)`) and the detonation
/// button (`bakey_pressed(player, 9)`).
const JUMP_BUTTON: ControllerButton = ControllerButton::A;
const DETONATE_BUTTON: ControllerButton = ControllerButton::B;

// ================================================================== services

/// The states of other owners' code the detonator's states call (level 4): the state machine's
/// own services, the drone's, the rest's and the death's states.
pub trait DetonatorStates {
    /// `bakey_pressed`. The button went down since the last frame (and is not locked).
    fn button_pressed(&mut self, player: PlayerSlot, button: ControllerButton) -> bool;
    /// `bakey_released`. The button is up (and is not locked).
    fn button_released(&mut self, player: PlayerSlot, button: ControllerButton) -> bool;
    /// `bs_setState`. The change of state (nothing for `NONE`).
    fn set_state(&mut self, player: PlayerSlot, state: PlayerStateId);
    /// `func_8009FFD8`. The animation's, the yaw's, the turn's and the physics' mode at once.
    fn set_modes(
        &mut self,
        player: PlayerSlot,
        animation: PlayerAnimUpdateMode,
        yaw: YawUpdateMode,
        turn: TurnMode,
        physics: PlayerPhysicsMode,
    );
    /// `func_8009D3A8` (`Player::align_to_floor(false)`).
    fn align_to_floor(&mut self, player: PlayerSlot);
    /// `func_8008DF8C` (`Player::about_to_land`).
    fn about_to_land(&mut self, player: PlayerSlot, max_height: i32) -> bool;
    /// `bainput_should_enter_first_person` (`input::intents::wants` with `Intent::EnterFirstPerson`).
    fn first_person_requested(&mut self, player: PlayerSlot) -> bool;
    /// `_badrone_entrypoint_24`, `_28`: asks the drone for a mode and hands out its state.
    fn request_drone(&mut self, player: PlayerSlot, request: DroneRequest<'_>) -> PlayerStateId;
    /// `func_80099B94`. The answer most states give to an interrupt.
    fn answer_interrupt(&mut self, player: PlayerSlot);
    /// `func_80099AA8`. The interrupt hook of the states that take none now.
    fn answer_interrupt_later(&mut self, player: PlayerSlot);
    /// `_bsdrone_entrypoint_0`.
    fn drone_enter(&mut self, player: PlayerSlot);
    /// `_bsdrone_entrypoint_1`.
    fn drone_update(&mut self, player: PlayerSlot);
    /// `_bsdrone_entrypoint_2`.
    fn drone_exit(&mut self, player: PlayerSlot);
    /// `_bsdrone_entrypoint_3`.
    fn drone_interrupt(&mut self, player: PlayerSlot);
    /// `_bsrest_entrypoint_14`.
    fn leave_rest(&mut self, player: PlayerSlot);
    /// `_bsrest_entrypoint_16`.
    fn enter_rest(&mut self, player: PlayerSlot);
    /// `_bsrest_entrypoint_20`: the rest's step; whether it is over.
    fn update_rest(&mut self, player: PlayerSlot) -> bool;
    /// `_bsrest_entrypoint_13`: the state after the rest.
    fn state_after_rest(&mut self, player: PlayerSlot) -> PlayerStateId;
    /// `_basudie_entrypoint_9`: the death in place starts (with the camera's height).
    fn start_death_in_place(&mut self, player: PlayerSlot, camera_height: f32);
    /// `_basudie_entrypoint_10`.
    fn update_death_in_place(&mut self, player: PlayerSlot);
    /// `_basudie_entrypoint_8`.
    fn leave_death_in_place(&mut self, player: PlayerSlot);
    /// `_basudie_entrypoint_11`.
    fn answer_death_interrupt(&mut self, player: PlayerSlot);
}

/// The sounds, the effects and the view the detonator's states use (level 4).
pub trait DetonatorEffects {
    /// `func_8009DB04`. A sound at the player's position (pitch, volume).
    fn play_sound(&mut self, player: PlayerSlot, sound: i32, pitch: f32, volume: i32);
    /// `func_8009DF94`. A sound without position, with a volume.
    fn play_effect_with_volume(&mut self, player: PlayerSlot, sound: i32, pitch: f32, volume: i32);
    /// `func_8009D7A4`. The cycle of hop sounds, at a pitch between the two.
    fn play_hop_cycle(&mut self, player: PlayerSlot, pitch_min: f32, pitch_max: f32);
    /// `func_800DC178`. A random float between two bounds (the primary generator).
    fn random_in(&mut self, min: f32, max: f32) -> f32;
    /// `func_800951B4` (`EyeBlink::open_eyes`).
    fn open_eyes(&mut self, player: PlayerSlot);
    /// `func_8009514C` (`EyeBlink::close_eyes`).
    fn close_eyes(&mut self, player: PlayerSlot);
    /// `func_8009D9D4`. A step's sound.
    fn play_step_sound(&mut self, player: PlayerSlot, second_list: bool);
    /// `func_8009D454`. Starts a sound source of a script (the source of the same player, if any).
    fn start_source(
        &mut self,
        player: PlayerSlot,
        source: Option<SourceId>,
        script: SoundScriptRef,
    ) -> SourceId;
    /// `func_800C2FDC`. Finishes a sound source.
    fn finish_source(&mut self, source: SourceId);
    /// `_bashake_entrypoint_0`. The view's impact shake.
    fn impact_shake(&mut self, player: PlayerSlot, strength: i32, duration: i32);
    /// `func_800A2EAC`. Settles the steps' effects.
    fn settle_steps(&mut self, player: PlayerSlot);
    /// `func_800A2EEC`. A step effect of a kind.
    fn step(&mut self, player: PlayerSlot, kind: i8);
    /// `func_800A2FCC`. The variant of a step effect.
    fn step_variant(&mut self, player: PlayerSlot, kind: i8);
    /// `func_800909CC`. The idle blink sequence starts.
    fn start_idle_blink(&mut self, player: PlayerSlot);
    /// `func_80090A2C`. The blink sequence stops.
    fn stop_blink(&mut self, player: PlayerSlot);
    /// `func_800FC660`. Starts a track (a jingle).
    fn start_track(&mut self, track: i32);
    /// `func_800CA3F4(func_800A4C48(player), position, distance)`: moves the position `distance`
    /// towards the player's view.
    ///
    /// # Panics
    ///
    /// For a player without a view.
    fn move_towards_view(&mut self, player: PlayerSlot, position: &mut Vec3, distance: f32);
    /// `func_800B5BE4`. The shared emitter of a slot.
    fn slot_emitter(&mut self, slot: u32) -> EmitterId;
    /// `func_800BABB8`. Runs a particle script on an emitter at a position.
    fn run_particle_script(
        &mut self,
        emitter: EmitterId,
        position: &Vec3,
        scale: f32,
        script: ParticleScriptRef,
    );
    /// `func_800BA8F8`, `func_800BA5BC`, `func_800BA994`: one setter of an emitter.
    fn configure_emitter(&mut self, emitter: EmitterId, setting: EmitterSetting);
    /// `func_800BA22C`. Spawns particles.
    fn spawn_particles(&mut self, emitter: EmitterId, count: i32);
    /// `func_800BBCB8`. A new emitter that runs a script `count` times at a position.
    fn create_from_script(
        &mut self,
        position: &Vec3,
        scale: f32,
        count: i32,
        script: ParticleScriptRef,
    );
}

/// The player's own services of other owners (knockback, movement, vitals, input) and the markers
/// the detonation talks to (level 4).
pub trait DetonatorWorld {
    /// `_babounce_entrypoint_4`.
    fn start_knockback(&mut self, player: PlayerSlot, mode: i32);
    /// `_babounce_entrypoint_3`.
    fn end_knockback(&mut self, player: PlayerSlot);
    /// `_babounce_entrypoint_2`.
    fn knocked_into_air(&mut self, player: PlayerSlot) -> bool;
    /// `_babounce_entrypoint_9`.
    fn knockback_done(&mut self, player: PlayerSlot) -> bool;
    /// `_babounce_entrypoint_5`.
    fn play_knockback_animation(&mut self, player: PlayerSlot, animation: i32, range_end: f32);
    /// `baphysics_reset_gravity`.
    fn reset_gravity(&mut self, player: PlayerSlot);
    /// `func_8009BC34`.
    fn reset_fall_limits(&mut self, player: PlayerSlot);
    /// `_bamovegoto_entrypoint_0`. Resets the goto mode's memory.
    fn reset_goto(&mut self, player: PlayerSlot);
    /// `_bamovegoto_entrypoint_12`. Sets the goto mode's destination.
    fn set_goto_destination(&mut self, player: PlayerSlot, destination: &Vec3);
    /// `_bamovegoto_entrypoint_7`. Sets the goto mode's duration.
    fn set_goto_duration(&mut self, player: PlayerSlot, duration: f32);
    /// `_bamovegoto_entrypoint_13`. Starts the goto mode.
    fn start_goto(&mut self, player: PlayerSlot);
    /// `_bamovegoto_entrypoint_4`. Whether the goto mode has arrived.
    fn goto_arrived(&mut self, player: PlayerSlot) -> bool;
    /// `func_800A1718`. The player's health.
    fn health(&mut self, player: PlayerSlot) -> i32;
    /// `func_800A17A8`. Changes the health.
    fn change_health(&mut self, player: PlayerSlot, delta: i32);
    /// `bastick_getAngleRelativeToBanjo`. The stick's angle in the view.
    fn stick_angle_in_view(&mut self, player: PlayerSlot) -> f32;
    /// `func_8010114C`. Sends a message to the actor of a marker.
    fn send_to_marker(&mut self, marker: MarkerId, message: Message, argument: i32) -> i32;
    /// `func_80101038`. The vector register of the last reply.
    fn reply_vector(&mut self) -> Vec3;
    /// `func_8008F880`. Where the actor of a marker is.
    fn marker_position(&mut self, marker: MarkerId) -> Vec3;
}

/// The family's bounds (T7).
pub trait DetonatorBounds:
    AnimationBounds + DetonatorStates + DetonatorEffects + DetonatorWorld
{
}

impl<W> DetonatorBounds for W where
    W: AnimationBounds + DetonatorStates + DetonatorEffects + DetonatorWorld
{
}

// ================================================================ the scratch

/// T2. The phase word (+0x15C).
fn phase(scratch: &StateScratch) -> u32 {
    scratch.words[0]
}

/// T3. The fuse sound's source (+0x160; 0 is none).
fn fuse_source(scratch: &StateScratch) -> Option<SourceId> {
    match scratch.byte(4) {
        0 => None,
        source => Some(SourceId(source)),
    }
}

fn set_fuse_source(scratch: &mut StateScratch, source: Option<SourceId>) {
    scratch.set_byte(4, source.map_or(0, |source| source.0));
}

/// T3. Whether a target is pending (+0x168; the interrupt 0x42 sets it, the session clears it).
fn target_pending(scratch: &StateScratch) -> u8 {
    scratch.byte(12)
}

fn set_target_pending(scratch: &mut StateScratch, value: u8) {
    scratch.set_byte(12, value);
}

/// T3. The frames of the blast reach left (+0x169).
fn reach_frames(scratch: &StateScratch) -> u8 {
    scratch.byte(13)
}

fn set_reach_frames(scratch: &mut StateScratch, value: u8) {
    scratch.set_byte(13, value);
}

/// T3. +0x16A: written by the session, read by nothing.
fn set_unread_byte(scratch: &mut StateScratch, value: u8) {
    scratch.set_byte(14, value);
}

/// T4. The marker that asked to be detonated (+0x164): the marker's index plus one, 0 is none.
fn target(scratch: &StateScratch) -> Option<MarkerId> {
    match scratch.words[2] {
        0 => None,
        word => Some(MarkerId((word - 1) as u8)),
    }
}

fn set_target(scratch: &mut StateScratch, target: Option<MarkerId>) {
    scratch.words[2] = target.map_or(0, |marker| u32::from(marker.0) + 1);
}

/// The detonation's marker, which the states that send to it need.
///
/// # Panics
///
/// "detonator target without a marker": the original sends to and reads from a null marker
/// (glitch candidate: an interrupt 0x42 without a marker).
fn expect_target(scratch: &StateScratch) -> MarkerId {
    target(scratch).expect("detonator target without a marker")
}

/// T5. The spin speed of the self-detonation and the landing speed of the hop: one float.
const SPEED_SLOT: usize = 0;
/// T5. The drawn yaw of the spin.
const DRAWN_YAW_SLOT: usize = 1;

// =================================================================== phases

/// T6. The self-detonation's phases (G1).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DetonatePhase {
    Done = 0,
    Lighting = 1,
    Spinning = 2,
}

impl DetonatePhase {
    pub fn of(word: u32) -> Option<Self> {
        match word {
            0 => Some(Self::Done),
            1 => Some(Self::Lighting),
            2 => Some(Self::Spinning),
            _ => None,
        }
    }
}

/// T6. The detonation at a target's phases.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TargetPhase {
    Approach = 1,
    Detonate = 2,
}

impl TargetPhase {
    pub fn of(word: u32) -> Option<Self> {
        match word {
            1 => Some(Self::Approach),
            2 => Some(Self::Detonate),
            _ => None,
        }
    }
}

/// T6. The fall's phases.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FallPhase {
    Falling = 0,
    Landing = 1,
    Landed = 2,
}

impl FallPhase {
    pub fn of(word: u32) -> Option<Self> {
        match word {
            0 => Some(Self::Falling),
            1 => Some(Self::Landing),
            2 => Some(Self::Landed),
            _ => None,
        }
    }
}

/// T6. The jump's phases.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum JumpPhase {
    Rising = 0,
    Hanging = 1,
    Landing = 2,
    Landed = 3,
}

impl JumpPhase {
    pub fn of(word: u32) -> Option<Self> {
        match word {
            0 => Some(Self::Rising),
            1 => Some(Self::Hanging),
            2 => Some(Self::Landing),
            3 => Some(Self::Landed),
            _ => None,
        }
    }
}

/// T6. The hop's phases.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HopPhase {
    Done = 0,
    Rising = 1,
    Hanging = 2,
    Landing = 3,
    Landed = 4,
}

impl HopPhase {
    pub fn of(word: u32) -> Option<Self> {
        match word {
            0 => Some(Self::Done),
            1 => Some(Self::Rising),
            2 => Some(Self::Hanging),
            3 => Some(Self::Landing),
            4 => Some(Self::Landed),
            _ => None,
        }
    }
}

// ============================================================ the table's rows

/// The state table's four hooks of a state, as the getters hand them out (script 0 exit, 1 enter,
/// 2 update, 3 interrupt).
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

// ================================================================== the pulse

/// The fuse sound's start (`func_80800068_bstnt`): starts the source and keeps its low byte.
#[doc(alias = "func_80800068_bstnt")]
pub fn start_fuse_sound<W: DetonatorBounds>(world: &mut W, player: PlayerSlot) {
    let source = world.start_source(player, None, FUSE_SOUND);
    set_fuse_source(&mut world.player_mut(player).scratch, Some(source));
}

/// The fuse sound's end (`func_80800028_bstnt` and `func_8080009C_bstnt`, duplicates: the C
/// differs only to match the register allocation): finishes the source, if any, and forgets it.
#[doc(alias = "func_80800028_bstnt")]
#[doc(alias = "func_8080009C_bstnt")]
pub fn stop_fuse_sound<W: DetonatorBounds>(world: &mut W, player: PlayerSlot) {
    if let Some(source) = fuse_source(&world.player(player).scratch) {
        world.finish_source(source);
    }
    set_fuse_source(&mut world.player_mut(player).scratch, None);
}

/// The ignition's sound (`func_80800000_bstnt`).
#[doc(alias = "func_80800000_bstnt")]
pub fn play_ignite_sound<W: DetonatorBounds>(world: &mut W, player: PlayerSlot) {
    world.play_effect_with_volume(player, IGNITE_SOUND, 1.0, 0x7FFF);
}

/// Lights the fuse (`func_808000D4_bstnt`): if the fuse light is out, the pulse starts again and
/// the tint turns white; then the light's timer is set to `time`.
#[doc(alias = "func_808000D4_bstnt")]
pub fn light_fuse<W: DetonatorBounds>(world: &mut W, player: PlayerSlot, time: f32) {
    let block = world.player_mut(player);
    if block.step_timers.get(FUSE_LIGHT) == 0.0 {
        block.pulse.restart(0.0, 0.15);
        block.model.set_tint_enabled(1);
        block.model.set_tint(255, 255, 255, 255);
    }
    block.step_timers.set(FUSE_LIGHT, time);
}

// ================================================================== the session

/// Leaves the family (`bstnt_entrypoint_2`, K&R; every exit hook of the family, `bs/tntswim.c`'s
/// too): unless the next state is of the class too, the egg option, the shadow, the pitch's and
/// roll's rates, the stick's zones, the collision size and the tint are put back.
#[doc(alias = "bstnt_entrypoint_2")]
pub fn leave_detonator_session<W: DetonatorBounds>(world: &mut W, player: PlayerSlot) {
    let block = world.player(player);
    if block
        .state
        .next_is(&world.players().state_table, StateClass::DETONATOR)
    {
        return;
    }
    let block = world.player_mut(player);
    block.egg_selection.set_option(EggOptions::NO_CYCLE, false);
    block.model.set_shadow_scale(1.0);
    block.pitch.reset_rate();
    block.roll.reset_rate();
    block.stick.pop_zones();
    block.collision.reset_size();
    block.model.set_tint_enabled(0);
}

/// Enters the family (`bstnt_entrypoint_3`, K&R; every enter hook of the family): unless the
/// previous state is of the class too, the scratch's target and bytes, the fuse light, the shadow,
/// the pitch's and roll's rates, the stick's zones, the collision size and the egg option are set.
#[doc(alias = "bstnt_entrypoint_3")]
pub fn enter_detonator_session<W: DetonatorBounds>(world: &mut W, player: PlayerSlot) {
    let block = world.player(player);
    if block
        .state
        .previous_is(&world.players().state_table, StateClass::DETONATOR)
    {
        return;
    }
    let block = world.player_mut(player);
    set_target(&mut block.scratch, None);
    set_target_pending(&mut block.scratch, 0);
    set_unread_byte(&mut block.scratch, 0);
    block.step_timers.set(FUSE_LIGHT, 0.0);
    block.model.set_shadow_scale(0.8999939);
    block.pitch.set_rate(1000.0, 12.0);
    block.roll.set_rate(1000.0, 12.0);
    block.stick.push_zones();
    block.stick.set_zone_max(0, 0.12);
    block.stick.set_zone_max(1, 1.0);
    block.collision.set_size(85.0, 38.0);
    block.egg_selection.set_option(EggOptions::NO_CYCLE, true);
}

/// The family's update (`bstnt_entrypoint_4`, K&R; every update hook of the family): the fuse
/// light counts down and its tint pulses; the pending target is forgotten.
///
/// # Panics
///
/// For a pulse that makes the tint not a number (a period of 0 with the light on), where the
/// original stops the game at the conversion to an integer.
#[doc(alias = "bstnt_entrypoint_4")]
pub fn update_detonator_session<W: DetonatorBounds>(world: &mut W, player: PlayerSlot) {
    let frame_time = world.frame_time().delta();
    let block = world.player_mut(player);
    if block.step_timers.count_down(FUSE_LIGHT, frame_time) {
        block.model.set_tint_enabled(0);
    } else if block.step_timers.get(FUSE_LIGHT) > 0.0 {
        block.pulse.step(frame_time);
        let fraction = block.pulse.fraction();
        let tint = truncate_to_i32(remap_cosine_eased(fraction, 0.0, 1.0, 0.0, 255.0));
        block.model.set_tint(255, tint, tint, 255);
    }
    set_target_pending(&mut block.scratch, 0);
}

// ============================================================== shared helpers

/// The stick's push on the target speed (`func_80800164_bstnt`): 0 in the dead zone, else the
/// zone's position over 30 to 600.
#[doc(alias = "func_80800164_bstnt")]
pub fn apply_stick_speed<W: DetonatorBounds>(world: &mut W, player: PlayerSlot) {
    let block = world.player_mut(player);
    let position = block.stick.zone_position();
    if block.stick.zone() == StickZone::Dead {
        block.physics.set_target_speed(0.0);
    } else {
        block.physics.set_target_speed(lerp(position, 30.0, 600.0));
    }
}

/// The state the jump button or the detonation asks for in the air (`func_808001C8_bstnt`):
/// the jump, then the detonation (which wins).
#[doc(alias = "func_808001C8_bstnt")]
pub fn air_next_state<W: DetonatorBounds>(
    world: &mut W,
    player: PlayerSlot,
    state: PlayerStateId,
) -> PlayerStateId {
    let mut next = state;
    if world.button_pressed(player, JUMP_BUTTON) {
        next = PlayerStateId::DETONATOR_JUMP;
    }
    if detonation_requested(world, player) {
        next = PlayerStateId::DETONATOR_DETONATE;
    }
    next
}

/// The state the first person, the jump button, the detonation or a pending target asks for on
/// the ground (`func_80800218_bstnt`); the last asked wins.
#[doc(alias = "func_80800218_bstnt")]
pub fn ground_next_state<W: DetonatorBounds>(
    world: &mut W,
    player: PlayerSlot,
    state: PlayerStateId,
) -> PlayerStateId {
    let mut next = state;
    if world.first_person_requested(player) {
        next = world.request_drone(player, DroneRequest::Look);
    }
    if world.button_pressed(player, JUMP_BUTTON) {
        next = PlayerStateId::DETONATOR_JUMP;
    }
    if detonation_requested(world, player) {
        next = PlayerStateId::DETONATOR_DETONATE;
    }
    let block = world.player(player);
    if target_pending(&block.scratch) != 0 && block.is_stable() {
        next = PlayerStateId::DETONATOR_DETONATE_AT_TARGET;
    }
    next
}

/// Whether the detonation is asked for and allowed (`bstnt_entrypoint_8`): the detonation button
/// went down and the health is two or more; with less, the jingle plays and the answer is no.
#[doc(alias = "bstnt_entrypoint_8")]
pub fn detonation_requested<W: DetonatorBounds>(world: &mut W, player: PlayerSlot) -> bool {
    if !world.button_pressed(player, DETONATE_BUTTON) {
        return false;
    }
    if world.health(player) >= 2 {
        return true;
    }
    world.start_track(DENIED_JINGLE);
    false
}

/// The interrupt of the family's states (`bstnt_entrypoint_10`): the interrupt 0x42 keeps its
/// marker as the target, marks it pending and is accepted; any other is answered as a state does.
#[doc(alias = "bstnt_entrypoint_10")]
pub fn detonator_interrupt<W: DetonatorBounds>(world: &mut W, player: PlayerSlot) {
    let block = world.player_mut(player);
    if block.state.interrupt() == InterruptId::DETONATE_AT_TARGET {
        let marker = block.interrupt.marker();
        set_target(&mut block.scratch, marker);
        set_target_pending(&mut block.scratch, 1);
        block.state.set_reply(InterruptReply::ACCEPTED);
        return;
    }
    world.answer_interrupt(player);
}

// ============================================================== the blast

/// Two clouds at a position (`func_808002AC_bstnt`).
#[doc(alias = "func_808002AC_bstnt")]
pub fn spawn_blast_clouds<W: DetonatorBounds>(world: &mut W, position: &Vec3) {
    world.create_from_script(position, 1.0, 8, scripts::CLOUDS_SMALL);
    world.create_from_script(position, 1.0, 0xC, scripts::CLOUDS_LARGE);
}

/// The ring of sparks (`func_8080030C_bstnt`, K&R): a shared emitter runs the ring's script, then
/// eight directions in 45° steps each spawn two sparks, one flat (speed 480), one 45° down (430).
///
/// The twelve float-to-`s16` conversions per direction cannot stop the game: the angles and the
/// lengths are literals.
#[doc(alias = "func_8080030C_bstnt")]
pub fn spawn_blast_ring<W: DetonatorBounds>(world: &mut W, position: &Vec3) {
    let emitter = world.slot_emitter(8);
    world.run_particle_script(emitter, position, 1.0, scripts::RING);
    let lifetime = 0.43;
    world.configure_emitter(emitter, EmitterSetting::LifetimeRange(lifetime, lifetime));
    let frame_rate = 19.0 / lifetime;
    world.configure_emitter(
        emitter,
        EmitterSetting::FrameRateRange(frame_rate, frame_rate),
    );
    for step in 0..8 {
        let angle = (step * 45) as f32;
        for (pitch, speed) in [(0.0, 480.0), (-45.0, 430.0)] {
            let mut offset = Vec3::ZERO;
            vec3::set(&mut offset, pitch, angle, speed);
            let component =
                [offset.x, offset.y, offset.z].map(|value| truncate_to_i32(value) as i16);
            world.configure_emitter(
                emitter,
                EmitterSetting::VelocityCone(VelocityCone {
                    pitch: [component[0]; 2],
                    yaw: [component[1]; 2],
                    speed: [component[2]; 2],
                }),
            );
            world.spawn_particles(emitter, 1);
        }
    }
}

/// The flash (`func_808004F8_bstnt`, K&R): `position` (still in `$a1` of the caller; the C reads
/// no argument but copies it) moved 80 towards the player's view, one script there.
#[doc(alias = "func_808004F8_bstnt")]
pub fn spawn_blast_flash<W: DetonatorBounds>(world: &mut W, player: PlayerSlot, position: &Vec3) {
    let mut flash = *position;
    world.move_towards_view(player, &mut flash, 80.0);
    world.create_from_script(&flash, 1.0, 1, scripts::FLASH);
}

/// The smoke (`func_80800554_bstnt`): the player's position moved 20 towards the view for one
/// script, 45 for the next, both on a shared emitter.
#[doc(alias = "func_80800554_bstnt")]
pub fn spawn_blast_smoke<W: DetonatorBounds>(world: &mut W, player: PlayerSlot) {
    let mut position = world.player(player).position.get();
    world.move_towards_view(player, &mut position, 20.0);
    let emitter = world.slot_emitter(8);
    world.run_particle_script(emitter, &position, 1.0, scripts::SMOKE_NEAR);
    world.move_towards_view(player, &mut position, 45.0);
    world.run_particle_script(emitter, &position, 1.0, scripts::SMOKE_FAR);
}

/// The blast (`func_808005F4_bstnt`; declared `s32` without a `return`: nothing): the shake, the
/// sound, the flash, the ring and the clouds at the player's position.
#[doc(alias = "func_808005F4_bstnt")]
pub fn detonate_effects<W: DetonatorBounds>(world: &mut W, player: PlayerSlot) {
    let position = world.player(player).position.get();
    world.impact_shake(player, 3, 2);
    world.play_sound(player, BLAST_SOUND, 1.0, 0x7FFF);
    spawn_blast_flash(world, player, &position);
    spawn_blast_ring(world, &position);
    spawn_blast_clouds(world, &position);
}

// ========================================================== the blast's reach

/// The blast reach's end for good (`func_80800668_bstnt`): the saved hit spheres come back and
/// the flag goes (declared `int` without a `return`: nothing).
#[doc(alias = "func_80800668_bstnt")]
pub fn restore_blast_reach<W: DetonatorBounds>(world: &mut W, player: PlayerSlot) {
    let block = world.player_mut(player);
    block.hit_spheres.restore();
    block.flags.clear(PlayerFlagId::DETONATING);
}

/// Saves the hit spheres (`func_80800694_bstnt`, called without its argument: the player is
/// still in `$a0`).
#[doc(alias = "func_80800694_bstnt")]
pub fn save_blast_reach<W: DetonatorBounds>(world: &mut W, player: PlayerSlot) {
    world.player_mut(player).hit_spheres.save();
}

/// Widens the blast's reach for `frames` frames (`func_808006B4_bstnt`): the second hit sphere
/// gets a radius of 200 and the flag goes up.
#[doc(alias = "func_808006B4_bstnt")]
pub fn start_blast_reach<W: DetonatorBounds>(world: &mut W, player: PlayerSlot, frames: u8) {
    let block = world.player_mut(player);
    set_reach_frames(&mut block.scratch, frames);
    block.flags.set(PlayerFlagId::DETONATING);
    block.hit_spheres.set_radius(1, 200.0);
}

/// Narrows the blast's reach again (`func_808006EC_bstnt`): the second hit sphere gets a radius
/// of 28 and the flag goes down.
#[doc(alias = "func_808006EC_bstnt")]
pub fn end_blast_reach<W: DetonatorBounds>(world: &mut W, player: PlayerSlot) {
    let block = world.player_mut(player);
    block.hit_spheres.set_radius(1, 28.0);
    block.flags.clear(PlayerFlagId::DETONATING);
}

/// Counts the blast's reach down by a frame (`func_80800720_bstnt`) and narrows it at 0.
#[doc(alias = "func_80800720_bstnt")]
pub fn count_blast_reach<W: DetonatorBounds>(world: &mut W, player: PlayerSlot) {
    let block = world.player_mut(player);
    let left = max_f32((i32::from(reach_frames(&block.scratch)) - 1) as f32, 0.0);
    // The conversion to `u32` cannot stop the game (a byte minus one, not below 0); the byte keeps
    // the low eight bits.
    set_reach_frames(&mut block.scratch, left as u32 as u8);
    if reach_frames(&block.scratch) == 0 {
        end_blast_reach(world, player);
    }
}

// ================================================================== the states

/// Plays an animation once with the smooth transition (`baanim_playForDuration_onceSmooth`).
fn play_once_smooth<W: DetonatorBounds>(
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
fn play_loop_smooth<W: DetonatorBounds>(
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

/// Starts the animation controller on a sub-range of an animation (`anctrl_reset`, `_setIndex`,
/// `_setSubrange`, `_setDuration`, `_setPlaybackType`, `_start`), optionally without the smooth
/// transition.
fn start_hop_animation<W: DetonatorBounds>(
    world: &mut W,
    player: PlayerSlot,
    smooth: bool,
    duration: f32,
) {
    let settings = *world.animation_settings();
    let controller = world.player_mut(player).animation.controller_mut();
    controller.reset(&settings);
    if !smooth {
        controller.set_smooth_transition(false);
    }
    controller.set_animation_index(HOP_ANIMATION as i16);
    controller.set_subrange(0.0, 0.4008);
    controller.set_duration(duration);
    controller.set_playback_type(PlaybackType::Once);
    controller.start();
}

/// Whether the player's animation has stopped (`anctrl_isStopped` on `baanim_getAnimCtrlPtr`).
fn animation_stopped<W: DetonatorBounds>(world: &W, player: PlayerSlot) -> bool {
    world.player(player).animation.controller().is_stopped()
}

/// The idle's ideal pitch and roll (`func_8009BF5C(player, 0)`, `baroll_setIdeal(player, 0)`).
fn level_out<W: DetonatorBounds>(world: &mut W, player: PlayerSlot) {
    let block = world.player_mut(player);
    block.pitch.set_ideal(0.0);
    block.roll.set_ideal(0.0);
}

/// The ideal yaw follows the stick when it is pushed (`bastick_distance`).
fn steer_by_stick<W: DetonatorBounds>(world: &mut W, player: PlayerSlot) {
    if world.player(player).stick.distance() != 0.0 {
        let angle = world.stick_angle_in_view(player);
        world.player_mut(player).yaw.set_ideal(angle);
    }
}

// ---------------------------------------------------------- death (0x104)

/// The death's exit (`func_80801058_bstnt`).
#[doc(alias = "func_80801058_bstnt")]
pub fn die_exit<W: DetonatorBounds>(world: &mut W, player: PlayerSlot) {
    world.leave_death_in_place(player);
    leave_detonator_session(world, player);
}

/// The death's enter (`func_80801080_bstnt`): the death in place, the blast's smoke, flash, ring
/// and clouds, the sound and the death's four clouds.
#[doc(alias = "func_80801080_bstnt")]
pub fn die_enter<W: DetonatorBounds>(world: &mut W, player: PlayerSlot) {
    enter_detonator_session(world, player);
    world.start_death_in_place(player, 50.0);
    spawn_blast_smoke(world, player);
    let position = world.player(player).position.get();
    spawn_blast_flash(world, player, &position);
    spawn_blast_ring(world, &position);
    spawn_blast_clouds(world, &position);
    world.play_sound(player, DEATH_SOUND, 1.0, 0x7FFF);
    world.play_step_sound(player, false);
    world.create_from_script(&position, 1.0, 1, scripts::DEATH_A);
    world.create_from_script(&position, 1.0, 1, scripts::DEATH_B);
    world.create_from_script(&position, 1.0, 1, scripts::DEATH_C);
    world.create_from_script(&position, 1.0, 9, scripts::DEATH_D);
}

/// The death's update (`func_80801190_bstnt`).
#[doc(alias = "func_80801190_bstnt")]
pub fn die_update<W: DetonatorBounds>(world: &mut W, player: PlayerSlot) {
    world.update_death_in_place(player);
    update_detonator_session(world, player);
}

/// The death's table entry for the interrupt (`_basudie_entrypoint_11`).
pub fn death_interrupt_hook<W: DetonatorBounds>(world: &mut W, player: PlayerSlot) {
    world.answer_death_interrupt(player);
}

/// The death's row of the state table (`bstnt_entrypoint_5`).
#[doc(alias = "bstnt_entrypoint_5")]
pub fn die_hook<W: DetonatorBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        die_exit,
        die_enter,
        die_update,
        death_interrupt_hook,
    )
}

// ---------------------------------------------------------- drone (0x105)

/// The drone's enter (`func_808011CC_bstnt`).
#[doc(alias = "func_808011CC_bstnt")]
pub fn drone_enter<W: DetonatorBounds>(world: &mut W, player: PlayerSlot) {
    enter_detonator_session(world, player);
    DetonatorStates::drone_enter(world, player);
}

/// The drone's update (`func_808011F4_bstnt`).
#[doc(alias = "func_808011F4_bstnt")]
pub fn drone_update<W: DetonatorBounds>(world: &mut W, player: PlayerSlot) {
    DetonatorStates::drone_update(world, player);
    update_detonator_session(world, player);
}

/// The drone's exit (`func_8080121C_bstnt`).
#[doc(alias = "func_8080121C_bstnt")]
pub fn drone_exit<W: DetonatorBounds>(world: &mut W, player: PlayerSlot) {
    leave_detonator_session(world, player);
    DetonatorStates::drone_exit(world, player);
}

/// The drone's table entry for the interrupt (`_bsdrone_entrypoint_3`).
pub fn drone_interrupt_hook<W: DetonatorBounds>(world: &mut W, player: PlayerSlot) {
    DetonatorStates::drone_interrupt(world, player);
}

/// The drone's row of the state table (`bstnt_entrypoint_6`).
#[doc(alias = "bstnt_entrypoint_6")]
pub fn drone_hook<W: DetonatorBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        drone_exit,
        drone_enter,
        drone_update,
        drone_interrupt_hook,
    )
}

// ----------------------------------------------------------- fall (0x106)

/// The fall's enter (`func_80801258_bstnt`): the animation 0xE5 stopped at its start, the modes,
/// the phase 0.
#[doc(alias = "func_80801258_bstnt")]
pub fn fall_enter<W: DetonatorBounds>(world: &mut W, player: PlayerSlot) {
    enter_detonator_session(world, player);
    let settings = *world.animation_settings();
    let controller = world.player_mut(player).animation.controller_mut();
    controller.reset(&settings);
    controller.set_animation_index(IDLE_ANIMATION as i16);
    controller.set_start(0.5036);
    controller.set_duration(0.7);
    controller.set_playback_type(PlaybackType::Stopped);
    controller.start();
    world.set_modes(
        player,
        PlayerAnimUpdateMode::NORMAL,
        YawUpdateMode(1),
        TurnMode(3),
        PlayerPhysicsMode(6),
    );
    world.player_mut(player).scratch.words[0] = FallPhase::Falling as u32;
}

/// The fall's update (`func_808012F8_bstnt`): the phases wait for the landing and let the
/// animation play out; in water the sinking state, on the ground the drone or the idle.
#[doc(alias = "func_808012F8_bstnt")]
pub fn fall_update<W: DetonatorBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    world.align_to_floor(player);
    apply_stick_speed(world, player);
    match FallPhase::of(phase(&world.player(player).scratch)) {
        Some(FallPhase::Falling) => {
            if world.about_to_land(player, 0x82) {
                let block = world.player_mut(player);
                block.animation.set_end(0.6538);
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
        Some(FallPhase::Landed) | None => {}
    }
    if world.player(player).in_water() != 0 {
        next = PlayerStateId::DETONATOR_SINK;
    }
    let block = world.player(player);
    if block.is_stable()
        && (block.stick.zone() > StickZone::Dead
            || (phase(&block.scratch) == FallPhase::Landed as u32
                && animation_stopped(world, player)))
    {
        // The flag 0x19 (main's name: `SQUASH_IMMUNE`).
        next = if world.player(player).flags.get(PlayerFlagId::SQUASH_IMMUNE) != 0 {
            world.request_drone(player, DroneRequest::Transform)
        } else {
            PlayerStateId::DETONATOR_IDLE
        };
    }
    update_detonator_session(world, player);
    world.set_state(player, next);
}

/// The fall's exit (`func_80801464_bstnt`).
#[doc(alias = "func_80801464_bstnt")]
pub fn fall_exit<W: DetonatorBounds>(world: &mut W, player: PlayerSlot) {
    level_out(world, player);
    leave_detonator_session(world, player);
}

/// The fall's row of the state table (`bstnt_entrypoint_7`).
#[doc(alias = "bstnt_entrypoint_7")]
pub fn fall_hook<W: DetonatorBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        fall_exit,
        fall_enter,
        fall_update,
        detonator_interrupt,
    )
}

// ----------------------------------------------------------- jump (0x107)

/// The jump's enter (`func_8080150C_bstnt`): the hop's animation played once without the smooth
/// transition, the stick's heading, the speed the stick asks for and a jump of 693.5.
#[doc(alias = "func_8080150C_bstnt")]
pub fn jump_enter<W: DetonatorBounds>(world: &mut W, player: PlayerSlot) {
    enter_detonator_session(world, player);
    start_hop_animation(world, player, false, 1.0);
    world.set_modes(
        player,
        PlayerAnimUpdateMode::NORMAL,
        YawUpdateMode(3),
        TurnMode(1),
        PlayerPhysicsMode(6),
    );
    world.player_mut(player).yaw.set_bounded_speed(1200.0, 10.0);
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
    world.player_mut(player).scratch.words[0] = JumpPhase::Rising as u32;
}

/// The jump's update (`func_8080166C_bstnt`): the gravity is let go when the button is; the phases
/// follow the animation to the landing; falling into water sinks, the detonation and a new jump
/// on the ground can interrupt.
#[doc(alias = "func_8080166C_bstnt")]
pub fn jump_update<W: DetonatorBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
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
                block.animation.set_end_and_duration(0.651, 3.0);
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
            let block = world.player_mut(player);
            let slide = block.physics.horizontal_speed() * 0.25;
            block.physics.set_target_speed(slide);
            block.turn_control.set_mode(TurnMode(3));
            world.align_to_floor(player);
            if animation_stopped(world, player) {
                next = if world.player(player).physics.horizontal_speed() > 0.0 {
                    PlayerStateId::DETONATOR_HOP
                } else {
                    PlayerStateId::DETONATOR_IDLE
                };
            }
        }
        None => {}
    }
    let block = world.player(player);
    if block.physics.vertical_velocity() < 0.0 && block.in_water() != 0 {
        next = PlayerStateId::DETONATOR_SINK;
    }
    if detonation_requested(world, player) {
        next = PlayerStateId::DETONATOR_DETONATE;
    }
    if world.player(player).is_stable() && world.button_pressed(player, JUMP_BUTTON) {
        next = PlayerStateId::DETONATOR_JUMP;
    }
    update_detonator_session(world, player);
    world.set_state(player, next);
}

/// The jump's exit (`func_808018D0_bstnt`; `baphysics_reset_gravity()` gets the player in `$a0`).
#[doc(alias = "func_808018D0_bstnt")]
pub fn jump_exit<W: DetonatorBounds>(world: &mut W, player: PlayerSlot) {
    world.reset_gravity(player);
    level_out(world, player);
    leave_detonator_session(world, player);
}

/// The jump's row of the state table (`bstnt_entrypoint_9`).
#[doc(alias = "bstnt_entrypoint_9")]
pub fn jump_hook<W: DetonatorBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        jump_exit,
        jump_enter,
        jump_update,
        detonator_interrupt,
    )
}

// ------------------------------------------------------------ hop (0x108)

/// Starts a phase of the hop (`func_80801980_bstnt`): the word is stored first, then the phase's
/// own start.
#[doc(alias = "func_80801980_bstnt")]
pub fn set_hop_phase<W: DetonatorBounds>(world: &mut W, player: PlayerSlot, phase: HopPhase) {
    world.player_mut(player).scratch.words[0] = phase as u32;
    match phase {
        HopPhase::Rising => {
            let pitch = world.random_in(0.96, 1.04);
            world.play_sound(player, HOP_SOUND, pitch, 10000);
            world.step(player, 4);
            world.set_modes(
                player,
                PlayerAnimUpdateMode::NORMAL,
                YawUpdateMode(1),
                TurnMode(1),
                PlayerPhysicsMode(2),
            );
            steer_by_stick(world, player);
            let ideal = world.player(player).yaw.ideal();
            world.player_mut(player).physics.set_target_yaw(ideal);
            apply_stick_speed(world, player);
            let block = world.player_mut(player);
            let yaw = block.yaw.ideal();
            let speed = block.physics.target_speed();
            block.physics.set_horizontal_velocity(yaw, speed);
            let duration = remap_clamped(speed, 30.0, 600.0, 0.35, 0.7);
            let jump_velocity = remap_clamped(speed, 30.0, 600.0, 346.75, 693.5);
            start_hop_animation(world, player, true, duration);
            world
                .player_mut(player)
                .physics
                .set_vertical_velocity(jump_velocity);
        }
        HopPhase::Hanging => {
            world
                .player_mut(player)
                .animation
                .set_end_and_duration(0.651, 3.0);
        }
        HopPhase::Landing => {
            world
                .player_mut(player)
                .animation
                .set_end_and_duration(0.93, 0.7);
        }
        HopPhase::Landed => {
            let block = world.player_mut(player);
            let slide = block.physics.horizontal_speed() * 0.25;
            block.scratch.floats[SPEED_SLOT] = slide;
            block.turn_control.set_mode(TurnMode(3));
            block.physics.set_target_speed(slide);
            world.step_variant(player, 0);
            world
                .player_mut(player)
                .animation
                .set_end_and_duration(0.93, 0.7);
        }
        HopPhase::Done => level_out(world, player),
    }
}

/// The hop's enter (`func_80801C0C_bstnt`).
#[doc(alias = "func_80801C0C_bstnt")]
pub fn hop_enter<W: DetonatorBounds>(world: &mut W, player: PlayerSlot) {
    enter_detonator_session(world, player);
    world.player_mut(player).scratch.words[0] = HopPhase::Done as u32;
    set_hop_phase(world, player, HopPhase::Rising);
}

/// The hop's update (`func_80801C3C_bstnt`): in the air the phases follow the animation and the
/// jump and the detonation can interrupt; on the ground a pending target, the stick and the
/// ground's choices do.
#[doc(alias = "func_80801C3C_bstnt")]
pub fn hop_update<W: DetonatorBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    apply_stick_speed(world, player);
    match HopPhase::of(phase(&world.player(player).scratch)) {
        Some(HopPhase::Rising) => {
            if world.about_to_land(player, 0x82) {
                set_hop_phase(world, player, HopPhase::Landing);
            } else if animation_stopped(world, player) {
                set_hop_phase(world, player, HopPhase::Hanging);
            }
            next = air_next_state(world, player, PlayerStateId::NONE);
        }
        Some(HopPhase::Hanging) => {
            if world.about_to_land(player, 0x82) {
                set_hop_phase(world, player, HopPhase::Landing);
            }
            next = air_next_state(world, player, PlayerStateId::NONE);
        }
        Some(HopPhase::Landing) => {
            world.align_to_floor(player);
            if world.player(player).is_stable() {
                set_hop_phase(world, player, HopPhase::Landed);
            }
            next = air_next_state(world, player, PlayerStateId::NONE);
        }
        Some(HopPhase::Landed) => {
            let block = world.player(player);
            if target_pending(&block.scratch) != 0 && block.is_stable() {
                next = PlayerStateId::DETONATOR_DETONATE_AT_TARGET;
            }
            world.align_to_floor(player);
            if animation_stopped(world, player) {
                if world.player(player).physics.target_speed() > 0.0 {
                    set_hop_phase(world, player, HopPhase::Rising);
                } else {
                    next = PlayerStateId::DETONATOR_IDLE;
                }
            } else {
                let block = world.player_mut(player);
                let slide = block.scratch.floats[SPEED_SLOT];
                block.physics.set_target_speed(slide);
            }
            next = ground_next_state(world, player, next);
        }
        Some(HopPhase::Done) | None => {}
    }
    if world.player(player).in_water() != 0 {
        next = PlayerStateId::DETONATOR_SINK;
    }
    update_detonator_session(world, player);
    world.set_state(player, next);
}

/// The hop's exit (`func_80801E20_bstnt`).
#[doc(alias = "func_80801E20_bstnt")]
pub fn hop_exit<W: DetonatorBounds>(world: &mut W, player: PlayerSlot) {
    set_hop_phase(world, player, HopPhase::Done);
    leave_detonator_session(world, player);
}

/// The hop's row of the state table (`bstnt_entrypoint_11`).
#[doc(alias = "bstnt_entrypoint_11")]
pub fn hop_hook<W: DetonatorBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(script, hop_exit, hop_enter, hop_update, detonator_interrupt)
}

// ------------------------------------------------------ knockback (0x109)

/// The knockback's enter (`func_80801E60_bstnt`; declared `s32` without a `return`: nothing).
#[doc(alias = "func_80801E60_bstnt")]
pub fn knockback_enter<W: DetonatorBounds>(world: &mut W, player: PlayerSlot) {
    enter_detonator_session(world, player);
    world.start_knockback(player, 1);
    world.play_knockback_animation(player, KNOCKBACK_ANIMATION, 0.4082);
}

/// The knockback's update (`func_80801EA0_bstnt`): the eyes open at the middle of the animation;
/// in the air the stick steers; when it is done, the idle.
#[doc(alias = "func_80801EA0_bstnt")]
pub fn knockback_update<W: DetonatorBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    let block = world.player_mut(player);
    if block.animation.is_at(0.5) {
        world.open_eyes(player);
    }
    if world.knocked_into_air(player) {
        apply_stick_speed(world, player);
    }
    if world.knockback_done(player) {
        next = PlayerStateId::DETONATOR_IDLE;
    }
    update_detonator_session(world, player);
    world.set_state(player, next);
}

/// The knockback's exit (`func_80801F20_bstnt`).
#[doc(alias = "func_80801F20_bstnt")]
pub fn knockback_exit<W: DetonatorBounds>(world: &mut W, player: PlayerSlot) {
    world.end_knockback(player);
    leave_detonator_session(world, player);
}

/// The knockback's table entry for the interrupt (`func_80099AA8`).
pub fn answer_interrupt_later_hook<W: DetonatorBounds>(world: &mut W, player: PlayerSlot) {
    world.answer_interrupt_later(player);
}

/// The knockback's row of the state table (`bstnt_entrypoint_12`).
#[doc(alias = "bstnt_entrypoint_12")]
pub fn knockback_hook<W: DetonatorBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        knockback_exit,
        knockback_enter,
        knockback_update,
        answer_interrupt_later_hook,
    )
}

// --------------------------------------------------------- bounce (0x10A)

/// The bounce's enter (`func_80801F5C_bstnt`; declared `s32` without a `return`: nothing).
#[doc(alias = "func_80801F5C_bstnt")]
pub fn bounce_enter<W: DetonatorBounds>(world: &mut W, player: PlayerSlot) {
    enter_detonator_session(world, player);
    world.start_knockback(player, 2);
    world.play_knockback_animation(player, KNOCKBACK_ANIMATION, 0.4082);
}

/// The bounce's update (`func_80801F9C_bstnt`).
#[doc(alias = "func_80801F9C_bstnt")]
pub fn bounce_update<W: DetonatorBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    if world.knocked_into_air(player) {
        apply_stick_speed(world, player);
    }
    if world.knockback_done(player) {
        next = PlayerStateId::DETONATOR_IDLE;
    }
    update_detonator_session(world, player);
    world.set_state(player, next);
}

/// The bounce's exit (`func_80802000_bstnt`).
#[doc(alias = "func_80802000_bstnt")]
pub fn bounce_exit<W: DetonatorBounds>(world: &mut W, player: PlayerSlot) {
    world.end_knockback(player);
    leave_detonator_session(world, player);
}

/// The bounce's row of the state table (`bstnt_entrypoint_13`).
#[doc(alias = "bstnt_entrypoint_13")]
pub fn bounce_hook<W: DetonatorBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        bounce_exit,
        bounce_enter,
        bounce_update,
        answer_interrupt_later_hook,
    )
}

// ------------------------------------------------------------ rest (0x10B)

/// The rest's exit (`func_8080203C_bstnt`).
#[doc(alias = "func_8080203C_bstnt")]
pub fn rest_exit<W: DetonatorBounds>(world: &mut W, player: PlayerSlot) {
    world.leave_rest(player);
    leave_detonator_session(world, player);
}

/// The rest's enter (`func_80802064_bstnt`).
#[doc(alias = "func_80802064_bstnt")]
pub fn rest_enter<W: DetonatorBounds>(world: &mut W, player: PlayerSlot) {
    enter_detonator_session(world, player);
    world.enter_rest(player);
}

/// The rest's update (`func_8080208C_bstnt`).
#[doc(alias = "func_8080208C_bstnt")]
pub fn rest_update<W: DetonatorBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    if world.update_rest(player) {
        next = world.state_after_rest(player);
    }
    update_detonator_session(world, player);
    world.set_state(player, next);
}

/// The rest's row of the state table (`bstnt_entrypoint_14`).
#[doc(alias = "bstnt_entrypoint_14")]
pub fn rest_hook<W: DetonatorBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        rest_exit,
        rest_enter,
        rest_update,
        detonator_interrupt,
    )
}

// ------------------------------------------------------------ idle (0x10C)

/// The idle's exit (`func_808020EC_bstnt`).
#[doc(alias = "func_808020EC_bstnt")]
pub fn idle_exit<W: DetonatorBounds>(world: &mut W, player: PlayerSlot) {
    leave_detonator_session(world, player);
    world.stop_blink(player);
}

/// The idle's enter (`func_80802114_bstnt`): the animation 0xE5 looped, standing still, blinking.
#[doc(alias = "func_80802114_bstnt")]
pub fn idle_enter<W: DetonatorBounds>(world: &mut W, player: PlayerSlot) {
    enter_detonator_session(world, player);
    play_loop_smooth(world, player, IDLE_ANIMATION, 6.5);
    world.set_modes(
        player,
        PlayerAnimUpdateMode::NORMAL,
        YawUpdateMode(1),
        TurnMode(1),
        PlayerPhysicsMode(2),
    );
    world.player_mut(player).physics.set_target_speed(0.0);
    world.start_idle_blink(player);
}

/// The idle's update (`func_8080217C_bstnt`): the stick starts the hop, water sinks, the ground's
/// choices (first person, jump, detonation, target) win.
#[doc(alias = "func_8080217C_bstnt")]
pub fn idle_update<W: DetonatorBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    if world.player(player).stick.zone() > StickZone::Dead {
        next = PlayerStateId::DETONATOR_HOP;
    }
    if world.player(player).in_water() != 0 {
        next = PlayerStateId::DETONATOR_SINK;
    }
    next = ground_next_state(world, player, next);
    update_detonator_session(world, player);
    world.set_state(player, next);
}

/// The idle's row of the state table (`bstnt_entrypoint_15`).
#[doc(alias = "bstnt_entrypoint_15")]
pub fn idle_hook<W: DetonatorBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        idle_exit,
        idle_enter,
        idle_update,
        detonator_interrupt,
    )
}

// ------------------------------------------ detonation at a target (0x10D)

/// Starts a phase of the detonation at a target (`func_80800B60_bstnt`): the word is stored first.
///
/// # Panics
///
/// "detonator target without a marker" (see `expect_target`).
#[doc(alias = "func_80800B60_bstnt")]
pub fn set_target_phase<W: DetonatorBounds>(world: &mut W, player: PlayerSlot, phase: TargetPhase) {
    world.player_mut(player).scratch.words[0] = phase as u32;
    match phase {
        TargetPhase::Approach => {
            play_once_smooth(world, player, HOP_ANIMATION, 0.7);
            world.set_modes(
                player,
                PlayerAnimUpdateMode::NORMAL,
                YawUpdateMode(1),
                TurnMode(3),
                PlayerPhysicsMode(0),
            );
            let marker = expect_target(&world.player(player).scratch);
            world.send_to_marker(marker, Message::TARGET_STAND_POINT, 0);
            let stand_point = world.reply_vector();
            let position = world.player(player).position.get();
            let yaw = yaw_towards_point(&position, &stand_point).unwrap_or(0.0);
            let block = world.player_mut(player);
            block.yaw.set_ideal(yaw);
            world.reset_goto(player);
            world.set_goto_destination(player, &stand_point);
            world.set_goto_duration(player, 0.7);
            world.start_goto(player);
        }
        TargetPhase::Detonate => {
            play_once_smooth(world, player, DETONATE_AT_ANIMATION, 3.4);
            world.set_modes(
                player,
                PlayerAnimUpdateMode::NORMAL,
                YawUpdateMode(1),
                TurnMode(3),
                PlayerPhysicsMode(6),
            );
            world.player_mut(player).physics.set_target_speed(0.0);
            let marker = expect_target(&world.player(player).scratch);
            let target_position = world.marker_position(marker);
            let position = world.player(player).position.get();
            // As written: from the target to the player, so the player faces away from it.
            let yaw = yaw_towards_point(&target_position, &position).unwrap_or(0.0);
            world.player_mut(player).yaw.set_ideal(yaw);
        }
    }
}

/// The detonation at a target's exit (`func_80800CB0_bstnt`).
#[doc(alias = "func_80800CB0_bstnt")]
pub fn detonate_at_target_exit<W: DetonatorBounds>(world: &mut W, player: PlayerSlot) {
    stop_fuse_sound(world, player);
    world.open_eyes(player);
}

/// The detonation at a target's enter (`func_80800CD8_bstnt`; the empty `func_80800060_bstnt`
/// is dropped).
#[doc(alias = "func_80800CD8_bstnt")]
pub fn detonate_at_target_enter<W: DetonatorBounds>(world: &mut W, player: PlayerSlot) {
    world.player_mut(player).scratch.words[0] = 0;
    set_target_phase(world, player, TargetPhase::Approach);
}

/// The detonation at a target's update (`func_80800D08_bstnt`): the player walks to the stand
/// point, then plays the detonation; at its marks the fuse's sounds, the eyes and the message to
/// the target (with the player's slot) follow.
///
/// # Panics
///
/// "detonator target without a marker" (see `expect_target`).
#[doc(alias = "func_80800D08_bstnt")]
pub fn detonate_at_target_update<W: DetonatorBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    match TargetPhase::of(phase(&world.player(player).scratch)) {
        Some(TargetPhase::Approach) => {
            if world.goto_arrived(player) {
                set_target_phase(world, player, TargetPhase::Detonate);
            }
        }
        Some(TargetPhase::Detonate) => {
            if world.player(player).animation.is_at(0.1183) {
                start_fuse_sound(world, player);
            }
            if world.player(player).animation.is_at(0.592) {
                play_ignite_sound(world, player);
            }
            if world.player(player).animation.is_at(0.65) {
                world.close_eyes(player);
            }
            if world.player(player).animation.is_at(0.665) {
                let marker = expect_target(&world.player(player).scratch);
                let slot = world.player(player).slot.0;
                world.send_to_marker(marker, Message::TARGET_DETONATE, slot);
                stop_fuse_sound(world, player);
            }
            if world.player(player).animation.is_at(0.85) {
                world.open_eyes(player);
            }
            if world.player(player).animation.is_stopped() {
                next = PlayerStateId::DETONATOR_IDLE;
            }
        }
        None => {}
    }
    update_detonator_session(world, player);
    world.set_state(player, next);
}

/// The detonation at a target's row of the state table (`bstnt_entrypoint_1`).
#[doc(alias = "bstnt_entrypoint_1")]
pub fn detonate_at_target_hook<W: DetonatorBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        detonate_at_target_exit,
        detonate_at_target_enter,
        detonate_at_target_update,
        detonator_interrupt,
    )
}

// ------------------------------------------------- self-detonation (0x10E)

/// Starts a phase of the self-detonation (`func_808007EC_bstnt`): the word is stored first.
///
/// The phase 1 lights the fuse, 2 is the blast (one health lost, the spin starts), 0 ends it.
#[doc(alias = "func_808007EC_bstnt")]
pub fn set_detonate_phase<W: DetonatorBounds>(
    world: &mut W,
    player: PlayerSlot,
    phase: DetonatePhase,
) {
    world.player_mut(player).scratch.words[0] = phase as u32;
    match phase {
        DetonatePhase::Lighting => {
            play_once_smooth(world, player, DETONATE_ANIMATION, 1.5);
            world.set_modes(
                player,
                PlayerAnimUpdateMode::NORMAL,
                YawUpdateMode(1),
                TurnMode(3),
                PlayerPhysicsMode(2),
            );
            world.player_mut(player).physics.set_target_speed(0.0);
            light_fuse(world, player, 10.0);
        }
        DetonatePhase::Spinning => {
            start_blast_reach(world, player, 10);
            detonate_effects(world, player);
            world.change_health(player, -1);
            world.player_mut(player).set_model_facing(3);
            let block = world.player_mut(player);
            block.scratch.floats[SPEED_SLOT] = 800.0;
            let yaw = block.yaw.get();
            block.scratch.floats[DRAWN_YAW_SLOT] = yaw;
            block.model.set_drawn_yaw(yaw);
        }
        DetonatePhase::Done => {
            let block = world.player_mut(player);
            let drawn = block.model.drawn_yaw();
            block.yaw.set_ideal(drawn);
            block.yaw.apply_ideal();
            block.set_model_facing(1);
            light_fuse(world, player, 0.1);
            world.reset_fall_limits(player);
            level_out(world, player);
        }
    }
}

/// The self-detonation's exit (`func_8080092C_bstnt`).
#[doc(alias = "func_8080092C_bstnt")]
pub fn detonate_exit<W: DetonatorBounds>(world: &mut W, player: PlayerSlot) {
    restore_blast_reach(world, player);
    stop_fuse_sound(world, player);
    set_detonate_phase(world, player, DetonatePhase::Done);
}

/// The self-detonation's enter (`func_80800960_bstnt`; the empty `func_80800060_bstnt` is dropped).
#[doc(alias = "func_80800960_bstnt")]
pub fn detonate_enter<W: DetonatorBounds>(world: &mut W, player: PlayerSlot) {
    save_blast_reach(world, player);
    world.player_mut(player).scratch.words[0] = 0;
    set_detonate_phase(world, player, DetonatePhase::Lighting);
}

/// The self-detonation's update (`func_80800998_bstnt`): the fuse is lit, sounds at its marks and
/// goes off at the third; then the player spins, the spin slows down after the animation's 0.78
/// and the idle follows when it stops.
#[doc(alias = "func_80800998_bstnt")]
pub fn detonate_update<W: DetonatorBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    let frame_time = world.frame_time().delta();
    world.align_to_floor(player);
    if world.player(player).in_water() != 0 {
        let block = world.player_mut(player);
        block.physics.set_gravity(-10.0);
        block.physics.set_terminal_velocity(-20.0);
    }
    match DetonatePhase::of(phase(&world.player(player).scratch)) {
        Some(DetonatePhase::Lighting) => {
            if world.player(player).animation.is_at(0.1587) {
                start_fuse_sound(world, player);
            }
            if world.player(player).animation.is_at(0.277) {
                play_ignite_sound(world, player);
            }
            if world.player(player).animation.is_at(0.434) {
                set_detonate_phase(world, player, DetonatePhase::Spinning);
            }
        }
        Some(DetonatePhase::Spinning) => {
            stop_fuse_sound(world, player);
            let block = world.player_mut(player);
            let drawn = normalize_degrees(
                block.scratch.floats[DRAWN_YAW_SLOT]
                    + block.scratch.floats[SPEED_SLOT] * frame_time,
            );
            block.scratch.floats[DRAWN_YAW_SLOT] = drawn;
            block.model.set_drawn_yaw(drawn);
            if block.animation.timer() > 0.78 {
                let slowed = max_f32(0.0, block.scratch.floats[SPEED_SLOT] - 750.0 * frame_time);
                block.scratch.floats[SPEED_SLOT] = slowed;
            }
            if block.animation.is_at(0.5) {
                spawn_blast_smoke(world, player);
            }
            if world.player(player).scratch.floats[SPEED_SLOT] == 0.0 {
                next = PlayerStateId::DETONATOR_IDLE;
            }
        }
        Some(DetonatePhase::Done) | None => {}
    }
    count_blast_reach(world, player);
    update_detonator_session(world, player);
    world.set_state(player, next);
}

/// The self-detonation's row of the state table (`bstnt_entrypoint_0`).
#[doc(alias = "bstnt_entrypoint_0")]
pub fn detonate_hook<W: DetonatorBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        detonate_exit,
        detonate_enter,
        detonate_update,
        detonator_interrupt,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bytes_of_the_scratch_keep_their_places() {
        let mut scratch = StateScratch::default();
        set_fuse_source(&mut scratch, Some(SourceId(7)));
        set_target_pending(&mut scratch, 1);
        set_reach_frames(&mut scratch, 9);
        set_unread_byte(&mut scratch, 3);
        assert_eq!(scratch.words[1], 0x0700_0000);
        assert_eq!(scratch.words[3], 0x0109_0300);
        assert_eq!(fuse_source(&scratch), Some(SourceId(7)));
        assert_eq!(target_pending(&scratch), 1);
        assert_eq!(reach_frames(&scratch), 9);
        set_fuse_source(&mut scratch, None);
        assert_eq!(fuse_source(&scratch), None);
    }

    #[test]
    fn the_target_is_the_marker_index_plus_one() {
        let mut scratch = StateScratch::default();
        assert_eq!(target(&scratch), None);
        set_target(&mut scratch, Some(MarkerId(0)));
        assert_eq!(scratch.words[2], 1);
        assert_eq!(expect_target(&scratch), MarkerId(0));
        set_target(&mut scratch, None);
        assert_eq!(scratch.words[2], 0);
    }

    #[test]
    #[should_panic(expected = "detonator target without a marker")]
    fn a_detonation_without_a_marker_stops() {
        expect_target(&StateScratch::default());
    }

    #[test]
    fn a_phase_word_outside_the_enum_runs_no_arm() {
        assert_eq!(HopPhase::of(4), Some(HopPhase::Landed));
        assert_eq!(HopPhase::of(5), None);
        assert_eq!(HopPhase::of(u32::MAX), None);
    }
}
