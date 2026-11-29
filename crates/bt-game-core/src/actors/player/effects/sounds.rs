//! The player's sounds (`PlayerSounds`, `core2/1E76CC0.c`).
//!
//! Declared by wave 4c's step K0-D; the plan `4c/g5/sounds.md` fills it in. Step K0-c ports the
//! two level-0 functions of this file: [`split_sound_flags`] (`func_8009DAAC`) and
//! [`PlayerSounds::set_positional`] (`func_8009E0AC`). Step K1b ports the plays of a sound at the
//! player ([`play_sound`], [`play_sound_plain`], [`play_sound_random_pitch`],
//! [`play_sound_random_pitch_plain`]), the play on one of the player's sources ([`play_on_source`],
//! [`play_effect_with_volume`]) and the listener test ([`uses_state_listener`]), with the new
//! [`SoundWorldAdditions`].
//!
//! Equivalence decisions:
//! - `func_8009DAAC` hands its two results out through pointers; the port returns them as a
//!   pair (plan O6).
//! - The bound of [`split_sound_flags`] is `LifecycleWorld` alone, the one service trait whose
//!   method it calls; the plan's wider `SoundsBounds` is not declared yet and would imply it.

use crate::actors::framework::world::{EngineWorld, SoundScriptRef, SoundWorld};
use crate::actors::player::lifecycle::LifecycleWorld;
use crate::actors::player::{PlayerSlot, PlayersState, StateTraits};
use bt_audio::sfx::{ListenerMode, SourceId};
use bt_core::math::vec3::Vec3;

/// T1. The sounds (0x20 bytes).
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct PlayerSounds {
    /// +0x00: the source of the step sounds and the step cycle.
    pub step_source: SourceId,
    /// +0x01: the slide loop's source while it plays [O4: tested `!= 0`].
    pub loop_source: Option<SourceId>,
    /// +0x02: the voice's source.
    pub voice_source: SourceId,
    /// +0x03: the source of the effects (the flight's sounds).
    pub effect_source: SourceId,
    /// +0x04: a source no function of the file allocates; released if set \[O4\].
    pub spare_source: Option<SourceId>,
    /// +0x08: the step cycle's index (0 to 3).
    pub step_cycle: u32,
    /// +0x0C: the index into the transformation's step lists (both lists share it).
    pub step_index: i32,
    /// +0x10: cleared by the init; read nowhere (O10).
    pub cleared_10: i32,
    /// +0x14: the slide loop's pitch, 0.9 to 1.5.
    pub loop_pitch: f32,
    /// +0x18: the hop cycle's index (0 to 2).
    pub hop_cycle: i32,
    /// +0x1C: the voice and the effects are placed at the player \[O1: the setter stores the argument's low byte\].
    pub positional: u8,
}

/// T2. The tables of the file (`D_80119200`, `D_80119208`, `D_80119210`: ROM content).
#[derive(Clone, Debug, Default)]
pub struct SoundTables {
    /// The step cycle's four sounds.
    pub step_cycle: Vec<i16>,
    /// The hop cycle's three sounds.
    pub hop_cycle: Vec<i16>,
    /// The sound script that sets up a new source for `start_source` (4a T-W7, O14).
    pub new_source_script: SoundScriptRef,
}

impl PlayerSounds {
    /// Sets whether the voice and the effects are placed at the player (`func_8009E0AC`).
    ///
    /// The original stores the low byte of its `unsigned long` argument.
    #[doc(alias = "func_8009E0AC")]
    pub fn set_positional(&mut self, positional: u32) {
        self.positional = positional as u8;
    }
}

/// The sound flags that a sound id carries above its twelve bits.
const SOUND_ID_MASK: i32 = 0xFFF;
/// The flag that lowers the pitch for a Dragon Kazooie (only when it is the sole flag).
const LOWER_PITCH_FOR_DRAGON: i32 = 0x4000;

