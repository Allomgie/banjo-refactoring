//! The door's hooks and the state machine behind them
//! (`overlays/ch/door.c`).
//!
//! The actor's state number is the door's state: [`update`] steps it every
//! frame and keeps the loop sound; [`on_message`] answers the messages that
//! open and close the door, the cutscenes, the camera and the players that
//! walk through. A motion runs on the actor's timer, which counts down from
//! the time of the motion.

use bt_core::math::angle::signed_angle_difference;
use bt_core::math::float::truncate_to_i32;
use bt_core::math::geometry::{lerp, segments_intersect_xz};
use bt_core::math::scalar::{abs_f32, remap_cosine_eased};
use bt_core::math::trig::{SinCos, sin_cos_degrees};
use bt_core::math::vec3::{self, Vec3};
use bt_game_core::actors::framework::animation::playback::{AnimationIndex, start_animation};
use bt_game_core::actors::framework::body::sync_marker_rotation;
use bt_game_core::actors::framework::kit::audio::{
    play_one_shot, stop_loop_sound, update_loop_sound,
};
use bt_game_core::actors::framework::markers::{clear_prop_flag, set_prop_flag};
use bt_game_core::actors::framework::messages::send_message;
use bt_game_core::actors::framework::metrics::scaled_model_bounds;
use bt_game_core::actors::framework::world::{EngineWorld, SoundWorld};
use bt_game_core::actors::framework::{ActorIndex, ActorWorld, Message, block, block_mut};
use bt_game_core::actors::player::PlayerSlot;
use bt_game_core::subsystems::camera::pod::PodFlags;
use bt_game_core::subsystems::camera::shakes::ShakeAxis;
use bt_game_core::subsystems::physics::deflect::{KeepOutMask, keep_out_of_turned_box};
use bt_game_core::subsystems::progress::GameFlag;

use super::build::set_move_time;
use super::{
    AWAITING_CLOSING_SHOT, AWAITING_OPENING_SHOT, CLOSE_DELAY, CLOSED, CLOSING, Door, DoorCueSound,
    DoorMotion, DoorOptions, DoorWorld, OPEN, OPEN_DELAY, OPENING, messages,
};

/// A tick of the block's times: one 256th of a second.
const TICK: f32 = 0.00390625;

/// The fraction of a second the motion is over by the time the end sound
/// plays: it plays when the timer passes 0.2 s.
const END_SOUND_LEAD: f32 = 0.2;

/// The music track of the opening jingle.
const OPENING_JINGLE_TRACK: i32 = 0x10;

/// The music track of the closing jingle.
const CLOSING_JINGLE_TRACK: i32 = 0x17;

/// The door's block.
fn door<W: ActorWorld>(world: &W, actor: ActorIndex) -> &Door {
    block(world, actor, 0)
}

/// The door's block, to change it.
fn door_mut<W: ActorWorld>(world: &mut W, actor: ActorIndex) -> &mut Door {
    block_mut(world, actor, 0)
}

/// The actor's state number.
pub(super) fn kind_state<W: ActorWorld>(world: &W, actor: ActorIndex) -> AnimationIndex {
    AnimationIndex(world.actors().get(actor).territory.kind_state())
}

/// Steps the actor's timer by the frame's time; whether it ran out.
pub fn step_timer<W: ActorWorld + EngineWorld>(world: &mut W, actor: ActorIndex) -> bool {
    let mut timer = world.actors().get(actor).timer;
    let finished = world.frame_time().step_timer(&mut timer);
    world.actors_mut().get_mut(actor).timer = timer;
    finished
}

/// The door's update: one step of its state machine, then the loop sound
/// (`chdoor_entrypoint_0`).
#[doc(alias = "chdoor_entrypoint_0")]
pub fn update<W: DoorWorld>(world: &mut W, actor: ActorIndex) {
    step_state(world, actor);
    update_loop_sound_of(world, actor);
}

