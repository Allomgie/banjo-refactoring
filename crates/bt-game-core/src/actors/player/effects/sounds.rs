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
use bt_audio::sfx::{ListenerMode, ReleasePolicy, SourceId};
use bt_core::math::scalar::{max_f32, min_f32};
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
    /// The voice's source (`func_8009DDD0`, which returns its byte). No caller in the game
    /// (decomp dd255b2).
    #[doc(alias = "func_8009DDD0")]
    pub fn voice(&self) -> SourceId {
        self.voice_source
    }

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

/// New (wave 4c rest of g5/sounds): the calls of `bt_audio::sfx` that neither [`SoundWorld`] nor
/// [`SoundWorldAdditions`] has, one method per original callee (D-4b-5). Narrow on purpose: the
/// two traits above are implemented by other units' worlds.
pub trait SoundSourceServices {
    /// `func_800C3394`. Registers [`on_slide_loop_end`] as the function the source calls when its
    /// voice stops, with the player's slot as its argument.
    fn set_slide_loop_stop_callback(&mut self, source: SourceId, slot: i32);
    /// `func_800C3CE8`. Stops a source's voice and runs its stop callback.
    fn stop_source(&mut self, source: SourceId);
    /// `func_800C3D78`. Whether the source's voice is playing.
    fn source_is_playing(&mut self, source: SourceId) -> bool;
    /// `func_800C39A0`. The release policy of a source.
    fn source_release_policy(&mut self, source: SourceId) -> ReleasePolicy;
    /// `func_800C4AF0`. Runs a script on a new source at a position and plays it.
    fn play_script_at(&mut self, position: &Vec3, script: SoundScriptRef);
}

/// What the transformation's step list hands out for an index (`_badata_entrypoint_17`, `_19`).
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct StepSound {
    /// The sound of the entry.
    pub sound: i32,
    /// Its pitch.
    pub pitch: f32,
    /// Its volume.
    pub volume: i32,
    /// Whether more entries follow the one at the index.
    pub more: bool,
}

/// New: the transformation's two step lists (`ba/data`, group 3's `form_data`, which is a later
/// layer than this file: its owner implements this trait there; the oracle stubs the two
/// original callees). The world's implementation answers by calling
/// `state_machine::form_data::step_sound_played`.
pub trait StepSoundWorld {
    /// `_badata_entrypoint_17` (the first list) and `_badata_entrypoint_19` (the second): the
    /// entry at the index of the player's transformation.
    fn step_sound(&mut self, player: PlayerSlot, second_list: bool, index: i32) -> StepSound;
}

/// The volume of the voice's, the effects' and the death cries' plain plays.
const VOICE_VOLUME: i32 = 0x55F0;

/// The callback of the slide loop's source (`func_8009D3F8`; the slot is the argument it was
/// registered with): the end sound at the loop's pitch, then the loop's source is finished.
///
/// # Panics
///
/// "player slot N holds no player" for an empty slot (glitch candidate: the callback can outlive
/// the player, and the original reads through NULL).
#[doc(alias = "func_8009D3F8")]
pub fn on_slide_loop_end<W: SoundsBounds>(world: &mut W, _source: SourceId, slot: i32) {
    let player = PlayerSlot(slot);
    let pitch = world.player(player).sounds.loop_pitch;
    play_sound(world, player, 0x411, pitch, PLAIN_VOLUME);
    let source = world
        .player_mut(player)
        .sounds
        .loop_source
        .take()
        .unwrap_or(SourceId::NONE);
    world.finish_source(source);
}

/// Sets a fresh source up: the listener mode 0 and the falloff off (the three of
/// `func_8009D4D8`'s sources).
fn set_up_own_source<W: SoundsBounds>(world: &mut W, source: SourceId) {
    world.set_listener_mode(Some(source), ListenerMode::UNAFFECTED);
    world.set_source_falloff(source, 0);
}

/// Starts the player's sounds (`func_8009D4D8`): the cycles at their starts, the sounds
/// placed at the player, and the sources of the steps, the voice and the effects allocated.
#[doc(alias = "func_8009D4D8")]
pub fn init_sounds<W: SoundsBounds>(world: &mut W, player: PlayerSlot) {
    let sounds = &mut world.player_mut(player).sounds;
    sounds.hop_cycle = 0;
    sounds.positional = 1;
    sounds.step_cycle = 0;
    sounds.step_index = 0;
    sounds.cleared_10 = 0;
    let step = world.allocate_source();
    world.player_mut(player).sounds.step_source = step;
    world.set_source_release_policy(step, 3);
    set_up_own_source(world, step);
    let sounds = &mut world.player_mut(player).sounds;
    sounds.loop_pitch = 1.0;
    sounds.loop_source = None;
    let voice = world.allocate_source();
    world.player_mut(player).sounds.voice_source = voice;
    set_up_own_source(world, voice);
    let effect = world.allocate_source();
    world.player_mut(player).sounds.effect_source = effect;
    set_up_own_source(world, effect);
    world.player_mut(player).sounds.spare_source = None;
}