/// Splits a sound id into the sound and its flag bits and adjusts the pitch (`func_8009DAAC`).
///
/// Returns the id with the flags stripped (its low twelve bits) and the pitch: lowered by 0.2
/// when the flags are exactly 0x4000 and Kazooie is a Dragon (`is_dragon_kazooie`, asked only
/// then). Any other flag combination, 0x4000 with others included, leaves the pitch alone.
#[doc(alias = "func_8009DAAC")]
pub fn split_sound_flags<W: LifecycleWorld>(world: &mut W, sound: i32, pitch: f32) -> (i32, f32) {
    let flags = sound & !SOUND_ID_MASK;
    let id = sound & SOUND_ID_MASK;
    if flags == LOWER_PITCH_FOR_DRAGON && world.is_dragon_kazooie() {
        (id, pitch - 0.2)
    } else {
        (id, pitch)
    }
}

/// New (the plan's `SoundWorldAdditions`, narrowed to the calls the ported functions make): the
/// source and the positional play calls of `bt_audio::sfx` that [`SoundWorld`] lacks.
pub trait SoundWorldAdditions {
    /// `func_800C2E40`. Stops a source and gives it its defaults again, keeping its voice handle.
    fn reinitialize_source(&mut self, source: SourceId);
    /// `func_800C431C`. Sets whether the source's volume falls off with the distance.
    fn set_source_falloff(&mut self, source: SourceId, falloff: i32);
    /// `func_800C35E8`. Sets the source's position and makes it positional.
    fn set_source_position(&mut self, source: SourceId, position: &Vec3);
    /// `func_800C368C`. Makes the source positional or not.
    fn set_source_positional(&mut self, source: SourceId, positional: bool);
    /// `func_800C33DC`. Sets the source's positional flag byte only.
    fn set_source_positional_flag(&mut self, source: SourceId, positional: i32);
    /// `func_800C4208`. Plays a positional sound with the listener mode 1 (muffled above water),
    /// unless the listener is `far` or more away; [`SoundWorld::play_positional_sound`] is mode 0.
    fn play_positional_sound_muffled(
        &mut self,
        sound: i32,
        pitch: f32,
        volume: i32,
        position: &Vec3,
        near: f32,
        far: f32,
    );
}

/// The bounds of the player's sounds.
pub trait SoundsBounds:
    PlayersState + SoundWorld + SoundWorldAdditions + EngineWorld + LifecycleWorld
{
}
impl<W: PlayersState + SoundWorld + SoundWorldAdditions + EngineWorld + LifecycleWorld> SoundsBounds
    for W
{
}

/// The distances a sound at the player is heard between: the near and the far one.
const HEARD_NEAR: f32 = 250.0;
const HEARD_FAR: f32 = 5400.0;
/// The volume of the plain plays (0x55F0).
const PLAIN_VOLUME: i32 = 0x55F0;

/// Whether the player's state wants the underwater listener (the state's trait 2;
/// `func_8009D3D8`, declared `int` without a `return`: the callee's result stays in the register
/// \[D\]).
#[doc(alias = "func_8009D3D8")]
pub fn uses_state_listener<W: PlayersState>(world: &W, player: PlayerSlot) -> bool {
    let table = &world.players().state_table;
    world
        .player(player)
        .state
        .current_has(table, StateTraits::UNDERWATER)
}

/// Plays a sound at the player: the flags are split off, the sound is placed where the player is
/// and heard through the state's listener mode (`func_8009DB04`).
#[doc(alias = "func_8009DB04")]
pub fn play_sound<W: SoundsBounds>(
    world: &mut W,
    player: PlayerSlot,
    sound: i32,
    pitch: f32,
    volume: i32,
) {
    let (sound, pitch) = split_sound_flags(world, sound, pitch);
    let position = world.player(player).position.get();
    if uses_state_listener(world, player) {
        world.play_positional_sound_muffled(sound, pitch, volume, &position, HEARD_NEAR, HEARD_FAR);
    } else {
        world.play_positional_sound(sound, pitch, volume, &position, HEARD_NEAR, HEARD_FAR);
    }
}

