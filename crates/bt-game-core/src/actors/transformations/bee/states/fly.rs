//! `actors::transformations::bee::states::fly` (TU `bs/beefly.c`, overlay `bsbeefly`): the bee's
//! five states in the air: take-off (0x8B), flight (0x8C), rest in the air (0x8D), the knock-back
//! in the air (0xC0) and the crash (0x18C). Each wraps the session of [`super`]; the four flight
//! states share a second session (the `BEE_FLYING` trait of the states: the flight's start and
//! end, the sting's stack, the buzz, the boost) in [`enter_bee_flight`] / [`leave_bee_flight`].
//!
//! The take-off's and the flight's phases are raw words of the scratch (+0x15C; the plan's O2).
//!
//! Equivalence decisions:
//! - The boost's animation durations and pitch bonuses (`D_80800E28_bsbeefly`,
//!   `D_80800E3C_bsbeefly`) are ROM content and not written into the port: they are the services
//!   [`super::BeeServices::boost_animation_duration`] and [`super::BeeServices::boost_pitch_bonus`]. The
//!   original asks whether the bonus's entry is the table's first one (a pointer compare): the
//!   port asks whether the boost level is not 0 (the same table, the same index).
//! - The functions of the flight owner (`bafly_*`) that need a world are called as they are
//!   ([`start_flight`], [`take_off`], [`crash_launch`], …); the first person's ride is a service.

use super::{
    BeeBounds, DIVE_TRAIL, WING_PUFF, answer_hook, enter_bee_session, frame_delta,
    leave_bee_session, row, set_modes, set_state, update_bee_session,
};
use crate::actors::player::abilities::egg_selection::EggOptions;
use crate::actors::player::movement::flight::{
    crash_launch, end_launch, flight_next_state, landing_next_state, leave_flight, start_flight,
    stop_wing_sound, take_off, update_wing_sound,
};
use crate::actors::player::movement::physics::{reset_gravity, reset_terminal_velocity};
use crate::actors::player::state_machine::state_has;
use crate::actors::player::states::answers::StateAnswers;
use crate::actors::player::states::rest::{RestBounds, enter_rest, leave_rest, update_rest};
use crate::actors::player::{
    InterruptId, InterruptReply, PlayerAnimUpdateMode, PlayerFlagId, PlayerPhysicsMode, PlayerSlot,
    PlayerStateId, StateHook, StateScript, StateTraits, TurnMode, YawUpdateMode,
};
use crate::actors::transformations::bee::{start_buzz, sting, stop_buzz, update_buzz};
use crate::actors::transformations::detonator::states::answer_interrupt_later_hook;
use bt_core::math::scalar::remap_clamped;
use bt_core::math::trig::normalize_degrees;
use bt_input::mapping::ControllerButton;

// ================================================================== the constants

/// The sting's button (`bakey_held(player, 1)`), the jump button, the dive's button and the turn's
/// button (`bakey_held(player, 3)`).
const STING_BUTTON: ControllerButton = ControllerButton::Z;
const JUMP_BUTTON: ControllerButton = ControllerButton::A;
const DIVE_BUTTON: ControllerButton = ControllerButton::B;
const TURN_BUTTON: ControllerButton = ControllerButton::R;
/// The flag `9`: the player does not fly on by itself.
const HOLD_FLAG: PlayerFlagId = PlayerFlagId(9);

/// The wing puff's offset: x and z in -30 to 30, y 30 above plus 0 to 30.
const PUFF_SPREAD: f32 = 30.0;
const PUFF_LIFT: f32 = 30.0;
/// The dive trail's emitter slot and how high above the player it starts.
const TRAIL_EMITTER_SLOT: u32 = 0x22;
const TRAIL_LIFT: f32 = 45.0;

