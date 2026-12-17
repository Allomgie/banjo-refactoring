//! `actors::player::states::walk` (TU `bs/walk.c`, overlay `bswalk`): the pair's five walking
//! states: creep (0x1F), walk (0x02), fast walk (0x03), run (0x04) and the walk on sticky ground
//! (0x7A), with their state tables, and the three functions other families call: the speed step
//! ([`apply_walk_speed`]), the fastest walk ([`walk_max_speed`]) and the animation by speed
//! ([`choose_walk_animation`]).
//!
//! Equivalence decisions:
//! - The walk on sticky ground takes a part of the stick's zone as its speed: when the player is
//!   on the material of `func_8008DE24` and stable, the target speed is 0 in the dead zone and
//!   else the stick's distance interpolated over 30 to 150; otherwise one of the five zones'
//!   bands. The stick's zone is a closed enum of five values (the update stores literals), so
//!   the original's `switch` without a default has no arm for "a zone above 4".
//! - The tail every update ends in is `walk_tail` (the original's five copies are equal from the
//!   fall on); it returns `WalkDecision::Swapped` where the original returns after the duo's
//!   swap without a `set_state`, else the state to ask for. The first-person test comes before
//!   the tail in the creep, the walk, the fast walk and the sticky walk, and inside the zone's
//!   arms in the run (the plan's O7), so the tail starts after it.
//! - The scratch float 0 (+0x16C) is the "grace": the time that must pass after the start of
//!   the fast walk or the run before the next slower state may begin
//!   ([`start_walk_grace`], [`count_down_walk_grace`], [`walk_grace_over`]).
//! - Every state table (`D_80801520_bswalk` to `D_80801560_bswalk`) is a getter: [`creep_hook`],
//!   [`walk_hook`], [`walk_fast_hook`], [`run_hook`], [`walk_sticky_hook`]. The interrupt entry of
//!   the first four is `func_8009AB78` ([`WalkServices::answer_interrupt_carrying`]), the sticky
//!   walk's the default answer `func_80099B94` ([`AttackServices::answer_interrupt`]).
//! - `_bswalk_entrypoint_8` and `_12` (the walk's and the fast walk's exits) are equal and are
//!   one item, [`walk_exit`].
//! - The services of other owners that [`AttackServices`] does not name are the methods of
//!   [`WalkServices`], one per original callee; the doc of each names the original. The player's
//!   own blocks (the stick, the physics, the yaw, the pitch, the roll, the animation, the
//!   scratch floats and the state machine's previous state) are used directly.

use super::beak_barge::AttackServices;
use super::kazooie::hook_of;
use crate::actors::player::input::stick::StickZone;
use crate::actors::player::state_machine::{DroneRequest, StateScratch};
use crate::actors::player::{
    PlayerAnimUpdateMode, PlayerPhysicsMode, PlayerSlot, PlayerStateId, PlayersState, StateHook,
    StateScript, TurnMode, YawUpdateMode,
};
use bt_core::math::scalar::{lerp, max_f32, remap_clamped};
use bt_input::mapping::ControllerButton;
use bt_render::animation::controller::PlaybackType;

/// What the walking states ask of other owners' code beside [`AttackServices`] (one method per
/// original callee; the verification adapter answers each by a stub at the callee's address).
pub trait WalkServices {
    /// `func_800A2EDC`. The volume of the footsteps.
    fn set_footsteps_volume(&mut self, player: PlayerSlot, volume: f32);
    /// `func_800A2CE8`. A step of a kind at an animation frame.
    fn step_at_frame(&mut self, player: PlayerSlot, frame: f32, kind: i8);
    /// `_badust_entrypoint_3`. A puff of dust along a yaw at a speed.
    fn puff_at(&mut self, player: PlayerSlot, yaw: f32, speed: f32);
    /// `func_8009D2F0`. The ideal pitch and roll from the floor's slope, the tilt scaled.
    fn align_to_floor_scaled(&mut self, player: PlayerSlot, reversed: bool, scale: f32);
    /// `func_8008E0E8`. Whether the pair is split and nothing rides in the backpack.
    fn apart_and_backpack_free(&mut self, player: PlayerSlot) -> bool;
    /// `_bapackctrl_entrypoint_5`. How the backpack hangs (0 to 5).
    fn set_backpack_pose(&mut self, player: PlayerSlot, pose: u32);
    /// `bainput_should_enter_first_person`. Whether the first person is asked for.
    fn wants_first_person(&mut self, player: PlayerSlot) -> bool;
    /// `func_8008DD04`. Whether the player is high above a floor it does not stand on.
    fn is_falling_far(&mut self, player: PlayerSlot) -> bool;
    /// `func_8008DE24`. Whether the player is on the material of the sticky ground.
    fn on_sticky_material(&mut self, player: PlayerSlot) -> bool;
    /// `func_8008E148`. Whether a slide is requested.
    fn slip_requested(&mut self, player: PlayerSlot) -> bool;
    /// `func_8008E1A0`. Whether the surface under the player is of the kind 0x18.
    fn on_surface_kind(&mut self, player: PlayerSlot) -> bool;
    /// `func_8008D714`. Whether the duo block has a meeting point and the pair is together.
    fn duo_meeting_and_together(&mut self, player: PlayerSlot) -> bool;
    /// `func_8008D790`. Whether the player is ready for the pair's move.
    fn ready_for_duo(&mut self, player: PlayerSlot) -> bool;
    /// `_baduo_entrypoint_12`. The shoes off and the swap of the pair.
    fn take_off_shoes_and_swap(&mut self, player: PlayerSlot);
    /// `func_800A02DC`. The state the player's flags ask for instead of `state`.
    fn state_from_flags(&mut self, player: PlayerSlot, state: PlayerStateId) -> PlayerStateId;
    /// `func_800A04F4` (`in_air`) and `func_800A055C` (not): the state a press of the attack
    /// button starts; `state` where none.
    fn attack_state(
        &mut self,
        player: PlayerSlot,
        state: PlayerStateId,
        in_air: bool,
    ) -> PlayerStateId;
    /// `_badrone_entrypoint_24` ([`DroneRequest::Look`]) and `_badrone_entrypoint_25`
    /// ([`DroneRequest::Slide`]): the drone state for a request. Redeclares
    /// `StateMachineWorld::drone_state`.
    fn drone_state(&mut self, player: PlayerSlot, request: DroneRequest<'_>) -> PlayerStateId;
    /// `func_8009AB78`. The answer of an interrupt of a state that can carry.
    fn answer_interrupt_carrying(&mut self, player: PlayerSlot);
}

/// The bound of the walking states' functions.
pub trait WalkBounds: PlayersState + AttackServices + WalkServices {}

impl<W> WalkBounds for W where W: PlayersState + AttackServices + WalkServices {}

/// What the shared tail of an update decided.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum WalkDecision {
    /// Ask for this state (the original's `bs_setState`).
    Next(PlayerStateId),
    /// The duo's swap ran: the original returns without asking for a state.
    Swapped,
}

