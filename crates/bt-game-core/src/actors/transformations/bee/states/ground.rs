//! `actors::transformations::bee::states::ground` (TU `bs/beemain.c`, overlay `bsbeemain`): the
//! bee's nine ground states: idle (0x85), walk (0x86), jump (0x87), fall (0x88), the two
//! knock-backs (0x89, 0xA3), death (0x8A), rest (0x6B) and the drone (0x9D); each wraps the
//! session of [`super`] around the shared states' hooks (the knock-back, the rest and the drone
//! are other owners' functions, reached through the detonator's services).
//!
//! The states' phases are raw words of the scratch (+0x15C; the plan's O2: each has two to four
//! literals and one reader): a word outside the phases of a `switch` runs no arm, as the
//! original's (no `default`). The death keeps the deathmatch flag in the word +0x160 and the
//! slide's speed in the float +0x16C.
//!
//! Equivalence decisions:
//! - The velocity read in the fall's update (`func_8009BB24`) has no reader and is not called.
//! - The yaw away from the last hit is the flight's launch yaw: `yaw_towards_point` has no
//!   answer for two points at the same x and z, and the original leaves its out-parameter as it
//!   was; the port takes 0 there (as `launch_yaw` of the flight does).

use super::{
    BeeBounds, answer_hook, enter_bee_session, frame_delta, leave_bee_session, row, set_modes,
    set_state, update_bee_session,
};
use crate::actors::player::abilities::egg_selection::EggOptions;
use crate::actors::player::input::stick::StickZone;
use crate::actors::player::movement::physics::reset_gravity;
use crate::actors::player::state_machine::drone::DroneRequest;
use crate::actors::player::states::rest::{
    RestBounds, enter_rest, leave_rest, state_after_rest, update_rest,
};
use crate::actors::player::{
    DroneMode, InterruptId, InterruptReply, PlayerAnimUpdateMode, PlayerFlagId, PlayerPhysicsMode,
    PlayerSlot, PlayerStateId, StateHook, StateScript, StepTimerId, TurnMode, YawUpdateMode,
};
use crate::actors::transformations::bee::sting;
use crate::actors::transformations::detonator::states::{
    DetonatorStates, answer_interrupt_later_hook, drone_interrupt_hook,
};
use crate::world::manager::MapOptions;
use bt_core::math::angle::yaw_towards_point;
use bt_core::math::scalar::{lerp, max_f32};
use bt_core::math::trig::normalize_degrees;
use bt_input::mapping::ControllerButton;
use bt_render::animation::controller::PlaybackType;

// ================================================================== the constants

/// The sting's button (`bakey_held(player, 1)`), the jump button (`bakey_pressed(player, 8)`).
const STING_BUTTON: ControllerButton = ControllerButton::Z;
const JUMP_BUTTON: ControllerButton = ControllerButton::A;
/// The flag `0x19` (main's name: `SQUASH_IMMUNE`): the drone's transformation request.
const TRANSFORM_FLAG: PlayerFlagId = PlayerFlagId::SQUASH_IMMUNE;
/// The flag `0xF` (main's name: `FALL_HANDLED`).
const FALL_HANDLED_FLAG: PlayerFlagId = PlayerFlagId::FALL_HANDLED;

