//! Input control of the walker (`su/coaster/player.c`): the frame of a walker a controller
//! drives (the stick sets its speed and heading, a button attacks), and the walker's part of the
//! two activity messages, which hand the walker to a controller and back.

use bt_core::math::angle::angle_difference_magnitude;
use bt_core::math::scalar::approach;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::kit::joy::StickYawOptions;
use bt_game_core::actors::framework::respawn::RespawnState;
use bt_game_core::subsystems::physics::steps::MoveSteps;
use bt_input::controller::Button;

use super::common::{AI_DRIVEN, hold_gaze};
use super::params::WalkerCue;
use super::{
    ChangeReason, WalkerHost, WalkerWorld, enter_state, hit, match_animation_to_speed, motion_mut,
    motion_of, part, play_cue_on_time, play_footsteps, request_state, row_of, scale_of, set_alert,
    set_target_speed, state, state_of,
};

/// The move of a driven step.
pub const DRIVEN_STEPS: MoveSteps = MoveSteps(0x20_5025);
/// The damped turn of a driven walker: the factor, the dead zone and the largest step.
const DRIVEN_TURN: (f32, f32, f32) = (0.3, 1.0, 1000.0);
/// A driven walker does not move while its yaw is this far off its target yaw.
const TURN_BOUND: f32 = 100.0;
/// The button that attacks.
const ATTACK_BUTTON: Button = Button::B;
/// The shoulder button that alerts (L).
const ALERT_SHOULDER: usize = 1;
/// The acceleration of a driven walker.
const DRIVEN_ACCELERATION: f32 = 30.0;

/// The frame of a walker a controller drives, by its state.
#[doc(alias = "sucoasterplayer_entrypoint_0")]
pub fn update<W: WalkerWorld, S: WalkerHost>(world: &mut W, actor: ActorIndex) {
    match state_of(world, actor) {
        state::IDLE => drive_idle::<W, S>(world, actor),
        state::STROLL => drive_stroll::<W, S>(world, actor),
        state::CHASE => drive_run::<W, S>(world, actor),
        state::ATTACK => drive_attack::<W, S>(world, actor),
        state::FLINCH => {
            play_cue_on_time::<W, S>(world, actor, WalkerCue::Cry);
            if world.is_stopped(actor) {
                request_state::<W, S>(world, actor, state::STROLL, ChangeReason::DRIVEN);
            }
        }
        state::DIE | state::DEAD | state::BURNING => set_alert(world, actor, false),
        state::STUNNED => {
            hit::update_stunned::<W, S>(world, actor);
        }
        state::ALERT => drive_alert::<W, S>(world, actor),
        _ => {}
    }
}

/// One of the kind's speeds times the part's scale (what a driven walker's target speed is
/// compared with).
fn scaled_speed<W: WalkerWorld, S: WalkerHost>(world: &W, actor: ActorIndex, speed: i32) -> f32 {
    speed as f32 * scale_of::<W, S>(world, actor)
}

/// The part's target speed as a float.
fn target_speed<W: WalkerWorld, S: WalkerHost>(world: &W, actor: ActorIndex) -> f32 {
    f32::from(part::<W, S>(world, actor).target_speed)
}

/// IDLE: unless the button attacks, the stick strolls off once it asks for the stroll speed; at
/// rest the shoulder button alerts (where the kind can). The walker steps.
fn drive_idle<W: WalkerWorld, S: WalkerHost>(world: &mut W, actor: ActorIndex) {
    if !attack_on_button::<W, S>(world, actor) {
        if read_stick::<W, S>(world, actor) {
            let stroll = row_kind_speed::<W, S>(world, actor, Speed::Stroll);
            if scaled_speed::<W, S>(world, actor, stroll) <= target_speed::<W, S>(world, actor) {
                request_state::<W, S>(world, actor, state::STROLL, ChangeReason::DRIVEN);
            }
        } else if world.has_animation_entry(actor, state::ALERT) {
            let controller = world.actors().get(actor).lifecycle.controller();
            if world.shoulder_button_hold_frames(controller, ALERT_SHOULDER) == 1 {
                request_state::<W, S>(world, actor, state::ALERT, ChangeReason::DRIVEN);
            }
        }
    }
    step::<W, S>(world, actor, DRIVEN_ACCELERATION);
}

