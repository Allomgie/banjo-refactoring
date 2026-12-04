//! `actors::transformations::mumbo::states::walk` (TU `bs/mum/move.c`, overlay `bsmummove`):
//! Mumbo's walk (0xE6) and run (0xE7); the three target speeds of the stick are
//! [`mumbo_creep_speed`](super::common::mumbo_creep_speed), [`mumbo_walk_speed`](super::common::mumbo_walk_speed) and [`mumbo_run_speed`](super::common::mumbo_run_speed) of the common module.
//!
//! The animation of each state continues the other's time when the state follows it.

use super::common::{
    MumboBounds, apply_mumbo_stick_speed, enter_mumbo_session, leave_mumbo_session,
    mumbo_interrupt, row,
};
use crate::actors::player::input::stick::StickZone;
use crate::actors::player::state_machine::drone::DroneRequest;
use crate::actors::player::{
    PlayerAnimUpdateMode, PlayerPhysicsMode, PlayerSlot, PlayerStateId, StateHook, StateScript,
    TurnMode, YawUpdateMode,
};
use bt_input::mapping::ControllerButton;
use bt_render::animation::controller::PlaybackType;

/// The buttons the walk and the run read.
const JUMP_BUTTON: ControllerButton = ControllerButton::A;
const ATTACK_BUTTON: ControllerButton = ControllerButton::B;

/// The run's animation (index) and its timing: duration, transition and the animation's duration
/// range and speed range.
const RUN_ANIMATION: i16 = 0xB4;
const RUN_DURATION: f32 = 0.66;
const RUN_TRANSITION: f32 = 0.1;
const RUN_DURATION_RANGE: (f32, f32) = (0.3, 1.5);
const RUN_SPEED_RANGE: (f32, f32, f32, f32) = (120.0, 600.0, 0.65, 0.4);
/// The pitch's and roll's turn rate while running: the limit and the rate.
const RUN_TILT_RATE: (f32, f32) = (1000.0, 12.0);
/// Below this horizontal speed the run's start from the walk puffs dust.
const DUST_BELOW_SPEED: f32 = 200.0;
/// The speeds below which the run and the walk stop, and the run falls back to the walk.
const RUN_STOPS_BELOW: f32 = 18.0;
const RUN_WALKS_BELOW: f32 = 120.0;
const WALK_STOPS_BELOW: f32 = 3.0;

/// The walk's animation (index) and its timing.
const WALK_ANIMATION: i16 = 0xB3;
const WALK_DURATION: f32 = 0.43;
const WALK_DURATION_RANGE: (f32, f32) = (0.1, 5.0);
const WALK_SPEED_RANGE: (f32, f32, f32, f32) = (80.0, 120.0, 0.9, 0.5);

/// The footsteps' frames and kinds, the same in both states.
const STEPS: [(f32, i8); 2] = [(0.47, 4), (0.97, 3)];
/// The run's floor alignment: the scale of the tilt.
const RUN_ALIGN_SCALE: f32 = 0.5;

// ---------------------------------------------------------- run (0xE7)

/// The run's exit (`func_80800030_bsmummove`): the session's end, the pitch and the roll level.
#[doc(alias = "func_80800030_bsmummove")]
pub fn run_exit<W: MumboBounds>(world: &mut W, player: PlayerSlot) {
    leave_mumbo_session(world, player);
    let block = world.player_mut(player);
    block.pitch.set_ideal(0.0);
    block.roll.set_ideal(0.0);
}

/// The run's enter (`func_80800068_bsmummove`): the session; from the walk the animation goes on
/// at the walk's time, with dust when slow; the animation loops, the modes, the speeds and the
/// tilt rates are set.
#[doc(alias = "func_80800068_bsmummove")]
pub fn run_enter<W: MumboBounds>(world: &mut W, player: PlayerSlot) {
    enter_mumbo_session(world, player);
    let mut start = 0.0;
    if world.player(player).state.previous() == PlayerStateId::MUMBO_WALK {
        start = world.player(player).animation.timer();
        if world.player(player).physics.horizontal_speed() < DUST_BELOW_SPEED {
            world.puff_at(player, 0.0, 0.0);
        }
    }
    let settings = *world.animation_settings();
    let controller = world.player_mut(player).animation.controller_mut();
    controller.reset(&settings);
    controller.set_animation_index(RUN_ANIMATION);
    controller.set_duration(RUN_DURATION);
    controller.set_transition_duration(RUN_TRANSITION);
    controller.set_start(start);
    controller.set_playback_type(PlaybackType::Loop);
    controller.start();
    world.set_modes(
        player,
        PlayerAnimUpdateMode(2),
        YawUpdateMode(1),
        TurnMode(1),
        PlayerPhysicsMode(2),
    );
    let block = world.player_mut(player);
    block
        .animation
        .set_duration_range(RUN_DURATION_RANGE.0, RUN_DURATION_RANGE.1);
    block.animation.set_speed_range(
        RUN_SPEED_RANGE.0,
        RUN_SPEED_RANGE.1,
        RUN_SPEED_RANGE.2,
        RUN_SPEED_RANGE.3,
    );
    block.animation.set_duration_scale(1.0);
    block.pitch.set_rate(RUN_TILT_RATE.0, RUN_TILT_RATE.1);
    block.roll.set_rate(RUN_TILT_RATE.0, RUN_TILT_RATE.1);
}

