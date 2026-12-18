//! `actors::player::states::die` (TUs `ba/sudie.c` and `bs/die.c`, overlays `basudie` and
//! `bsdie`): the death helpers that about twenty families call, and the pair's three deaths:
//! knocked away (0x41), landing (0x102) and falling (0x103). Choke-die and crash-out are the
//! sibling modules [`super::choke_die`] and [`super::crash_out`]; they call the helpers here
//! directly (one family).
//!
//! Equivalence decisions:
//! - The helpers are free functions over `W: DieBounds`; the world's methods of the player's
//!   states (`PlayerStatesWorld::trigger_death` and its siblings) stay as they are and forward to
//!   them.
//! - What the original asks of other owners' code beyond [`AttackServices`] is the methods of
//!   [`DieServices`], one per original callee; the doc of each names it. The player's own blocks
//!   (the step timers, the physics, the yaw, the pitch, the roll, the animation, the scratch
//!   words and the control mask) are used directly.
//! - The phase of the three deaths is scratch word 0 and the speed scratch float 0
//!   ([`PlayerDeathPhase`]); the original's `switch` has no default, so any other phase does nothing
//!   (variant 1 falls from SLIDING into the same `break` as LYING).
//! - The landing death and the falling death are near copies; both call
//!   `update_landing_death` with the literals that tell them apart (`LandingDeath`), the
//!   knocked death's update stays apart (its tests and effects differ).
//! - The tables `D_80800960_bsdie`, `D_80800970_bsdie` and `D_80800980_bsdie` are getters
//!   ([`die_knocked_hook`], [`die_landing_hook`], [`die_falling_hook`]); their interrupt entry is
//!   the loader stub of `basudie_entrypoint_11`, here [`answer_death_interrupt`].
//! - `basudie_entrypoint_5` and `_10` return `int` without a `return` in the original; no
//!   caller reads the result, so the Rust functions return nothing.

use super::beak_barge::AttackServices;
use super::kazooie::hook_of;
use crate::actors::player::input::RumbleRequest;
use crate::actors::player::{
    ControlMask, PlayerAnimUpdateMode, PlayerPhysicsMode, PlayerSlot, PlayerStateId, PlayersState,
    StateHook, StateScratch, StateScript, StepTimerId, TurnMode, YawUpdateMode,
};
use bt_core::math::angle::yaw_towards_point;
use bt_core::math::scalar::max_f32;
use bt_core::math::trig::normalize_degrees;
use bt_core::math::vec3::Vec3;
use bt_render::animation::controller::PlaybackType;

/// What the death helpers and the three deaths ask of other owners' code beside
/// [`AttackServices`] (one method per original callee; the verification adapter answers each by a
/// stub at the callee's address).
pub trait DieServices {
    /// `func_80091EF0`. Lets the death run: the player's death is signalled.
    fn signal_death(&mut self, player: PlayerSlot);
    /// `func_800F8B64`. Whether the party's death byte is set.
    fn party_death_announced(&mut self) -> bool;
    /// `func_80101238`. A message to the actors with the sender's slot.
    fn broadcast_message(&mut self, message: i32, slot: PlayerSlot);
    /// `func_800F90F8`. Sets the party's death byte.
    fn set_party_death_byte(&mut self, value: u8);
    /// `func_800C0658`. Ends the dialog that runs.
    fn end_dialog(&mut self);
    /// `func_800A32C4`. Where the last hit came from.
    fn hit_origin(&mut self, player: PlayerSlot) -> Vec3;
    /// `func_8008E944`. Switches the collision of the player's marker off.
    fn disable_marker_collision(&mut self, player: PlayerSlot);
    /// `func_8008E95C`. Switches the collision of the player's marker on.
    fn enable_marker_collision(&mut self, player: PlayerSlot);
    /// `func_8009514C`. Closes the eyes.
    fn close_eyes(&mut self, player: PlayerSlot);
    /// `func_800951B4`. Opens the eyes.
    fn open_eyes(&mut self, player: PlayerSlot);
    /// `func_800A4DFC`. The camera mode of the player's state.
    fn set_state_camera(&mut self, player: PlayerSlot, mode: i32);
    /// `func_800A4E30`. The forced camera released.
    fn clear_forced_camera(&mut self, player: PlayerSlot);
    /// `func_800A4C68` and `func_800C52F4`. The letterbox starts to open (2).
    fn open_letterbox(&mut self, player: PlayerSlot);
    /// `func_800A4C68` and `func_800C53EC`. The letterbox starts to close (2).
    fn close_letterbox(&mut self, player: PlayerSlot);
    /// `func_800A4CA8` and `_ncbadie_entrypoint_3`. The death camera's height.
    fn set_death_camera_height(&mut self, player: PlayerSlot, height: f32);
    /// `func_800A0180`. The music of a death.
    fn play_death_music(&mut self, player: PlayerSlot);
    /// `_bashake_entrypoint_0`. A shake of the camera by an impact.
    fn impact_shake(&mut self, player: PlayerSlot, strength: i32, duration: i32);
    /// `func_8009D3A8`. The ideal pitch and roll from the floor's slope.
    fn align_to_floor(&mut self, player: PlayerSlot, reversed: bool);
    /// `func_800964DC`. The height of the water's surface above the player.
    fn water_height(&mut self, player: PlayerSlot) -> f32;
    /// `func_80096364`. The height of the floor below the player.
    fn floor_height(&mut self, player: PlayerSlot) -> f32;
    /// `func_80096544`. Whether water was found.
    fn water_found(&mut self, player: PlayerSlot) -> bool;
    /// `func_8009C150`. The height of the player's position.
    fn own_height(&mut self, player: PlayerSlot) -> f32;
    /// `func_8009E6EC`. The interrupt state machine's own answer (its result is unused).
    fn query_interrupt(&mut self, player: PlayerSlot);
    /// `func_80099AA8`. The deferring answer of an interrupt.
    fn answer_interrupt_later(&mut self, player: PlayerSlot);
    /// `func_8009D820`. A random cry of the player at a pitch.
    fn play_random_cry(&mut self, player: PlayerSlot, pitch: f32);
    /// `func_8009E058`. The low death cry.
    fn play_death_cry_low(&mut self, player: PlayerSlot);
    /// `func_8009E084`. The death cry.
    fn play_death_cry(&mut self, player: PlayerSlot);
    /// `_badust_entrypoint_5`. A puff of dust low along an angle at a speed.
    fn puff_low(&mut self, player: PlayerSlot, angle: f32, speed: f32);
    /// `_badust_entrypoint_9`. The dust of a slide.
    fn puff_cycle(&mut self, player: PlayerSlot);
    /// `func_8009DB04`. A sound at a pitch and volume.
    fn play_sound(&mut self, player: PlayerSlot, sound: i32, pitch: f32, volume: i32);
    /// `func_8009D89C`. The step cycle's sound at a pitch.
    fn play_step_cycle(&mut self, player: PlayerSlot, pitch: f32);
    /// `func_80090A0C`. Starts the face's sequence.
    fn start_face_sequence(&mut self, player: PlayerSlot);
    /// `func_80090A2C`. Stops the face's sequence.
    fn stop_face_sequence(&mut self, player: PlayerSlot);
    /// `func_8009BD88`. Makes the player invulnerable for a short time.
    fn make_invulnerable_briefly(&mut self, player: PlayerSlot);
    /// `func_80099A34`. The first float of the interrupt's arguments.
    fn first_interrupt_value(&mut self, player: PlayerSlot) -> f32;
    /// `func_800A1718`. The player's health.
    fn health(&mut self, player: PlayerSlot) -> i32;
}

