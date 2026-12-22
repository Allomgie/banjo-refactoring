//! Grunty Industries' main entrance (`overlays/ch/factory/maindoor.c`, overlay
//! `chfactorymaindoor`): the big door that rises once both entrance switches are pressed, with
//! the camera and sounds, and sets the flag that says the entrance is open; the entrance
//! switches; and a third switch that starts a cutscene.
//!
//! The door runs its own state machine over the actor's state number ([`MAIN_CLOSED`],
//! [`MAIN_RISING`], [`MAIN_OPEN`]); its timer is how far it has to rise, in seconds counting
//! down.
//!
//! | Original | Rust |
//! |---|---|
//! | `chfactorymaindoor_entrypoint_0` | [`main_door_info`] |
//! | `func_80800000_chfactorymaindoor` | [`main_door_first_update`] |
//! | `func_80800078_chfactorymaindoor` | [`main_door_update`] |
//! | `func_808001F0_chfactorymaindoor` | [`main_door_on_message`] |
//! | `chfactorymaindoor_entrypoint_1` | [`entrance_switch_info`] |
//! | `func_80800344_chfactorymaindoor` | [`entrance_switch_first_update`] |
//! | `func_808003A8_chfactorymaindoor` | [`entrance_switch_on_message`] |
//! | `chfactorymaindoor_entrypoint_2` | [`cutscene_switch_info`] |
//! | `func_8080041C_chfactorymaindoor` | [`cutscene_switch_first_update`] |
//! | `func_8080043C_chfactorymaindoor` | [`cutscene_switch_on_message`] |
//!
//! - **\[D\] The cutscene switch has no `return`** in the original (the library's reply stays in
//!   the register): the port returns the library's reply.

use super::door::DoorWorld;
use super::kind_data;
use super::switch::{self, Switch, SwitchServices, SwitchWorld};
use crate::kind::{ActorInfo, KindEntry, KindState, local, local_mut};
use crate::state::ContentWorld;
use bt_core::math::scalar::remap_clamped;
use bt_game_core::actors::framework::ActorIndex;
use bt_game_core::actors::framework::animation::playback::{AnimationIndex, start_animation};
use bt_game_core::actors::framework::kind::{ActorHook, ActorId, KindDataRef, MessageHook};
use bt_game_core::actors::framework::kit::audio::{
    SoundDesc, play_one_shot, stop_loop_sound, update_loop_sound,
};
use bt_game_core::actors::framework::messages::Message;
use bt_game_core::actors::player::TransformationMask;
use bt_game_core::subsystems::camera::pod::PodFlags;
use bt_game_core::subsystems::progress::GameFlag;
use bt_game_core::world::manager::{ManagerWorld, MapId};
use bt_game_core::world::transit::ReturnPoint;

/// The overlay `chfactorymaindoor`'s place in the overlay table.
pub const OVERLAY: u16 = 588;
/// Where the descriptors lie: `D_808004D4`, `D_8080051C` and `D_80800564` of
/// `chfactorymaindoor`.
pub const MAIN_DOOR_DATA: KindDataRef = kind_data(OVERLAY, 0x8080_04D4);
pub const ENTRANCE_SWITCH_DATA: KindDataRef = kind_data(OVERLAY, 0x8080_051C);
pub const CUTSCENE_SWITCH_DATA: KindDataRef = kind_data(OVERLAY, 0x8080_0564);
/// The actor ids of the door, the entrance switches and the cutscene switch.
pub const MAIN_DOOR: ActorId = ActorId(0x3F8);
pub const ENTRANCE_SWITCH: ActorId = ActorId(0x3F9);
pub const CUTSCENE_SWITCH: ActorId = ActorId(0x4DA);

/// What the door asks of the game besides the door library's bundle: one method per callee whose
/// port item's bound lies outside it (rule 19a).
pub trait MainDoorServices: DoorWorld + ManagerWorld {
    /// The height of the actor's model, scaled (`func_80103EF4`; `scaled_model_height`,
    /// `ActorWorld + ModelWorld`).
    fn scaled_model_height(&mut self, actor: ActorIndex) -> f32;

    /// Replaces a return point (`func_8009EC88`; `Transit::replace_return_point`, bound
    /// `TransitState`).
    fn replace_return_point(&mut self, old: ReturnPoint, new: ReturnPoint) -> bool;
}

/// What the switches ask of the game besides the switch library's services.
pub trait EntranceSwitchesServices: SwitchServices + ContentWorld {
    /// Gives an actor a model and an animation asset, releasing what the old model had
    /// (`func_80103140`; `model::set_model`, `ResourceWorld`).
    fn set_model(&mut self, actor: ActorIndex, model: u16, animation: u16) -> u16;

