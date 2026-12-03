//! The talon trot's seven movement states (TU `bs/btrot.c`, entry points 0 to 27): the start (0x14),
//! standing (0x15), walking (0x16), the jump (8), the end (0x17), the slide (0x45) and the fall (0x71),
//! each as `<state>_enter`, `_update`, `_exit` and the state table's getter `<state>_hook` (the
//! original's fourth entry of the row). The interrupt entries of the table's rows that the original
//! points at the shared answer (`func_80099B94`) are the thin hooks `talon_trot_*_interrupt`.
//!
//! The jump's and the fall's landing arms are one helper, `update_landing` (the originals are copies
//! that differ in the phase word's offset by one and in the order of one write nothing reads between).
//! A phase word beyond the arms runs no arm (the originals' `switch` has no `default`).
//!
//! Glitch candidate (a panic, one row in DEVIATIONS): the slide's floor normal without a horizontal
//! part ("talon trot: the slide's floor normal has no horizontal part"): the original reads an angle it
//! never wrote. The slide only reads the normal on a steep floor, where it has one.

use super::{
    FALL_DAMAGE_STATE, FALL_STATE, FEATHERY_FLAP_STATE, JUMP_BUTTON, RAT_A_TAT_RAP_STATE,
    STAND_STATE, TalonTrotBounds, WALK_STATE, WATER_LANDING_STATE, apply_trot_speed, by_shoes,
    enable_camera_rotation, enter_talon_trot_session, frame_delta, idle_animation,
    leave_talon_trot_session, locked_rest, set_trot_landing_phase, set_trot_slide_lock,
    set_walk_animation_speed, switch_trot_animation, take_off_shoes_on_b, talon_trot_end_interrupt,
    talon_trot_interrupt, trot_footsteps, trot_jump_state, trot_landing_phase, trot_next_state,
    trot_slide_lock, update_turbo_floor, walk_animation,
};
use crate::actors::player::input::Intent;
use crate::actors::player::input::stick::StickZone;
use crate::actors::player::{
    PlayerAnimUpdateMode, PlayerPhysicsMode, PlayerSlot, PlayerStateId, ShoesMode, StateHook,
    StateScript, StateTraits, TurnMode, YawUpdateMode,
};
use bt_core::math::angle::yaw_of_xz_vector;
use bt_core::math::scalar::{max_f32, remap_clamped};
use bt_render::animation::controller::PlaybackType;

/// The animation of the jump and of the fall.
const AIR_ANIMATION: i16 = 0x27;
/// The speed of the target speed above which the landing slides.
const SLIDE_SPEED: f32 = 220.0;

/// The state table's row of a state (the getter's `match`): the exit, the enter, the update and the
/// interrupt hook.
fn row<W: TalonTrotBounds>(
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

// ----------------------------------------------------------------- the start (0x14)

/// The start's enter (`bsbtrot_entrypoint_0`): the session, the turbo floor, the start animation once
/// (by the shoes), the modes, the speed 0, the squawk, and the camera's rotation left off.
#[doc(alias = "bsbtrot_entrypoint_0")]
pub fn talon_trot_enter<W: TalonTrotBounds>(world: &mut W, player: PlayerSlot) {
    enter_talon_trot_session(world, player);
    update_turbo_floor(world, player);
    let animation = by_shoes(world, player, 0x16, 0x16, 0x29F, 0xA0);
    let settings = *world.animation_settings();
    world
        .player_mut(player)
        .animation
        .play_once(&settings, animation, 1.0);
    world.set_modes(
        player,
        PlayerAnimUpdateMode::NORMAL,
        YawUpdateMode(1),
        TurnMode(2),
        PlayerPhysicsMode(2),
    );
    world.player_mut(player).physics.set_target_speed(0.0);
    world.play_squawk(player);
    enable_camera_rotation(world, player, false);
}

/// The start's update (`bsbtrot_entrypoint_1`): the camera's rotation on again, the floor's alignment;
/// the standing state when the animation has stopped, the decision of [`trot_next_state`] once it is
/// past its half.
#[doc(alias = "bsbtrot_entrypoint_1")]
pub fn talon_trot_update<W: TalonTrotBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    enable_camera_rotation(world, player, true);
    world.align_to_floor(player);
    let controller = world.player(player).animation.controller();
    if controller.is_stopped() {
        next = PlayerStateId::TALON_TROT_IDLE;
    }
    if controller.animation_timer() > 0.5 {
        next = trot_next_state(world, player, next);
    }
    world.set_state(player, next);
}

