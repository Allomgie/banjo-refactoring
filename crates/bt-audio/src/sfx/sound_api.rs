//! The game's wrappers around the sound player (`core2/1EB5C70.c`): the
//! player's fixed configuration, and the calls that start a sound and change
//! its pan, pitch, volume and effect mix.
//!
//! # What is ported
//!
//! All ten functions of the TU (decomp `dd255b2`):
//!
//! | Original | Rust |
//! |---|---|
//! | `func_800DC380` | [`init_sound_player`] |
//! | `func_800DC3D4` | [`start_sound`] |
//! | `func_800DC42C` | [`set_sound_pitch`] |
//! | `func_800DC454` | [`set_sound_volume`] |
//! | `func_800DC48C` | [`set_sound_fx_mix`] |
//! | `func_800DC4B0` | [`set_sound_pan`] |
//! | `func_800DC4D4` | [`stop_sound_if_alive`] |
//! | `func_800DC508` | [`sound_phase`] |
//! | `func_800DC528` | [`first_instrument_wave_count`] |
//! | `func_800DC548` | [`wave_is_sustained`] |
//!
//! # Equivalence decisions
//!
//! - **The names follow the masks, not the comments.** The comment of
//!   `func_800DC4B0` says it sets the pitch; it posts the event `0x4`, which
//!   `bt_audio::engine::sndplayer` names [`SoundEventKind::SET_PAN`], and the
//!   caller (`func_800C191C`) passes a pan. `func_800DC42C` posts `0x10`, the
//!   pitch (finding D).
//! - **The pitch is a float.** The original's setter and its callers carry
//!   the pitch factor as an `s32` (the bits of the float, passed on as the
//!   event's data word). The port takes the `f32` and posts its bits.
//! - **The configuration has no heap.** `func_800DC380` fills the player's
//!   config block, asks `func_80012EDC` for the player's heap block, stores
//!   its address in the block and starts the player (`func_8001EB10`). The
//!   port has no heap (D-20): [`init_sound_player`] gives the environment the
//!   [`PlayerConfig`] and the environment creates the player
//!   ([`SoundPlayback::create_sound_player`]).
//! - **Two functions take their arguments from the caller's registers.**
//!   `func_800DC508` and `func_800DC548` are declared without parameters, and
//!   their callee gets the registers the caller left (the sound, and the
//!   instrument and wave number). They are ported with the arguments they
//!   are called with (finding D).
//! - **A function without a caller.** `func_800DC508` and `func_800DC528`
//!   have no caller in the game (decomp `dd255b2`).

use bt_assets::RomSource;
use bt_assets::sound::{Pool, SoundBanks};
use bt_core::time::FrameCounter;

use super::{Context, Environment, SoundPlayback, VoiceTable};
use crate::engine::sndplayer::{
    HandleId, PlayParams, PlayerConfig, SoundDefinition, SoundEventKind, SoundId,
};

/// The configuration the game creates the sound player with: 50 sounds, 256
/// events, 24 voices and 64 volume groups.
pub const SOUND_PLAYER_CONFIG: PlayerConfig = PlayerConfig {
    sound_count: 0x32,
    event_count: 0x100,
    max_voices: 0x18,
    group_count: 0x40,
};

/// Creates the sound player with [`SOUND_PLAYER_CONFIG`].
#[doc(alias = "func_800DC380")]
pub fn init_sound_player(env: &mut impl SoundPlayback) {
    env.create_sound_player(&SOUND_PLAYER_CONFIG);
}

/// Starts a sound effect: `sound_id` is the game's number less 1001, and the
/// sound player's number is one more. The sound is stored in the voice
/// handle `owner`.
#[doc(alias = "func_800DC3D4")]
#[allow(clippy::too_many_arguments)]
pub fn start_sound<E: Environment, R: RomSource>(
    ctx: &mut Context<'_, E, R>,
    voices: &mut VoiceTable,
    sound_id: i32,
    pitch: f32,
    volume: u16,
    pan: u8,
    fx_mix: u8,
    owner: HandleId,
) {
    let params = PlayParams {
        volume,
        pan,
        pitch,
        fx_mix,
        fx_bus: 0,
    };
    ctx.env.play_sound(
        ctx.banks,
        ctx.rom,
        ctx.frames,
        voices,
        sound_id.wrapping_add(1) as i16,
        params,
        owner,
    );
}

/// Sets the pitch factor of a sound.
#[doc(alias = "func_800DC42C")]
pub fn set_sound_pitch(env: &mut impl SoundPlayback, sound: Option<SoundId>, pitch: f32) {
    env.post_sound_event(sound, SoundEventKind::SET_PITCH, pitch.to_bits());
}

/// Sets the volume of a sound, at most 0x7FFF.
#[doc(alias = "func_800DC454")]
pub fn set_sound_volume(env: &mut impl SoundPlayback, sound: Option<SoundId>, volume: u16) {
    let volume = if volume >= 0x8000 { 0x7FFF } else { volume };
    env.post_sound_event(sound, SoundEventKind::SET_VOLUME, u32::from(volume));
}

/// Sets the effect mix of a sound (the 32 bits of `mix` are the event's
/// data).
#[doc(alias = "func_800DC48C")]
pub fn set_sound_fx_mix(env: &mut impl SoundPlayback, sound: Option<SoundId>, mix: i32) {
    env.post_sound_event(sound, SoundEventKind::SET_FX_MIX, mix as u32);
}

/// Sets the pan of a sound.
#[doc(alias = "func_800DC4B0")]
pub fn set_sound_pan(env: &mut impl SoundPlayback, sound: Option<SoundId>, pan: i32) {
    env.post_sound_event(sound, SoundEventKind::SET_PAN, pan as u32);
}

/// Asks a sound to stop if it is alive (not none, and its phase is not
/// 0).
#[doc(alias = "func_800DC4D4")]
pub fn stop_sound_if_alive(env: &mut impl SoundPlayback, sound: Option<SoundId>) {
    if let Some(sound) = sound
        && env.sound_phase(sound) != 0
    {
        env.stop_sound(sound);
    }
}

/// The phase of a sound as the sound player's byte (`func_800DC508`).
///
/// No caller in the game (decomp `dd255b2`).
#[doc(alias = "func_800DC508")]
pub fn sound_phase(env: &mut impl SoundPlayback, sound: SoundId) -> u8 {
    env.sound_phase(sound)
}

/// The number of waves of instrument 0, the sound effects' instrument
/// (`func_800DC528`).
///
/// No caller in the game (decomp `dd255b2`).
#[doc(alias = "func_800DC528")]
pub fn first_instrument_wave_count(banks: &SoundBanks) -> i32 {
    i32::from(banks.instrument_wave_count(0))
}

/// Whether wave `wave` of instrument `instrument` in the sound effects'
/// pool has no decay (its record's second word is -1), looking it up in the
/// wave cache (`func_800DC548`).
#[doc(alias = "func_800DC548")]
pub fn wave_is_sustained(
    banks: &mut SoundBanks,
    rom: &impl RomSource,
    frames: &FrameCounter,
    instrument: i32,
    wave: i32,
) -> bool {
    let slot = banks.wave(rom, frames, instrument, wave, Pool::SoundEffects);
    SoundDefinition::parse(&banks.waves[slot.index()]).is_sustained()
}