/// The bound of the death helpers and the three deaths.
pub trait DieBounds: PlayersState + AttackServices + DieServices {}

impl<W> DieBounds for W where W: PlayersState + AttackServices + DieServices {}

/// The phase of the pair's deaths (scratch word 0).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PlayerDeathPhase(pub u32);

impl PlayerDeathPhase {
    /// Knocked away, in the air.
    pub const KNOCKED: Self = Self(0);
    /// The first landing.
    pub const BOUNCED: Self = Self(1);
    /// Sliding out.
    pub const SLIDING: Self = Self(2);
    /// Lying.
    pub const LYING: Self = Self(3);
}

/// The step timer of the death (timer 9): the time until the death is triggered.
const DEATH_TIMER: StepTimerId = StepTimerId(9);
/// The message to the actors that the player died.
const DEATH_MESSAGE: i32 = 0x9F;
/// The camera mode of the death.
const DEATH_CAMERA: i32 = 10;
/// The letterbox's speed of opening and closing.
const LETTERBOX_SPEED: i32 = 2;
/// The control mask a death on the spot pushes.
const DEATH_CONTROL_MASK: ControlMask = ControlMask(0x20);
/// The death's own terminal velocity in water.
const DEATH_WATER_TERMINAL_VELOCITY: f32 = -250.0;
/// The state of the drowning the deaths hand over to in deep water.
const DROWN_STATE: PlayerStateId = PlayerStateId(0x54);
/// The death camera's height and the death's time of the short helpers.
const DEATH_CAMERA_HEIGHT: f32 = 30.0;
const DEATH_TIME: f32 = 3.5;
/// The time of the death on the spot.
const DEATH_IN_PLACE_TIME: f32 = 3.6;
/// The speed the pair's deaths knock the player away with.
const KNOCK_SPEED: f32 = 250.0;
/// The speed above which a death's slide kicks up dust.
const SLIDE_DUST_SPEED: f32 = 140.0;
/// The vertical velocity of a knock.
const KNOCK_UP: f32 = 510.0;
/// The gravity of a knock.
const KNOCK_GRAVITY: f32 = -1400.0;

/// The literals that tell the landing death and the falling death apart.
struct LandingDeath {
    land_height: i32,
    first_end: f32,
    first_duration: Option<f32>,
    second_end: f32,
    slowdown: f32,
}

/// The phase of a death (scratch word 0).
fn death_phase(scratch: &StateScratch) -> PlayerDeathPhase {
    PlayerDeathPhase(scratch.words[0])
}

/// Sets the phase of a death.
fn set_death_phase(scratch: &mut StateScratch, phase: PlayerDeathPhase) {
    scratch.words[0] = phase.0;
}

/// Lets the death run (`basudie_entrypoint_0`).
#[doc(alias = "basudie_entrypoint_0")]
pub fn trigger_death<W: DieBounds>(world: &mut W, player: PlayerSlot) {
    world.signal_death(player);
}

/// With no death announced yet: the message 0x9F to the actors with the player's slot, the
/// party's death byte, the dialog's end (`basudie_entrypoint_1`).
#[doc(alias = "basudie_entrypoint_1")]
pub fn announce_death<W: DieBounds>(world: &mut W, player: PlayerSlot) {
    if !world.party_death_announced() {
        let slot = world.player(player).slot;
        world.broadcast_message(DEATH_MESSAGE, slot);
        world.set_party_death_byte(1);
        world.end_dialog();
    }
}

/// Starts a death with a knock away from the attacker (the camera's height 30, 3.5 seconds;
/// `basudie_entrypoint_2`).
#[doc(alias = "basudie_entrypoint_2")]
pub fn start_death<W: DieBounds>(
    world: &mut W,
    player: PlayerSlot,
    speed: f32,
    vertical_velocity: f32,
    gravity: f32,
) {
    start_death_timed(
        world,
        player,
        speed,
        vertical_velocity,
        gravity,
        DEATH_CAMERA_HEIGHT,
        DEATH_TIME,
    );
}

/// As [`start_death`] with the death camera's height given (`basudie_entrypoint_3`).
#[doc(alias = "basudie_entrypoint_3")]
pub fn start_death_with_camera<W: DieBounds>(
    world: &mut W,
    player: PlayerSlot,
    speed: f32,
    vertical_velocity: f32,
    gravity: f32,
    camera_height: f32,
) {
    start_death_timed(
        world,
        player,
        speed,
        vertical_velocity,
        gravity,
        camera_height,
        DEATH_TIME,
    );
}

