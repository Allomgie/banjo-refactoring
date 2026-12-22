//! The door to Old King Coal's arena in Grunty Industries' boiler (`overlays/ch/boiler/bossdoor.c`, overlay
//! `chboilerbossdoor`): a sliding door that is shut for the fight and open when the boss has been beaten.
//!
//! | Original | Rust |
//! |---|---|
//! | `chboilerbossdoor_entrypoint_0` | [`old_king_coal_door_info`] |
//! | `func_8080000C_chboilerbossdoor` | [`old_king_coal_door_first_update`] |

use crate::interactables::door::{self, DoorOptions, DoorWorld};
use crate::interactables::kind_data;
use crate::kind::{ActorInfo, KindEntry};
use bt_game_core::actors::framework::animation::playback::start_animation;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::kind::{ActorHook, ActorId, MessageHook};
use bt_game_core::actors::framework::messages::send_message;
use bt_game_core::subsystems::progress::GameFlag;

/// The actor id of the door.
pub const OLD_KING_COAL_DOOR: ActorId = ActorId(0x46D);

/// The flag that says the fight is to be retried: the door is shut from the start.
const RETRY: GameFlag = GameFlag(0x179);

/// The door slides 400 units down; it is solid and closes again.
const SLIDE_PITCH: f32 = 90.0;
const SLIDE_DISTANCE: f32 = 400.0;
/// The factor the door's scale is made larger by.
const SCALE_FACTOR: f32 = 1.1;
/// The seconds the door takes to move and the sound preset it uses.
const MOVE_SECONDS: f32 = 4.0;
const SOUND_PRESET: usize = 12;

/// The kind's entry for the registry.
pub fn old_king_coal_door_entry<W: DoorWorld>() -> KindEntry<W> {
    KindEntry {
        data: kind_data(360, 0x8080_00F0),
        info: old_king_coal_door_info::<W>,
    }
}

/// The descriptor with the kind's hooks (the overlay's getter).
#[doc(alias = "chboilerbossdoor_entrypoint_0")]
pub fn old_king_coal_door_info<W: DoorWorld>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(door::update::<W> as ActorHook<W>),
        first_update: Some(old_king_coal_door_first_update::<W> as ActorHook<W>),
        on_message: Some(door::on_message::<W> as MessageHook<W>),
        ..ActorInfo::default()
    }
}

/// The door is shut at once when the fight is to be retried or the ending runs; it is made larger
/// and built as a solid sliding door that closes. A door that is not shut at once (the kind starts
/// open) is told to close.
///
/// # Panics
///
/// As the door library's builder.
#[doc(alias = "func_8080000C_chboilerbossdoor")]
pub fn old_king_coal_door_first_update<W: DoorWorld>(world: &mut W, actor: ActorIndex) {
    let shut_at_once = world.progress_flag(RETRY) || world.ending_cutscene_runs();
    if shut_at_once {
        start_animation(world, actor, door::CLOSED);
    }
    let scale = world.actors().get(actor).scale;
    world
        .actors_mut()
        .get_mut(actor)
        .set_scale(scale * SCALE_FACTOR);
    let start = door::make_sliding(
        world,
        actor,
        0.0,
        SLIDE_PITCH,
        SLIDE_DISTANCE,
        DoorOptions::SOLID_PROP.with(DoorOptions::CLOSES),
        None,
    );
    if start.exists() {
        door::set_move_time(world, actor, MOVE_SECONDS);
        door::use_sound_preset(world, actor, SOUND_PRESET);
    }
    if !shut_at_once {
        send_message(world, actor, door::messages::CLOSE, 0);
    }
}
