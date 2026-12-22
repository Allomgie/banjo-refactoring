//! The three switches of the drawbridge and the laser grid (TU `ch/drawbridgeswites.c`, overlay
//! `chdrawbridgeswitches`, 11 functions): flag switches of the switch library that tell another
//! actor when they go down or come up. The decomp's comment guesses the objects: two switches
//! raise and lower the castle's drawbridge (actor 0x49F), a third deactivates the laser grid
//! (actor 0x395); the names are by role.
//!
//! | Original | Rust |
//! |---|---|
//! | `chdrawbridgeswitches_entrypoint_0` to `_2` | [`bridge_switch_a_info`], [`bridge_switch_b_info`], [`relay_switch_info`] |
//! | `func_80800000_chdrawbridgeswitches` | the first updates ([`first_update_a`], [`first_update_b`], [`first_update_relay`]) |
//! | `func_80800030_chdrawbridgeswitches` | the message hooks ([`on_message_a`], [`on_message_b`]) |
//! | `func_808000D0`, `func_80800128`, `func_80800180` | [`first_update_a`], [`first_update_b`], [`first_update_relay`] |
//! | `func_808000F4`, `func_8080014C`, `func_808001B0` | [`on_message_a`], [`on_message_b`], [`on_message_relay`] |
//!
//! # Equivalence decisions
//!
//! - **\[D\] The helpers are the library's linked-switch functions.** The first helper
//!   (`func_80800000`, bind the flag and the pressers; declared with other argument types than it
//!   is called with) and the second (`func_80800030`, send the bridge's message, then the
//!   library) are [`bind_linked`] and [`on_message_linked`] with the constants below; the hooks
//!   carry both aliases. The message hooks fall off their end: the reply is the library's (the
//!   last call's result register).
//! - **\[D\] The relay's second helper.** The relay sends its message only for the press and
//!   calls the library with `msg | msg`; it is a linked switch whose release tells nobody.
//! - **The standard slots.** The descriptors' other slots hold the framework's functions and the
//!   switch library's press table (`chswitch_entrypoint_2`, [`HandlersRef`] 8 in the registry);
//!   the kinds set only their own hooks, as the other switches do.
//!
//! [`HandlersRef`]: bt_game_core::actors::framework::markers::HandlersRef

use crate::interactables::cauldron_keep_entry_door::messages as bridge_messages;
use crate::interactables::kind_data;
use crate::interactables::switch::{
    self, LinkedSwitch, Switch, SwitchWorld, bind_linked, messages, on_message_linked,
};
use crate::kind::{ActorInfo, KindEntry};
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::kind::ActorId;
use bt_game_core::actors::framework::messages::Message;
use bt_game_core::actors::player::TransformationMask;
use bt_game_core::subsystems::progress::GameFlag;

/// The overlay `chdrawbridgeswitches`'s place in the overlay table.
const OVERLAY: u16 = 523;

/// The actor ids the kinds are registered under.
pub const BRIDGE_SWITCH_A: ActorId = ActorId(0x4A0);
pub const BRIDGE_SWITCH_B: ActorId = ActorId(0x4A1);
pub const RELAY_SWITCH: ActorId = ActorId(0x53D);

/// The actor the bridge switches tell (the drawbridge), and the one the relay tells.
const BRIDGE: ActorId = ActorId(0x49F);
const RELAYED: ActorId = ActorId(0x395);

/// What the first bridge switch binds and sends (`D_80800210_chdrawbridgeswitches`): its flag,
/// the transformations that press it, and the drawbridge's messages 0x69 (down) and 0x68 (up).
const BRIDGE_A: LinkedSwitch = LinkedSwitch {
    flag: GameFlag(0xA20),
    pressers: Some(TransformationMask(0x200)),
    deactivates_when_pressed: false,
    target: BRIDGE,
    on_pressed: bridge_messages::SWITCH_1_PRESSED,
    on_released: Some(bridge_messages::SWITCH_1_RELEASED),
    shot: None,
    library_on_press: true,
};

/// The second bridge switch (`D_80800258_chdrawbridgeswitches`): the messages 0x6B and 0x6A.
const BRIDGE_B: LinkedSwitch = LinkedSwitch {
    flag: GameFlag(0xA21),
    pressers: Some(TransformationMask(0x400)),
    deactivates_when_pressed: false,
    target: BRIDGE,
    on_pressed: bridge_messages::SWITCH_2_PRESSED,
    on_released: Some(bridge_messages::SWITCH_2_RELEASED),
    shot: None,
    library_on_press: true,
};

/// The relay switch (`D_808002A0_chdrawbridgeswitches`): flag 0x58E, deactivating once pressed;
/// the press goes on as it is (message 7) to the actor 0x395.
const RELAY: LinkedSwitch = LinkedSwitch {
    flag: GameFlag(0x58E),
    pressers: Some(TransformationMask(1)),
    deactivates_when_pressed: true,
    target: RELAYED,
    on_pressed: messages::SWITCH_PRESSED,
    on_released: None,
    shot: None,
    library_on_press: true,
};

