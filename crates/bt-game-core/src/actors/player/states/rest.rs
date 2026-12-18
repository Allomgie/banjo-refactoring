//! `actors::player::states::rest` (TU `bs/rest.c`, overlay `bsrest`): the pair's three rest states and
//! the five helpers about thirty families call to wrap a rest state of their own.
//!
//! The states are the "held by an external control lock" states: while a cutscene, a dialog or an
//! actor holds the player, the player stands still (the target speed 0 and, on stable ground, no
//! velocity), plays the form's animation of the lock, turns to the lock's target and, for the lock
//! that faces ([`ControlLock::FACING`]), looks through the first-person camera at the target.
//!
//! # Provenance
//!
//! - The three state tables (`D_80800910_bsrest`, `D_80800920_bsrest`, `D_80800930_bsrest`, four
//!   function pointers each: exit, enter, update, interrupt) became the three getters
//!   [`rest_locked_hook`] (`bsrest_entrypoint_4`), [`rest_waiting_hook`] (`_8`) and
//!   [`rest_listening_hook`] (`_12`) over `hook_of`. The interrupt of all three is the resident
//!   answer `func_80099B94` ([`StateAnswers::answer_interrupt`]) through [`rest_answer_interrupt`].
//! - The identical updates `_2` and `_6` are [`rest_update`], the identical exits `_3` and `_7` are
//!   [`rest_exit`]; the listening state's own update (`_10`) and exit (`_11`) are
//!   [`rest_listening_update`] and [`rest_listening_exit`]. The three updates end in the same tests
//!   (`rest_next_state`): water first, then the release.
//! - `_16` and `_18` are the helpers `_15` and `_17` with the turn on (`face_target`, tested only for
//!   not 0 in the original, is a `bool` here).
//! - The seven statics (`func_80800000_bsrest` to `func_808003FC_bsrest`) have no ELF symbol and are
//!   private helpers; the oracle reaches them through their callers.
//! - The form's animations of the three locks (`_badata_entrypoint_9`, `_10`, `_11`), the form's
//!   resting state (`_34`) and its flag that the rest turns (`_15`), the first-person control's mode
//!   (`_bafpctrl_entrypoint_4`), the player's dynamic camera and its five camera calls, the control
//!   lock and its target, the expression, the pitch and roll ideals and the alignment to the floor
//!   are services, one method per original callee ([`RestServices`]). The yaw, the physics, the
//!   animation controller and the player's flags are data and run in the port.
//!
//! # Panics
//!
//! A first-person camera call for a player without a dynamic camera panics "rest: the player has no
//! dynamic camera" (the original calls through the null pointer). The follow of the first-person
//! look reads the lock's target even when the original's answer is "none" and leaves its local
//! unwritten: that panics "rest: the first-person look has no lock target".

use super::beak_barge::AttackServices;
use super::kazooie::hook_of;
use super::walk::WalkServices;
use crate::actors::player::state_machine::DroneRequest;
use crate::actors::player::state_machine::form_data::{AnimationTable, StateAnimation};
use crate::actors::player::states::answers::StateAnswers;
use crate::actors::player::{
    ControlLock, FirstPersonMode, PlayerAnimUpdateMode, PlayerFlagId, PlayerPhysicsMode,
    PlayerSlot, PlayerStateId, PlayersState, StateHook, StateScript, TurnMode, YawUpdateMode,
};
use crate::subsystems::camera::CameraRef;
use bt_core::math::angle::yaw_towards_point;
use bt_core::math::spatial::look_rotation;
use bt_core::math::vec3::Vec3;
use bt_render::animation::controller::{Direction, PlaybackType};

