//! `su/baddie/audioloop.c` and `audioquick.c` (the loop sounds and the
//! one-shot sounds of an actor): wave 4a, group 1 (`presentation.md`).
//! Step K0-D declares [`SoundDesc`]; step K0-g1 ports
//! `subaddieaudioquick_entrypoint_0` ([`set_source_mode`]); step K1 ports
//! `subaddieaudioquick_entrypoint_1` ([`new_one_shot`]) and `_2`
//! ([`play_one_shot`]); the other functions are later steps'.
//!
//! - **\[E\]** The kit's own sound scripts are ROM content in the overlay's data
//!   (`D_808001D0_subaddieaudioquick` and four more); they are places in the
//!   table of sound scripts the world loads ([`KitScripts`], O14).
//! - **\[D\]** `subaddieaudioquick_entrypoint_2` calls `_1` with one argument
//!   and relies on its position still being in the second argument register;
//!   the port passes the position.

use crate::actors::framework::array::ActorIndex;
use crate::actors::framework::world::{ActorWorld, SoundScriptRef, SoundWorld};
use bt_audio::sfx::{ListenerMode, SourceId};
use bt_core::math::vec3::Vec3;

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

/// The places of the kit's sound scripts in the table of sound scripts the
/// world loads (T8, in the order the plan lists them).
pub struct KitScripts;

impl KitScripts {
    /// The defaults of a loop sound (`D_808003C0_subaddieaudioloop`).
    pub const LOOP_DEFAULTS: SoundDesc = SoundScriptRef(0);
    /// The script of a fading loop sound (`D_808003CC_subaddieaudioloop`).
    pub const FADING_LOOP: SoundDesc = SoundScriptRef(1);
    /// The defaults of a one-shot sound (`D_808001D0_subaddieaudioquick`).
    pub const ONE_SHOT_DEFAULTS: SoundDesc = SoundScriptRef(2);
    /// The fourth sound script of the kit (`D_80800500`).
    pub const FOURTH: SoundDesc = SoundScriptRef(3);
}

/// Makes a source for a one-shot sound of an actor: a new source with the
/// kit's one-shot defaults at the position, heard as the actor's sounds are
/// ([`set_source_mode`], by the actor's positional bit). Returns the
/// source.
#[doc(alias = "subaddieaudioquick_entrypoint_1")]
pub fn new_one_shot<W: ActorWorld + SoundWorld>(
    world: &mut W,
    actor: ActorIndex,
    position: Option<&Vec3>,
) -> Option<SourceId> {
    let source = world.run_sound_script(None, position, Some(KitScripts::ONE_SHOT_DEFAULTS));
    let positional = world.actors().get(actor).territory.sounds_are_positional();
    set_source_mode(world, source, positional);
    source
}

/// Plays a one-shot sound of an actor: a new source ([`new_one_shot`]), the
/// sound's script run on it at the position, and the source played. The
/// position is `None` for a sound that is not placed.
#[doc(alias = "subaddieaudioquick_entrypoint_2")]
pub fn play_one_shot<W: ActorWorld + SoundWorld>(
    world: &mut W,
    actor: ActorIndex,
    position: Option<&Vec3>,
    sound: SoundDesc,
) {
    let source = new_one_shot(world, actor, position);
    world.run_sound_script(source, position, Some(sound));
    world.play_source(source);
}
