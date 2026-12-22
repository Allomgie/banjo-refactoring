//! The Cloud Cuckooland wasp statue (TU `ch/waspstatue.c`, overlay `chwaspstatue`, 11 functions):
//! hitting it starts a ten-second countdown; enough hits in time set a flag. A second actor, the
//! door, opens for Bee Banjo once the flag is set.
//!
//! | Original | Rust |
//! |---|---|
//! | `func_80800000_chwaspstatue` | [`first_update`] |
//! | `func_8080003C_chwaspstatue` | [`update`] |
//! | `func_80800134_chwaspstatue` | `set_state` (private) |
//! | `func_80800350_chwaspstatue` | [`on_message`] |
//! | `chwaspstatue_entrypoint_0` | [`time_up`] |
//! | `chwaspstatue_entrypoint_1` | [`info`], [`entry`] |
//! | `func_80800544_chwaspstatue` | [`door_first_update`] |
//! | `chwaspstatue_entrypoint_2` | [`door_info`], [`door_entry`] |
//!
//! # Equivalence decisions
//!
//! - **\[D\] The time-up's first argument** (`param_0`) is not read; the expiry hands the marker
//!   as the second ([`time_up`] takes the marker).
//! - **\[D\] The fade value's truncation:** the draw's fade is the original's `(s32)` of the
//!   remapped timer.
//! - **\[D\] The hit count** is the actor's own value (nine bits), which the second hit state
//!   counts down; it is only counted in the state that starts it at 20.
//! - **\[D\] The services.** One method per callee that leaves the content
//!   ([`WaspStatueServices`], [`WaspDoorServices`]).

use crate::interactables::door::build::{
    make_sliding, set_move_time, set_open_delay, use_sound_preset,
};
use crate::interactables::door::{DoorOptions, DoorWorld};
use crate::interactables::kind_data;
use crate::interactables::switch::messages::SWITCH_PRESSED;
use crate::kind::{ActorInfo, KindEntry};
use crate::state::ContentWorld;
use bt_core::math::float::truncate_to_i32;
use bt_core::math::scalar::remap_clamped;
use bt_core::math::vec3::Vec3;
use bt_game_core::actors::framework::MarkerId;
use bt_game_core::actors::framework::animation::playback::AnimationIndex;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::kind::{ActorHook, ActorId, MessageHook};
use bt_game_core::actors::framework::messages::{Message, send_to_actor_id};
use bt_game_core::actors::framework::world::ActorWorld;
use bt_game_core::actors::player::{PlayerSlot, TransformationMask};
use bt_game_core::subsystems::camera::pod::PodFlags;
use bt_game_core::subsystems::progress::GameFlag;
use bt_game_core::subsystems::timers::{TimerExpiry, TimerExpiryCall, TimerSlot};
use bt_game_core::subsystems::ui::HudItem;

/// The statue's actor id, and the door's.
pub const WASP_STATUE_ID: ActorId = ActorId(0x40F);
pub const WASP_DOOR: ActorId = ActorId(0x411);
/// The overlay `chwaspstatue`'s place in the overlay table and where the descriptors lie in it
/// (`D_80800740_chwaspstatue`, `D_80800788_chwaspstatue`).
const OVERLAY: u16 = 599;
const STATUE_DESCRIPTOR: u32 = 0x8080_0740;
const DOOR_DESCRIPTOR: u32 = 0x8080_0788;

/// The expiry of the countdown (the P3-21 list's number 3): the time is up.
pub const WASP_STATUE: TimerExpiry = TimerExpiry(3);

/// The states: waiting for the first hit, the countdown started, waiting for the hits, time up,
/// solved, done.
const IDLE: u32 = 1;
const STARTED: u32 = 2;
const COUNTING: u32 = 3;
const TIME_UP: u32 = 4;
const SOLVED: u32 = 5;
const DONE: u32 = 6;

/// The flags: the statue is solved, the tutorial shows (the hits started), the time-up text was
/// said, the first strike was said.
const SOLVED_FLAG: GameFlag = GameFlag(0x35A);
const HITS_STARTED: GameFlag = GameFlag(0x6D8);
const TIME_UP_SAID: GameFlag = GameFlag(0x6D9);
const STRUCK_SAID: GameFlag = GameFlag(0x6DA);
/// The flag that says whether the door may open.
const DOOR_OPEN_FLAG: GameFlag = GameFlag(0x9FD);
/// The flag the door's event sets.
const DOOR_EVENT_FLAG: GameFlag = GameFlag(0x3DF);