/// Gives the player's sources back (`func_8009D5E0`): the slide loop's if it plays, the steps',
/// the effects', the voice's and the spare one if set.
#[doc(alias = "func_8009D5E0")]
pub fn free_sounds<W: SoundsBounds>(world: &mut W, player: PlayerSlot) {
    let sounds = world.player(player).sounds;
    if let Some(source) = sounds.loop_source {
        world.finish_source(source);
    }
    world.finish_source(sounds.step_source);
    world.finish_source(sounds.effect_source);
    world.finish_source(sounds.voice_source);
    if let Some(source) = sounds.spare_source {
        world.finish_source(source);
    }
}

/// Starts a sound source at the player (`func_8009D454`): with no source a new one is set up by
/// the table's script first; the given script then runs on the source, positional at the player.
/// Returns the source's id.
#[doc(alias = "func_8009D454")]
pub fn start_source<W: SoundsBounds>(
    world: &mut W,
    player: PlayerSlot,
    source: Option<SourceId>,
    script: SoundScriptRef,
) -> SourceId {
    let position = world.player(player).position.get();
    let mut source = source.filter(|source| !source.is_none());
    if source.is_none() {
        let setup = world.players().effects.sounds.new_source_script;
        source = world
            .run_sound_script(None, Some(&position), Some(setup))
            .filter(|source| !source.is_none());
    }
    world
        .run_sound_script(source, Some(&position), Some(script))
        .unwrap_or(SourceId::NONE)
}

/// Runs a script at the player's position on a new source and plays it (`func_8009D4A8`).
/// No caller in the game (decomp dd255b2).
#[doc(alias = "func_8009D4A8")]
pub fn play_script_at_player<W: SoundsBounds + SoundSourceServices>(
    world: &mut W,
    player: PlayerSlot,
    script: SoundScriptRef,
) {
    let position = world.player(player).position.get();
    world.play_script_at(&position, script);
}

/// Plays the slide's loop (`func_8009D658`): the first call sets the loop's source up; every
/// call lets the pitch drift by a random step within 0.9 to 1.5, places the source at the
/// player and plays it.
#[doc(alias = "func_8009D658")]
pub fn play_slide_loop<W: SoundsBounds + SoundSourceServices>(world: &mut W, player: PlayerSlot) {
    if world.player(player).sounds.loop_source.is_none() {
        let source = world.allocate_source();
        world.player_mut(player).sounds.loop_source = (!source.is_none()).then_some(source);
        let slot = world.player(player).slot.0;
        world.set_source_sound(source, 0x410);
        world.set_slide_loop_stop_callback(source, slot);
        world.set_source_volume(source, 0x6D60);
        world.set_source_release_policy(source, 2);
        set_up_own_source(world, source);
    }
    let source = world
        .player(player)
        .sounds
        .loop_source
        .unwrap_or(SourceId::NONE);
    let position = world.player(player).position.get();
    let step = world.rng_mut().next_unit() * 0.1 - 0.05;
    let pitch = world.player(player).sounds.loop_pitch + step;
    let pitch = min_f32(max_f32(pitch, 0.9), 1.5);
    world.player_mut(player).sounds.loop_pitch = pitch;
    world.set_source_position(source, &position);
    world.set_source_pitch(source, pitch);
    world.play_source(Some(source));
}

/// Plays the next sound of the hop cycle on the voice at a random pitch (`func_8009D7A4`; the
/// cycle has three steps).
///
/// # Panics
///
/// "play_hop_cycle: the hop cycle N is beside the table" (glitch candidate: the cycle is 0 to 2
/// and the table has the entries; the original reads beside it).
#[doc(alias = "func_8009D7A4")]
pub fn play_hop_cycle<W: SoundsBounds>(
    world: &mut W,
    player: PlayerSlot,
    pitch_min: f32,
    pitch_max: f32,
) {
    let pitch = world.rng_mut().next_float_in(pitch_min, pitch_max);
    let index = world.player(player).sounds.hop_cycle;
    let sound = usize::try_from(index)
        .ok()
        .and_then(|index| world.players().effects.sounds.hop_cycle.get(index))
        .copied()
        .unwrap_or_else(|| panic!("play_hop_cycle: the hop cycle {index} is beside the table"));
    play_voice_with_volume(world, player, i32::from(sound), pitch, 0x61A8);
    let sounds = &mut world.player_mut(player).sounds;
    sounds.hop_cycle += 1;
    if sounds.hop_cycle >= 3 {
        sounds.hop_cycle = 0;
    }
}