/// What the rest states ask of other owners' code beside [`AttackServices`] and [`WalkServices`],
/// one method per original callee.
pub trait RestServices {
    /// `func_8009CC68`. The kind of the player's top control lock.
    fn control_lock_top(&mut self, player: PlayerSlot) -> ControlLock;
    /// `func_8009CC18`. The point the top control lock holds the player's face to; `None` when
    /// the lock has none.
    fn lock_target(&mut self, player: PlayerSlot) -> Option<Vec3>;
    /// `func_800A4CA8`. The player's dynamic camera; `None` for a player without one.
    fn dynamic_camera(&mut self, player: PlayerSlot) -> Option<CameraRef>;
    /// `func_801160DC`. Sets the camera's override.
    fn set_camera_override(&mut self, camera: CameraRef, value: i32);
    /// `func_80110BF0`. The camera enters the first person.
    fn enter_first_person(&mut self, camera: CameraRef);
    /// `func_80110C2C`. The camera leaves the first person.
    fn leave_first_person(&mut self, camera: CameraRef);
    /// `_ncba1p_entrypoint_6`. Puts the first-person camera.
    fn set_first_person_position(&mut self, camera: CameraRef, position: &Vec3);
    /// `_ncba1p_entrypoint_7`. Turns the first-person camera.
    fn set_first_person_angles(&mut self, camera: CameraRef, angles: &Vec3);
    /// `func_800F3BD0` with the anchor 5. The player's head.
    fn head_anchor(&mut self, player: PlayerSlot) -> Vec3;
    /// `_badata_entrypoint_9` (the locked table), `_10` (waiting) and `_11` (listening): the
    /// animation and its duration the player's form rests in.
    fn rest_animation(&mut self, player: PlayerSlot, table: AnimationTable) -> StateAnimation;
    /// `_badata_entrypoint_15`. Whether the player's form turns while it rests.
    fn turns_in_rest(&mut self, player: PlayerSlot) -> bool;
    /// `_badata_entrypoint_34`. The state the player's form rests in.
    fn resting_state(&mut self, player: PlayerSlot) -> PlayerStateId;
    /// `_bafpctrl_entrypoint_4`. The first-person control's mode.
    fn first_person_mode(&mut self, player: PlayerSlot) -> FirstPersonMode;
    /// `func_800A0C20`. The face's expression.
    fn expression(&mut self, player: PlayerSlot) -> i32;
    /// `func_800A0D14`. Sets the face's expression after a delay.
    fn set_expression_after(&mut self, player: PlayerSlot, expression: i32, delay: f32);
    /// `func_8009BF5C`. Sets the pitch the player turns to.
    fn set_pitch_ideal(&mut self, player: PlayerSlot, pitch: f32);
    /// `baroll_setIdeal`. Sets the roll the player turns to.
    fn set_roll_ideal(&mut self, player: PlayerSlot, roll: f32);
    /// `func_8009D3A8`. Turns the player to the floor's slope (`reversed` is the original's flag).
    fn align_to_floor(&mut self, player: PlayerSlot, reversed: bool);
}

/// The bound of the rest states' and helpers' functions.
pub trait RestBounds: PlayersState + AttackServices + WalkServices + RestServices {}

impl<W> RestBounds for W where W: PlayersState + AttackServices + WalkServices + RestServices {}

/// The state a player in the water goes to (the surface swim).
const SWIM_SURFACE_STATE: PlayerStateId = PlayerStateId(0x77);

/// The animation the rest loops (the code's immediate, not table data).
const REST_LOOP_ANIMATION: i32 = 0x50;
/// The animation the rest settles with.
const REST_SETTLE_ANIMATION: i32 = 0x5B;
/// The settle animation as the controller's animation index.
const REST_SETTLE_INDEX: i16 = 0x5B;
/// The duration the rest loop restarts with after the settling.
const REST_LOOP_DURATION: f32 = 11.4;
/// The duration the settle animation restarts with.
const SETTLE_RESTART_DURATION: f32 = 0.4;
/// The duration the settle animation starts with.
const SETTLE_START_DURATION: f32 = 0.5;
/// The expression the rest loop's start sets.
const REST_EXPRESSION: i32 = 1;
/// The delay the relaxing expression takes.
const RELAX_DELAY: f32 = 0.5;