/// The dialogs the statue says, with the options and the voice.
const START_TEXT: u32 = 0x1416;
const STRUCK_TEXT: u32 = 0x1417;
const SOLVED_TEXT: u32 = 0x1418;
const TIME_UP_TEXT: u32 = 0x1419;
const OPTIONS: u32 = 0xF;
const VOICE: i32 = 0x6D;
/// What the dialog's choice answers: with the answer in the low half, 20 hits or 10.
const HITS_IF_YES: i32 = 20;
const HITS_IF_NO: i32 = 10;
/// The number of hits to make, the time, the display and the pause between the states.
const HITS: u32 = 20;
const COUNTDOWN: f32 = 10.0;
const COUNTDOWN_DISPLAY: i16 = 10;
const PAUSE: f32 = 2.0;
/// The camera: the nodes of the first and of the time-up text, and the flags.
const START_NODE: i32 = 0x15;
const TIME_UP_NODE: i32 = 0x1B;
const CAMERA_FLAGS: PodFlags = PodFlags(0x810);
/// The music: the tracks of the time up, of the solved state, of a hit.
const TIME_UP_TRACK: i32 = 0x19;
const SOLVED_TRACK: i32 = 0x10;
const HIT_TRACK: i32 = 14;
/// The HUD's item of the hit counter.
const COUNTER: HudItem = HudItem(0xFF);
/// The timer the countdown runs in.
const COUNTDOWN_TIMER: TimerSlot = TimerSlot(0);
/// How far the players are pushed out of the statue, as a part of its radius.
const PUSH_RADIUS: f32 = 0.75;
/// The statue's model fades with the timer over this time.
const FADE_TIME: f32 = 2.0;
/// The door's make: the distance per unit of scale, the options, and the extra angle.
const DOOR_DISTANCE: f32 = 346.0;
const DOOR_OPTIONS: DoorOptions = DoorOptions(0x83);
const DOOR_PITCH_OFFSET: f32 = 90.0;
/// The door's timing, sound preset and event: the time it moves for, the delay it opens after,
/// the preset, and the first event's shot and options.
const DOOR_MOVE_TIME: f32 = 2.0;
const DOOR_OPEN_DELAY: f32 = 0.5;
const DOOR_SOUND_PRESET: usize = 5;
const DOOR_EVENT_SHOT: u8 = 0x1D;
const DOOR_EVENT_OPTIONS: u16 = 0x810;
/// The forms the door opens for: Bee Banjo.
const DOOR_FORMS: TransformationMask = TransformationMask(0x20);

/// The dialog's answers: the choice message and the replies.
const CHOICE_REPLY_UNKNOWN: i32 = 0;
/// The shot-end message's argument that starts the counting, and its reply.
const SHOT_END_START: i32 = 21;
const SHOT_END_REPLY: i32 = 3;

/// What the statue asks of the game outside the content, one method per original callee that
/// leaves it (D-W5-41).
pub trait WaspStatueServices: ActorWorld + ContentWorld {
    /// `func_800DA298`: whether a progress flag is set.
    fn flag_is_set(&mut self, flag: GameFlag) -> bool;

    /// `func_800DA544`: sets a progress flag.
    fn set_flag(&mut self, flag: GameFlag);

    /// `func_800D91EC`: counts a timer up by the frame's time; when it passes the limit it is
    /// set to the limit and the answer is `true` (`FrameTime::count_up_to_limit`).
    fn count_up_to_limit(&mut self, timer: &mut f32, limit: f32) -> bool;

    /// `func_800D90A4`: steps a timer by the frame's time; whether it ran out
    /// (`FrameTime::step_timer_or_expire`).
    fn step_timer_or_expire(&mut self, timer: &mut f32) -> bool;

    /// `func_800D2498`: shows a HUD counter (`ui::show_counter`; bound `UiState + UiWorld`).
    fn show_counter(&mut self, item: HudItem, value: u32, extra: u32);

    /// `func_800CE8D8`: starts a timer (`timers::start_timer`; bound `TimerState`).
    fn start_timer(&mut self, slot: TimerSlot, time: f32, display: i16);

    /// `func_800CE928`: sets a timer's expiry and its argument (`timers::set_timer_expiry`;
    /// bound `TimerState`).
    fn set_timer_expiry(&mut self, slot: TimerSlot, expiry: Option<TimerExpiryCall>);

    /// `func_800CE88C`: enables or disables a timer (`timers::enable_timer`; bound `TimerState`).
    fn enable_timer(&mut self, slot: TimerSlot, enable: bool);