/// The kinds of the module with the actor id each is registered under.
pub fn drawbridge_switches_kinds<W: SwitchWorld>() -> Vec<(ActorId, KindEntry<W>)> {
    vec![
        (
            BRIDGE_SWITCH_A,
            KindEntry {
                data: kind_data(OVERLAY, 0x8080_0210),
                info: bridge_switch_a_info::<W>,
            },
        ),
        (
            BRIDGE_SWITCH_B,
            KindEntry {
                data: kind_data(OVERLAY, 0x8080_0258),
                info: bridge_switch_b_info::<W>,
            },
        ),
        (
            RELAY_SWITCH,
            KindEntry {
                data: kind_data(OVERLAY, 0x8080_02A0),
                info: relay_switch_info::<W>,
            },
        ),
    ]
}

/// The descriptor of the first bridge switch (`chdrawbridgeswitches_entrypoint_0`).
#[doc(alias = "chdrawbridgeswitches_entrypoint_0")]
pub fn bridge_switch_a_info<W: SwitchWorld>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(switch::update::<W, Switch>),
        first_update: Some(first_update_a::<W>),
        on_message: Some(on_message_a::<W>),
        ..ActorInfo::default()
    }
}

/// The descriptor of the second bridge switch (`chdrawbridgeswitches_entrypoint_1`).
#[doc(alias = "chdrawbridgeswitches_entrypoint_1")]
pub fn bridge_switch_b_info<W: SwitchWorld>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(switch::update::<W, Switch>),
        first_update: Some(first_update_b::<W>),
        on_message: Some(on_message_b::<W>),
        ..ActorInfo::default()
    }
}

/// The descriptor of the relay switch (`chdrawbridgeswitches_entrypoint_2`).
#[doc(alias = "chdrawbridgeswitches_entrypoint_2")]
pub fn relay_switch_info<W: SwitchWorld>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(switch::update::<W, Switch>),
        first_update: Some(first_update_relay::<W>),
        on_message: Some(on_message_relay::<W>),
        ..ActorInfo::default()
    }
}

/// The first bridge switch's first update (`func_808000D0_chdrawbridgeswitches`): binds its flag
/// and its pressers.
#[doc(alias = "func_808000D0_chdrawbridgeswitches")]
#[doc(alias = "func_80800000_chdrawbridgeswitches")]
pub fn first_update_a<W: SwitchWorld>(world: &mut W, actor: ActorIndex) {
    bind_linked::<W, Switch>(world, actor, &BRIDGE_A);
}

/// The first bridge switch's message hook (`func_808000F4_chdrawbridgeswitches`): the drawbridge
/// is told when the switch goes down or up; the reply is the library's.
#[doc(alias = "func_808000F4_chdrawbridgeswitches")]
#[doc(alias = "func_80800030_chdrawbridgeswitches")]
pub fn on_message_a<W: SwitchWorld>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    argument: i32,
) -> i32 {
    on_message_linked::<W, Switch>(world, actor, message, argument, &BRIDGE_A)
}

/// The second bridge switch's first update (`func_80800128_chdrawbridgeswitches`).
#[doc(alias = "func_80800128_chdrawbridgeswitches")]
#[doc(alias = "func_80800000_chdrawbridgeswitches")]
pub fn first_update_b<W: SwitchWorld>(world: &mut W, actor: ActorIndex) {
    bind_linked::<W, Switch>(world, actor, &BRIDGE_B);
}

/// The second bridge switch's message hook (`func_8080014C_chdrawbridgeswitches`).
#[doc(alias = "func_8080014C_chdrawbridgeswitches")]
#[doc(alias = "func_80800030_chdrawbridgeswitches")]
pub fn on_message_b<W: SwitchWorld>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    argument: i32,
) -> i32 {
    on_message_linked::<W, Switch>(world, actor, message, argument, &BRIDGE_B)
}

/// The relay switch's first update (`func_80800180_chdrawbridgeswitches`): binds its flag and its
/// presser and makes it deactivate once pressed.
#[doc(alias = "func_80800180_chdrawbridgeswitches")]
#[doc(alias = "func_80800000_chdrawbridgeswitches")]
pub fn first_update_relay<W: SwitchWorld>(world: &mut W, actor: ActorIndex) {
    bind_linked::<W, Switch>(world, actor, &RELAY);
}

/// The relay switch's message hook (`func_808001B0_chdrawbridgeswitches`): the press goes on to
/// the actor 0x395; the reply is the library's.
#[doc(alias = "func_808001B0_chdrawbridgeswitches")]
pub fn on_message_relay<W: SwitchWorld>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    argument: i32,
) -> i32 {
    on_message_linked::<W, Switch>(world, actor, message, argument, &RELAY)
}