/// The states (the numbers are the original's).
const IDLE_STATE: PlayerStateId = PlayerStateId(0x01);
pub const WALK_STATE: PlayerStateId = PlayerStateId(0x02);
pub const FAST_WALK_STATE: PlayerStateId = PlayerStateId(0x03);
pub const RUN_STATE: PlayerStateId = PlayerStateId(0x04);
const CROUCH_STATE: PlayerStateId = PlayerStateId(0x07);
pub const TURN_AROUND_STATE: PlayerStateId = PlayerStateId(0x0C);
pub const CREEP_STATE: PlayerStateId = PlayerStateId(0x1F);
const WATER_STATE: PlayerStateId = PlayerStateId(0x2D);
const FALL_STATE: PlayerStateId = PlayerStateId(0x2F);
pub const STICKY_STATE: PlayerStateId = PlayerStateId(0x7A);
const MEETING_STATE: PlayerStateId = PlayerStateId(0xB8);

/// The walk's animations (the index of the controller).
const CREEP_ANIMATION: i16 = 2;
const WALK_ANIMATION: i16 = 3;
const RUN_ANIMATION: i16 = 12;
const STICKY_ANIMATION: i32 = 0xB;

/// The target speed above which the attack button starts the running attack.
const RUNNING_ATTACK_SPEED: f32 = 225.0;
/// The speed above which a turn round starts the turn state.
const TURN_AROUND_SPEED: f32 = 125.0;
/// The time (seconds) the grace of the fast walk and the run lasts.
const GRACE_TIME: f32 = 0.3;

/// The speed step of every walking state (`func_80800000_bswalk`, `bswalk_entrypoint_1`): the
/// target speed from the stick's zone and the position in it; on sticky ground, when stable, 0
/// in the dead zone and else the stick's distance over 30 to 150.
#[doc(alias = "func_80800000_bswalk")]
#[doc(alias = "bswalk_entrypoint_1")]
pub fn apply_walk_speed<W: WalkBounds>(world: &mut W, player: PlayerSlot) {
    let this = world.player(player);
    let position = this.stick.zone_position();
    let zone = this.stick.zone();
    if world.on_sticky_material(player) && world.is_stable(player) {
        let this = world.player_mut(player);
        let speed = if zone == StickZone::Dead {
            0.0
        } else {
            lerp(this.stick.distance(), 30.0, 150.0)
        };
        this.physics.set_target_speed(speed);
        return;
    }
    let speed = match zone {
        StickZone::Dead => 0.0,
        StickZone::First => lerp(position, 30.0, 80.0),
        StickZone::Second => lerp(position, 80.0, 150.0),
        StickZone::Third => lerp(position, 150.0, 225.0),
        StickZone::Fourth => lerp(position, 225.0, 500.0),
    };
    world.player_mut(player).physics.set_target_speed(speed);
}

/// The fastest walk (`bswalk_entrypoint_0`), asked by the player's API (`func_800F58A0`).
#[doc(alias = "bswalk_entrypoint_0")]
#[doc(alias = "func_800F58A0")]
#[must_use]
pub fn walk_max_speed<W: WalkBounds>(_world: &mut W, _player: PlayerSlot) -> f32 {
    500.0
}

/// The walk's animation for a speed (`bswalk_entrypoint_22`): the walk below 150, else the run
/// (also for a speed that is not a number).
#[doc(alias = "bswalk_entrypoint_22")]
pub fn choose_walk_animation<W: WalkBounds>(world: &mut W, player: PlayerSlot, speed: f32) {
    let this = world.player_mut(player);
    if speed < 150.0 {
        this.start_walk_animation(3, 80.0, 150.0, 1.3, 0.6);
    } else {
        this.start_walk_animation(12, 225.0, 500.0, 0.54, 0.44);
    }
}

/// The animation's duration scale (`func_8080016C_bswalk`): on the surface kind 0x18 the speed
/// ratio scaled into 0.5 to 0.9, else 1.
#[doc(alias = "func_8080016C_bswalk")]
pub fn scale_walk_animation<W: WalkBounds>(world: &mut W, player: PlayerSlot) {
    let scale = if world.on_surface_kind(player) {
        let ratio = world.player(player).physics.speed_ratio();
        remap_clamped(ratio, 0.0, 1.0, 0.5, 0.9)
    } else {
        1.0
    };
    world.player_mut(player).animation.set_duration_scale(scale);
}

/// Starts the grace: the scratch float 0 is set (`func_808001D8_bswalk`).
#[doc(alias = "func_808001D8_bswalk")]
pub fn start_walk_grace(scratch: &mut StateScratch, time: f32) {
    scratch.floats[0] = time;
}

/// Counts the grace down by the frame's time, not below 0 (`func_808001E4_bswalk`).
#[doc(alias = "func_808001E4_bswalk")]
pub fn count_down_walk_grace(scratch: &mut StateScratch, delta: f32) {
    scratch.floats[0] = max_f32(0.0, scratch.floats[0] - delta);
}

/// Whether the grace is over: the scratch float 0 is 0 (`func_80800220_bswalk`).
#[doc(alias = "func_80800220_bswalk")]
#[must_use]
pub fn walk_grace_over(scratch: &StateScratch) -> bool {
    scratch.floats[0] == 0.0
}

/// The state a press of the attack button starts (`func_80800248_bswalk`): above the target
/// speed 225 the one asked for in the air, else the one on the ground; `next` where the
/// button is not pressed.
#[doc(alias = "func_80800248_bswalk")]
pub fn attack_from_walk<W: WalkBounds>(
    world: &mut W,
    player: PlayerSlot,
    next: PlayerStateId,
) -> PlayerStateId {
    if !world.button_pressed(player, ControllerButton::B) {
        return next;
    }
    let running = world.player(player).physics.target_speed() > RUNNING_ATTACK_SPEED;
    world.attack_state(player, next, running)
}

/// The tail every update ends in, from the far fall on: Z held, the attack button, A (the jump,
/// and at target speed 0 the duo's meeting or swap when `duo_test`), a requested slide and the
/// water; the state the player's flags then ask for. [`WalkDecision::Swapped`] where the swap
/// ran.
fn walk_tail<W: WalkBounds>(
    world: &mut W,
    player: PlayerSlot,
    next: PlayerStateId,
    duo_test: bool,
) -> WalkDecision {
    let mut next = next;
    if world.is_falling_far(player) {
        next = FALL_STATE;
    }
    if world.button_held(player, ControllerButton::Z) {
        next = CROUCH_STATE;
    }
    next = attack_from_walk(world, player, next);
    if world.button_pressed(player, ControllerButton::A) {
        next = world.jump_state(player);
        if duo_test && world.player(player).physics.target_speed() == 0.0 {
            if world.duo_meeting_and_together(player) {
                next = MEETING_STATE;
            } else if world.ready_for_duo(player) {
                world.take_off_shoes_and_swap(player);
                return WalkDecision::Swapped;
            }
        }
    }
    if world.slip_requested(player) {
        next = world.drone_state(player, DroneRequest::Slide);
    }
    if world.in_water(player) {
        next = WATER_STATE;
    }
    WalkDecision::Next(world.state_from_flags(player, next))
}