/// The start's exit (`bsbtrot_entrypoint_2`): the camera's rotation on again and the session's end.
#[doc(alias = "bsbtrot_entrypoint_2")]
pub fn talon_trot_exit<W: TalonTrotBounds>(world: &mut W, player: PlayerSlot) {
    enable_camera_rotation(world, player, true);
    leave_talon_trot_session(world, player);
}

/// The start's row of the state table (`bsbtrot_entrypoint_3`).
#[doc(alias = "bsbtrot_entrypoint_3")]
pub fn talon_trot_hook<W: TalonTrotBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        talon_trot_exit,
        talon_trot_enter,
        talon_trot_update,
        talon_trot_start_interrupt,
    )
}

/// The start's interrupt hook: the table's entry is the shared answer (`func_80099B94`).
pub fn talon_trot_start_interrupt<W: TalonTrotBounds>(world: &mut W, player: PlayerSlot) {
    world.answer_interrupt(player);
}

// -------------------------------------------------------------- standing (0x15)

/// The standing state's enter (`bsbtrot_entrypoint_4`): the standing loop by the shoes (the springy
/// step shoes first), the modes, the speed 0 and the session.
#[doc(alias = "bsbtrot_entrypoint_4")]
pub fn talon_trot_idle_enter<W: TalonTrotBounds>(world: &mut W, player: PlayerSlot) {
    let (animation, duration) = if shoes_are(world, player, ShoesMode::SPRINGY_STEP_SHOES) {
        (0x29B, 1.3)
    } else if shoes_are(world, player, ShoesMode::CLAW_CLAMBER_BOOTS) {
        (0x86, 1.3)
    } else {
        (0x26, 1.2)
    };
    let settings = *world.animation_settings();
    world
        .player_mut(player)
        .animation
        .play_loop_smooth(&settings, animation, duration);
    world.set_modes(
        player,
        PlayerAnimUpdateMode::NORMAL,
        YawUpdateMode(1),
        TurnMode(1),
        PlayerPhysicsMode(2),
    );
    world.player_mut(player).physics.set_target_speed(0.0);
    enter_talon_trot_session(world, player);
}

/// The standing state's update (`bsbtrot_entrypoint_5`): the standing animation, the shoes off on B,
/// the turbo floor and dust, the floor's alignment, and the decision of [`trot_next_state`] turned by
/// the player's flags.
#[doc(alias = "bsbtrot_entrypoint_5")]
pub fn talon_trot_idle_update<W: TalonTrotBounds>(world: &mut W, player: PlayerSlot) {
    let animation = idle_animation(world, player);
    switch_trot_animation(world, player, animation);
    take_off_shoes_on_b(world, player);
    update_turbo_floor(world, player);
    if shoes_are(world, player, ShoesMode::TURBO_TRAINERS) {
        world.turbo_dust(player);
    }
    world.align_to_floor(player);
    let next = trot_next_state(world, player, PlayerStateId::NONE);
    let next = world.state_from_flags(player, next);
    world.set_state(player, next);
}

/// The standing state's exit (`bsbtrot_entrypoint_6`, K&R).
#[doc(alias = "bsbtrot_entrypoint_6")]
pub fn talon_trot_idle_exit<W: TalonTrotBounds>(world: &mut W, player: PlayerSlot) {
    leave_talon_trot_session(world, player);
}

