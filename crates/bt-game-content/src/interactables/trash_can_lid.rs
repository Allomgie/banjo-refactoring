//! The trash can's lid in Cloud Cuckooland and its switch (TU `ch/fantasy/trashcanbits.c`,
//! overlay `chfantasytrashcanbits`, 6 functions): a lid that opens when its switch is pressed and
//! shuts again when the player is far away.
//!
//! - The **lid** (0x40C) is a sliding door of the door library, a quarter turn from its yaw, that
//!   keeps the flag number 0 and writes it. It starts open when the map was entered through the
//!   can's exit (entrance 0x11) and shut otherwise. An open lid is shut again at the first update
//!   unless the main player is one of the transformations of the mask 0x400.
//! - The **switch** (0x40B) binds the flag 0x9FF and the presser mask 0x400 and, when it goes
//!   down, tells the lid whatever message and argument it got itself.
//!
//! | Original | Rust |
//! |---|---|
//! | `chfantasytrashcanbits_entrypoint_0` | [`trash_can_lid_info`] |
//! | `func_80800000_chfantasytrashcanbits` | [`trash_can_lid_first_update`] |
//! | `func_808000EC_chfantasytrashcanbits` | [`trash_can_lid_update`] |
//! | `chfantasytrashcanbits_entrypoint_1` | [`trash_can_switch_info`] |
//! | `func_808001A8_chfantasytrashcanbits` | [`trash_can_switch_first_update`] |
//! | `func_808001D8_chfantasytrashcanbits` | [`trash_can_switch_on_message`] |
//!
//! # Equivalence decisions
//!
//! - **\[D\] The switch's send** is written with one argument: the message and the argument it
//!   passes are the hook's own, still in their registers. [`trash_can_switch_on_message`] sends
//!   the lid the message and the argument it got (the message is the press, 7).
//! - **The lid's flag is the flag number 0 and the door writes it** (the options do not include
//!   [`DoorOptions::KEEPS_FLAG`]).
//! - **The standard slots.** The descriptors' other slots hold the framework's functions; the
//!   kinds set only their own hooks, as the other kinds of the content do.

use crate::interactables::door::run::kind_state;
use crate::interactables::door::{self, CLOSED, DoorOptions, DoorWorld, OPEN};
use crate::interactables::kind_data;
use crate::interactables::switch::{
    self, Switch, SwitchWorld, bind_flag, messages as switch_messages, set_pressers,
};
use crate::kind::{ActorInfo, KindEntry};
use bt_core::math::vec3::distance_squared_xz;
use bt_game_core::actors::framework::ActorIndex;
use bt_game_core::actors::framework::animation::playback::start_animation;
use bt_game_core::actors::framework::kind::{ActorHook, ActorId, MessageHook};
use bt_game_core::actors::framework::kit::util::reset_activity_radius;
use bt_game_core::actors::framework::messages::{Message, send_message};
use bt_game_core::actors::player::{PlayerSlot, TransformationMask};
use bt_game_core::subsystems::progress::GameFlag;
use bt_game_core::world::manager::ManagerWorld;

/// The overlay `chfantasytrashcanbits`'s place in the overlay table.
const OVERLAY: u16 = 596;

/// The actor ids of the lid and of its switch.
pub const TRASH_CAN_LID: ActorId = ActorId(0x40C);
pub const TRASH_CAN_SWITCH: ActorId = ActorId(0x40B);

/// What the lid asks of the game outside the door library's bundle: one method per callee whose
/// port item is bound by more than the library's world (rule 19a).
pub trait TrashCanLidServices: DoorWorld + ManagerWorld {
    /// `func_800F54E4`: the main player (`PartyWorld::main_player`).
    fn main_player(&mut self) -> PlayerSlot;
}

/// What the module's kinds need of the world together.
pub trait TrashCanLidWorld: TrashCanLidServices + SwitchWorld {}

impl<W: TrashCanLidServices + SwitchWorld> TrashCanLidWorld for W {}

/// The entrance the map has when the player comes out of the can (the lid starts open).
const CAN_EXIT_ENTRANCE: i16 = 0x11;

/// How far the lid slides, in units of its scale; a quarter turn from the actor's yaw.
const SLIDE_PER_SCALE: f32 = 325.0;
const SLIDE_PITCH: f32 = 90.0;

/// The lid's options (its original's 0x80A): the prop is solid while it is shut, it stays active
/// when it rests and it closes again.
const LID_OPTIONS: DoorOptions = DoorOptions::SOLID_PROP
    .with(DoorOptions::STAYS_ACTIVE)
    .with(DoorOptions::CLOSES);

/// The lid's flag, number 0.
const LID_FLAG: GameFlag = GameFlag(0);

/// The sound preset, the seconds of a motion, and the camera shot and options of the opening.
const SOUND_PRESET: usize = 2;
const MOVE_SECONDS: f32 = 2.0;
const OPENING_SHOT: u8 = 7;
const OPENING_SHOT_OPTIONS: u16 = 0x10;

/// The transformations that press the switch; the main player in one of them leaves an open lid
/// open at the first update.
const PRESSERS: TransformationMask = TransformationMask(0x400);

/// How far the player has to be, squared, before an open lid shuts.
const CLOSING_DISTANCE_SQUARED: f32 = 4_000_000.0;

/// The flag the switch binds.
const SWITCH_FLAG: GameFlag = GameFlag(0x9FF);

