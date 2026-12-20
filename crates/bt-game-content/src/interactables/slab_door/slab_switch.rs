//! The switch of the slab door of Hailfire Peaks (`overlays/ch/lava/slabswitch.c`): the library's
//! flag switch on the slab's flag `0x38F` that tells the slab door to open and starts the camera's
//! shot of node `0x16`.
//!
//! The switch is a [`LinkedSwitch`] member whose press arm replies 1 without the library; every
//! other message is the library's.

use bt_game_core::actors::framework::draw::DrawHook;
use bt_game_core::actors::framework::kind::{ActorHook, MessageHook, SpawnHook};
use bt_game_core::actors::framework::model_draw::DrawWorld;
use bt_game_core::actors::framework::model_draw::set_standard_draw;
use bt_game_core::actors::framework::spawn::construct_from_argument;
use bt_game_core::actors::framework::{
    ActorIndex, ActorInfo, KindDataRef, KindEntry, Message, OverlayRef,
};
use bt_game_core::subsystems::camera::pod::PodFlags;
use bt_game_core::subsystems::paths::follower::follow_path;
use bt_game_core::subsystems::paths::registry::PathsEnv;
use bt_game_core::world::manager::ManagerWorld;
use bt_game_core::world::scene::SceneWorld;

use super::SLAB_OPEN;
use crate::actor_ids::SLAB_DOOR;
use crate::interactables::switch::{
    self, LinkedSwitch, NodeShot, Switch, SwitchWorld, bind_linked, messages, on_message_linked,
};

/// What the slab switch's functions need of the game: the switch library's services and what the
/// standard hooks of its descriptor reach.
pub trait SlabSwitchWorld: SwitchWorld + DrawWorld + ManagerWorld + PathsEnv + SceneWorld {}

impl<W: SwitchWorld + DrawWorld + ManagerWorld + PathsEnv + SceneWorld> SlabSwitchWorld for W {}

/// The camera node of the shot that shows the slab opening.
const SLAB_SHOT_NODE: i32 = 0x16;

/// The flags of the shot.
const SLAB_SHOT_FLAGS: PodFlags = PodFlags(0x10);

/// What the switch binds and sends: the slab's flag, any presser, and the open message to the slab
/// door with the camera's shot after it.
const LINK: LinkedSwitch = LinkedSwitch {
    flag: SLAB_OPEN,
    pressers: None,
    deactivates_when_pressed: true,
    target: SLAB_DOOR,
    on_pressed: messages::SWITCH_PRESSED,
    on_released: None,
    shot: Some(NodeShot {
        node: SLAB_SHOT_NODE,
        flags: SLAB_SHOT_FLAGS,
    }),
    library_on_press: false,
};

/// Where the descriptor lies: the overlay `chlavaslabswitch` (number 479) and its offset in the
/// overlay's data (`D_808000A0_chlavaslabswitch`).
pub const KIND_DATA: KindDataRef = KindDataRef {
    overlay: OverlayRef(479),
    offset: 0xA0,
};

/// The kind's entry for the registry.
pub fn slab_switch_entry<W: SlabSwitchWorld>() -> KindEntry<W> {
    KindEntry {
        data: KIND_DATA,
        info: slab_switch_info::<W>,
    }
}

/// The descriptor with the kind's hooks (the overlay's getter).
#[doc(alias = "chlavaslabswitch_entrypoint_0")]
pub fn slab_switch_info<W: SlabSwitchWorld>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(switch::update::<W, Switch> as ActorHook<W>),
        alternative_update: Some(follow_path::<W> as ActorHook<W>),
        draw: Some(set_standard_draw::<W> as DrawHook<W>),
        first_update: Some(slab_switch_first_update::<W> as ActorHook<W>),
        spawn: Some(construct_from_argument::<W> as SpawnHook<W>),
        on_message: Some(slab_switch_on_message::<W> as MessageHook<W>),
        ..ActorInfo::default()
    }
}

/// The first update (`func_8080005C_chlavaslabswitch`): binds the slab's flag and makes the switch
/// deactivate once pressed.
#[doc(alias = "func_8080005C_chlavaslabswitch")]
pub fn slab_switch_first_update<W: SwitchWorld>(world: &mut W, actor: ActorIndex) {
    bind_linked::<W, Switch>(world, actor, &LINK);
}

/// The message hook (`func_80800000_chlavaslabswitch`): the press opens the slab door and starts
/// the camera's shot; the other messages are the library's.
#[doc(alias = "func_80800000_chlavaslabswitch")]
pub fn slab_switch_on_message<W: SwitchWorld>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    argument: i32,
) -> i32 {
    on_message_linked::<W, Switch>(world, actor, message, argument, &LINK)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The overlay number is no fact the oracle can see (the runner knows overlays by name): the
    /// overlay table of the ROM lists `chlavaslabswitch` as number 479, and the descriptor lies at
    /// `D_808000A0_chlavaslabswitch`.
    #[test]
    fn the_descriptor_lies_in_overlay_479_at_0xa0() {
        assert_eq!(KIND_DATA.overlay.0, 0x1DF);
        assert_eq!(KIND_DATA.offset, 0xA0);
    }
}
