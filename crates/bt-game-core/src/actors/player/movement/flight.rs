//! Flight (`Flight`, `overlays/ba/fly.c`).
//!
//! The helpers that the flying and gliding states of 4d call (Banjo-Kazooie, Kazooie, the bee, the
//! glide): the aim for a shot, the physics by the pitch against two limits, steering by the stick,
//! the wing sound's pitch, the crash and take-off launches, the landing tests, the red feathers and
//! the first-person switch. The player's flight block (+0x8C, 0x10 bytes) was declared by wave 4c's
//! step K0-D; the rest of `4c/g4/movement_flight.md` (F2 to F7) ports `bafly_entrypoint_1` to `_21`
//! here. `bafly_entrypoint_0` (the block's size) is dropped (D-20).
//!
//! What the block's bytes became (N1): `climb_bias` (+0x00, the physics' blend added to the wing
//! sound's target), `wing_pitch` (+0x04), `fast` (+0x08, stored as it comes), `wing_sound` (+0x09,
//! 0 is none) and `unlimited_feathers` (+0x0E, the maps 0xE4 and 0x17B).
//!
//! Equivalence decisions:
//!
//! * Everything the helpers ask of other modules goes through [`FlightWorld`] (the camera, the
//!   sound, the animation, the rumble, the state machine, the progress): one narrow trait, named in
//!   its docs by the originals it stands for.
//! * `bafly_entrypoint_14` and `_15` are declared `int` and return nothing.
//! * `bafly_entrypoint_18` calls the gravity's reset without an argument: the player is still in
//!   the first argument register, so the port passes the player (the oracle checks it).
//! * `bafly_entrypoint_19` calls the first person's mode without an argument for the same reason.
//! * The launches take the animation as the `i32` the animation module takes (the plan wrote an
//!   asset id).
//! * [`flight_physics`](Player::flight_physics) keeps the original's name for the pitch, `height`:
//!   the two limits are angles in degrees.

use crate::actors::player::input::RumbleRequest;
use crate::actors::player::movement::MovementDataAccess;
use crate::actors::player::movement::physics::{reset_fall_limits, reset_gravity};
use crate::actors::player::{
    FirstPersonMode, Player, PlayerAnimUpdateMode, PlayerFlagId, PlayerPhysicsMode, PlayerSlot,
    PlayerStateId, PlayersState, TurnMode, YawUpdateMode,
};
use crate::subsystems::camera::shakes::ShakeAxis;
use crate::world::manager::MapId;
use bt_audio::sfx::ListenerMode;
use bt_core::math::angle::{signed_angle_difference, yaw_towards_point};
use bt_core::math::scalar::remap_clamped;
use bt_core::math::trig::normalize_degrees;
use bt_core::math::vec3::{self, Vec3};
use bt_input::mapping::ControllerButton;
use bt_render::animation::AnimationEvaluator;

/// The map where the red feathers never run out: the Balloon Burst of Jolly's, and the second one.
const UNLIMITED_FEATHERS_MAPS: [u16; 2] = [0xE4, 0x17B];
/// The flag that says the player aims with an egg (`baflag_isTrue(state, 0x30)`).
const AIMING_FLAG: PlayerFlagId = PlayerFlagId(0x30);
/// The flag that stops the flight's fall (`baflag_isTrue(state, 9)`).
const HOVER_FLAG: PlayerFlagId = PlayerFlagId(9);
/// The flag that picks the first-person mode of the flight's aim.
const FIRST_PERSON_FLAG: PlayerFlagId = PlayerFlagId(0x2F);
/// The floor flags' bit that forbids the landing (bit 20).
const NO_LANDING_FLOOR: u32 = 1 << 20;
/// The item of the red feathers (`_suinv_entrypoint_0`).
const RED_FEATHERS: i32 = 0x46;
/// The ability that lets the first-person aim start without its option (`func_800C6E38`).
const FLIGHT_AIM_ABILITY: i32 = 0x1B;
/// The sound the wing loop plays, its release policy and its volume (`bafly_entrypoint_11`).
const WING_SOUND: i32 = 0x4A3;
const WING_RELEASE_POLICY: i32 = 3;
const WING_VOLUME: u32 = 6000;
/// The wing pitch moves by at most this much a frame (`bafly_entrypoint_11`).
const WING_PITCH_STEP: f32 = 0.01;