/// The take-off's animation and its duration, the flight's loop and its duration.
const TAKE_OFF_ANIMATION: (i32, f32) = (0x1DF, 1.5);
const FLY_ANIMATION: (i32, f32) = (0x1DC, 0.38);
/// The take-off's gravity, where its animation lifts off and the lift's vertical velocity and
/// voice.
const TAKE_OFF_GRAVITY: f32 = -1200.0;
const LIFT_OFF_AT: f32 = 0.266;
const LIFT_OFF_VELOCITY: f32 = 1600.0;
const LIFT_OFF_VOICE: (i32, f32) = (0x406, 0.7);
/// The camera type the flight forces.
const FLY_CAMERA: u8 = 0x16;
/// The flight's speed when it is not held, the boost's height limit and its time.
const FLY_SPEED: f32 = 600.0;
const BOOST_HEIGHT_LIMIT: f32 = 27500.0;
const BOOST_TIME: f32 = 1.0;
/// The boost's climb per level, the flight's pitch limits and the stick's pitch ranges.
const CLIMB_PER_LEVEL: f32 = 400.0;
const PITCH_BY_STICK: (f32, f32) = (300.0, 80.0);
/// The buzz's pitch: the base, the dive's bonus.
const BUZZ_BASE_PITCH: f32 = 0.9;
const DIVE_PITCH_BONUS: f32 = 0.12;
/// The diving fall's pitch adjustment: below the pitch 300 the buzz's pitch rises over 0 to 80
/// degrees by up to 0.23, above the pitch 80 it falls over 300 to 360 degrees by up to 0.2 (the
/// second test overrides the first where both hold).
const ADJUST_LOW: (f32, f32, f32, f32) = (0.0, 80.0, 0.0, 0.23);
const ADJUST_HIGH: (f32, f32, f32, f32) = (300.0, 360.0, -0.2, 0.0);
const ADJUST_LOW_BELOW: f32 = 300.0;
const ADJUST_HIGH_ABOVE: f32 = 80.0;
/// The pitch of the climb: how far the ideal falls back, and the band it jumps over.
const CLIMB_BACK: f32 = 30.0;
const CLIMB_BAND: (f32, f32) = (80.0, 300.0);
/// The flight's physics: the pitch limits, the speed, the gravity and terminal velocity, and the
/// two pairs (gravity, terminal) at the top for the dive and the plain flight.
const FLIGHT_LIMITS: (f32, f32, f32, f32, f32) = (300.0, 80.0, 600.0, -300.0, -99.9);
const DIVE_TOP: (f32, f32) = (-1500.0, -1800.0);
const PLAIN_TOP: (f32, f32) = (-700.0, -1000.0);
/// The dive's speed's factor.
const DIVE_SPEED_FACTOR: f32 = 3.5;
/// What the flight's session sets: the sting's settings, the model's offset height, the yaw's
/// mode, the roll's rate, the gravity and the terminal velocity.
const FLIGHT_STING: (f32, f32, f32) = (6000.0, 0.2, 12000.0);
const FLIGHT_OFFSET_HEIGHT: f32 = 65.0;
const FLIGHT_YAW_MODE: YawUpdateMode = YawUpdateMode(3);
const FLIGHT_ROLL_RATE: (f32, f32) = (500.0, 2.0);
const FLIGHT_GRAVITY: f32 = -300.0;
const FLIGHT_TERMINAL: f32 = -99.9;
/// The flying camera's distance, limit and speed.
const FLYING_CAMERA: (f32, f32, f32) = (2.0, 2000.0, 350.0);
/// The steering: the yaw's bounded speed limit; the yaw's rate, the turn and the roll limit of
/// the stick's x with the turn button held and without it.
const STEER_LIMIT: f32 = 500.0;
const STEER_TURNING: (f32, f32, f32) = (30.0, 6.0, 85.0);
const STEER_PLAIN: (f32, f32, f32) = (2.0, 3.0, 65.0);
/// The crash's and the knock-back's animation and duration.
const OW_ANIMATION: (i32, f32) = (0x1E0, 1.0);
const BONK_LAUNCH: (i32, i32, f32) = (1, 0xD3, 1.2);

/// The take-off's phases and the flight's (the scratch word +0x15C).
const TAKE_OFF_RISING: u32 = 0;
const TAKE_OFF_CLIMBING: u32 = 1;
const FLY_STARTING: u32 = 0;
const FLY_CLIMBING: u32 = 1;

// ================================================================== the particles

