//! The doors of the train stations and their switches (`overlays/ch/dino/traindoor.c`,
//! `dino/traindoorswitch.c`, `lava/traindoor.c`, `lava/traindoorswitch.c`, `hagstraindoor.c`,
//! `hagstraindoorswit.c`, `ghostdoor.c` and `factory/stationdoors.c`): each station is shut until
//! its flag is set; the switch sets the flag, and the door slides open (Grunty Industries' rises).
//!
//! | Original | Rust |
//! |---|---|
//! | `chdinotraindoor_entrypoint_0` | [`tdl_door_info`] |
//! | `func_80800000_chdinotraindoor` | [`tdl_door_first_update`] |
//! | `func_80800120_chdinotraindoor` | [`tdl_door_on_message`] |
//! | `chdinotraindoorswitch_entrypoint_0` | [`tdl_switch_info`] |
//! | `func_8080003C_chdinotraindoorswitch` | [`tdl_switch_first_update`] |
//! | `func_80800000_chdinotraindoorswitch` | [`tdl_switch_on_message`] |
//! | `chlavatraindoor_entrypoint_0` | [`hfp_door_info`] |
//! | `func_80800000_chlavatraindoor` | [`hfp_door_first_update`] |
//! | `chlavatraindoorswitch_entrypoint_0` | [`hfp_switch_info`] |
//! | `func_8080003C_chlavatraindoorswitch` | [`hfp_switch_first_update`] |
//! | `func_80800000_chlavatraindoorswitch` | [`hfp_switch_on_message`] |
//! | `chhagstraindoor_entrypoint_0` | [`ioh_door_info`] |
//! | `func_80800000_chhagstraindoor` | [`ioh_door_first_update`] |
//! | `func_808000D4_chhagstraindoor` | [`ioh_door_on_message`] |
//! | `chhagstraindoorswitch_entrypoint_0` | [`ioh_switch_info`] |
//! | `func_80800040_chhagstraindoorswitch` | [`ioh_switch_first_update`] |
//! | `func_80800000_chhagstraindoorswitch` | [`ioh_switch_on_message`] |
//! | `chghostdoor_entrypoint_0` | [`ww_door_info`] |
//! | `func_80800018_chghostdoor` | [`ww_door_first_update`] |
//! | `func_808000F4_chghostdoor` | [`ww_door_on_message`] |
//! | `chghostdoor_entrypoint_1` | [`ww_switch_info`] |
//! | `func_80800190_chghostdoor` | [`ww_switch_first_update`] |
//! | `func_808001BC_chghostdoor` | [`ww_switch_on_message`] |
//! | `chfactorystationdoors_entrypoint_0` | [`gi_door_info`] |
//! | `func_80800000_chfactorystationdoors` | [`gi_door_first_update`] |
//! | `func_80800054_chfactorystationdoors` | [`gi_door_update`] |
//! | `func_80800158_chfactorystationdoors` | [`gi_door_draw`] |
//! | `func_8080019C_chfactorystationdoors` | [`gi_door_on_message`] |
//!
//! - **\[D\] The Isle o' Hags switch has no `return`** on the library's path (the library's reply
//!   stays in the register): the port returns the library's reply.
//! - **\[D\] Grunty Industries' first update** is declared with a result and returns none; the
//!   port's hook has no result.
//! - The two-leaf doors (Terrydactyland, Isle o' Hags, Witchyworld) clear the actor's position
//!   before they move the marker to it, as the original does.

use super::door::{self, DoorOptions, DoorWorld};
use super::kind_data;
use super::switch::{self, Switch, SwitchServices, SwitchWorld};
use super::world_entry_doors::{mark_for_deletion, step_actor_timer_or_expire};
use crate::kind::{ActorInfo, KindEntry, KindState, local, local_mut};
use bt_core::math::scalar::remap_clamped;
use bt_core::math::vec3;
use bt_game_core::actors::framework::animation::playback::{AnimationIndex, start_animation};
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::body::sync_marker_rotation;
use bt_game_core::actors::framework::draw::DrawHook;
use bt_game_core::actors::framework::kind::{ActorHook, ActorId, KindDataRef, MessageHook};
use bt_game_core::actors::framework::kit::audio::{
    SoundDesc, play_one_shot, stop_loop_sound, update_loop_sound,
};
use bt_game_core::actors::framework::messages::Message;
use bt_game_core::actors::framework::world::ActorWorld;
use bt_game_core::subsystems::camera::pod::PodFlags;
use bt_game_core::subsystems::progress::GameFlag;
use bt_game_core::world::manager::MapId;
use bt_render::gfx::display_list::DisplayList;