/// T1. +0x8C.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Flight {
    pub climb_bias: f32,
    pub wing_pitch: f32,
    pub fast: u8,
    pub wing_sound: Option<SfxHandle>,
    pub unlimited_feathers: bool,
}

/// 4b `bt_audio::sfx`'s handle (a byte; 0 is none).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SfxHandle(pub core::num::NonZeroU8);

/// What the flight helpers ask of other modules.
pub trait FlightWorld {
    /// Where the shot goes, from the egg cursor through the view (`_baeggfire_entrypoint_3`'s second
    /// output; its first, where the shot starts, is not read here). Owner: `abilities`.
    fn shot_direction(&mut self, player: PlayerSlot) -> Vec3;
    /// The view's direction (`func_800CA740(func_800A4C48(player), ..)`). Owner: `camera`.
    fn view_direction(&mut self, player: PlayerSlot) -> Vec3;
    /// The view's pitch and yaw (`func_800CA9D8(func_800A4C48(player), ..)`). Owner: `camera`.
    fn view_angles(&mut self, player: PlayerSlot) -> Vec3;
    /// The player's dynamic camera's rotation (`func_80110818(func_800A4CA8(player), ..)`). Owner:
    /// `camera`.
    fn camera_rotation(&mut self, player: PlayerSlot) -> Vec3;
    /// The number of players (`_gcstatusDll_entrypoint_11`). Owner: `session`.
    fn player_count(&mut self) -> i32;
    /// The map (`func_800EA05C`). Owner: `manager`.
    fn current_map(&mut self) -> MapId;
    /// Spends an item for a state machine of a kind: `success` into `state` when there is enough,
    /// else `failure` (`_suinv_entrypoint_0`). Owner: `abilities`.
    fn spend_item(&mut self, state: &mut i32, failure: i32, success: i32, item: i32, amount: i32);
    /// Takes a sound source, `None` when the pool is full (`func_800C2E04`). Owner: `bt_audio::sfx`.
    fn allocate_sound(&mut self) -> Option<SfxHandle>;
    /// Frees a sound source (`func_800C2FDC`). Owner: `bt_audio::sfx`.
    fn finish_sound(&mut self, sound: SfxHandle);
    /// Sets how the listener hears a source (`func_800C3418`). Owner: `bt_audio::sfx`.
    fn set_sound_listener_mode(&mut self, sound: Option<SfxHandle>, mode: ListenerMode);
    /// Sets a source's pitch (`func_800C31DC`). Owner: `bt_audio::sfx`.
    fn set_sound_pitch(&mut self, sound: SfxHandle, pitch: f32);
    /// Sets a source's volume (`func_800C3058`). Owner: `bt_audio::sfx`.
    fn set_sound_volume(&mut self, sound: SfxHandle, volume: u32);
    /// Whether a source is playing (`func_800C3D78`). Owner: `bt_audio::sfx`.
    fn sound_is_playing(&mut self, sound: SfxHandle) -> bool;
    /// Sets a source's sound (`func_800C301C`). Owner: `bt_audio::sfx`.
    fn set_sound_effect(&mut self, sound: SfxHandle, effect: i32);
    /// Sets a source's release policy (`func_800C330C`). Owner: `bt_audio::sfx`.
    fn set_sound_release_policy(&mut self, sound: SfxHandle, policy: i32);
    /// Plays a source (`func_800C3BDC`). Owner: `bt_audio::sfx`.
    fn play_sound(&mut self, sound: SfxHandle);
    /// Starts a camera shake at a point (`func_800E1610`). Owner: `camera`.
    fn shake_camera_at(&mut self, axis: ShakeAxis, amplitude: f32, decay: f32, at: &Vec3);
    /// Plays an animation once over a duration, without the smooth transition
    /// (`baanim_playForDuration_once`). Owner: the animation.
    fn play_animation_once(&mut self, player: PlayerSlot, animation: i32, duration: f32);
    /// Whether the player's animation has stopped (`anctrl_isStopped(baanim_getAnimCtrlPtr(..))`).
    /// Owner: the animation.
    fn animation_stopped(&mut self, player: PlayerSlot) -> bool;
    /// The next sound of the transformation's two step lists (`func_8009D9D4` is the first list,
    /// `func_8009DA40` the second). Owner: `effects`.
    fn play_step_sound(&mut self, player: PlayerSlot, second_list: bool);
    /// Rumbles the player's controller (`_bamotor_entrypoint_1`). Owner: `input`.
    fn rumble(&mut self, player: PlayerSlot, request: RumbleRequest);
    /// Sets the animation's, the yaw's, the turn's and the physics' mode at once (`func_8009FFD8`).
    /// Owner: `state_machine`.
    fn set_modes(
        &mut self,
        player: PlayerSlot,
        animation: PlayerAnimUpdateMode,
        yaw: YawUpdateMode,
        turn: TurnMode,
        physics: PlayerPhysicsMode,
    );
    /// Forces the camera type the state asks for (`func_800A4DA4`). Owner: `camera`.
    fn force_camera(&mut self, player: PlayerSlot, camera: u8);
    /// Lets the camera go (`func_800A4E30`). Owner: `camera`.
    fn clear_forced_camera(&mut self, player: PlayerSlot);
    /// Sets the player's flying camera: the dynamic camera's three values
    /// (`_ncbafly_entrypoint_4(func_800A4CA8(player), ..)`). Owner: `camera`.
    fn set_flying_camera(&mut self, player: PlayerSlot, distance: f32, limit: f32, speed: f32);
    /// Takes the player's marker out of the collisions (`func_8008E944`). Owner: `collision`.
    fn disable_marker_collision(&mut self, player: PlayerSlot);
    /// Puts the player's marker back into the collisions (`func_8008E95C`). Owner: `collision`.
    fn enable_marker_collision(&mut self, player: PlayerSlot);
    /// Sets a state (`bs_setState`). Nothing for the state 0. Owner: `state_machine`.
    fn set_state(&mut self, player: PlayerSlot, state: PlayerStateId);
    /// Whether the player has learned an ability (`func_800C6E38`). Owner: `progress`.
    fn ability_learned(&mut self, ability: i32) -> bool;
    /// Sets the first person's mode (`_bafpctrl_entrypoint_14`). Owner: `abilities`.
    fn set_first_person(&mut self, player: PlayerSlot, mode: FirstPersonMode);
}

