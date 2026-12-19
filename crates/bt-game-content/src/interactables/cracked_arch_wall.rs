//! A breakable wall of cracked arches whose placement value is the game flag that says it is
//! broken (`overlays/ch/crackarwall.c`, overlay `chcrackarchwall`): gone at load when the flag is
//! set; a shot sets the flag and explodes it.

use super::breakables::{BreakSound, BreakablesWorld, burst};
use crate::interactables::kind_data;
use bt_game_core::actors::framework::KindEntry;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::kind::ActorInfo;
use bt_game_core::actors::framework::messages::Message;
use bt_game_core::actors::framework::world::{ParticleScriptRef, SoundScriptRef};
use bt_game_core::subsystems::effects::exploder::kind::ExploderOptions;
use bt_game_core::subsystems::progress::GameFlag;

/// The options of the explosion: shake and detach the source.
const EXPLOSION: ExploderOptions = ExploderOptions(0xC);

/// The wall's ROM content: the particles of its debris and its sound.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CrackedArchWallData {
    /// `D_808000F0_chcrackarchwall`.
    pub debris: ParticleScriptRef,
    /// `D_80800130_chcrackarchwall`.
    pub sound: SoundScriptRef,
}

/// The wall's entry for the registry.
pub fn entry<W: BreakablesWorld>() -> KindEntry<W> {
    KindEntry {
        data: kind_data(480, 0x80800144),
        info: info::<W>,
    }
}

/// The wall's descriptor: the hooks of this module.
#[doc(alias = "chcrackarchwall_entrypoint_0")]
pub fn info<W: BreakablesWorld>() -> ActorInfo<W> {
    ActorInfo {
        on_message: Some(on_message::<W>),
        ..ActorInfo::default()
    }
}

/// The game flag of the wall: its placement value (0 to 511).
pub fn broken_flag<W: BreakablesWorld>(world: &W, actor: ActorIndex) -> GameFlag {
    let variant = world.actors().get(actor).behaviour.placement_value();
    GameFlag(variant as u16)
}

/// The wall is removed at load when it is broken; a shot breaks it; the exploder's message makes
/// the debris.
#[doc(alias = "func_80800000_chcrackarchwall")]
pub fn on_message<W: BreakablesWorld>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    _argument: i32,
) -> i32 {
    match message {
        Message::ACTIVATED => {
            let flag = broken_flag(world, actor);
            if world.progress_flag(flag) {
                world.mark_for_deletion(actor);
            }
        }
        Message::SHOT => {
            let flag = broken_flag(world, actor);
            world.set_progress_flag(flag);
            let position = world.actors().get(actor).position;
            world.explode(actor, &position, EXPLOSION);
        }
        Message::EXPLODED => {
            let data = world.content().interactables.cracked_arch_wall;
            let scale = world.actors().get(actor).scale;
            burst(
                world,
                actor,
                scale,
                data.debris,
                BreakSound::Script(data.sound),
            );
        }
        _ => return 0,
    }
    1
}