/// The overlays' places in the overlay table.
pub const TDL_DOOR_OVERLAY: u16 = 520;
pub const TDL_SWITCH_OVERLAY: u16 = 521;
pub const HFP_DOOR_OVERLAY: u16 = 473;
pub const HFP_SWITCH_OVERLAY: u16 = 484;
pub const IOH_DOOR_OVERLAY: u16 = 501;
pub const IOH_SWITCH_OVERLAY: u16 = 502;
pub const WW_OVERLAY: u16 = 251;
pub const GI_DOOR_OVERLAY: u16 = 593;

/// Where the descriptors lie: `D_808001D0_chdinotraindoor`, `D_80800080_chdinotraindoorswitch`,
/// `D_808000F0_chlavatraindoor`, `D_80800080_chlavatraindoorswitch`, `D_80800150_chhagstraindoor`,
/// `D_80800080_chhagstraindoorswitch`, `D_80800220_chghostdoor`, `D_80800268_chghostdoor` and
/// `D_80800268_chfactorystationdoors`.
pub const TDL_DOOR_DATA: KindDataRef = kind_data(TDL_DOOR_OVERLAY, 0x8080_01D0);
pub const TDL_SWITCH_DATA: KindDataRef = kind_data(TDL_SWITCH_OVERLAY, 0x8080_0080);
pub const HFP_DOOR_DATA: KindDataRef = kind_data(HFP_DOOR_OVERLAY, 0x8080_00F0);
pub const HFP_SWITCH_DATA: KindDataRef = kind_data(HFP_SWITCH_OVERLAY, 0x8080_0080);
pub const IOH_DOOR_DATA: KindDataRef = kind_data(IOH_DOOR_OVERLAY, 0x8080_0150);
pub const IOH_SWITCH_DATA: KindDataRef = kind_data(IOH_SWITCH_OVERLAY, 0x8080_0080);
pub const WW_DOOR_DATA: KindDataRef = kind_data(WW_OVERLAY, 0x8080_0220);
pub const WW_SWITCH_DATA: KindDataRef = kind_data(WW_OVERLAY, 0x8080_0268);
pub const GI_DOOR_DATA: KindDataRef = kind_data(GI_DOOR_OVERLAY, 0x8080_0268);

/// The actor ids of the doors and switches (the descriptors' first halfwords).
pub const TDL_DOOR: ActorId = ActorId(0x49B);
pub const TDL_SWITCH: ActorId = ActorId(0x49C);
pub const HFP_DOOR: ActorId = ActorId(0x281);
pub const HFP_SWITCH: ActorId = ActorId(0x285);
pub const IOH_DOOR: ActorId = ActorId(0x38C);
pub const IOH_SWITCH: ActorId = ActorId(0x38D);
pub const WW_DOOR: ActorId = ActorId(0x344);
pub const WW_SWITCH: ActorId = ActorId(0x348);
pub const GI_DOOR: ActorId = ActorId(0x406);

/// The flags that unlock the stations (`FLAG_164_STATION_UNLOCKED_TDL`,
/// `FLAG_1D0_STATION_UNLOCKED_HFPL`, `FLAG_403_STATION_UNLOCKED_IoH`,
/// `FLAG_096_STATION_UNLOCKED_WW`, `FLAG_163_STATION_UNLOCKED_GI`).
pub const STATION_UNLOCKED_TDL: GameFlag = GameFlag(0x164);
pub const STATION_UNLOCKED_HFPL: GameFlag = GameFlag(0x1D0);
pub const STATION_UNLOCKED_IOH: GameFlag = GameFlag(0x403);
pub const STATION_UNLOCKED_WW: GameFlag = GameFlag(0x096);
pub const STATION_UNLOCKED_GI: GameFlag = GameFlag(0x163);

/// What the doors ask of the game besides the door library's bundle: one method per callee whose
/// port item's bound lies outside it (rule 19a).
pub trait StationDoorServices: DoorWorld {
    /// Gives an actor a model and an animation asset; the model it had (`func_80103140`;
    /// `model::set_model`, `ResourceWorld`: it loads and measures the model from the asset
    /// cache, which is not the oracle's).
    fn set_model(&mut self, actor: ActorIndex, model: u16, animation: u16) -> u16;

    /// The height of the actor's model at its scale (`func_80103EF4`;
    /// `metrics::scaled_model_height`, `ActorWorld + ModelWorld`).
    fn scaled_model_height(&mut self, actor: ActorIndex) -> f32;