    /// Starts a cutscene (`_glcutDll_entrypoint_6`; `cutscene::director::start_cutscene`, bound
    /// `DirectorBounds`).
    fn start_cutscene(&mut self, cutscene_map: MapId, cutscene: i32);
}

/// The switches' world: the switch library's and the services.
pub trait EntranceSwitchesWorld: EntranceSwitchesServices + SwitchWorld {}

impl<W: EntranceSwitchesServices + SwitchWorld> EntranceSwitchesWorld for W {}

/// The door's states: closed, rising, open (the animations the door starts are numbered like the
/// states).
pub const MAIN_CLOSED: AnimationIndex = AnimationIndex(1);
pub const MAIN_RISING: AnimationIndex = AnimationIndex(2);
pub const MAIN_OPEN: AnimationIndex = AnimationIndex(3);

/// The flag that says the entrance is open, and the entrance switches' two flags.
const ENTRANCE_OPEN: GameFlag = GameFlag(0x1AB);
const FIRST_SWITCH_FLAG: GameFlag = GameFlag(0xA00);
const SECOND_SWITCH_FLAG: GameFlag = GameFlag(0xA01);
/// The cutscene switch's flag.
const CUTSCENE_SWITCH_FLAG: GameFlag = GameFlag(0x188);
/// How far the open door has risen, in units of its model's height.
const RISE: f32 = 0.8;
/// The seconds the door takes to rise: the timer's start value.
const RISE_SECONDS: f32 = 8.0;
/// The maps: the inside of the factory and the entrance's two sides.
const INSIDE_MAP: MapId = MapId(0x101);
const OUTSIDE_MAP: MapId = MapId(0x100);
const STATION_MAP: MapId = MapId(0x102);
/// The return point the rise replaces, and the one it puts in its place.
const STATION_RETURN: ReturnPoint = ReturnPoint {
    map: STATION_MAP,
    entrance: 2,
};
const OUTSIDE_RETURN: ReturnPoint = ReturnPoint {
    map: OUTSIDE_MAP,
    entrance: 9,
};
/// The camera: the node and the pod's flags of the shot that starts the rise.
const RISE_NODE: i32 = 4;
const RISE_POD_FLAGS: PodFlags = PodFlags(0x830);
/// The cutscene of the map that raises the door (the message's argument), the shot it starts, the
/// fraction of the rise it has reached, and the pod's flags.
const MAP_CUTSCENE: i32 = 0x43;
const MAP_CUTSCENE_NODE: i32 = 3;
const MAP_CUTSCENE_FRACTION: f32 = 0.4;
const MAP_CUTSCENE_POD_FLAGS: PodFlags = PodFlags(0x2910);
/// The same for the activation inside the factory.
const ACTIVATION_NODE: i32 = 29;
const ACTIVATION_FRACTION: f32 = 0.66;
const ACTIVATION_POD_FLAGS: PodFlags = PodFlags(0x2810);
/// The shot whose end starts the cutscene of the outside map, and that cutscene.
const END_SHOT: i32 = 4;
const SHOT_END_CUTSCENE: i32 = 0x43;
/// The entrance switches: the variant of the second, their pressers, and the second's model.
const SECOND_SWITCH_VARIANT: u32 = 0x32;
const FIRST_SWITCH_PRESSERS: TransformationMask = TransformationMask(0x400);
const SECOND_SWITCH_PRESSERS: TransformationMask = TransformationMask(0x200);
const SECOND_SWITCH_MODEL: u16 = 0x7B8;
/// The cutscene the cutscene switch starts.
const SWITCH_CUTSCENE: i32 = 0x86;

/// The main door's local block: the height of the door as it was placed (word 7 of the actor's
/// words, +0x1C of the block). The actor's timer is the seconds the door has still to rise.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MainDoor {
    /// +0x1C. The height of the door's position when the first update ended (raised, when the
    /// entrance is open).
    pub closed_height: f32,
}

impl KindState for MainDoor {}

/// The main entrance's ROM content.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MainEntranceData {
    /// `D_808004C0_chfactorymaindoor`: the loop sound while the door rises.
    pub rising_loop: SoundDesc,
    /// `D_808004CC_chfactorymaindoor`: the sound when it has risen.
    pub risen_sound: SoundDesc,
}

/// The kinds of the module with the actor id each is registered under.
pub fn main_entrance_kinds<W: MainDoorServices + EntranceSwitchesWorld>()
-> Vec<(ActorId, KindEntry<W>)> {
    vec![
        (
            MAIN_DOOR,
            KindEntry {
                data: MAIN_DOOR_DATA,
                info: main_door_info::<W>,
            },
        ),
        (
            ENTRANCE_SWITCH,
            KindEntry {
                data: ENTRANCE_SWITCH_DATA,
                info: entrance_switch_info::<W>,
            },
        ),
        (
            CUTSCENE_SWITCH,
            KindEntry {
                data: CUTSCENE_SWITCH_DATA,
                info: cutscene_switch_info::<W>,
            },
        ),
    ]
}