/// The wing's puff at a random offset around the player (`func_80800000_bsbeefly`).
#[doc(alias = "func_80800000_bsbeefly")]
pub fn spawn_wing_puff<W: BeeBounds>(world: &mut W, player: PlayerSlot) {
    let mut position = world.player(player).position.get();
    position.x += world.random_in(-PUFF_SPREAD, PUFF_SPREAD);
    position.y += PUFF_LIFT + world.random_in(0.0, PUFF_SPREAD);
    position.z += world.random_in(-PUFF_SPREAD, PUFF_SPREAD);
    world.create_puff(&position, WING_PUFF);
}

/// The dive's trail (`func_808000A4_bsbeefly`): a script on the shared emitter, 45 above the
/// player.
#[doc(alias = "func_808000A4_bsbeefly")]
pub fn spawn_dive_trail<W: BeeBounds>(world: &mut W, player: PlayerSlot) {
    let emitter = world.slot_emitter(TRAIL_EMITTER_SLOT);
    let mut position = world.player(player).position.get();
    position.y += TRAIL_LIFT;
    world.run_particle_script(emitter, &position, 1.0, DIVE_TRAIL);
}

// ================================================================== the flight session

/// Leaves the flight (`func_808002E4_bsbeefly`): unless the next state flies too, the model's
/// offset, the roll's and the pitch's ideals, the forced camera, the gravity, the terminal
/// velocity, the boost, the buzz, the sting's stack, the wing sound and the first person's ride
/// are put back, and the egg option is set.
#[doc(alias = "func_808002E4_bsbeefly")]
pub fn leave_bee_flight<W: BeeBounds>(world: &mut W, player: PlayerSlot) {
    let next = world.player(player).state.next();
    if state_has(&world.players().state_table, next, StateTraits::BEE_FLYING) {
        return;
    }
    let block = world.player_mut(player);
    block.model.set_offset_height(0.0);
    block.roll.set_ideal(0.0);
    block.pitch.set_ideal(0.0);
    world.clear_forced_camera(player);
    reset_gravity(world, player);
    reset_terminal_velocity(world, player);
    world.player_mut(player).boost.set_enabled(0);
    stop_buzz(world, player);
    world.player_mut(player).bee.pop_sting();
    stop_wing_sound(world, player);
    world.set_first_person_ride(player, false);
    world
        .player_mut(player)
        .egg_selection
        .set_option(EggOptions::NO_CYCLE, true);
}

/// Enters the flight (`func_8080039C_bsbeefly`): unless the previous state flew too, the flight
/// starts, the sting's stack takes a settings entry, the model's offset, the yaw's mode, the
/// roll's rate, the pitch's rate, the gravity, the terminal velocity, the boost, the buzz and the
/// first person's ride are set.
#[doc(alias = "func_8080039C_bsbeefly")]
pub fn enter_bee_flight<W: BeeBounds>(world: &mut W, player: PlayerSlot) {
    let previous = world.player(player).state.previous();
    if state_has(
        &world.players().state_table,
        previous,
        StateTraits::BEE_FLYING,
    ) {
        return;
    }
    start_flight(world, player);
    let block = world.player_mut(player);
    block.bee.push_sting();
    block
        .bee
        .set_sting(FLIGHT_STING.0, FLIGHT_STING.1, FLIGHT_STING.2);
    block.model.set_offset_height(FLIGHT_OFFSET_HEIGHT);
    block.yaw.set_update_mode(FLIGHT_YAW_MODE);
    block.roll.set_rate(FLIGHT_ROLL_RATE.0, FLIGHT_ROLL_RATE.1);
    block.flight_pitch_rate();
    block.physics.set_gravity(FLIGHT_GRAVITY);
    block.physics.set_terminal_velocity(FLIGHT_TERMINAL);
    block.boost.clear();
    block.boost.set_enabled(1);
    start_buzz(world, player);
    world.set_first_person_ride(player, true);
}

/// The flight's steering (`func_80800480_bsbeefly`): the flying camera, the stick's x steers the
/// roll and the yaw (faster with the turn button held), the look scale scales the turn.
#[doc(alias = "func_80800480_bsbeefly")]
pub fn steer_bee<W: BeeBounds>(world: &mut W, player: PlayerSlot) {
    let stick_x = world.player(player).stick.x();
    world.set_flying_camera(player, FLYING_CAMERA.0, FLYING_CAMERA.1, FLYING_CAMERA.2);
    let (rate, turn, roll_limit) = if world.button_held(player, TURN_BUTTON) {
        STEER_TURNING
    } else {
        STEER_PLAIN
    };
    let block = world.player_mut(player);
    block.yaw.set_bounded_speed(STEER_LIMIT, rate);
    block
        .roll
        .set_ideal(remap_clamped(stick_x, -1.0, 1.0, -roll_limit, roll_limit));
    let mut yaw_delta = remap_clamped(stick_x, -1.0, 1.0, turn, -turn);
    yaw_delta *= block.first_person.look_scale();
    let yaw = block.yaw.ideal();
    block.yaw.set_ideal(yaw + yaw_delta);
}

