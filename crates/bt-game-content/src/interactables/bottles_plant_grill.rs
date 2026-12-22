//! The grill over the plant in Bottles' garden (`overlays/ch/bottles/plantgrill.c`, overlay
//! `chbottlesplantgrill`): a sliding door with an event, deleted once the cutscene that opens it
//! is over and one of its two flags is set.
//!
//! | Original | Rust |
//! |---|---|
//! | `chbottlesplantgrill_entrypoint_0` | [`plant_grill_info`] |
//! | `func_8080000C_chbottlesplantgrill` | [`plant_grill_first_update`] |

use crate::interactables::door::{self, DoorOptions, DoorWorld};
use crate::interactables::kind_data;
use crate::kind::{ActorInfo, KindEntry};
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::kind::{ActorHook, ActorId, MessageHook};
use bt_game_core::actors::framework::markers::set_draw_layer;
use bt_game_core::subsystems::progress::GameFlag;
use bt_game_core::world::scene::DrawLayer;

/// The actor id of the grill.
pub const PLANT_GRILL: ActorId = ActorId(0x4EA);

/// The cutscene that opens the grill and its first event's shot and options.
const OPENING_CUTSCENE: u8 = 0x65;
const EVENT_SHOT: u8 = 3;
const EVENT_OPTIONS: u16 = 0x2900;
/// The two flags that say the grill is gone.
const GRILL_GONE: GameFlag = GameFlag(0x1A5);
const GRILL_GONE_TOO: GameFlag = GameFlag(0x3B);
/// The slide: the distance per scale, the seconds of the delay and of the move, the sound preset.
const SLIDE_DISTANCE: f32 = 250.0;
const OPEN_DELAY_SECONDS: f32 = 1.0;
const MOVE_SECONDS: f32 = 3.0;
const SOUND_PRESET: usize = 5;

/// The kind's entry for the registry.
pub fn plant_grill_entry<W: DoorWorld>() -> KindEntry<W> {
    KindEntry {
        data: kind_data(371, 0x8080_00F0),
        info: plant_grill_info::<W>,
    }
}

/// The descriptor with the kind's hooks (the overlay's getter).
#[doc(alias = "chbottlesplantgrill_entrypoint_0")]
pub fn plant_grill_info<W: DoorWorld>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(door::update::<W> as ActorHook<W>),
        first_update: Some(plant_grill_first_update::<W> as ActorHook<W>),
        on_message: Some(door::on_message::<W> as MessageHook<W>),
        ..ActorInfo::default()
    }
}

/// Built as a door that slides down, with the opening cutscene and its shot; drawn in layer 0;
/// when the cutscene does not run and one of the grill's flags is set the grill is deleted.
///
/// # Panics
///
/// As the door library's builder.
#[doc(alias = "func_8080000C_chbottlesplantgrill")]
pub fn plant_grill_first_update<W: DoorWorld>(world: &mut W, actor: ActorIndex) {
    let scale = world.actors().get(actor).scale;
    let start = door::make_sliding(
        world,
        actor,
        0.0,
        90.0,
        scale * SLIDE_DISTANCE,
        DoorOptions::NONE,
        None,
    );
    if start.exists() {
        door::set_open_delay(world, actor, OPEN_DELAY_SECONDS);
        door::set_move_time(world, actor, MOVE_SECONDS);
        door::use_sound_preset(world, actor, SOUND_PRESET);
        door::set_event_cutscene(world, actor, 0, OPENING_CUTSCENE);
        door::set_event(world, actor, 0, EVENT_SHOT, EVENT_OPTIONS);
    }
    set_draw_layer(world.framework_mut(), actor, DrawLayer(0));
    if !world.cutscene_runs(i32::from(OPENING_CUTSCENE))
        && (world.progress_flag(GRILL_GONE) || world.progress_flag(GRILL_GONE_TOO))
    {
        world.framework_mut().mark_for_deletion(actor);
    }
}
