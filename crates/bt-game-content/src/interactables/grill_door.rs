//! The grill door of Glitter Gulch Mine and its two switches (TUs `ch/mine/grilldoor.c`, overlay
//! `chminegrilldoor`, 4 functions, and `ch/mine/grill2switches.c`, overlay `chminegrill2switches`,
//! 8 functions): a grill that slides up when both of two floor switches are down.
//!
//! - The **grill door** (0x4C2) is a sliding door of the door library, a quarter turn from its
//!   yaw 0, that follows the flag 0x43B. It keeps which of its two switches are down in two bits of
//!   its ids word ([`SwitchPair`]); when both are, it sets the flag and shows itself to the player
//!   with a camera shot.
//! - The **switches** (0x49D, 0x49E) are [`LinkedSwitch`] members that tell the door when they go
//!   down.
//!
//! The door's message hook and the first update of the drawbridge in Cauldron Keep share the
//! pair: both keep it the same way ([`SwitchPair::after`]), which is why the type lives here.
//!
//! | Original | Rust |
//! |---|---|
//! | `chminegrilldoor_entrypoint_0` | [`grill_door_info`] |
//! | `func_80800000_chminegrilldoor`, `func_80800068_chminegrilldoor`, `func_80800144_chminegrilldoor` | [`grill_door_first_update`], [`grill_door_on_message`], [`grill_door_update`] |
//! | `chminegrill2switches_entrypoint_0`, `_1` | [`door_switch_a_info`], [`door_switch_b_info`] |
//! | `func_80800000_chminegrill2switches` (bind) | [`bind_linked`] in the two first updates |
//! | `func_80800030_chminegrill2switches` (tell the door) | [`on_message_linked`] in the two message hooks |
//! | `func_80800094`, `func_808000B8`, `func_808000EC`, `func_80800110` | the first updates and message hooks of the two switches |
//!
//! # Equivalence decisions
//!
//! - **\[D\] The pair is the whole nine-bit field.** The original compares the ids word's low nine
//!   bits with 3 in the update and stores the new pair masked; [`SwitchPair`] keeps the field's
//!   value, so that a value with a higher bit set is not [`SwitchPair::BOTH`] until the next store
//!   has cleared it.
//! - **\[D\] The helpers of the switches** (the first binds the flag and the pressers, the second
//!   tells the door when the switch goes down; the callers pass a fifth argument, the released
//!   message, that the function does not take, so it is never sent) are the library's linked
//!   switch with the constants below; the hooks carry both aliases.
//! - **The standard slots.** The descriptors' other slots hold the framework's functions; the
//!   kinds set only their own hooks, as the other kinds of the content do.

use crate::interactables::door::{self, DoorOptions, DoorWorld};
use crate::interactables::kind_data;
use crate::interactables::switch::{
    self, LinkedSwitch, Switch, SwitchWorld, bind_linked, on_message_linked,
};
use crate::kind::{ActorInfo, KindEntry};
use bt_game_core::actors::framework::kind::{ActorHook, ActorId, MessageHook};
use bt_game_core::actors::framework::messages::Message;
use bt_game_core::actors::framework::{ActorIndex, ActorWorld};
use bt_game_core::actors::player::TransformationMask;
use bt_game_core::subsystems::camera::pod::PodFlags;
use bt_game_core::subsystems::progress::GameFlag;

/// The overlays' places in the overlay table: `chminegrilldoor` and `chminegrill2switches`.
const DOOR_OVERLAY: u16 = 532;
const SWITCHES_OVERLAY: u16 = 522;

/// The actor ids of the door and of its two switches.
pub const GRILL_DOOR: ActorId = ActorId(0x4C2);
pub const DOOR_SWITCH_A: ActorId = ActorId(0x49D);
pub const DOOR_SWITCH_B: ActorId = ActorId(0x49E);

/// The flag that says the grill is open (`PHYSICAL_GGM_GRILL_DOOR_OPEN`): the door follows it and
/// sets it when both switches are down.
const GRILL_OPEN: GameFlag = GameFlag(0x43B);

