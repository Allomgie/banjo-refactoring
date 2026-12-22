//! The timed grill in the waterfall area of Glitter Gulch Mine and its switch (TUs
//! `ch/waterfall/grill.c`, overlay `chwaterfallgrill`, 5 functions, and
//! `ch/waterfall/grillswitch.c`, overlay `chwaterfallgrillswitch`, 3 functions): a grill that
//! opens when its switch is pressed, stays open for 35 seconds, and closes again unless the
//! player has reached the area behind it.
//!
//! - The **grill** (0x11B) is a sliding door of the door library that follows the flag 0x9F2. A
//!   message that opens it starts the first of the game's timers with 35 seconds and the grill's
//!   expiry; when the timer runs out the grill is told to close (in the mine) or its flag is
//!   cleared. When the player gets inside the cylinder behind it, it stays open for good: the
//!   flag 0x503 is set and the timer is cancelled.
//! - The **switch** (0x11C) is a [`LinkedSwitch`] member that tells the grill when it goes down.
//!
//! | Original | Rust |
//! |---|---|
//! | `chwaterfallgrill_entrypoint_1` | [`waterfall_grill_info`] |
//! | `func_80800000_chwaterfallgrill` | [`waterfall_grill_update`] |
//! | `func_8080008C_chwaterfallgrill` | [`waterfall_grill_first_update`] |
//! | `func_808001E0_chwaterfallgrill` | [`waterfall_grill_on_message`] with [`start_countdown`] |
//! | `chwaterfallgrill_entrypoint_0` | [`waterfall_timer_expired`] |
//! | `chwaterfallgrillswitch_entrypoint_0` | [`waterfall_switch_info`] |
//! | `func_80800054_chwaterfallgrillswitch`, `func_80800000_chwaterfallgrillswitch` | [`waterfall_switch_first_update`], [`waterfall_switch_on_message`] |
//!
//! # Equivalence decisions
//!
//! - **\[D\] The timer's expiry is an id** ([`WATERFALL_GRILL`]), as the timers keep it
//!   (P3-21): the original compares the stored function with its own hook, the port the id.
//! - **\[D\] The hooks declare what they do not use.** The update and the expiry are written with
//!   parameters they do not read and a result they do not give; the port has neither.
//! - **The switch's flag is the flag number 0**, as in the original, and its message hook calls
//!   the library with the message ored with itself, which is the message.
//! - **The standard slots.** The descriptors' other slots hold the framework's functions; the
//!   kinds set only their own hooks, as the other kinds of the content do.

use crate::interactables::door::run::kind_state;
use crate::interactables::door::{self, DoorOptions, DoorWorld, OPEN};
use crate::interactables::kind_data;
use crate::interactables::switch::{
    self, LinkedSwitch, Switch, SwitchWorld, bind_linked, messages as switch_messages,
    on_message_linked,
};
use crate::kind::{ActorInfo, KindEntry, KindState, local, local_mut};
use bt_core::math::vec3::Vec3;
use bt_game_core::actors::framework::ActorIndex;
use bt_game_core::actors::framework::kind::{ActorHook, ActorId, MessageHook};
use bt_game_core::actors::framework::messages::Message;
use bt_game_core::actors::player::TransformationMask;
use bt_game_core::subsystems::progress::{GameFlag, ProgressWorld};
use bt_game_core::subsystems::timers::{TimerExpiry, TimerExpiryCall, TimerSlot};
use bt_game_core::world::manager::{ManagerWorld, MapId};

/// The overlays' places in the overlay table: `chwaterfallgrill` and `chwaterfallgrillswitch`.
const GRILL_OVERLAY: u16 = 493;
const SWITCH_OVERLAY: u16 = 492;

/// The actor ids of the grill and of its switch.
pub const WATERFALL_GRILL_ID: ActorId = ActorId(0x11B);
pub const WATERFALL_SWITCH: ActorId = ActorId(0x11C);

/// The timer expiry that closes the grill (`chwaterfallgrill_entrypoint_0`).
pub const WATERFALL_GRILL: TimerExpiry = TimerExpiry(9);

/// The timer the grill uses (the first).
const TIMER: TimerSlot = TimerSlot(0);

/// The seconds the grill stays open and the timer's display.
const OPEN_SECONDS: f32 = 35.0;
const TIMER_DISPLAY: i16 = 0x23;