/// The knock away from the hit's origin with the death camera, the music and timer 9 set to
/// `death_time` (`basudie_entrypoint_4`): the announcement, the modes, the yaw turned away from
/// the origin, the speeds and the gravity, the collision and the eyes, the camera.
#[doc(alias = "basudie_entrypoint_4")]
pub fn start_death_timed<W: DieBounds>(
    world: &mut W,
    player: PlayerSlot,
    speed: f32,
    vertical_velocity: f32,
    gravity: f32,
    camera_height: f32,
    death_time: f32,
) {
    announce_death(world, player);
    world.set_modes(
        player,
        PlayerAnimUpdateMode::NORMAL,
        YawUpdateMode(1),
        TurnMode(2),
        PlayerPhysicsMode(3),
    );
    let position = world.position(player);
    let origin = world.hit_origin(player);
    let yaw = yaw_towards_point(&origin, &position).unwrap_or(0.0);
    let this = world.player_mut(player);
    this.yaw.set_ideal(normalize_degrees(yaw + 180.0));
    this.yaw.apply_ideal();
    this.physics.set_target_speed(speed);
    this.physics.set_target_yaw(yaw);
    let target_speed = this.physics.target_speed();
    this.physics.set_horizontal_velocity(yaw, target_speed);
    this.physics.set_vertical_velocity(vertical_velocity);
    this.physics.set_gravity(gravity);
    world.disable_marker_collision(player);
    world.close_eyes(player);
    world.set_state_camera(player, DEATH_CAMERA);
    world.open_letterbox(player);
    world.set_death_camera_height(player, camera_height);
    world.play_death_music(player);
    world
        .player_mut(player)
        .step_timers
        .set(DEATH_TIMER, death_time);
}

/// Counts timer 9 down by the frame's time and triggers the death when it runs out.
fn run_death_timer<W: DieBounds>(world: &mut W, player: PlayerSlot) {
    let delta = world.frame_delta();
    if world
        .player_mut(player)
        .step_timers
        .count_down(DEATH_TIMER, delta)
    {
        trigger_death(world, player);
    }
}

/// A frame of a death: the floor's slope, then timer 9 (`basudie_entrypoint_5`).
#[doc(alias = "basudie_entrypoint_5")]
pub fn update_death<W: DieBounds>(world: &mut W, player: PlayerSlot) {
    world.align_to_floor(player, false);
    run_death_timer(world, player);
}

/// The end of a death state: the gravity, the camera, the letterbox and the eyes back
/// (`basudie_entrypoint_6`).
#[doc(alias = "basudie_entrypoint_6")]
pub fn leave_death<W: DieBounds>(world: &mut W, player: PlayerSlot) {
    world.reset_gravity(player);
    world.clear_forced_camera(player);
    world.close_letterbox(player);
    world.open_eyes(player);
}

/// Whether the dying player is in deep water: the timer runs, water was found, the player is in
/// it, more than 150 below its surface, which is more than 100 above the floor
/// (`basudie_entrypoint_7`).
#[doc(alias = "basudie_entrypoint_7")]
#[must_use]
pub fn in_deep_water_while_dying<W: DieBounds>(world: &mut W, player: PlayerSlot) -> bool {
    let water = world.water_height(player);
    let floor = world.floor_height(player);
    world.player(player).step_timers.get(DEATH_TIMER) != 0.0
        && world.water_found(player)
        && world.in_water(player)
        && world.own_height(player) < water - 150.0
        && water - floor > 100.0
}

/// The end of a death on the spot: the control mask, the camera and the letterbox back
/// (`basudie_entrypoint_8`).
#[doc(alias = "basudie_entrypoint_8")]
pub fn leave_death_in_place<W: DieBounds>(world: &mut W, player: PlayerSlot) {
    world.player_mut(player).control_mask.pop();
    world.clear_forced_camera(player);
    world.close_letterbox(player);
}

/// Starts a death on the spot, with a camera shake (`basudie_entrypoint_9`).
#[doc(alias = "basudie_entrypoint_9")]
pub fn start_death_in_place<W: DieBounds>(world: &mut W, player: PlayerSlot, camera_height: f32) {
    world
        .player_mut(player)
        .control_mask
        .push(DEATH_CONTROL_MASK);
    announce_death(world, player);
    world.disable_marker_collision(player);
    world.set_state_camera(player, DEATH_CAMERA);
    world.open_letterbox(player);
    world.set_death_camera_height(player, camera_height);
    world.play_death_music(player);
    world
        .player_mut(player)
        .step_timers
        .set(DEATH_TIMER, DEATH_IN_PLACE_TIME);
    world.impact_shake(player, 3, LETTERBOX_SPEED);
}

/// A frame of a death on the spot: timer 9 (`basudie_entrypoint_10`).
#[doc(alias = "basudie_entrypoint_10")]
pub fn update_death_in_place<W: DieBounds>(world: &mut W, player: PlayerSlot) {
    run_death_timer(world, player);
}

/// The interrupt hook of a death state: the interrupt state machine's answer, then the
/// deferring default (`basudie_entrypoint_11`).
#[doc(alias = "basudie_entrypoint_11")]
pub fn answer_death_interrupt<W: DieBounds>(world: &mut W, player: PlayerSlot) {
    world.query_interrupt(player);
    <W as DieServices>::answer_interrupt_later(world, player);
}

/// In water the death's own terminal velocity, else the default (`basudie_entrypoint_12`).
#[doc(alias = "basudie_entrypoint_12")]
pub fn set_death_terminal_velocity<W: DieBounds>(world: &mut W, player: PlayerSlot) {
    if world.in_water(player) {
        world
            .player_mut(player)
            .physics
            .set_terminal_velocity(DEATH_WATER_TERMINAL_VELOCITY);
    } else {
        world.reset_terminal_velocity(player);
    }
}