/// Asks for the state the tail decided on.
fn finish<W: WalkBounds>(world: &mut W, player: PlayerSlot, decision: WalkDecision) {
    match decision {
        WalkDecision::Next(state) => world.set_state(player, state),
        WalkDecision::Swapped => {}
    }
}

/// Holds the yaw where it is while the stick rests (the creep's and the walk's updates).
fn hold_yaw_at_rest<W: WalkBounds>(world: &mut W, player: PlayerSlot) {
    let this = world.player_mut(player);
    if this.stick.distance() == 0.0 {
        let yaw = this.yaw.get();
        this.yaw.set_ideal(yaw);
    }
}

/// The animation's start time of an enter: the timer of the animation that plays now when the
/// previous state is one of `picks_up`, else 0.
fn start_phase<W: WalkBounds>(world: &W, player: PlayerSlot, picks_up: &[PlayerStateId]) -> f32 {
    let this = world.player(player);
    if picks_up.contains(&this.state.previous) {
        this.animation.timer()
    } else {
        0.0
    }
}

/// The modes, the duration range and the speed range every walking enter sets after the
/// animation starts.
fn set_walk_modes<W: WalkBounds>(world: &mut W, player: PlayerSlot) {
    world.set_modes(
        player,
        PlayerAnimUpdateMode::SCALE_TO_HORIZONTAL_SPEED,
        YawUpdateMode(1),
        TurnMode(1),
        PlayerPhysicsMode(2),
    );
    world
        .player_mut(player)
        .animation
        .set_duration_range(0.3, 1.5);
}

/// The backpack's pose of an enter (2) or an exit (3) when the pair is split and the backpack is
/// free.
fn set_pose_if_free<W: WalkBounds>(world: &mut W, player: PlayerSlot, pose: u32) {
    if world.apart_and_backpack_free(player) {
        world.set_backpack_pose(player, pose);
    }
}

/// The creep's enter (`bswalk_entrypoint_3`): the animation from the walk's timer when the walk
/// comes before (else from 0), the modes and ranges, the zones, the footsteps' volume and the
/// backpack's pose.
#[doc(alias = "bswalk_entrypoint_3")]
pub fn creep_enter<W: WalkBounds>(world: &mut W, player: PlayerSlot) {
    let start = start_phase(world, player, &[WALK_STATE]);
    let settings = world.animation_settings();
    let controller = world.player_mut(player).animation.controller_mut();
    controller.reset(&settings);
    controller.set_animation_index(CREEP_ANIMATION);
    controller.set_duration(0.43);
    controller.set_start(start);
    controller.set_playback_type(PlaybackType::Loop);
    controller.start();
    set_walk_modes(world, player);
    let this = world.player_mut(player);
    this.animation.set_speed_range(30.0, 80.0, 1.8, 1.2);
    this.stick.reset_zones();
    world.set_footsteps_volume(player, 0.2);
    set_pose_if_free(world, player, 2);
}

/// The creep's update (`bswalk_entrypoint_4`): the steps, the speed, the walk, the fast walk or
/// the run by the stick's zone, then the shared tail.
#[doc(alias = "bswalk_entrypoint_4")]
pub fn creep_update<W: WalkBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    scale_walk_animation(world, player);
    hold_yaw_at_rest(world, player);
    world.step_at_frame(player, 0.47, 4);
    world.step_at_frame(player, 0.97, 3);
    apply_walk_speed(world, player);
    match world.player(player).stick.zone() {
        StickZone::Dead => {
            if world.player(player).physics.slower_than(1.0) {
                next = IDLE_STATE;
            }
        }
        StickZone::Second => next = WALK_STATE,
        StickZone::Third => next = FAST_WALK_STATE,
        StickZone::Fourth => next = RUN_STATE,
        StickZone::First => {}
    }
    if world.on_sticky_material(player) {
        next = STICKY_STATE;
    }
    if world.wants_first_person(player) {
        next = world.drone_state(player, DroneRequest::Look);
    }
    let decision = walk_tail(world, player, next, true);
    finish(world, player, decision);
}

/// The creep's exit (`bswalk_entrypoint_2`): the footsteps' volume back to 1 and the backpack's
/// pose 3.
#[doc(alias = "bswalk_entrypoint_2")]
pub fn creep_exit<W: WalkBounds>(world: &mut W, player: PlayerSlot) {
    world.set_footsteps_volume(player, 1.0);
    set_pose_if_free(world, player, 3);
}

/// The creep's state table (`D_80801520_bswalk`, `bswalk_entrypoint_5`): the hook of a script.
#[doc(alias = "bswalk_entrypoint_5")]
#[must_use]
pub fn creep_hook<W: WalkBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        creep_exit::<W>,
        creep_enter::<W>,
        creep_update::<W>,
        <W as WalkServices>::answer_interrupt_carrying,
    )
}

/// The walk's enter (`bswalk_entrypoint_6`): the animation from the fast walk's timer when the
/// fast walk comes before (else from 0), the modes and ranges, the zones and the backpack's
/// pose.
#[doc(alias = "bswalk_entrypoint_6")]
pub fn walk_enter<W: WalkBounds>(world: &mut W, player: PlayerSlot) {
    let start = start_phase(world, player, &[FAST_WALK_STATE]);
    let settings = world.animation_settings();
    let controller = world.player_mut(player).animation.controller_mut();
    controller.reset(&settings);
    controller.set_animation_index(WALK_ANIMATION);
    controller.set_duration(0.43);
    controller.set_start(start);
    controller.set_playback_type(PlaybackType::Loop);
    controller.start();
    set_walk_modes(world, player);
    let this = world.player_mut(player);
    this.animation.set_speed_range(80.0, 150.0, 1.3, 0.6);
    this.stick.reset_zones();
    set_pose_if_free(world, player, 2);
}

/// The walk's update (`bswalk_entrypoint_7`): as the creep's, with its own steps and zones.
#[doc(alias = "bswalk_entrypoint_7")]
pub fn walk_update<W: WalkBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    scale_walk_animation(world, player);
    hold_yaw_at_rest(world, player);
    world.step_at_frame(player, 0.4, 4);
    world.step_at_frame(player, 0.9, 3);
    apply_walk_speed(world, player);
    match world.player(player).stick.zone() {
        StickZone::Dead => {
            if world.player(player).physics.slower_than(3.0) {
                next = IDLE_STATE;
            }
        }
        StickZone::First => next = CREEP_STATE,
        StickZone::Third => next = FAST_WALK_STATE,
        StickZone::Fourth => next = RUN_STATE,
        StickZone::Second => {}
    }
    if world.on_sticky_material(player) {
        next = STICKY_STATE;
    }
    if world.wants_first_person(player) {
        next = world.drone_state(player, DroneRequest::Look);
    }
    let decision = walk_tail(world, player, next, true);
    finish(world, player, decision);
}

/// The exit of the walk and the fast walk (`bswalk_entrypoint_8`, `bswalk_entrypoint_12`): the
/// backpack's pose 3.
#[doc(alias = "bswalk_entrypoint_8")]
#[doc(alias = "bswalk_entrypoint_12")]
pub fn walk_exit<W: WalkBounds>(world: &mut W, player: PlayerSlot) {
    set_pose_if_free(world, player, 3);
}

