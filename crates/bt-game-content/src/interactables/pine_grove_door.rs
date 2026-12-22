//! The Pine Grove door and its grill on the plateau of Isle o' Hags (TU `ch/platuegrill.c`,
//! overlay `chplatuegrill`, 6 functions): a door that is deleted once it is open, and the grill in
//! front of it that breaks when it is hit and tells the door to open.
//!
//! - The **door** (0x518) is a sliding door of the door library that rises with the flag 0x3EA and
//!   goes away once it is open. Its first update is the module's only function for it; the
//!   library's update and message hook are in the descriptor.
//! - The **grill** (0x519) is whole until it is hit (state 1), then plays its breaking animation
//!   with a jingle (state 3), and when that has stopped it sends the door the message that opens it
//!   and is gone (state 2). When the flag is already set it starts gone.
//!
//! | Original | Rust |
//! |---|---|
//! | `chplatuegrill_entrypoint_0` | [`pine_grove_door_info`] |
//! | `func_80800000_chplatuegrill` | [`pine_grove_door_first_update`] |
//! | `chplatuegrill_entrypoint_1` | [`pine_grove_grill_info`] |
//! | `func_808000A0_chplatuegrill` | [`pine_grove_grill_first_update`] |
//! | `func_808000DC_chplatuegrill` | [`pine_grove_grill_update`] |
//! | `func_80800148_chplatuegrill` | [`pine_grove_grill_on_message`] |
//!
//! # Equivalence decisions
//!
//! - **The door's setters run whatever the builder answers.** The original calls them after the
//!   builder without testing its result; a door marked for deletion has its block, so they store
//!   as always.
//! - **Every shot is answered 1**, also one that does not break the grill (it is not whole).
//! - **The standard slots.** The descriptors' other slots hold the framework's functions; the
//!   kinds set only their own hooks, as the other kinds of the content do.

use crate::interactables::door::run::kind_state;
use crate::interactables::door::{self, DoorOptions, DoorWorld};
use crate::interactables::kind_data;
use crate::interactables::switch::SwitchWorld;
use crate::kind::{ActorInfo, KindEntry};
use bt_game_core::actors::framework::ActorIndex;
use bt_game_core::actors::framework::animation::playback::{AnimationIndex, play_animation};
use bt_game_core::actors::framework::kind::{ActorHook, ActorId, MessageHook};
use bt_game_core::actors::framework::messages::Message;
use bt_game_core::subsystems::progress::GameFlag;

/// The overlay `chplatuegrill`'s place in the overlay table.
const OVERLAY: u16 = 623;

/// The actor ids of the door and of its grill.
pub const PINE_GROVE_DOOR: ActorId = ActorId(0x518);
pub const PINE_GROVE_GRILL: ActorId = ActorId(0x519);

/// The flag that says the door is open (`PHYSICAL_IOH_PINE_GROVE_DOOR_OPEN`).
const DOOR_OPEN: GameFlag = GameFlag(0x3EA);

/// How far the door slides, as a multiple of its model's height.
const SLIDE_PER_HEIGHT: f32 = 1.1;

/// The door's pitch: straight up.
const SLIDE_PITCH: f32 = 90.0;

/// The seconds the door's motion takes and the delay before it starts.
const MOVE_SECONDS: f32 = 2.0;
const OPEN_DELAY_SECONDS: f32 = 4.0;

/// The door's sound preset, and its camera shot and shot options.
const SOUND_PRESET: usize = 2;
const OPENING_SHOT: u8 = 0x10;
const OPENING_SHOT_OPTIONS: u16 = 0x10;

/// The grill's states (its animations): whole, gone, breaking.
const GRILL_WHOLE: AnimationIndex = AnimationIndex(1);
const GRILL_GONE: AnimationIndex = AnimationIndex(2);
const GRILL_BREAKING: AnimationIndex = AnimationIndex(3);

/// The music jingle that plays when the grill breaks.
const BREAKING_JINGLE: i32 = 0xE;

/// What the door asks of the game outside the door library's calls: one method per callee the
/// harness cannot run for real (the model's measuring, as the other kinds' services have it).
pub trait PineGroveDoorServices: DoorWorld + SwitchWorld {
    /// `func_80103EF4`: the height of the actor's model, scaled (`metrics::scaled_model_height`;
    /// bound `ActorWorld + ModelWorld`).
    fn scaled_model_height(&mut self, actor: ActorIndex) -> f32;
}

/// The kinds of the module with the actor id each is registered under.
pub fn pine_grove_door_kinds<W: PineGroveDoorServices>() -> Vec<(ActorId, KindEntry<W>)> {
    vec![
        (
            PINE_GROVE_DOOR,
            KindEntry {
                data: kind_data(OVERLAY, 0x8080_01D0),
                info: pine_grove_door_info::<W>,
            },
        ),
        (
            PINE_GROVE_GRILL,
            KindEntry {
                data: kind_data(OVERLAY, 0x8080_0238),
                info: pine_grove_grill_info::<W>,
            },
        ),
    ]
}