/// The descriptor of the main door (`chfactorymaindoor_entrypoint_0`).
#[doc(alias = "chfactorymaindoor_entrypoint_0")]
pub fn main_door_info<W: MainDoorServices>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(main_door_update::<W> as ActorHook<W>),
        first_update: Some(main_door_first_update::<W> as ActorHook<W>),
        on_message: Some(main_door_on_message::<W> as MessageHook<W>),
        ..ActorInfo::default()
    }
}

/// The descriptor of the entrance switches (`chfactorymaindoor_entrypoint_1`).
#[doc(alias = "chfactorymaindoor_entrypoint_1")]
pub fn entrance_switch_info<W: EntranceSwitchesWorld>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(switch::update::<W, Switch> as ActorHook<W>),
        first_update: Some(entrance_switch_first_update::<W> as ActorHook<W>),
        on_message: Some(entrance_switch_on_message::<W> as MessageHook<W>),
        ..ActorInfo::default()
    }
}

/// The descriptor of the cutscene switch (`chfactorymaindoor_entrypoint_2`): the pounded switch.
#[doc(alias = "chfactorymaindoor_entrypoint_2")]
pub fn cutscene_switch_info<W: EntranceSwitchesWorld>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(switch::update_pounded::<W, Switch> as ActorHook<W>),
        first_update: Some(cutscene_switch_first_update::<W> as ActorHook<W>),
        on_message: Some(cutscene_switch_on_message::<W> as MessageHook<W>),
        ..ActorInfo::default()
    }
}

/// The door's state number.
fn state_of<W: MainDoorServices>(world: &W, actor: ActorIndex) -> AnimationIndex {
    AnimationIndex(world.actors().get(actor).territory.kind_state())
}

/// The height of the door at a fraction of its rise: the door's model height, scaled, by the
/// fraction.
fn rise_to<W: MainDoorServices>(world: &mut W, actor: ActorIndex, fraction: f32) {
    let height = world.scaled_model_height(actor) * fraction;
    let closed = local::<W, MainDoor>(world, actor).closed_height;
    world.actors_mut().get_mut(actor).position.y = closed + height;
}

/// Where the timer stands when the door has risen to a fraction of its way.
fn timer_at(fraction: f32) -> f32 {
    remap_clamped(fraction, 0.0, 1.0, RISE_SECONDS, 0.0)
}

/// With the entrance open the door starts raised; otherwise its timer is set to the seconds of
/// the rise. Either way the height it keeps is the one it has now.
#[doc(alias = "func_80800000_chfactorymaindoor")]
pub fn main_door_first_update<W: MainDoorServices>(world: &mut W, actor: ActorIndex) {
    if world.progress_flag(ENTRANCE_OPEN) {
        start_animation(world, actor, MAIN_OPEN);
        let raise = world.scaled_model_height(actor) * RISE;
        world.actors_mut().get_mut(actor).position.y += raise;
    } else {
        world.actors_mut().get_mut(actor).timer = RISE_SECONDS;
    }
    let height = world.actors().get(actor).position.y;
    local_mut::<W, MainDoor>(world, actor).closed_height = height;
}

/// Closed, the door waits for both switches; then it rises with the camera on it. Rising, it
/// counts its timer down and follows it; risen, it plays its sound and stops the loop. Open, it
/// sets the entrance's flag and goes to sleep.
#[doc(alias = "func_80800078_chfactorymaindoor")]
pub fn main_door_update<W: MainDoorServices>(world: &mut W, actor: ActorIndex) {
    match state_of(world, actor) {
        MAIN_CLOSED => {
            if world.progress_flag(FIRST_SWITCH_FLAG) && world.progress_flag(SECOND_SWITCH_FLAG) {
                world.replace_return_point(STATION_RETURN, OUTSIDE_RETURN);
                start_animation(world, actor, MAIN_RISING);
                let marker = world.actors().get(actor).marker;
                world.main_enter_pod_with_node_camera(marker, marker, RISE_NODE, RISE_POD_FLAGS);
            }
        }
        MAIN_RISING => {
            let mut timer = world.actors().get(actor).timer;
            let risen = world.frame_time().step_timer_or_expire(&mut timer);
            world.actors_mut().get_mut(actor).timer = timer;
            let position = world.actors().get(actor).position;
            if risen {
                start_animation(world, actor, MAIN_OPEN);
                let sound = world.content().interactables.main_entrance.risen_sound;
                play_one_shot(world, actor, Some(&position), sound);
                stop_loop_sound(world, actor);
                rise_to(world, actor, RISE);
            } else {
                let sound = world.content().interactables.main_entrance.rising_loop;
                update_loop_sound(world, actor, &position, true, sound);
                rise_to(
                    world,
                    actor,
                    remap_clamped(timer, RISE_SECONDS, 0.0, 0.0, RISE),
                );
            }
        }
        MAIN_OPEN => {
            world.set_progress_flag(ENTRANCE_OPEN);
            world.actors_mut().get_mut(actor).set_active(false);
        }
        _ => {}
    }
}