/// STROLL: unless the button attacks, the stick runs above the walk speed and idles below the
/// stroll speed; at rest the walker idles. It steps.
fn drive_stroll<W: WalkerWorld, S: WalkerHost>(world: &mut W, actor: ActorIndex) {
    let stroll = row_kind_speed::<W, S>(world, actor, Speed::Stroll);
    match_animation_to_speed::<W, S>(world, actor, stroll as f32);
    if !attack_on_button::<W, S>(world, actor) {
        if read_stick::<W, S>(world, actor) {
            let walk = row_kind_speed::<W, S>(world, actor, Speed::Walk);
            if scaled_speed::<W, S>(world, actor, walk) < target_speed::<W, S>(world, actor) {
                request_state::<W, S>(world, actor, state::CHASE, ChangeReason::DRIVEN);
            }
            let stroll = row_kind_speed::<W, S>(world, actor, Speed::Stroll);
            if target_speed::<W, S>(world, actor) < scaled_speed::<W, S>(world, actor, stroll) {
                request_state::<W, S>(world, actor, state::IDLE, ChangeReason::DRIVEN);
            }
        } else {
            request_state::<W, S>(world, actor, state::IDLE, ChangeReason::DRIVEN);
        }
    }
    step::<W, S>(world, actor, DRIVEN_ACCELERATION);
}

/// CHASE: unless the button attacks, the walker strolls once the stick asks for the walk speed
/// or less, or rests. It steps.
fn drive_run<W: WalkerWorld, S: WalkerHost>(world: &mut W, actor: ActorIndex) {
    let walk = row_kind_speed::<W, S>(world, actor, Speed::Walk);
    match_animation_to_speed::<W, S>(world, actor, walk as f32);
    if !attack_on_button::<W, S>(world, actor) {
        if read_stick::<W, S>(world, actor) {
            let walk = row_kind_speed::<W, S>(world, actor, Speed::Walk);
            if target_speed::<W, S>(world, actor) <= scaled_speed::<W, S>(world, actor, walk) {
                request_state::<W, S>(world, actor, state::STROLL, ChangeReason::DRIVEN);
            }
        } else {
            request_state::<W, S>(world, actor, state::STROLL, ChangeReason::DRIVEN);
        }
    }
    step::<W, S>(world, actor, DRIVEN_ACCELERATION);
}

/// ATTACK: the stick turns the walker, it steps; the attack's cues on time and the stomp
/// unless a hit cancelled it; when the animation has stopped it strolls.
fn drive_attack<W: WalkerWorld, S: WalkerHost>(world: &mut W, actor: ActorIndex) {
    hold_gaze(world, actor);
    let mut yaw = world.actors().get(actor).target_yaw;
    world.stick_strength_or_yaw(actor, &mut yaw, StickYawOptions::HEADING);
    world.actors_mut().get_mut(actor).target_yaw = yaw;
    turn_driven(world, actor);
    step::<W, S>(world, actor, DRIVEN_ACCELERATION);
    play_cue_on_time::<W, S>(world, actor, WalkerCue::Attack);
    play_cue_on_time::<W, S>(world, actor, WalkerCue::AttackEnd);
    if !part::<W, S>(world, actor).flags.stomp_cancelled()
        && play_cue_on_time::<W, S>(world, actor, WalkerCue::Stomp)
    {
        hit::stomp::<W, S>(world, actor);
    }
    if world.is_stopped(actor) {
        request_state::<W, S>(world, actor, state::STROLL, ChangeReason::DRIVEN);
    }
}

/// ALERT: the stick sets speed and heading, the cue on time, the walker turns; when the
/// animation has stopped it idles. No step.
fn drive_alert<W: WalkerWorld, S: WalkerHost>(world: &mut W, actor: ActorIndex) {
    hold_gaze(world, actor);
    read_stick::<W, S>(world, actor);
    play_cue_on_time::<W, S>(world, actor, WalkerCue::Alert);
    turn_driven(world, actor);
    if world.is_stopped(actor) {
        request_state::<W, S>(world, actor, state::IDLE, ChangeReason::DRIVEN);
    }
}

/// The damped turn of a driven walker.
fn turn_driven<W: WalkerWorld>(world: &mut W, actor: ActorIndex) {
    let (factor, dead_zone, max_step) = DRIVEN_TURN;
    world.turn_yaw(actor, factor, dead_zone, max_step);
}

/// One of the kind's three speeds.
#[derive(Clone, Copy)]
enum Speed {
    Stroll,
    Walk,
}

/// The kind's stroll or walk speed.
fn row_kind_speed<W: WalkerWorld, S: WalkerHost>(
    world: &W,
    actor: ActorIndex,
    speed: Speed,
) -> i32 {
    let kind = part::<W, S>(world, actor).flags.kind();
    match speed {
        Speed::Stroll => kind.stroll_speed(),
        Speed::Walk => kind.walk_speed(),
    }
}