    /// The standard draw of an actor (`func_80101870`; `model_draw::set_standard_draw`,
    /// `DrawWorld + ManagerWorld`).
    fn standard_draw(&mut self, actor: ActorIndex, list: &mut DisplayList);
}

/// What the switches ask of the game besides the switch library's services.
pub trait StationSwitchServices: SwitchServices {
    /// Starts a cutscene (`_glcutDll_entrypoint_6`; `cutscene::director::start_cutscene`, bound
    /// `DirectorBounds`).
    fn start_cutscene(&mut self, cutscene_map: MapId, cutscene: i32);

    /// Puts the actor on the floor below it (`func_80104E78`; `floor::probe_floor`, bound
    /// `ActorWorld + SpatialWorld`).
    fn probe_floor(&mut self, actor: ActorIndex) -> bool;
}

/// The switches' world: the switch library's and the services.
pub trait StationSwitchWorld: StationSwitchServices + SwitchWorld {}

impl<W: StationSwitchServices + SwitchWorld> StationSwitchWorld for W {}

/// The placement value of the second leaf of a pair (the mirrored one); Hailfire Peaks' second
/// door, which opens sooner, has it too.
pub const SECOND_LEAF: u32 = 0x32;

/// The two models of a two-leaf door: the second leaf's first.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LeafModels {
    pub models: [u16; 2],
}

impl LeafModels {
    /// The model of a leaf.
    pub const fn of(&self, second_leaf: bool) -> u16 {
        self.models[if second_leaf { 0 } else { 1 }]
    }
}

/// The ROM content of the module: Grunty Industries' door's sounds.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct StationDoorsData {
    /// `D_80800250_chfactorystationdoors`: the loop while the door rises.
    pub gi_rise_loop: SoundDesc,
    /// `D_8080025C_chfactorystationdoors`: the sound when it stops.
    pub gi_stop: SoundDesc,
}

/// The slide of the doors that slide sideways, and its options.
const SIDEWAYS_PITCH: f32 = 0.0;
const HALF_TURN: f32 = 180.0;
/// The first event, the one a door's shots and cutscenes are set on.
const FIRST_EVENT: usize = 0;

// Terrydactyland.
const TDL_SLIDE_PER_SCALE: f32 = 600.0;
const TDL_MOVE_SECONDS: f32 = 3.5;
const TDL_OPEN_DELAY: f32 = 4.0;
const TDL_CUTSCENE: u8 = 0x3C;
const TDL_SOUND_PRESET: usize = 5;
const TDL_SHOT: u8 = 10;
const TDL_SHOT_OPTIONS: u16 = 0x910;
const TDL_LEAVES: LeafModels = LeafModels {
    models: [0x949, 0x94A],
};
const TDL_MAP: MapId = MapId(0x114);

// Hailfire Peaks.
const HFP_SLIDE_PITCH: f32 = 90.0;
const HFP_SLIDE_PER_SCALE: f32 = 1007.5;
const HFP_CUTSCENE: u8 = 0x4D;
const HFP_SOUND_PRESET: usize = 5;
const HFP_SECOND_OPEN_DELAY: f32 = 0.8;
const HFP_OPEN_DELAY: f32 = 3.5;
const HFP_SHOT: u8 = 8;
const HFP_SHOT_OPTIONS: u16 = 0x910;
const HFP_MAP: MapId = MapId(0x129);

// Isle o' Hags.
const IOH_SLIDE: f32 = 600.0;
const IOH_OPEN_DELAY: f32 = 4.4;
const IOH_MOVE_SECONDS: f32 = 3.0;
const IOH_SOUND_PRESET: usize = 13;
const IOH_SHOT: u8 = 1;
const IOH_SHOT_OPTIONS: u16 = 0x10;
const IOH_LEAVES: LeafModels = LeafModels {
    models: [0x94F, 0x950],
};

// Witchyworld.
const WW_SLIDE: f32 = 650.0;
const WW_MOVE_SECONDS: f32 = 3.5;
const WW_OPEN_DELAY: f32 = 2.0;
const WW_SOUND_PRESET: usize = 15;
const WW_LEAVES: LeafModels = LeafModels {
    models: [0x782, 0x783],
};
const WW_SHOT: i32 = 5;
const WW_SHOT_FLAGS: PodFlags = PodFlags(0x10);