/// The standing state's row (`bsbtrot_entrypoint_7`): the interrupt is [`talon_trot_interrupt`].
#[doc(alias = "bsbtrot_entrypoint_7")]
pub fn talon_trot_idle_hook<W: TalonTrotBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        talon_trot_idle_exit,
        talon_trot_idle_enter,
        talon_trot_idle_update,
        talon_trot_interrupt,
    )
}

// --------------------------------------------------------------- walking (0x16)

/// The walk's enter (`bsbtrot_entrypoint_8`): the walking loop by the shoes, the modes, the session
/// and the walk animation's speed range.
#[doc(alias = "bsbtrot_entrypoint_8")]
pub fn talon_trot_walk_enter<W: TalonTrotBounds>(world: &mut W, player: PlayerSlot) {
    let animation = walk_animation(world, player);
    let settings = *world.animation_settings();
    world
        .player_mut(player)
        .animation
        .play_loop_smooth(&settings, animation, 0.53);
    world.set_modes(
        player,
        PlayerAnimUpdateMode::SCALE_TO_HORIZONTAL_SPEED,
        YawUpdateMode(1),
        TurnMode(1),
        PlayerPhysicsMode(2),
    );
    enter_talon_trot_session(world, player);
    set_walk_animation_speed(world, player);
}

/// The walk's update (`bsbtrot_entrypoint_9`): the speed range, the turbo floor, the walk animation,
/// the floor's alignment, the stick's speed and the footsteps; the standing state when the stick is
/// let go and the player has slowed down, the fall, the end, the jump, the slide and the water (the
/// last that applies wins), turned by the player's flags.
#[doc(alias = "bsbtrot_entrypoint_9")]
pub fn talon_trot_walk_update<W: TalonTrotBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    take_off_shoes_on_b(world, player);
    set_walk_animation_speed(world, player);
    update_turbo_floor(world, player);
    let animation = walk_animation(world, player);
    switch_trot_animation(world, player, animation);
    world.align_to_floor(player);
    apply_trot_speed(world, player);
    trot_footsteps(world, player);
    let block = world.player(player);
    if block.stick.zone() == StickZone::Dead && block.physics.slower_than(1.0) {
        next = PlayerStateId::TALON_TROT_IDLE;
    }
    if world.falling_far(player) {
        next = PlayerStateId::TALON_TROT_FALL;
    }
    if super::trot_end_wanted(world, player) {
        next = PlayerStateId::TALON_TROT_END;
    }
    if world.button_pressed(player, JUMP_BUTTON) {
        next = trot_jump_state(world, player, next);
    }
    if world.sliding_on_steep(player) {
        next = PlayerStateId::TALON_TROT_SLIDE;
    }
    if world.in_water(player) {
        next = PlayerStateId::SWIM;
    }
    let next = world.state_from_flags(player, next);
    world.set_state(player, next);
}

/// The walk's exit (`bsbtrot_entrypoint_10`, K&R).
#[doc(alias = "bsbtrot_entrypoint_10")]
pub fn talon_trot_walk_exit<W: TalonTrotBounds>(world: &mut W, player: PlayerSlot) {
    leave_talon_trot_session(world, player);
}

/// The walk's row (`bsbtrot_entrypoint_11`): the interrupt is [`talon_trot_interrupt`].
#[doc(alias = "bsbtrot_entrypoint_11")]
pub fn talon_trot_walk_hook<W: TalonTrotBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        talon_trot_walk_exit,
        talon_trot_walk_enter,
        talon_trot_walk_update,
        talon_trot_interrupt,
    )
}

// ----------------------------------------------------------------- the jump (8)

