//! `subsystems::cutscene::intro::camera` (TU `ch/intro/cam.c`, overlay `chintrocam`): the camera actor of the story
//! cutscenes (the intro, the drill, Bottles' and Jingaling's scenes and others). Its first update stores the current
//! map as the actor's kind value and enters the camera pod with a node camera whose node is the actor's yaw; every
//! frame it fires the sound cues that the map lists, each when the node camera has passed the cue's time.
//!
//! # What is ported
//!
//! The five functions of the TU (`l2/ticker.md` C94 to C98): the first update, the empty on-remove hook, the update
//! with its cue lists, the message hook (which answers 0) and the descriptor. The two eight-byte jump stubs of the
//! overlay's entry points are not functions of the port.
//!
//! # Equivalence decisions
//!
//! - **The cue lists** are code ([`camera_cues`]): the original compares the kind value with a literal per case and
//!   checks the cues of the case one after the other. Each check calls [`CameraServices::node_camera_passed`] once,
//!   in the original's order, so a repeated time (two cues at 4200.0) is two calls, as in the original.
//! - **The map 0x196** runs its one cue and then falls into the empty case of 0x17E and 0x199: a list of one cue;
//!   those two maps and every map without a case have an empty list.
//! - **The marker** of the actor is passed on as it stands; an actor without one panics ("intro camera without a
//!   marker"): the original passes the word on (glitch candidate; the actor of a cutscene always has a marker).

use crate::actors::framework::array::ActorIndex;
use crate::actors::framework::kind::ActorInfo;
use crate::actors::framework::markers::MarkerId;
use crate::actors::framework::messages::Message;
use crate::actors::framework::world::ActorWorld;
use crate::subsystems::camera::pod::PodFlags;
use crate::subsystems::cutscene::intro::cue_drivers::AudioTarget;
use crate::subsystems::effects::ambient_kit::{kind_value, set_kind_value};
use crate::world::manager::MapId;
use bt_core::math::float::truncate_to_i32;

/// The pod flags of the camera's sequence (`0x6822`).
const POD_FLAGS: PodFlags = PodFlags(0x6822);

/// T28. A sound cue of a map: it fires once the node camera has passed `time`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CameraCue {
    /// The camera time from which the cue fires.
    pub time: f32,
    /// The sound cue (the argument of `indrv_audio_entrypoint_0`).
    pub cue: i32,
}

/// What the camera actor asks of the rest of the game, one method per original callee that the oracle replaces by
/// a stub.
pub trait CameraServices {
    /// `func_800EA05C`: the map the world is in.
    fn current_map(&mut self) -> MapId;
    /// `_capod_entrypoint_13(marker, 0, node, flags)`: enters the pod with a node camera for the main player.
    fn enter_pod_with_node_camera(
        &mut self,
        track: Option<MarkerId>,
        target: Option<MarkerId>,
        node: i32,
        flags: PodFlags,
    );
    /// `_capod_entrypoint_17`: whether the running node camera has passed a time.
    fn node_camera_passed(&mut self, time: f32) -> bool;
    /// `_indrv_audio_entrypoint_0`: plays a sound cue at a marker.
    fn cue_audio(&mut self, marker: MarkerId, cue: i32, target: AudioTarget);
}

/// What the camera actor's functions need of the world.
pub trait CameraBounds: ActorWorld + CameraServices {}

impl<W> CameraBounds for W where W: ActorWorld + CameraServices {}

/// A list of cues as a static slice (struct literals, so that the slice is promoted to a static).
macro_rules! cues {
    ($(($time:expr, $cue:expr)),* $(,)?) => {
        &[$(CameraCue { time: $time, cue: $cue }),*]
    };
}

