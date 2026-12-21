//! The broken door piece of Mayahem Temple (`overlays/ch/temple/brokendoorpiece.c`, overlay
//! `chtemplebrokendoorpiece`): a shot makes it explode ahead of itself, scatter its particles with
//! a sound and set the game flag `0xC9`.
//!
//! | Original | Rust |
//! |---|---|
//! | `chtemplebrokendoorpiece_entrypoint_0` | [`broken_piece_info`] |
//! | `func_80800000_chtemplebrokendoorpiece` | [`broken_piece_first_update`] |
//! | `func_80800008_chtemplebrokendoorpiece` | [`broken_piece_burst`] |
//! | `func_80800068_chtemplebrokendoorpiece` | [`broken_piece_on_message`] |

use crate::interactables::breakables::{BreakSound, BreakablesWorld, burst, explode_ahead};
use crate::interactables::kind_data;
use bt_game_core::actors::framework::kind::{ActorHook, ActorId, MessageHook};
use bt_game_core::actors::framework::messages::Message;
use bt_game_core::actors::framework::world::{ParticleScriptRef, SoundScriptRef};
use bt_game_core::actors::framework::{ActorIndex, ActorInfo, KindEntry};
use bt_game_core::subsystems::effects::exploder::kind::ExploderOptions;
use bt_game_core::subsystems::progress::GameFlag;

/// The actor id of the piece.
pub const BROKEN_DOOR_PIECE: ActorId = ActorId(0x12A);

/// The flag the piece sets when it breaks.
const BROKEN: GameFlag = GameFlag(0xC9);

/// The options of the explosion.
const EXPLOSION: ExploderOptions = ExploderOptions(12);

/// How far ahead of the piece and how far below its position the explosion is centred.
const EXPLOSION_DISTANCE: f32 = 400.0;
const EXPLOSION_DROP: f32 = -100.0;

/// The piece's ROM content: the particles of its break and its sound.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct BrokenPieceData {
    /// `D_80800114_chtemplebrokendoorpiece`.
    pub debris: ParticleScriptRef,
    /// `D_80800100_chtemplebrokendoorpiece`.
    pub sound: SoundScriptRef,
}

/// The kind's entry for the registry.
pub fn broken_piece_entry<W: BreakablesWorld>() -> KindEntry<W> {
    KindEntry {
        data: kind_data(489, 0x8080_015C),
        info: broken_piece_info::<W>,
    }
}

/// The descriptor with the kind's hooks (the overlay's getter).
#[doc(alias = "chtemplebrokendoorpiece_entrypoint_0")]
pub fn broken_piece_info<W: BreakablesWorld>() -> ActorInfo<W> {
    ActorInfo {
        first_update: Some(broken_piece_first_update::<W> as ActorHook<W>),
        on_message: Some(broken_piece_on_message::<W> as MessageHook<W>),
        ..ActorInfo::default()
    }
}

/// The piece's first update: nothing.
#[doc(alias = "func_80800000_chtemplebrokendoorpiece")]
pub fn broken_piece_first_update<W: BreakablesWorld>(_world: &mut W, _actor: ActorIndex) {}

/// The break: the particles at the piece's position at its scale, the sound, the flag.
#[doc(alias = "func_80800008_chtemplebrokendoorpiece")]
pub fn broken_piece_burst<W: BreakablesWorld>(world: &mut W, actor: ActorIndex) {
    let data = world.content().interactables.targitzan_temple.broken_piece;
    let scale = world.actors().get(actor).scale;
    burst(
        world,
        actor,
        scale,
        data.debris,
        BreakSound::OneShot(data.sound),
    );
    world.set_progress_flag(BROKEN);
}

/// A shot makes the piece explode ahead of itself and break.
#[doc(alias = "func_80800068_chtemplebrokendoorpiece")]
pub fn broken_piece_on_message<W: BreakablesWorld>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    _argument: i32,
) -> i32 {
    if message != Message::SHOT {
        return 0;
    }
    explode_ahead(
        world,
        actor,
        EXPLOSION_DISTANCE,
        Some(EXPLOSION_DROP),
        EXPLOSION,
    );
    broken_piece_burst(world, actor);
    1
}
