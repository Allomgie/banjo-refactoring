//! The grille, its switch and the grate of Grunty Industries (TU `ch/factory/linkgrill.c`,
//! overlay `chfactorylinkgrill`, 8 functions): three actors that belong together. A breakable
//! grille falls apart when shot, a floor switch for the flag 0x1D9 tells the grate (actor 0x3FA),
//! and the grate is a turning door that opens with the flag.
//!
//! - The **grille** (0x3E8) takes its number from the props with ids below 1000 that were placed
//!   before it (the four bits of its presentation word, 0 to 15); the progress flag 0x1C0 plus the
//!   number says it was shot. A shot sets the flag, explodes it into skeleton debris, sounds and
//!   bursts; the explosion's own message 0x0F then deletes it.
//! - The **switch** (0x3F1) is a [`LinkedSwitch`] member that tells the grate when it goes down.
//! - The **grate** (0x3FA) is the door library's yaw door, turned by -90 degrees in 1.5 seconds.
//!
//! | Original | Rust |
//! |---|---|
//! | `chfactorylinkgrill_entrypoint_0` | [`grille_info`] |
//! | `func_80800000_chfactorylinkgrill` | [`grille_first_update`] |
//! | `func_8080006C_chfactorylinkgrill` | [`grille_on_message`] |
//! | `func_80800124_chfactorylinkgrill`, `func_80800150_chfactorylinkgrill` | [`switch_first_update`], [`switch_on_message`] |
//! | `chfactorylinkgrill_entrypoint_1` | [`switch_info`] |
//! | `func_808001B0_chfactorylinkgrill` | [`grate_first_update`] |
//! | `chfactorylinkgrill_entrypoint_2` | [`grate_info`] |
//!
//! # Equivalence decisions
//!
//! - **\[D\] The grille's number** is the low four bits of the count (the original stores it in
//!   a four-bit field of the presentation word).
//! - **The standard slots.** The descriptors' other slots hold the framework's functions; the
//!   grille's holds the exploder's clean-up (`_bsbtrot_entrypoint_10`); the kinds set only their
//!   own hooks, as the other switches do.

use crate::interactables::door::{self, DoorOptions, DoorWorld};
use crate::interactables::kind_data;
use crate::interactables::switch::{
    self, LinkedSwitch, Switch, SwitchServices, SwitchWorld, bind_linked, messages,
    on_message_linked,
};
use crate::kind::{ActorInfo, KindEntry};
use crate::state::ContentWorld;
use bt_core::math::vec3::Vec3;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::kind::ActorId;
use bt_game_core::actors::framework::messages::Message;
use bt_game_core::actors::framework::world::{ActorWorld, ParticleScriptRef, SoundScriptRef};
use bt_game_core::subsystems::progress::GameFlag;

/// The overlay `chfactorylinkgrill`'s place in the overlay table.
const OVERLAY: u16 = 587;

/// The actor ids the kinds are registered under and where their descriptors lie
/// (`D_80800250_chfactorylinkgrill`, `D_80800298_chfactorylinkgrill`,
/// `D_808002E0_chfactorylinkgrill`).
pub const GRILLE: ActorId = ActorId(0x3E8);
pub const GRILLE_SWITCH: ActorId = ActorId(0x3F1);
pub const GRATE: ActorId = ActorId(0x3FA);
const GRILLE_DESCRIPTOR: u32 = 0x8080_0250;
const SWITCH_DESCRIPTOR: u32 = 0x8080_0298;
const GRATE_DESCRIPTOR: u32 = 0x8080_02E0;

/// The flag of the switch, which the grate opens with.
const GRATE_FLAG: GameFlag = GameFlag(0x1D9);
/// The first of the sixteen flags that say a grille was shot.
const GRILLE_FLAGS: u16 = 0x1C0;
/// The ids below which the props that number a grille count.
const NUMBERING_ID: i32 = 1000;
/// How many particles the grille bursts into, and their scale.
const BURST_COUNT: i32 = 5;
const BURST_SCALE: f32 = 1.0;

