//! `su/baddie/audioloop.c` and `audioquick.c` (the loop sounds and the
//! one-shot sounds of an actor): wave 4a, group 1 (`presentation.md`).
//! Step K0-D declares [`SoundDesc`]; the functions are the unit's.

use crate::actors::framework::world::SoundScriptRef;

/// A sound script of an actor (the interface plan's `SoundDesc`): ROM
/// content, a place in the table of sound scripts the world loads (O14).
pub type SoundDesc = SoundScriptRef;