/// The animation of a death: the controller reset, the smooth transition off, the animation, the
/// subrange from 0 to `end`, the duration, once, started.
fn play_death_animation<W: DieBounds>(
    world: &mut W,
    player: PlayerSlot,
    animation: i16,
    end: f32,
    duration: f32,
) {
    let settings = world.animation_settings();
    let controller = world.player_mut(player).animation.controller_mut();
    controller.reset(&settings);
    controller.set_smooth_transition(false);
    controller.set_animation_index(animation);
    controller.set_subrange(0.0, end);
    controller.set_duration(duration);
    controller.set_playback_type(PlaybackType::Once);
    controller.start();
}

/// The state a death's update hands over to: the drowning in deep water, else none.
fn death_next_state<W: DieBounds>(world: &mut W, player: PlayerSlot) -> PlayerStateId {
    if in_deep_water_while_dying(world, player) {
        DROWN_STATE
    } else {
        PlayerStateId::NONE
    }
}

/// A ring of dust around the player: eight puffs along the angles 0 to 315 at speed 230
/// (`func_80800000_bsdie`).
#[doc(alias = "func_80800000_bsdie")]
pub fn puff_dust_ring<W: DieBounds>(world: &mut W, player: PlayerSlot) {
    let mut angle = 0.0_f32;
    while angle < 360.0 {
        world.puff_low(player, angle, 230.0);
        angle += 45.0;
    }
}

/// The pitch's rate every death sets after the knock (1000 and 12).
fn set_death_pitch_rate<W: DieBounds>(world: &mut W, player: PlayerSlot) {
    world.player_mut(player).pitch.set_rate(1000.0, 12.0);
}

/// The knock a death's enter ends with: the speed, the knock, the scratch speed of the
/// update.
fn knock_away<W: DieBounds>(world: &mut W, player: PlayerSlot, camera_height: f32, time: f32) {
    let speed = world.player(player).scratch.floats[0];
    start_death_timed(
        world,
        player,
        speed,
        KNOCK_UP,
        KNOCK_GRAVITY,
        camera_height,
        time,
    );
}

/// The knocked death's enter (`bsdie_entrypoint_0`): the animation, the knock away from the
/// hit with the camera at 25, the expression, the cry, the pitch's rate, the phase.
#[doc(alias = "bsdie_entrypoint_0")]
pub fn die_knocked_enter<W: DieBounds>(world: &mut W, player: PlayerSlot) {
    play_death_animation(world, player, 9, f32::from_bits(0x3EAB_D3C3), 2.0);
    world.player_mut(player).scratch.floats[0] = KNOCK_SPEED;
    knock_away(world, player, 25.0, 3.5);
    world.set_expression(player, 1);
    world.play_random_cry(player, 1.0);
    set_death_pitch_rate(world, player);
    set_death_phase(
        &mut world.player_mut(player).scratch,
        PlayerDeathPhase::KNOCKED,
    );
}

/// The landing death's enter (`bsdie_entrypoint_4`).
#[doc(alias = "bsdie_entrypoint_4")]
pub fn die_landing_enter<W: DieBounds>(world: &mut W, player: PlayerSlot) {
    play_death_animation(
        world,
        player,
        216,
        f32::from_bits(0x3DBE_DFA4),
        f32::from_bits(0x4096_6666),
    );
    world.player_mut(player).scratch.floats[0] = KNOCK_SPEED;
    knock_away(world, player, 30.0, 4.0);
    world.set_expression(player, 1);
    set_death_pitch_rate(world, player);
    world.play_random_cry(player, 1.0);
    set_death_phase(
        &mut world.player_mut(player).scratch,
        PlayerDeathPhase::KNOCKED,
    );
}

/// The falling death's enter (`bsdie_entrypoint_8`): the speed first, the animation, the
/// knock with the camera at 30 (no expression).
#[doc(alias = "bsdie_entrypoint_8")]
pub fn die_falling_enter<W: DieBounds>(world: &mut W, player: PlayerSlot) {
    world.player_mut(player).scratch.floats[0] = KNOCK_SPEED;
    play_death_animation(
        world,
        player,
        215,
        f32::from_bits(0x3DC8_E8A7),
        f32::from_bits(0x4073_3333),
    );
    knock_away(world, player, 30.0, f32::from_bits(0x4059_9999));
    set_death_pitch_rate(world, player);
    world.play_random_cry(player, 1.0);
    set_death_phase(
        &mut world.player_mut(player).scratch,
        PlayerDeathPhase::KNOCKED,
    );
}

/// The slide of the second and third phase: the speed down by `slowdown`, not below 0.
fn slow_death_slide<W: DieBounds>(world: &mut W, player: PlayerSlot, slowdown: f32) {
    let scratch = &mut world.player_mut(player).scratch;
    scratch.floats[0] = max_f32(scratch.floats[0] - slowdown, 0.0);
    if scratch.floats[0] > SLIDE_DUST_SPEED {
        world.puff_cycle(player);
    }
}