/// The walker's part of the activity messages ([`Message::POSSESSED`], [`Message::RELEASED`]).
/// Without a controller (and unless it dies, and only with a territory) the walker wakes: it
/// finds its volume again and, idle, idles or strolls; outside its territory it relocates, or
/// leaves where the respawn does not take it; an AI drives it. With a controller the AI lets go
/// and the walker calms down. Both: the target yaw becomes the yaw.
///
/// [`Message::POSSESSED`]: bt_game_core::actors::framework::Message::POSSESSED
/// [`Message::RELEASED`]: bt_game_core::actors::framework::Message::RELEASED
#[doc(alias = "sucoasterplayer_entrypoint_1")]
pub fn on_activity_message<W: WalkerWorld, S: WalkerHost>(world: &mut W, actor: ActorIndex) {
    if !world.actors().get(actor).lifecycle.player_driven() {
        if state_of(world, actor) == state::DIE {
            return;
        }
        let territory = world.actors().get(actor).territory;
        if !territory.has_territory() || territory.territory_volume() == -1 {
            return;
        }
        if world.refresh_territory_volume(actor) {
            if state_of(world, actor) == state::IDLE {
                let next = if world.chance(0.5) {
                    state::IDLE
                } else {
                    state::STROLL
                };
                request_state::<W, S>(world, actor, next, ChangeReason::WOKEN);
            }
        } else if !world.set_respawn_state(actor, RespawnState::RELOCATING) {
            world
                .actors_mut()
                .get_mut(actor)
                .start_fade_out_and_delete();
            enter_state::<W, S>(world, actor, state::LEAVE);
        }
        world.actors_mut().get_mut(actor).collision_filter |= AI_DRIVEN;
    } else {
        world.actors_mut().get_mut(actor).collision_filter &= !AI_DRIVEN;
        match state_of(world, actor) {
            state::NOTICE | state::TURN_BACK | state::ALERT | state::FLEE => {
                request_state::<W, S>(world, actor, state::IDLE, ChangeReason::DRIVEN);
            }
            state::WALK => {
                request_state::<W, S>(world, actor, state::STROLL, ChangeReason::DRIVEN);
            }
            _ => {}
        }
    }
    let body = world.actors_mut().get_mut(actor);
    body.target_yaw = body.rotation.y;
}

/// A driven step: the speed approaches the target speed, the footsteps play, the walker turns,
/// and it moves unless its yaw is `TURN_BOUND` or more off its target yaw.
#[doc(alias = "sucoasterplayer_entrypoint_2")]
pub fn step<W: WalkerWorld, S: WalkerHost>(world: &mut W, actor: ActorIndex, acceleration: f32) {
    let target = target_speed::<W, S>(world, actor);
    let factor = world.framework().respawns.delay_factor();
    let speed = approach(motion_of(world, actor).speed, target, factor * acceleration);
    motion_mut(world, actor).speed = speed;
    play_footsteps(world, actor);
    let body = world.actors().get(actor);
    let off = angle_difference_magnitude(body.target_yaw, body.rotation.y);
    turn_driven(world, actor);
    if off >= TURN_BOUND {
        return;
    }
    let mut motion = motion_of(world, actor);
    world.move_actor(actor, &mut motion, DRIVEN_STEPS);
    *motion_mut(world, actor) = motion;
}

/// Reads the stick: its heading becomes the target yaw, the run speed times its strength the
/// target speed; whether the stick is moved.
///
/// # Panics
///
/// Where [`set_target_speed`] does.
#[doc(alias = "sucoasterplayer_entrypoint_3")]
pub fn read_stick<W: WalkerWorld, S: WalkerHost>(world: &mut W, actor: ActorIndex) -> bool {
    let mut yaw = world.actors().get(actor).target_yaw;
    let stick = world.stick_strength_or_yaw(actor, &mut yaw, StickYawOptions::HEADING);
    world.actors_mut().get_mut(actor).target_yaw = yaw;
    let run = part::<W, S>(world, actor).flags.kind().run_speed();
    set_target_speed::<W, S>(world, actor, run as f32 * stick);
    stick != 0.0
}

/// A kind that attacks attacks when the button was pressed in this frame; whether the attack
/// began.
#[doc(alias = "func_8080076C_sucoasterplayer")]
pub fn attack_on_button<W: WalkerWorld, S: WalkerHost>(world: &mut W, actor: ActorIndex) -> bool {
    if row_of::<W, S>(world, actor).attack_range != 0 {
        let controller = world.actors().get(actor).lifecycle.controller();
        if world.hold_frames(controller, ATTACK_BUTTON) == 1 {
            return request_state::<W, S>(world, actor, state::ATTACK, ChangeReason::DRIVEN);
        }
    }
    false
}
