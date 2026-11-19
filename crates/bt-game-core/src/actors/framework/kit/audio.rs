//! `su/baddie/audioloop.c` and `audioquick.c` (the loop sounds and the
//! one-shot sounds of an actor): wave 4a, group 1 (`presentation.md`).
//! Step K0-D declares [`SoundDesc`]; step K0-g1 ports
//! `subaddieaudioquick_entrypoint_0` ([`set_source_mode`]); the other
//! functions are later steps'.

use crate::actors::framework::world::{SoundScriptRef, SoundWorld};
use bt_audio::sfx::{ListenerMode, SourceId};

/// A sound script of an actor (the interface plan's `SoundDesc`): ROM
/// content, a place in the table of sound scripts the world loads (O14).
pub type SoundDesc = SoundScriptRef;

/// Chooses how the listener hears a sound source: a positional (3D) source
/// gets the listener mode 1 and a reverb of 0x40, any other source the
/// listener mode 2. The source is passed as it is, `None` (the stored 0)
/// included (`subaddieaudioquick_entrypoint_0`).
///
/// The original's second parameter is an `int` that is only tested; its
/// callers pass the actor's positional bit ([`TerritoryFlags::sounds_are_positional`]),
/// and the port takes a `bool` (O5).
///
/// [`TerritoryFlags::sounds_are_positional`]: crate::actors::framework::flags::TerritoryFlags::sounds_are_positional
#[doc(alias = "subaddieaudioquick_entrypoint_0")]
pub fn set_source_mode<W: SoundWorld>(world: &mut W, source: Option<SourceId>, positional: bool) {
    if positional {
        world.set_listener_mode(source, ListenerMode::MUFFLED_ABOVE_WATER);
        world.set_source_reverb(source, 0x40);
    } else {
        world.set_listener_mode(source, ListenerMode::MUFFLED_UNDERWATER);
    }
}