/// The knocked death's update (`bsdie_entrypoint_1`): the helper's frame, the speed, then by
/// the phase the two landings and the slide; the drowning in deep water.
#[doc(alias = "bsdie_entrypoint_1")]
pub fn die_knocked_update<W: DieBounds>(world: &mut W, player: PlayerSlot) {
    update_death(world, player);
    let speed = world.player(player).scratch.floats[0];
    world.player_mut(player).physics.set_target_speed(speed);
    match death_phase(&world.player(player).scratch) {
        PlayerDeathPhase::KNOCKED => {
            if world.is_stable(player) {
                let this = world.player_mut(player);
                let controller = this.animation.controller_mut();
                controller.set_subrange(0.0, 1.0);
                controller.set_playback_type(PlaybackType::Once);
                this.physics.set_vertical_velocity(400.0);
                world.play_death_cry_low(player);
                world.play_voice_with_volume(player, 1064, 1.0, 18000);
                world.rumble(
                    player,
                    RumbleRequest::Fading {
                        start: 1.0,
                        end: 1.0,
                        duration: 0.4,
                    },
                );
                puff_dust_ring(world, player);
                set_death_phase(
                    &mut world.player_mut(player).scratch,
                    PlayerDeathPhase::BOUNCED,
                );
            }
        }
        PlayerDeathPhase::BOUNCED => {
            if world.is_stable(player) {
                world.play_death_cry(player);
                world.play_voice_with_volume(player, 1063, 1.0, 18000);
                world.rumble(
                    player,
                    RumbleRequest::Fading {
                        start: 1.0,
                        end: 0.5,
                        duration: 0.4,
                    },
                );
                set_death_phase(
                    &mut world.player_mut(player).scratch,
                    PlayerDeathPhase::SLIDING,
                );
            }
        }
        PlayerDeathPhase::SLIDING => {
            slow_death_slide(world, player, 12.0);
            let controller = world.player_mut(player).animation.controller_mut();
            if controller.has_passed(f32::from_bits(0x3F27_5F70)) {
                controller.set_duration(4.0);
            }
            if controller.is_stopped() {
                let scratch = &mut world.player_mut(player).scratch;
                set_death_phase(scratch, PlayerDeathPhase::LYING);
                scratch.floats[0] = 0.0;
            }
        }
        _ => {}
    }
    let next = death_next_state(world, player);
    world.set_state(player, next);
}

/// A landing death's update, the two near copies in one (`bsdie_entrypoint_5` and `_9`): the
/// helper's frame, the speed, then by the phase the landing, the bounce and the slide; the
/// drowning in deep water.
fn update_landing_death<W: DieBounds>(world: &mut W, player: PlayerSlot, death: &LandingDeath) {
    update_death(world, player);
    let speed = world.player(player).scratch.floats[0];
    world.player_mut(player).physics.set_target_speed(speed);
    match death_phase(&world.player(player).scratch) {
        PlayerDeathPhase::KNOCKED => {
            if world.about_to_land(player, death.land_height) {
                let animation = &mut world.player_mut(player).animation;
                match death.first_duration {
                    Some(duration) => animation.set_end_and_duration(death.first_end, duration),
                    None => animation.set_end(death.first_end),
                }
                set_death_phase(
                    &mut world.player_mut(player).scratch,
                    PlayerDeathPhase::BOUNCED,
                );
            }
        }
        PlayerDeathPhase::BOUNCED => {
            if world.is_stable(player) {
                world.play_voice_with_volume(player, 1064, 1.0, 18000);
                world.rumble(
                    player,
                    RumbleRequest::Fading {
                        start: 1.0,
                        end: 1.0,
                        duration: 0.4,
                    },
                );
                puff_dust_ring(world, player);
                world.play_death_cry_low(player);
                world.player_mut(player).animation.set_end(death.second_end);
                set_death_phase(
                    &mut world.player_mut(player).scratch,
                    PlayerDeathPhase::SLIDING,
                );
            }
        }
        PlayerDeathPhase::SLIDING => {
            slow_death_slide(world, player, death.slowdown);
            if world.player(player).animation.controller().is_stopped() {
                world.player_mut(player).animation.set_end(1.0);
                let scratch = &mut world.player_mut(player).scratch;
                set_death_phase(scratch, PlayerDeathPhase::LYING);
                scratch.floats[0] = 0.0;
            }
        }
        _ => {}
    }
    let next = death_next_state(world, player);
    world.set_state(player, next);
}

/// The landing death's update (`bsdie_entrypoint_5`).
#[doc(alias = "bsdie_entrypoint_5")]
pub fn die_landing_update<W: DieBounds>(world: &mut W, player: PlayerSlot) {
    update_landing_death(
        world,
        player,
        &LandingDeath {
            land_height: 150,
            first_end: f32::from_bits(0x3E3E_C56D),
            first_duration: None,
            second_end: f32::from_bits(0x3EAA_A64C),
            slowdown: 12.0,
        },
    );
}

/// The falling death's update (`bsdie_entrypoint_9`).
#[doc(alias = "bsdie_entrypoint_9")]
pub fn die_falling_update<W: DieBounds>(world: &mut W, player: PlayerSlot) {
    update_landing_death(
        world,
        player,
        &LandingDeath {
            land_height: 200,
            first_end: f32::from_bits(0x3E48_CE70),
            first_duration: Some(f32::from_bits(0x4046_6666)),
            second_end: 0.75,
            slowdown: 7.0,
        },
    );
}

/// The knocked death's exit (`bsdie_entrypoint_2`): the helper's end, the expression off, the
/// pitch and the roll to 0.
#[doc(alias = "bsdie_entrypoint_2")]
pub fn die_knocked_exit<W: DieBounds>(world: &mut W, player: PlayerSlot) {
    leave_death(world, player);
    world.set_expression(player, 0);
    let this = world.player_mut(player);
    this.pitch.set_ideal(0.0);
    this.roll.set_ideal(0.0);
}

/// The landing death's exit (`bsdie_entrypoint_6`).
#[doc(alias = "bsdie_entrypoint_6")]
pub fn die_landing_exit<W: DieBounds>(world: &mut W, player: PlayerSlot) {
    leave_death(world, player);
    let this = world.player_mut(player);
    this.pitch.set_ideal(0.0);
    this.roll.set_ideal(0.0);
    world.set_expression(player, 0);
}

/// The falling death's exit (`bsdie_entrypoint_10`): no expression.
#[doc(alias = "bsdie_entrypoint_10")]
pub fn die_falling_exit<W: DieBounds>(world: &mut W, player: PlayerSlot) {
    leave_death(world, player);
    let this = world.player_mut(player);
    this.pitch.set_ideal(0.0);
    this.roll.set_ideal(0.0);
}

