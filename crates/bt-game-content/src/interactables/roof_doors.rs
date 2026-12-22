//! The doors and switches of Grunty Industries' roof (the larger part of
//! `overlays/ch/factory/roofbits.c`, overlay `chfactoryroofbits`; the breakable pieces are
//! [`roof_breakables`](super::roof_breakables)'s): the double door, its switch, the switch at the
//! train station, and the door a cutscene opens.
//!
//! | Original | Rust |
//! |---|---|
//! | `chfactoryroofbits_entrypoint_2` | [`double_door_info`] |
//! | `func_80800624_chfactoryroofbits` | [`double_door_first_update`] |
//! | `chfactoryroofbits_entrypoint_3` | [`double_door_switch_info`] |
//! | `func_808006E8_chfactoryroofbits` | [`double_door_switch_first_update`] |
//! | `func_80800708_chfactoryroofbits` | [`double_door_switch_on_message`] |
//! | `chfactoryroofbits_entrypoint_4` | [`station_switch_info`] |
//! | `func_808007B8_chfactoryroofbits` | [`station_switch_first_update`] |
//! | `func_808007E4_chfactoryroofbits` | [`station_switch_on_message`] |
//! | `chfactoryroofbits_entrypoint_5` | [`cutscene_door_info`] |
//! | `func_80800840_chfactoryroofbits` | [`cutscene_door_first_update`] |
//! | `func_80800890_chfactoryroofbits` | [`cutscene_door_on_message`] |
//!
//! - **\[D\] The station switch has no `return`** in the original (the library's reply stays in
//!   the register): the port returns the library's reply.
//! - **\[D\] The cutscene door's message hook** sends the request to open by calling the
//!   library's hook directly, not by a message.

use super::door::{self, DoorOptions, DoorWorld};
use super::kind_data;
use super::switch::{self, Switch, SwitchServices, SwitchWorld};
use crate::kind::{ActorInfo, KindEntry};
use crate::state::ContentWorld;
use bt_core::math::vec3::Vec3;
use bt_game_core::actors::framework::ActorIndex;
use bt_game_core::actors::framework::kind::{ActorHook, ActorId, KindDataRef, MessageHook};
use bt_game_core::actors::framework::kit::find::first_of_id;
use bt_game_core::actors::framework::messages::Message;
use bt_game_core::actors::framework::spawn::spawn_at_point;
use bt_game_core::subsystems::camera::pod::PodFlags;
use bt_game_core::subsystems::progress::GameFlag;
use bt_game_core::world::manager::MapId;

/// The overlay `chfactoryroofbits`'s place in the overlay table.
pub const OVERLAY: u16 = 578;
/// Where the descriptors lie: `D_80800A50`, `D_80800AA4`, `D_80800AEC` and `D_80800B34` of
/// `chfactoryroofbits`.
pub const DOUBLE_DOOR_DATA: KindDataRef = kind_data(OVERLAY, 0x8080_0A50);
pub const DOUBLE_DOOR_SWITCH_DATA: KindDataRef = kind_data(OVERLAY, 0x8080_0AA4);
pub const STATION_SWITCH_DATA: KindDataRef = kind_data(OVERLAY, 0x8080_0AEC);
pub const CUTSCENE_DOOR_DATA: KindDataRef = kind_data(OVERLAY, 0x8080_0B34);
/// The actor ids of the double door, its switch, the station switch and the cutscene door.
pub const DOUBLE_DOOR: ActorId = ActorId(0x3F3);
pub const DOUBLE_DOOR_SWITCH: ActorId = ActorId(0x3F4);
pub const STATION_SWITCH: ActorId = ActorId(0x474);
pub const CUTSCENE_DOOR: ActorId = ActorId(0x4D9);

/// What the doors ask of the game besides the door library's bundle: one method per callee whose
/// port item's bound lies outside it (rule 19a).
pub trait RoofDoorsServices: DoorWorld {
    /// The height of the actor's model, scaled (`func_80103EF4`; `scaled_model_height`,
    /// `ActorWorld + ModelWorld`).
    fn scaled_model_height(&mut self, actor: ActorIndex) -> f32;
}

/// What the switches ask of the game besides the switch library's services.
pub trait RoofSwitchesServices: SwitchServices + ContentWorld {
    /// Queues the delivery of the message `AFTER_LOOP` to an actor after the actor loop
    /// (`func_80108B04`; `spawn::defer_message`, `DeferredWorld`).
    fn defer_message(&mut self, actor: ActorIndex, argument: u32);

    /// Starts a cutscene (`_glcutDll_entrypoint_6`; `cutscene::director::start_cutscene`, bound
    /// `DirectorBounds`).
    fn start_cutscene(&mut self, cutscene_map: MapId, cutscene: i32);
}

/// The switches' world: the switch library's and the services.
pub trait RoofSwitchesWorld: RoofSwitchesServices + SwitchWorld {}

impl<W: RoofSwitchesServices + SwitchWorld> RoofSwitchesWorld for W {}