impl Flight {
    /// The fast flag as it is stored (`bafly_entrypoint_3`).
    #[must_use]
    #[doc(alias = "bafly_entrypoint_3")]
    pub fn fast(&self) -> u8 {
        self.fast
    }

    /// Sets the climb bias (`bafly_entrypoint_6`).
    #[doc(alias = "bafly_entrypoint_6")]
    pub fn set_climb_bias(&mut self, bias: f32) {
        self.climb_bias = bias;
    }

    /// Stores the fast flag as it comes (`bafly_entrypoint_7`).
    #[doc(alias = "bafly_entrypoint_7")]
    pub fn set_fast(&mut self, value: u8) {
        self.fast = value;
    }
}

/// The aim for a shot: where it goes, scaled, and the view's pitch and yaw. With the aiming flag the
/// egg cursor gives the direction, else the view does (`bafly_entrypoint_1`).
#[doc(alias = "bafly_entrypoint_1")]
pub fn flight_aim<W: PlayersState + FlightWorld>(
    world: &mut W,
    player: PlayerSlot,
    scale: f32,
) -> (Vec3, Vec3) {
    let mut aim = if world.player(player).flags.get(AIMING_FLAG) != 0 {
        world.shot_direction(player)
    } else {
        world.view_direction(player)
    };
    vec3::scale_assign(&mut aim, scale);
    let angles = world.view_angles(player);
    (aim, angles)
}

/// Whether the number of red feathers is above none: always in the maps without a limit, else the
/// inventory says (`bafly_entrypoint_12`).
#[doc(alias = "bafly_entrypoint_12")]
pub fn red_feathers<W: PlayersState + FlightWorld>(world: &mut W, player: PlayerSlot) -> i32 {
    if world.player(player).flight.unlimited_feathers {
        return 1;
    }
    let mut count = 0;
    world.spend_item(&mut count, 0, 1, RED_FEATHERS, 1);
    count
}

