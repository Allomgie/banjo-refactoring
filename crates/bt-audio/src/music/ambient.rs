//! The two looping ambient sound sources of the level theme, which the theme
//! starts and stops through the source API of [`crate::sfx`].
//!
//! # What is ported
//!
//! From `core2/1ED68A0.c` (decomp `dd255b2`): `func_800FEDC4`, which starts,
//! updates or stops the looping source of one of the two ambient slots
//! ([`Music::set_ambient_source`]).
//!
//! # State: which original global became which field
//!
//! | Original | Rust |
//! |---|---|
//! | `D_801359C0 + 0x34` (the two source numbers) | [`ThemeState::ambient_handles`](super::theme::ThemeState::ambient_handles) |
//! | `D_801359C0 + 0x36` (the two sound numbers) | [`ThemeState::ambient_sounds`](super::theme::ThemeState::ambient_sounds) |
//! | `D_80123E64` (four records of sound, volume and pitch, ROM content) | [`MusicTables::ambient_sounds`](super::MusicTables::ambient_sounds) |
//! | `D_80123E5E` (the same table, seen from the volume of record 0) | the same field: `D_80123E5E[n][0]` is the volume of record `n - 1` |
//!
//! # Equivalence decisions
//!
//! - **The source API is called for real.** The original calls twelve
//!   functions of `core2/1E9A960.c`; the port calls their Rust counterparts on
//!   the [`SoundSources`] it is given, with the [`Context`] (the environment,
//!   the wave cache, the ROM and the frame counter) the sound sources need.
//!   The ROM is passed on only (D-26).
//! - **A map the callee does not use.** The original passes the current map to
//!   `func_800C3648` as a second argument, which that function ignores and
//!   reads from `func_800EA05C` itself (decomp artefact D). The port makes the
//!   first query ([`sfx::Environment::map_id`]) too and discards it, because
//!   the log of the stubs holds both calls.
//! - **The music is called back through the environment.** A source that ducks
//!   the music asks [`MusicRequests`](crate::sfx::MusicRequests) for it when it
//!   starts or stops. The sources the theme starts do not duck (their state after
//!   `func_800C2E04` is the default), but a handle left in the state from before
//!   can name a source that does. This function does not touch the duck counters
//!   itself, but the [`Music`] is borrowed for the whole call, so the link the
//!   environment holds must go to the duck state apart from it (see the module
//!   documentation of [`crate::music`], "The two modules").
//! - **A sound number outside 0 to 4** indexes behind the table in the original
//!   (the first record after `D_80123E64` in the data); the port panics. The
//!   callers pass 0 to 4 (a finding, G, latent).
//! - **Float to int** goes through `bt_core::math::float::truncate_to_i32`: a
//!   volume factor that makes the product leave the `s32` range stops the
//!   console, and the port panics.

use bt_assets::RomSource;
use bt_core::math::float::truncate_to_i32;

use super::Music;
use crate::sfx::{self, Context, NO_COUNTDOWN, ReleasePolicy, SoundSources, SourceId};

/// The number of ambient slots the theme has.
pub const AMBIENT_SLOTS: usize = 2;

/// One ambient sound of the theme (`D_80123E64`, 8 bytes): the sound of the
/// sound effects, the volume it plays at before the theme's factor, and its
/// pitch. ROM content.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct AmbientSound {
    /// The sound number of `bt_audio::sfx` (+0x0).
    pub sound: i16,
    /// The volume at factor 1 (+0x2).
    pub volume: i16,
    /// The pitch (+0x4).
    pub pitch: f32,
}

/// The volume of a record at the theme's factor, as the source API takes it
/// (an `s32` parameter): the product is converted like the console does.
fn scaled_volume(record: &AmbientSound, factor: f32) -> u32 {
    let scaled = truncate_to_i32(f32::from(record.volume) * factor);
    scaled as u32
}