/// The stick's speed: where the stick's zone position maps from and to.
const STICK_SPEED: (f32, f32) = (30.0, 375.0);
/// The landing's sound (volume, pitch) and the hop's pitches.
const LANDING_SOUND: (i32, f32, i32) = (0x41F, 1.4, 8000);
const HOP_PITCHES: (f32, f32) = (1.35, 1.45);
/// The idle's animation and its duration, the walk's, with the walk's speed range.
const IDLE_ANIMATION: (i32, f32) = (0x1DE, 3.0);
const WALK_ANIMATION: (i32, f32) = (0x1DD, 0.38);
const WALK_SPEED_RANGE: (f32, f32, f32, f32) = (30.0, 375.0, 0.6, 0.4);
/// The walk's two footsteps (frame, kind).
const WALK_STEPS: [(f32, i8); 2] = [(0.94, 4), (0.44, 3)];
/// The animation of the jump and the fall (index `0x1E2`) with their subranges, starts and
/// durations.
const JUMP_ANIMATION: i16 = 0x1E2;
const JUMP_SUBRANGE_END: f32 = 0.34;
const JUMP_START: f32 = 0.1;
const JUMP_DURATION: f32 = 1.2;
const FALL_START: f32 = 0.34;
const FALL_DURATION: f32 = 8.0;
const FALL_SUBRANGE_END: f32 = 0.51;
/// The jump's vertical velocity and gravity; the death's, with its slide speed.
const JUMP_VELOCITY: f32 = 693.5;
const JUMP_GRAVITY: f32 = -1200.0;
/// How near the ground the landing's end of the animation starts.
const LANDING_HEIGHT: i32 = 0x82;
/// The animation's ends and durations: the falling's (end, duration), the long fall's, the
/// landing's, the touchdown's.
const FALLING_END: (f32, f32) = (0.715, 0.7);
const LONG_FALL_END: (f32, f32) = (0.51, 4.0);
const SECOND_FALL_END: (f32, f32) = (0.715, 1.2);
const TOUCHDOWN_END: (f32, f32) = (1.0, 0.7);
/// The knock-backs' modes, animation and where it ends.
const OW_MODE: i32 = 1;
const BUMP_MODE: i32 = 2;
const KNOCK_ANIMATION: (i32, f32) = (0x1E0, 0.7518);
/// The death: the animation, its subrange end and duration; the knock's speed, vertical velocity
/// and gravity; the pitch's rates; the cry's pitch; the timer and its time.
const DIE_ANIMATION: i16 = 0x1E1;
const DIE_SUBRANGE_END: f32 = 0.3966;
const DIE_DURATION: f32 = 1.7;
const DIE_SLIDE_SPEED: f32 = 250.0;
const DIE_VERTICAL_VELOCITY: f32 = 420.0;
const DIE_PITCH_RATES: (f32, f32) = (1000.0, 12.0);
const DIE_CRY_PITCH: f32 = 1.8;
const DIE_TIMER: StepTimerId = StepTimerId(0);
const DIE_TIME: f32 = 2.9;
/// The death's camera: the type forced and the distance.
const DIE_CAMERA: u8 = 0xA;
const DIE_CAMERA_DISTANCE: f32 = 30.0;
/// The track of a death in a deathmatch map.
const DEATHMATCH_TRACK: i32 = 0x19;
/// The ends of the animation at the two bounces, and the sounds of each (sound, pitch, volume).
const DIE_FIRST_END: f32 = 0.7453;
const DIE_LANDING_SOUNDS: [(i32, f32, i32); 2] = [(0x417, 0.8, 18000), (0x428, 1.8, 18000)];
const DIE_BOUNCE_VELOCITY: f32 = 400.0;
/// What the slide loses each frame.
const DIE_SLIDE_LOSS: f32 = 10.0;
/// What a death in a deathmatch map tells the arena (actor id, message) and the invulnerability
/// time after a revival comes from the interrupt's first value.
const ARENA_ACTOR: i32 = 0x2C4;
const ARENA_MESSAGE: i32 = 0x71;
/// The drone's mode in which the bee stings and holds the eggs back.
const AIMING_DRONE: DroneMode = DroneMode(2);

/// The idle's, the walk's, the jump's, the fall's and the death's phases (the scratch word
/// +0x15C).
const JUMP_RISING: u32 = 0;
const JUMP_PEAK: u32 = 1;
const JUMP_LANDING: u32 = 2;
const JUMP_TOUCHDOWN: u32 = 3;
const FALL_FALLING: u32 = 0;
const FALL_LANDING: u32 = 1;
const FALL_TOUCHDOWN: u32 = 2;
const DIE_FLYING: u32 = 0;
const DIE_BOUNCED: u32 = 1;
const DIE_LYING_DOWN: u32 = 2;
const DIE_SLIDING: u32 = 3;

// ================================================================== the shared helpers

/// The sound of a landing (`func_80800000_bsbeemain`).
#[doc(alias = "func_80800000_bsbeemain")]
pub fn play_landing_sound<W: BeeBounds>(world: &mut W, player: PlayerSlot) {
    world.play_voice_with_volume(player, LANDING_SOUND.0, LANDING_SOUND.1, LANDING_SOUND.2);
}

/// The sound of a hop (`func_8080002C_bsbeemain`).
#[doc(alias = "func_8080002C_bsbeemain")]
pub fn play_hop_sound<W: BeeBounds>(world: &mut W, player: PlayerSlot) {
    world.play_hop_cycle(player, HOP_PITCHES.0, HOP_PITCHES.1);
}

/// Maps the stick to the target speed (`func_80800058_bsbeemain`): none in the dead zone, else by
/// the position in the zone.
#[doc(alias = "func_80800058_bsbeemain")]
pub fn apply_bee_stick_speed<W: BeeBounds>(world: &mut W, player: PlayerSlot) {
    let block = world.player_mut(player);
    let position = block.stick.zone_position();
    if block.stick.zone() == StickZone::Dead {
        block.physics.set_target_speed(0.0);
    } else {
        block
            .physics
            .set_target_speed(lerp(position, STICK_SPEED.0, STICK_SPEED.1));
    }
}