/// The flag the first-person look of the lock sets.
const LOOK_FLAG: PlayerFlagId = PlayerFlagId(0x18);
/// The mode of the first-person control in which the camera follows.
const FIRST_PERSON_MODE_FOLLOWING: FirstPersonMode = FirstPersonMode(3);

/// The camera of a first-person call.
const NO_CAMERA: &str = "rest: the player has no dynamic camera";

/// Turns the player to the lock's target (`bsrest_entrypoint_0`): the ideal yaw towards it; a lock
/// without a target gives the camera's override 0 instead.
#[doc(alias = "bsrest_entrypoint_0")]
pub fn face_lock_target<W: RestBounds>(world: &mut W, player: PlayerSlot) {
    if world.control_lock_top(player) == ControlLock::NONE {
        return;
    }
    let position = world.position(player);
    let Some(target) = world.lock_target(player) else {
        let camera = world.dynamic_camera(player).expect(NO_CAMERA);
        world.set_camera_override(camera, 0);
        return;
    };
    if let Some(yaw) = yaw_towards_point(&position, &target) {
        world.player_mut(player).yaw.set_ideal(yaw);
    }
}

/// Stands still (`func_80800000_bsrest`): the target speed 0, and no velocity on stable ground.
#[doc(alias = "func_80800000_bsrest")]
fn come_to_rest<W: RestBounds>(world: &mut W, player: PlayerSlot) {
    world.player_mut(player).physics.set_target_speed(0.0);
    if world.is_stable(player) {
        world.player_mut(player).physics.set_velocity(None);
    }
}

/// Ends the first-person look the lock began (`func_8080003C_bsrest`): when its flag is set, the
/// flag is cleared and the camera leaves the first person.
#[doc(alias = "func_8080003C_bsrest")]
fn release_first_person_look<W: RestBounds>(world: &mut W, player: PlayerSlot) {
    if !world.player(player).flags.is_clear(LOOK_FLAG) {
        world.player_mut(player).flags.clear(LOOK_FLAG);
        let camera = world.dynamic_camera(player).expect(NO_CAMERA);
        world.leave_first_person(camera);
    }
}

/// Begins the first-person look at the lock's target (`func_80800080_bsrest`): for the facing lock
/// the flag is set, the camera enters the first person and is put at the player's head.
#[doc(alias = "func_80800080_bsrest")]
fn aim_first_person_at_lock<W: RestBounds>(world: &mut W, player: PlayerSlot) {
    let camera = world.dynamic_camera(player);
    if world.control_lock_top(player) == ControlLock::FACING {
        world.player_mut(player).flags.set(LOOK_FLAG);
        let camera = camera.expect(NO_CAMERA);
        world.enter_first_person(camera);
        let head = world.head_anchor(player);
        world.set_first_person_position(camera, &head);
    }
}

/// Keeps the first-person camera on the lock's target (`func_808000E4_bsrest`): for the facing lock
/// with the look flag set, the camera is put at the head and turned to the target.
#[doc(alias = "func_808000E4_bsrest")]
fn follow_lock_in_first_person<W: RestBounds>(world: &mut W, player: PlayerSlot) {
    let camera = world.dynamic_camera(player);
    if world.control_lock_top(player) == ControlLock::FACING
        && !world.player(player).flags.is_clear(LOOK_FLAG)
    {
        let camera = camera.expect(NO_CAMERA);
        let head = world.head_anchor(player);
        world.set_first_person_position(camera, &head);
        let head = world.head_anchor(player);
        let target = world
            .lock_target(player)
            .expect("rest: the first-person look has no lock target");
        let mut angles = Vec3::ZERO;
        look_rotation(&mut angles, &target, &head);
        world.set_first_person_angles(camera, &angles);
    }
}