/// The flag that says the grill is open (the door follows it), and the flag that says the player
/// has reached the area behind it.
const GRILL_OPEN: GameFlag = GameFlag(0x9F2);
const REACHED: GameFlag = GameFlag(0x503);

/// The cylinder behind the grill the player has to reach: radius, top and bottom, around the
/// grill's home.
const REACH_RADIUS: i32 = 0xB4;
const REACH_TOP: i32 = 0xC8;
const REACH_BOTTOM: i32 = -350;

/// The music track that plays when the player reaches the area.
const REACHED_TRACK: i32 = 0x10;

/// The map the grill is in (Glitter Gulch Mine).
const MINE: MapId = MapId(0xC7);

/// How far the grill slides (a quarter turn from yaw 0) and its options (0x408A).
const SLIDE: f32 = 440.0;
const SLIDE_PITCH: f32 = 90.0;
const GRILL_OPTIONS: DoorOptions = DoorOptions::WAITS_FOR_SHOT
    .with(DoorOptions::SHOT_ONCE)
    .with(DoorOptions::STAYS_ACTIVE)
    .with(DoorOptions::CLOSES);

/// The sound preset, the seconds of a motion, and the two events: the camera shot, its options,
/// the flag that says it was shown and the mark the door waits for.
const SOUND_PRESET: usize = 2;
const MOVE_SECONDS: f32 = 2.5;
const OPENING_EVENT: Event = Event {
    shot: 0,
    options: 16,
    shown: GameFlag(0x501),
    mark: 0.949_996_95,
};
const CLOSING_EVENT: Event = Event {
    shot: 2,
    options: 16,
    shown: GameFlag(0x502),
    mark: 0.25,
};

/// One of the grill's two events.
#[derive(Clone, Copy, Debug)]
struct Event {
    shot: u8,
    options: u16,
    shown: GameFlag,
    mark: f32,
}

/// The messages that tell the grill the door of the mine opened or closed, and the grill's message
/// to close.
const DOOR_OPENED: Message = Message::DOOR_OPENED;
const DOOR_CLOSED: Message = Message::DOOR_CLOSED;

/// What the grill asks of the game outside the door library's bundle: one method per callee whose
/// port item is bound by more than the library's world (rule 19a).
pub trait WaterfallGrillServices: DoorWorld + ManagerWorld {
    /// `func_800CE8D8`: starts a timer with a time and a display (`timers::start_timer`; bound
    /// `TimerState`).
    fn start_timer(&mut self, slot: TimerSlot, time: f32, display: i16);

    /// `func_800CE88C`: counts the enable count of a timer up, or down (`timers::enable_timer`;
    /// bound `TimerState`).
    fn enable_timer(&mut self, slot: TimerSlot, enable: bool);

    /// `func_800CE928`: stores the expiry of a timer, or none (`timers::set_timer_expiry`;
    /// bound `TimerState`).
    fn set_timer_expiry(&mut self, slot: TimerSlot, expiry: Option<TimerExpiryCall>);

    /// `func_800CE95C`: the expiry of a timer, without its argument (`timers::timer_expiry`;
    /// bound `TimerState`).
    fn timer_expiry(&mut self, slot: TimerSlot) -> Option<TimerExpiry>;

    /// `func_800CEAA8`: whether a timer runs (`timers::timer_running`; bound `TimerState`).
    fn timer_running(&mut self, slot: TimerSlot) -> bool;

    /// `func_8010CB0C`: whether the main player is inside the upright cylinder around a centre
    /// (`PlayerSense::player_within_cylinder`; bound `ActorWorld`, read from the framework).
    fn player_within_cylinder(&mut self, centre: &Vec3, radius: i32, top: i32, bottom: i32)
    -> bool;
}

/// What the module's kinds need of the world together.
pub trait WaterfallGrillWorld: WaterfallGrillServices + SwitchWorld {}

impl<W: WaterfallGrillServices + SwitchWorld> WaterfallGrillWorld for W {}

/// The grill's local block (words 0 to 2): where it was placed, which is where the player has to
/// be near to have reached the area behind it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct WaterfallGrill {
    /// Words 0 to 2.
    pub home: Vec3,
}

impl KindState for WaterfallGrill {}