/// How far the open grill stands from the closed one, in units of its scale.
const SLIDE_PER_SCALE: f32 = 220.0;

/// The pitch of the slide: straight up.
const SLIDE_PITCH: f32 = 90.0;

/// The sound preset of the door.
const SOUND_PRESET: usize = 2;

/// The camera node of the shot that shows the grill opening, and the flags of the pod.
const OPEN_SHOT_NODE: i32 = 8;
const OPEN_SHOT_FLAGS: PodFlags = PodFlags(0x10);

/// The door's messages from its two switches: each switch's bit is cleared by its released
/// message and set by its pressed message (the original's 0x79 to 0x7C).
pub mod messages {
    use bt_game_core::actors::framework::Message;

    /// The first switch came up.
    pub const SWITCH_1_RELEASED: Message = Message(0x79);
    /// The first switch went down.
    pub const SWITCH_1_PRESSED: Message = Message(0x7A);
    /// The second switch came up.
    pub const SWITCH_2_RELEASED: Message = Message(0x7B);
    /// The second switch went down.
    pub const SWITCH_2_PRESSED: Message = Message(0x7C);
}

/// Which of two switches are down: the low nine bits of the actor's ids word, of which the pair
/// uses two (bit 0 is the first switch, bit 1 the second).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SwitchPair(pub u16);

impl SwitchPair {
    /// Neither switch is down.
    pub const NEITHER: SwitchPair = SwitchPair(0);

    /// Both switches are down; the whole field has to equal it.
    pub const BOTH: SwitchPair = SwitchPair(3);

    /// The pair after a message that is `offset` past the first one's number (0 to 3): the offset's
    /// second bit chooses the switch, its first bit says whether that switch's bit is set or
    /// cleared; the other switch's bit stays, and every other bit of the field is cleared.
    pub fn after(self, offset: i32) -> SwitchPair {
        let mask: u16 = if offset & 2 != 0 { 2 } else { 1 };
        let kept = self.0 & (3 - mask);
        SwitchPair(kept + u16::from(offset & 1 != 0) * mask)
    }
}

/// The pair an actor holds (`unk6C_0`).
pub fn switch_pair<W: ActorWorld>(world: &W, actor: ActorIndex) -> SwitchPair {
    SwitchPair(world.actors().get(actor).ids.kind_value() as u16)
}

/// Stores the pair into the ids word's low nine bits.
pub fn set_switch_pair<W: ActorWorld>(world: &mut W, actor: ActorIndex, pair: SwitchPair) {
    world
        .actors_mut()
        .get_mut(actor)
        .ids
        .set_kind_value(u32::from(pair.0));
}

/// The kinds of the module with the actor id each is registered under.
pub fn grill_door_kinds<W: GrillDoorWorld>() -> Vec<(ActorId, KindEntry<W>)> {
    vec![
        (
            GRILL_DOOR,
            KindEntry {
                data: kind_data(DOOR_OVERLAY, 0x8080_0190),
                info: grill_door_info::<W>,
            },
        ),
        (
            DOOR_SWITCH_A,
            KindEntry {
                data: kind_data(SWITCHES_OVERLAY, 0x8080_0150),
                info: door_switch_a_info::<W>,
            },
        ),
        (
            DOOR_SWITCH_B,
            KindEntry {
                data: kind_data(SWITCHES_OVERLAY, 0x8080_0198),
                info: door_switch_b_info::<W>,
            },
        ),
    ]
}

/// What the module's kinds need of the world together: the door library for the door, the switch
/// library for its switches.
pub trait GrillDoorWorld: DoorWorld + SwitchWorld {}

impl<W: DoorWorld + SwitchWorld> GrillDoorWorld for W {}

/// What the first switch binds and sends: the flag 0xA26, the presser mask 0x200, and the first
/// switch's pressed message to the door. (The release tells nobody.)
const SWITCH_A: LinkedSwitch = LinkedSwitch {
    flag: GameFlag(0xA26),
    pressers: Some(TransformationMask(0x200)),
    deactivates_when_pressed: false,
    target: GRILL_DOOR,
    on_pressed: messages::SWITCH_1_PRESSED,
    on_released: None,
    shot: None,
    library_on_press: true,
};