/// One step of the state machine (`func_80800028_chdoor`): the states that
/// wait for a flag or a cutscene test it, the delays and the motions run
/// their timers. A motion that ends enters the resting state and tells the
/// actor ([`Message::DOOR_OPENED`], [`Message::DOOR_CLOSED`]).
///
/// # Panics
///
/// If the door follows a flag and has none (the original asks the flag -1).
#[doc(alias = "func_80800028_chdoor")]
pub fn step_state<W: DoorWorld>(world: &mut W, actor: ActorIndex) {
    match kind_state(world, actor) {
        CLOSED => {
            let this = door(world, actor);
            let (options, flag, cutscene) = (this.options, this.flag, this.events[0].cutscene);
            if options.has(DoorOptions::FOLLOWS_FLAG) {
                if world.progress_flag(following(flag)) {
                    begin_opening(world, actor);
                }
            } else if cutscene != 0 && world.cutscene_runs(i32::from(cutscene)) {
                begin_opening(world, actor);
            }
        }
        // A guard that is false leaves the state as it is (the last arm).
        OPEN_DELAY if step_timer(world, actor) => enter_state(world, actor, OPENING),
        OPENING if step_motion(world, actor, true) => {
            enter_state(world, actor, OPEN);
            send_message(world, actor, Message::DOOR_OPENED, 0);
        }
        OPEN => {
            let this = door(world, actor);
            let (options, flag, cutscene) = (this.options, this.flag, this.events[1].cutscene);
            if options.has(DoorOptions::CLOSES) {
                if options.has(DoorOptions::FOLLOWS_FLAG) {
                    if !world.progress_flag(following(flag)) {
                        begin_closing(world, actor);
                    }
                } else if cutscene != 0 && world.cutscene_runs(i32::from(cutscene)) {
                    begin_closing(world, actor);
                }
                if options.has(DoorOptions::CLOSES_AT_ONCE) {
                    begin_closing(world, actor);
                }
            }
        }
        CLOSE_DELAY if step_timer(world, actor) => enter_state(world, actor, CLOSING),
        CLOSING if step_motion(world, actor, false) => {
            enter_state(world, actor, CLOSED);
            send_message(world, actor, Message::DOOR_CLOSED, 0);
        }
        _ => {}
    }
}

/// The flag a door that follows its flag asks.
///
/// # Panics
///
/// If the door has none.
pub fn following(flag: Option<GameFlag>) -> GameFlag {
    flag.expect("a door that follows its flag has one")
}

/// One step of a running motion: the timer runs, the door is put between its
/// poses (the amount goes from 0 to 1 when it opens, from 1 to 0 when it
/// closes), and the end sound plays as the timer passes its lead. Whether the
/// timer ran out.
pub fn step_motion<W: DoorWorld>(world: &mut W, actor: ActorIndex, opening: bool) -> bool {
    let previous = world.actors().get(actor).timer;
    let finished = step_timer(world, actor);
    let timer = world.actors().get(actor).timer;
    let move_time = f32::from(door(world, actor).move_time) * TICK;
    let (from, to) = if opening { (1.0, 0.0) } else { (0.0, 1.0) };
    let amount = remap_cosine_eased(timer, 0.0, move_time, from, to);
    set_pose(world, actor, amount);
    if previous >= END_SOUND_LEAD && world.actors().get(actor).timer < END_SOUND_LEAD {
        play_end_sound(world, actor, opening);
    }
    finished
}

/// Puts the door between its poses: 0 is closed, 1 is open
/// (`func_8080032C_chdoor`). The marker follows; a door that pushes out then
/// keeps the players out of its box.
///
/// # Panics
///
/// If the door pushes out and its model has no bounds, and as the callees.
#[doc(alias = "func_8080032C_chdoor")]
pub fn set_pose<W: DoorWorld>(world: &mut W, actor: ActorIndex, amount: f32) {
    let this = door(world, actor);
    let (motion, pose, options) = (this.motion, this.pose, this.options);
    let (closed_position, open_position) = (this.closed_position(), this.open_position());
    match motion {
        DoorMotion::YAW => {
            let (open, closed) = (f32::from(pose[0]), f32::from(pose[1]));
            world.actors_mut().get_mut(actor).rotation.y =
                closed + signed_angle_difference(open, closed) * amount;
        }
        DoorMotion::SLIDE => slide(world, actor, closed_position, open_position, amount),
        DoorMotion::PITCH => {
            let (open, closed) = (f32::from(pose[0]), f32::from(pose[1]));
            world.actors_mut().get_mut(actor).rotation.x =
                closed + signed_angle_difference(open, closed) * amount;
        }
        DoorMotion::ROLL => {
            slide(world, actor, closed_position, open_position, amount);
            world.actors_mut().get_mut(actor).rotation.z = f32::from(pose[6]) * TICK * amount;
        }
        DoorMotion::FADE => {
            // The original's `(s32)` conversion, then the word.
            let alpha = truncate_to_i32((1.0 - amount) * 255.0) as u32; // lint: allow(float-as-int) the original's `(s32)` conversion
            world
                .actors_mut()
                .get_mut(actor)
                .set_alpha_and_stop_fade(alpha);
        }
        _ => {}
    }
    sync_marker_rotation(world, actor);
    if options.has(DoorOptions::PUSHES_OUT) {
        let (min, max) = scaled_model_bounds(world, actor).expect("the door's model has bounds");
        let this = world.actors().get(actor);
        let (position, rotation) = (this.position, this.rotation);
        keep_out_of_turned_box(
            world,
            &position,
            &rotation,
            &min,
            &max,
            KeepOutMask::PLAYERS,
        );
    }
}