/// The knocked death's state table (`D_80800960_bsdie`, `bsdie_entrypoint_3`).
#[doc(alias = "bsdie_entrypoint_3")]
#[must_use]
pub fn die_knocked_hook<W: DieBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        die_knocked_exit::<W>,
        die_knocked_enter::<W>,
        die_knocked_update::<W>,
        answer_death_interrupt::<W>,
    )
}

/// The landing death's state table (`D_80800970_bsdie`, `bsdie_entrypoint_7`).
#[doc(alias = "bsdie_entrypoint_7")]
#[must_use]
pub fn die_landing_hook<W: DieBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        die_landing_exit::<W>,
        die_landing_enter::<W>,
        die_landing_update::<W>,
        answer_death_interrupt::<W>,
    )
}

/// The falling death's state table (`D_80800980_bsdie`, `bsdie_entrypoint_11`).
#[doc(alias = "bsdie_entrypoint_11")]
#[must_use]
pub fn die_falling_hook<W: DieBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        die_falling_exit::<W>,
        die_falling_enter::<W>,
        die_falling_update::<W>,
        answer_death_interrupt::<W>,
    )
}

#[cfg(test)]
pub(crate) mod probe {
    use super::*;
    use crate::actors::player::states::beak_barge::probe::AttackProbe;
    use std::cell::RefCell;
    use std::collections::BTreeMap;

    thread_local! {
        static ANSWERS: RefCell<BTreeMap<&'static str, f32>> = const { RefCell::new(BTreeMap::new()) };
    }

    /// Sets the answer of a service for the rest of the test (0 where none is set).
    pub(crate) fn set_answer(key: &'static str, value: f32) {
        ANSWERS.with(|answers| {
            answers.borrow_mut().insert(key, value);
        });
    }

    /// Forgets every answer.
    pub(crate) fn clear_answers() {
        ANSWERS.with(|answers| answers.borrow_mut().clear());
    }

    fn answer(key: &'static str) -> f32 {
        ANSWERS.with(|answers| answers.borrow().get(key).copied().unwrap_or(0.0))
    }

    fn log(probe: &mut AttackProbe, text: String) {
        probe.log.push(text);
    }

    impl DieServices for AttackProbe {
        fn signal_death(&mut self, _: PlayerSlot) {
            log(self, "signal_death".into());
        }
        fn party_death_announced(&mut self) -> bool {
            log(self, "party_death_announced".into());
            answer("party_death_announced") != 0.0
        }
        fn broadcast_message(&mut self, message: i32, slot: PlayerSlot) {
            log(self, format!("broadcast_message{:?}", (message, slot)));
        }
        fn set_party_death_byte(&mut self, value: u8) {
            log(self, format!("set_party_death_byte{:?}", (value,)));
        }
        fn end_dialog(&mut self) {
            log(self, "end_dialog".into());
        }
        fn hit_origin(&mut self, _: PlayerSlot) -> Vec3 {
            log(self, "hit_origin".into());
            Vec3::new(answer("origin_x"), 0.0, answer("origin_z"))
        }
        fn disable_marker_collision(&mut self, _: PlayerSlot) {
            log(self, "disable_marker_collision".into());
        }
        fn enable_marker_collision(&mut self, _: PlayerSlot) {
            log(self, "enable_marker_collision".into());
        }
        fn close_eyes(&mut self, _: PlayerSlot) {
            log(self, "close_eyes".into());
        }
        fn open_eyes(&mut self, _: PlayerSlot) {
            log(self, "open_eyes".into());
        }
        fn set_state_camera(&mut self, _: PlayerSlot, mode: i32) {
            log(self, format!("set_state_camera{:?}", (mode,)));
        }
        fn clear_forced_camera(&mut self, _: PlayerSlot) {
            log(self, "clear_forced_camera".into());
        }
        fn open_letterbox(&mut self, _: PlayerSlot) {
            log(self, "open_letterbox".into());
        }
        fn close_letterbox(&mut self, _: PlayerSlot) {
            log(self, "close_letterbox".into());
        }
        fn set_death_camera_height(&mut self, _: PlayerSlot, height: f32) {
            log(self, format!("set_death_camera_height{:?}", (height,)));
        }
        fn play_death_music(&mut self, _: PlayerSlot) {
            log(self, "play_death_music".into());
        }
        fn impact_shake(&mut self, _: PlayerSlot, strength: i32, duration: i32) {
            log(self, format!("impact_shake{:?}", (strength, duration)));
        }
        fn align_to_floor(&mut self, _: PlayerSlot, reversed: bool) {
            log(self, format!("align_to_floor{:?}", (reversed,)));
        }
        fn water_height(&mut self, _: PlayerSlot) -> f32 {
            log(self, "water_height".into());
            answer("water_height")
        }
        fn floor_height(&mut self, _: PlayerSlot) -> f32 {
            log(self, "floor_height".into());
            answer("floor_height")
        }
        fn water_found(&mut self, _: PlayerSlot) -> bool {
            log(self, "water_found".into());
            answer("water_found") != 0.0
        }
        fn own_height(&mut self, _: PlayerSlot) -> f32 {
            log(self, "own_height".into());
            answer("own_height")
        }
        fn query_interrupt(&mut self, _: PlayerSlot) {
            log(self, "query_interrupt".into());
        }
        fn answer_interrupt_later(&mut self, _: PlayerSlot) {
            log(self, "answer_interrupt_later".into());
        }
        fn play_random_cry(&mut self, _: PlayerSlot, pitch: f32) {
            log(self, format!("play_random_cry{:?}", (pitch,)));
        }
        fn play_death_cry_low(&mut self, _: PlayerSlot) {
            log(self, "play_death_cry_low".into());
        }
        fn play_death_cry(&mut self, _: PlayerSlot) {
            log(self, "play_death_cry".into());
        }
        fn puff_low(&mut self, _: PlayerSlot, angle: f32, speed: f32) {
            log(self, format!("puff_low{:?}", (angle, speed)));
        }
        fn puff_cycle(&mut self, _: PlayerSlot) {
            log(self, "puff_cycle".into());
        }
        fn play_sound(&mut self, _: PlayerSlot, sound: i32, pitch: f32, volume: i32) {
            log(self, format!("play_sound{:?}", (sound, pitch, volume)));
        }
        fn play_step_cycle(&mut self, _: PlayerSlot, pitch: f32) {
            log(self, format!("play_step_cycle{:?}", (pitch,)));
        }
        fn start_face_sequence(&mut self, _: PlayerSlot) {
            log(self, "start_face_sequence".into());
        }
        fn stop_face_sequence(&mut self, _: PlayerSlot) {
            log(self, "stop_face_sequence".into());
        }
        fn make_invulnerable_briefly(&mut self, _: PlayerSlot) {
            log(self, "make_invulnerable_briefly".into());
        }
        fn first_interrupt_value(&mut self, _: PlayerSlot) -> f32 {
            log(self, "first_interrupt_value".into());
            answer("interrupt_value")
        }
        fn health(&mut self, _: PlayerSlot) -> i32 {
            log(self, "health".into());
            answer("health") as i32
        }
    }
}