/// The sting, when the sting's button is held (the original's `if (bakey_held(player, 1))`).
fn sting_when_held<W: BeeBounds>(world: &mut W, player: PlayerSlot) {
    if world.button_held(player, STING_BUTTON) {
        sting(world, player);
    }
}

// ================================================================== idle (0x85)

/// The idle's enter (`func_808000C0_bsbeemain`): the session, the animation as a loop, the modes,
/// no speed and the blink.
#[doc(alias = "func_808000C0_bsbeemain")]
pub fn idle_enter<W: BeeBounds>(world: &mut W, player: PlayerSlot) {
    enter_bee_session(world, player);
    let settings = *world.animation_settings();
    let block = world.player_mut(player);
    block
        .animation
        .play_loop_smooth(&settings, IDLE_ANIMATION.0, IDLE_ANIMATION.1);
    set_modes(
        world,
        player,
        PlayerAnimUpdateMode(1),
        YawUpdateMode(1),
        TurnMode(1),
        PlayerPhysicsMode(2),
    );
    world.player_mut(player).physics.set_target_speed(0.0);
    world.start_idle_blink(player);
}

/// The idle's update (`func_80800128_bsbeemain`): the session, the floor; a far fall, the sting,
/// the first person's drone, the stick, the jump button and the water decide the next state, and
/// the flags' request passes it last.
#[doc(alias = "func_80800128_bsbeemain")]
pub fn idle_update<W: BeeBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    update_bee_session(world, player);
    world.align_to_floor(player);
    if world.player(player).is_falling_far() {
        next = PlayerStateId::BEE_FALL;
    }
    sting_when_held(world, player);
    if world.first_person_requested(player) {
        next = world.request_drone(player, DroneRequest::Look);
    }
    if world.player(player).stick.zone() > StickZone::Dead {
        next = PlayerStateId::BEE_WALK;
    }
    if world.button_pressed(player, JUMP_BUTTON) {
        next = PlayerStateId::BEE_JUMP;
    }
    if world.player(player).in_water() != 0 {
        next = PlayerStateId::BEE_FLY;
    }
    let next = world.state_from_flags(player, next);
    set_state(world, player, next);
}

/// The idle's exit (`func_808001FC_bsbeemain`): the blink stops, the session ends.
#[doc(alias = "func_808001FC_bsbeemain")]
pub fn idle_exit<W: BeeBounds>(world: &mut W, player: PlayerSlot) {
    world.stop_blink(player);
    leave_bee_session(world, player);
}

/// The idle's row of the state table (`bsbeemain_entrypoint_0`).
#[doc(alias = "bsbeemain_entrypoint_0")]
#[doc(alias = "_bsbeemain_entrypoint_0")]
pub fn idle_hook<W: BeeBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(script, idle_exit, idle_enter, idle_update, answer_hook)
}

// ================================================================== walk (0x86)

/// The walk's enter (`func_80800238_bsbeemain`): the session, the animation as a loop, the modes,
/// the animation's speed range and the blink.
#[doc(alias = "func_80800238_bsbeemain")]
pub fn walk_enter<W: BeeBounds>(world: &mut W, player: PlayerSlot) {
    enter_bee_session(world, player);
    let settings = *world.animation_settings();
    let block = world.player_mut(player);
    block
        .animation
        .play_loop_smooth(&settings, WALK_ANIMATION.0, WALK_ANIMATION.1);
    set_modes(
        world,
        player,
        PlayerAnimUpdateMode(2),
        YawUpdateMode(1),
        TurnMode(1),
        PlayerPhysicsMode(2),
    );
    world.player_mut(player).animation.set_speed_range(
        WALK_SPEED_RANGE.0,
        WALK_SPEED_RANGE.1,
        WALK_SPEED_RANGE.2,
        WALK_SPEED_RANGE.3,
    );
    world.start_idle_blink(player);
}

/// The walk's update (`func_808002C0_bsbeemain`): the session, the floor, the stick's speed and
/// the two footsteps; the sting; the idle when the stick rests and the bee stands still, a far
/// fall, the jump button and the water (each overrides the earlier).
#[doc(alias = "func_808002C0_bsbeemain")]
pub fn walk_update<W: BeeBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    update_bee_session(world, player);
    world.align_to_floor(player);
    apply_bee_stick_speed(world, player);
    for (frame, kind) in WALK_STEPS {
        world.step_at_frame(player, frame, kind);
    }
    sting_when_held(world, player);
    let block = world.player(player);
    if block.stick.zone() == StickZone::Dead && block.physics.slower_than(1.0) {
        next = PlayerStateId::BEE_IDLE;
    }
    if world.player(player).is_falling_far() {
        next = PlayerStateId::BEE_FALL;
    }
    if world.button_pressed(player, JUMP_BUTTON) {
        next = PlayerStateId::BEE_JUMP;
    }
    if world.player(player).in_water() != 0 {
        next = PlayerStateId::BEE_FLY;
    }
    set_state(world, player, next);
}