    /// `_subaddieDll_entrypoint_4`: sets the actor's activity radius back to its default
    /// (`false`) or to everywhere (`true`).
    fn reset_activity_radius(&mut self, actor: ActorIndex, everywhere: bool);

    /// `func_80101FDC`: starts an animation of the actor.
    fn start_animation(&mut self, actor: ActorIndex, index: AnimationIndex);

    /// `_subaddiedialog_entrypoint_11`: starts a dialog spoken by a marker, with the camera at a
    /// point (the last argument is the voice).
    fn say(&mut self, owner: MarkerId, text: u32, options: u32, position: &Vec3, voice: i32);

    /// `_capod_entrypoint_13`: enters the main camera's pod with a node camera
    /// (`pod::main_enter_pod_with_node_camera`; bound `PodWorld`).
    fn main_enter_pod_with_node_camera(
        &mut self,
        track: Option<MarkerId>,
        target: Option<MarkerId>,
        node: i32,
        flags: PodFlags,
    ) -> bool;

    /// `func_800FC6B0`: starts a music track unless it plays (`MusicWorld::start_track_if_free`).
    fn start_track_if_free(&mut self, track: i32);

    /// `func_800FC660`: starts a music track (`MusicWorld::start_track`).
    fn start_track(&mut self, track: i32);

    /// `func_801015D0`: the standard preparation of a draw (`model_draw::standard_pre_draw`; bound
    /// `DrawWorld`).
    fn standard_pre_draw(&mut self, actor: ActorIndex);

    /// `func_800DF6BC`: sets the primitive colour to one value in all channels and the fade alpha
    /// (`ModelRenderWorld::set_fade_color`).
    fn set_fade_color(&mut self, value: i32, env_alpha: i32);

    /// `func_8010C93C`: pushes the players out of the actor's cylinder
    /// (`push_out::push_players_out_of_actor`; bound `PhysicsEnv`).
    fn push_players_out_of_actor(&mut self, actor: ActorIndex, centre: &Vec3, radius_scale: f32);
}

/// What the door asks of the game outside the content (D-W5-41); the door's own build functions
/// are called as they are.
pub trait WaspDoorServices: ActorWorld {
    /// `func_800F54E4`: the main player (`PartyWorld::main_player`).
    fn main_player(&mut self) -> PlayerSlot;

    /// `chdoormake_entrypoint_9`: sets the door's event: the shot and its pod options (not yet on
    /// main: the unit 5a-1 `door` rest ports it as `door::build::set_event`).
    fn set_event(&mut self, actor: ActorIndex, index: usize, shot: u8, shot_options: u16);

    /// `chdoormake_entrypoint_10`: sets the flag the door's event shows (not yet on main: the unit
    /// 5a-1 `door` rest ports it as `door::build::set_event_flag`).
    fn set_event_flag(&mut self, actor: ActorIndex, index: usize, flag: GameFlag);
}

/// What the statue's two kinds reach, together.
pub trait WaspStatueWorld: WaspStatueServices + WaspDoorServices + DoorWorld {}

impl<W: WaspStatueServices + WaspDoorServices + DoorWorld> WaspStatueWorld for W {}

/// The statue's entry for the registry.
pub fn entry<W: WaspStatueWorld>() -> KindEntry<W> {
    KindEntry {
        data: kind_data(OVERLAY, STATUE_DESCRIPTOR),
        info: info::<W>,
    }
}

/// The door's entry for the registry.
pub fn door_entry<W: WaspStatueWorld>() -> KindEntry<W> {
    KindEntry {
        data: kind_data(OVERLAY, DOOR_DESCRIPTOR),
        info: door_info::<W>,
    }
}

/// The kinds of this module with their actor ids.
pub fn wasp_statue_kinds<W: WaspStatueWorld>() -> Vec<(ActorId, KindEntry<W>)> {
    vec![
        (WASP_STATUE_ID, entry::<W>()),
        (WASP_DOOR, door_entry::<W>()),
    ]
}

/// The statue's descriptor: the hooks of this module.
#[doc(alias = "chwaspstatue_entrypoint_1")]
pub fn info<W: WaspStatueServices>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(update::<W> as ActorHook<W>),
        first_update: Some(first_update::<W> as ActorHook<W>),
        on_message: Some(on_message::<W> as MessageHook<W>),
        ..ActorInfo::default()
    }
}

