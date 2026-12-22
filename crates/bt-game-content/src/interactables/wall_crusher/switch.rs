//! The wall crusher's switch (TU `ch/factory/crusher.c`, overlay `chfactorycrusher`, 3 functions
//! with the descriptor getter): the library's switch on the flag 0x329 that stops the crushers.
//! Its press sounds the tannoy's chime and starts a dialog; it is answered without the library.
//!
//! | Original | Rust |
//! |---|---|
//! | `chfactorycrusher_entrypoint_1` | [`info`], [`entry`] |
//! | `func_80800984_chfactorycrusher` | [`first_update`] |
//! | `func_808009BC_chfactorycrusher` | [`on_message`] |
//!
//! # Equivalence decisions
//!
//! - **\[D\] The library's call.** The message hook is declared with two parameters and calls the
//!   library with the third register as it was received: the message's argument.
//! - **The standard slots.** The descriptor's other slots hold the framework's functions and the
//!   library's update; the kind sets only its own hooks.

use super::{OVERLAY, SWITCH_DESCRIPTOR};
use crate::interactables::kind_data;
use crate::interactables::switch::messages::SWITCH_PRESSED;
use crate::interactables::switch::{
    self, Switch, SwitchServices, SwitchWorld, bind_flag, deactivate_when_pressed, set_pressers,
};
use crate::kind::{ActorInfo, KindEntry};
use crate::world::environments::grunty_industries::tannoy::{TannoyWorld, announce};
use bt_core::math::vec3::Vec3;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::markers::MarkerId;
use bt_game_core::actors::framework::messages::Message;
use bt_game_core::actors::player::TransformationMask;
use bt_game_core::subsystems::progress::GameFlag;

/// The flag the switch sets: the crushers' (see [`super`]).
const STOPPED: GameFlag = GameFlag(0x329);
/// The only transformation that presses it: the mask's lowest bit.
const PRESSERS: TransformationMask = TransformationMask(1);

/// The dialog the press starts, its options and its argument.
const DIALOG: u32 = 0x1340;
const DIALOG_OPTIONS: u32 = 4;
const DIALOG_ARGUMENT: i16 = 0xA3;

/// What the switch asks of the game outside the content, one method per original callee that is
/// not reached directly (rule 19a: decided by the bound of the port item). The tannoy's chime is
/// the content's own function ([`announce`]) and is called directly.
pub trait WallCrusherSwitchServices: SwitchServices {
    /// `_subaddiedialog_entrypoint_11`: starts a dialog with the camera looking at a point; the
    /// dialog system's answer (`talk::start_dialog`; bound `DialogWorld`).
    fn start_dialog(
        &mut self,
        owner: Option<MarkerId>,
        dialog: u32,
        options: u32,
        camera_target: &Vec3,
        argument: i16,
    ) -> u32;
}

/// What the kind's functions need of the world: the services (the switch library's included).
pub trait WallCrusherSwitchWorld: WallCrusherSwitchServices + SwitchWorld + TannoyWorld {}

impl<W: WallCrusherSwitchServices + SwitchWorld + TannoyWorld> WallCrusherSwitchWorld for W {}

/// The switch's entry for the registry.
pub fn entry<W: WallCrusherSwitchWorld>() -> KindEntry<W> {
    KindEntry {
        data: kind_data(OVERLAY, SWITCH_DESCRIPTOR),
        info: info::<W>,
    }
}

/// The descriptor of the switch (`chfactorycrusher_entrypoint_1`).
#[doc(alias = "chfactorycrusher_entrypoint_1")]
pub fn info<W: WallCrusherSwitchWorld>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(switch::update::<W, Switch>),
        first_update: Some(first_update::<W>),
        on_message: Some(on_message::<W>),
        ..ActorInfo::default()
    }
}

/// The switch's first update (`func_80800984_chfactorycrusher`): binds the flag and the
/// pressers and makes the switch deactivate once pressed.
#[doc(alias = "func_80800984_chfactorycrusher")]
pub fn first_update<W: WallCrusherSwitchWorld>(world: &mut W, actor: ActorIndex) {
    bind_flag::<W, Switch>(world, actor, STOPPED);
    set_pressers::<W, Switch>(world, actor, PRESSERS);
    deactivate_when_pressed::<W, Switch>(world, actor);
}

/// The switch's message hook (`func_808009BC_chfactorycrusher`): the press sounds the tannoy and
/// starts the dialog and is answered 1; the other messages are the library's.
#[doc(alias = "func_808009BC_chfactorycrusher")]
pub fn on_message<W: WallCrusherSwitchWorld>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    argument: i32,
) -> i32 {
    if message != SWITCH_PRESSED {
        return switch::on_message::<W, Switch>(world, actor, message, argument);
    }
    announce(world);
    let (marker, position) = {
        let this = world.actors().get(actor);
        (this.marker, this.position)
    };
    world.start_dialog(marker, DIALOG, DIALOG_OPTIONS, &position, DIALOG_ARGUMENT);
    1
}