// Grunty Industries.
/// The states of Grunty Industries' door, which are its animations.
pub const GI_CLOSED: AnimationIndex = AnimationIndex(1);
pub const GI_RISING: AnimationIndex = AnimationIndex(2);
pub const GI_OPEN: AnimationIndex = AnimationIndex(3);
const GI_CUTSCENE: i32 = 0x44;
const GI_RISE_SECONDS: f32 = 9.0;
const GI_RISE_PER_HEIGHT: f32 = 1.65;
const GI_EXTRA_SCALE: (f32, f32, f32) = (1.07, 1.65, 1.0);
/// The leaf whose shot the cutscene's camera takes stands at a quarter turn.
const GI_SHOT_YAW: f32 = 90.0;
const GI_SHOT: i32 = 5;
const GI_SHOT_FLAGS: PodFlags = PodFlags(0x900);

/// The state of Grunty Industries' door: the height it stood at when it began to rise (local
/// word 7, actor +0x34).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct GiStationDoor {
    pub closed_height: f32,
}

impl KindState for GiStationDoor {}

/// The kinds of the module with the actor id each is registered under.
pub fn station_doors_kinds<W: StationDoorServices + StationSwitchWorld>()
-> Vec<(ActorId, KindEntry<W>)> {
    let entry = |data, info| KindEntry { data, info };
    vec![
        (TDL_DOOR, entry(TDL_DOOR_DATA, tdl_door_info::<W>)),
        (TDL_SWITCH, entry(TDL_SWITCH_DATA, tdl_switch_info::<W>)),
        (HFP_DOOR, entry(HFP_DOOR_DATA, hfp_door_info::<W>)),
        (HFP_SWITCH, entry(HFP_SWITCH_DATA, hfp_switch_info::<W>)),
        (IOH_DOOR, entry(IOH_DOOR_DATA, ioh_door_info::<W>)),
        (IOH_SWITCH, entry(IOH_SWITCH_DATA, ioh_switch_info::<W>)),
        (WW_DOOR, entry(WW_DOOR_DATA, ww_door_info::<W>)),
        (WW_SWITCH, entry(WW_SWITCH_DATA, ww_switch_info::<W>)),
        (GI_DOOR, entry(GI_DOOR_DATA, gi_door_info::<W>)),
    ]
}

/// The descriptor of a door with the library's update and its own first update and message hook.
fn library_door_info<W: DoorWorld>(
    first_update: ActorHook<W>,
    on_message: MessageHook<W>,
) -> ActorInfo<W> {
    ActorInfo {
        update: Some(door::update::<W> as ActorHook<W>),
        first_update: Some(first_update),
        on_message: Some(on_message),
        ..ActorInfo::default()
    }
}

/// The descriptor of a switch with the library's update and its own first update and message
/// hook.
fn station_switch_info<W: StationSwitchWorld>(
    first_update: ActorHook<W>,
    on_message: MessageHook<W>,
) -> ActorInfo<W> {
    ActorInfo {
        update: Some(switch::update::<W, Switch> as ActorHook<W>),
        first_update: Some(first_update),
        on_message: Some(on_message),
        ..ActorInfo::default()
    }
}

/// Whether the actor is the second leaf of a pair.
fn is_second_leaf<W: ActorWorld>(world: &W, actor: ActorIndex) -> bool {
    world.actors().get(actor).behaviour.placement_value() == SECOND_LEAF
}

/// Puts a leaf of a two-leaf door in place: the actor's position cleared, the marker moved to
/// the actor; the yaw of its slide, turned by half a turn for the second leaf.
fn place_leaf<W: StationDoorServices>(world: &mut W, actor: ActorIndex, yaw: f32) -> f32 {
    let second = is_second_leaf(world, actor);
    vec3::clear(&mut world.actors_mut().get_mut(actor).position);
    sync_marker_rotation(world, actor);
    if second { yaw + HALF_TURN } else { yaw }
}

/// Gives a leaf its model when it is activated, with an animation asset.
fn set_leaf_model<W: StationDoorServices>(
    world: &mut W,
    actor: ActorIndex,
    leaves: &LeafModels,
    animation: u16,
) {
    let model = leaves.of(is_second_leaf(world, actor));
    world.set_model(actor, model, animation);
}

/// Binds a station's switch to the station's flag; it deactivates when it is pressed.
fn bind_station_switch<W: StationSwitchWorld>(world: &mut W, actor: ActorIndex, flag: GameFlag) {
    switch::bind_flag::<W, Switch>(world, actor, flag);
    switch::deactivate_when_pressed::<W, Switch>(world, actor);
}

// -- Terrydactyland ----------------------------------------------------------------------------