/// Plays one of two cries on the voice by a draw (`func_8009D820`).
#[doc(alias = "func_8009D820")]
pub fn play_random_cry<W: SoundsBounds>(world: &mut W, player: PlayerSlot, pitch: f32) {
    let roll = world.rng_mut().next_unit();
    let sound = if roll < 0.5 { 0x585 } else { 0x586 };
    play_voice(world, player, sound, pitch);
}

/// Plays the squawk on the voice (`func_8009D874`).
#[doc(alias = "func_8009D874")]
pub fn play_squawk<W: SoundsBounds>(world: &mut W, player: PlayerSlot) {
    play_voice(world, player, 0x442E, 1.117);
}

/// Plays the next sound of the step cycle on the step source (`func_8009D89C`; the cycle has
/// four steps).
///
/// # Panics
///
/// "play_step_cycle: the step cycle N is beside the table" (glitch candidate, as the hop cycle).
#[doc(alias = "func_8009D89C")]
pub fn play_step_cycle<W: SoundsBounds>(world: &mut W, player: PlayerSlot, pitch: f32) {
    let position = world.player(player).position.get();
    let source = world.player(player).sounds.step_source;
    world.set_source_position(source, &position);
    let index = world.player(player).sounds.step_cycle;
    let sound = usize::try_from(index)
        .ok()
        .and_then(|index| world.players().effects.sounds.step_cycle.get(index))
        .copied()
        .unwrap_or_else(|| panic!("play_step_cycle: the step cycle {index} is beside the table"));
    world.set_source_sound(source, i32::from(sound));
    world.set_source_pitch(source, pitch);
    world.play_source(Some(source));
    let sounds = &mut world.player_mut(player).sounds;
    sounds.step_cycle += 1;
    if sounds.step_cycle >= 4 {
        sounds.step_cycle = 0;
    }
}

/// Plays a sound on the step source (`func_8009D940`): the flags split off, the source placed
/// at the player, given the sound, pitch and volume, and played.
fn play_on_step_source<W: SoundsBounds>(
    world: &mut W,
    player: PlayerSlot,
    sound: i32,
    pitch: f32,
    volume: i32,
) {
    let (sound, pitch) = split_sound_flags(world, sound, pitch);
    let position = world.player(player).position.get();
    let source = world.player(player).sounds.step_source;
    world.set_source_position(source, &position);
    world.set_source_sound(source, sound);
    world.set_source_pitch(source, pitch);
    world.set_source_volume(source, volume as u32);
    world.play_source(Some(source));
}

/// Plays the next sound of the transformation's step list (`func_8009D9D4` for the first list,
/// `func_8009DA40` for the second): the index advances, or restarts at 0 after the last entry.
#[doc(alias = "func_8009D9D4")]
#[doc(alias = "func_8009DA40")]
pub fn play_step_sound<W: SoundsBounds + StepSoundWorld>(
    world: &mut W,
    player: PlayerSlot,
    second_list: bool,
) {
    let index = world.player(player).sounds.step_index;
    let step = world.step_sound(player, second_list, index);
    world.player_mut(player).sounds.step_index = if step.more { index + 1 } else { 0 };
    play_on_step_source(world, player, step.sound, step.pitch, step.volume);
}

/// Plays a sound on the voice source at the plain volume (`func_8009DE38`).
#[doc(alias = "func_8009DE38")]
pub fn play_voice<W: SoundsBounds>(world: &mut W, player: PlayerSlot, sound: i32, pitch: f32) {
    let source = world.player(player).sounds.voice_source;
    play_on_source(world, player, source, sound, pitch, VOICE_VOLUME);
}

/// [`play_voice`] at a pitch drawn between two (`func_8009DE74`).
#[doc(alias = "func_8009DE74")]
pub fn play_voice_random_pitch<W: SoundsBounds>(
    world: &mut W,
    player: PlayerSlot,
    sound: i32,
    pitch_min: f32,
    pitch_max: f32,
) {
    let pitch = world.rng_mut().next_float_in(pitch_min, pitch_max);
    play_voice(world, player, sound, pitch);
}

