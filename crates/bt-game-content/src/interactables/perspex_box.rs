//! The perspex box and the switch that shatters it (TUs `ch/perspexbox.c` and
//! `ch/perspexboxswit.c`, overlays `chperspexbox` and `chperspexboxswitch`, 2 and 3 functions): a
//! glass box that shatters when told to, and the switch that tells every one of them.
//!
//! - The **box** (actor 0x4C0) answers the message 7: glass particles, a smashing sound, the music
//!   cue 0x18 if its track is free, and the box is gone.
//! - The **switch** (actor 0x4C1) is a [`LinkedSwitch`] member: the library's switch on the flag
//!   0x43A that only Banjo and Banjo-Kazooie press (the transformations 0x201), which tells every
//!   perspex box and starts the camera's shot of node 0xE; its first update also puts it on the
//!   floor.
//!
//! | Original | Rust |
//! |---|---|
//! | `func_80800000_chperspexbox` | [`box_on_message`] |
//! | `chperspexbox_entrypoint_0` | [`box_info`], [`box_entry`] |
//! | `func_80800080_chperspexboxswitch` | [`switch_first_update`] |
//! | `func_80800000_chperspexboxswitch` | [`switch_on_message`] |
//! | `chperspexboxswitch_entrypoint_0` | [`switch_info`], [`switch_entry`] |
//!
//! # Equivalence decisions
//!
//! - **\[D\] The switch's press arm is the linked switch's.** The original sends the message to
//!   the boxes, starts the shot and calls the library for the press, and calls it with `msg | 0`
//!   for everything else: [`on_message_linked`] with the shot and the library after it.
//! - **The standard slots.** The descriptors' other slots hold the framework's functions (the
//!   switch's also the library's update and press table); the kinds set only their own hooks.

use crate::interactables::kind_data;
use crate::interactables::switch::{
    self, LinkedSwitch, NodeShot, Switch, SwitchServices, SwitchWorld, bind_linked, messages,
    on_message_linked,
};
use crate::kind::{ActorInfo, KindEntry};
use crate::state::ContentWorld;
use bt_core::math::vec3::Vec3;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::kind::ActorId;
use bt_game_core::actors::framework::messages::Message;
use bt_game_core::actors::framework::world::{ActorWorld, ParticleScriptRef, SoundScriptRef};
use bt_game_core::actors::player::TransformationMask;
use bt_game_core::subsystems::camera::pod::PodFlags;
use bt_game_core::subsystems::progress::GameFlag;
use bt_render::particles::manager::EmitterId;

/// The overlays' places in the overlay table and where the descriptors lie in them
/// (`D_80800138_chperspexbox`, `D_808000D0_chperspexboxswitch`).
const BOX_OVERLAY: u16 = 530;
const SWITCH_OVERLAY: u16 = 531;
const BOX_DESCRIPTOR: u32 = 0x8080_0138;
const SWITCH_DESCRIPTOR: u32 = 0x8080_00D0;

/// The actor ids the kinds are registered under.
pub const PERSPEX_BOX: ActorId = ActorId(0x4C0);
pub const PERSPEX_BOX_SWITCH: ActorId = ActorId(0x4C1);

/// The music cue the shattering starts, if its track is free.
const SHATTER_TRACK: i32 = 0x18;

/// What the switch binds and sends: the flag, the transformations that press it (Banjo, and
/// Banjo with Kazooie), the shatter message to every box and the shot's node.
const LINK: LinkedSwitch = LinkedSwitch {
    flag: GameFlag(0x43A),
    pressers: Some(TransformationMask(0x201)),
    deactivates_when_pressed: true,
    target: PERSPEX_BOX,
    on_pressed: messages::SWITCH_PRESSED,
    on_released: None,
    shot: Some(NodeShot {
        node: 0xE,
        flags: PodFlags(0x10),
    }),
    library_on_press: true,
};

/// The perspex box's ROM content.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PerspexBoxData {
    /// `D_80800090_chperspexbox`: the glass particles.
    pub glass: ParticleScriptRef,
    /// `D_80800124_chperspexbox`: the smashing sound.
    pub smash: SoundScriptRef,
}

/// What the box and its switch ask of the game outside the content, one method per original
/// callee that is not reached directly (rule 19a: decided by the bound of the port item).
pub trait PerspexBoxServices: ActorWorld + ContentWorld {
    /// `func_800BABB8`: runs a particle script (`particles::script::run_script`).
    fn run_particle_script(
        &mut self,
        emitter: EmitterId,
        position: Option<&Vec3>,
        point: Option<&Vec3>,
        scale: f32,
        script: ParticleScriptRef,
    ) -> EmitterId;

