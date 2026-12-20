//! The wall of the Spiral Mountain Jinjo door (`overlays/ch/TalTorpWall.c`, overlay
//! `chTalTorpWall`): a Talon Torpedo hit explodes it with a sound and sets the flag that says it
//! is smashed. The overlay's first update (`func_80800000`) is empty; its slot holds the
//! framework's empty hook.

use super::breakables::BreakablesWorld;
use crate::interactables::kind_data;
use bt_game_core::actors::framework::KindEntry;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::kind::ActorInfo;
use bt_game_core::actors::framework::messages::Message;
use bt_game_core::actors::framework::world::SoundScriptRef;
use bt_game_core::subsystems::effects::exploder::kind::ExploderOptions;
use bt_game_core::subsystems::progress::GameFlag;

/// The flag that stays set once the wall is smashed.
pub const SMASHED: GameFlag = GameFlag(0x3AA);

/// The options of the explosion: shake, detach and remove the source.
const EXPLOSION: ExploderOptions = ExploderOptions(0xE);

/// The wall's ROM content: its sound.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TalonTorpedoWallData {
    /// `D_80800080_chTalTorpWall`.
    pub sound: SoundScriptRef,
}

/// The wall's entry for the registry.
pub fn entry<W: BreakablesWorld>() -> KindEntry<W> {
    KindEntry {
        data: kind_data(518, 0x80800098),
        info: info::<W>,
    }
}

/// The wall's descriptor: the hooks of this module.
#[doc(alias = "chTalTorpWall_entrypoint_0")]
pub fn info<W: BreakablesWorld>() -> ActorInfo<W> {
    ActorInfo {
        on_message: Some(on_message::<W>),
        ..ActorInfo::default()
    }
}

/// The wall's empty first function (`func_80800000`): the original does nothing, so the descriptor has no hook for it.
#[doc(alias = "func_80800000_chTalTorpWall")]
pub fn nothing() {}

/// A shot (the Talon Torpedo) smashes the wall.
#[doc(alias = "func_80800008_chTalTorpWall")]
pub fn on_message<W: BreakablesWorld>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    _argument: i32,
) -> i32 {
    if message != Message::SHOT {
        return 0;
    }
    let position = world.actors().get(actor).position;
    world.explode(actor, &position, EXPLOSION);
    let sound = world.content().interactables.talon_torpedo_wall.sound;
    world.play_one_shot(actor, &position, sound);
    world.set_progress_flag(SMASHED);
    1
}