/// Starts the animation of the jump and of the fall (the shared opening of `bsbtrot_entrypoint_12`,
/// `_20` and `_24`: the controller reset, the animation 0x27).
fn open_air_animation<W: TalonTrotBounds>(world: &mut W, player: PlayerSlot) {
    let settings = *world.animation_settings();
    let controller = world.player_mut(player).animation.controller_mut();
    controller.reset(&settings);
    controller.set_animation_index(AIR_ANIMATION);
}

/// The jump's enter (`bsbtrot_entrypoint_12`): the jump's animation (the first 0.4002 of it, once, from
/// 0.2), the session, the modes, the heading of the stick, the stick's speed, the take-off of 693.5
/// under a gravity of -1200, and the voice.
#[doc(alias = "bsbtrot_entrypoint_12")]
pub fn talon_trot_jump_enter<W: TalonTrotBounds>(world: &mut W, player: PlayerSlot) {
    open_air_animation(world, player);
    let controller = world.player_mut(player).animation.controller_mut();
    controller.set_duration(1.4);
    controller.set_transition_duration(0.1);
    controller.set_start(0.2);
    controller.set_subrange(0.0, 0.4002);
    controller.set_playback_type(PlaybackType::Once);
    controller.start();
    enter_talon_trot_session(world, player);
    let block = world.player_mut(player);
    block
        .animation
        .set_update_mode(PlayerAnimUpdateMode::NORMAL);
    block.yaw.set_update_mode(YawUpdateMode(1));
    block.turn_control.set_mode(TurnMode(3));
    world.set_physics_mode(player, PlayerPhysicsMode(6));
    if world.player(player).stick.distance() != 0.0 {
        let angle = world.stick_angle_in_view(player);
        world.player_mut(player).yaw.set_ideal(angle);
    }
    let ideal = world.player(player).yaw.ideal();
    world.player_mut(player).physics.set_target_yaw(ideal);
    apply_trot_speed(world, player);
    let block = world.player_mut(player);
    let yaw = block.yaw.ideal();
    let speed = block.physics.target_speed();
    block.physics.set_horizontal_velocity(yaw, speed);
    block.physics.set_vertical_velocity(693.5);
    block.physics.set_gravity(-1200.0);
    world.play_voice(player, 0x4432, 1.0);
    set_trot_landing_phase(&mut world.player_mut(player).scratch, 0);
}

/// The jump's update (`bsbtrot_entrypoint_13`): the turbo floor and dust, the horizontal speed (stopped
/// while the flag 0x0F is set), the gravity let go with the button, the landing's phases (the first
/// waits for the rising animation to stop), the first person's flap and rap by the shoes, and the tail
/// of `airborne_next_state`.
#[doc(alias = "bsbtrot_entrypoint_13")]
pub fn talon_trot_jump_update<W: TalonTrotBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    update_turbo_floor(world, player);
    steer_speed(world, player);
    let velocity = world.player(player).physics.velocity();
    if world.button_released(player, JUMP_BUTTON) && velocity.y > 0.0 {
        world.reset_gravity(player);
    }
    if trot_landing_phase(&world.player(player).scratch) == 0 {
        let block = world.player_mut(player);
        let controller = block.animation.controller_mut();
        if controller.is_stopped() {
            controller.set_subrange(0.0, 0.4653);
            controller.set_duration(10.0);
            controller.set_playback_type(PlaybackType::Once);
            set_trot_landing_phase(&mut block.scratch, 1);
        }
    } else {
        next = update_landing(world, player, 1);
    }
    match world.player(player).shoes.mode() {
        ShoesMode::NONE | ShoesMode::AVAILABLE => {
            if world.wants(player, Intent::AirFlap) {
                next = FEATHERY_FLAP_STATE;
            }
            if world.wants(player, Intent::RatATatRap) {
                next = RAT_A_TAT_RAP_STATE;
            }
        }
        _ => {}
    }
    let next = airborne_next_state(world, player, next);
    world.set_state(player, next);
}