// ================================================================== take-off (0x8B)

/// The take-off's enter (`func_8080010C_bsbeefly`): the session, the animation once, the modes,
/// the yaw from the stick, no speed, the gravity and the phase 0.
#[doc(alias = "func_8080010C_bsbeefly")]
pub fn take_off_enter<W: BeeBounds>(world: &mut W, player: PlayerSlot) {
    enter_bee_session(world, player);
    let settings = *world.animation_settings();
    world.player_mut(player).animation.play_once(
        &settings,
        TAKE_OFF_ANIMATION.0,
        TAKE_OFF_ANIMATION.1,
    );
    set_modes(
        world,
        player,
        PlayerAnimUpdateMode(1),
        YawUpdateMode(1),
        TurnMode(3),
        PlayerPhysicsMode(6),
    );
    if world.player(player).stick.distance() != 0.0 {
        let angle = world.stick_angle_in_view(player);
        world.player_mut(player).yaw.set_ideal(angle);
    }
    let block = world.player_mut(player);
    let yaw = block.yaw.ideal();
    block.physics.set_target_yaw(yaw);
    block.physics.set_target_speed(0.0);
    block.physics.set_gravity(TAKE_OFF_GRAVITY);
    block.scratch.words[0] = TAKE_OFF_RISING;
}

/// The take-off's update (`func_808001C4_bsbeefly`): the session; at the lift-off point of the
/// animation the bee rises with a voice (phase 1); then wing puffs, the loop when the animation
/// has stopped, and the flight when the bee falls.
#[doc(alias = "func_808001C4_bsbeefly")]
pub fn take_off_update<W: BeeBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    update_bee_session(world, player);
    match world.player(player).scratch.words[0] {
        TAKE_OFF_RISING => {
            if world
                .player(player)
                .animation
                .controller()
                .has_passed(LIFT_OFF_AT)
            {
                world
                    .player_mut(player)
                    .physics
                    .set_vertical_velocity(LIFT_OFF_VELOCITY);
                world.play_voice(player, LIFT_OFF_VOICE.0, LIFT_OFF_VOICE.1);
                world.player_mut(player).scratch.words[0] = TAKE_OFF_CLIMBING;
            }
        }
        TAKE_OFF_CLIMBING => {
            spawn_wing_puff(world, player);
            if world.player(player).animation.controller().is_stopped() {
                let settings = *world.animation_settings();
                world.player_mut(player).animation.play_loop_smooth(
                    &settings,
                    FLY_ANIMATION.0,
                    FLY_ANIMATION.1,
                );
            }
            if world.player(player).physics.vertical_velocity() < 0.0 {
                next = PlayerStateId::BEE_FLY;
            }
        }
        _ => {}
    }
    set_state(world, player, next);
}

/// The take-off's exit (`func_808002B0_bsbeefly`): the session ends.
#[doc(alias = "func_808002B0_bsbeefly")]
pub fn take_off_exit<W: BeeBounds>(world: &mut W, player: PlayerSlot) {
    leave_bee_session(world, player);
}

/// The take-off's row of the state table (`bsbeefly_entrypoint_0`).
#[doc(alias = "bsbeefly_entrypoint_0")]
#[doc(alias = "_bsbeefly_entrypoint_0")]
pub fn take_off_hook<W: BeeBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        take_off_exit,
        take_off_enter,
        take_off_update,
        answer_hook,
    )
}

// ================================================================== flight (0x8C)