/// The double door's options: it hides when open, shows its shots once, keeps its flag, stays
/// active, follows the flag and closes.
const DOUBLE_DOOR_OPTIONS: DoorOptions = DoorOptions::HIDDEN_WHEN_OPEN
    .with(DoorOptions::SHOT_ONCE)
    .with(DoorOptions::KEEPS_FLAG)
    .with(DoorOptions::STAYS_ACTIVE)
    .with(DoorOptions::FOLLOWS_FLAG)
    .with(DoorOptions::CLOSES);
/// The double door's flag, and the flags its two events' shots wait for.
const DOUBLE_DOOR_FLAG: GameFlag = GameFlag(0xA08);
const OPENING_SHOT_FLAG: GameFlag = GameFlag(0x19C);
const CLOSING_SHOT_FLAG: GameFlag = GameFlag(0x19D);
/// The double door's slide pitch (straight up), seconds, delay and sound preset.
const SLIDE_PITCH: f32 = 90.0;
const DOUBLE_DOOR_MOVE_SECONDS: f32 = 3.0;
const DOUBLE_DOOR_OPEN_DELAY: f32 = 7.0;
const SOUND_PRESET: usize = 4;
/// The shots of the double door's two events, and their options.
const OPENING_SHOT: u8 = 1;
const CLOSING_SHOT: u8 = 0xB;
const SHOT_OPTIONS: u16 = 0x10;
/// The yaw of the spawn of the double door.
const SPAWN_YAW: i32 = 0x10E;
/// The flag of the station switch.
const STATION_UNLOCKED: GameFlag = GameFlag(0x163);
/// The station's map and the cutscene its switch starts.
const STATION_MAP: MapId = MapId(0x102);
const STATION_CUTSCENE: i32 = 0x44;
/// The cutscene door: the angle it turns to, its options and flag, seconds and delay.
const CUTSCENE_DOOR_ANGLE: f32 = 90.0;
const CUTSCENE_DOOR_FLAG: GameFlag = GameFlag(0x355);
const CUTSCENE_DOOR_MOVE_SECONDS: f32 = 3.0;
const CUTSCENE_DOOR_OPEN_DELAY: f32 = 1.0;
/// The cutscene that opens the door, and the camera node and pod flags of its shot.
const OPENING_CUTSCENE: i32 = 0x86;
const OPENING_NODE: i32 = 0x12;
const OPENING_POD_FLAGS: PodFlags = PodFlags(0x910);

/// The roof doors' ROM content.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RoofDoorsData {
    /// `D_80800A98_chfactoryroofbits`: where the double door's switch spawns the double door.
    pub double_door_place: Vec3,
}

/// The kinds of the module with the actor id each is registered under.
pub fn roof_doors_kinds<W: RoofDoorsServices + RoofSwitchesWorld>() -> Vec<(ActorId, KindEntry<W>)>
{
    vec![
        (
            DOUBLE_DOOR,
            KindEntry {
                data: DOUBLE_DOOR_DATA,
                info: double_door_info::<W>,
            },
        ),
        (
            DOUBLE_DOOR_SWITCH,
            KindEntry {
                data: DOUBLE_DOOR_SWITCH_DATA,
                info: double_door_switch_info::<W>,
            },
        ),
        (
            STATION_SWITCH,
            KindEntry {
                data: STATION_SWITCH_DATA,
                info: station_switch_info::<W>,
            },
        ),
        (
            CUTSCENE_DOOR,
            KindEntry {
                data: CUTSCENE_DOOR_DATA,
                info: cutscene_door_info::<W>,
            },
        ),
    ]
}

/// The descriptor of the double door (`chfactoryroofbits_entrypoint_2`): the library's update and
/// message hook.
#[doc(alias = "chfactoryroofbits_entrypoint_2")]
pub fn double_door_info<W: RoofDoorsServices>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(door::update::<W> as ActorHook<W>),
        first_update: Some(double_door_first_update::<W> as ActorHook<W>),
        on_message: Some(door::on_message::<W> as MessageHook<W>),
        ..ActorInfo::default()
    }
}

/// The descriptor of the double door's switch (`chfactoryroofbits_entrypoint_3`).
#[doc(alias = "chfactoryroofbits_entrypoint_3")]
pub fn double_door_switch_info<W: RoofSwitchesWorld>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(switch::update::<W, Switch> as ActorHook<W>),
        first_update: Some(double_door_switch_first_update::<W> as ActorHook<W>),
        on_message: Some(double_door_switch_on_message::<W> as MessageHook<W>),
        ..ActorInfo::default()
    }
}

/// The descriptor of the station switch (`chfactoryroofbits_entrypoint_4`).
#[doc(alias = "chfactoryroofbits_entrypoint_4")]
pub fn station_switch_info<W: RoofSwitchesWorld>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(switch::update::<W, Switch> as ActorHook<W>),
        first_update: Some(station_switch_first_update::<W> as ActorHook<W>),
        on_message: Some(station_switch_on_message::<W> as MessageHook<W>),
        ..ActorInfo::default()
    }
}

