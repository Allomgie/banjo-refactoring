//! `actors::player::states::timeout` (TU `bs/timeout.c`, overlay `bstimeout`): the player's states after a
//! timed challenge ran out. Two states: the time-out proper (0x53), in which the player turns away, the
//! camera takes its death view, a jingle plays and the player is warped back to the stored return map as
//! its animation ends, and the time-out's wait (0x0D), the same without the animation: the player idles
//! and the warp comes 2.9 seconds after entering (step timer 0).
//!
//! Neither state has a memory of its own. Each state's interrupt hook is the shared deferring answer
//! (`func_80099AA8`): [`timeout_interrupt`] and [`timeout_wait_interrupt`] are two thin hooks over it, one
//! per row of the original's table.
//!
//! Equivalence decisions:
//! - The two updates request no state; the warp (`func_800A05DC`) is the only thing they ask for, after the timer's decrement as in the original.
//! - `func_800A0110` (the look animation, in the wait's enter), `func_800951B4` (both eyes open) and
//!   `func_800A4E30` (the forced camera cleared) are K&R calls without the player in the original (the
//!   register still holds it): the port passes the player.
//! - The wait's step timer is stored as the bits `0x4039999A` of an `int` (the float 2.9).
//! - The functions with an `int` result and no `return` (`bstimeout_entrypoint_5`, `_6`) hand no result to
//!   their caller; the port returns nothing.

use crate::actors::player::appearance::animation::AnimationBounds;
use crate::actors::player::{
    PlayerAnimUpdateMode, PlayerPhysicsMode, PlayerSlot, StateHook, StateScript, StepTimerId,
    TurnMode, YawUpdateMode,
};
use crate::subsystems::camera::CameraRef;
use bt_render::animation::controller::PlaybackType;

/// The animation of the time-out state, played once.
const TIMEOUT_ANIMATION: i32 = 0x77;
/// The duration of the time-out animation, in seconds.
const TIMEOUT_DURATION: f32 = 3.2;
/// The camera type the death view forces.
const DEATH_CAMERA: u8 = 10;
/// The yaw the player turns away from the view by, in degrees.
const TURN_AWAY_DEGREES: f32 = 35.0;
/// The height of the death camera.
const DEATH_CAMERA_HEIGHT: f32 = 80.0;
/// The music track the time-out starts when no other plays.
const TIMEOUT_TRACK: i32 = 0x17;
/// The face's expression of the time-out.
const TIMEOUT_EXPRESSION: i32 = 1;
/// The animation marks of the time-out state, as fractions of the animation.
const EYES_CLOSE_MARK: f32 = 0.0625;
const VOICE_MARK: f32 = 0.18;
const EYES_OPEN_MARK: f32 = 0.8421;
const RETURN_MARK: f32 = 0.84;
/// The voice of the time-out and its volume.
const TIMEOUT_VOICE: i32 = 0x3EB;
const TIMEOUT_VOICE_VOLUME: i32 = 18000;
/// The duration the eyes open in, in seconds.
const EYES_OPEN_DURATION: f32 = 0.3;
/// The step timer of the wait and the time it starts at, in seconds.
const WAIT_TIMER: StepTimerId = StepTimerId(0);
const WAIT_SECONDS: f32 = 2.9;