/// The jump's exit (`bsbtrot_entrypoint_14`, K&R): the gravity back to the default and the session's end.
#[doc(alias = "bsbtrot_entrypoint_14")]
pub fn talon_trot_jump_exit<W: TalonTrotBounds>(world: &mut W, player: PlayerSlot) {
    world.reset_gravity(player);
    leave_talon_trot_session(world, player);
}

/// The jump's row (`bsbtrot_entrypoint_15`): the interrupt is the shared answer.
#[doc(alias = "bsbtrot_entrypoint_15")]
pub fn talon_trot_jump_hook<W: TalonTrotBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        talon_trot_jump_exit,
        talon_trot_jump_enter,
        talon_trot_jump_update,
        talon_trot_jump_interrupt,
    )
}

/// The jump's interrupt hook: the table's entry is the shared answer (`func_80099B94`).
pub fn talon_trot_jump_interrupt<W: TalonTrotBounds>(world: &mut W, player: PlayerSlot) {
    world.answer_interrupt(player);
}

// ---------------------------------------------------------------- the end (0x17)

/// The end's enter (`bsbtrot_entrypoint_16`): the stopping animation once, the animation's update mode,
/// the speed 0 and the model facing.
#[doc(alias = "bsbtrot_entrypoint_16")]
pub fn talon_trot_end_enter<W: TalonTrotBounds>(world: &mut W, player: PlayerSlot) {
    let settings = *world.animation_settings();
    let block = world.player_mut(player);
    block.animation.play_once(&settings, 7, 0.6);
    block
        .animation
        .set_update_mode(PlayerAnimUpdateMode::NORMAL);
    block.physics.set_target_speed(0.0);
    block.set_model_facing(1);
}

/// The end's update (`bsbtrot_entrypoint_17`): the standing state when the animation has stopped, the
/// walk once it is past 0.3 with the stick pushed, the fall, and the state of the control lock's rest
/// (the last that applies wins).
#[doc(alias = "bsbtrot_entrypoint_17")]
pub fn talon_trot_end_update<W: TalonTrotBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    let block = world.player(player);
    if block.animation.is_stopped() {
        next = STAND_STATE;
    }
    if block.animation.timer() > 0.3 && block.stick.zone() != StickZone::Dead {
        next = WALK_STATE;
    }
    if world.falling_far(player) {
        next = FALL_STATE;
    }
    if world.is_locked(player) {
        next = locked_rest(world, player);
    }
    world.set_state(player, next);
}

/// The end's exit (`bsbtrot_entrypoint_18`): the model faces backward when the next state is a trot
/// state too; then the session's end.
#[doc(alias = "bsbtrot_entrypoint_18")]
pub fn talon_trot_end_exit<W: TalonTrotBounds>(world: &mut W, player: PlayerSlot) {
    let table = &world.players().state_table;
    if world
        .player(player)
        .state
        .next_has(table, StateTraits::TALON_TROT)
    {
        world.player_mut(player).set_model_facing(2);
    }
    leave_talon_trot_session(world, player);
}

/// The end's row (`bsbtrot_entrypoint_19`): the interrupt is [`talon_trot_end_interrupt`].
#[doc(alias = "bsbtrot_entrypoint_19")]
pub fn talon_trot_end_hook<W: TalonTrotBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        talon_trot_end_exit,
        talon_trot_end_enter,
        talon_trot_end_update,
        talon_trot_end_interrupt,
    )
}

// --------------------------------------------------------------- the slide (0x45)

