//! Footsteps, bubbles, the shadow and the player's sounds.
//!
//! Nothing is ported here yet. The TUs this module receives are listed under
//! `bt_game::actors::player::effects` in `docs/TU_MAP.md` and `docs/TU_MAP_OVERLAYS.md`.

pub mod breath;
pub mod cough;
pub mod dust;
pub mod feather_use;
pub mod footsteps;
pub mod freeze;
pub mod impact_shake;
pub mod shadow;
pub mod sounds;
pub mod timer_alarm;

use crate::actors::framework::world::SoundScriptRef;
use crate::actors::player::PlayerSlot;
use bt_audio::sfx::SourceId;

/// S2. Group 5's second field of `Players`: the effects' ROM tables.
#[derive(Clone, Debug, Default)]
pub struct EffectsData {
    pub sounds: sounds::SoundTables,
    pub shake: impact_shake::ShakeTables,
    pub shadow: shadow::ShadowTables,
    /// The particle scripts of the puff, the surface splash and the feather's
    /// sparkles (`D_80117DB0`, `D_80119320`, `D_80800340_chusefeather`).
    pub puff_script: crate::actors::framework::world::ParticleScriptRef,
    pub splash_script: crate::actors::framework::world::ParticleScriptRef,
    pub sparkle_script: crate::actors::framework::world::ParticleScriptRef,
}

/// F12. `player::effects`.
pub trait PlayerEffectsWorld {
    /// `func_8009DB04`. A sound at the player, with a pitch and a volume; placed in the world or not by the sounds' switch.
    fn play_sound(&mut self, player: PlayerSlot, sound: i32, pitch: f32, volume: i32);
    /// `func_8009DBF0`. `play_sound` at the standard volume.
    fn play_sound_plain(&mut self, player: PlayerSlot, sound: i32, pitch: f32);
    /// `func_8009DE38`. A sound on the player's voice source.
    fn play_voice(&mut self, player: PlayerSlot, sound: i32, pitch: f32);
    /// `func_8009D9D4`, `func_8009DA40`. The next sound of the transformation's two step lists (`ba/data`).
    fn play_step_sound(&mut self, player: PlayerSlot, second_list: bool);
    /// `func_8009D454`. Starts a sound source at the player: the optional handle (`bt_audio::sfx::SourceId`, P2-97) and a description reference (blob plus offset, T-W7; P2-73). \[D\]
    fn start_source(
        &mut self,
        player: PlayerSlot,
        source: Option<SourceId>,
        script: SoundScriptRef,
    ) -> SourceId;
    /// `func_800A2E18`. Tells the footsteps the surface and the state's kind.
    fn refresh_footsteps(&mut self, player: PlayerSlot);
    /// `_baalarm_entrypoint_3`. The beeps of a countdown between the last and the current time.
    fn alarm_beep(&mut self, player: PlayerSlot, previous: f32, time: f32);
    /// `_bacough_entrypoint_4` (outside the player). Sets the cough's state.
    fn set_cough(&mut self, player: PlayerSlot, state: i32);
}