/// The walk's exit (`func_808003B4_bsbeemain`): the blink stops, the session ends.
#[doc(alias = "func_808003B4_bsbeemain")]
pub fn walk_exit<W: BeeBounds>(world: &mut W, player: PlayerSlot) {
    world.stop_blink(player);
    leave_bee_session(world, player);
}

/// The walk's row of the state table (`bsbeemain_entrypoint_1`).
#[doc(alias = "bsbeemain_entrypoint_1")]
#[doc(alias = "_bsbeemain_entrypoint_1")]
pub fn walk_hook<W: BeeBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(script, walk_exit, walk_enter, walk_update, answer_hook)
}

// ================================================================== jump (0x87)

/// The jump's enter (`func_808003F0_bsbeemain`): the session, the animation by hand, the modes,
/// the yaw from the stick, the speed and the jump's velocity and gravity, the hop's sound and the
/// phase 0.
#[doc(alias = "func_808003F0_bsbeemain")]
pub fn jump_enter<W: BeeBounds>(world: &mut W, player: PlayerSlot) {
    enter_bee_session(world, player);
    let settings = *world.animation_settings();
    let controller = world.player_mut(player).animation.controller_mut();
    controller.reset(&settings);
    controller.set_smooth_transition(false);
    controller.set_animation_index(JUMP_ANIMATION);
    controller.set_subrange(0.0, JUMP_SUBRANGE_END);
    controller.set_start(JUMP_START);
    controller.set_duration(JUMP_DURATION);
    controller.set_playback_type(PlaybackType::Once);
    controller.start();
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
    let yaw = world.player(player).yaw.ideal();
    world.player_mut(player).physics.set_target_yaw(yaw);
    apply_bee_stick_speed(world, player);
    let block = world.player_mut(player);
    let yaw = block.yaw.ideal();
    let speed = block.physics.target_speed();
    block.physics.set_horizontal_velocity(yaw, speed);
    block.physics.set_vertical_velocity(JUMP_VELOCITY);
    block.physics.set_gravity(JUMP_GRAVITY);
    play_hop_sound(world, player);
    world.player_mut(player).scratch.words[0] = JUMP_RISING;
}

/// The jump's update (`func_80800548_bsbeemain`): the session, the stick's speed, the gravity back
/// when the jump button is let go while rising; the phases by the distance to the ground (the
/// animation's end and duration); the sting; on the ground the stick and the jump button, in the
/// air the jump button (the flight); the water.
#[doc(alias = "func_80800548_bsbeemain")]
pub fn jump_update<W: BeeBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    update_bee_session(world, player);
    apply_bee_stick_speed(world, player);
    if world.button_released(player, JUMP_BUTTON) && world.player(player).physics.velocity().y > 0.0
    {
        reset_gravity(world, player);
    }
    match world.player(player).scratch.words[0] {
        JUMP_RISING => {
            if world.about_to_land(player, LANDING_HEIGHT) {
                let animation = &mut world.player_mut(player).animation;
                animation.set_end_and_duration(FALLING_END.0, FALLING_END.1);
                world.player_mut(player).scratch.words[0] = JUMP_LANDING;
            } else if world.player(player).animation.controller().is_stopped() {
                let animation = &mut world.player_mut(player).animation;
                animation.set_end_and_duration(LONG_FALL_END.0, LONG_FALL_END.1);
                world.player_mut(player).scratch.words[0] = JUMP_PEAK;
            }
        }
        JUMP_PEAK => {
            if world.about_to_land(player, LANDING_HEIGHT) {
                let animation = &mut world.player_mut(player).animation;
                animation.set_end_and_duration(SECOND_FALL_END.0, SECOND_FALL_END.1);
                world.player_mut(player).scratch.words[0] = JUMP_LANDING;
            }
        }
        JUMP_LANDING => {
            world.align_to_floor(player);
            if world.player(player).is_stable() {
                play_landing_sound(world, player);
                let animation = &mut world.player_mut(player).animation;
                animation.set_end_and_duration(TOUCHDOWN_END.0, TOUCHDOWN_END.1);
                world.player_mut(player).scratch.words[0] = JUMP_TOUCHDOWN;
            }
        }
        JUMP_TOUCHDOWN => {
            world.align_to_floor(player);
            if world.player(player).animation.controller().is_stopped() {
                world.player_mut(player).physics.set_target_speed(0.0);
                next = PlayerStateId::BEE_IDLE;
            }
        }
        _ => {}
    }
    sting_when_held(world, player);
    if world.player(player).is_stable() {
        if world.player(player).stick.zone() > StickZone::Dead {
            next = PlayerStateId::BEE_WALK;
        }
        if world.button_pressed(player, JUMP_BUTTON) {
            next = PlayerStateId::BEE_JUMP;
        }
    } else if world.button_pressed(player, JUMP_BUTTON) {
        next = PlayerStateId::BEE_FLY;
    }
    if world.player(player).in_water() != 0 {
        next = PlayerStateId::BEE_FLY;
    }
    set_state(world, player, next);
}