impl Music {
    /// The record of an ambient sound number (counted from 1).
    ///
    /// # Panics
    ///
    /// For 0 and for a number behind the table (module documentation).
    fn ambient_record(&self, sound: i32) -> AmbientSound {
        self.tables.ambient_sounds[(sound - 1) as usize]
    }

    /// Starts, updates or stops the looping ambient source of `slot` (0 or
    /// 1): the same sound as before keeps playing at a new volume on the
    /// current map; another sound (or none) ends the old source, by fading
    /// it out over `fade_time` seconds or at once when that is 0, and starts
    /// the new one. `sound` is a record of
    /// [`MusicTables::ambient_sounds`](super::MusicTables::ambient_sounds)
    /// counted from 1, or 0 for none; `volume` is the factor the record's
    /// volume is scaled by.
    ///
    /// # Panics
    ///
    /// For a slot of 2 or more, which the original indexes behind the
    /// theme's state; for a sound number behind the table (module
    /// documentation); where the console stops in the conversion of the
    /// scaled volume.
    #[doc(alias = "func_800FEDC4")]
    pub fn set_ambient_source<E: sfx::Environment, R: RomSource>(
        &mut self,
        sources: &mut SoundSources,
        ctx: &mut Context<'_, E, R>,
        slot: usize,
        sound: i32,
        volume: f32,
        fade_time: f32,
    ) {
        let handle = self.theme.ambient_handles[slot];
        if sound == i32::from(self.theme.ambient_sounds[slot]) && sound != 0 {
            // The original passes the current map; the callee ignores it.
            let _ = ctx.env.map_id();
            sources.set_context_to_current_map(ctx.env, handle);
            let record = self.ambient_record(sound);
            sources.set_volume(handle, scaled_volume(&record, volume));
            return;
        }
        if handle != SourceId::NONE {
            if fade_time != 0.0 {
                sources.start_envelope(handle, 0.0, 0.0, fade_time);
            } else {
                sources.finish(ctx.env, handle);
            }
            self.theme.ambient_handles[slot] = SourceId::NONE;
        }
        if sound != 0 {
            let handle = sources.allocate_source(ctx.env);
            self.theme.ambient_handles[slot] = handle;
            let record = self.ambient_record(sound);
            sources.set_policy(handle, ReleasePolicy::HELD);
            sources.set_sound(handle, i32::from(record.sound));
            sources.set_volume(handle, scaled_volume(&record, volume));
            sources.set_pitch(handle, record.pitch);
            sources.set_countdown(handle, NO_COUNTDOWN);
            sources.set_positional(handle, 0);
            sources.set_positional_flag(handle, 0);
            sources.play(ctx, handle);
        }
        self.theme.ambient_sounds[slot] = sound as i16;
    }
}

#[cfg(test)]
mod tests {
    use bt_assets::RomSource;
    use bt_assets::sound::{PoolLimits, SoundBanks};
    use bt_core::time::FrameCounter;

    use super::*;
    use crate::music::slots::tests::started;
    use crate::sfx::SourceState;
    use crate::sfx::tests::{Mock, sources};

    struct NoRom;

    impl RomSource for NoRom {
        fn read(&self, _offset: u32, _dst: &mut [u8]) {
            unreachable!("no wave is looked up")
        }
    }

    /// A music with two ambient records: sound 1158 at volume 13000 and
    /// pitch 0.6, sound 1642 at volume 10000 and pitch 1.
    fn music_with_sounds() -> Music {
        let mut music = started();
        music.tables.ambient_sounds = vec![
            AmbientSound {
                sound: 1158,
                volume: 13000,
                pitch: 0.6,
            },
            AmbientSound {
                sound: 1642,
                volume: 10000,
                pitch: 1.0,
            },
        ];
        music
    }

    fn banks() -> SoundBanks {
        SoundBanks::new(PoolLimits::from_words([0, 32], [32, 79]).unwrap())
    }