/// What the time-outs ask of other owners' code: one method per original callee that is not a block of the
/// player. A narrow trait of this unit.
pub trait TimeoutServices {
    /// `func_8009FFD8`. Sets the animation's, the yaw's, the turn's and the physics' mode at once.
    fn set_modes(
        &mut self,
        player: PlayerSlot,
        animation: PlayerAnimUpdateMode,
        yaw: YawUpdateMode,
        turn: TurnMode,
        physics: PlayerPhysicsMode,
    );
    /// `func_800A4DA4`. Forces a camera type.
    fn force_camera(&mut self, player: PlayerSlot, mode: u8);
    /// `func_800A4E30`. Clears the forced camera.
    fn clear_forced_camera(&mut self, player: PlayerSlot);
    /// `func_8009F308`. The yaw from the player to its camera's view.
    fn yaw_to_view(&mut self, player: PlayerSlot) -> f32;
    /// `func_800A4CA8`. The dynamic camera of the player's view.
    fn dynamic_camera_of(&mut self, player: PlayerSlot) -> Option<CameraRef>;
    /// `_ncbadie_entrypoint_3`. The height the death camera keeps from the player.
    fn set_death_camera_height(&mut self, camera: Option<CameraRef>, height: f32);
    /// `func_800FC6B0`. Starts a music track unless a track plays.
    fn start_track_if_free(&mut self, track: i32);
    /// `func_800FC7C4`. Stops every music track.
    fn stop_all_tracks(&mut self);
    /// `func_8009DF18`. A sound on the voice source at a pitch and a volume.
    fn play_voice_with_volume(&mut self, player: PlayerSlot, sound: i32, pitch: f32, volume: i32);
    /// `func_8008E944`. Takes the player's marker out of the collisions.
    fn disable_marker_collision(&mut self, player: PlayerSlot);
    /// `func_800A05DC`. Returns the player to the map of the return point.
    fn return_to_map(&mut self, player: PlayerSlot);
    /// `func_800A0110`. Plays the animation of the look the player's form has, over its duration (the
    /// original is called with the controller only, \[D\]).
    fn apply_look_animation(&mut self, player: PlayerSlot);
    /// `func_80099AA8`. The interrupt hook of the states that take none now: some codes are queued, some
    /// answered, the rest ignored.
    fn answer_interrupt_later(&mut self, player: PlayerSlot);
}

/// The bound of the time-out states: the animation and the time-outs' services.
pub trait TimeoutBounds: AnimationBounds + TimeoutServices {}

impl<W> TimeoutBounds for W where W: AnimationBounds + TimeoutServices {}

/// The row of a state: the exit, the enter, the update and the interrupt hook.
fn row<W>(
    script: StateScript,
    exit: StateHook<W>,
    enter: StateHook<W>,
    update: StateHook<W>,
    interrupt: StateHook<W>,
) -> Option<StateHook<W>> {
    match script {
        StateScript::Exit => Some(exit),
        StateScript::Enter => Some(enter),
        StateScript::Update => Some(update),
        StateScript::Interrupt => Some(interrupt),
    }
}

/// The part of the two enters that turns the camera's death view on: the forced camera, the yaw away from
/// the view, the camera's height and the track.
fn start_death_view<W: TimeoutBounds>(world: &mut W, player: PlayerSlot) {
    world.force_camera(player, DEATH_CAMERA);
    let yaw = world.yaw_to_view(player) + TURN_AWAY_DEGREES;
    world.player_mut(player).yaw.set_ideal(yaw);
    let camera = world.dynamic_camera_of(player);
    world.set_death_camera_height(camera, DEATH_CAMERA_HEIGHT);
    world.start_track_if_free(TIMEOUT_TRACK);
}

// ================================================================== the time-out (0x53)

/// The time-out's enter (`bstimeout_entrypoint_0`): the animation once, the modes, no speed, the death view,
/// the expression and the marker out of the collisions.
#[doc(alias = "bstimeout_entrypoint_0")]
pub fn timeout_enter<W: TimeoutBounds>(world: &mut W, player: PlayerSlot) {
    let settings = *world.animation_settings();
    world.player_mut(player).animation.play_once_smooth(
        &settings,
        TIMEOUT_ANIMATION,
        TIMEOUT_DURATION,
    );
    world.set_modes(
        player,
        PlayerAnimUpdateMode::NORMAL,
        YawUpdateMode(1),
        TurnMode(3),
        PlayerPhysicsMode(2),
    );
    world.player_mut(player).physics.set_target_speed(0.0);
    start_death_view(world, player);
    world
        .player_mut(player)
        .appearance
        .set_expression(TIMEOUT_EXPRESSION);
    world.disable_marker_collision(player);
}

/// Whether the animation passed a mark in this frame (`anctrl_isAt`).
fn animation_passed<W: TimeoutBounds>(world: &mut W, player: PlayerSlot, mark: f32) -> bool {
    world.player(player).animation.controller().has_passed(mark)
}