/// The flight's interrupt (`func_808005B0_bsbeefly`): the boost's request starts a boost and is
/// accepted; any other interrupt gets the default answer.
#[doc(alias = "func_808005B0_bsbeefly")]
pub fn fly_interrupt<W: BeeBounds>(world: &mut W, player: PlayerSlot) {
    if world.player(player).state.interrupt() == InterruptId::BOOST {
        let block = world.player_mut(player);
        block.boost.start(BOOST_TIME);
        block.state.set_reply(InterruptReply::ACCEPTED);
    } else {
        StateAnswers::answer_interrupt(world, player);
    }
}

/// The flight's enter (`func_80800600_bsbeefly`): the session, the animation as a loop, the
/// modes, the speed (none while the hold flag is set), the yaw as the direction, the camera, the
/// flight's session; coming from the take-off the phase is 1, else a boost starts and the phase
/// is 0.
#[doc(alias = "func_80800600_bsbeefly")]
pub fn fly_enter<W: BeeBounds>(world: &mut W, player: PlayerSlot) {
    enter_bee_session(world, player);
    let previous = world.player(player).state.previous();
    let settings = *world.animation_settings();
    world.player_mut(player).animation.play_loop_smooth(
        &settings,
        FLY_ANIMATION.0,
        FLY_ANIMATION.1,
    );
    set_modes(
        world,
        player,
        PlayerAnimUpdateMode(1),
        YawUpdateMode(1),
        TurnMode(3),
        PlayerPhysicsMode(3),
    );
    let block = world.player_mut(player);
    if block.flags.get(HOLD_FLAG) != 0 {
        block.physics.set_target_speed(0.0);
    } else {
        block.physics.set_target_speed(FLY_SPEED);
    }
    let yaw = block.yaw.ideal();
    let speed = block.physics.target_speed();
    block.physics.set_horizontal_velocity(yaw, speed);
    let target = block.yaw.ideal();
    block.physics.set_target_yaw(target);
    world.force_camera(player, FLY_CAMERA);
    enter_bee_flight(world, player);
    let block = world.player_mut(player);
    if previous != PlayerStateId::BEE_TAKE_OFF {
        block.boost.start(BOOST_TIME);
        block.scratch.words[0] = FLY_STARTING;
        return;
    }
    block.scratch.words[0] = FLY_CLIMBING;
}