/// The second switch: the flag 0xA28, the presser mask 0x400 and the second switch's message.
const SWITCH_B: LinkedSwitch = LinkedSwitch {
    flag: GameFlag(0xA28),
    pressers: Some(TransformationMask(0x400)),
    deactivates_when_pressed: false,
    target: GRILL_DOOR,
    on_pressed: messages::SWITCH_2_PRESSED,
    on_released: None,
    shot: None,
    library_on_press: true,
};

/// The descriptor of the grill door (`chminegrilldoor_entrypoint_0`).
#[doc(alias = "chminegrilldoor_entrypoint_0")]
pub fn grill_door_info<W: DoorWorld>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(grill_door_update::<W> as ActorHook<W>),
        first_update: Some(grill_door_first_update::<W> as ActorHook<W>),
        on_message: Some(grill_door_on_message::<W> as MessageHook<W>),
        ..ActorInfo::default()
    }
}

/// The descriptor of the first switch (`chminegrill2switches_entrypoint_0`).
#[doc(alias = "chminegrill2switches_entrypoint_0")]
pub fn door_switch_a_info<W: SwitchWorld>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(switch::update::<W, Switch> as ActorHook<W>),
        first_update: Some(door_switch_a_first_update::<W> as ActorHook<W>),
        on_message: Some(door_switch_a_on_message::<W> as MessageHook<W>),
        ..ActorInfo::default()
    }
}

/// The descriptor of the second switch (`chminegrill2switches_entrypoint_1`).
#[doc(alias = "chminegrill2switches_entrypoint_1")]
pub fn door_switch_b_info<W: SwitchWorld>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(switch::update::<W, Switch> as ActorHook<W>),
        first_update: Some(door_switch_b_first_update::<W> as ActorHook<W>),
        on_message: Some(door_switch_b_on_message::<W> as MessageHook<W>),
        ..ActorInfo::default()
    }
}

/// The door's first update (`func_80800000_chminegrilldoor`): clears the pair and builds the
/// grill as a sliding door that follows the flag; if it exists it takes its sounds.
#[doc(alias = "func_80800000_chminegrilldoor")]
pub fn grill_door_first_update<W: DoorWorld>(world: &mut W, actor: ActorIndex) {
    set_switch_pair(world, actor, SwitchPair::NEITHER);
    let scale = world.actors().get(actor).scale;
    if door::make_sliding(
        world,
        actor,
        0.0,
        SLIDE_PITCH,
        scale * SLIDE_PER_SCALE,
        DoorOptions::FOLLOWS_FLAG,
        Some(GRILL_OPEN),
    )
    .exists()
    {
        door::use_sound_preset(world, actor, SOUND_PRESET);
    }
}

/// The door's message hook (`func_80800068_chminegrilldoor`): while the grill is shut, one of the
/// four switch messages changes the pair, and when both switches are down the flag is set and
/// the camera shows the grill; the reply is 1. Every other message is the library's.
#[doc(alias = "func_80800068_chminegrilldoor")]
pub fn grill_door_on_message<W: DoorWorld>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    argument: i32,
) -> i32 {
    let offset = message.0 - messages::SWITCH_1_RELEASED.0;
    if !world.progress_flag(GRILL_OPEN) && (0..4).contains(&offset) {
        let pair = switch_pair(world, actor).after(offset);
        set_switch_pair(world, actor, pair);
        if switch_pair(world, actor) == SwitchPair::BOTH {
            world.set_progress_flag(GRILL_OPEN);
            let marker = world.actors().get(actor).marker;
            world.main_enter_pod_with_node_camera(marker, None, OPEN_SHOT_NODE, OPEN_SHOT_FLAGS);
        }
        return 1;
    }
    door::on_message(world, actor, message, argument)
}

