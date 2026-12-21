//! The internal doors of Targitzan's temple (`overlays/ch/temple/internaldoor.c`, overlay
//! `chtempleinternaldoor`): one kind over a table of thirteen rows. A door slides up by its row's
//! distance and takes its row's model when it is activated; some start open.
//!
//! | Original | Rust |
//! |---|---|
//! | `chtempleinternaldoor_entrypoint_0` | [`internal_door_info`] |
//! | `func_8080000C_chtempleinternaldoor` | [`internal_door_first_update`] |
//! | `func_808000F8_chtempleinternaldoor` | [`internal_door_update`] |
//! | `func_80800138_chtempleinternaldoor` | [`internal_door_on_message`] |
//! | `func_80800178_chtempleinternaldoor` | [`internal_door_set_model`] |

use super::TempleDoorsServices;
use crate::interactables::door::run::kind_state;
use crate::interactables::door::{self, CLOSED, DoorKindsWorld, DoorOptions, OPEN};
use crate::interactables::kind_data;
use bt_game_core::actors::framework::animation::playback::start_animation;
use bt_game_core::actors::framework::draw::DrawHook;
use bt_game_core::actors::framework::kind::{ActorHook, ActorId, MessageHook, SpawnHook};
use bt_game_core::actors::framework::messages::Message;
use bt_game_core::actors::framework::model_draw::set_standard_draw;
use bt_game_core::actors::framework::spawn::construct_from_argument;
use bt_game_core::actors::framework::{ActorIndex, ActorInfo, KindEntry};
use bt_game_core::subsystems::paths::follower::follow_path;
use bt_game_core::world::manager::LevelId;

/// The actor id of the internal doors.
pub const INTERNAL_DOOR: ActorId = ActorId(0x2B6);

/// One row of the table of doors (`D_80800208_chtempleinternaldoor`, 8 bytes): the model the door
/// takes when it is activated and how far it slides.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct InternalDoorRow {
    /// +0. The model.
    pub model: u16,
    /// +4. The distance the door slides.
    pub distance: f32,
}

/// The placement value of the first row's door.
const FIRST_VARIANT: u32 = 0x32;

/// The rows (door variants less the first) of the doors that start open, unless the level is
/// [`SHUT_LEVEL`].
const OPEN_ROWS: [usize; 3] = [1, 10, 11];

/// The level in which the doors of [`OPEN_ROWS`] stay shut (`D_8012762C`).
const SHUT_LEVEL: LevelId = LevelId(0x1B);

/// The options of the doors that close again: the player passes, they close at once and push
/// out, they stay active.
const CLOSING: DoorOptions = DoorOptions::CLOSES
    .with(DoorOptions::STAYS_ACTIVE)
    .with(DoorOptions::PLAYER_PASSES)
    .with(DoorOptions::CLOSES_AT_ONCE)
    .with(DoorOptions::PUSHES_OUT);

/// The door's yaw offset and pitch of the slide (the original passes them as the first angles).
const SLIDE_YAW: f32 = 0.0;
const SLIDE_PITCH: f32 = 90.0;

/// The seconds a motion takes, and the delay before the door closes; also the delay the update
/// restores while the door is closed.
const MOVE_SECONDS: f32 = 2.0;
const CLOSE_DELAY_SECONDS: f32 = 5.0;

/// The sound preset of the doors.
const SOUND_PRESET: usize = 5;

/// The kind's entry for the registry.
pub fn internal_door_entry<W: TempleDoorsServices + DoorKindsWorld>() -> KindEntry<W> {
    KindEntry {
        data: kind_data(555, 0x8080_01C0),
        info: internal_door_info::<W>,
    }
}

/// The descriptor with the kind's hooks (the overlay's getter).
#[doc(alias = "chtempleinternaldoor_entrypoint_0")]
pub fn internal_door_info<W: TempleDoorsServices + DoorKindsWorld>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(internal_door_update::<W> as ActorHook<W>),
        alternative_update: Some(follow_path::<W> as ActorHook<W>),
        draw: Some(set_standard_draw::<W> as DrawHook<W>),
        first_update: Some(internal_door_first_update::<W> as ActorHook<W>),
        spawn: Some(construct_from_argument::<W> as SpawnHook<W>),
        on_message: Some(internal_door_on_message::<W> as MessageHook<W>),
        ..ActorInfo::default()
    }
}

/// The door's row: its placement value less the first door's.
///
/// # Panics
///
/// If the variant is not one of the table's rows (the original reads beside its table).
pub fn internal_door_row<W: TempleDoorsServices>(world: &W, actor: ActorIndex) -> InternalDoorRow {
    let variant = row_of(world, actor);
    world
        .content()
        .interactables
        .targitzan_temple
        .internal_doors[variant]
}

/// The row of the actor's variant.
fn row_of<W: TempleDoorsServices>(world: &W, actor: ActorIndex) -> usize {
    let placement = world.actors().get(actor).behaviour.placement_value();
    let row = placement
        .checked_sub(FIRST_VARIANT)
        .expect("an internal door's variant is not below the first door's");
    row as usize
}

/// Builds the door as a slider by its row's distance. The first door has no options, three start
/// open (unless the level shuts them) and the others close again; a door that exists moves in
/// two seconds, closes five seconds after it is open and takes its sounds.
#[doc(alias = "func_8080000C_chtempleinternaldoor")]
pub fn internal_door_first_update<W: TempleDoorsServices>(world: &mut W, actor: ActorIndex) {
    let row = row_of(world, actor);
    let options = match row {
        0 => DoorOptions::NONE,
        row if OPEN_ROWS.contains(&row) => {
            if world.current_level() != SHUT_LEVEL {
                start_animation(world, actor, OPEN);
            }
            DoorOptions::NONE
        }
        _ => CLOSING,
    };
    let distance = internal_door_row(world, actor).distance;
    if door::make_sliding(
        world,
        actor,
        SLIDE_YAW,
        SLIDE_PITCH,
        distance,
        options,
        None,
    )
    .exists()
    {
        door::set_move_time(world, actor, MOVE_SECONDS);
        door::set_close_delay(world, actor, CLOSE_DELAY_SECONDS);
        door::use_sound_preset(world, actor, SOUND_PRESET);
    }
}

/// The library's update; a closed door gets its close delay again.
#[doc(alias = "func_808000F8_chtempleinternaldoor")]
pub fn internal_door_update<W: TempleDoorsServices>(world: &mut W, actor: ActorIndex) {
    door::update(world, actor);
    if kind_state(world, actor) == CLOSED {
        door::set_close_delay(world, actor, CLOSE_DELAY_SECONDS);
    }
}

/// The activation gives the door its row's model; the library answers.
#[doc(alias = "func_80800138_chtempleinternaldoor")]
pub fn internal_door_on_message<W: TempleDoorsServices>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    argument: i32,
) -> i32 {
    if message == Message::ACTIVATED {
        internal_door_set_model(world, actor);
    }
    door::on_message(world, actor, message, argument)
}

/// Gives the door its row's model, keeping the animation asset its marker has.
#[doc(alias = "func_80800178_chtempleinternaldoor")]
pub fn internal_door_set_model<W: TempleDoorsServices>(world: &mut W, actor: ActorIndex) {
    let row = internal_door_row(world, actor);
    let marker = super::marker_of(world, actor);
    let animation = world.markers().get(marker).animation;
    world.set_model(actor, row.model, animation);
}