/// Starts the rest animation (`func_8080020C_bsrest`): the rest loop settles (restarts the settle
/// animation, or plays it once) and sets the expression, any other animation loops; then the modes,
/// the stand and the turn to the target.
#[doc(alias = "func_8080020C_bsrest")]
fn start_rest_animation<W: RestBounds>(
    world: &mut W,
    player: PlayerSlot,
    animation: i16,
    duration: f32,
) {
    let animation = i32::from(animation);
    let settings = world.animation_settings();
    if animation == REST_LOOP_ANIMATION {
        world.set_expression(player, REST_EXPRESSION);
        match world.player(player).animation.controller().animation_id() {
            REST_LOOP_ANIMATION => {
                world
                    .player_mut(player)
                    .animation
                    .play_loop_smooth(&settings, animation, duration);
            }
            REST_SETTLE_ANIMATION => {
                let controller = world.player_mut(player).animation.controller_mut();
                controller.reset(&settings);
                controller.set_animation_index(REST_SETTLE_INDEX);
                controller.set_duration(SETTLE_RESTART_DURATION);
                controller.set_playback_type(PlaybackType::Once);
            }
            _ => {
                let this = world.player_mut(player);
                this.animation.play_once_smooth(
                    &settings,
                    REST_SETTLE_ANIMATION,
                    SETTLE_START_DURATION,
                );
                this.animation
                    .controller_mut()
                    .set_playback_type(PlaybackType::Once);
            }
        }
    } else {
        world
            .player_mut(player)
            .animation
            .play_loop_smooth(&settings, animation, duration);
    }
    world.set_modes(
        player,
        PlayerAnimUpdateMode(1),
        YawUpdateMode(1),
        TurnMode(3),
        PlayerPhysicsMode(2),
    );
    come_to_rest(world, player);
    face_lock_target(world, player);
}

/// Whether the rest is over (`func_8080032C_bsrest`): the target is faced; the settle animation
/// that has stopped restarts the rest loop when it ran forward, else the rest is over when no lock
/// holds the player; the rest loop and any other animation are over when no lock holds.
#[doc(alias = "func_8080032C_bsrest")]
fn rest_released<W: RestBounds>(world: &mut W, player: PlayerSlot) -> bool {
    face_lock_target(world, player);
    let animation = world.player(player).animation.controller().animation_id();
    match animation {
        REST_SETTLE_ANIMATION => {
            if world.player(player).animation.is_stopped() {
                if world.player(player).animation.controller().direction() == Direction::Forward {
                    let settings = world.animation_settings();
                    world.player_mut(player).animation.play_loop_smooth(
                        &settings,
                        REST_LOOP_ANIMATION,
                        REST_LOOP_DURATION,
                    );
                } else {
                    return world.control_lock_top(player) == ControlLock::NONE;
                }
            }
            false
        }
        _ => world.control_lock_top(player) == ControlLock::NONE,
    }
}

/// Relaxes the face (`func_808003FC_bsrest`): a player with an expression gets none, after half a
/// second.
#[doc(alias = "func_808003FC_bsrest")]
fn relax_expression<W: RestBounds>(world: &mut W, player: PlayerSlot) {
    if world.expression(player) != 0 {
        world.set_expression_after(player, 0, RELAX_DELAY);
    }
}

/// The state after a rest of the three updates (their shared tail): the surface swim for a player in
/// the water, then the state the form rests in or the look once the rest is released.
fn rest_next_state<W: RestBounds>(world: &mut W, player: PlayerSlot) -> PlayerStateId {
    let mut next = PlayerStateId::NONE;
    if world.in_water(player) {
        next = SWIM_SURFACE_STATE;
    }
    if rest_released(world, player) {
        next = state_after_rest(world, player);
    }
    next
}

/// The locked state's start (`bsrest_entrypoint_1`).
#[doc(alias = "bsrest_entrypoint_1")]
pub fn rest_locked_enter<W: RestBounds>(world: &mut W, player: PlayerSlot) {
    let row = world.rest_animation(player, AnimationTable::RestLocked);
    start_rest_animation(world, player, row.animation, row.duration);
}

/// The waiting state's start (`bsrest_entrypoint_5`).
#[doc(alias = "bsrest_entrypoint_5")]
pub fn rest_waiting_enter<W: RestBounds>(world: &mut W, player: PlayerSlot) {
    let row = world.rest_animation(player, AnimationTable::RestWaiting);
    start_rest_animation(world, player, row.animation, row.duration);
}