/// The descriptor of the cutscene door (`chfactoryroofbits_entrypoint_5`): the library's update.
#[doc(alias = "chfactoryroofbits_entrypoint_5")]
pub fn cutscene_door_info<W: RoofDoorsServices>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(door::update::<W> as ActorHook<W>),
        first_update: Some(cutscene_door_first_update::<W> as ActorHook<W>),
        on_message: Some(cutscene_door_on_message::<W> as MessageHook<W>),
        ..ActorInfo::default()
    }
}

/// The double door is built as a slider along the door's yaw, as high as its model, with its
/// flag, two events with their shots, and the sounds.
#[doc(alias = "func_80800624_chfactoryroofbits")]
pub fn double_door_first_update<W: RoofDoorsServices>(world: &mut W, actor: ActorIndex) {
    let yaw = world.actors().get(actor).rotation.y;
    let height = world.scaled_model_height(actor);
    door::make_sliding(
        world,
        actor,
        yaw,
        SLIDE_PITCH,
        height,
        DOUBLE_DOOR_OPTIONS,
        Some(DOUBLE_DOOR_FLAG),
    );
    door::set_move_time(world, actor, DOUBLE_DOOR_MOVE_SECONDS);
    door::set_open_delay(world, actor, DOUBLE_DOOR_OPEN_DELAY);
    door::use_sound_preset(world, actor, SOUND_PRESET);
    door::set_event(world, actor, 0, OPENING_SHOT, SHOT_OPTIONS);
    door::set_event_flag(world, actor, 0, OPENING_SHOT_FLAG);
    door::set_event(world, actor, 1, CLOSING_SHOT, SHOT_OPTIONS);
    door::set_event_flag(world, actor, 1, CLOSING_SHOT_FLAG);
}

/// The switch of the double door is bound to the door's flag.
#[doc(alias = "func_808006E8_chfactoryroofbits")]
pub fn double_door_switch_first_update<W: RoofSwitchesWorld>(world: &mut W, actor: ActorIndex) {
    switch::bind_flag::<W, Switch>(world, actor, DOUBLE_DOOR_FLAG);
}

/// The deferred message spawns the double door at its place; when the switch is activated and
/// there is no double door yet, the message is deferred; the library answers.
#[doc(alias = "func_80800708_chfactoryroofbits")]
pub fn double_door_switch_on_message<W: RoofSwitchesWorld>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    argument: i32,
) -> i32 {
    match message {
        Message::AFTER_LOOP => {
            let place = world.content().interactables.roof_doors.double_door_place;
            spawn_at_point(world, DOUBLE_DOOR, &place, SPAWN_YAW);
        }
        Message::ACTIVATED
            if first_of_id(world.framework(), i32::from(DOUBLE_DOOR.0)).is_none() =>
        {
            RoofSwitchesServices::defer_message(world, actor, 0);
        }
        _ => {}
    }
    switch::on_message::<W, Switch>(world, actor, message, argument)
}

/// The station switch is bound to the station's flag and deactivates when it is pressed.
#[doc(alias = "func_808007B8_chfactoryroofbits")]
pub fn station_switch_first_update<W: RoofSwitchesWorld>(world: &mut W, actor: ActorIndex) {
    switch::bind_flag::<W, Switch>(world, actor, STATION_UNLOCKED);
    switch::deactivate_when_pressed::<W, Switch>(world, actor);
}

/// The request to open starts the station's cutscene; the library answers.
#[doc(alias = "func_808007E4_chfactoryroofbits")]
pub fn station_switch_on_message<W: RoofSwitchesWorld>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    argument: i32,
) -> i32 {
    if message == door::messages::OPEN {
        world.start_cutscene(STATION_MAP, STATION_CUTSCENE);
    }
    switch::on_message::<W, Switch>(world, actor, message, argument)
}

/// The cutscene door is built as a turning door that follows a flag, with its sounds.
#[doc(alias = "func_80800840_chfactoryroofbits")]
pub fn cutscene_door_first_update<W: DoorWorld>(world: &mut W, actor: ActorIndex) {
    door::make_yaw(
        world,
        actor,
        CUTSCENE_DOOR_ANGLE,
        DoorOptions::SHOT_ONCE,
        Some(CUTSCENE_DOOR_FLAG),
    );
    door::set_move_time(world, actor, CUTSCENE_DOOR_MOVE_SECONDS);
    door::set_open_delay(world, actor, CUTSCENE_DOOR_OPEN_DELAY);
    door::use_sound_preset(world, actor, SOUND_PRESET);
}

/// The map's cutscene that opens the door starts the camera's shot and opens the door; another
/// map message is answered 0; the library answers the rest.
#[doc(alias = "func_80800890_chfactoryroofbits")]
pub fn cutscene_door_on_message<W: DoorWorld>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    argument: i32,
) -> i32 {
    if message == Message::MAP_LOADED {
        if argument != OPENING_CUTSCENE {
            return 0;
        }
        let marker = world.actors().get(actor).marker;
        world.main_enter_pod_with_node_camera(marker, None, OPENING_NODE, OPENING_POD_FLAGS);
        return door::on_message(world, actor, door::messages::OPEN, 0);
    }
    door::on_message(world, actor, message, argument)
}