/// The jump's exit (`func_80800788_bsbeemain`): the session ends, the gravity is the default.
#[doc(alias = "func_80800788_bsbeemain")]
pub fn jump_exit<W: BeeBounds>(world: &mut W, player: PlayerSlot) {
    leave_bee_session(world, player);
    reset_gravity(world, player);
}

/// The jump's row of the state table (`bsbeemain_entrypoint_2`).
#[doc(alias = "bsbeemain_entrypoint_2")]
#[doc(alias = "_bsbeemain_entrypoint_2")]
pub fn jump_hook<W: BeeBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(script, jump_exit, jump_enter, jump_update, answer_hook)
}

// ================================================================== fall (0x88)

/// The fall's enter (`func_808007C4_bsbeemain`): the session, the animation by hand, the modes
/// and the phase 0.
#[doc(alias = "func_808007C4_bsbeemain")]
pub fn fall_enter<W: BeeBounds>(world: &mut W, player: PlayerSlot) {
    enter_bee_session(world, player);
    let settings = *world.animation_settings();
    let controller = world.player_mut(player).animation.controller_mut();
    controller.reset(&settings);
    controller.set_animation_index(JUMP_ANIMATION);
    controller.set_start(FALL_START);
    controller.set_duration(FALL_DURATION);
    controller.set_subrange(0.0, FALL_SUBRANGE_END);
    controller.set_playback_type(PlaybackType::Once);
    controller.start();
    set_modes(
        world,
        player,
        PlayerAnimUpdateMode(1),
        YawUpdateMode(1),
        TurnMode(3),
        PlayerPhysicsMode(6),
    );
    world.player_mut(player).scratch.words[0] = FALL_FALLING;
}

/// The fall's update (`func_80800874_bsbeemain`): the session, the floor, the stick's speed; the
/// phases by the distance to the ground; the sting; on the ground the drone's request (the flag
/// 0x19), else the stick, the jump button and the flags' request, in the air the jump button (the
/// flight) unless the fall's flag holds; the water.
#[doc(alias = "func_80800874_bsbeemain")]
pub fn fall_update<W: BeeBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    update_bee_session(world, player);
    world.align_to_floor(player);
    apply_bee_stick_speed(world, player);
    match world.player(player).scratch.words[0] {
        FALL_FALLING => {
            if world.about_to_land(player, LANDING_HEIGHT) {
                let animation = &mut world.player_mut(player).animation;
                animation.set_end_and_duration(FALLING_END.0, FALLING_END.1);
                world.player_mut(player).scratch.words[0] = FALL_LANDING;
            }
        }
        FALL_LANDING => {
            world.align_to_floor(player);
            if world.player(player).is_stable() {
                play_landing_sound(world, player);
                let block = world.player_mut(player);
                block.physics.set_target_speed(0.0);
                block
                    .animation
                    .set_end_and_duration(TOUCHDOWN_END.0, TOUCHDOWN_END.1);
                block.scratch.words[0] = FALL_TOUCHDOWN;
            }
        }
        FALL_TOUCHDOWN => {
            world.align_to_floor(player);
            if world.player(player).animation.controller().is_stopped() {
                world.player_mut(player).physics.set_target_speed(0.0);
                next = PlayerStateId::BEE_IDLE;
            }
        }
        _ => {}
    }
    sting_when_held(world, player);
    if world.player(player).is_stable() {
        if world.player(player).flags.get(TRANSFORM_FLAG) != 0 {
            next = world.request_drone(player, DroneRequest::Transform);
        } else {
            if world.player(player).stick.zone() > StickZone::Dead {
                next = PlayerStateId::BEE_WALK;
            }
            if world.button_pressed(player, JUMP_BUTTON) {
                next = PlayerStateId::BEE_JUMP;
            }
            next = world.state_from_flags(player, next);
        }
    } else if world.player(player).flags.is_clear(FALL_HANDLED_FLAG)
        && world.button_pressed(player, JUMP_BUTTON)
    {
        next = PlayerStateId::BEE_FLY;
    }
    if world.player(player).in_water() != 0 {
        next = PlayerStateId::BEE_FLY;
    }
    set_state(world, player, next);
}

