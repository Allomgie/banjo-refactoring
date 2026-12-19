//! Mr. Tannoy's jingle, the chime that announces his lines in Grunty
//! Industries (`overlays/ch/mrtannoy.c`, the one function
//! `chmrtannoy_entrypoint_0`).
//!
//! Thirteen translation units of the factory play it before one of his
//! dialogs, and so do the lobby door, the crusher switch and the cable car.
//! It has no state: it plays the chime and asks the cutscene's queue for a
//! lower second voice of the same sound a moment later.

use bt_game_core::actors::framework::world::SoundWorld;
use bt_game_core::subsystems::cutscene::CutsceneWorld;

/// What [`announce`] needs of the game: a sound to play and the cutscene's
/// queue of delayed sounds. Every world that has both is one.
pub trait TannoyWorld: SoundWorld + CutsceneWorld {}

impl<W: SoundWorld + CutsceneWorld> TannoyWorld for W {}

/// The chime's sound.
const CHIME: i32 = 0x3E9;

/// The volume of both voices.
const VOLUME: i32 = 0x7FFF;

/// The pitch of the first voice.
const PITCH: f32 = 0.75;

/// The second voice's pitch, as the cutscene's queue takes it.
const ECHO_PITCH: f32 = 0.58;

/// How long after the first voice the second one plays, in seconds.
const ECHO_DELAY: f32 = 0.2;

/// Plays the tannoy's chime: the first voice now, the second one a fifth of a
/// second later and lower.
#[doc(alias = "chmrtannoy_entrypoint_0")]
pub fn announce<W: TannoyWorld>(world: &mut W) {
    world.play_sound_with_pitch_and_volume(CHIME, PITCH, VOLUME);
    world.play_sound_later(ECHO_DELAY, CHIME, ECHO_PITCH, VOLUME);
}