/// The flight's update (`func_80800708_bsbeefly`): the session, the flight's pitch rate, the
/// steering, the pitch by the stick, the wing sound; the jump button boosts below the height
/// limit, the water boosts when none runs; the animation's duration and the buzz's pitch follow
/// the boost level (and the dive); the phases (the boost's climb); the flight's physics; the dive's
/// trail and speed; the sting; the landing; the boost's update.
#[doc(alias = "func_80800708_bsbeefly")]
pub fn fly_update<W: BeeBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    update_bee_session(world, player);
    world.player_mut(player).flight_pitch_rate();
    steer_bee(world, player);
    world
        .player_mut(player)
        .pitch_by_stick(PITCH_BY_STICK.0, PITCH_BY_STICK.1);
    update_wing_sound(world, player);
    if world.button_pressed(player, JUMP_BUTTON)
        && world.player(player).position.y() < BOOST_HEIGHT_LIMIT
    {
        world.player_mut(player).boost.start(BOOST_TIME);
    }
    if world.player(player).boost.running() == 0 && world.player(player).in_water() != 0 {
        world.player_mut(player).boost.start(BOOST_TIME);
    }
    let boost_level = world.player(player).boost.running();
    let duration = world.boost_animation_duration(boost_level);
    world
        .player_mut(player)
        .animation
        .controller_mut()
        .set_duration(duration);
    let mut buzz_pitch = BUZZ_BASE_PITCH;
    buzz_pitch += world.boost_pitch_bonus(boost_level);
    let pitch = world.player(player).pitch.get();
    let mut speed_adjust = 0.0;
    if world.player(player).physics.vertical_velocity() < 0.0 {
        if pitch < ADJUST_LOW_BELOW {
            speed_adjust = remap_clamped(
                pitch,
                ADJUST_LOW.0,
                ADJUST_LOW.1,
                ADJUST_LOW.2,
                ADJUST_LOW.3,
            );
        }
        if ADJUST_HIGH_ABOVE < pitch {
            speed_adjust = remap_clamped(
                pitch,
                ADJUST_HIGH.0,
                ADJUST_HIGH.1,
                ADJUST_HIGH.2,
                ADJUST_HIGH.3,
            );
        }
    }
    buzz_pitch += speed_adjust;
    if boost_level == 0 && world.button_held(player, DIVE_BUTTON) {
        buzz_pitch += DIVE_PITCH_BONUS;
    }
    world.player_mut(player).buzz.set_target_pitch(buzz_pitch);
    update_buzz(world, player);
    match world.player(player).scratch.words[0] {
        FLY_STARTING => {
            if boost_level != 0 {
                world.player_mut(player).scratch.words[0] = FLY_CLIMBING;
            }
        }
        FLY_CLIMBING => {
            let block = world.player_mut(player);
            let mut ideal = normalize_degrees(block.pitch.ideal() - CLIMB_BACK);
            if CLIMB_BAND.0 < ideal && ideal < CLIMB_BAND.1 {
                ideal = CLIMB_BAND.1;
            }
            block.pitch.set_ideal(ideal);
            block.fast_flight_pitch_rate();
            if boost_level != 0 {
                block
                    .physics
                    .set_vertical_velocity(boost_level as f32 * CLIMB_PER_LEVEL);
                spawn_wing_puff(world, player);
            }
            if boost_level == 0 {
                let block = world.player_mut(player);
                block.flight_pitch_rate();
                block.scratch.words[0] = FLY_STARTING;
            }
        }
        _ => {}
    }
    let diving = world.button_held(player, DIVE_BUTTON);
    let (top_gravity, top_terminal) = if diving { DIVE_TOP } else { PLAIN_TOP };
    world.player_mut(player).flight_physics(
        FLIGHT_LIMITS.0,
        FLIGHT_LIMITS.1,
        FLIGHT_LIMITS.2,
        FLIGHT_LIMITS.3,
        FLIGHT_LIMITS.4,
        top_gravity,
        top_terminal,
    );
    if world.button_held(player, DIVE_BUTTON) {
        spawn_dive_trail(world, player);
        let physics = &mut world.player_mut(player).physics;
        let speed = physics.target_speed();
        physics.set_target_speed(speed * DIVE_SPEED_FACTOR);
    }
    if world.button_held(player, STING_BUTTON) {
        sting(world, player);
    }
    if world.player(player).can_land_from_flight() && world.player(player).in_water() == 0 {
        next = PlayerStateId::BEE_IDLE;
    }
    let frame_time = frame_delta(world);
    world.player_mut(player).boost.update(frame_time);
    set_state(world, player, next);
}

/// The flight's exit (`func_80800B18_bsbeefly`): the flight's end, then the session's.
#[doc(alias = "func_80800B18_bsbeefly")]
pub fn fly_exit<W: BeeBounds>(world: &mut W, player: PlayerSlot) {
    leave_bee_flight(world, player);
    leave_bee_session(world, player);
}

/// The flight's row of the state table (`bsbeefly_entrypoint_1`).
#[doc(alias = "bsbeefly_entrypoint_1")]
#[doc(alias = "_bsbeefly_entrypoint_1")]
pub fn fly_hook<W: BeeBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(script, fly_exit, fly_enter, fly_update, fly_interrupt)
}

// ================================================================== rest in the air (0x8D)

/// The rest's enter (`func_80800B54_bsbeefly`): the session, the flight's session, the rest's
/// start, no gravity and no velocity.
#[doc(alias = "func_80800B54_bsbeefly")]
pub fn fly_rest_enter<W: BeeBounds + RestBounds>(world: &mut W, player: PlayerSlot) {
    enter_bee_session(world, player);
    enter_bee_flight(world, player);
    enter_rest(world, player);
    let physics = &mut world.player_mut(player).physics;
    physics.set_gravity(0.0);
    physics.set_velocity(None);
}

/// The rest's update (`func_80800BA4_bsbeefly`): the session; the flight when the rest is over.
#[doc(alias = "func_80800BA4_bsbeefly")]
pub fn fly_rest_update<W: BeeBounds + RestBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    update_bee_session(world, player);
    if update_rest(world, player) {
        next = PlayerStateId::BEE_FLY;
    }
    set_state(world, player, next);
}