/// The fall's exit (`func_80800A74_bsbeemain`): the session ends.
#[doc(alias = "func_80800A74_bsbeemain")]
pub fn fall_exit<W: BeeBounds>(world: &mut W, player: PlayerSlot) {
    leave_bee_session(world, player);
}

/// The fall's row of the state table (`bsbeemain_entrypoint_3`).
#[doc(alias = "bsbeemain_entrypoint_3")]
#[doc(alias = "_bsbeemain_entrypoint_3")]
pub fn fall_hook<W: BeeBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(script, fall_exit, fall_enter, fall_update, answer_hook)
}

// ================================================================== the knock-backs (0x89, 0xA3)

/// The exit of both knock-backs (`bsbeemain_entrypoint_4` and `func_80800B68_bsbeemain`, the
/// same code): the knock-back's end, then the session's.
#[doc(alias = "bsbeemain_entrypoint_4")]
#[doc(alias = "_bsbeemain_entrypoint_4")]
#[doc(alias = "func_80800B68_bsbeemain")]
pub fn ow_exit<W: BeeBounds>(world: &mut W, player: PlayerSlot) {
    world.end_knockback(player);
    leave_bee_session(world, player);
}

/// The enter of both knock-backs with the mode of each: the session, the knock-back and its
/// animation.
fn ow_enter_with<W: BeeBounds>(world: &mut W, player: PlayerSlot, mode: i32) {
    enter_bee_session(world, player);
    world.start_knockback(player, mode);
    world.play_knockback_animation(player, KNOCK_ANIMATION.0, KNOCK_ANIMATION.1);
}

/// The weak knock-back's enter (`bsbeemain_entrypoint_5`).
#[doc(alias = "bsbeemain_entrypoint_5")]
#[doc(alias = "_bsbeemain_entrypoint_5")]
pub fn ow_enter<W: BeeBounds>(world: &mut W, player: PlayerSlot) {
    ow_enter_with(world, player, OW_MODE);
}

/// The strong knock-back's enter (`func_80800B90_bsbeemain`).
#[doc(alias = "func_80800B90_bsbeemain")]
pub fn bump_enter<W: BeeBounds>(world: &mut W, player: PlayerSlot) {
    ow_enter_with(world, player, BUMP_MODE);
}

/// The update of both knock-backs (`bsbeemain_entrypoint_6` and `func_80800BD0_bsbeemain`, the
/// same code): the session, the idle when the knock-back is done.
#[doc(alias = "bsbeemain_entrypoint_6")]
#[doc(alias = "_bsbeemain_entrypoint_6")]
#[doc(alias = "func_80800BD0_bsbeemain")]
pub fn ow_update<W: BeeBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    update_bee_session(world, player);
    if world.knockback_done(player) {
        next = PlayerStateId::BEE_IDLE;
    }
    set_state(world, player, next);
}

/// The weak knock-back's row of the state table (`bsbeemain_entrypoint_7`).
#[doc(alias = "bsbeemain_entrypoint_7")]
#[doc(alias = "_bsbeemain_entrypoint_7")]
pub fn ow_hook<W: BeeBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        ow_exit,
        ow_enter,
        ow_update,
        answer_interrupt_later_hook,
    )
}

/// The strong knock-back's row of the state table (`bsbeemain_entrypoint_8`).
#[doc(alias = "bsbeemain_entrypoint_8")]
#[doc(alias = "_bsbeemain_entrypoint_8")]
pub fn bump_hook<W: BeeBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        ow_exit,
        bump_enter,
        ow_update,
        answer_interrupt_later_hook,
    )
}

// ================================================================== death (0x8A)