/// [`play_sound`] at the plain volume (`func_8009DBF0`).
#[doc(alias = "func_8009DBF0")]
pub fn play_sound_plain<W: SoundsBounds>(
    world: &mut W,
    player: PlayerSlot,
    sound: i32,
    pitch: f32,
) {
    play_sound(world, player, sound, pitch, PLAIN_VOLUME);
}

/// [`play_sound`] at a pitch drawn between two (`func_8009DBB0`).
#[doc(alias = "func_8009DBB0")]
pub fn play_sound_random_pitch<W: SoundsBounds>(
    world: &mut W,
    player: PlayerSlot,
    sound: i32,
    pitch_min: f32,
    pitch_max: f32,
    volume: i32,
) {
    let pitch = world.rng_mut().next_float_in(pitch_min, pitch_max);
    play_sound(world, player, sound, pitch, volume);
}

/// [`play_sound_random_pitch`] at the plain volume (`func_8009DC98`).
#[doc(alias = "func_8009DC98")]
pub fn play_sound_random_pitch_plain<W: SoundsBounds>(
    world: &mut W,
    player: PlayerSlot,
    sound: i32,
    pitch_min: f32,
    pitch_max: f32,
) {
    play_sound_random_pitch(world, player, sound, pitch_min, pitch_max, PLAIN_VOLUME);
}

/// Plays a sound on one of the player's own sources: the source is set up again (stopped, the
/// falloff off, the listener mode of the state, placed at the player if the sounds are positional,
/// else not; policy 3), given the sound, pitch and volume, and played (`func_8009DCCC`).
#[doc(alias = "func_8009DCCC")]
pub fn play_on_source<W: SoundsBounds>(
    world: &mut W,
    player: PlayerSlot,
    source: SourceId,
    sound: i32,
    pitch: f32,
    volume: i32,
) {
    let (sound, pitch) = split_sound_flags(world, sound, pitch);
    let position = world.player(player).position.get();
    world.reinitialize_source(source);
    world.set_source_falloff(source, 0);
    let mode = if uses_state_listener(world, player) {
        ListenerMode::MUFFLED_ABOVE_WATER
    } else {
        ListenerMode::UNAFFECTED
    };
    world.set_listener_mode(Some(source), mode);
    if world.player(player).sounds.positional != 0 {
        world.set_source_position(source, &position);
    } else {
        world.set_source_positional(source, false);
    }
    world.set_source_positional_flag(source, 0);
    world.set_source_release_policy(source, 3);
    world.set_source_sound(source, sound);
    world.set_source_pitch(source, pitch);
    world.set_source_volume(source, volume as u32);
    world.play_source(Some(source));
}

/// Plays a sound on the effect source (`func_8009DF94`).
#[doc(alias = "func_8009DF94")]
pub fn play_effect_with_volume<W: SoundsBounds>(
    world: &mut W,
    player: PlayerSlot,
    sound: i32,
    pitch: f32,
    volume: i32,
) {
    let source = world.player(player).sounds.effect_source;
    play_on_source(world, player, source, sound, pitch, volume);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sounds() -> PlayerSounds {
        PlayerSounds {
            step_source: SourceId(1),
            loop_source: None,
            voice_source: SourceId(2),
            effect_source: SourceId(3),
            spare_source: None,
            step_cycle: 0,
            step_index: 0,
            cleared_10: 0,
            loop_pitch: 1.0,
            hop_cycle: 0,
            positional: 7,
        }
    }

    #[test]
    fn positional_keeps_the_low_byte() {
        let mut block = sounds();
        block.set_positional(0x1_0102);
        assert_eq!(block.positional, 2);
        block.set_positional(1);
        assert_eq!(block.positional, 1);
        assert_eq!(block.loop_pitch, 1.0);
    }
}