/// The listening state's start (`bsrest_entrypoint_9`): as the others, then the first-person look
/// of the facing lock begins.
#[doc(alias = "bsrest_entrypoint_9")]
pub fn rest_listening_enter<W: RestBounds>(world: &mut W, player: PlayerSlot) {
    let row = world.rest_animation(player, AnimationTable::RestListening);
    start_rest_animation(world, player, row.animation, row.duration);
    aim_first_person_at_lock(world, player);
}

/// A frame of the locked and the waiting state (`bsrest_entrypoint_2` and `_6`, identical).
#[doc(alias = "bsrest_entrypoint_2")]
#[doc(alias = "bsrest_entrypoint_6")]
pub fn rest_update<W: RestBounds>(world: &mut W, player: PlayerSlot) {
    let next = rest_next_state(world, player);
    world.set_state(player, next);
}

/// A frame of the listening state (`bsrest_entrypoint_10`): the first-person look follows the target
/// first.
#[doc(alias = "bsrest_entrypoint_10")]
pub fn rest_listening_update<W: RestBounds>(world: &mut W, player: PlayerSlot) {
    follow_lock_in_first_person(world, player);
    let next = rest_next_state(world, player);
    world.set_state(player, next);
}

/// The end of the locked and the waiting state (`bsrest_entrypoint_3` and `_7`, identical).
#[doc(alias = "bsrest_entrypoint_3")]
#[doc(alias = "bsrest_entrypoint_7")]
pub fn rest_exit<W: RestBounds>(world: &mut W, player: PlayerSlot) {
    relax_expression(world, player);
}

/// The end of the listening state (`bsrest_entrypoint_11`): the face relaxes and the first-person
/// look ends.
#[doc(alias = "bsrest_entrypoint_11")]
pub fn rest_listening_exit<W: RestBounds>(world: &mut W, player: PlayerSlot) {
    relax_expression(world, player);
    release_first_person_look(world, player);
}

/// The interrupt of the three states (`func_80099B94`, the entry of their tables).
#[doc(alias = "func_80099B94")]
pub fn rest_answer_interrupt<W: RestBounds>(world: &mut W, player: PlayerSlot) {
    <W as StateAnswers>::answer_interrupt(world, player);
}

/// The locked state's table (`D_80800910_bsrest`, `bsrest_entrypoint_4`): the hook of a script.
#[doc(alias = "bsrest_entrypoint_4")]
#[must_use]
pub fn rest_locked_hook<W: RestBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        rest_exit::<W>,
        rest_locked_enter::<W>,
        rest_update::<W>,
        rest_answer_interrupt::<W>,
    )
}

/// The waiting state's table (`D_80800920_bsrest`, `bsrest_entrypoint_8`): the hook of a script.
#[doc(alias = "bsrest_entrypoint_8")]
#[must_use]
pub fn rest_waiting_hook<W: RestBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        rest_exit::<W>,
        rest_waiting_enter::<W>,
        rest_update::<W>,
        rest_answer_interrupt::<W>,
    )
}

/// The listening state's table (`D_80800930_bsrest`, `bsrest_entrypoint_12`): the hook of a script.
#[doc(alias = "bsrest_entrypoint_12")]
#[must_use]
pub fn rest_listening_hook<W: RestBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        rest_listening_exit::<W>,
        rest_listening_enter::<W>,
        rest_listening_update::<W>,
        rest_answer_interrupt::<W>,
    )
}

/// The state a rest is left for (`bsrest_entrypoint_13`): the look when the first-person control
/// follows (mode 3), else the state the player's form rests in.
#[doc(alias = "bsrest_entrypoint_13")]
#[must_use]
pub fn state_after_rest<W: RestBounds>(world: &mut W, player: PlayerSlot) -> PlayerStateId {
    if world.first_person_mode(player) == FIRST_PERSON_MODE_FOLLOWING {
        world.drone_state(player, DroneRequest::Look)
    } else {
        world.resting_state(player)
    }
}