/// The kinds of the module with the actor id each is registered under.
pub fn trash_can_lid_kinds<W: TrashCanLidWorld>() -> Vec<(ActorId, KindEntry<W>)> {
    vec![
        (
            TRASH_CAN_LID,
            KindEntry {
                data: kind_data(OVERLAY, 0x8080_0240),
                info: trash_can_lid_info::<W>,
            },
        ),
        (
            TRASH_CAN_SWITCH,
            KindEntry {
                data: kind_data(OVERLAY, 0x8080_0288),
                info: trash_can_switch_info::<W>,
            },
        ),
    ]
}

/// The descriptor of the lid (`chfantasytrashcanbits_entrypoint_0`): its own update and first
/// update, and the library's message hook.
#[doc(alias = "chfantasytrashcanbits_entrypoint_0")]
pub fn trash_can_lid_info<W: TrashCanLidServices>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(trash_can_lid_update::<W> as ActorHook<W>),
        first_update: Some(trash_can_lid_first_update::<W> as ActorHook<W>),
        on_message: Some(door::on_message::<W> as MessageHook<W>),
        ..ActorInfo::default()
    }
}

/// The descriptor of the switch (`chfantasytrashcanbits_entrypoint_1`).
#[doc(alias = "chfantasytrashcanbits_entrypoint_1")]
pub fn trash_can_switch_info<W: SwitchWorld>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(switch::update::<W, Switch> as ActorHook<W>),
        first_update: Some(trash_can_switch_first_update::<W> as ActorHook<W>),
        on_message: Some(trash_can_switch_on_message::<W> as MessageHook<W>),
        ..ActorInfo::default()
    }
}

/// The lid's first update (`func_80800000_chfantasytrashcanbits`): the lid starts open when the
/// map was entered through the can's exit, shut otherwise; it is built as a sliding door with its
/// sounds, time and shot; and an open lid is shut again at once unless the main player is one of
/// the transformations that press the switch.
#[doc(alias = "func_80800000_chfantasytrashcanbits")]
pub fn trash_can_lid_first_update<W: TrashCanLidServices>(world: &mut W, actor: ActorIndex) {
    let start = if world.map_entrance() == CAN_EXIT_ENTRANCE {
        OPEN
    } else {
        CLOSED
    };
    start_animation(world, actor, start);
    let this = world.actors().get(actor);
    let (yaw, scale) = (this.rotation.y, this.scale);
    door::make_sliding(
        world,
        actor,
        yaw,
        SLIDE_PITCH,
        scale * SLIDE_PER_SCALE,
        LID_OPTIONS,
        Some(LID_FLAG),
    );
    door::use_sound_preset(world, actor, SOUND_PRESET);
    door::set_move_time(world, actor, MOVE_SECONDS);
    door::set_event(world, actor, 0, OPENING_SHOT, OPENING_SHOT_OPTIONS);
    let main = world.main_player();
    if !world.has_transformation_in(main, PRESSERS) && kind_state(world, actor) == OPEN {
        send_message(world, actor, door::messages::CLOSE, 0);
    }
}

/// The lid's update (`func_808000EC_chfantasytrashcanbits`): an open lid has the whole map for
/// its activity radius and shuts when the main player is farther than 2000 units (in the ground
/// plane); a shut lid goes back to its kind's radius. Then the library's update runs.
#[doc(alias = "func_808000EC_chfantasytrashcanbits")]
pub fn trash_can_lid_update<W: TrashCanLidServices>(world: &mut W, actor: ActorIndex) {
    let state = kind_state(world, actor);
    if state == OPEN {
        let main = world.main_player();
        let player = world.player_position_of(main);
        reset_activity_radius(world, actor, true);
        let position = world.actors().get(actor).position;
        if distance_squared_xz(&position, &player) > CLOSING_DISTANCE_SQUARED {
            send_message(world, actor, door::messages::CLOSE, 0);
        }
    } else if state == CLOSED {
        reset_activity_radius(world, actor, false);
    }
    door::update(world, actor);
}

/// The switch's first update (`func_808001A8_chfantasytrashcanbits`): binds its flag and its
/// pressers.
#[doc(alias = "func_808001A8_chfantasytrashcanbits")]
pub fn trash_can_switch_first_update<W: SwitchWorld>(world: &mut W, actor: ActorIndex) {
    bind_flag::<W, Switch>(world, actor, SWITCH_FLAG);
    set_pressers::<W, Switch>(world, actor, PRESSERS);
}

/// The switch's message hook (`func_808001D8_chfantasytrashcanbits`): the press tells the lid, with
/// the message and the argument the hook got; the reply is the library's.
#[doc(alias = "func_808001D8_chfantasytrashcanbits")]
pub fn trash_can_switch_on_message<W: SwitchWorld>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    argument: i32,
) -> i32 {
    if message == switch_messages::SWITCH_PRESSED {
        world.send_to_actor_id(TRASH_CAN_LID, message, argument);
    }
    switch::on_message::<W, Switch>(world, actor, message, argument)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_lid_has_the_originals_options() {
        assert_eq!(LID_OPTIONS, DoorOptions(0x80A));
        assert!(!LID_OPTIONS.has(DoorOptions::KEEPS_FLAG));
    }

    #[test]
    fn the_numbers_are_the_originals() {
        assert_eq!(TRASH_CAN_LID, ActorId(0x40C));
        assert_eq!(TRASH_CAN_SWITCH, ActorId(0x40B));
        assert_eq!(SWITCH_FLAG, GameFlag(0x9FF));
        assert_eq!(PRESSERS, TransformationMask(0x400));
        assert_eq!(CLOSING_DISTANCE_SQUARED, 2000.0 * 2000.0);
        assert_eq!(switch_messages::SWITCH_PRESSED, door::messages::OPEN);
    }
}