/// The slide's enter (`bsbtrot_entrypoint_20`): the jump's animation stopped at 0.069, the session,
/// the modes, the heading of the ideal yaw, the speed 0, the slide's sound and the lock of 1 second.
/// The face and the rates the session set are set again (kept).
#[doc(alias = "bsbtrot_entrypoint_20")]
pub fn talon_trot_slide_enter<W: TalonTrotBounds>(world: &mut W, player: PlayerSlot) {
    open_air_animation(world, player);
    let controller = world.player_mut(player).animation.controller_mut();
    controller.set_start(0.069);
    controller.set_playback_type(PlaybackType::Stopped);
    controller.start();
    enter_talon_trot_session(world, player);
    world.set_modes(
        player,
        PlayerAnimUpdateMode::NORMAL,
        YawUpdateMode(1),
        TurnMode(3),
        PlayerPhysicsMode(3),
    );
    let block = world.player_mut(player);
    let ideal = block.yaw.ideal();
    block.physics.set_target_yaw(ideal);
    let yaw = block.yaw.ideal();
    let speed = block.physics.target_speed();
    block.physics.set_horizontal_velocity(yaw, speed);
    block.appearance.set_expression(1);
    block.appearance.set_leg_pose(1);
    block.pitch.set_rate(1000.0, 12.0);
    block.roll.set_rate(1000.0, 12.0);
    block.physics.set_target_speed(0.0);
    world.play_slide_loop(player);
    set_trot_slide_lock(&mut world.player_mut(player).scratch, 1.0);
}

/// The slide's update (`bsbtrot_entrypoint_21`): the turbo floor and dust, the slide's sound, the
/// jump's lock counted down; on a steep floor the heading follows the floor's normal at the speed its
/// pitch asks for (550 at 20 degrees to 700 at 60), else the standing state; the water; and a jump
/// once the lock is out on a stable floor.
///
/// # Panics
///
/// For a floor normal without a horizontal part under a steep slide, where the original reads an angle
/// it never wrote.
#[doc(alias = "bsbtrot_entrypoint_21")]
pub fn talon_trot_slide_update<W: TalonTrotBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    update_turbo_floor(world, player);
    if shoes_are(world, player, ShoesMode::TURBO_TRAINERS) {
        world.turbo_dust(player);
    }
    world.play_slide_loop(player);
    let delta = frame_delta(world);
    let scratch = &mut world.player_mut(player).scratch;
    let lock = max_f32(trot_slide_lock(scratch) - delta, 0.0);
    set_trot_slide_lock(scratch, lock);
    if world.sliding_on_steep(player) {
        let normal = world.floor_normal(player);
        let yaw = yaw_of_xz_vector(&normal)
            .expect("talon trot: the slide's floor normal has no horizontal part");
        world.align_to_floor(player);
        let pitch = world.player(player).pitch.ideal();
        let speed = remap_clamped(pitch, 20.0, 60.0, 550.0, 700.0);
        let block = world.player_mut(player);
        block.physics.set_target_speed(speed);
        block.physics.set_target_yaw(yaw);
        world.puff_alternating(player);
    } else {
        next = PlayerStateId::TALON_TROT_IDLE;
    }
    if world.in_water(player) {
        next = PlayerStateId::SWIM;
    }
    if trot_slide_lock(&world.player(player).scratch) == 0.0
        && world.button_pressed(player, JUMP_BUTTON)
        && world.is_stable(player)
    {
        next = trot_jump_state(world, player, next);
    }
    world.set_state(player, next);
}

/// The slide's exit (`bsbtrot_entrypoint_22`, K&R).
#[doc(alias = "bsbtrot_entrypoint_22")]
pub fn talon_trot_slide_exit<W: TalonTrotBounds>(world: &mut W, player: PlayerSlot) {
    leave_talon_trot_session(world, player);
}

/// The slide's row (`bsbtrot_entrypoint_23`): the interrupt is the shared answer.
#[doc(alias = "bsbtrot_entrypoint_23")]
pub fn talon_trot_slide_hook<W: TalonTrotBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        talon_trot_slide_exit,
        talon_trot_slide_enter,
        talon_trot_slide_update,
        talon_trot_slide_interrupt,
    )
}