/// The door's descriptor: the first update of this module (its update and messages are the
/// door's own).
#[doc(alias = "chwaspstatue_entrypoint_2")]
pub fn door_info<W: WaspStatueWorld>() -> ActorInfo<W> {
    ActorInfo {
        first_update: Some(door_first_update::<W> as ActorHook<W>),
        ..ActorInfo::default()
    }
}

/// The first update: a statue that was solved before is done, any other waits for the first hit.
#[doc(alias = "func_80800000_chwaspstatue")]
pub fn first_update<W: WaspStatueServices>(world: &mut W, actor: ActorIndex) {
    let state = if world.flag_is_set(SOLVED_FLAG) {
        DONE
    } else {
        IDLE
    };
    set_state(world, actor, state);
}

/// A frame: the started statue waits for the hits to be allowed (the first dialog), a counting
/// statue shows its hits, a statue whose time is up waits to start again, a solved one is done;
/// then the players are pushed out of it.
#[doc(alias = "func_8080003C_chwaspstatue")]
pub fn update<W: WaspStatueServices>(world: &mut W, actor: ActorIndex) {
    let state = world.actors().get(actor).territory.kind_state();
    match state {
        STARTED => {
            let mut timer = world.actors().get(actor).timer;
            let limit = world.count_up_to_limit(&mut timer, FADE_TIME);
            world.actors_mut().get_mut(actor).timer = timer;
            if limit && world.flag_is_set(HITS_STARTED) {
                set_state(world, actor, COUNTING);
            }
            show_hits(world, actor);
        }
        COUNTING => show_hits(world, actor),
        TIME_UP => {
            let mut timer = world.actors().get(actor).timer;
            let ran_out = world.step_timer_or_expire(&mut timer);
            world.actors_mut().get_mut(actor).timer = timer;
            if ran_out {
                set_state(world, actor, IDLE);
            }
        }
        SOLVED => set_state(world, actor, DONE),
        _ => {}
    }
    let position = world.actors().get(actor).position;
    world.push_players_out_of_actor(actor, &position, PUSH_RADIUS);
}

/// Shows the hits the statue has left on the HUD.
fn show_hits<W: WaspStatueServices>(world: &mut W, actor: ActorIndex) {
    let hits = world.actors().get(actor).ids.kind_value();
    world.show_counter(COUNTER, hits, 0);
}

/// The messages: a strike says the first hint once; a shot starts the countdown or counts a hit
/// (and solves the statue with the last); the end of a shot lets the counting start; the draw
/// fades the model with the timer; the dialog's choice says how many hits to make.
#[doc(alias = "func_80800350_chwaspstatue")]
pub fn on_message<W: WaspStatueServices>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    argument: i32,
) -> i32 {
    match message {
        Message::STRUCK => {
            if !world.flag_is_set(STRUCK_SAID) {
                world.set_flag(STRUCK_SAID);
                let (marker, position) = marker_and_position(world, actor);
                world.say(marker, STRUCK_TEXT, OPTIONS, &position, VOICE);
            }
            1
        }
        Message::SHOT => {
            let state = world.actors().get(actor).territory.kind_state();
            if state == IDLE {
                set_state(world, actor, STARTED);
                world.start_track(HIT_TRACK);
            } else if state == COUNTING {
                let this = world.actors_mut().get_mut(actor);
                let hits = this.ids.kind_value().wrapping_sub(1);
                this.ids.set_kind_value(hits);
                if this.ids.kind_value() == 0 {
                    set_state(world, actor, SOLVED);
                }
                world.start_track(HIT_TRACK);
            }
            1
        }
        Message::SHOT_END => {
            if argument == SHOT_END_START {
                set_state(world, actor, COUNTING);
                world.set_flag(HITS_STARTED);
            }
            SHOT_END_REPLY
        }
        Message::PRE_DRAW => {
            world.standard_pre_draw(actor);
            let timer = world.actors().get(actor).timer;
            let fade = truncate_to_i32(remap_clamped(timer, 0.0, FADE_TIME, 0.0, 255.0)); // lint: allow(float-as-int) via truncate_to_i32
            world.set_fade_color(fade, 255);
            1
        }
        Message::DIALOG_CHOICE => {
            if (argument >> 16) as i16 == START_TEXT as i16 {
                if argument as i16 != 0 {
                    HITS_IF_YES
                } else {
                    HITS_IF_NO
                }
            } else {
                CHOICE_REPLY_UNKNOWN
            }
        }
        _ => 0,
    }
}

/// The countdown ran out: the statue of the marker is in the time-up state.
#[doc(alias = "chwaspstatue_entrypoint_0")]
pub fn time_up<W: WaspStatueServices>(world: &mut W, marker: MarkerId) {
    let actor = world.actors().of_marker(world.markers(), marker);
    set_state(world, actor, TIME_UP);
}