/// Stops the wing sound: the source is freed and the handle is none (`bafly_entrypoint_4`).
#[doc(alias = "bafly_entrypoint_4")]
pub fn stop_wing_sound<W: PlayersState + FlightWorld>(world: &mut W, player: PlayerSlot) {
    if let Some(sound) = world.player(player).flight.wing_sound {
        world.finish_sound(sound);
        world.player_mut(player).flight.wing_sound = None;
    }
}

/// Starts the flight: the wing sound (only while fewer than two players play), the pitch 1, the
/// bias 0, the fast flag off, and the unlimited red feathers in the two balloon maps
/// (`bafly_entrypoint_5`).
#[doc(alias = "bafly_entrypoint_5")]
pub fn start_flight<W: PlayersState + FlightWorld>(world: &mut W, player: PlayerSlot) {
    if world.player_count() >= 2 {
        world.player_mut(player).flight.wing_sound = None;
    } else {
        let sound = world.allocate_sound();
        world.player_mut(player).flight.wing_sound = sound;
        world.set_sound_listener_mode(sound, ListenerMode::UNAFFECTED);
    }
    let map = world.current_map();
    let flight = &mut world.player_mut(player).flight;
    flight.wing_pitch = 1.0;
    flight.climb_bias = 0.0;
    flight.fast = 0;
    flight.unlimited_feathers = UNLIMITED_FEATHERS_MAPS.contains(&map.0);
}

/// The wing sound's pitch: the target comes from the fast flag, the camera's angle to the yaw and
/// the climb bias; the pitch follows it by at most 0.01 a frame, and the sound is updated (twice,
/// as the original) and started once (`bafly_entrypoint_11`).
#[doc(alias = "bafly_entrypoint_11")]
pub fn update_wing_sound<W: PlayersState + FlightWorld>(world: &mut W, player: PlayerSlot) {
    let mut target = 1.2;
    if world.player(player).flight.fast != 0 {
        target += 0.4;
    }
    let camera = world.camera_rotation(player);
    let yaw = world.player(player).yaw.get();
    let difference = signed_angle_difference(camera.y + 180.0, yaw);
    target -= remap_clamped(difference.abs(), 0.0, 50.0, 0.0, 0.4);
    let flight = &mut world.player_mut(player).flight;
    target += flight.climb_bias;
    let mut delta = target - flight.wing_pitch;
    if delta.abs() > WING_PITCH_STEP {
        delta = if delta > 0.0 {
            WING_PITCH_STEP
        } else {
            -WING_PITCH_STEP
        };
    }
    flight.wing_pitch += delta;
    let (pitch, sound) = (flight.wing_pitch, flight.wing_sound);
    if let Some(sound) = sound {
        world.set_sound_pitch(sound, pitch);
        world.set_sound_pitch(sound, pitch);
        world.set_sound_volume(sound, WING_VOLUME);
        if !world.sound_is_playing(sound) {
            world.set_sound_effect(sound, WING_SOUND);
            world.set_sound_release_policy(sound, WING_RELEASE_POLICY);
            world.play_sound(sound);
        }
    }
}

impl<W: AnimationEvaluator> Player<W> {
    /// Whether the player stands firm on a floor that allows a landing: stable, and the floor's
    /// bit 20 clear (`bafly_entrypoint_2`).
    #[must_use]
    #[doc(alias = "bafly_entrypoint_2")]
    pub fn can_land_from_flight(&self) -> bool {
        self.is_stable() && self.collision.floor_flags().0 & NO_LANDING_FLOOR == 0
    }

