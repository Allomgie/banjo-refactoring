//! Witchyworld's two gates (`overlays/ch/witchy/entrygates.c`, overlay `chwitchyentrygates`):
//! one descriptor serves both leaves, told apart by the actor's variant.
//!
//! | Original | Rust |
//! |---|---|
//! | `chwitchyentrygates_entrypoint_0` | [`ww_gate_info`] |
//! | `func_80800000_chwitchyentrygates` | [`ww_gate_first_update`] |
//! | `func_808000B8_chwitchyentrygates` | [`creaking_gate_update`] |
//! | `func_80800168_chwitchyentrygates` | [`ww_gate_on_message`] |

use super::{
    WW_GATES_PARAMS, WorldEntryServices, creaking_gate_update, gate_flag, is_first_leaf,
    leaf_on_message,
};
use crate::interactables::door::{self, DoorOptions};
use crate::kind::ActorInfo;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::kind::{ActorHook, MessageHook};
use bt_game_core::actors::framework::messages::Message;

/// How far each leaf swings: the first of the pair one way, the second the other.
const SWING: f32 = 75.0;
/// The models the leaves take when they are activated: the first leaf's and the second's.
const MODELS: [u16; 2] = [0x96C, 0x96D];

/// The gates' descriptor with the kind's hooks (the overlay's getter).
#[doc(alias = "chwitchyentrygates_entrypoint_0")]
pub fn ww_gate_info<W: WorldEntryServices>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(creaking_gate_update::<W> as ActorHook<W>),
        first_update: Some(ww_gate_first_update::<W> as ActorHook<W>),
        on_message: Some(ww_gate_on_message::<W> as MessageHook<W>),
        ..ActorInfo::default()
    }
}

/// The first update of a gate: built as a door that turns 75 degrees, the first leaf one way and
/// the second the other.
#[doc(alias = "func_80800000_chwitchyentrygates")]
pub fn ww_gate_first_update<W: WorldEntryServices>(world: &mut W, actor: ActorIndex) {
    let flag = gate_flag(world, actor, &WW_GATES_PARAMS);
    let angle = if is_first_leaf(world, actor) {
        SWING
    } else {
        -SWING
    };
    door::make_yaw(world, actor, angle, DoorOptions::NONE, flag);
    door::set_move_time(world, actor, 0.0);
}

/// A gate that is activated takes the model of its leaf; the library answers the message.
#[doc(alias = "func_80800168_chwitchyentrygates")]
pub fn ww_gate_on_message<W: WorldEntryServices>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    argument: i32,
) -> i32 {
    leaf_on_message(world, actor, message, argument, MODELS)
}