/// What the switch binds and sends: the flag number 0, the presser mask 0x201, and the message
/// that opens the grill.
const SWITCH_LINK: LinkedSwitch = LinkedSwitch {
    flag: GameFlag(0),
    pressers: Some(TransformationMask(0x201)),
    deactivates_when_pressed: false,
    target: WATERFALL_GRILL_ID,
    on_pressed: switch_messages::SWITCH_PRESSED,
    on_released: None,
    shot: None,
    library_on_press: true,
};

/// The kinds of the module with the actor id each is registered under.
pub fn waterfall_grill_kinds<W: WaterfallGrillWorld>() -> Vec<(ActorId, KindEntry<W>)> {
    vec![
        (
            WATERFALL_GRILL_ID,
            KindEntry {
                data: kind_data(GRILL_OVERLAY, 0x8080_0330),
                info: waterfall_grill_info::<W>,
            },
        ),
        (
            WATERFALL_SWITCH,
            KindEntry {
                data: kind_data(SWITCH_OVERLAY, 0x8080_0090),
                info: waterfall_switch_info::<W>,
            },
        ),
    ]
}

/// The descriptor of the grill (`chwaterfallgrill_entrypoint_1`).
#[doc(alias = "chwaterfallgrill_entrypoint_1")]
pub fn waterfall_grill_info<W: WaterfallGrillServices>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(waterfall_grill_update::<W> as ActorHook<W>),
        first_update: Some(waterfall_grill_first_update::<W> as ActorHook<W>),
        on_message: Some(waterfall_grill_on_message::<W> as MessageHook<W>),
        ..ActorInfo::default()
    }
}

/// The descriptor of the switch (`chwaterfallgrillswitch_entrypoint_0`).
#[doc(alias = "chwaterfallgrillswitch_entrypoint_0")]
pub fn waterfall_switch_info<W: SwitchWorld>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(switch::update::<W, Switch> as ActorHook<W>),
        first_update: Some(waterfall_switch_first_update::<W> as ActorHook<W>),
        on_message: Some(waterfall_switch_on_message::<W> as MessageHook<W>),
        ..ActorInfo::default()
    }
}

/// The grill's update (`func_80800000_chwaterfallgrill`): the library's update; an open grill
/// whose area the player has reached stays open for good: the flag is set, the timer is cancelled
/// and its display switched off, the track plays and the grill is switched off.
#[doc(alias = "func_80800000_chwaterfallgrill")]
pub fn waterfall_grill_update<W: WaterfallGrillServices>(world: &mut W, actor: ActorIndex) {
    door::update(world, actor);
    if kind_state(world, actor) == OPEN {
        let home = local::<W, WaterfallGrill>(world, actor).home;
        if world.player_within_cylinder(&home, REACH_RADIUS, REACH_TOP, REACH_BOTTOM) {
            world.set_progress_flag(REACHED);
            world.set_timer_expiry(TIMER, None);
            world.enable_timer(TIMER, false);
            world.start_track(REACHED_TRACK);
            world.actors_mut().get_mut(actor).set_active(false);
        }
    }
}

/// The grill's first update (`func_8080008C_chwaterfallgrill`): the flag that the door follows is
/// set when the area was reached and cleared when no timer runs with this grill's expiry; the
/// grill remembers where it stands, is built as a sliding door with its two events, and is
/// switched off when the area was reached or the flag is not set.
#[doc(alias = "func_8080008C_chwaterfallgrill")]
pub fn waterfall_grill_first_update<W: WaterfallGrillServices>(world: &mut W, actor: ActorIndex) {
    if world.progress_flag(REACHED) {
        world.set_progress_flag(GRILL_OPEN);
    } else if !world.timer_running(TIMER) || world.timer_expiry(TIMER) != Some(WATERFALL_GRILL) {
        world.clear_progress_flag(GRILL_OPEN);
    }
    let position = world.actors().get(actor).position;
    local_mut::<W, WaterfallGrill>(world, actor).home = position;
    if door::make_sliding(
        world,
        actor,
        0.0,
        SLIDE_PITCH,
        SLIDE,
        GRILL_OPTIONS,
        Some(GRILL_OPEN),
    )
    .exists()
    {
        door::use_sound_preset(world, actor, SOUND_PRESET);
        door::set_move_time(world, actor, MOVE_SECONDS);
        for (index, event) in [OPENING_EVENT, CLOSING_EVENT].into_iter().enumerate() {
            door::set_event(world, actor, index, event.shot, event.options);
            door::set_event_flag(world, actor, index, event.shown);
            door::set_event_mark(world, actor, index, event.mark);
        }
    }
    if world.progress_flag(REACHED) || !world.progress_flag(GRILL_OPEN) {
        world.actors_mut().get_mut(actor).set_active(false);
    }
}