    /// The flight's physics by the pitch against two limits (`bafly_entrypoint_8`): with the flag 9
    /// there is no fall, no motion and no speed; at or below `lower` the terminal speed, the gravity,
    /// the speed and the climb bias blend over the last 20 degrees; above it they blend against
    /// `upper`. A contact with a displacement of the height above -1 stops the speed. The yaw is the
    /// target's.
    #[doc(alias = "bafly_entrypoint_8")]
    #[allow(clippy::too_many_arguments)]
    pub fn flight_physics(
        &mut self,
        upper: f32,
        lower: f32,
        speed: f32,
        gravity: f32,
        terminal: f32,
        top_gravity: f32,
        top_terminal: f32,
    ) {
        let height = self.pitch.get();
        self.physics.set_gravity(gravity);
        self.flight.set_climb_bias(0.0);
        let mut target_speed;
        if self.flags.get(HOVER_FLAG) != 0 {
            self.physics.set_terminal_velocity(0.0);
            self.physics.set_velocity(None);
            target_speed = 0.0;
        } else if height <= lower {
            let from = lower - 20.0;
            self.physics.set_terminal_velocity(remap_clamped(
                height,
                from,
                lower,
                terminal,
                top_terminal,
            ));
            self.physics
                .set_gravity(remap_clamped(height, from, lower, gravity, top_gravity));
            target_speed = remap_clamped(height, from, lower, speed, speed / 10.0);
            self.flight
                .set_climb_bias(remap_clamped(height, from, lower, 0.0, 0.35));
        } else {
            self.physics.set_terminal_velocity(remap_clamped(
                height,
                upper,
                upper + 10.0,
                -399.99,
                terminal,
            ));
            target_speed = remap_clamped(height, upper, upper + 40.0, 0.0, speed);
            self.flight
                .set_climb_bias(remap_clamped(height, upper, upper + 40.0, -0.25, 0.0));
        }
        let displacement = self.collision.displacement();
        if self.collision.contact() != 0 && displacement.y > -1.0 {
            target_speed = 0.0;
        }
        self.physics.set_target_yaw(self.yaw.get());
        self.physics.set_target_speed(target_speed);
    }

    /// The stick's x steers the roll and the yaw, with the yaw's speed bounded by `limit` and
    /// `rate`, a turn of `turn` degrees a frame and a roll of up to `max_roll`. The look scale of
    /// the first person scales the turn. The helper of `bafly_entrypoint_9` and
    /// `baswim_entrypoint_11` (the same calls in the same order, other constants).
    pub(super) fn steer_by_stick(&mut self, limit: f32, rate: f32, turn: f32, max_roll: f32) {
        let stick_x = self.stick.x();
        self.yaw.set_bounded_speed(limit, rate);
        self.roll
            .set_ideal(remap_clamped(stick_x, -1.0, 1.0, -max_roll, max_roll));
        let mut yaw_delta = remap_clamped(stick_x, -1.0, 1.0, turn, -turn);
        yaw_delta *= self.first_person.look_scale();
        self.yaw.set_ideal(self.yaw.ideal() + yaw_delta);
    }

    /// The stick's y sets the pitch: down goes towards 360 from `down`, up goes from 0 to `up`
    /// (`bafly_entrypoint_10`).
    #[doc(alias = "bafly_entrypoint_10")]
    pub fn pitch_by_stick(&mut self, down: f32, up: f32) {
        let stick_y = self.stick.y();
        if stick_y < 0.0 {
            self.pitch
                .set_ideal(remap_clamped(stick_y, -1.0, 0.0, down, 360.0));
        } else {
            self.pitch
                .set_ideal(remap_clamped(stick_y, 0.0, 1.0, 0.0, up));
        }
    }

    /// The pitch's rate for the flight, by the look scale (`bafly_entrypoint_20`).
    #[doc(alias = "bafly_entrypoint_20")]
    pub fn flight_pitch_rate(&mut self) {
        let input = self.first_person.look_scale();
        let scale = remap_clamped(input, 0.1, 1.0, input * input, 1.0);
        self.pitch.set_rate(500.0 * scale, 1.2);
    }

    /// The pitch's rate for the fast flight, by the look scale (`bafly_entrypoint_21`).
    #[doc(alias = "bafly_entrypoint_21")]
    pub fn fast_flight_pitch_rate(&mut self) {
        let input = self.first_person.look_scale();
        let scale = remap_clamped(input, 0.1, 1.0, input * input, 1.0);
        self.pitch.set_rate(1000.0 * scale, 2.2);
    }
}