/// Puts the actor at `amount` of the way from one whole position to the
/// other.
pub fn slide<W: ActorWorld>(
    world: &mut W,
    actor: ActorIndex,
    closed: vec3::ShortVec3,
    open: vec3::ShortVec3,
    amount: f32,
) {
    let (mut from, mut to) = (Vec3::default(), Vec3::default());
    vec3::short_to_float(&mut from, &closed);
    vec3::short_to_float(&mut to, &open);
    lerp(
        &mut world.actors_mut().get_mut(actor).position,
        &from,
        &to,
        amount,
    );
}

/// Keeps the loop sound going while the door moves, and while the sound is
/// still on after it (`func_8080050C_chdoor`): the three defaults, then the
/// sound at the actor's position.
#[doc(alias = "func_8080050C_chdoor")]
pub fn update_loop_sound_of<W: DoorWorld>(world: &mut W, actor: ActorIndex) {
    let state = kind_state(world, actor);
    let moving = state == OPENING || state == CLOSING;
    let sound = door(world, actor).loop_sound;
    let running = world.actors().get(actor).loop_sound.is_some();
    if sound.sound != 0 && (moving || running) {
        set_defaults(world, sound.sound, sound.volume, sound.pitch);
        let position = world.actors().get(actor).position;
        let script = world.content().interactables.door.sound_script;
        update_loop_sound(world, actor, &position, moving, script);
    }
}

/// Sets the sound, the volume and the pitch (in 1/256) the next sound of the
/// door starts with.
pub fn set_defaults<W: SoundWorld>(world: &mut W, sound: i16, volume: i16, pitch: i16) {
    // The sound number is sign-extended into the word.
    // lint: allow(float-as-int) not a float: an `s16` widened to an `s32`
    world.set_default_sound(i32::from(sound) as u32);
    world.set_default_volume(i32::from(volume));
    world.set_default_pitch(f32::from(pitch) * TICK);
}

/// Plays the one-shot sound at the start of a motion
/// (`func_808005E4_chdoor`).
#[doc(alias = "func_808005E4_chdoor")]
pub fn play_start_sound<W: DoorWorld>(world: &mut W, actor: ActorIndex, opening: bool) {
    let cue = door(world, actor).start_sound;
    play_cue_sound(world, actor, cue, opening);
}

/// Plays the one-shot sound near the end of a motion
/// (`func_8080069C_chdoor`).
#[doc(alias = "func_8080069C_chdoor")]
pub fn play_end_sound<W: DoorWorld>(world: &mut W, actor: ActorIndex, opening: bool) {
    let cue = door(world, actor).end_sound;
    play_cue_sound(world, actor, cue, opening);
}

/// The part of the two cue sounds that they share.
pub fn play_cue_sound<W: DoorWorld>(
    world: &mut W,
    actor: ActorIndex,
    cue: DoorCueSound,
    opening: bool,
) {
    if cue.plays(opening) {
        set_defaults(world, cue.sound, cue.volume, cue.pitch);
        let position = world.actors().get(actor).position;
        let script = world.content().interactables.door.sound_script;
        play_one_shot(world, actor, Some(&position), script);
    }
}