#[cfg(test)]
mod tests {
    use super::probe::{clear_answers, set_answer};
    use super::*;
    use crate::actors::player::states::beak_barge::probe::{AttackProbe, SLOT};

    fn fresh() -> AttackProbe {
        clear_answers();
        AttackProbe::new()
    }

    fn log_of(probe: &AttackProbe) -> Vec<&str> {
        probe.log.iter().map(String::as_str).collect()
    }

    #[test]
    fn announcing_runs_only_while_the_party_byte_is_clear() {
        let mut probe = fresh();
        announce_death(&mut probe, SLOT);
        assert_eq!(
            log_of(&probe),
            [
                "party_death_announced",
                "broadcast_message(159, PlayerSlot(0))",
                "set_party_death_byte(1,)",
                "end_dialog"
            ]
        );
        let mut probe = fresh();
        set_answer("party_death_announced", 1.0);
        announce_death(&mut probe, SLOT);
        assert_eq!(log_of(&probe), ["party_death_announced"]);
    }

    #[test]
    fn the_short_starts_pass_the_camera_and_the_time_on() {
        crate::world::mesh_fx::water::test_support::install_test_sine_table();
        let mut probe = fresh();
        start_death(&mut probe, SLOT, 10.0, 20.0, -30.0);
        assert_eq!(probe.me().step_timers.get(DEATH_TIMER), 3.5);
        assert!(log_of(&probe).contains(&"set_death_camera_height(30.0,)"));
        let mut probe = fresh();
        start_death_with_camera(&mut probe, SLOT, 10.0, 20.0, -30.0, 12.0);
        assert_eq!(probe.me().step_timers.get(DEATH_TIMER), 3.5);
        assert!(log_of(&probe).contains(&"set_death_camera_height(12.0,)"));
        let mut probe = fresh();
        start_death_timed(&mut probe, SLOT, 10.0, 20.0, -30.0, 12.0, 7.0);
        assert_eq!(probe.me().step_timers.get(DEATH_TIMER), 7.0);
    }

    #[test]
    fn the_knock_turns_away_from_the_hit_and_sets_the_speeds() {
        crate::world::mesh_fx::water::test_support::install_test_sine_table();
        let mut probe = fresh();
        set_answer("origin_x", 0.0);
        set_answer("origin_z", -100.0);
        start_death_timed(&mut probe, SLOT, 250.0, 510.0, -1400.0, 25.0, 3.5);
        let me = probe.me();
        assert_eq!(me.physics.target_speed(), 250.0);
        let log = log_of(&probe);
        let order = [
            "set_modes",
            "position",
            "hit_origin",
            "disable_marker_collision",
            "close_eyes",
            "set_state_camera(10,)",
            "open_letterbox",
            "set_death_camera_height(25.0,)",
            "play_death_music",
        ];
        let at = |name: &str| {
            log.iter()
                .position(|line| line.starts_with(name))
                .unwrap_or_else(|| panic!("{name} missing in {log:?}"))
        };
        for pair in order.windows(2) {
            assert!(at(pair[0]) < at(pair[1]), "{pair:?} in {log:?}");
        }
    }

    #[test]
    fn a_frame_of_a_death_aligns_then_counts_the_timer_down() {
        let mut probe = fresh();
        probe.me().step_timers.set(DEATH_TIMER, 1.0);
        probe.set_float("frame_delta", 0.25);
        update_death(&mut probe, SLOT);
        assert_eq!(log_of(&probe), ["align_to_floor(false,)"]);
        assert_eq!(probe.me().step_timers.get(DEATH_TIMER), 0.75);
        probe.set_float("frame_delta", 1.0);
        update_death_in_place(&mut probe, SLOT);
        assert_eq!(log_of(&probe), ["align_to_floor(false,)", "signal_death"]);
    }

    #[test]
    fn deep_water_needs_every_condition_in_order() {
        let setup = |timer: f32, found: f32, in_water: i64, own: f32, floor: f32| {
            let mut probe = fresh();
            probe.me().step_timers.set(DEATH_TIMER, timer);
            set_answer("water_height", 500.0);
            set_answer("floor_height", floor);
            set_answer("water_found", found);
            set_answer("own_height", own);
            probe.set("in_water", in_water);
            probe
        };
        let mut yes = setup(1.0, 1.0, 1, 300.0, 100.0);
        assert!(in_deep_water_while_dying(&mut yes, SLOT));
        assert!(!in_deep_water_while_dying(
            &mut setup(0.0, 1.0, 1, 300.0, 100.0),
            SLOT
        ));
        assert!(!in_deep_water_while_dying(
            &mut setup(1.0, 0.0, 1, 300.0, 100.0),
            SLOT
        ));
        assert!(!in_deep_water_while_dying(
            &mut setup(1.0, 1.0, 0, 300.0, 100.0),
            SLOT
        ));
        assert!(!in_deep_water_while_dying(
            &mut setup(1.0, 1.0, 1, 350.0, 100.0),
            SLOT
        ));
        assert!(!in_deep_water_while_dying(
            &mut setup(1.0, 1.0, 1, 349.0, 400.0),
            SLOT
        ));
        let mut short = setup(0.0, 1.0, 1, 300.0, 100.0);
        let _ = in_deep_water_while_dying(&mut short, SLOT);
        assert!(!log_of(&short).contains(&"water_found"));
    }