/// The death's enter (`func_80800C28_bsbeemain`): the deathmatch flag is kept in the scratch; a
/// deathmatch map plays its track, else the death is announced, the marker stops colliding, the
/// eyes close, the camera is forced and the music plays; the session, the animation by hand, the
/// modes, the yaw away from the last hit, the knock's speeds, the pitch's rates, the cry, the timer
/// and the phase 0.
#[doc(alias = "func_80800C28_bsbeemain")]
pub fn die_enter<W: BeeBounds>(world: &mut W, player: PlayerSlot) {
    let deathmatch = u32::from(world.map_has(MapOptions::DEATHMATCH));
    world.player_mut(player).scratch.words[1] = deathmatch;
    if deathmatch != 0 {
        world.start_track(DEATHMATCH_TRACK);
    } else {
        world.announce_death(player);
        world.disable_marker_collision(player);
        world.close_eyes(player);
        world.force_camera(player, DIE_CAMERA);
        world.start_death_camera(player, DIE_CAMERA_DISTANCE);
        world.play_death_music(player);
    }
    enter_bee_session(world, player);
    let settings = *world.animation_settings();
    let controller = world.player_mut(player).animation.controller_mut();
    controller.reset(&settings);
    controller.set_smooth_transition(false);
    controller.set_animation_index(DIE_ANIMATION);
    controller.set_subrange(0.0, DIE_SUBRANGE_END);
    controller.set_duration(DIE_DURATION);
    controller.set_playback_type(PlaybackType::Once);
    controller.start();
    set_modes(
        world,
        player,
        PlayerAnimUpdateMode(1),
        YawUpdateMode(1),
        TurnMode(2),
        PlayerPhysicsMode(3),
    );
    let block = world.player_mut(player);
    let position = block.position.get();
    let origin = block.common.hit_origin();
    let away = yaw_towards_point(&origin, &position).unwrap_or(0.0);
    block.yaw.set_ideal(normalize_degrees(away + 180.0));
    block.yaw.apply_ideal();
    block.scratch.floats[0] = DIE_SLIDE_SPEED;
    block.physics.set_target_speed(DIE_SLIDE_SPEED);
    block.physics.set_target_yaw(away);
    let speed = block.physics.target_speed();
    block.physics.set_horizontal_velocity(away, speed);
    block.physics.set_vertical_velocity(DIE_VERTICAL_VELOCITY);
    block.physics.set_gravity(JUMP_GRAVITY);
    block.pitch.set_rate(DIE_PITCH_RATES.0, DIE_PITCH_RATES.1);
    world.play_random_cry(player, DIE_CRY_PITCH);
    world
        .player_mut(player)
        .step_timers
        .set(DIE_TIMER, DIE_TIME);
    world.player_mut(player).scratch.words[0] = DIE_FLYING;
}

/// The two sounds of a landing of the death.
fn play_die_landing<W: BeeBounds>(world: &mut W, player: PlayerSlot) {
    for (sound, pitch, volume) in DIE_LANDING_SOUNDS {
        world.play_voice_with_volume(player, sound, pitch, volume);
    }
}

/// The death's update (`func_80800E0C_bsbeemain`): the session, the slide's speed as the target
/// speed, the floor; the phases (the first two landings end the animation early, the slide loses
/// 10 a frame); when the timer runs out, a deathmatch map's arena is told, else the death ends.
#[doc(alias = "func_80800E0C_bsbeemain")]
pub fn die_update<W: BeeBounds>(world: &mut W, player: PlayerSlot) {
    update_bee_session(world, player);
    let speed = world.player(player).scratch.floats[0];
    world.player_mut(player).physics.set_target_speed(speed);
    world.align_to_floor(player);
    match world.player(player).scratch.words[0] {
        DIE_FLYING => {
            if world.player(player).is_stable() {
                world.player_mut(player).animation.set_end(DIE_FIRST_END);
                play_die_landing(world, player);
                let block = world.player_mut(player);
                block.physics.set_vertical_velocity(DIE_BOUNCE_VELOCITY);
                block.scratch.words[0] = DIE_BOUNCED;
            }
        }
        DIE_BOUNCED => {
            if world.player(player).is_stable() {
                world.player_mut(player).animation.set_end(1.0);
                play_die_landing(world, player);
                world.player_mut(player).scratch.words[0] = DIE_LYING_DOWN;
            }
        }
        DIE_LYING_DOWN => {
            world.player_mut(player).scratch.words[0] = DIE_SLIDING;
        }
        DIE_SLIDING => {
            let slide = &mut world.player_mut(player).scratch.floats[0];
            if *slide > 0.0 {
                *slide = max_f32(0.0, *slide - DIE_SLIDE_LOSS);
            }
        }
        _ => {}
    }
    let frame_time = frame_delta(world);
    if world
        .player_mut(player)
        .step_timers
        .count_down(DIE_TIMER, frame_time)
    {
        if world.player(player).scratch.words[1] != 0 {
            let slot = world.player(player).slot;
            world.send_to_actor_id(ARENA_ACTOR, ARENA_MESSAGE, slot.0);
        } else {
            world.finish_death(player);
        }
    }
    set_state(world, player, PlayerStateId::NONE);
}

/// The death's exit (`func_80800FB8_bsbeemain`): the default gravity, the camera let go, the eyes
/// open, the session ends.
#[doc(alias = "func_80800FB8_bsbeemain")]
pub fn die_exit<W: BeeBounds>(world: &mut W, player: PlayerSlot) {
    reset_gravity(world, player);
    world.clear_forced_camera(player);
    world.open_eyes(player);
    leave_bee_session(world, player);
}

