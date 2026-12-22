//! The doors of the factory's floors that follow the battery's flag (the rest of
//! `overlays/ch/factory/battery.c`, overlay `chfactorybattery`; the larger part is
//! [`battery`]'s): the door of the floor opens when the floor's battery has been
//! delivered.
//!
//! The door is built from the floor's map: a pitching door on the first floor (with its own
//! model), sliders on the others, all following the floor's flag
//! ([`floor_flag`](super::battery::floor_flag)). It says a hint when the player comes near with
//! the floor's battery not delivered, and thanks when it has been.
//!
//! | Original | Rust |
//! |---|---|
//! | `chfactorybattery_entrypoint_2` | [`battery_door_info`] |
//! | `func_8080150C_chfactorybattery` | [`battery_door_first_update`] |
//! | `func_80801728_chfactorybattery` | [`battery_door_update`] |
//! | `func_80801804_chfactorybattery` | [`battery_door_on_message`] |
//!
//! - **\[O\] The door is placed on the four floors only.** On another map no door is built, and the
//!   functions that follow write to the door's block, which is not there: the port panics where
//!   the original writes through a null handle.
//! - **The behaviour bits 30 and 29** are the door's "hint said" and "thanks said" (`hint_said`,
//!   `thanks_said`).

use super::battery;
use super::door::{self, DoorOptions, DoorWorld};
use super::kind_data;
use crate::kind::{ActorInfo, KindEntry};
use bt_core::math::vec3::Vec3;
use bt_game_core::actors::framework::kind::{ActorHook, ActorId, KindDataRef, MessageHook};
use bt_game_core::actors::framework::messages::Message;
use bt_game_core::actors::framework::{ActorIndex, MarkerId};
use bt_game_core::subsystems::progress::GameFlag;
use bt_game_core::world::manager::{ManagerWorld, MapId};

/// Where the descriptor lies: `D_80801BF0_chfactorybattery`.
pub const BATTERY_DOOR_DATA: KindDataRef = kind_data(battery::OVERLAY, 0x8080_1BF0);
/// The actor id of the door.
pub const BATTERY_DOOR: ActorId = ActorId(0x3FB);

/// What the doors ask of the game besides the door library's bundle and the battery's services
/// (the map): one method per callee whose port item's bound lies outside them (rule 19a).
pub trait BatteryDoorServices: DoorWorld + ManagerWorld {
    /// `func_80103EF4`: the height of the actor's model, scaled (`scaled_model_height`; bound
    /// `ActorWorld + ModelWorld`).
    fn scaled_model_height(&mut self, actor: ActorIndex) -> f32;

    /// Gives an actor a model and an animation asset, releasing what the old model had
    /// (`func_80103140`; `model::set_model`, `ResourceWorld`).
    fn set_model(&mut self, actor: ActorIndex, model: u16, animation: u16) -> u16;

    /// Starts a dialog with the camera looking at a point; the dialog system's answer
    /// (`_subaddiedialog_entrypoint_11`; `talk::start_dialog`, `DialogWorld`).
    fn start_dialog(
        &mut self,
        owner: Option<MarkerId>,
        dialog: u32,
        options: u32,
        camera_target: &Vec3,
        argument: i16,
    ) -> u32;

    /// `func_8010CA74`: whether a player the actor can notice is in a circle
    /// (`PlayerSense::noticeable_player_within_circle`; bound `PlayerWorld`).
    fn noticeable_player_within_circle(&mut self, centre: &Vec3, radius: i32) -> bool;
}

/// The flag that says the hint was said.
const HINT_SAID: GameFlag = GameFlag(0x343);

/// The first floor's map, and the model its door has.
const FIRST_FLOOR: MapId = MapId(0x101);
const FIRST_FLOOR_MODEL: u16 = 0x87F;
/// The other floors' maps.
const SECOND_FLOOR: MapId = MapId(0x106);
const THIRD_FLOOR: MapId = MapId(0x109);
const FOURTH_FLOOR: MapId = MapId(0x10B);

/// The first floor's door turns about the pitch: the angle, and the options.
const PITCH_ANGLE: f32 = -90.0;
const PITCH_OPTIONS: DoorOptions = DoorOptions(0x4C);
/// The other floors' doors slide up: yaw and pitch of the direction, the part of the model's
/// height, and the options.
const SLIDE_YAW: f32 = 0.0;
const SLIDE_PITCH: f32 = 90.0;
const SLIDE_HEIGHT: f32 = 0.75;
const SLIDE_OPTIONS: DoorOptions = DoorOptions(0x44);
/// The door's opening event: the index and the options of the shot; the shot of each floor.
const OPENING_EVENT: usize = 0;
const SHOT_OPTIONS: u16 = 0x10;
const FIRST_FLOOR_SHOT: u8 = 6;
const SECOND_FLOOR_SHOT: u8 = 3;
const OTHER_FLOORS_SHOT: u8 = 1;
/// The door's sound preset, the seconds a motion takes and the delay before it opens.
const SOUND_PRESET: usize = 4;
const MOVE_SECONDS: f32 = 3.0;
const OPEN_DELAY_SECONDS: f32 = 1.0;

/// How near the player must come for the hint, and its texts and dialog options.
const HINT_RADIUS: i32 = 750;
const HINT_TEXT: u32 = 0x1352;
const THANKS_TEXT: u32 = 0x1353;
const DIALOG_OPTIONS: u32 = 6;

