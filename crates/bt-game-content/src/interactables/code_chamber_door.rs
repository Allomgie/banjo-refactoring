//! The breakable door in front of the Mayahem Temple code chamber (`overlays/ch/coderoomdoor.c`,
//! overlay `chcoderoomdoor`): a shot breaks it; when the exploder tells it so it bursts debris,
//! plays a sound and sets its game flag.

use super::breakables::{BreakSound, BreakablesWorld, burst, explode_ahead};
use crate::interactables::kind_data;
use bt_game_core::actors::framework::KindEntry;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::kind::ActorInfo;
use bt_game_core::actors::framework::messages::Message;
use bt_game_core::actors::framework::world::{ParticleScriptRef, SoundScriptRef};
use bt_game_core::subsystems::effects::exploder::kind::ExploderOptions;
use bt_game_core::subsystems::progress::GameFlag;

/// The flag that stays set once the door is broken.
pub const OPENED: GameFlag = GameFlag(0x366);

/// The options of the explosion: rumble, shake, detach and remove the source.
const EXPLOSION: ExploderOptions = ExploderOptions(0xF);

/// How far in front of the door the explosion is centred (behind it: the original's sign).
const EXPLOSION_DISTANCE: f32 = -100.0;

/// The door's ROM content: the particles of its debris and its sound.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CodeChamberDoorData {
    /// `D_80800128_chcoderoomdoor`.
    pub debris: ParticleScriptRef,
    /// `D_80800170_chcoderoomdoor`.
    pub sound: SoundScriptRef,
}

/// The door's entry for the registry.
pub fn entry<W: BreakablesWorld>() -> KindEntry<W> {
    KindEntry {
        data: kind_data(495, 0x808000E0),
        info: info::<W>,
    }
}

/// The door's descriptor: the hooks of this module.
#[doc(alias = "chcoderoomdoor_entrypoint_0")]
pub fn info<W: BreakablesWorld>() -> ActorInfo<W> {
    ActorInfo {
        on_message: Some(on_message::<W>),
        ..ActorInfo::default()
    }
}

/// A shot breaks the door; the exploder's message makes the debris and sets the flag.
#[doc(alias = "func_8080000C_chcoderoomdoor")]
pub fn on_message<W: BreakablesWorld>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    _argument: i32,
) -> i32 {
    match message {
        Message::SHOT => {
            explode_ahead(world, actor, EXPLOSION_DISTANCE, None, EXPLOSION);
        }
        Message::EXPLODED => {
            let data = world.content().interactables.code_chamber_door;
            let scale = 1.0;
            burst(
                world,
                actor,
                scale,
                data.debris,
                BreakSound::OneShot(data.sound),
            );
            world.set_progress_flag(OPENED);
        }
        _ => return 0,
    }
    1
}