/// The door's update (`func_80800144_chminegrilldoor`): the library's, once both switches are down
/// (the whole field is 3).
#[doc(alias = "func_80800144_chminegrilldoor")]
pub fn grill_door_update<W: DoorWorld>(world: &mut W, actor: ActorIndex) {
    if switch_pair(world, actor) == SwitchPair::BOTH {
        door::update(world, actor);
    }
}

/// The first switch's first update (`func_80800094_chminegrill2switches`): binds its flag and its
/// pressers.
#[doc(alias = "func_80800094_chminegrill2switches")]
#[doc(alias = "func_80800000_chminegrill2switches")]
pub fn door_switch_a_first_update<W: SwitchWorld>(world: &mut W, actor: ActorIndex) {
    bind_linked::<W, Switch>(world, actor, &SWITCH_A);
}

/// The first switch's message hook (`func_808000B8_chminegrill2switches`): the press tells the
/// door; the reply is the library's.
#[doc(alias = "func_808000B8_chminegrill2switches")]
#[doc(alias = "func_80800030_chminegrill2switches")]
pub fn door_switch_a_on_message<W: SwitchWorld>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    argument: i32,
) -> i32 {
    on_message_linked::<W, Switch>(world, actor, message, argument, &SWITCH_A)
}

/// The second switch's first update (`func_808000EC_chminegrill2switches`).
#[doc(alias = "func_808000EC_chminegrill2switches")]
#[doc(alias = "func_80800000_chminegrill2switches")]
pub fn door_switch_b_first_update<W: SwitchWorld>(world: &mut W, actor: ActorIndex) {
    bind_linked::<W, Switch>(world, actor, &SWITCH_B);
}

/// The second switch's message hook (`func_80800110_chminegrill2switches`).
#[doc(alias = "func_80800110_chminegrill2switches")]
#[doc(alias = "func_80800030_chminegrill2switches")]
pub fn door_switch_b_on_message<W: SwitchWorld>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    argument: i32,
) -> i32 {
    on_message_linked::<W, Switch>(world, actor, message, argument, &SWITCH_B)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_first_switch_sets_and_clears_its_bit() {
        assert_eq!(SwitchPair::NEITHER.after(1), SwitchPair(1));
        assert_eq!(SwitchPair(1).after(0), SwitchPair::NEITHER);
        assert_eq!(SwitchPair(3).after(0), SwitchPair(2));
        assert_eq!(SwitchPair(2).after(1), SwitchPair::BOTH);
    }

    #[test]
    fn the_second_switch_sets_and_clears_its_bit() {
        assert_eq!(SwitchPair::NEITHER.after(3), SwitchPair(2));
        assert_eq!(SwitchPair(2).after(2), SwitchPair::NEITHER);
        assert_eq!(SwitchPair(3).after(2), SwitchPair(1));
        assert_eq!(SwitchPair(1).after(3), SwitchPair::BOTH);
    }

    #[test]
    fn a_store_clears_the_bits_above_the_pair() {
        // The field holds nine bits; a message keeps only the other switch's bit.
        for field in 0..0x200u16 {
            for offset in 0..4 {
                let after = SwitchPair(field).after(offset);
                assert!(after.0 <= 3, "{field:#x} after {offset} is {:#x}", after.0);
            }
        }
        assert_eq!(SwitchPair(0x1FD).after(3), SwitchPair(3));
    }

    #[test]
    fn a_field_with_a_higher_bit_is_not_both() {
        assert_ne!(SwitchPair(0x103), SwitchPair::BOTH);
        assert_eq!(SwitchPair(0x103).after(1), SwitchPair(3));
    }

    #[test]
    fn the_switch_messages_have_the_originals_numbers() {
        assert_eq!(messages::SWITCH_1_RELEASED, Message(0x79));
        assert_eq!(messages::SWITCH_1_PRESSED, Message(0x7A));
        assert_eq!(messages::SWITCH_2_RELEASED, Message(0x7B));
        assert_eq!(messages::SWITCH_2_PRESSED, Message(0x7C));
        assert_eq!(
            crate::interactables::switch::messages::SWITCH_PRESSED,
            Message(0x07)
        );
    }
}