    #[test]
    fn the_in_place_start_pushes_the_mask_and_shakes() {
        let mut probe = fresh();
        start_death_in_place(&mut probe, SLOT, 18.0);
        assert_eq!(probe.me().step_timers.get(DEATH_TIMER), 3.6);
        assert!(log_of(&probe).ends_with(&["impact_shake(3, 2)"]));
        leave_death_in_place(&mut probe, SLOT);
        assert!(log_of(&probe).ends_with(&["clear_forced_camera", "close_letterbox"]));
    }

    #[test]
    fn the_terminal_velocity_follows_the_water() {
        let mut probe = fresh();
        set_death_terminal_velocity(&mut probe, SLOT);
        assert!(log_of(&probe).contains(&"reset_terminal_velocity"));
        let mut probe = fresh();
        probe.set("in_water", 1);
        set_death_terminal_velocity(&mut probe, SLOT);
        assert!(!log_of(&probe).contains(&"reset_terminal_velocity"));
    }

    #[test]
    fn the_dust_ring_has_eight_puffs() {
        let mut probe = fresh();
        puff_dust_ring(&mut probe, SLOT);
        assert_eq!(probe.calls("puff_low").len(), 8);
        assert_eq!(log_of(&probe)[7], "puff_low(315.0, 230.0)");
    }

    #[test]
    fn the_knocked_death_walks_its_phases() {
        crate::world::mesh_fx::water::test_support::install_test_sine_table();
        let mut probe = fresh();
        die_knocked_enter(&mut probe, SLOT);
        assert_eq!(probe.me().scratch.floats[0], 250.0);
        assert_eq!(probe.me().scratch.words[0], 0);
        probe.set("is_stable", 1);
        die_knocked_update(&mut probe, SLOT);
        assert_eq!(probe.me().scratch.words[0], 1);
        die_knocked_update(&mut probe, SLOT);
        assert_eq!(probe.me().scratch.words[0], 2);
        probe.me().scratch.words[0] = 7;
        probe.me().scratch.floats[0] = 5.0;
        die_knocked_update(&mut probe, SLOT);
        assert_eq!(probe.me().scratch.floats[0], 5.0);
    }

    #[test]
    fn the_slide_slows_and_kicks_up_dust_above_the_limit() {
        let mut probe = fresh();
        probe.me().scratch.words[0] = 2;
        probe.me().scratch.floats[0] = 200.0;
        die_knocked_update(&mut probe, SLOT);
        assert_eq!(probe.me().scratch.floats[0], 188.0);
        assert_eq!(probe.calls("puff_cycle").len(), 1);
        probe.me().scratch.floats[0] = 10.0;
        die_landing_update(&mut probe, SLOT);
        assert_eq!(probe.me().scratch.floats[0], 0.0);
        assert_eq!(probe.calls("puff_cycle").len(), 1);
    }

    #[test]
    fn deep_water_hands_over_to_the_drowning() {
        crate::world::mesh_fx::water::test_support::install_test_sine_table();
        let mut probe = fresh();
        probe.me().step_timers.set(DEATH_TIMER, 1.0);
        set_answer("water_height", 500.0);
        set_answer("floor_height", 100.0);
        set_answer("water_found", 1.0);
        set_answer("own_height", 300.0);
        probe.set("in_water", 1);
        die_falling_update(&mut probe, SLOT);
        assert!(log_of(&probe).ends_with(&["set_state(PlayerStateId(84),)"]));
    }

    #[test]
    fn the_exits_differ_in_expression_only() {
        let mut probe = fresh();
        die_falling_exit(&mut probe, SLOT);
        assert!(probe.calls("set_expression").is_empty());
        die_knocked_exit(&mut probe, SLOT);
        assert_eq!(probe.calls("set_expression").len(), 1);
    }

    #[test]
    fn each_death_hook_hands_out_its_four_functions() {
        type P = AttackProbe;
        let is = |got: StateHook<P>, expected: StateHook<P>| std::ptr::fn_addr_eq(got, expected);
        assert!(is(
            die_knocked_hook::<P>(StateScript::Exit),
            die_knocked_exit::<P>
        ));
        assert!(is(
            die_knocked_hook::<P>(StateScript::Enter),
            die_knocked_enter::<P>
        ));
        assert!(is(
            die_knocked_hook::<P>(StateScript::Update),
            die_knocked_update::<P>
        ));
        assert!(is(
            die_knocked_hook::<P>(StateScript::Interrupt),
            answer_death_interrupt::<P>
        ));
        assert!(is(
            die_landing_hook::<P>(StateScript::Exit),
            die_landing_exit::<P>
        ));
        assert!(is(
            die_landing_hook::<P>(StateScript::Enter),
            die_landing_enter::<P>
        ));
        assert!(is(
            die_landing_hook::<P>(StateScript::Update),
            die_landing_update::<P>
        ));
        assert!(is(
            die_landing_hook::<P>(StateScript::Interrupt),
            answer_death_interrupt::<P>
        ));
        assert!(is(
            die_falling_hook::<P>(StateScript::Exit),
            die_falling_exit::<P>
        ));
        assert!(is(
            die_falling_hook::<P>(StateScript::Enter),
            die_falling_enter::<P>
        ));
        assert!(is(
            die_falling_hook::<P>(StateScript::Update),
            die_falling_update::<P>
        ));
        assert!(is(
            die_falling_hook::<P>(StateScript::Interrupt),
            answer_death_interrupt::<P>
        ));
    }
}
