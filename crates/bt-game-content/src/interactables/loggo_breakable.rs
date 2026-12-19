//! The breakable variant of Loggo: the part of `overlays/ch/loggo.c`
//! (overlay `chloggo`) whose hooks the breakable variant names: an egg hit explodes it and sets
//! its flag. (The rest of the translation unit is the talking Loggo, `actors::npc::loggo`.)

use super::breakables::{BreakablesWorld, destroyed_exploder, explode_ahead};
use crate::interactables::kind_data;
use bt_game_core::actors::framework::KindEntry;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::kind::ActorInfo;
use bt_game_core::actors::framework::messages::Message;
use bt_game_core::subsystems::effects::exploder::kind::ExploderOptions;
use bt_game_core::subsystems::progress::GameFlag;

/// The flag that stays set once Loggo is broken.
pub const BROKEN: GameFlag = GameFlag(0x181);

/// The options of the explosion: rumble, shake, detach and remove the source.
const EXPLOSION: ExploderOptions = ExploderOptions(0xF);

/// How far in front of Loggo the explosion is centred (behind it: the original's sign).
const EXPLOSION_DISTANCE: f32 = -200.0;

/// The impact sound of the pieces.
const IMPACT_SOUND: i32 = 1;

/// Loggo's entry for the registry.
pub fn entry<W: BreakablesWorld>() -> KindEntry<W> {
    KindEntry {
        data: kind_data(329, 0x80800690),
        info: info::<W>,
    }
}

/// Loggo's descriptor: the hooks of this module.
#[doc(alias = "chloggo_entrypoint_1")]
pub fn info<W: BreakablesWorld>() -> ActorInfo<W> {
    ActorInfo {
        first_update: Some(first_update::<W>),
        on_message: Some(on_message::<W>),
        ..ActorInfo::default()
    }
}

/// Loggo is gone once the ending cutscene runs.
#[doc(alias = "func_808004F8_chloggo")]
pub fn first_update<W: BreakablesWorld>(world: &mut W, actor: ActorIndex) {
    if world.ending_cutscene_runs() {
        world.mark_for_deletion(actor);
    }
}

/// An egg hit breaks Loggo; the exploder's message sets the pieces' impact sound.
#[doc(alias = "func_80800528_chloggo")]
pub fn on_message<W: BreakablesWorld>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    _argument: i32,
) -> i32 {
    match message {
        Message::SHOT => {
            explode_ahead(world, actor, EXPLOSION_DISTANCE, None, EXPLOSION);
            world.set_progress_flag(BROKEN);
        }
        Message::EXPLODED => {
            let exploder = destroyed_exploder(world);
            world.set_exploder_impact_sound(exploder, IMPACT_SOUND);
        }
        _ => return 0,
    }
    1
}
