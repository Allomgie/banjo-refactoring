//! [Klungo](super) walking off after his last fight (`overlays/ch/klungo/leave.c`): in the fight's
//! last cutscene he says his line and follows his path, watched by a pod camera. Outside the
//! cutscene the actor deletes itself.
//!
//! | Original | Rust |
//! |---|---|
//! | `chklungoleave_entrypoint_0` | [`entry`] |
//! | `func_8080000C_chklungoleave` | [`first_update`] |
//! | `func_80800038_chklungoleave` | [`update`] |
//! | `func_80800060_chklungoleave` | [`on_message`] |
//! | `func_808000F0_chklungoleave` | [`footsteps`] |
//!
//! - **The spawn hook** of the descriptor is the framework's own (`func_80107C2C`); the kind sets
//!   the others.
//! - **\[D\]** `func_8080000C` is declared to return an `int` but returns nothing, and hands the
//!   speed over as the bits of the float; the port returns nothing and passes the float.
//! - **\[D\]** `func_80800038` calls the path follower without the actor, which is still in its
//!   register.

use super::shared::KlungoPartsWorld;
use crate::actor_ids::KLUNGO_LEAVE;
use crate::interactables::kind_data;
use crate::kind::{ActorInfo, KindDataRef, KindEntry};
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::kind::{ActorHook, MessageHook};
use bt_game_core::actors::framework::messages::Message;
use bt_game_core::subsystems::camera::pod::PodFlags;

/// The descriptor of the leaving Klungo (`D_80800130_chklungoleave`).
pub const DESCRIPTOR: KindDataRef = kind_data(320, 0x8080_0130);

const WALK_SPEED: f32 = 300.0;
/// The cutscene after the last fight.
const CUTSCENE: i32 = 0x5B;
/// His line: the text, the dialog's options and its argument.
const LINE: (u32, u32, i16) = (0x162E, 0x44, 0xAB);
/// The camera of the walk: the node and the pod's flags.
const CAMERA_NODE: i32 = 6;
const CAMERA_FLAGS: PodFlags = PodFlags(0x2911);

/// The ROM content of the leaving Klungo.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LeaveData {
    /// `D_80800178_chklungoleave`: the times of the walk's footsteps.
    pub footstep_times: Vec<f32>,
}

/// The first update: his pace, and his feet on the floor.
#[doc(alias = "func_8080000C_chklungoleave")]
pub fn first_update<W: KlungoPartsWorld>(world: &mut W, actor: ActorIndex) {
    world.set_path_speed(actor, WALK_SPEED);
    world.set_snap_to_floor(actor);
}

/// A frame: a step along the path, and its sound.
#[doc(alias = "func_80800038_chklungoleave")]
pub fn update<W: KlungoPartsWorld>(world: &mut W, actor: ActorIndex) {
    world.follow_path(actor);
    footsteps(world, actor);
}

/// Answers the placing: in the cutscene he speaks and the camera watches him; otherwise he is
/// not here.
#[doc(alias = "func_80800060_chklungoleave")]
pub fn on_message<W: KlungoPartsWorld>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    _argument: i32,
) -> i32 {
    if message != Message::ACTIVATED {
        return 0;
    }
    if world.cutscene_runs(CUTSCENE) {
        let this = world.actors().get(actor);
        let (marker, position) = (this.marker, this.position);
        let (text, options, argument) = LINE;
        world.start_dialog(marker, text, options, &position, argument);
        world.main_enter_pod_with_node_camera(marker, None, CAMERA_NODE, CAMERA_FLAGS);
    } else {
        world.framework_mut().mark_for_deletion(actor);
    }
    1
}

/// The sounds of his feet.
#[doc(alias = "func_808000F0_chklungoleave")]
pub fn footsteps<W: KlungoPartsWorld>(world: &mut W, actor: ActorIndex) {
    let times = &world.content().bosses.klungo_parts.leave.footstep_times;
    let times = times.clone();
    world.play_footsteps(actor, &times);
}

/// The descriptor's hooks. The first update of a frame is empty (`func_80102EC0`): an actor on a
/// path runs the alternative one.
pub fn info<W: KlungoPartsWorld>() -> ActorInfo<W> {
    ActorInfo {
        actor_id: KLUNGO_LEAVE,
        alternative_update: Some(update::<W> as ActorHook<W>),
        draw: Some(W::set_standard_draw),
        first_update: Some(first_update::<W>),
        on_message: Some(on_message::<W> as MessageHook<W>),
        ..ActorInfo::default()
    }
}

/// The registry's entry of the leaving Klungo: the descriptor and the hooks.
#[doc(alias = "chklungoleave_entrypoint_0")]
pub fn entry<W: KlungoPartsWorld>() -> KindEntry<W> {
    KindEntry {
        data: DESCRIPTOR,
        info: info::<W>,
    }
}