/// Leaves a rest of a family's own (`bsrest_entrypoint_14`): the pitch and the roll turn to 0 and
/// the first-person look ends.
#[doc(alias = "bsrest_entrypoint_14")]
pub fn leave_rest<W: RestBounds>(world: &mut W, player: PlayerSlot) {
    world.set_pitch_ideal(player, 0.0);
    world.set_roll_ideal(player, 0.0);
    release_first_person_look(world, player);
}

/// Enters a rest of a family's own (`bsrest_entrypoint_15`): the form's animation of the lock plays
/// (the locked one for lock 1, the waiting one for 3, the listening one for every other) unless it
/// is 0, then the pose follows; `face_target` turns the player to the lock's target.
#[doc(alias = "bsrest_entrypoint_15")]
pub fn enter_rest_with<W: RestBounds>(world: &mut W, player: PlayerSlot, face_target: bool) {
    let table = match world.control_lock_top(player) {
        ControlLock::LOCKED => AnimationTable::RestLocked,
        ControlLock::WAITING => AnimationTable::RestWaiting,
        _ => AnimationTable::RestListening,
    };
    let row = world.rest_animation(player, table);
    if row.animation != 0 {
        let settings = world.animation_settings();
        world.player_mut(player).animation.play_loop_smooth(
            &settings,
            i32::from(row.animation),
            row.duration,
        );
    }
    enter_rest_pose_with(world, player, face_target);
}

/// [`enter_rest_with`] with the turn on (`bsrest_entrypoint_16`).
#[doc(alias = "bsrest_entrypoint_16")]
pub fn enter_rest<W: RestBounds>(world: &mut W, player: PlayerSlot) {
    enter_rest_with(world, player, true);
}

/// The pose of a rest of a family's own (`bsrest_entrypoint_17`): the modes, the stand and the
/// first-person look; `face_target` turns the player to the lock's target.
#[doc(alias = "bsrest_entrypoint_17")]
pub fn enter_rest_pose_with<W: RestBounds>(world: &mut W, player: PlayerSlot, face_target: bool) {
    world.set_modes(
        player,
        PlayerAnimUpdateMode(1),
        YawUpdateMode(1),
        TurnMode(3),
        PlayerPhysicsMode(2),
    );
    come_to_rest(world, player);
    aim_first_person_at_lock(world, player);
    if face_target {
        face_lock_target(world, player);
    }
}

/// [`enter_rest_pose_with`] with the turn on (`bsrest_entrypoint_18`).
#[doc(alias = "bsrest_entrypoint_18")]
pub fn enter_rest_pose<W: RestBounds>(world: &mut W, player: PlayerSlot) {
    enter_rest_pose_with(world, player, true);
}

/// A frame of a rest of a family's own (`bsrest_entrypoint_19`): with `face_target` the player
/// faces the lock's target (and turns to the floor when its form turns in the rest), else the
/// camera's override is 0; the first-person look follows; the answer is whether no lock holds the
/// player any more.
#[doc(alias = "bsrest_entrypoint_19")]
#[must_use]
pub fn update_rest_with<W: RestBounds>(
    world: &mut W,
    player: PlayerSlot,
    face_target: bool,
) -> bool {
    if face_target {
        face_lock_target(world, player);
        if world.turns_in_rest(player) {
            world.align_to_floor(player, false);
        }
    } else {
        let camera = world.dynamic_camera(player).expect(NO_CAMERA);
        world.set_camera_override(camera, 0);
    }
    follow_lock_in_first_person(world, player);
    world.control_lock_top(player) == ControlLock::NONE
}

/// [`update_rest_with`] with the turn on (`bsrest_entrypoint_20`).
#[doc(alias = "bsrest_entrypoint_20")]
#[must_use]
pub fn update_rest<W: RestBounds>(world: &mut W, player: PlayerSlot) -> bool {
    update_rest_with(world, player, true)
}

#[cfg(test)]
mod tests;