/// The descriptor of Terrydactyland's station door (`chdinotraindoor_entrypoint_0`).
#[doc(alias = "chdinotraindoor_entrypoint_0")]
pub fn tdl_door_info<W: StationDoorServices>() -> ActorInfo<W> {
    library_door_info(tdl_door_first_update::<W>, tdl_door_on_message::<W>)
}

/// Terrydactyland's station door: a leaf that slides along its yaw, as far as its scale says,
/// with the station's cutscene; the second leaf has the sounds and the shot. Once the station
/// is unlocked and its cutscene is over, the door goes.
#[doc(alias = "func_80800000_chdinotraindoor")]
pub fn tdl_door_first_update<W: StationDoorServices>(world: &mut W, actor: ActorIndex) {
    let yaw = world.actors().get(actor).rotation.y;
    let yaw = place_leaf(world, actor, yaw);
    let distance = world.actors().get(actor).scale * TDL_SLIDE_PER_SCALE;
    let start = door::make_sliding(
        world,
        actor,
        yaw,
        SIDEWAYS_PITCH,
        distance,
        DoorOptions::KEEPS_FLAG,
        Some(STATION_UNLOCKED_TDL),
    );
    if start.exists() {
        door::set_move_time(world, actor, TDL_MOVE_SECONDS);
        door::set_open_delay(world, actor, TDL_OPEN_DELAY);
        door::set_event_cutscene(world, actor, FIRST_EVENT, TDL_CUTSCENE);
        if is_second_leaf(world, actor) {
            door::use_sound_preset(world, actor, TDL_SOUND_PRESET);
            door::set_event(world, actor, FIRST_EVENT, TDL_SHOT, TDL_SHOT_OPTIONS);
        }
    }
    if world.progress_flag(STATION_UNLOCKED_TDL) && !world.cutscene_runs(i32::from(TDL_CUTSCENE)) {
        mark_for_deletion(world, actor);
    }
}

/// The activation gives the leaf its model; the opened door goes; the library answers.
#[doc(alias = "func_80800120_chdinotraindoor")]
pub fn tdl_door_on_message<W: StationDoorServices>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    argument: i32,
) -> i32 {
    match message {
        Message::ACTIVATED => set_leaf_model(world, actor, &TDL_LEAVES, 0),
        Message::DOOR_OPENED => mark_for_deletion(world, actor),
        _ => {}
    }
    door::on_message(world, actor, message, argument)
}

/// The descriptor of Terrydactyland's station switch (`chdinotraindoorswitch_entrypoint_0`).
#[doc(alias = "chdinotraindoorswitch_entrypoint_0")]
pub fn tdl_switch_info<W: StationSwitchWorld>() -> ActorInfo<W> {
    station_switch_info(tdl_switch_first_update::<W>, tdl_switch_on_message::<W>)
}

/// The switch is bound to the station's flag and stands on the floor.
#[doc(alias = "func_8080003C_chdinotraindoorswitch")]
pub fn tdl_switch_first_update<W: StationSwitchWorld>(world: &mut W, actor: ActorIndex) {
    bind_station_switch(world, actor, STATION_UNLOCKED_TDL);
    world.probe_floor(actor);
}

/// The request to open plays the station's cutscene; the library answers the rest.
#[doc(alias = "func_80800000_chdinotraindoorswitch")]
pub fn tdl_switch_on_message<W: StationSwitchWorld>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    argument: i32,
) -> i32 {
    if message == door::messages::OPEN {
        world.start_cutscene(TDL_MAP, i32::from(TDL_CUTSCENE));
        return 1;
    }
    switch::on_message::<W, Switch>(world, actor, message, argument)
}

// -- Hailfire Peaks ----------------------------------------------------------------------------

/// The descriptor of Hailfire Peaks' station door (`chlavatraindoor_entrypoint_0`): the
/// library's update and message hook.
#[doc(alias = "chlavatraindoor_entrypoint_0")]
pub fn hfp_door_info<W: StationDoorServices>() -> ActorInfo<W> {
    library_door_info(hfp_door_first_update::<W>, door::on_message::<W>)
}