/// The death's interrupt (`func_80800FF0_bsbeemain`): the revival makes the player invulnerable
/// for the time the interrupt carries, shows the model, goes to the idle and is accepted; any
/// other interrupt is the death's answer.
#[doc(alias = "func_80800FF0_bsbeemain")]
pub fn die_interrupt<W: BeeBounds>(world: &mut W, player: PlayerSlot) {
    if world.player(player).state.interrupt() == InterruptId::REVIVE {
        let block = world.player_mut(player);
        let time = block.interrupt.value(0);
        block.make_invulnerable(time);
        block.model.set_shown(1);
        set_state(world, player, PlayerStateId::BEE_IDLE);
        world
            .player_mut(player)
            .state
            .set_reply(InterruptReply::ACCEPTED);
    } else {
        world.answer_death_interrupt(player);
    }
}

/// The death's row of the state table (`bsbeemain_entrypoint_9`).
#[doc(alias = "bsbeemain_entrypoint_9")]
#[doc(alias = "_bsbeemain_entrypoint_9")]
pub fn die_hook<W: BeeBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(script, die_exit, die_enter, die_update, die_interrupt)
}

// ================================================================== rest (0x6B)

/// The rest's enter (`func_80801080_bsbeemain`): the session, then the rest's start.
#[doc(alias = "func_80801080_bsbeemain")]
pub fn rest_enter<W: BeeBounds + RestBounds>(world: &mut W, player: PlayerSlot) {
    enter_bee_session(world, player);
    enter_rest(world, player);
}

/// The rest's update (`func_808010A8_bsbeemain`): the session; when the rest is over, the state
/// it hands on to.
#[doc(alias = "func_808010A8_bsbeemain")]
pub fn rest_update<W: BeeBounds + RestBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    update_bee_session(world, player);
    if update_rest(world, player) {
        next = state_after_rest(world, player);
    }
    set_state(world, player, next);
}

/// The rest's exit (`func_808010F4_bsbeemain`): the rest's end, then the session's.
#[doc(alias = "func_808010F4_bsbeemain")]
pub fn rest_exit<W: BeeBounds + RestBounds>(world: &mut W, player: PlayerSlot) {
    leave_rest(world, player);
    leave_bee_session(world, player);
}

/// The rest's row of the state table (`bsbeemain_entrypoint_10`).
#[doc(alias = "bsbeemain_entrypoint_10")]
#[doc(alias = "_bsbeemain_entrypoint_10")]
pub fn rest_hook<W: BeeBounds + RestBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(script, rest_exit, rest_enter, rest_update, answer_hook)
}

// ================================================================== drone (0x9D)

/// Whether the drone runs in the mode that aims (`_badrone_entrypoint_3(player) == 2`).
fn drone_aims<W: BeeBounds>(world: &mut W, player: PlayerSlot) -> bool {
    world.drone_mode(player) == AIMING_DRONE
}

/// The drone's enter (`func_80801130_bsbeemain`): the session, the drone's enter; in the aiming
/// mode the eggs are held back and the count's popup stays away.
#[doc(alias = "func_80801130_bsbeemain")]
pub fn bee_drone_enter<W: BeeBounds>(world: &mut W, player: PlayerSlot) {
    enter_bee_session(world, player);
    DetonatorStates::drone_enter(world, player);
    if drone_aims(world, player) {
        world.set_first_person_eggs_blocked(player, 1);
        let block = world.player_mut(player);
        block
            .egg_selection
            .set_option(EggOptions::NO_COUNT_POPUP, true);
    }
}

/// The drone's update (`func_8080118C_bsbeemain`): the session, the drone's update; in the aiming
/// mode the sting while its button is held.
#[doc(alias = "func_8080118C_bsbeemain")]
pub fn bee_drone_update<W: BeeBounds>(world: &mut W, player: PlayerSlot) {
    update_bee_session(world, player);
    DetonatorStates::drone_update(world, player);
    if drone_aims(world, player) {
        sting_when_held(world, player);
    }
}

/// The drone's exit (`func_808011E8_bsbeemain`): in the aiming mode the popup is allowed again;
/// the drone's exit, the session's.
#[doc(alias = "func_808011E8_bsbeemain")]
pub fn bee_drone_exit<W: BeeBounds>(world: &mut W, player: PlayerSlot) {
    if drone_aims(world, player) {
        world
            .player_mut(player)
            .egg_selection
            .set_option(EggOptions::NO_COUNT_POPUP, false);
    }
    DetonatorStates::drone_exit(world, player);
    leave_bee_session(world, player);
}

/// The drone's row of the state table (`bsbeemain_entrypoint_11`).
#[doc(alias = "bsbeemain_entrypoint_11")]
#[doc(alias = "_bsbeemain_entrypoint_11")]
pub fn bee_drone_hook<W: BeeBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        bee_drone_exit,
        bee_drone_enter,
        bee_drone_update,
        drone_interrupt_hook,
    )
}