    /// `_subaddieaudioquick_entrypoint_2`: plays a one-shot sound of an actor at a position
    /// (`effects::audio::play_one_shot`).
    fn play_one_shot(&mut self, actor: ActorIndex, position: &Vec3, sound: SoundScriptRef);

    /// `func_800FC6B0`: starts a music track if it is free (`MusicState::start_track_if_free`;
    /// it takes the music environment, so it is a service).
    fn start_track_if_free(&mut self, track: i32);
}

/// What the box's switch asks of the game outside the content, on top of the switch library's.
pub trait PerspexBoxSwitchServices: SwitchServices {
    /// `func_80104E78`: puts the actor on the floor below it (`floor::probe_floor`; bound
    /// `ActorWorld + SpatialWorld`).
    fn probe_floor(&mut self, actor: ActorIndex) -> bool;
}

/// What the kinds together need of the world: the services of the box and of its switch.
pub trait PerspexBoxWorld: PerspexBoxServices + PerspexBoxSwitchServices + SwitchWorld {}

impl<W: PerspexBoxServices + PerspexBoxSwitchServices + SwitchWorld> PerspexBoxWorld for W {}

/// The kinds of the module with the actor id each is registered under.
pub fn perspex_box_kinds<W: PerspexBoxWorld>() -> Vec<(ActorId, KindEntry<W>)> {
    vec![
        (PERSPEX_BOX, box_entry::<W>()),
        (PERSPEX_BOX_SWITCH, switch_entry::<W>()),
    ]
}

/// The box's entry for the registry.
pub fn box_entry<W: PerspexBoxWorld>() -> KindEntry<W> {
    KindEntry {
        data: kind_data(BOX_OVERLAY, BOX_DESCRIPTOR),
        info: box_info::<W>,
    }
}

/// The switch's entry for the registry.
pub fn switch_entry<W: PerspexBoxWorld>() -> KindEntry<W> {
    KindEntry {
        data: kind_data(SWITCH_OVERLAY, SWITCH_DESCRIPTOR),
        info: switch_info::<W>,
    }
}

/// The descriptor of the box (`chperspexbox_entrypoint_0`).
#[doc(alias = "chperspexbox_entrypoint_0")]
pub fn box_info<W: PerspexBoxServices>() -> ActorInfo<W> {
    ActorInfo {
        on_message: Some(box_on_message::<W>),
        ..ActorInfo::default()
    }
}

/// The descriptor of the switch (`chperspexboxswitch_entrypoint_0`).
#[doc(alias = "chperspexboxswitch_entrypoint_0")]
pub fn switch_info<W: PerspexBoxSwitchServices + SwitchWorld>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(switch::update::<W, Switch>),
        first_update: Some(switch_first_update::<W>),
        on_message: Some(switch_on_message::<W>),
        ..ActorInfo::default()
    }
}

/// The box's message hook (`func_80800000_chperspexbox`): the message 7 shatters the box with
/// glass particles, a sound and the music cue, and deletes it; it answers 1. Every other message
/// is 0.
#[doc(alias = "func_80800000_chperspexbox")]
pub fn box_on_message<W: PerspexBoxServices>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    _argument: i32,
) -> i32 {
    if message != messages::SWITCH_PRESSED {
        return 0;
    }
    let (position, scale) = {
        let this = world.actors().get(actor);
        (this.position, this.scale)
    };
    let data = world.content().interactables.perspex_box;
    world.run_particle_script(
        EmitterId::default(),
        Some(&position),
        Some(&position),
        scale,
        data.glass,
    );
    world.play_one_shot(actor, &position, data.smash);
    world.start_track_if_free(SHATTER_TRACK);
    world.framework_mut().mark_for_deletion(actor);
    1
}

/// The switch's first update (`func_80800080_chperspexboxswitch`): binds the flag, the pressers
/// and the deactivation, then puts the switch on the floor.
#[doc(alias = "func_80800080_chperspexboxswitch")]
pub fn switch_first_update<W: PerspexBoxSwitchServices + SwitchWorld>(
    world: &mut W,
    actor: ActorIndex,
) {
    bind_linked::<W, Switch>(world, actor, &LINK);
    world.probe_floor(actor);
}

/// The switch's message hook (`func_80800000_chperspexboxswitch`): the press tells every box, starts
/// the shot and goes on to the library; the other messages are the library's.
#[doc(alias = "func_80800000_chperspexboxswitch")]
pub fn switch_on_message<W: PerspexBoxSwitchServices + SwitchWorld>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    argument: i32,
) -> i32 {
    on_message_linked::<W, Switch>(world, actor, message, argument, &LINK)
}