/// Hailfire Peaks' station door slides up, as far as its scale says, with the station's cutscene
/// and the sounds; the second door waits less and has the shot.
#[doc(alias = "func_80800000_chlavatraindoor")]
pub fn hfp_door_first_update<W: StationDoorServices>(world: &mut W, actor: ActorIndex) {
    let distance = world.actors().get(actor).scale * HFP_SLIDE_PER_SCALE;
    let start = door::make_sliding(
        world,
        actor,
        0.0,
        HFP_SLIDE_PITCH,
        distance,
        DoorOptions::KEEPS_FLAG,
        Some(STATION_UNLOCKED_HFPL),
    );
    if start.exists() {
        door::set_event_cutscene(world, actor, FIRST_EVENT, HFP_CUTSCENE);
        door::use_sound_preset(world, actor, HFP_SOUND_PRESET);
        let delay = if is_second_leaf(world, actor) {
            HFP_SECOND_OPEN_DELAY
        } else {
            HFP_OPEN_DELAY
        };
        door::set_open_delay(world, actor, delay);
        if is_second_leaf(world, actor) {
            door::set_event(world, actor, FIRST_EVENT, HFP_SHOT, HFP_SHOT_OPTIONS);
        }
    }
}

/// The descriptor of Hailfire Peaks' station switch (`chlavatraindoorswitch_entrypoint_0`).
#[doc(alias = "chlavatraindoorswitch_entrypoint_0")]
pub fn hfp_switch_info<W: StationSwitchWorld>() -> ActorInfo<W> {
    station_switch_info(hfp_switch_first_update::<W>, hfp_switch_on_message::<W>)
}

/// The switch is bound to the station's flag.
#[doc(alias = "func_8080003C_chlavatraindoorswitch")]
pub fn hfp_switch_first_update<W: StationSwitchWorld>(world: &mut W, actor: ActorIndex) {
    bind_station_switch(world, actor, STATION_UNLOCKED_HFPL);
}

/// The request to open plays the station's cutscene; the library answers the rest.
#[doc(alias = "func_80800000_chlavatraindoorswitch")]
pub fn hfp_switch_on_message<W: StationSwitchWorld>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    argument: i32,
) -> i32 {
    if message == door::messages::OPEN {
        world.start_cutscene(HFP_MAP, i32::from(HFP_CUTSCENE));
        return 1;
    }
    switch::on_message::<W, Switch>(world, actor, message, argument)
}

// -- Isle o' Hags ------------------------------------------------------------------------------

/// The descriptor of Isle o' Hags' station door (`chhagstraindoor_entrypoint_0`).
#[doc(alias = "chhagstraindoor_entrypoint_0")]
pub fn ioh_door_info<W: StationDoorServices>() -> ActorInfo<W> {
    library_door_info(ioh_door_first_update::<W>, ioh_door_on_message::<W>)
}

/// Isle o' Hags' station door: a leaf that slides along the axis (the second leaf the other
/// way) and goes when it is open; the second leaf has the sounds and the shot.
#[doc(alias = "func_80800000_chhagstraindoor")]
pub fn ioh_door_first_update<W: StationDoorServices>(world: &mut W, actor: ActorIndex) {
    let yaw = place_leaf(world, actor, 0.0);
    let start = door::make_sliding(
        world,
        actor,
        yaw,
        SIDEWAYS_PITCH,
        IOH_SLIDE,
        DoorOptions::KEEPS_FLAG.with(DoorOptions::DELETE_WHEN_OPEN),
        Some(STATION_UNLOCKED_IOH),
    );
    if start.exists() {
        door::set_open_delay(world, actor, IOH_OPEN_DELAY);
        door::set_move_time(world, actor, IOH_MOVE_SECONDS);
        if is_second_leaf(world, actor) {
            door::use_sound_preset(world, actor, IOH_SOUND_PRESET);
            door::set_event(world, actor, FIRST_EVENT, IOH_SHOT, IOH_SHOT_OPTIONS);
        }
    }
}

/// The activation gives the leaf its model; the library answers.
#[doc(alias = "func_808000D4_chhagstraindoor")]
pub fn ioh_door_on_message<W: StationDoorServices>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    argument: i32,
) -> i32 {
    if message == Message::ACTIVATED {
        set_leaf_model(world, actor, &IOH_LEAVES, 0);
    }
    door::on_message(world, actor, message, argument)
}

/// The descriptor of Isle o' Hags' station switch (`chhagstraindoorswitch_entrypoint_0`).
#[doc(alias = "chhagstraindoorswitch_entrypoint_0")]
pub fn ioh_switch_info<W: StationSwitchWorld>() -> ActorInfo<W> {
    station_switch_info(ioh_switch_first_update::<W>, ioh_switch_on_message::<W>)
}

/// The switch is bound to the station's flag.
#[doc(alias = "func_80800040_chhagstraindoorswitch")]
pub fn ioh_switch_first_update<W: StationSwitchWorld>(world: &mut W, actor: ActorIndex) {
    bind_station_switch(world, actor, STATION_UNLOCKED_IOH);
}