/// What the switch binds and sends: the flag, no particular presser, the message to the grate.
const LINK: LinkedSwitch = LinkedSwitch {
    flag: GRATE_FLAG,
    pressers: None,
    deactivates_when_pressed: true,
    target: GRATE,
    on_pressed: messages::SWITCH_PRESSED,
    on_released: None,
    shot: None,
    library_on_press: true,
};

/// The grate's turn (in degrees), its seconds, and its sound preset.
const GRATE_ANGLE: f32 = -90.0;
const GRATE_SECONDS: f32 = 1.5;
const GRATE_SOUND_PRESET: usize = 2;

/// The grille's ROM content.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LinkGrillsData {
    /// `D_80800200_chfactorylinkgrill`: the particles of the burst.
    pub burst: ParticleScriptRef,
    /// `D_80800244_chfactorylinkgrill`: the sound of the breaking.
    pub breaking: SoundScriptRef,
}

/// What the grille and its switch ask of the game outside the content, one method per original
/// callee that is not reached directly (rule 19a: decided by the bound of the port item).
pub trait LinkGrillsServices: SwitchServices + ContentWorld {
    /// `_gccubesearch_entrypoint_10`: how many of the first `limit` props with an id below
    /// `id` have a placement before the actor's (`spatial::count_props_with_id_below`; bound
    /// `SpatialState + ActorWorld`).
    fn count_props_with_id_below(&mut self, id: i32, limit: u32) -> i32;

    /// `_chskeletonexplode_entrypoint_7`: starts the explosion of a skeleton at a point
    /// (`skeleton::explode_skeleton_at`; bound `ExploderBounds`).
    fn explode_skeleton_at(&mut self, actor: ActorIndex, position: &Vec3);

    /// `_subaddieaudioquick_entrypoint_2`: plays a one-shot sound of an actor at a position
    /// (`effects::audio::play_one_shot`).
    fn play_one_shot(&mut self, actor: ActorIndex, position: &Vec3, sound: SoundScriptRef);

    /// `func_800BBCB8`: bursts the particles of a script at a position
    /// (`particles::script::create_from_script`).
    fn create_from_script(
        &mut self,
        position: &Vec3,
        point: Option<&Vec3>,
        scale: f32,
        count: i32,
        script: ParticleScriptRef,
    );
}

/// What the kinds together need of the world: the services and the door library (the grate). The
/// hooks of the grille and its switch are bound by the services alone, the grate's by the door
/// library: a function that has both would meet the names the two share.
pub trait LinkGrillsWorld: LinkGrillsServices + DoorWorld {}

impl<W: LinkGrillsServices + DoorWorld> LinkGrillsWorld for W {}

/// The kinds of the module with the actor id each is registered under.
pub fn link_grills_kinds<W: LinkGrillsWorld>() -> Vec<(ActorId, KindEntry<W>)> {
    vec![
        (
            GRILLE,
            KindEntry {
                data: kind_data(OVERLAY, GRILLE_DESCRIPTOR),
                info: grille_info::<W>,
            },
        ),
        (
            GRILLE_SWITCH,
            KindEntry {
                data: kind_data(OVERLAY, SWITCH_DESCRIPTOR),
                info: switch_info::<W>,
            },
        ),
        (
            GRATE,
            KindEntry {
                data: kind_data(OVERLAY, GRATE_DESCRIPTOR),
                info: grate_info::<W>,
            },
        ),
    ]
}

/// The descriptor of the grille (`chfactorylinkgrill_entrypoint_0`).
#[doc(alias = "chfactorylinkgrill_entrypoint_0")]
pub fn grille_info<W: LinkGrillsServices>() -> ActorInfo<W> {
    ActorInfo {
        first_update: Some(grille_first_update::<W>),
        on_message: Some(grille_on_message::<W>),
        ..ActorInfo::default()
    }
}

/// The descriptor of the switch (`chfactorylinkgrill_entrypoint_1`).
#[doc(alias = "chfactorylinkgrill_entrypoint_1")]
pub fn switch_info<W: SwitchWorld>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(switch::update::<W, Switch>),
        first_update: Some(switch_first_update::<W>),
        on_message: Some(switch_on_message::<W>),
        ..ActorInfo::default()
    }
}