/// The stick's x steers the roll and the yaw of the flight, faster while the button R is held
/// (`bafly_entrypoint_9`).
#[doc(alias = "bafly_entrypoint_9")]
pub fn steer_flight<W: PlayersState>(world: &mut W, player: PlayerSlot) {
    let player = world.player_mut(player);
    if player.buttons.held(ControllerButton::R) {
        player.steer_by_stick(500.0, 30.0, 6.0, 85.0);
    } else {
        player.steer_by_stick(500.0, 2.0, 3.0, 75.0);
    }
}

/// What the crash and the take-off share: the yaw away from where the last hit came from (0 when
/// the two points have the same x and z), which becomes the yaw's ideal and is applied at once.
fn launch_yaw<W: PlayersState + FlightWorld>(world: &mut W, player: PlayerSlot) -> f32 {
    let position = world.player(player).position.get();
    let origin = world.player(player).common.hit_origin();
    let yaw = yaw_towards_point(&origin, &position).unwrap_or(0.0);
    let block = &mut world.player_mut(player).yaw;
    block.set_ideal(normalize_degrees(yaw + 180.0));
    block.apply_ideal();
    yaw
}

/// The crash (mode 0) or the other launch: a shake, the animation, a step sound, a rumble, a
/// horizontal speed of 800 (400) away from where the last hit came from, a vertical speed of 800,
/// a gravity of -2200 (-1200), the flying camera and no collision of the marker
/// (`bafly_entrypoint_13`).
#[doc(alias = "bafly_entrypoint_13")]
pub fn crash_launch<W: PlayersState + FlightWorld>(
    world: &mut W,
    player: PlayerSlot,
    mode: i32,
    animation: i32,
    duration: f32,
) {
    let (gravity, speed) = if mode == 0 {
        (-2200.0, 800.0)
    } else {
        (-1200.0, 400.0)
    };
    let position = world.player(player).position.get();
    world.shake_camera_at(ShakeAxis::FORWARDS, 100.0, 0.85, &position);
    world.play_animation_once(player, animation, duration);
    world.play_step_sound(player, false);
    world.rumble(
        player,
        RumbleRequest::Fading {
            start: 1.0,
            end: 0.5,
            duration: 0.5,
        },
    );
    let yaw = launch_yaw(world, player);
    let physics = &mut world.player_mut(player).physics;
    physics.set_target_speed(speed);
    physics.set_target_yaw(yaw);
    let target_speed = physics.target_speed();
    physics.set_horizontal_velocity(yaw, target_speed);
    world.set_modes(
        player,
        PlayerAnimUpdateMode(1),
        YawUpdateMode(1),
        TurnMode(2),
        PlayerPhysicsMode(3),
    );
    let physics = &mut world.player_mut(player).physics;
    physics.set_vertical_velocity(800.0);
    physics.set_gravity(gravity);
    physics.set_terminal_velocity(-4000.0);
    world.force_camera(player, 3);
    world.set_flying_camera(player, 12.0, 10000.0, 800.0);
    world.disable_marker_collision(player);
}

/// The take-off: a shake, the animation, a step sound of the second list, a horizontal speed of 1300
/// away from where the last hit came from, a vertical speed of 400, a gravity of -1800, the flying
/// camera and no collision of the marker (`bafly_entrypoint_16`).
#[doc(alias = "bafly_entrypoint_16")]
pub fn take_off<W: PlayersState + FlightWorld>(
    world: &mut W,
    player: PlayerSlot,
    animation: i32,
    duration: f32,
) {
    let position = world.player(player).position.get();
    world.shake_camera_at(ShakeAxis::FORWARDS, 100.0, 0.85, &position);
    world.play_animation_once(player, animation, duration);
    world.play_step_sound(player, true);
    let yaw = launch_yaw(world, player);
    let physics = &mut world.player_mut(player).physics;
    physics.set_target_speed(1300.0);
    physics.set_target_yaw(yaw);
    let target_speed = physics.target_speed();
    physics.set_horizontal_velocity(yaw, target_speed);
    world.set_modes(
        player,
        PlayerAnimUpdateMode(1),
        YawUpdateMode(1),
        TurnMode(2),
        PlayerPhysicsMode(3),
    );
    let physics = &mut world.player_mut(player).physics;
    physics.set_vertical_velocity(400.0);
    physics.set_gravity(-1800.0);
    world.disable_marker_collision(player);
    world.force_camera(player, 3);
    world.set_flying_camera(player, 12.0, 10000.0, 800.0);
}