/// The walk's state table (`D_80801530_bswalk`, `bswalk_entrypoint_9`): the hook of a script.
#[doc(alias = "bswalk_entrypoint_9")]
#[must_use]
pub fn walk_hook<W: WalkBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        walk_exit::<W>,
        walk_enter::<W>,
        walk_update::<W>,
        <W as WalkServices>::answer_interrupt_carrying,
    )
}

/// The fast walk's enter (`bswalk_entrypoint_10`): the animation from the timer of the walk or
/// the run before (else from 0), the modes and ranges, the grace, the zones and the backpack's
/// pose.
#[doc(alias = "bswalk_entrypoint_10")]
pub fn walk_fast_enter<W: WalkBounds>(world: &mut W, player: PlayerSlot) {
    let start = start_phase(world, player, &[WALK_STATE, RUN_STATE]);
    let settings = world.animation_settings();
    let controller = world.player_mut(player).animation.controller_mut();
    controller.reset(&settings);
    controller.set_animation_index(RUN_ANIMATION);
    controller.set_duration(0.66);
    controller.set_transition_duration(0.14);
    controller.set_start(start);
    controller.set_playback_type(PlaybackType::Loop);
    controller.start();
    set_walk_modes(world, player);
    let this = world.player_mut(player);
    this.animation.set_speed_range(150.0, 225.0, 0.92, 0.58);
    start_walk_grace(&mut this.scratch, GRACE_TIME);
    this.stick.reset_zones();
    set_pose_if_free(world, player, 2);
}

/// The fast walk's update (`bswalk_entrypoint_11`): the steps, the grace, the speed, the walk or
/// the run by the stick's zone, the turn round, then the shared tail.
#[doc(alias = "bswalk_entrypoint_11")]
pub fn walk_fast_update<W: WalkBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    scale_walk_animation(world, player);
    world.step_at_frame(player, 0.4, 4);
    world.step_at_frame(player, 0.9, 3);
    let delta = world.frame_delta();
    count_down_walk_grace(&mut world.player_mut(player).scratch, delta);
    apply_walk_speed(world, player);
    match world.player(player).stick.zone() {
        StickZone::Dead | StickZone::First | StickZone::Second => {
            let this = world.player(player);
            if this.physics.slower_than(150.0) && walk_grace_over(&this.scratch) {
                next = WALK_STATE;
            }
        }
        StickZone::Fourth => next = RUN_STATE,
        StickZone::Third => {}
    }
    if world.on_sticky_material(player) {
        next = STICKY_STATE;
    }
    let this = world.player(player);
    if this.turning_round() && this.physics.horizontal_speed() > TURN_AROUND_SPEED {
        next = TURN_AROUND_STATE;
    }
    if world.wants_first_person(player) {
        next = world.drone_state(player, DroneRequest::Look);
    }
    let decision = walk_tail(world, player, next, true);
    finish(world, player, decision);
}

/// The fast walk's state table (`D_80801540_bswalk`, `bswalk_entrypoint_13`): the hook of a
/// script.
#[doc(alias = "bswalk_entrypoint_13")]
#[must_use]
pub fn walk_fast_hook<W: WalkBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        walk_exit::<W>,
        walk_fast_enter::<W>,
        walk_fast_update::<W>,
        <W as WalkServices>::answer_interrupt_carrying,
    )
}

/// The run's enter (`bswalk_entrypoint_14`): a puff of dust from a slow start out of the idle
/// or the walk, no smooth transition from the turn round, the animation from the fast walk's
/// timer, the modes and ranges, the pitch's and the roll's rates, the grace, the zones and the
/// backpack's pose.
#[doc(alias = "bswalk_entrypoint_14")]
pub fn run_enter<W: WalkBounds>(world: &mut W, player: PlayerSlot) {
    let mut start = 0.0;
    let mut smooth = true;
    let previous = world.player(player).state.previous;
    if previous == IDLE_STATE || previous == WALK_STATE {
        if world.player(player).physics.horizontal_speed() < 200.0 {
            world.puff_at(player, 0.0, 0.0);
        }
    } else if previous == TURN_AROUND_STATE {
        smooth = false;
    } else if previous == FAST_WALK_STATE {
        start = world.player(player).animation.timer();
    }
    let settings = world.animation_settings();
    let controller = world.player_mut(player).animation.controller_mut();
    controller.reset(&settings);
    controller.set_smooth_transition(smooth);
    controller.set_animation_index(RUN_ANIMATION);
    controller.set_duration(0.66);
    controller.set_transition_duration(0.1);
    controller.set_start(start);
    controller.set_playback_type(PlaybackType::Loop);
    controller.start();
    set_walk_modes(world, player);
    let this = world.player_mut(player);
    this.animation.set_speed_range(225.0, 500.0, 0.54, 0.44);
    this.pitch.set_rate(1000.0, 12.0);
    this.roll.set_rate(1000.0, 12.0);
    start_walk_grace(&mut this.scratch, GRACE_TIME);
    this.stick.reset_zones();
    set_pose_if_free(world, player, 2);
}

/// The run's update (`bswalk_entrypoint_15`): the floor's tilt, the steps, the grace, the speed,
/// the slower states by the stick's zone (each zone tests the first person itself), the turn
/// round, then the shared tail.
#[doc(alias = "bswalk_entrypoint_15")]
pub fn run_update<W: WalkBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    scale_walk_animation(world, player);
    world.align_to_floor_scaled(player, false, 0.5);
    world.step_at_frame(player, 0.4, 4);
    world.step_at_frame(player, 0.9, 3);
    let delta = world.frame_delta();
    count_down_walk_grace(&mut world.player_mut(player).scratch, delta);
    apply_walk_speed(world, player);
    match world.player(player).stick.zone() {
        StickZone::Dead => {
            if world.player(player).physics.slower_than(18.0) {
                next = IDLE_STATE;
            }
            if world.wants_first_person(player) {
                next = world.drone_state(player, DroneRequest::Look);
            }
        }
        StickZone::First | StickZone::Second => {
            if world.player(player).physics.slower_than(150.0) {
                next = WALK_STATE;
            }
            if world.wants_first_person(player) {
                next = world.drone_state(player, DroneRequest::Look);
            }
        }
        StickZone::Third => {
            let this = world.player(player);
            if this.physics.slower_than(225.0) && walk_grace_over(&this.scratch) {
                next = FAST_WALK_STATE;
            }
            if world.wants_first_person(player) {
                next = world.drone_state(player, DroneRequest::Look);
            }
        }
        StickZone::Fourth => {}
    }
    if world.on_sticky_material(player) {
        next = STICKY_STATE;
    }
    let this = world.player(player);
    if this.turning_round() && this.physics.horizontal_speed() > TURN_AROUND_SPEED {
        next = TURN_AROUND_STATE;
    }
    let decision = walk_tail(world, player, next, true);
    finish(world, player, decision);
}

/// The run's exit (`bswalk_entrypoint_16`): the pitch and the roll back to 0 and the backpack's
/// pose 3.
#[doc(alias = "bswalk_entrypoint_16")]
pub fn run_exit<W: WalkBounds>(world: &mut W, player: PlayerSlot) {
    let this = world.player_mut(player);
    this.pitch.set_ideal(0.0);
    this.roll.set_ideal(0.0);
    set_pose_if_free(world, player, 3);
}