/// The time-out's update (`bstimeout_entrypoint_1`): the eyes close, the voice, the eyes open and the
/// warp back to the return map, each as the animation passes its mark (the marks are tested one after the
/// other, so more than one can fire in a frame).
#[doc(alias = "bstimeout_entrypoint_1")]
pub fn timeout_update<W: TimeoutBounds>(world: &mut W, player: PlayerSlot) {
    if animation_passed(world, player, EYES_CLOSE_MARK) {
        world.player_mut(player).eye_blink.close_eyes();
    }
    if animation_passed(world, player, VOICE_MARK) {
        world.play_voice_with_volume(player, TIMEOUT_VOICE, 1.0, TIMEOUT_VOICE_VOLUME);
    }
    if animation_passed(world, player, EYES_OPEN_MARK) {
        let eyes = &mut world.player_mut(player).eye_blink;
        eyes.open(0, EYES_OPEN_DURATION);
        eyes.open(1, EYES_OPEN_DURATION);
    }
    if animation_passed(world, player, RETURN_MARK) {
        world.return_to_map(player);
    }
}

/// The time-out's exit (`bstimeout_entrypoint_2`): the eyes open, the forced camera off.
#[doc(alias = "bstimeout_entrypoint_2")]
pub fn timeout_exit<W: TimeoutBounds>(world: &mut W, player: PlayerSlot) {
    world.player_mut(player).eye_blink.open_eyes();
    world.clear_forced_camera(player);
}

/// The time-out's interrupt (`func_80099AA8`): the deferring answer, the one thin hook of the row.
#[doc(alias = "func_80099AA8")]
pub fn timeout_interrupt<W: TimeoutBounds>(world: &mut W, player: PlayerSlot) {
    world.answer_interrupt_later(player);
}

/// The time-out's row (`bstimeout_entrypoint_3`): the exit, the enter, the update and the interrupt hook.
#[doc(alias = "bstimeout_entrypoint_3")]
pub fn timeout_hook<W: TimeoutBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        timeout_exit,
        timeout_enter,
        timeout_update,
        timeout_interrupt,
    )
}

// ================================================================== the time-out's wait (0x0D)

/// The wait's enter (`bstimeout_entrypoint_4`): the look animation in a loop, the modes, no speed, the
/// death view, the marker kept in the collisions, and the step timer 0 at 2.9 seconds.
#[doc(alias = "bstimeout_entrypoint_4")]
pub fn timeout_wait_enter<W: TimeoutBounds>(world: &mut W, player: PlayerSlot) {
    let settings = *world.animation_settings();
    world
        .player_mut(player)
        .animation
        .controller_mut()
        .reset(&settings);
    world.apply_look_animation(player);
    let controller = world.player_mut(player).animation.controller_mut();
    controller.set_playback_type(PlaybackType::Loop);
    controller.start();
    world.set_modes(
        player,
        PlayerAnimUpdateMode::NORMAL,
        YawUpdateMode(1),
        TurnMode(3),
        PlayerPhysicsMode(7),
    );
    world.player_mut(player).physics.set_target_speed(0.0);
    start_death_view(world, player);
    world.disable_marker_collision(player);
    world
        .player_mut(player)
        .step_timers
        .set(WAIT_TIMER, WAIT_SECONDS);
}

/// The wait's update (`bstimeout_entrypoint_5`): the warp back to the return map when the timer has run
/// down.
#[doc(alias = "bstimeout_entrypoint_5")]
pub fn timeout_wait_update<W: TimeoutBounds>(world: &mut W, player: PlayerSlot) {
    let delta = world.frame_delta();
    if world
        .player_mut(player)
        .step_timers
        .count_down(WAIT_TIMER, delta)
    {
        world.return_to_map(player);
    }
}

/// The wait's exit (`bstimeout_entrypoint_6`): the expression back to 0, the forced camera off, the music
/// stopped.
#[doc(alias = "bstimeout_entrypoint_6")]
pub fn timeout_wait_exit<W: TimeoutBounds>(world: &mut W, player: PlayerSlot) {
    world.player_mut(player).appearance.set_expression(0);
    world.clear_forced_camera(player);
    world.stop_all_tracks();
}

/// The wait's interrupt (`func_80099AA8`): the deferring answer, the row's second thin hook.
#[doc(alias = "func_80099AA8")]
pub fn timeout_wait_interrupt<W: TimeoutBounds>(world: &mut W, player: PlayerSlot) {
    world.answer_interrupt_later(player);
}

/// The wait's row (`bstimeout_entrypoint_7`): the exit, the enter, the update and the interrupt hook.
#[doc(alias = "bstimeout_entrypoint_7")]
pub fn timeout_wait_hook<W: TimeoutBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        timeout_wait_exit,
        timeout_wait_enter,
        timeout_wait_update,
        timeout_wait_interrupt,
    )
}

#[cfg(test)]
mod tests;
