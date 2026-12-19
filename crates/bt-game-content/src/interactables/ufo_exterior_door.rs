//! The outer UFO door of Jolly Roger's Lagoon (`overlays/ch/ufoextdoor.c`, overlay
//! `chufoextdoor`): only Kazooie's Talon Torpedo smashes it, with debris, particles and a sound,
//! and sets the flag that says it is smashed.

use super::breakables::{BreakablesWorld, explode_ahead};
use crate::interactables::kind_data;
use bt_game_core::actors::framework::KindEntry;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::deferred::word_marker;
use bt_game_core::actors::framework::kind::ActorInfo;
use bt_game_core::actors::framework::messages::Message;
use bt_game_core::actors::framework::world::{ParticleScriptRef, SoundScriptRef};
use bt_game_core::actors::player::AttackKind;
use bt_game_core::subsystems::effects::exploder::kind::ExploderOptions;
use bt_game_core::subsystems::progress::GameFlag;

/// The flag that stays set once the door is smashed.
pub const SMASHED: GameFlag = GameFlag(0x3AB);

/// The attack that smashes the door: the Talon Torpedo.
pub const OPENING_ATTACK: AttackKind = AttackKind(0x14);

/// The options of the explosion: shake, detach and remove the source.
const EXPLOSION: ExploderOptions = ExploderOptions(0xE);

/// How far in front of the door the explosion is centred (behind it: the original's sign).
const EXPLOSION_DISTANCE: f32 = -100.0;

/// The scale and the count of the particles the door bursts.
const DEBRIS_SCALE: f32 = 0.8;
const DEBRIS_COUNT: i32 = 5;

/// The door's ROM content: its sound and the particles of its debris.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct UfoExteriorDoorData {
    /// `D_80800100_chufoextdoor`.
    pub sound: SoundScriptRef,
    /// `D_80800114_chufoextdoor`.
    pub debris: ParticleScriptRef,
}

/// The door's entry for the registry.
pub fn entry<W: BreakablesWorld>() -> KindEntry<W> {
    KindEntry {
        data: kind_data(519, 0x80800148),
        info: info::<W>,
    }
}

/// The door's descriptor: the hooks of this module.
#[doc(alias = "chufoextdoor_entrypoint_0")]
pub fn info<W: BreakablesWorld>() -> ActorInfo<W> {
    ActorInfo {
        on_message: Some(on_message::<W>),
        ..ActorInfo::default()
    }
}

/// A touch smashes the door when it is a player's Talon Torpedo: the argument is the toucher's
/// marker.
///
/// # Panics
///
/// \[G\] If the touch names no marker (the original reads through the null pointer): "the door
/// is touched by no marker".
#[doc(alias = "func_80800000_chufoextdoor")]
pub fn on_message<W: BreakablesWorld>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    argument: i32,
) -> i32 {
    if message != Message::TOUCHED {
        return 0;
    }
    let toucher = word_marker(argument as u32).expect("the door is touched by no marker");
    let (kind, player) = {
        let marker = world.markers().get(toucher);
        (marker.packed.kind(), marker.player())
    };
    if kind != 0 {
        return 0;
    }
    let own = world.actors().get(actor).marker;
    if world.attack_on(player, own) != OPENING_ATTACK {
        return 0;
    }
    let point = explode_ahead(world, actor, EXPLOSION_DISTANCE, None, EXPLOSION);
    let data = world.content().interactables.ufo_exterior_door;
    let position = world.actors().get(actor).position;
    world.create_from_script(
        &position,
        Some(&point),
        DEBRIS_SCALE,
        DEBRIS_COUNT,
        data.debris,
    );
    world.play_one_shot(actor, &position, data.sound);
    world.set_progress_flag(SMASHED);
    1
}