/// Starts the opening from the closed pose (`func_80800754_chdoor`): into the
/// delay if the door has one, into the motion if not, and into the wait for
/// the shot if the door waits for it; the door is put in its closed pose.
/// Nothing happens while [`GameFlag::DOORS_MAY_OPEN`] is clear.
#[doc(alias = "func_80800754_chdoor")]
pub fn begin_opening<W: DoorWorld>(world: &mut W, actor: ActorIndex) {
    let this = door(world, actor);
    let (options, shown_flag) = (this.options, this.events[0].shown_flag);
    let mut state = if this.open_delay != 0 {
        OPEN_DELAY
    } else {
        OPENING
    };
    if world.progress_flag(GameFlag::DOORS_MAY_OPEN) {
        if options.has(DoorOptions::WAITS_FOR_SHOT)
            && (!options.has(DoorOptions::SHOT_ONCE) || !world.progress_flag(shown_flag))
        {
            state = AWAITING_OPENING_SHOT;
        }
        enter_state(world, actor, state);
        let this = door(world, actor);
        let (motion, pose) = (this.motion, this.pose);
        let closed_position = this.closed_position();
        let this = world.actors_mut().get_mut(actor);
        match motion {
            DoorMotion::YAW => this.rotation.y = f32::from(pose[1]),
            DoorMotion::SLIDE => vec3::short_to_float(&mut this.position, &closed_position),
            DoorMotion::PITCH => this.rotation.x = f32::from(pose[1]),
            DoorMotion::ROLL => {
                vec3::short_to_float(&mut this.position, &closed_position);
                this.rotation.z = 0.0;
            }
            DoorMotion::FADE => this.set_alpha_and_stop_fade(255),
            _ => {}
        }
        sync_marker_rotation(world, actor);
    }
}

/// Starts the closing from the open pose (`func_808008A0_chdoor`): as
/// [`begin_opening`] with the closing's delay and event, and without the
/// flag test.
#[doc(alias = "func_808008A0_chdoor")]
pub fn begin_closing<W: DoorWorld>(world: &mut W, actor: ActorIndex) {
    let this = door(world, actor);
    let (options, shown_flag) = (this.options, this.events[1].shown_flag);
    let mut state = if this.close_delay != 0 {
        CLOSE_DELAY
    } else {
        CLOSING
    };
    if options.has(DoorOptions::WAITS_FOR_SHOT)
        && (!options.has(DoorOptions::SHOT_ONCE) || !world.progress_flag(shown_flag))
    {
        state = AWAITING_CLOSING_SHOT;
    }
    enter_state(world, actor, state);
    let this = door(world, actor);
    let (motion, pose, roll) = (this.motion, this.pose, this.open_roll());
    let open_position = this.open_position();
    let this = world.actors_mut().get_mut(actor);
    match motion {
        DoorMotion::YAW => this.rotation.y = f32::from(pose[0]),
        DoorMotion::SLIDE => vec3::short_to_float(&mut this.position, &open_position),
        DoorMotion::PITCH => this.rotation.x = f32::from(pose[0]),
        DoorMotion::ROLL => {
            vec3::short_to_float(&mut this.position, &open_position);
            this.rotation.z = f32::from(roll) * TICK;
        }
        DoorMotion::FADE => this.set_alpha_and_stop_fade(0),
        _ => {}
    }
    sync_marker_rotation(world, actor);
}

/// A player went through the door (`func_808009F4_chdoor`): a door at rest
/// starts its next motion without the delay, and one that moves turns round
/// at once (the timer becomes what the motion has left to run).
///
/// The original zeroes the delay in the block around the start and restores
/// it: the entry actions of the state read it.
#[doc(alias = "func_808009F4_chdoor")]
pub fn player_went_through<W: DoorWorld>(world: &mut W, actor: ActorIndex) {
    match kind_state(world, actor) {
        CLOSED | OPEN_DELAY | AWAITING_OPENING_SHOT => {
            let saved = std::mem::take(&mut door_mut(world, actor).open_delay);
            begin_opening(world, actor);
            door_mut(world, actor).open_delay = saved;
        }
        CLOSING => turn_round_by_player(world, actor, OPENING),
        OPENING => turn_round_by_player(world, actor, CLOSING),
        OPEN | CLOSE_DELAY | AWAITING_CLOSING_SHOT => {
            let saved = std::mem::take(&mut door_mut(world, actor).close_delay);
            begin_closing(world, actor);
            door_mut(world, actor).close_delay = saved;
        }
        _ => {}
    }
}