/// The request to open is passed on to the station's door; the library answers the rest.
#[doc(alias = "func_80800000_chhagstraindoorswitch")]
pub fn ioh_switch_on_message<W: StationSwitchWorld>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    argument: i32,
) -> i32 {
    if message == door::messages::OPEN {
        world.send_to_actor_id(IOH_DOOR, door::messages::OPEN, 0);
        return 1;
    }
    switch::on_message::<W, Switch>(world, actor, message, argument)
}

// -- Witchyworld -------------------------------------------------------------------------------

/// The descriptor of Witchyworld's station door (`chghostdoor_entrypoint_0`).
#[doc(alias = "chghostdoor_entrypoint_0")]
pub fn ww_door_info<W: StationDoorServices>() -> ActorInfo<W> {
    library_door_info(ww_door_first_update::<W>, ww_door_on_message::<W>)
}

/// Witchyworld's station door: a leaf that slides along its yaw; the second leaf has the
/// sounds. Once the station is unlocked, the door goes.
#[doc(alias = "func_80800018_chghostdoor")]
pub fn ww_door_first_update<W: StationDoorServices>(world: &mut W, actor: ActorIndex) {
    let yaw = world.actors().get(actor).rotation.y;
    let yaw = place_leaf(world, actor, yaw);
    let start = door::make_sliding(
        world,
        actor,
        yaw,
        SIDEWAYS_PITCH,
        WW_SLIDE,
        DoorOptions::KEEPS_FLAG,
        Some(STATION_UNLOCKED_WW),
    );
    if start.exists() {
        door::set_move_time(world, actor, WW_MOVE_SECONDS);
        door::set_open_delay(world, actor, WW_OPEN_DELAY);
        if is_second_leaf(world, actor) {
            door::use_sound_preset(world, actor, WW_SOUND_PRESET);
        }
    }
    if world.progress_flag(STATION_UNLOCKED_WW) {
        mark_for_deletion(world, actor);
    }
}

/// The activation gives the leaf its model, with the animation asset its marker holds, and the
/// library answers; the opened door goes and answers 1; the library answers the rest.
#[doc(alias = "func_808000F4_chghostdoor")]
pub fn ww_door_on_message<W: StationDoorServices>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    argument: i32,
) -> i32 {
    match message {
        Message::ACTIVATED => {
            let marker = world
                .actors()
                .get(actor)
                .marker
                .expect("the door has a marker");
            let animation = world.markers().get(marker).animation;
            set_leaf_model(world, actor, &WW_LEAVES, animation);
        }
        Message::DOOR_OPENED => {
            mark_for_deletion(world, actor);
            return 1;
        }
        _ => {}
    }
    door::on_message(world, actor, message, argument)
}

/// The descriptor of Witchyworld's station switch (`chghostdoor_entrypoint_1`).
#[doc(alias = "chghostdoor_entrypoint_1")]
pub fn ww_switch_info<W: StationSwitchWorld>() -> ActorInfo<W> {
    station_switch_info(ww_switch_first_update::<W>, ww_switch_on_message::<W>)
}

/// The switch is bound to the station's flag.
#[doc(alias = "func_80800190_chghostdoor")]
pub fn ww_switch_first_update<W: StationSwitchWorld>(world: &mut W, actor: ActorIndex) {
    bind_station_switch(world, actor, STATION_UNLOCKED_WW);
}

/// The request to open takes the camera's shot of the switch and is passed on to the station's
/// door; the library answers the rest.
#[doc(alias = "func_808001BC_chghostdoor")]
pub fn ww_switch_on_message<W: StationSwitchWorld>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    argument: i32,
) -> i32 {
    if message != door::messages::OPEN {
        return switch::on_message::<W, Switch>(world, actor, message, argument);
    }
    let marker = world.actors().get(actor).marker;
    world.enter_pod_with_node_camera(marker, None, WW_SHOT, WW_SHOT_FLAGS);
    world.send_to_actor_id(WW_DOOR, door::messages::OPEN, 0);
    1
}

// -- Grunty Industries -------------------------------------------------------------------------

/// The descriptor of Grunty Industries' station door (`chfactorystationdoors_entrypoint_0`): its
/// own update, draw and hooks.
#[doc(alias = "chfactorystationdoors_entrypoint_0")]
pub fn gi_door_info<W: StationDoorServices>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(gi_door_update::<W> as ActorHook<W>),
        draw: Some(gi_door_draw::<W> as DrawHook<W>),
        first_update: Some(gi_door_first_update::<W> as ActorHook<W>),
        on_message: Some(gi_door_on_message::<W> as MessageHook<W>),
        ..ActorInfo::default()
    }
}