/// The descriptor with the kind's hooks (the overlay's getter).
#[doc(alias = "chfactorybattery_entrypoint_2")]
pub fn battery_door_info<W: BatteryDoorServices>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(battery_door_update::<W> as ActorHook<W>),
        first_update: Some(battery_door_first_update::<W> as ActorHook<W>),
        on_message: Some(battery_door_on_message::<W> as MessageHook<W>),
        ..ActorInfo::default()
    }
}

/// The kinds of the module with the actor id each is registered under.
pub fn battery_door_kinds<W: BatteryDoorServices>() -> Vec<(ActorId, KindEntry<W>)> {
    vec![(
        BATTERY_DOOR,
        KindEntry {
            data: BATTERY_DOOR_DATA,
            info: battery_door_info::<W>,
        },
    )]
}

/// The flag of the floor the world is on (`func_80800480_chfactorybattery` as the door asks it:
/// [`battery::floor_flag`] over this world).
fn floor_flag<W: BatteryDoorServices>(world: &mut W) -> Option<GameFlag> {
    battery::floor_flag_of(world.current_map())
}

/// Whether the floor's flag is set (`func_80800444_chfactorybattery`).
fn floor_done<W: BatteryDoorServices>(world: &mut W) -> bool {
    // On a map that is none of the floors the original asks for the flag 0.
    let flag = floor_flag(world).unwrap_or(GameFlag(0));
    world.progress_flag(flag)
}

/// Whether the door has said its thanks (behaviour bit 29).
fn thanks_said<W: BatteryDoorServices>(world: &W, actor: ActorIndex) -> bool {
    world.actors().get(actor).behaviour.kind_behaviour_bit_29()
}

/// Builds the door by the floor's map: the first floor's door has its own model and pitches, the
/// others slide up by three quarters of their model's height. Then the sounds and delays, and the
/// bits that say hint and thanks are said if the floor's flag is already set.
///
/// # Panics
///
/// On a map that is none of the four floors: no door is built, and the original writes through
/// the missing block's null handle.
#[doc(alias = "func_8080150C_chfactorybattery")]
pub fn battery_door_first_update<W: BatteryDoorServices>(world: &mut W, actor: ActorIndex) {
    let map = world.current_map();
    if map == FIRST_FLOOR {
        world.set_model(actor, FIRST_FLOOR_MODEL, 0);
        let flag = floor_flag(world);
        door::make_pitch(world, actor, PITCH_ANGLE, PITCH_OPTIONS, flag);
        door::set_event(world, actor, OPENING_EVENT, FIRST_FLOOR_SHOT, SHOT_OPTIONS);
    } else if map == SECOND_FLOOR || map == THIRD_FLOOR || map == FOURTH_FLOOR {
        let height = world.scaled_model_height(actor) * SLIDE_HEIGHT;
        let flag = floor_flag(world);
        door::make_sliding(
            world,
            actor,
            SLIDE_YAW,
            SLIDE_PITCH,
            height,
            SLIDE_OPTIONS,
            flag,
        );
        let shot = if map == SECOND_FLOOR {
            SECOND_FLOOR_SHOT
        } else {
            OTHER_FLOORS_SHOT
        };
        door::set_event(world, actor, OPENING_EVENT, shot, SHOT_OPTIONS);
    }
    door::use_sound_preset(world, actor, SOUND_PRESET);
    door::set_move_time(world, actor, MOVE_SECONDS);
    door::set_open_delay(world, actor, OPEN_DELAY_SECONDS);
    if floor_done(world) {
        let behaviour = &mut world.actors_mut().get_mut(actor).behaviour;
        behaviour.set_talk_latched(true);
        behaviour.set_kind_behaviour_bit_29(true);
    }
}

/// The hint when the player comes near and the floor's battery has not been delivered, once for
/// the game; the thanks when it has been; then the library's update.
#[doc(alias = "func_80801728_chfactorybattery")]
pub fn battery_door_update<W: BatteryDoorServices>(world: &mut W, actor: ActorIndex) {
    let position = world.actors().get(actor).position;
    let owner = world.actors().get(actor).marker;
    if !world.progress_flag(HINT_SAID)
        && world.noticeable_player_within_circle(&position, HINT_RADIUS)
        && !floor_done(world)
    {
        world.set_progress_flag(HINT_SAID);
        world.start_dialog(owner, HINT_TEXT, DIALOG_OPTIONS, &position, 0);
        world
            .actors_mut()
            .get_mut(actor)
            .behaviour
            .set_talk_latched(true);
    }
    if !thanks_said(world, actor) && floor_done(world) {
        world.start_dialog(owner, THANKS_TEXT, DIALOG_OPTIONS, &position, 0);
        world
            .actors_mut()
            .get_mut(actor)
            .behaviour
            .set_kind_behaviour_bit_29(true);
    }
    door::update(world, actor);
}

/// When the first floor's door is activated it gets its model again; the library answers every
/// message.
#[doc(alias = "func_80801804_chfactorybattery")]
pub fn battery_door_on_message<W: BatteryDoorServices>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    argument: i32,
) -> i32 {
    if message == Message::ACTIVATED && world.current_map() == FIRST_FLOOR {
        world.set_model(actor, FIRST_FLOOR_MODEL, 0);
    }
    door::on_message(world, actor, message, argument)
}