/// [`play_voice`] at a pitch and a volume drawn between two each (`func_8009DEC0`).
#[doc(alias = "func_8009DEC0")]
pub fn play_voice_random<W: SoundsBounds>(
    world: &mut W,
    player: PlayerSlot,
    sound: i32,
    pitch_min: f32,
    pitch_max: f32,
    volume_min: i32,
    volume_max: i32,
) {
    let pitch = world.rng_mut().next_float_in(pitch_min, pitch_max);
    let volume = world.rng_mut().next_int_in(volume_min, volume_max);
    let source = world.player(player).sounds.voice_source;
    play_on_source(world, player, source, sound, pitch, volume);
}

/// Plays a sound on the voice source at a volume (`func_8009DF18`).
#[doc(alias = "func_8009DF18")]
pub fn play_voice_with_volume<W: SoundsBounds>(
    world: &mut W,
    player: PlayerSlot,
    sound: i32,
    pitch: f32,
    volume: i32,
) {
    let source = world.player(player).sounds.voice_source;
    play_on_source(world, player, source, sound, pitch, volume);
}

/// Plays a sound on the effect source at the plain volume (`func_8009DF58`).
#[doc(alias = "func_8009DF58")]
pub fn play_effect<W: SoundsBounds>(world: &mut W, player: PlayerSlot, sound: i32, pitch: f32) {
    play_effect_with_volume(world, player, sound, pitch, VOICE_VOLUME);
}

/// [`play_effect_with_volume`] at a pitch and a volume drawn between two each (`func_8009DFD4`).
#[doc(alias = "func_8009DFD4")]
pub fn play_effect_random<W: SoundsBounds>(
    world: &mut W,
    player: PlayerSlot,
    sound: i32,
    pitch_min: f32,
    pitch_max: f32,
    volume_min: i32,
    volume_max: i32,
) {
    let pitch = world.rng_mut().next_float_in(pitch_min, pitch_max);
    let volume = world.rng_mut().next_int_in(volume_min, volume_max);
    play_effect_with_volume(world, player, sound, pitch, volume);
}

/// The death cry at full volume (`func_8009E02C`). No caller in the game (decomp dd255b2).
#[doc(alias = "func_8009E02C")]
pub fn play_death_cry_full<W: SoundsBounds>(world: &mut W, player: PlayerSlot) {
    play_voice_with_volume(world, player, 0x417, 0.8, 0x7FFF);
}

/// The death cry, low (`func_8009E058`).
#[doc(alias = "func_8009E058")]
pub fn play_death_cry_low<W: SoundsBounds>(world: &mut W, player: PlayerSlot) {
    play_voice_with_volume(world, player, 0x417, 0.8, 0x4650);
}

/// The death cry (`func_8009E084`). No caller in the game (decomp dd255b2).
#[doc(alias = "func_8009E084")]
pub fn play_death_cry<W: SoundsBounds>(world: &mut W, player: PlayerSlot) {
    play_voice_with_volume(world, player, 0x417, 1.0, 14000);
}

/// Places the effect source at the player (`func_8009DDDC`).
#[doc(alias = "func_8009DDDC")]
pub fn place_effect_source<W: SoundsBounds>(world: &mut W, player: PlayerSlot) {
    let position = world.player(player).position.get();
    let source = world.player(player).sounds.effect_source;
    world.set_source_position(source, &position);
}

/// Whether the voice's source plays (`func_8009DE14`, declared `void`: the callee's result stays in
/// the register \[D\]). No caller in the game (decomp dd255b2).
#[doc(alias = "func_8009DE14")]
pub fn voice_playing<W: SoundsBounds + SoundSourceServices>(
    world: &mut W,
    player: PlayerSlot,
) -> bool {
    let source = world.player(player).sounds.voice_source;
    world.source_is_playing(source)
}

/// Stops the step source (`func_8009E0B8`). No caller in the game (decomp dd255b2).
#[doc(alias = "func_8009E0B8")]
pub fn stop_step_source<W: SoundsBounds + SoundSourceServices>(world: &mut W, player: PlayerSlot) {
    let source = world.player(player).sounds.step_source;
    world.stop_source(source);
}

/// Stops the voice (`func_8009E0DC`).
#[doc(alias = "func_8009E0DC")]
pub fn stop_voice<W: SoundsBounds + SoundSourceServices>(world: &mut W, player: PlayerSlot) {
    let source = world.player(player).sounds.voice_source;
    world.stop_source(source);
}

/// Stops the effect source (`func_8009E100`).
#[doc(alias = "func_8009E100")]
pub fn stop_effect_source<W: SoundsBounds + SoundSourceServices>(
    world: &mut W,
    player: PlayerSlot,
) {
    let source = world.player(player).sounds.effect_source;
    world.stop_source(source);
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

    #[test]
    fn a_step_sound_defaults_to_the_last_entry() {
        let step = StepSound::default();
        assert!(!step.more);
        assert_eq!(step.sound, 0);
    }
}