/// The descriptor of the door (`chplatuegrill_entrypoint_0`): the library's update and message
/// hook around the door's own first update.
#[doc(alias = "chplatuegrill_entrypoint_0")]
pub fn pine_grove_door_info<W: PineGroveDoorServices>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(door::update::<W> as ActorHook<W>),
        first_update: Some(pine_grove_door_first_update::<W> as ActorHook<W>),
        on_message: Some(door::on_message::<W> as MessageHook<W>),
        ..ActorInfo::default()
    }
}

/// The descriptor of the grill (`chplatuegrill_entrypoint_1`).
#[doc(alias = "chplatuegrill_entrypoint_1")]
pub fn pine_grove_grill_info<W: PineGroveDoorServices>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(pine_grove_grill_update::<W> as ActorHook<W>),
        first_update: Some(pine_grove_grill_first_update::<W> as ActorHook<W>),
        on_message: Some(pine_grove_grill_on_message::<W> as MessageHook<W>),
        ..ActorInfo::default()
    }
}

/// The door's first update (`func_80800000_chplatuegrill`): builds it as a sliding door that
/// rises by a little more than its height, goes away once open, and takes its time, delay, sounds
/// and shot.
#[doc(alias = "func_80800000_chplatuegrill")]
pub fn pine_grove_door_first_update<W: PineGroveDoorServices>(world: &mut W, actor: ActorIndex) {
    let yaw = world.actors().get(actor).rotation.y;
    let height = world.scaled_model_height(actor);
    door::make_sliding(
        world,
        actor,
        yaw,
        SLIDE_PITCH,
        height * SLIDE_PER_HEIGHT,
        DoorOptions::DELETE_WHEN_OPEN,
        Some(DOOR_OPEN),
    );
    door::set_move_time(world, actor, MOVE_SECONDS);
    door::set_open_delay(world, actor, OPEN_DELAY_SECONDS);
    door::use_sound_preset(world, actor, SOUND_PRESET);
    door::set_event(world, actor, 0, OPENING_SHOT, OPENING_SHOT_OPTIONS);
}

/// The grill's first update (`func_808000A0_chplatuegrill`): when the door is already open the
/// grill starts in its gone animation with its timer cleared.
#[doc(alias = "func_808000A0_chplatuegrill")]
pub fn pine_grove_grill_first_update<W: DoorWorld>(world: &mut W, actor: ActorIndex) {
    if world.progress_flag(DOOR_OPEN) {
        world.actors_mut().get_mut(actor).timer = 0.0;
        play_animation(world, actor, GRILL_GONE);
    }
}

/// The grill's update (`func_808000DC_chplatuegrill`): a grill that is gone switches itself off;
/// one that is breaking waits for its animation to stop, then it is gone and tells the door to
/// open.
#[doc(alias = "func_808000DC_chplatuegrill")]
pub fn pine_grove_grill_update<W: PineGroveDoorServices>(world: &mut W, actor: ActorIndex) {
    let state = kind_state(world, actor);
    if state == GRILL_GONE {
        world.actors_mut().get_mut(actor).set_active(false);
    } else if state == GRILL_BREAKING && world.is_stopped(actor) {
        play_animation(world, actor, GRILL_GONE);
        world.send_to_actor_id(PINE_GROVE_DOOR, door::messages::OPEN, 0);
    }
}

/// The grill's message hook (`func_80800148_chplatuegrill`): a shot at a whole grill switches it
/// on, plays its breaking animation and starts the jingle; every shot is answered 1, every other
/// message 0.
#[doc(alias = "func_80800148_chplatuegrill")]
pub fn pine_grove_grill_on_message<W: DoorWorld>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    _argument: i32,
) -> i32 {
    if message != Message::SHOT {
        return 0;
    }
    if kind_state(world, actor) == GRILL_WHOLE {
        world.actors_mut().get_mut(actor).set_active(true);
        play_animation(world, actor, GRILL_BREAKING);
        world.start_track(BREAKING_JINGLE);
    }
    1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_ids_and_numbers_are_the_originals() {
        assert_eq!(PINE_GROVE_DOOR, ActorId(0x518));
        assert_eq!(PINE_GROVE_GRILL, ActorId(0x519));
        assert_eq!(DOOR_OPEN, GameFlag(0x3EA));
        assert_eq!(door::messages::OPEN, Message(7));
        assert_eq!((GRILL_WHOLE.0, GRILL_GONE.0, GRILL_BREAKING.0), (1, 2, 3));
    }
}