/// The moving door goes the other way: what the motion has left to run is
/// what the new motion has run.
pub fn turn_round_by_player<W: DoorWorld>(world: &mut W, actor: ActorIndex, state: AnimationIndex) {
    let remaining =
        f32::from(door(world, actor).move_time) * TICK - world.actors().get(actor).timer;
    enter_state(world, actor, state);
    world.actors_mut().get_mut(actor).timer = remaining;
}

/// Enters a state and does what goes with it (`func_80800B14_chdoor`): the
/// actor's state is set (an animation of the kind's table), the loop sound,
/// the activity, the flag, the shot, the jingle, the prop and the visibility
/// follow as the state asks.
///
/// A message that asked the running motion to turn round (`reverse_pending`)
/// turns it instead ([`turn_round`]).
#[doc(alias = "func_80800B14_chdoor")]
pub fn enter_state<W: DoorWorld>(world: &mut W, actor: ActorIndex, state: AnimationIndex) {
    let this = door(world, actor);
    let (options, move_time, open_delay, close_delay) = (
        this.options,
        this.move_time,
        this.open_delay,
        this.close_delay,
    );
    if this.reverse_pending {
        turn_round(world, actor);
        return;
    }
    let follows_flag = options.has(DoorOptions::FOLLOWS_FLAG);
    let stays_active = options.has(DoorOptions::STAYS_ACTIVE);
    start_animation(world, actor, state);
    match state {
        CLOSED => {
            stop_loop_sound(world, actor);
            world
                .actors_mut()
                .get_mut(actor)
                .set_active(follows_flag || stays_active);
            store_flag(world, actor, false);
            if options.has(DoorOptions::SHAKES_WHEN_SHUT) {
                let position = world.actors().get(actor).position;
                let shake = world.start_shake_at(ShakeAxis::FORWARDS, 100.0, 0.85, &position);
                world.set_shake_range(shake, 1000.0, 4000.0);
                world.request_constant(0, 1.0, 0.4);
            }
        }
        OPEN_DELAY => {
            start_event_shot(world, actor, 0);
            let this = world.actors_mut().get_mut(actor);
            this.timer = f32::from(open_delay) * TICK;
            this.set_active(true);
        }
        OPENING => {
            if options.has(DoorOptions::OPENING_JINGLE) {
                world.start_track(OPENING_JINGLE_TRACK);
            }
            if open_delay == 0 {
                start_event_shot(world, actor, 0);
            }
            world.actors_mut().get_mut(actor).timer = f32::from(move_time) * TICK;
            play_start_sound(world, actor, true);
            world.actors_mut().get_mut(actor).set_active(true);
            store_flag(world, actor, true);
        }
        OPEN => {
            stop_loop_sound(world, actor);
            world
                .actors_mut()
                .get_mut(actor)
                .set_active(follows_flag || stays_active);
            if options.has(DoorOptions::SOLID_PROP) {
                clear_prop_flag(world, actor);
            }
            if options.has(DoorOptions::HIDDEN_WHEN_OPEN) {
                world
                    .actors_mut()
                    .get_mut(actor)
                    .lifecycle
                    .set_visible(false);
            }
            if options.has(DoorOptions::DELETE_WHEN_OPEN) {
                world.framework_mut().mark_for_deletion(actor);
            }
        }
        CLOSE_DELAY => {
            start_event_shot(world, actor, 1);
            let this = world.actors_mut().get_mut(actor);
            this.timer = f32::from(close_delay) * TICK;
            this.set_active(true);
        }
        CLOSING => {
            if options.has(DoorOptions::CLOSING_JINGLE) {
                world.start_track(CLOSING_JINGLE_TRACK);
            }
            if close_delay == 0 {
                start_event_shot(world, actor, 1);
            }
            if options.has(DoorOptions::SOLID_PROP) {
                set_prop_flag(world, actor);
            }
            if options.has(DoorOptions::HIDDEN_WHEN_OPEN) {
                world
                    .actors_mut()
                    .get_mut(actor)
                    .lifecycle
                    .set_visible(true);
            }
            world.actors_mut().get_mut(actor).timer = f32::from(move_time) * TICK;
            play_start_sound(world, actor, false);
            world.actors_mut().get_mut(actor).set_active(true);
        }
        AWAITING_OPENING_SHOT => {
            start_event_shot(world, actor, 0);
            world.actors_mut().get_mut(actor).set_active(stays_active);
        }
        AWAITING_CLOSING_SHOT => {
            start_event_shot(world, actor, 1);
            world.actors_mut().get_mut(actor).set_active(stays_active);
        }
        _ => {}
    }
}