/// The slide's interrupt hook: the table's entry is the shared answer (`func_80099B94`).
pub fn talon_trot_slide_interrupt<W: TalonTrotBounds>(world: &mut W, player: PlayerSlot) {
    world.answer_interrupt(player);
}

// ---------------------------------------------------------------- the fall (0x71)

/// The fall's enter (`bsbtrot_entrypoint_24`): the jump's animation stopped at 0.4653 (1.4 seconds),
/// the session, the modes, the heading of the ideal yaw and the stick's speed.
#[doc(alias = "bsbtrot_entrypoint_24")]
pub fn talon_trot_fall_enter<W: TalonTrotBounds>(world: &mut W, player: PlayerSlot) {
    open_air_animation(world, player);
    let controller = world.player_mut(player).animation.controller_mut();
    controller.set_duration(1.4);
    controller.set_start(0.4653);
    controller.set_playback_type(PlaybackType::Stopped);
    controller.start();
    enter_talon_trot_session(world, player);
    world.set_modes(
        player,
        PlayerAnimUpdateMode::NORMAL,
        YawUpdateMode(1),
        TurnMode(3),
        PlayerPhysicsMode(6),
    );
    let block = world.player_mut(player);
    let ideal = block.yaw.ideal();
    block.physics.set_target_yaw(ideal);
    apply_trot_speed(world, player);
    let block = world.player_mut(player);
    let yaw = block.yaw.ideal();
    let speed = block.physics.target_speed();
    block.physics.set_horizontal_velocity(yaw, speed);
    set_trot_landing_phase(&mut block.scratch, 0);
}

/// The fall's update (`bsbtrot_entrypoint_25`): the turbo floor and dust, the horizontal speed, the
/// landing's phases and the tail of `airborne_next_state`.
#[doc(alias = "bsbtrot_entrypoint_25")]
pub fn talon_trot_fall_update<W: TalonTrotBounds>(world: &mut W, player: PlayerSlot) {
    update_turbo_floor(world, player);
    steer_speed(world, player);
    let next = update_landing(world, player, 0);
    let next = airborne_next_state(world, player, next);
    world.set_state(player, next);
}

/// The fall's exit (`bsbtrot_entrypoint_26`, K&R).
#[doc(alias = "bsbtrot_entrypoint_26")]
pub fn talon_trot_fall_exit<W: TalonTrotBounds>(world: &mut W, player: PlayerSlot) {
    leave_talon_trot_session(world, player);
}

/// The fall's row (`bsbtrot_entrypoint_27`): the interrupt is the shared answer.
#[doc(alias = "bsbtrot_entrypoint_27")]
pub fn talon_trot_fall_hook<W: TalonTrotBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        talon_trot_fall_exit,
        talon_trot_fall_enter,
        talon_trot_fall_update,
        talon_trot_fall_interrupt,
    )
}

/// The fall's interrupt hook: the table's entry is the shared answer (`func_80099B94`).
pub fn talon_trot_fall_interrupt<W: TalonTrotBounds>(world: &mut W, player: PlayerSlot) {
    world.answer_interrupt(player);
}

// ---------------------------------------------------------- shared by the air states

/// Whether the shoes' mode is `mode`.
fn shoes_are<W: TalonTrotBounds>(world: &W, player: PlayerSlot, mode: ShoesMode) -> bool {
    crate::actors::player::input::conditions::shoes_mode_is(world, player, mode)
}

/// The air states' horizontal speed: the turbo floor's dust for the turbo trainers, then stopped while
/// the flag 0x0F is set, else the stick's speed.
fn steer_speed<W: TalonTrotBounds>(world: &mut W, player: PlayerSlot) {
    if shoes_are(world, player, ShoesMode::TURBO_TRAINERS) {
        world.turbo_dust(player);
    }
    if world
        .player(player)
        .flags
        .get(crate::actors::player::PlayerFlagId::FALL_HANDLED)
        != 0
    {
        world.player_mut(player).physics.stop_horizontal();
    } else {
        apply_trot_speed(world, player);
    }
}