/// The statue's marker and position.
fn marker_and_position<W: WaspStatueServices>(world: &W, actor: ActorIndex) -> (MarkerId, Vec3) {
    let this = world.actors().get(actor);
    (this.marker.expect("a statue has a marker"), this.position)
}

/// Puts the statue in a state; the animation of the same number starts.
#[doc(alias = "func_80800134_chwaspstatue")]
fn set_state<W: WaspStatueServices>(world: &mut W, actor: ActorIndex, state: u32) {
    let (marker, position) = marker_and_position(world, actor);
    match state {
        IDLE => world.reset_activity_radius(actor, false),
        STARTED => {
            world.reset_activity_radius(actor, true);
            world.start_timer(COUNTDOWN_TIMER, COUNTDOWN, COUNTDOWN_DISPLAY);
            world.set_timer_expiry(COUNTDOWN_TIMER, Some((WASP_STATUE, i32::from(marker.0))));
            let this = world.actors_mut().get_mut(actor);
            this.ids.set_kind_value(HITS);
            this.timer = 0.0;
            if !world.flag_is_set(HITS_STARTED) {
                world.main_enter_pod_with_node_camera(
                    Some(marker),
                    Some(marker),
                    START_NODE,
                    CAMERA_FLAGS,
                );
                world.say(marker, START_TEXT, OPTIONS, &position, VOICE);
            } else {
                world.enable_timer(COUNTDOWN_TIMER, true);
            }
        }
        COUNTING => {
            if !world.flag_is_set(HITS_STARTED) {
                world.enable_timer(COUNTDOWN_TIMER, true);
            }
            world.actors_mut().get_mut(actor).timer = PAUSE;
        }
        TIME_UP => {
            if !world.flag_is_set(TIME_UP_SAID) {
                world.set_flag(TIME_UP_SAID);
                world.say(marker, TIME_UP_TEXT, OPTIONS, &position, VOICE);
                world.main_enter_pod_with_node_camera(
                    Some(marker),
                    Some(marker),
                    TIME_UP_NODE,
                    CAMERA_FLAGS,
                );
            }
            world.start_track_if_free(TIME_UP_TRACK);
            world.actors_mut().get_mut(actor).timer = PAUSE;
        }
        SOLVED => {
            world.start_track_if_free(SOLVED_TRACK);
            world.show_counter(COUNTER, 0, 0);
            world.say(marker, SOLVED_TEXT, OPTIONS, &position, VOICE);
            send_to_actor_id(world, i32::from(WASP_DOOR.0), SWITCH_PRESSED, 0);
            world.set_flag(SOLVED_FLAG);
            world.actors_mut().get_mut(actor).timer = PAUSE;
            world.enable_timer(COUNTDOWN_TIMER, false);
        }
        DONE => {
            world.reset_activity_radius(actor, false);
            world.actors_mut().get_mut(actor).timer = PAUSE;
        }
        _ => {}
    }
    world.start_animation(actor, AnimationIndex(state));
}

/// The door's first update: it may open once the statue is solved and the player is Bee Banjo;
/// the sliding door is built with its timing, sound and event.
#[doc(alias = "func_80800544_chwaspstatue")]
pub fn door_first_update<W: WaspStatueWorld>(world: &mut W, actor: ActorIndex) {
    let main = world.main_player();
    let can_open =
        world.has_transformation_in(main, DOOR_FORMS) && world.progress_flag(SOLVED_FLAG);
    world.store_progress_flag(DOOR_OPEN_FLAG, i32::from(can_open));
    let (yaw, pitch, scale) = {
        let this = world.actors().get(actor);
        (
            this.rotation.y,
            this.rotation.x + DOOR_PITCH_OFFSET,
            this.scale,
        )
    };
    make_sliding(
        world,
        actor,
        yaw,
        pitch,
        scale * DOOR_DISTANCE,
        DOOR_OPTIONS,
        Some(DOOR_OPEN_FLAG),
    );
    set_move_time(world, actor, DOOR_MOVE_TIME);
    set_open_delay(world, actor, DOOR_OPEN_DELAY);
    use_sound_preset(world, actor, DOOR_SOUND_PRESET);
    world.set_event(actor, 0, DOOR_EVENT_SHOT, DOOR_EVENT_OPTIONS);
    world.set_event_flag(actor, 0, DOOR_EVENT_FLAG);
}
