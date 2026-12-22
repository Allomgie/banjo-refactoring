//! The door of Madame Grunty's tent in Witchyworld (the tent door's two functions of
//! `overlays/ch/madamegrunty.c`, overlay `chmadamegrunty`): a sliding door that follows a flag.
//! Madame Grunty herself (`actors::npc::madame_grunty`) sends it its messages and reads its flag.
//!
//! | Original | Rust |
//! |---|---|
//! | `chmadamegrunty_entrypoint_1` | [`tent_door_info`] |
//! | `func_80800A30_chmadamegrunty` | [`tent_door_first_update`] |

use crate::interactables::door::{self, DoorOptions, DoorWorld};
use crate::interactables::kind_data;
use crate::kind::{ActorInfo, KindEntry};
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::kind::{ActorHook, ActorId, MessageHook};
use bt_game_core::subsystems::progress::GameFlag;

/// The actor id of the tent door.
pub const TENT_DOOR: ActorId = ActorId(0x3D4);

/// The flag of the door.
pub const TENT_OPEN: GameFlag = GameFlag(0xA02);
/// The slide's distance per scale and the seconds of the move and of the delay before it closes.
const SLIDE_DISTANCE: f32 = 200.0;
const MOVE_SECONDS: f32 = 1.0;
const CLOSE_DELAY_SECONDS: f32 = 1.0;

/// The kind's entry for the registry.
pub fn tent_door_entry<W: DoorWorld>() -> KindEntry<W> {
    KindEntry {
        data: kind_data(234, 0x8080_0B98),
        info: tent_door_info::<W>,
    }
}

/// The descriptor with the kind's hooks (the overlay's getter).
#[doc(alias = "chmadamegrunty_entrypoint_1")]
pub fn tent_door_info<W: DoorWorld>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(door::update::<W> as ActorHook<W>),
        first_update: Some(tent_door_first_update::<W> as ActorHook<W>),
        on_message: Some(door::on_message::<W> as MessageHook<W>),
        ..ActorInfo::default()
    }
}

/// Built as a door that slides down and closes, solid and hidden when open; its flag says the tent is closed.
///
/// # Panics
///
/// As the door library's builder.
#[doc(alias = "func_80800A30_chmadamegrunty")]
pub fn tent_door_first_update<W: DoorWorld>(world: &mut W, actor: ActorIndex) {
    let scale = world.actors().get(actor).scale;
    let options = DoorOptions::CLOSES
        .with(DoorOptions::FLAG_MEANS_CLOSED)
        .with(DoorOptions::SOLID_PROP)
        .with(DoorOptions::HIDDEN_WHEN_OPEN);
    let start = door::make_sliding(
        world,
        actor,
        0.0,
        90.0,
        SLIDE_DISTANCE * scale,
        options,
        Some(TENT_OPEN),
    );
    if start.exists() {
        door::set_move_time(world, actor, MOVE_SECONDS);
        door::set_close_delay(world, actor, CLOSE_DELAY_SECONDS);
    }
}