/// The run's state table (`D_80801550_bswalk`, `bswalk_entrypoint_17`): the hook of a script.
#[doc(alias = "bswalk_entrypoint_17")]
#[must_use]
pub fn run_hook<W: WalkBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        run_exit::<W>,
        run_enter::<W>,
        run_update::<W>,
        <W as WalkServices>::answer_interrupt_carrying,
    )
}

/// The enter of the walk on sticky ground (`bswalk_entrypoint_19`): the animation 0xB in a loop
/// with the smooth start, the modes and ranges.
#[doc(alias = "bswalk_entrypoint_19")]
pub fn walk_sticky_enter<W: WalkBounds>(world: &mut W, player: PlayerSlot) {
    let settings = world.animation_settings();
    world
        .player_mut(player)
        .animation
        .play_loop_smooth(&settings, STICKY_ANIMATION, 0.43);
    set_walk_modes(world, player);
    world
        .player_mut(player)
        .animation
        .set_speed_range(30.0, 150.0, 1.2, 0.9);
}

/// The update of the walk on sticky ground (`bswalk_entrypoint_20`): the steps, the speed, the
/// walk when the material is left, the idle in the dead zone, then the shared tail without the
/// duo's tests.
#[doc(alias = "bswalk_entrypoint_20")]
pub fn walk_sticky_update<W: WalkBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    scale_walk_animation(world, player);
    world.step_at_frame(player, 0.4, 4);
    world.step_at_frame(player, 0.9, 3);
    apply_walk_speed(world, player);
    if !world.on_sticky_material(player) {
        next = WALK_STATE;
    }
    if world.player(player).stick.zone() == StickZone::Dead {
        next = IDLE_STATE;
    }
    if world.wants_first_person(player) {
        next = world.drone_state(player, DroneRequest::Look);
    }
    let decision = walk_tail(world, player, next, false);
    finish(world, player, decision);
}

/// The exit of the walk on sticky ground (`bswalk_entrypoint_18`): nothing.
#[doc(alias = "bswalk_entrypoint_18")]
pub fn walk_sticky_exit<W: WalkBounds>(_world: &mut W, _player: PlayerSlot) {}

/// The sticky walk's state table (`D_80801560_bswalk`, `bswalk_entrypoint_21`): the hook of a
/// script.
#[doc(alias = "bswalk_entrypoint_21")]
#[must_use]
pub fn walk_sticky_hook<W: WalkBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        walk_sticky_exit::<W>,
        walk_sticky_enter::<W>,
        walk_sticky_update::<W>,
        <W as AttackServices>::answer_interrupt,
    )
}

/// The probe of the walking states' unit tests: the attack states' probe answers the services
/// of [`AttackServices`]; this module answers [`WalkServices`] by a log and by the answers a test
/// sets with [`set_answer`].
#[cfg(test)]
pub(crate) mod probe {
    use super::*;
    use crate::actors::player::states::beak_barge::probe::AttackProbe;
    use std::cell::RefCell;
    use std::collections::BTreeMap;

    thread_local! {
        static ANSWERS: RefCell<BTreeMap<&'static str, i64>> = const { RefCell::new(BTreeMap::new()) };
    }

    /// Sets the answer of a service for the rest of the test (0 where none is set).
    pub(crate) fn set_answer(key: &'static str, value: i64) {
        ANSWERS.with(|answers| {
            answers.borrow_mut().insert(key, value);
        });
    }

    /// Forgets every answer.
    pub(crate) fn clear_answers() {
        ANSWERS.with(|answers| answers.borrow_mut().clear());
    }

    fn answer(key: &'static str) -> i64 {
        ANSWERS.with(|answers| answers.borrow().get(key).copied().unwrap_or(0))
    }

    fn log(probe: &mut AttackProbe, text: String) {
        probe.log.push(text);
    }