/// The run's update (`func_808001D8_bsmummove`): the floor's tilt, the footsteps, the stick's
/// speed; the idle or the walk when slow enough, then a hard fall, the wand attack, the jump, the
/// slide and the water (each later test wins).
#[doc(alias = "func_808001D8_bsmummove")]
pub fn run_update<W: MumboBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    world
        .player_mut(player)
        .align_to_floor_scaled(false, RUN_ALIGN_SCALE);
    for (frame, kind) in STEPS {
        world.step_at_frame(player, frame, kind);
    }
    apply_mumbo_stick_speed(world, player);
    match world.player(player).stick.zone() {
        StickZone::Dead if world.player(player).physics.slower_than(RUN_STOPS_BELOW) => {
            next = PlayerStateId::MUMBO_IDLE;
        }
        StickZone::First if world.player(player).physics.slower_than(RUN_WALKS_BELOW) => {
            next = PlayerStateId::MUMBO_WALK;
        }
        _ => {}
    }
    next = next_from_input(world, player, next);
    world.set_state(player, next);
}

/// The run's row of the state table (`bsmummove_entrypoint_3`).
#[doc(alias = "bsmummove_entrypoint_3")]
#[doc(alias = "_bsmummove_entrypoint_3")]
pub fn run_hook<W: MumboBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(script, run_exit, run_enter, run_update, mumbo_interrupt)
}

// ---------------------------------------------------------- walk (0xE6)

/// The walk's exit (`func_80800318_bsmummove`).
#[doc(alias = "func_80800318_bsmummove")]
pub fn walk_exit<W: MumboBounds>(world: &mut W, player: PlayerSlot) {
    leave_mumbo_session(world, player);
}

/// The walk's enter (`func_80800338_bsmummove`): the session; from the run the animation goes on
/// at the run's time; the animation loops, the modes and the speeds are set.
#[doc(alias = "func_80800338_bsmummove")]
pub fn walk_enter<W: MumboBounds>(world: &mut W, player: PlayerSlot) {
    enter_mumbo_session(world, player);
    let start = if world.player(player).state.previous() == PlayerStateId::MUMBO_RUN {
        world.player(player).animation.timer()
    } else {
        0.0
    };
    let settings = *world.animation_settings();
    let controller = world.player_mut(player).animation.controller_mut();
    controller.reset(&settings);
    controller.set_animation_index(WALK_ANIMATION);
    controller.set_duration(WALK_DURATION);
    controller.set_start(start);
    controller.set_playback_type(PlaybackType::Loop);
    controller.start();
    world.set_modes(
        player,
        PlayerAnimUpdateMode(2),
        YawUpdateMode(1),
        TurnMode(1),
        PlayerPhysicsMode(2),
    );
    let block = world.player_mut(player);
    block
        .animation
        .set_duration_range(WALK_DURATION_RANGE.0, WALK_DURATION_RANGE.1);
    block.animation.set_speed_range(
        WALK_SPEED_RANGE.0,
        WALK_SPEED_RANGE.1,
        WALK_SPEED_RANGE.2,
        WALK_SPEED_RANGE.3,
    );
    block.animation.set_duration_scale(1.0);
}

/// The walk's update (`func_80800444_bsmummove`): the heading stays when the stick rests, the
/// footsteps, the stick's speed; the idle when stopped, the run in the second zone, then a hard
/// fall, the wand attack, the jump, the slide and the water (each later test wins).
#[doc(alias = "func_80800444_bsmummove")]
pub fn walk_update<W: MumboBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    if world.player(player).stick.distance() == 0.0 {
        let block = world.player_mut(player);
        let heading = block.yaw.get();
        block.yaw.set_ideal(heading);
    }
    for (frame, kind) in STEPS {
        world.step_at_frame(player, frame, kind);
    }
    apply_mumbo_stick_speed(world, player);
    match world.player(player).stick.zone() {
        StickZone::Dead if world.player(player).physics.slower_than(WALK_STOPS_BELOW) => {
            next = PlayerStateId::MUMBO_IDLE;
        }
        StickZone::Second => next = PlayerStateId::MUMBO_RUN,
        _ => {}
    }
    next = next_from_input(world, player, next);
    world.set_state(player, next);
}

/// The walk's row of the state table (`bsmummove_entrypoint_4`).
#[doc(alias = "bsmummove_entrypoint_4")]
#[doc(alias = "_bsmummove_entrypoint_4")]
pub fn walk_hook<W: MumboBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(script, walk_exit, walk_enter, walk_update, mumbo_interrupt)
}

/// What both updates end in, over `next`: a hard fall, B, A, the slide, the water.
fn next_from_input<W: MumboBounds>(
    world: &mut W,
    player: PlayerSlot,
    next: PlayerStateId,
) -> PlayerStateId {
    let mut next = next;
    if world.player(player).is_falling_far() {
        next = PlayerStateId::MUMBO_FALL;
    }
    if world.button_pressed(player, ATTACK_BUTTON) {
        next = PlayerStateId::MUMBO_WAND_ATTACK;
    }
    if world.button_pressed(player, JUMP_BUTTON) {
        next = PlayerStateId::MUMBO_JUMP;
    }
    if world.player(player).slip_requested() {
        next = world.request_drone(player, DroneRequest::Slide);
    }
    if world.player(player).in_water() != 0 {
        next = PlayerStateId::MUMBO_SWIM_IDLE;
    }
    next
}