/// The sound cues of a map, in the order the original checks them (`func_8080005C_chintrocam`); a map without a
/// case has none.
pub fn camera_cues(map: u32) -> &'static [CameraCue] {
    match map {
        0xA1 => cues![(1.0, 0x5D)],
        0xA2 => cues![(1.0, 0x5D), (1400.0, 0x24)],
        0xA3 => cues![(1.0, 0x5D), (1.0, 0x25), (2300.0, 0x28), (2800.0, 0x2A),],
        0xA4 => cues![(1.0, 0x5D), (4200.0, 0x68), (4200.0, 0x69), (4195.0, 0x6A),],
        0xA5 => cues![(1.0, 0x5D), (550.0, 0x56)],
        0xA6 => cues![(1.0, 0x5D), (3085.0, 0x2F), (3200.0, 0x31), (3400.0, 0x32),],
        0xA9 => cues![(1.0, 0x63)],
        0xAC => cues![
            (2100.0, 0x5E),
            (2640.0, 0x5F),
            (2640.0, 0x60),
            (2640.0, 0x61),
            (2650.0, 0x62),
        ],
        0x18E => cues![(1000.0, 0x6B)],
        0x18C => cues![
            (1.0, 0x6C),
            (2900.0, 0x6D),
            (9250.0, 0x6E),
            (9250.0, 0x6F),
            (9450.0, 0x75),
            (9450.0, 0x76),
        ],
        0x18F => cues![(1.0, 0x70), (830.0, 0x71)],
        0x190 => cues![(1.0, 0x72)],
        0x194 => cues![
            (3500.0, 0x70),
            (3500.0, 0x6E),
            (3500.0, 0x6F),
            (4200.0, 0x75),
            (4220.0, 0x76),
        ],
        0x197 => cues![(1.0, 0x70), (1.0, 0x6E), (625.0, 0x71)],
        0x198 => cues![(1.0, 0x71), (320.0, 0x6E)],
        0x195 => cues![
            (2900.0, 0x70),
            (2900.0, 0x6E),
            (2930.0, 0x6F),
            (2950.0, 0x75),
            (2970.0, 0x76),
        ],
        0x193 => cues![(150.0, 0x73), (150.0, 0x74)],
        0x196 => cues![(4800.0, 0xAD)],
        _ => cues![],
    }
}

/// The marker of the actor.
fn marker_of<W: ActorWorld>(world: &W, actor: ActorIndex) -> MarkerId {
    world
        .actors()
        .get(actor)
        .marker
        .expect("intro camera without a marker")
}

/// The first update (`func_80800000_chintrocam`): stores the current map's low nine bits as the kind value and
/// enters the pod with a node camera for the actor's marker; the node is the actor's yaw as an integer.
#[doc(alias = "func_80800000_chintrocam")]
pub fn intro_camera_first_update<W: CameraBounds>(world: &mut W, actor: ActorIndex) {
    let map = world.current_map();
    set_kind_value(world.actors_mut().get_mut(actor), u32::from(map.0));
    let this = world.actors().get(actor);
    let marker = this.marker;
    let node = truncate_to_i32(this.rotation.y);
    world.enter_pod_with_node_camera(marker, None, node, POD_FLAGS);
}

/// The on-remove hook (`func_80800054_chintrocam`): empty.
#[doc(alias = "func_80800054_chintrocam")]
pub fn intro_camera_on_remove<W: CameraBounds>(_world: &mut W, _actor: ActorIndex) {}

/// The update (`func_8080005C_chintrocam`): fires the cues of the actor's map that the node camera has passed.
#[doc(alias = "func_8080005C_chintrocam")]
pub fn intro_camera_update<W: CameraBounds>(world: &mut W, actor: ActorIndex) {
    let map = kind_value(world.actors().get(actor));
    let cues = camera_cues(map);
    if cues.is_empty() {
        return;
    }
    let marker = marker_of(world, actor);
    for cue in cues {
        if world.node_camera_passed(cue.time) {
            world.cue_audio(marker, cue.cue, AudioTarget::FLAT);
        }
    }
}

/// The message hook (`func_808008EC_chintrocam`): handles nothing and answers 0.
#[doc(alias = "func_808008EC_chintrocam")]
pub fn intro_camera_on_message<W: CameraBounds>(
    _world: &mut W,
    _actor: ActorIndex,
    _message: Message,
    _argument: i32,
) -> i32 {
    0
}

/// The kind's hooks (`chintrocam_entrypoint_0`): the update, the removal, the first update and the message hook;
/// the rest of the descriptor is initialised data of the build.
#[doc(alias = "chintrocam_entrypoint_0")]
#[doc(alias = "_chintrocam_entrypoint_0")]
pub fn intro_camera_entry<W: CameraBounds>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(intro_camera_update::<W>),
        on_remove: Some(intro_camera_on_remove::<W>),
        first_update: Some(intro_camera_first_update::<W>),
        on_message: Some(intro_camera_on_message::<W>),
        ..ActorInfo::default()
    }
}

#[cfg(test)]
mod tests;