/// The landing arms of the jump (`bsbtrot_entrypoint_13`'s phases 1 to 5, `offset` 1) and of the fall
/// (`bsbtrot_entrypoint_25`'s phases 0 to 4, `offset` 0): the step is the phase word less the offset;
/// each step moves the word on by one. Step 0 waits for the ground, 1 touches down, 2 and 3 slide on,
/// 4 ends in the standing state once the animation has stopped. The state the arms ask for is
/// [`PlayerStateId::NONE`] unless the last step ends.
fn update_landing<W: TalonTrotBounds>(
    world: &mut W,
    player: PlayerSlot,
    offset: u32,
) -> PlayerStateId {
    let phase = trot_landing_phase(&world.player(player).scratch);
    let Some(step) = phase.checked_sub(offset) else {
        return PlayerStateId::NONE;
    };
    match step {
        0 => {
            if world.about_to_land(player, 0x8C) {
                let block = world.player_mut(player);
                let controller = block.animation.controller_mut();
                controller.set_subrange(0.0, 0.7328);
                controller.set_duration(1.4);
                controller.set_playback_type(PlaybackType::Once);
                set_trot_landing_phase(&mut block.scratch, phase + 1);
            }
        }
        1 => {
            world.align_to_floor(player);
            if world.is_stable(player) {
                world.refresh_footsteps(player);
                let block = world.player_mut(player);
                let controller = block.animation.controller_mut();
                controller.set_subrange(0.0, 0.8798);
                controller.set_duration(0.9);
                controller.set_playback_type(PlaybackType::Once);
                block.turn_control.set_mode(TurnMode(1));
                set_trot_landing_phase(&mut block.scratch, phase + 1);
                slide_if_fast(world, player);
                world.puff_alternating(player);
            }
        }
        2 | 3 => {
            slide_if_fast(world, player);
            world.align_to_floor(player);
            let block = world.player_mut(player);
            let controller = block.animation.controller_mut();
            if controller.is_stopped() {
                let (end, duration) = if step == 2 { (0.8898, 2.0) } else { (1.0, 1.2) };
                controller.set_subrange(0.0, end);
                controller.set_duration(duration);
                controller.set_playback_type(PlaybackType::Once);
                set_trot_landing_phase(&mut block.scratch, phase + 1);
            }
            world.puff_alternating(player);
        }
        4 => {
            slide_if_fast(world, player);
            world.align_to_floor(player);
            if world.player(player).animation.controller().is_stopped() {
                return PlayerStateId::TALON_TROT_IDLE;
            }
        }
        _ => {}
    }
    PlayerStateId::NONE
}

/// The slide's sound loop while the speed asked for is above 220.
fn slide_if_fast<W: TalonTrotBounds>(world: &mut W, player: PlayerSlot) {
    if world.player(player).physics.target_speed() > SLIDE_SPEED {
        world.play_slide_loop(player);
    }
}

/// The air states' tail (`bsbtrot_entrypoint_13` and `_25`): into the water the water's landing; on a
/// stable floor the jump button asks for [`trot_jump_state`] and a steep floor for the slide; a fall
/// that will hurt asks for the fall's damage (the last that applies wins).
fn airborne_next_state<W: TalonTrotBounds>(
    world: &mut W,
    player: PlayerSlot,
    next: PlayerStateId,
) -> PlayerStateId {
    let mut state = next;
    if world.in_water(player) {
        state = WATER_LANDING_STATE;
    }
    if world.is_stable(player) {
        if world.button_pressed(player, JUMP_BUTTON) {
            state = trot_jump_state(world, player, state);
        }
        if world.sliding_on_steep(player) {
            state = PlayerStateId::TALON_TROT_SLIDE;
        }
    }
    if world.will_take_fall_damage(player) {
        state = FALL_DAMAGE_STATE;
    }
    state
}