/// The grill's message hook (`func_808001E0_chwaterfallgrill`): the switch's press opens the grill
/// (it is switched on, and the countdown starts if the timer is free) unless the area was
/// reached, which answers 0; the door's opening starts the countdown and shows the timer; its
/// closing switches the grill off. The library answers.
#[doc(alias = "func_808001E0_chwaterfallgrill")]
pub fn waterfall_grill_on_message<W: WaterfallGrillServices>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    argument: i32,
) -> i32 {
    match message {
        door::messages::OPEN => {
            if world.progress_flag(REACHED) {
                return 0;
            }
            if world.timer_running(TIMER) {
                start_countdown(world);
            }
            world.actors_mut().get_mut(actor).set_active(true);
        }
        DOOR_OPENED => {
            start_countdown(world);
            world.enable_timer(TIMER, true);
        }
        DOOR_CLOSED => world.actors_mut().get_mut(actor).set_active(false),
        _ => {}
    }
    door::on_message(world, actor, message, argument)
}

/// Starts the 35 seconds of the timer and sets the grill's expiry (the two calls two arms of the
/// message hook share).
pub fn start_countdown<W: WaterfallGrillServices>(world: &mut W) {
    world.start_timer(TIMER, OPEN_SECONDS, TIMER_DISPLAY);
    world.set_timer_expiry(TIMER, Some((WATERFALL_GRILL, 0)));
}

/// The timer's expiry (`chwaterfallgrill_entrypoint_0`): in the mine the grill is told to close;
/// elsewhere the flag it follows is cleared.
#[doc(alias = "chwaterfallgrill_entrypoint_0")]
pub fn waterfall_timer_expired<W: WaterfallGrillWorld>(world: &mut W) {
    if world.current_map() == MINE {
        world.send_to_actor_id(WATERFALL_GRILL_ID, door::messages::CLOSE, 0);
    } else {
        // Both of the bundle's halves have the method; the progress subsystem's is the kind's.
        ProgressWorld::clear_progress_flag(world, GRILL_OPEN);
    }
}

/// The switch's first update (`func_80800054_chwaterfallgrillswitch`): binds the flag number 0 and
/// its pressers.
#[doc(alias = "func_80800054_chwaterfallgrillswitch")]
pub fn waterfall_switch_first_update<W: SwitchWorld>(world: &mut W, actor: ActorIndex) {
    bind_linked::<W, Switch>(world, actor, &SWITCH_LINK);
}

/// The switch's message hook (`func_80800000_chwaterfallgrillswitch`): the press opens the grill;
/// the reply is the library's.
#[doc(alias = "func_80800000_chwaterfallgrillswitch")]
pub fn waterfall_switch_on_message<W: SwitchWorld>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    argument: i32,
) -> i32 {
    on_message_linked::<W, Switch>(world, actor, message, argument, &SWITCH_LINK)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_grill_has_the_originals_options() {
        assert_eq!(GRILL_OPTIONS, DoorOptions(0x408A));
    }

    #[test]
    fn the_numbers_are_the_originals() {
        assert_eq!(WATERFALL_GRILL, TimerExpiry(9));
        assert_eq!(WATERFALL_GRILL_ID, ActorId(0x11B));
        assert_eq!(WATERFALL_SWITCH, ActorId(0x11C));
        assert_eq!((GRILL_OPEN, REACHED), (GameFlag(0x9F2), GameFlag(0x503)));
        assert_eq!(door::messages::OPEN, switch_messages::SWITCH_PRESSED);
        assert_eq!(OPENING_EVENT.mark, f32::from_bits(0x3F73_3300));
        assert_eq!(CLOSING_EVENT.shown, GameFlag(0x502));
        assert_eq!((DOOR_OPENED, DOOR_CLOSED), (Message(0x9D), Message(0x9E)));
    }
}