/// Unless the station's cutscene runs, the door goes once the station is unlocked and stands
/// closed before.
#[doc(alias = "func_80800000_chfactorystationdoors")]
pub fn gi_door_first_update<W: StationDoorServices>(world: &mut W, actor: ActorIndex) {
    if world.cutscene_runs(GI_CUTSCENE) {
        return;
    }
    if world.progress_flag(STATION_UNLOCKED_GI) {
        mark_for_deletion(world, actor);
    } else {
        start_animation(world, actor, GI_CLOSED);
    }
}

/// A closed or open door is inactive; a rising one rises with its loop over the seconds of its
/// timer, by its model's height, and is open with a sound when the timer runs out.
#[doc(alias = "func_80800054_chfactorystationdoors")]
pub fn gi_door_update<W: StationDoorServices>(world: &mut W, actor: ActorIndex) {
    match door::run::kind_state(world, actor) {
        GI_CLOSED | GI_OPEN => world.actors_mut().get_mut(actor).set_active(false),
        GI_RISING => {
            let position = world.actors().get(actor).position;
            let sounds = world.content().interactables.station_doors;
            if step_actor_timer_or_expire(world, actor) {
                stop_loop_sound(world, actor);
                play_one_shot(world, actor, Some(&position), sounds.gi_stop);
                start_animation(world, actor, GI_OPEN);
            } else {
                update_loop_sound(world, actor, &position, true, sounds.gi_rise_loop);
            }
            let timer = world.actors().get(actor).timer;
            let rise = world.scaled_model_height(actor) * GI_RISE_PER_HEIGHT;
            let closed = local::<W, GiStationDoor>(world, actor).closed_height;
            world.actors_mut().get_mut(actor).position.y =
                closed + remap_clamped(timer, GI_RISE_SECONDS, 0.0, 0.0, rise);
        }
        _ => {}
    }
}

/// The door is drawn stretched.
#[doc(alias = "func_80800158_chfactorystationdoors")]
pub fn gi_door_draw<W: StationDoorServices>(
    world: &mut W,
    actor: ActorIndex,
    list: &mut DisplayList,
) {
    let (x, y, z) = GI_EXTRA_SCALE;
    world.set_extra_scale(x, y, z);
    world.standard_draw(actor, list);
}

/// The map's message while the station's cutscene runs starts the rise, and the leaf at a quarter
/// turn takes the camera's shot; answered 1. Anything else is answered 0.
#[doc(alias = "func_8080019C_chfactorystationdoors")]
pub fn gi_door_on_message<W: StationDoorServices>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    _argument: i32,
) -> i32 {
    if message != Message::MAP_LOADED || !world.cutscene_runs(GI_CUTSCENE) {
        return 0;
    }
    let this = world.actors().get(actor);
    let (height, yaw, marker) = (this.position.y, this.rotation.y, this.marker);
    local_mut::<W, GiStationDoor>(world, actor).closed_height = height;
    start_animation(world, actor, GI_RISING);
    world.actors_mut().get_mut(actor).timer = GI_RISE_SECONDS;
    if yaw == GI_SHOT_YAW {
        world.main_enter_pod_with_node_camera(marker, None, GI_SHOT, GI_SHOT_FLAGS);
    }
    1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_second_leaf_has_the_first_model() {
        assert_eq!(TDL_LEAVES.of(true), 0x949);
        assert_eq!(TDL_LEAVES.of(false), 0x94A);
        assert_eq!(IOH_LEAVES.of(true), 0x94F);
        assert_eq!(WW_LEAVES.of(false), 0x783);
    }

    #[test]
    fn the_descriptors_lie_in_their_overlays() {
        let offsets = [
            TDL_DOOR_DATA,
            TDL_SWITCH_DATA,
            HFP_DOOR_DATA,
            HFP_SWITCH_DATA,
            IOH_DOOR_DATA,
            IOH_SWITCH_DATA,
            WW_DOOR_DATA,
            WW_SWITCH_DATA,
            GI_DOOR_DATA,
        ]
        .map(|data| (data.overlay.0, data.offset));
        assert_eq!(
            offsets,
            [
                (520, 0x1D0),
                (521, 0x80),
                (473, 0xF0),
                (484, 0x80),
                (501, 0x150),
                (502, 0x80),
                (251, 0x220),
                (251, 0x268),
                (593, 0x268),
            ]
        );
    }
}