/// The rest's exit (`func_80800BE8_bsbeefly`): the rest's end, the flight's, the session's.
#[doc(alias = "func_80800BE8_bsbeefly")]
pub fn fly_rest_exit<W: BeeBounds + RestBounds>(world: &mut W, player: PlayerSlot) {
    leave_rest(world, player);
    leave_bee_flight(world, player);
    leave_bee_session(world, player);
}

/// The rest's row of the state table (`bsbeefly_entrypoint_2`).
#[doc(alias = "bsbeefly_entrypoint_2")]
#[doc(alias = "_bsbeefly_entrypoint_2")]
pub fn fly_rest_hook<W: BeeBounds + RestBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        fly_rest_exit,
        fly_rest_enter,
        fly_rest_update,
        answer_hook,
    )
}

// ================================================================== the knock-back (0xC0)

/// The knock-back's exit (`func_80800C2C_bsbeefly`): the launch's end, the flight's session's,
/// the session's.
#[doc(alias = "func_80800C2C_bsbeefly")]
pub fn fly_ow_exit<W: BeeBounds>(world: &mut W, player: PlayerSlot) {
    end_launch(world, player);
    leave_bee_flight(world, player);
    leave_bee_session(world, player);
}

/// The knock-back's enter (`func_80800C5C_bsbeefly`): the session, the flight's, the take-off's
/// launch.
#[doc(alias = "func_80800C5C_bsbeefly")]
pub fn fly_ow_enter<W: BeeBounds>(world: &mut W, player: PlayerSlot) {
    enter_bee_session(world, player);
    enter_bee_flight(world, player);
    take_off(world, player, OW_ANIMATION.0, OW_ANIMATION.1);
}

/// The knock-back's update (`func_80800C94_bsbeefly`): the session; the landing's next state
/// (the flight, or the idle when the bee stands).
#[doc(alias = "func_80800C94_bsbeefly")]
pub fn fly_ow_update<W: BeeBounds>(world: &mut W, player: PlayerSlot) {
    update_bee_session(world, player);
    landing_next_state(
        world,
        player,
        PlayerStateId::BEE_FLY,
        PlayerStateId::BEE_IDLE,
    );
}

/// The knock-back's row of the state table (`bsbeefly_entrypoint_3`).
#[doc(alias = "bsbeefly_entrypoint_3")]
#[doc(alias = "_bsbeefly_entrypoint_3")]
pub fn fly_ow_hook<W: BeeBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        fly_ow_exit,
        fly_ow_enter,
        fly_ow_update,
        answer_interrupt_later_hook,
    )
}

// ================================================================== the crash (0x18C)

/// The crash's exit (`func_80800CE0_bsbeefly`): the flight's end, the flight's session's, the
/// session's.
#[doc(alias = "func_80800CE0_bsbeefly")]
pub fn fly_bonk_exit<W: BeeBounds>(world: &mut W, player: PlayerSlot) {
    leave_flight(world, player);
    leave_bee_flight(world, player);
    leave_bee_session(world, player);
}

/// The crash's enter (`func_80800D10_bsbeefly`): the session, the flight's, the crash launch.
#[doc(alias = "func_80800D10_bsbeefly")]
pub fn fly_bonk_enter<W: BeeBounds>(world: &mut W, player: PlayerSlot) {
    enter_bee_session(world, player);
    enter_bee_flight(world, player);
    crash_launch(world, player, BONK_LAUNCH.0, BONK_LAUNCH.1, BONK_LAUNCH.2);
}

/// The crash's update (`func_80800D50_bsbeefly`): the session; the next state of the launch (the
/// flight when the animation stops, the idle when the bee stands).
#[doc(alias = "func_80800D50_bsbeefly")]
pub fn fly_bonk_update<W: BeeBounds>(world: &mut W, player: PlayerSlot) {
    update_bee_session(world, player);
    flight_next_state(
        world,
        player,
        PlayerStateId::BEE_FLY,
        PlayerStateId::BEE_IDLE,
    );
}

/// The crash's row of the state table (`bsbeefly_entrypoint_4`).
#[doc(alias = "bsbeefly_entrypoint_4")]
#[doc(alias = "_bsbeefly_entrypoint_4")]
pub fn fly_bonk_hook<W: BeeBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        fly_bonk_exit,
        fly_bonk_enter,
        fly_bonk_update,
        answer_interrupt_later_hook,
    )
}