/// The descriptor of the grate (`chfactorylinkgrill_entrypoint_2`): the door library's update and
/// message hook around the grate's own first update.
#[doc(alias = "chfactorylinkgrill_entrypoint_2")]
pub fn grate_info<W: DoorWorld>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(door::update::<W>),
        first_update: Some(grate_first_update::<W>),
        on_message: Some(door::on_message::<W>),
        ..ActorInfo::default()
    }
}

/// The flag that says the grille of a number was shot.
fn grille_flag(number: u32) -> GameFlag {
    GameFlag(GRILLE_FLAGS + number as u16)
}

/// The grille's number, which the first update stored in the presentation word.
fn grille_number<W: ActorWorld>(world: &W, actor: ActorIndex) -> u32 {
    world.actors().get(actor).presentation.kind_index()
}

/// The grille's first update (`func_80800000_chfactorylinkgrill`): numbers the grille by the
/// props placed before it and removes it if its flag says it was shot.
#[doc(alias = "func_80800000_chfactorylinkgrill")]
pub fn grille_first_update<W: LinkGrillsServices>(world: &mut W, actor: ActorIndex) {
    let placement = world.actors().get(actor).ids.placement();
    let count = world.count_props_with_id_below(NUMBERING_ID, placement);
    let this = world.actors_mut().get_mut(actor);
    this.presentation.set_kind_index(count as u32);
    let number = this.presentation.kind_index();
    if world.progress_flag(grille_flag(number)) {
        world.framework_mut().mark_for_deletion(actor);
    }
}

/// The grille's message hook (`func_8080006C_chfactorylinkgrill`): a shot sets its flag and
/// explodes it with a sound and a burst of particles; the explosion's message deletes it.
#[doc(alias = "func_8080006C_chfactorylinkgrill")]
pub fn grille_on_message<W: LinkGrillsServices>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    _argument: i32,
) -> i32 {
    match message {
        Message::SHOT => {
            let number = grille_number(world, actor);
            world.set_progress_flag(grille_flag(number));
            let position = world.actors().get(actor).position;
            world.explode_skeleton_at(actor, &position);
            let data = world.content().interactables.link_grills;
            world.play_one_shot(actor, &position, data.breaking);
            world.create_from_script(
                &position,
                Some(&position),
                BURST_SCALE,
                BURST_COUNT,
                data.burst,
            );
            1
        }
        Message::SKELETON_EXPLODED => {
            world.framework_mut().mark_for_deletion(actor);
            1
        }
        _ => 0,
    }
}

/// The switch's first update (`func_80800124_chfactorylinkgrill`): binds the flag and makes the
/// switch deactivate once pressed.
#[doc(alias = "func_80800124_chfactorylinkgrill")]
pub fn switch_first_update<W: SwitchWorld>(world: &mut W, actor: ActorIndex) {
    bind_linked::<W, Switch>(world, actor, &LINK);
}

/// The switch's message hook (`func_80800150_chfactorylinkgrill`): the press tells the grate; the
/// reply is the library's.
#[doc(alias = "func_80800150_chfactorylinkgrill")]
pub fn switch_on_message<W: SwitchWorld>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    argument: i32,
) -> i32 {
    on_message_linked::<W, Switch>(world, actor, message, argument, &LINK)
}

/// The grate's first update (`func_808001B0_chfactorylinkgrill`): builds the grate as a yaw door
/// that opens with the switch's flag.
#[doc(alias = "func_808001B0_chfactorylinkgrill")]
pub fn grate_first_update<W: DoorWorld>(world: &mut W, actor: ActorIndex) {
    door::make_yaw(
        world,
        actor,
        GRATE_ANGLE,
        DoorOptions::NONE,
        Some(GRATE_FLAG),
    );
    door::set_move_time(world, actor, GRATE_SECONDS);
    door::use_sound_preset(world, actor, GRATE_SOUND_PRESET);
}