/// The turn-round a message asked for, in place of the state asked for: a
/// door that opens closes from where it is, a door that closes opens (the
/// timer is the time of the motion, as at its start); any other state only
/// clears the request.
pub fn turn_round<W: DoorWorld>(world: &mut W, actor: ActorIndex) {
    let this = door(world, actor);
    let (move_time, open_delay) = (this.move_time, this.open_delay);
    match kind_state(world, actor) {
        OPENING => {
            start_animation(world, actor, CLOSING);
            start_event_shot(world, actor, 1);
            world.actors_mut().get_mut(actor).timer = f32::from(move_time) * TICK;
        }
        CLOSING => {
            start_animation(world, actor, OPENING);
            if open_delay == 0 {
                start_event_shot(world, actor, 0);
            }
            world.actors_mut().get_mut(actor).timer = f32::from(move_time) * TICK;
        }
        _ => {}
    }
    door_mut(world, actor).reverse_pending = false;
}

/// Starts the camera's shot of an event, if it has one
/// (`func_80800FC0_chdoor`): a shot that is shown once is started only if its
/// flag was clear (and sets it).
#[doc(alias = "func_80800FC0_chdoor")]
pub fn start_event_shot<W: DoorWorld>(world: &mut W, actor: ActorIndex, index: usize) {
    let this = door(world, actor);
    let (options, event) = (this.options, this.events[index]);
    if !event.armed {
        return;
    }
    let shown_once = options.has(DoorOptions::SHOT_ONCE) && event.shown_flag != GameFlag(0);
    if shown_once && world.replace_progress_flag(event.shown_flag, true) {
        return;
    }
    let marker = world.actors().get(actor).marker;
    world.main_enter_pod_with_node_camera(
        marker,
        None,
        i32::from(event.shot),
        PodFlags(u32::from(event.shot_options)),
    );
}

/// The door's message hook (`chdoor_entrypoint_1`): opens and closes the door
/// on request ([`messages::OPEN`], [`messages::CLOSE`]), starts it when a
/// cutscene begins ([`Message::MAP_LOADED`]), answers a player that calls out
/// ([`Message::CALL_OUT`]) and the camera that reaches a node
/// ([`Message::POD_NODE_REACHED`]). The reply is what the original gives: 0
/// for a message the door does not take, 1 for one it took, the call out's
/// answer, and 2 or 3 for the node.
///
/// # Panics
///
/// As the functions it calls.
#[doc(alias = "chdoor_entrypoint_1")]
pub fn on_message<W: DoorWorld>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    argument: i32,
) -> i32 {
    let this = door(world, actor);
    let (options, events) = (this.options, this.events);
    match message {
        messages::OPEN => {
            if argument != 0 && f32::from(door(world, actor).move_time) * TICK == 0.0 {
                // lint: allow(float-as-int) not a float to integer: an `int` is the seconds
                set_move_time(world, actor, argument as f32);
            }
            match kind_state(world, actor) {
                CLOSING => door_mut(world, actor).reverse_pending = true,
                CLOSED => begin_opening(world, actor),
                _ => {}
            }
            1
        }
        messages::CLOSE => {
            if !options.has(DoorOptions::CLOSES) {
                return 0;
            }
            match kind_state(world, actor) {
                OPENING => door_mut(world, actor).reverse_pending = true,
                OPEN => begin_closing(world, actor),
                _ => {}
            }
            1
        }
        Message::MAP_LOADED => {
            // The original compares the ids with -1, which a byte never is.
            if world.cutscene_runs(i32::from(events[0].cutscene)) {
                begin_opening(world, actor);
                return 1;
            }
            if world.cutscene_runs(i32::from(events[1].cutscene)) {
                begin_closing(world, actor);
                return 1;
            }
            0
        }
        Message::CALL_OUT => {
            if !options.has(DoorOptions::PLAYER_PASSES) {
                return 0;
            }
            i32::from(player_crossed(world, actor, PlayerSlot(argument)))
        }
        Message::POD_NODE_REACHED => {
            if !options.has(DoorOptions::WAITS_FOR_SHOT) {
                return 2;
            }
            if argument == i32::from(events[0].shot) {
                if world.main_node_camera_passed(f32::from(events[0].mark) * TICK) {
                    enter_state(world, actor, OPENING);
                }
            } else if argument == i32::from(events[1].shot)
                && world.main_node_camera_passed(f32::from(events[1].mark) * TICK)
            {
                enter_state(world, actor, CLOSING);
            }
            3
        }
        _ => 0,
    }
}