/// The map's cutscene, the activation inside the factory and the end of the shot.
#[doc(alias = "func_808001F0_chfactorymaindoor")]
pub fn main_door_on_message<W: MainDoorServices>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    argument: i32,
) -> i32 {
    let marker = world.actors().get(actor).marker;
    match message {
        Message::MAP_LOADED => {
            if argument != MAP_CUTSCENE {
                return 0;
            }
            start_animation(world, actor, MAIN_RISING);
            world.actors_mut().get_mut(actor).timer = timer_at(MAP_CUTSCENE_FRACTION);
            world.main_enter_pod_with_node_camera(
                marker,
                marker,
                MAP_CUTSCENE_NODE,
                MAP_CUTSCENE_POD_FLAGS,
            );
            1
        }
        Message::ACTIVATED => {
            if world.current_map() == INSIDE_MAP && state_of(world, actor) == MAIN_RISING {
                start_animation(world, actor, MAIN_RISING);
                world.actors_mut().get_mut(actor).timer = timer_at(ACTIVATION_FRACTION);
                world.main_enter_pod_with_node_camera(
                    marker,
                    marker,
                    ACTIVATION_NODE,
                    ACTIVATION_POD_FLAGS,
                );
            }
            1
        }
        Message::SHOT_END => {
            if argument == END_SHOT && world.current_map() == INSIDE_MAP {
                world.start_cutscene(OUTSIDE_MAP, SHOT_END_CUTSCENE);
            }
            3
        }
        _ => 0,
    }
}

/// The entrance switch of a variant is bound to its flag and named its pressers: the second
/// (variant 0x32) the flag 0xA01, the first the flag 0xA00.
#[doc(alias = "func_80800344_chfactorymaindoor")]
pub fn entrance_switch_first_update<W: EntranceSwitchesWorld>(world: &mut W, actor: ActorIndex) {
    if world.actors().get(actor).behaviour.placement_value() == SECOND_SWITCH_VARIANT {
        switch::bind_flag::<W, Switch>(world, actor, SECOND_SWITCH_FLAG);
        switch::set_pressers::<W, Switch>(world, actor, SECOND_SWITCH_PRESSERS);
    } else {
        switch::bind_flag::<W, Switch>(world, actor, FIRST_SWITCH_FLAG);
        switch::set_pressers::<W, Switch>(world, actor, FIRST_SWITCH_PRESSERS);
    }
}

/// When the second switch is activated it gets its model, keeping the animation asset of its
/// marker; the library answers.
#[doc(alias = "func_808003A8_chfactorymaindoor")]
pub fn entrance_switch_on_message<W: EntranceSwitchesWorld>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    argument: i32,
) -> i32 {
    if message == Message::ACTIVATED
        && world.actors().get(actor).behaviour.placement_value() == SECOND_SWITCH_VARIANT
    {
        let marker = world
            .actors()
            .get(actor)
            .marker
            .expect("the actor has a marker");
        let animation = world.markers().get(marker).animation;
        world.set_model(actor, SECOND_SWITCH_MODEL, animation);
    }
    switch::on_message::<W, Switch>(world, actor, message, argument)
}

/// The cutscene switch is bound to its flag as a pounded switch.
#[doc(alias = "func_8080041C_chfactorymaindoor")]
pub fn cutscene_switch_first_update<W: EntranceSwitchesWorld>(world: &mut W, actor: ActorIndex) {
    switch::bind_pounded::<W, Switch>(world, actor, CUTSCENE_SWITCH_FLAG);
}

/// The request to open starts the cutscene; the pounded switch's library answers.
#[doc(alias = "func_8080043C_chfactorymaindoor")]
pub fn cutscene_switch_on_message<W: EntranceSwitchesWorld>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    argument: i32,
) -> i32 {
    if message == super::door::messages::OPEN {
        world.start_cutscene(OUTSIDE_MAP, SWITCH_CUTSCENE);
    }
    switch::on_message_pounded::<W, Switch>(world, actor, message, argument)
}