    #[test]
    fn a_new_sound_gets_a_source_with_the_records_values() {
        let mut music = music_with_sounds();
        let mut pool = sources();
        let (mut env, mut banks, frames) = (Mock::default(), banks(), FrameCounter::new());
        let mut ctx = Context {
            env: &mut env,
            banks: &mut banks,
            rom: &NoRom,
            frames: &frames,
        };
        music.set_ambient_source(&mut pool, &mut ctx, 1, 2, 0.5, 1.75);
        let handle = music.theme.ambient_handles[1];
        assert_eq!(handle, SourceId(1));
        assert_eq!(music.theme.ambient_sounds[1], 2);
        let source = pool.source(handle);
        assert_eq!(source.sound, 1642);
        assert_eq!(source.volume, 5000);
        assert_eq!(source.pitch, 1.0);
        assert_eq!(source.countdown, 255);
        assert_eq!(source.positional, 0);
        assert_eq!(source.policy.0, 3);
        assert_eq!(source.state, SourceState::PLAYING);
        // The other slot is untouched.
        assert_eq!(music.theme.ambient_handles[0], SourceId::NONE);
    }

    #[test]
    fn the_same_sound_again_only_changes_the_volume_and_the_map() {
        let mut music = music_with_sounds();
        let mut pool = sources();
        let (mut env, mut banks, frames) = (Mock::default(), banks(), FrameCounter::new());
        let mut ctx = Context {
            env: &mut env,
            banks: &mut banks,
            rom: &NoRom,
            frames: &frames,
        };
        music.set_ambient_source(&mut pool, &mut ctx, 0, 1, 1.0, 0.0);
        let handle = music.theme.ambient_handles[0];
        music.set_ambient_source(&mut pool, &mut ctx, 0, 1, 0.5, 0.0);
        assert_eq!(music.theme.ambient_handles[0], handle);
        assert_eq!(pool.source(handle).volume, 6500);
        assert_eq!(pool.source(handle).context, 1);
        assert!(!pool.source(SourceId(2)).in_use);
    }

    #[test]
    fn another_sound_fades_the_old_source_or_ends_it_at_once() {
        let mut music = music_with_sounds();
        let mut pool = sources();
        let (mut env, mut banks, frames) = (Mock::default(), banks(), FrameCounter::new());
        let mut ctx = Context {
            env: &mut env,
            banks: &mut banks,
            rom: &NoRom,
            frames: &frames,
        };
        music.set_ambient_source(&mut pool, &mut ctx, 0, 1, 1.0, 0.0);
        let first = music.theme.ambient_handles[0];
        // With a fade time the old source gets a timed envelope.
        music.set_ambient_source(&mut pool, &mut ctx, 0, 2, 1.0, 1.5);
        assert!(pool.source(first).timed && pool.source(first).envelope);
        assert_eq!(pool.source(first).decay, 1.5);
        let second = music.theme.ambient_handles[0];
        assert_ne!(second, first);
        // Without one it is finished (state 3) and the slot is empty.
        music.set_ambient_source(&mut pool, &mut ctx, 0, 0, 1.0, 0.0);
        assert_eq!(pool.source(second).state, SourceState::FINISHED);
        assert_eq!(music.theme.ambient_handles[0], SourceId::NONE);
        assert_eq!(music.theme.ambient_sounds[0], 0);
    }

    #[test]
    fn a_sound_number_behind_the_table_panics() {
        let mut music = music_with_sounds();
        let mut pool = sources();
        let (mut env, mut banks, frames) = (Mock::default(), banks(), FrameCounter::new());
        let mut ctx = Context {
            env: &mut env,
            banks: &mut banks,
            rom: &NoRom,
            frames: &frames,
        };
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            music.set_ambient_source(&mut pool, &mut ctx, 0, 3, 1.0, 0.0);
        }));
        assert!(result.is_err());
    }
}