/// The next state of a launch: `done` when the animation has stopped, `stable` when the player
/// stands firm (it wins), else the state 0 (`bafly_entrypoint_14`; declared `int`, it returns
/// nothing).
#[doc(alias = "bafly_entrypoint_14")]
pub fn flight_next_state<W: PlayersState + FlightWorld>(
    world: &mut W,
    player: PlayerSlot,
    done: PlayerStateId,
    stable: PlayerStateId,
) {
    let mut next = PlayerStateId(0);
    if world.animation_stopped(player) {
        next = done;
    }
    if world.player(player).is_stable() {
        next = stable;
    }
    world.set_state(player, next);
}

/// The next state of a landing: `stable` when the player stands firm; with the animation stopped
/// and the player far above the floor or touching something, `done` instead, and the landing is
/// reported (`bafly_entrypoint_17`).
#[doc(alias = "bafly_entrypoint_17")]
pub fn landing_next_state<W: PlayersState + FlightWorld>(
    world: &mut W,
    player: PlayerSlot,
    done: PlayerStateId,
    stable: PlayerStateId,
) -> bool {
    let mut next = PlayerStateId(0);
    let mut landed = false;
    if world.player(player).is_stable() {
        next = stable;
    }
    if world.animation_stopped(player) {
        let block = world.player(player);
        if block.is_falling_far() || block.collision.contact() != 0 {
            landed = true;
            next = done;
        }
    }
    world.set_state(player, next);
    landed
}

/// Leaves the flight: the fall limits are reset, the marker collides again, the player is
/// invulnerable for a moment and the camera is let go (`bafly_entrypoint_15`; declared `int`, it
/// returns nothing).
#[doc(alias = "bafly_entrypoint_15")]
pub fn leave_flight<W: PlayersState + MovementDataAccess + FlightWorld>(
    world: &mut W,
    player: PlayerSlot,
) {
    reset_fall_limits(world, player);
    world.enable_marker_collision(player);
    world.player_mut(player).make_invulnerable_briefly();
    world.clear_forced_camera(player);
}

/// Ends a launch: the gravity is the default again and the marker collides again
/// (`bafly_entrypoint_18`).
#[doc(alias = "bafly_entrypoint_18")]
pub fn end_launch<W: PlayersState + MovementDataAccess + FlightWorld>(
    world: &mut W,
    player: PlayerSlot,
) {
    reset_gravity(world, player);
    world.enable_marker_collision(player);
}

/// Enters the first-person aim of the flight: unless the first person is active, its mode is 3
/// with the flag 0x2F, else 2, the body follows the view, and the option 4 is set when the ability
/// 0x1B is missing (`bafly_entrypoint_19`).
#[doc(alias = "bafly_entrypoint_19")]
pub fn enter_flight_first_person<W: PlayersState + FlightWorld>(world: &mut W, player: PlayerSlot) {
    if world.player(player).first_person.mode() == FirstPersonMode(3) {
        return;
    }
    if world.player(player).flags.get(FIRST_PERSON_FLAG) != 0 {
        world.set_first_person(player, FirstPersonMode(3));
    } else {
        world.set_first_person(player, FirstPersonMode(2));
    }
    world.player_mut(player).first_person.set_follows_body(1);
    if !world.ability_learned(FLIGHT_AIM_ABILITY) {
        world.player_mut(player).first_person.set_options(4, true);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_fast_flag_is_stored_as_it_comes() {
        let mut flight = Flight::default();
        flight.set_fast(7);
        assert_eq!(flight.fast(), 7);
    }

    #[test]
    fn the_climb_bias_is_stored() {
        let mut flight = Flight::default();
        flight.set_climb_bias(-0.25);
        assert_eq!(flight.climb_bias, -0.25);
    }

    #[test]
    fn the_unlimited_maps_are_the_two_balloon_maps() {
        assert_eq!(UNLIMITED_FEATHERS_MAPS, [0xE4, 0x17B]);
    }
}