    impl WalkServices for AttackProbe {
        fn set_footsteps_volume(&mut self, _: PlayerSlot, volume: f32) {
            log(self, format!("set_footsteps_volume{:?}", (volume,)));
        }
        fn step_at_frame(&mut self, _: PlayerSlot, frame: f32, kind: i8) {
            log(self, format!("step_at_frame{:?}", (frame, kind)));
        }
        fn puff_at(&mut self, _: PlayerSlot, yaw: f32, speed: f32) {
            log(self, format!("puff_at{:?}", (yaw, speed)));
        }
        fn align_to_floor_scaled(&mut self, _: PlayerSlot, reversed: bool, scale: f32) {
            log(
                self,
                format!("align_to_floor_scaled{:?}", (reversed, scale)),
            );
        }
        fn apart_and_backpack_free(&mut self, _: PlayerSlot) -> bool {
            log(self, "apart_and_backpack_free".to_string());
            answer("apart_and_backpack_free") != 0
        }
        fn set_backpack_pose(&mut self, _: PlayerSlot, pose: u32) {
            log(self, format!("set_backpack_pose{:?}", (pose,)));
        }
        fn wants_first_person(&mut self, _: PlayerSlot) -> bool {
            log(self, "wants_first_person".to_string());
            answer("wants_first_person") != 0
        }
        fn is_falling_far(&mut self, _: PlayerSlot) -> bool {
            log(self, "is_falling_far".to_string());
            answer("is_falling_far") != 0
        }
        fn on_sticky_material(&mut self, _: PlayerSlot) -> bool {
            log(self, "on_sticky_material".to_string());
            answer("on_sticky_material") != 0
        }
        fn slip_requested(&mut self, _: PlayerSlot) -> bool {
            log(self, "slip_requested".to_string());
            answer("slip_requested") != 0
        }
        fn on_surface_kind(&mut self, _: PlayerSlot) -> bool {
            log(self, "on_surface_kind".to_string());
            answer("on_surface_kind") != 0
        }
        fn duo_meeting_and_together(&mut self, _: PlayerSlot) -> bool {
            log(self, "duo_meeting_and_together".to_string());
            answer("duo_meeting_and_together") != 0
        }
        fn ready_for_duo(&mut self, _: PlayerSlot) -> bool {
            log(self, "ready_for_duo".to_string());
            answer("ready_for_duo") != 0
        }
        fn take_off_shoes_and_swap(&mut self, _: PlayerSlot) {
            log(self, "take_off_shoes_and_swap".to_string());
        }
        fn state_from_flags(&mut self, _: PlayerSlot, state: PlayerStateId) -> PlayerStateId {
            log(self, format!("state_from_flags{:?}", (state,)));
            if answer("state_from_flags") != 0 {
                PlayerStateId(answer("state_from_flags") as i32)
            } else {
                state
            }
        }
        fn attack_state(
            &mut self,
            _: PlayerSlot,
            state: PlayerStateId,
            in_air: bool,
        ) -> PlayerStateId {
            log(self, format!("attack_state{:?}", (state, in_air)));
            PlayerStateId(answer("attack_state") as i32)
        }
        fn drone_state(&mut self, _: PlayerSlot, request: DroneRequest<'_>) -> PlayerStateId {
            log(self, format!("drone_state{request:?}"));
            PlayerStateId(answer("drone_state") as i32)
        }
        fn answer_interrupt_carrying(&mut self, _: PlayerSlot) {
            log(self, "answer_interrupt_carrying".to_string());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::probe::{clear_answers, set_answer};
    use super::*;
    use crate::actors::player::states::beak_barge::probe::{AttackProbe, SLOT};
    use bt_core::math::vec3::Vec3;

    fn fresh() -> AttackProbe {
        clear_answers();
        AttackProbe::new()
    }

    fn zone(probe: &mut AttackProbe, zone: StickZone, position: f32) {
        probe.me().stick.zones.zone = zone;
        probe.me().stick.zones.position = position;
    }

    fn state_asked(state: i32) -> String {
        format!("set_state{:?}", (PlayerStateId(state),))
    }

    #[test]
    fn the_speed_step_interpolates_the_zones_bands() {
        for (stick_zone, speed) in [
            (StickZone::Dead, 0.0),
            (StickZone::First, 55.0),
            (StickZone::Second, 115.0),
            (StickZone::Third, 187.5),
            (StickZone::Fourth, 362.5),
        ] {
            let mut probe = fresh();
            zone(&mut probe, stick_zone, 0.5);
            apply_walk_speed(&mut probe, SLOT);
            assert_eq!(probe.me().physics.target_speed(), speed, "{stick_zone:?}");
            assert_eq!(probe.calls("is_stable").len(), 0);
        }
    }

    #[test]
    fn the_speed_step_on_sticky_ground_uses_the_sticks_distance() {
        let mut probe = fresh();
        set_answer("on_sticky_material", 1);
        probe.set("is_stable", 1);
        zone(&mut probe, StickZone::Third, 0.5);
        probe.me().stick.distance = 0.5;
        apply_walk_speed(&mut probe, SLOT);
        assert_eq!(probe.me().physics.target_speed(), 90.0);
        zone(&mut probe, StickZone::Dead, 0.5);
        apply_walk_speed(&mut probe, SLOT);
        assert_eq!(probe.me().physics.target_speed(), 0.0);
        probe.set("is_stable", 0);
        zone(&mut probe, StickZone::Fourth, 0.0);
        apply_walk_speed(&mut probe, SLOT);
        assert_eq!(probe.me().physics.target_speed(), 225.0);
    }

    #[test]
    fn the_fastest_walk_is_500() {
        let mut probe = fresh();
        assert_eq!(walk_max_speed(&mut probe, SLOT), 500.0);
    }

    #[test]
    fn the_animation_by_speed_switches_at_150_and_takes_a_nan_as_a_run() {
        for (speed, low, high) in [
            (149.99, 80.0, 150.0),
            (150.0, 225.0, 500.0),
            (f32::NAN, 225.0, 500.0),
        ] {
            let mut probe = fresh();
            choose_walk_animation(&mut probe, SLOT, speed);
            let animation = &probe.me().animation;
            assert_eq!((animation.speed_min, animation.speed_max), (low, high));
        }
    }

    #[test]
    fn the_duration_scale_follows_the_speed_ratio_on_the_surface_and_is_1_elsewhere() {
        let mut probe = fresh();
        probe.me().physics.set_target_speed(100.0);
        probe
            .me()
            .physics
            .set_velocity(Some(&Vec3::new(50.0, 0.0, 0.0)));
        set_answer("on_surface_kind", 1);
        scale_walk_animation(&mut probe, SLOT);
        assert_eq!(probe.me().animation.duration_scale, 0.7);
        set_answer("on_surface_kind", 0);
        scale_walk_animation(&mut probe, SLOT);
        assert_eq!(probe.me().animation.duration_scale, 1.0);
    }

    #[test]
    fn the_grace_starts_counts_down_to_zero_and_is_over_at_zero() {
        let mut scratch = StateScratch::default();
        assert!(walk_grace_over(&scratch));
        start_walk_grace(&mut scratch, 0.3);
        assert!(!walk_grace_over(&scratch));
        count_down_walk_grace(&mut scratch, 0.1);
        assert_eq!(scratch.floats[0], 0.3 - 0.1);
        count_down_walk_grace(&mut scratch, 0.25);
        assert_eq!(scratch.floats[0], 0.0);
        assert!(walk_grace_over(&scratch));
        scratch.floats[0] = f32::NAN;
        assert!(!walk_grace_over(&scratch));
    }

    #[test]
    fn the_attack_from_the_walk_is_in_the_air_above_225_only_when_b_is_pressed() {
        let mut probe = fresh();
        probe.me().physics.set_target_speed(300.0);
        assert_eq!(
            attack_from_walk(&mut probe, SLOT, PlayerStateId(9)),
            PlayerStateId(9)
        );
        assert_eq!(probe.calls("attack_state").len(), 0);
        probe.buttons.push(("button_pressed", ControllerButton::B));
        set_answer("attack_state", 0x30);
        assert_eq!(
            attack_from_walk(&mut probe, SLOT, PlayerStateId(9)),
            PlayerStateId(0x30)
        );
        probe.me().physics.set_target_speed(225.0);
        attack_from_walk(&mut probe, SLOT, PlayerStateId(9));
        assert_eq!(
            probe.calls("attack_state"),
            [
                format!("attack_state{:?}", (PlayerStateId(9), true)),
                format!("attack_state{:?}", (PlayerStateId(9), false)),
            ]
        );
    }

    #[test]
    fn the_creeps_update_picks_the_state_of_the_zone() {
        for (stick_zone, state) in [
            (StickZone::Second, 2),
            (StickZone::Third, 3),
            (StickZone::Fourth, 4),
            (StickZone::First, 0),
        ] {
            let mut probe = fresh();
            zone(&mut probe, stick_zone, 0.5);
            creep_update(&mut probe, SLOT);
            assert_eq!(probe.calls("set_state"), [state_asked(state)]);
        }
        let mut probe = fresh();
        zone(&mut probe, StickZone::Dead, 0.0);
        creep_update(&mut probe, SLOT);
        assert_eq!(probe.calls("set_state"), [state_asked(1)], "at rest");
    }

    #[test]
    fn the_walks_update_picks_the_state_of_the_zone_and_a_slow_dead_zone_needs_speed_3() {
        for (stick_zone, state) in [
            (StickZone::First, 0x1F),
            (StickZone::Third, 3),
            (StickZone::Fourth, 4),
            (StickZone::Second, 0),
        ] {
            let mut probe = fresh();
            zone(&mut probe, stick_zone, 0.5);
            walk_update(&mut probe, SLOT);
            assert_eq!(probe.calls("set_state"), [state_asked(state)]);
        }
        let mut probe = fresh();
        zone(&mut probe, StickZone::Dead, 0.0);
        probe
            .me()
            .physics
            .set_velocity(Some(&Vec3::new(3.01, 0.0, 0.0)));
        walk_update(&mut probe, SLOT);
        assert_eq!(probe.calls("set_state"), [state_asked(0)]);
        probe
            .me()
            .physics
            .set_velocity(Some(&Vec3::new(3.0, 0.0, 0.0)));
        walk_update(&mut probe, SLOT);
        assert_eq!(probe.calls("set_state"), [state_asked(0), state_asked(1)]);
    }

    #[test]
    fn the_fast_walk_waits_for_the_grace_before_the_walk() {
        let mut probe = fresh();
        zone(&mut probe, StickZone::Second, 0.5);
        probe.set_float("frame_delta", 0.1);
        probe.me().scratch.floats[0] = 0.25;
        walk_fast_update(&mut probe, SLOT);
        assert_eq!(probe.me().scratch.floats[0], 0.25 - 0.1);
        assert_eq!(probe.calls("set_state"), [state_asked(0)]);
        probe.set_float("frame_delta", 0.5);
        walk_fast_update(&mut probe, SLOT);
        assert_eq!(probe.me().scratch.floats[0], 0.0);
        assert_eq!(probe.calls("set_state"), [state_asked(0), state_asked(2)]);
    }

    #[test]
    fn the_fast_walks_turn_round_starts_the_turn_above_speed_125_only() {
        let mut probe = fresh();
        zone(&mut probe, StickZone::Third, 0.5);
        probe.me().yaw.angle = 0.0;
        probe.me().yaw.ideal = 180.0;
        probe
            .me()
            .physics
            .set_velocity(Some(&Vec3::new(125.0, 0.0, 0.0)));
        walk_fast_update(&mut probe, SLOT);
        assert_eq!(probe.calls("set_state"), [state_asked(0)]);
        probe
            .me()
            .physics
            .set_velocity(Some(&Vec3::new(125.5, 0.0, 0.0)));
        walk_fast_update(&mut probe, SLOT);
        assert_eq!(probe.calls("set_state")[1], state_asked(12));
    }

    #[test]
    fn the_runs_first_person_test_belongs_to_the_zones_arms() {
        let mut probe = fresh();
        set_answer("wants_first_person", 1);
        set_answer("drone_state", 0x55);
        zone(&mut probe, StickZone::Fourth, 0.5);
        run_update(&mut probe, SLOT);
        assert_eq!(probe.calls("wants_first_person").len(), 0);
        assert_eq!(probe.calls("set_state"), [state_asked(0)]);
        for stick_zone in [StickZone::Dead, StickZone::Second, StickZone::Third] {
            let mut probe = fresh();
            set_answer("wants_first_person", 1);
            set_answer("drone_state", 0x55);
            zone(&mut probe, stick_zone, 0.5);
            run_update(&mut probe, SLOT);
            assert_eq!(
                probe.calls("set_state"),
                [state_asked(0x55)],
                "{stick_zone:?}"
            );
        }
    }

    #[test]
    fn the_run_steps_the_floors_tilt_by_half_and_slow_zones_name_their_limits() {
        let mut probe = fresh();
        zone(&mut probe, StickZone::Dead, 0.0);
        probe
            .me()
            .physics
            .set_velocity(Some(&Vec3::new(18.0, 0.0, 0.0)));
        run_update(&mut probe, SLOT);
        assert_eq!(
            probe.calls("align_to_floor_scaled"),
            [format!("align_to_floor_scaled{:?}", (false, 0.5_f32))]
        );
        assert_eq!(probe.calls("set_state"), [state_asked(1)]);
        let mut probe = fresh();
        zone(&mut probe, StickZone::First, 0.5);
        probe
            .me()
            .physics
            .set_velocity(Some(&Vec3::new(150.5, 0.0, 0.0)));
        run_update(&mut probe, SLOT);
        assert_eq!(probe.calls("set_state"), [state_asked(0)]);
        let mut probe = fresh();
        zone(&mut probe, StickZone::Third, 0.5);
        probe
            .me()
            .physics
            .set_velocity(Some(&Vec3::new(100.0, 0.0, 0.0)));
        run_update(&mut probe, SLOT);
        assert_eq!(probe.calls("set_state"), [state_asked(3)]);
    }

    #[test]
    fn the_sticky_walk_leaves_for_the_walk_or_the_idle_and_has_no_duo_test() {
        let mut probe = fresh();
        zone(&mut probe, StickZone::Second, 0.5);
        walk_sticky_update(&mut probe, SLOT);
        assert_eq!(probe.calls("set_state"), [state_asked(2)]);
        let mut probe = fresh();
        set_answer("on_sticky_material", 1);
        zone(&mut probe, StickZone::Dead, 0.5);
        walk_sticky_update(&mut probe, SLOT);
        assert_eq!(probe.calls("set_state"), [state_asked(1)]);
        probe.buttons.push(("button_pressed", ControllerButton::A));
        probe.set("jump_state", 5);
        walk_sticky_update(&mut probe, SLOT);
        assert_eq!(probe.calls("ready_for_duo").len(), 0);
        assert_eq!(probe.calls("set_state")[1], state_asked(5));
    }

    #[test]
    fn the_tails_tests_override_each_other_in_the_originals_order() {
        let mut probe = fresh();
        zone(&mut probe, StickZone::Second, 0.5);
        set_answer("is_falling_far", 1);
        creep_update(&mut probe, SLOT);
        assert_eq!(probe.calls("set_state")[0], state_asked(0x2F));
        probe.buttons.push(("button_held", ControllerButton::Z));
        creep_update(&mut probe, SLOT);
        assert_eq!(probe.calls("set_state")[1], state_asked(7));
        set_answer("slip_requested", 1);
        set_answer("drone_state", 0x66);
        creep_update(&mut probe, SLOT);
        assert_eq!(probe.calls("set_state")[2], state_asked(0x66));
        probe.set("in_water", 1);
        creep_update(&mut probe, SLOT);
        assert_eq!(probe.calls("set_state")[3], state_asked(0x2D));
        set_answer("state_from_flags", 0x77);
        creep_update(&mut probe, SLOT);
        assert_eq!(probe.calls("set_state")[4], state_asked(0x77));
    }

    #[test]
    fn a_jump_at_target_speed_zero_goes_to_the_meeting_or_the_swap() {
        let mut probe = fresh();
        zone(&mut probe, StickZone::Dead, 0.0);
        probe.buttons.push(("button_pressed", ControllerButton::A));
        probe.set("jump_state", 5);
        set_answer("duo_meeting_and_together", 1);
        creep_update(&mut probe, SLOT);
        assert_eq!(probe.calls("set_state"), [state_asked(0xB8)]);
        set_answer("duo_meeting_and_together", 0);
        set_answer("ready_for_duo", 1);
        creep_update(&mut probe, SLOT);
        assert_eq!(probe.calls("take_off_shoes_and_swap").len(), 1);
        assert_eq!(
            probe.calls("set_state").len(),
            1,
            "the swap asks for no state"
        );
        set_answer("ready_for_duo", 0);
        creep_update(&mut probe, SLOT);
        assert_eq!(probe.calls("set_state")[1], state_asked(5));
    }

    #[test]
    fn the_enters_set_the_animations_and_the_backpacks_pose_when_it_is_free() {
        type Enter = fn(&mut AttackProbe, PlayerSlot);
        let enters: [(Enter, i16, f32, f32); 5] = [
            (creep_enter::<AttackProbe>, 2, 30.0, 80.0),
            (walk_enter::<AttackProbe>, 3, 80.0, 150.0),
            (walk_fast_enter::<AttackProbe>, 12, 150.0, 225.0),
            (run_enter::<AttackProbe>, 12, 225.0, 500.0),
            (walk_sticky_enter::<AttackProbe>, 0xB, 30.0, 150.0),
        ];
        for (enter, _animation, low, high) in enters {
            let mut probe = fresh();
            set_answer("apart_and_backpack_free", 1);
            probe.me().scratch.floats[0] = 7.0;
            enter(&mut probe, SLOT);
            let animation = &probe.me().animation;
            assert_eq!((animation.speed_min, animation.speed_max), (low, high));
            assert_eq!((animation.duration_min, animation.duration_max), (0.3, 1.5));
            assert_eq!(
                probe.calls("set_modes"),
                [format!(
                    "set_modes{:?}",
                    (
                        PlayerAnimUpdateMode::SCALE_TO_HORIZONTAL_SPEED,
                        YawUpdateMode(1),
                        TurnMode(1),
                        PlayerPhysicsMode(2)
                    )
                )]
            );
            if low != 30.0 || high != 150.0 {
                assert_eq!(probe.calls("set_backpack_pose"), ["set_backpack_pose(2,)"]);
            }
        }
        let mut probe = fresh();
        set_answer("apart_and_backpack_free", 0);
        creep_enter(&mut probe, SLOT);
        assert_eq!(probe.calls("set_backpack_pose").len(), 0);
        assert_eq!(
            probe.calls("set_footsteps_volume"),
            ["set_footsteps_volume(0.2,)"]
        );
    }

    #[test]
    fn the_fast_walk_and_the_run_start_the_grace_and_the_others_leave_it() {
        for (enter, grace) in [
            (
                walk_fast_enter::<AttackProbe> as fn(&mut AttackProbe, PlayerSlot),
                0.3,
            ),
            (run_enter::<AttackProbe>, 0.3),
            (creep_enter::<AttackProbe>, 7.0),
            (walk_enter::<AttackProbe>, 7.0),
        ] {
            let mut probe = fresh();
            probe.me().scratch.floats[0] = 7.0;
            enter(&mut probe, SLOT);
            assert_eq!(probe.me().scratch.floats[0], grace);
        }
    }

    #[test]
    fn the_run_starts_with_a_puff_from_the_idle_or_the_walk_below_speed_200() {
        for (previous, speed, puffs) in [(1, 199.0, 1), (2, 199.0, 1), (2, 200.0, 0), (3, 0.0, 0)] {
            let mut probe = fresh();
            probe.me().state.previous = PlayerStateId(previous);
            probe
                .me()
                .physics
                .set_velocity(Some(&Vec3::new(speed, 0.0, 0.0)));
            run_enter(&mut probe, SLOT);
            assert_eq!(probe.calls("puff_at").len(), puffs, "{previous} {speed}");
        }
        let mut probe = fresh();
        probe.me().state.previous = PlayerStateId(1);
        run_enter(&mut probe, SLOT);
        assert_eq!(probe.calls("puff_at"), ["puff_at(0.0, 0.0)"]);
    }

    #[test]
    fn the_run_sets_the_pitch_and_roll_rates_and_its_exit_clears_their_ideals() {
        let mut probe = fresh();
        run_enter(&mut probe, SLOT);
        assert_eq!(probe.me().pitch.limit, 1000.0);
        assert_eq!(probe.me().pitch.rate, 12.0);
        assert_eq!(probe.me().roll.limit, 1000.0);
        assert_eq!(probe.me().roll.rate, 12.0);
        probe.me().pitch.ideal = 5.0;
        probe.me().roll.ideal = 6.0;
        set_answer("apart_and_backpack_free", 1);
        run_exit(&mut probe, SLOT);
        assert_eq!(probe.me().pitch.ideal, 0.0);
        assert_eq!(probe.me().roll.ideal, 0.0);
        assert_eq!(probe.calls("set_backpack_pose"), ["set_backpack_pose(3,)"]);
    }

    #[test]
    fn the_exits_leave_the_pose_to_3_and_the_creeps_resets_the_footsteps() {
        let mut probe = fresh();
        set_answer("apart_and_backpack_free", 1);
        creep_exit(&mut probe, SLOT);
        walk_exit(&mut probe, SLOT);
        walk_sticky_exit(&mut probe, SLOT);
        assert_eq!(
            probe.calls("set_footsteps_volume"),
            ["set_footsteps_volume(1.0,)"]
        );
        assert_eq!(
            probe.calls("set_backpack_pose"),
            ["set_backpack_pose(3,)", "set_backpack_pose(3,)"]
        );
        let mut probe = fresh();
        creep_exit(&mut probe, SLOT);
        assert_eq!(probe.calls("set_backpack_pose").len(), 0);
    }

    #[test]
    fn each_walk_hook_hands_out_its_four_functions() {
        type P = AttackProbe;
        let is = |got: StateHook<P>, expected: StateHook<P>| std::ptr::fn_addr_eq(got, expected);
        let carrying: StateHook<P> = <P as WalkServices>::answer_interrupt_carrying;
        let answer: StateHook<P> = <P as AttackServices>::answer_interrupt;
        assert!(is(creep_hook::<P>(StateScript::Exit), creep_exit::<P>));
        assert!(is(creep_hook::<P>(StateScript::Enter), creep_enter::<P>));
        assert!(is(creep_hook::<P>(StateScript::Update), creep_update::<P>));
        assert!(is(creep_hook::<P>(StateScript::Interrupt), carrying));
        assert!(is(walk_hook::<P>(StateScript::Exit), walk_exit::<P>));
        assert!(is(walk_hook::<P>(StateScript::Enter), walk_enter::<P>));
        assert!(is(walk_hook::<P>(StateScript::Update), walk_update::<P>));
        assert!(is(walk_hook::<P>(StateScript::Interrupt), carrying));
        assert!(is(walk_fast_hook::<P>(StateScript::Exit), walk_exit::<P>));
        assert!(is(
            walk_fast_hook::<P>(StateScript::Enter),
            walk_fast_enter::<P>
        ));
        assert!(is(
            walk_fast_hook::<P>(StateScript::Update),
            walk_fast_update::<P>
        ));
        assert!(is(walk_fast_hook::<P>(StateScript::Interrupt), carrying));
        assert!(is(run_hook::<P>(StateScript::Exit), run_exit::<P>));
        assert!(is(run_hook::<P>(StateScript::Enter), run_enter::<P>));
        assert!(is(run_hook::<P>(StateScript::Update), run_update::<P>));
        assert!(is(run_hook::<P>(StateScript::Interrupt), carrying));
        assert!(is(
            walk_sticky_hook::<P>(StateScript::Exit),
            walk_sticky_exit::<P>
        ));
        assert!(is(
            walk_sticky_hook::<P>(StateScript::Enter),
            walk_sticky_enter::<P>
        ));
        assert!(is(
            walk_sticky_hook::<P>(StateScript::Update),
            walk_sticky_update::<P>
        ));
        assert!(is(walk_sticky_hook::<P>(StateScript::Interrupt), answer));
        assert!(!is(carrying, answer));
    }
}