/// Writes the door's flag for "open" or "closed" (`func_80801330_chdoor`):
/// nothing for a door without a flag or with [`DoorOptions::KEEPS_FLAG`];
/// [`DoorOptions::FLAG_MEANS_CLOSED`] turns the value round.
#[doc(alias = "func_80801330_chdoor")]
pub fn store_flag<W: DoorWorld>(world: &mut W, actor: ActorIndex, open: bool) {
    let this = door(world, actor);
    let (options, flag) = (this.options, this.flag);
    if let Some(flag) = flag
        && !options.has(DoorOptions::KEEPS_FLAG)
    {
        let value = open != options.has(DoorOptions::FLAG_MEANS_CLOSED);
        world.store_progress_flag(flag, i32::from(value));
    }
}

/// The line a player crosses to pass the door: 100 units to each side of the
/// door's position, across its yaw (the x offset is the cosine of the yaw, the
/// z offset the sine), at height 0 (the test is in the xz-plane).
fn crossing_line(position: &Vec3, yaw: f32) -> (Vec3, Vec3) {
    crossing_line_across(position, sin_cos_degrees(yaw))
}

/// [`crossing_line`] for a yaw's sine and cosine.
fn crossing_line_across(position: &Vec3, angle: SinCos) -> (Vec3, Vec3) {
    let (dx, dz) = (angle.cos * 100.0, angle.sin * 100.0);
    (
        Vec3::new(position.x - dx, 0.0, position.z - dz),
        Vec3::new(position.x + dx, 0.0, position.z + dz),
    )
}

/// Whether a player crossed the door's line (`func_808013C0_chdoor`): the
/// player is within 100 units of the door's height and the segment from the
/// player to 200 units ahead of them crosses the 200 units' line through the
/// door's position, across its yaw. If so the door reacts
/// ([`player_went_through`]).
#[doc(alias = "func_808013C0_chdoor")]
pub fn player_crossed<W: DoorWorld>(world: &mut W, actor: ActorIndex, player: PlayerSlot) -> bool {
    let player_position = world.player_position_of(player);
    let this = door(world, actor);
    let height = if this.motion == DoorMotion::SLIDE {
        f32::from(this.closed_position().y)
    } else {
        world.actors().get(actor).position.y
    };
    if abs_f32(player_position.y - height) > 100.0 {
        return false;
    }
    let this = world.actors().get(actor);
    let (position, yaw) = (this.position, this.rotation.y);
    let (line_start, line_end) = crossing_line(&position, yaw);
    let mut ahead = Vec3::default();
    let player_yaw = world.yaw_of(player);
    vec3::set_xz_direction(&mut ahead, player_yaw, 200.0);
    vec3::add_assign(&mut ahead, &player_position);
    if !segments_intersect_xz(&line_start, &line_end, &player_position, &ahead) {
        return false;
    }
    player_went_through(world, actor);
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_crossing_line_runs_across_the_yaw() {
        // The x offset is the cosine (the original's `func_800137AC`), the z offset the sine.
        let angle = SinCos {
            sin: 0.25,
            cos: 0.5,
        };
        let (start, end) = crossing_line_across(&Vec3::new(10.0, 5.0, 20.0), angle);
        assert_eq!((start.x, start.z), (-40.0, -5.0));
        assert_eq!((end.x, end.z), (60.0, 45.0));
        assert_eq!((start.y, end.y), (0.0, 0.0));
    }
}
