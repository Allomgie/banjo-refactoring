//! The six sequence-player slots: loading, starting, stopping and switching
//! tracks, the volume, the per-frame update of the changes that wait, the
//! channel mask and the tempo ramp.
//!
//! # What is ported
//!
//! From `core1/1E2E730.c` (all of it but `func_80016C00`, see below) and the
//! music part of `core1/1E2F380.c` (decomp `dd255b2`):
//!
//! | Original | Rust |
//! |---|---|
//! | `func_80016C00` | [`Music::start_up`] |
//! | `func_80016DA0`, `func_80016DF8`, `func_80016E7C` | [`Music::load_track`], [`Music::unload_track`], [`Music::unload_unused_tracks`] |
//! | `func_80016ED0` | [`Music::start_track`] |
//! | `func_80017070` | [`Music::track_channel_mask_of_slot`] |
//! | `func_800170D4` | [`Music::channel_mask_of_slot`] |
//! | `func_80017108`, `func_80017210` | [`Music::slot_track`], [`Music::slot_player_state`] |
//! | `func_8001713C` | [`Music::switch_track`] |
//! | `func_80017244` | [`Music::stop_all`] |
//! | `func_800172D4`, `func_80017330`, `func_800173B0` | [`Music::queue_track`], [`Music::mute_or_restart`], [`Music::queue_unmute`] |
//! | `func_80017404` | [`Music::set_volume`] |
//! | `func_800174C0` | [`Music::set_tempo`] |
//! | `func_80017534` | [`Music::set_fx_mix_adjustment`] |
//! | `func_800175A0` | [`Music::read_sequence_ticks`] |
//! | `func_800175F0` | [`Music::update`] |
//! | `func_80017764` | [`MusicTables::track_volume`] |
//! | `func_80017778`, `func_800177C4` | [`Music::is_idle`], [`Music::is_muted_and_idle`] |
//! | `func_80017810` | [`Music::player`] |
//! | `core1/1E2F380.c` `func_80017850`, `func_80017864` | [`Music::refresh_channels_of_slot`], [`Music::reset_channel_state`] |
//! | `func_800178C4` | [`Music::set_channel_mask`] |
//! | `func_80017D74`, `func_80017EC0` | [`Music::ramp_tempo`], [`Music::step_tempo_ramp`] |
//!
//! The start-up, `func_80016C00`, is [`Music::start_up`]. It is **not compared
//! against the original yet** (assumption A, see the report): its callees (the
//! sound banks' start-up, the audio heap, the six players, the oscillators) are
//! verified in their own specifications, its own part (the probe of the asset
//! table, the constants, the order, the stop of every slot) by unit tests; an
//! oracle case needs the heap, the ROM-DMA of the sound banks and six players
//! at once.
//!
//! # Equivalence decisions
//!
//! - **The queue's counter.** `func_800175F0` waits for the player's event
//!   queue counter (the word at player +0x58) to be 0. The counter has no
//!   field in the port ([`crate::engine::evtq::EventQueue`]): in the original
//!   only the queue's constructor writes it (0), so it is always 0, and the
//!   update does not look at it (assumption A; the oracle's worlds keep it
//!   0, as the game does).
//! - **Missing arguments (D).** `func_80017D74` and `func_80017EC0` call
//!   `func_80017810()` without its slot argument: the register still holds
//!   it. The port passes the slot.
//! - **`func_80017778` has no `return` on its not-idle path.** The compiled
//!   function leaves 0 in `$v0` there, which both callers test, so the
//!   port returns `false`.
//! - **Slot numbers.** The original takes a `u8` (or an `s32`) and indexes
//!   its six slots without a check; the port's index panics for a slot of 6
//!   or more where the original reads and writes what lies behind
//!   `D_80079FA0` (category G, latent: every caller passes 0 to 5).
//! - **The tables.** The default volume of track `n` is read at index `n`
//!   without a check; a track of 168 or more panics in the port where the
//!   original reads the words after the table (G, latent: the track numbers
//!   are those of the game's music).

use bt_assets::RomSource;
use bt_assets::sound::{Pool, SoundBanks};
use bt_core::math::float::{truncate_to_i32, truncate_to_u32};
use bt_core::time::FrameCounter;

use crate::engine::Synthesizer;
use crate::engine::cseq::CompactSequence;
use crate::engine::seqplayer::{
    NoteLengths, OscillatorPool, PlayerState, SemitoneRatios, SequencePlayer, SequencePlayerConfig,
};

use super::theme::ThemeState;
use super::tracks::TrackSlot;
use super::zone::ZoneState;
use super::{
    CHANNELS, FIRST_TRACK_ASSET, Music, MusicEnvironment, MusicSlot, MusicTables, SLOT_COUNT,
};

/// The type an unused entry of the asset table has (`func_800D738C` answers
/// it); the start-up counts the tracks by looking for the last entry that is
/// not one.
pub const UNUSED_ASSET_TYPE: u32 = 4;

/// The asset id the start-up probes first when it counts the tracks: the
/// last id that a track could have.
const TRACK_PROBE_START: i32 = 0x1ED7;

/// The start-up stops looking below this asset id (the first track is
/// `FIRST_TRACK_ASSET`, 0x1DDD).
const TRACK_PROBE_FLOOR: i32 = 0x1DDE;

/// The asset id one before the first track: the number of tracks is the id
/// of the last one that is used, less this.
const TRACK_COUNT_BASE: i32 = 0x1DDC;

/// The voices, queue items and channels of each player the start-up makes,
/// and the oscillators the six share.
const PLAYER_VOICES: i32 = 0x18;
const PLAYER_EVENTS: i32 = 0x78;
const PLAYER_CHANNELS: u8 = 0x20;
const OSCILLATORS: i32 = 0x30;

/// The halfword in front of the default volumes in the build: alignment
/// padding of zeros.
const BEFORE_THE_TABLE: u16 = 0;

/// The tracks that [`Music::mute_or_restart`] restarts instead of muting.
const RESTARTED_TRACKS: [i16; 2] = [0x10, 0x18];

/// The frames a slot waits after its player has been told to play.
const PLAY_SETTLE_FRAMES: u8 = 2;

/// The scale of a tempo ramp: the original ramps in steps per frame at 30
/// frames a second.
const RAMP_FRAMES_PER_SECOND: f32 = 30.0;

/// The tenths of a second a channel fade's time is counted in.
const FADE_TIME_UNITS_PER_SECOND: f32 = 10.0;

/// `u32` to `f32` as IDO compiles the cast: a signed conversion, and for a
/// value with the high bit set 2^32 added in single precision (the same as
/// the conversion in `engine::cseq`).
fn u32_to_f32(value: u32) -> f32 {
    let signed = value as i32;
    let converted = signed as f32;
    if signed < 0 {
        converted + 4_294_967_296.0
    } else {
        converted
    }
}

/// The big-endian word of a sequence's data at `offset`.
///
/// # Panics
///
/// If the data is shorter (the original reads what lies behind the asset;
/// no sequence of the ROM is that short).
fn header_word(sequence: &CompactSequence, offset: usize) -> u32 {
    let data = sequence.data();
    u32::from_be_bytes(data[offset..offset + 4].try_into().unwrap())
}

impl MusicTables {
    /// The default volume of `track`; 0 for track -1, where the original
    /// reads the halfword in front of its table (assumption A, which the
    /// oracle checks against the build's data).
    ///
    /// # Panics
    ///
    /// For a track the table has no entry for.
    #[doc(alias = "func_80017764")]
    pub fn track_volume(&self, track: i32) -> u16 {
        if track == -1 {
            // The stop of a track asks for track -1: the original reads the
            // halfword in front of the table, which the build fills with 0.
            return BEFORE_THE_TABLE;
        }
        self.track_volumes[track as usize]
    }
}

impl Music {
    /// The start-up: loads the instrument table of the sound banks, counts
    /// the tracks the asset table holds, makes the shared oscillators and the
    /// six players, and stops every slot.
    ///
    /// The counting looks at the type of the last possible track and, while
    /// it is [`UNUSED_ASSET_TYPE`], at the ones before it; the number of
    /// tracks is the id of the last used one less 0x1DDC.
    ///
    /// The slots start as the original's `.bss` is: every flag and number
    /// 0, in particular the track of every slot, which the first stop sets
    /// to -1 (and, because it is not -1 yet, tells its player to stop).
    #[doc(alias = "func_80016C00")]
    pub fn start_up(
        rom: &impl RomSource,
        banks: &mut SoundBanks,
        env: &mut dyn MusicEnvironment,
        synth: &mut dyn Synthesizer,
        tables: MusicTables,
        semitones: SemitoneRatios,
    ) -> Music {
        banks.init(rom);
        let mut last = TRACK_PROBE_START;
        if env.asset_type(last) == UNUSED_ASSET_TYPE {
            loop {
                last -= 1;
                if last < TRACK_PROBE_FLOOR {
                    break;
                }
                if env.asset_type(last) != UNUSED_ASSET_TYPE {
                    break;
                }
            }
        }
        let track_count = last.wrapping_sub(TRACK_COUNT_BASE) as u16;
        let mut config = SequencePlayerConfig {
            max_voices: PLAYER_VOICES,
            max_events: PLAYER_EVENTS,
            max_channels: PLAYER_CHANNELS,
            debug_flags: 0,
            oscillators: false,
        };
        let oscillators = OscillatorPool::install(&mut config, OSCILLATORS);
        let slots = std::array::from_fn(|_| MusicSlot {
            volume: 0,
            change_pending: false,
            muted: false,
            settle_frames: 0,
            hold: false,
            player: SequencePlayer::new(&config, semitones, synth),
            track: 0,
            pending_track: 0,
        });
        let mut music = Music {
            slots,
            track_count,
            channel_levels: [0; CHANNELS],
            tempo_target: [0; SLOT_COUNT],
            tempo_step: [0; SLOT_COUNT],
            audible_channels: [0; SLOT_COUNT],
            refresh_channels: [false; SLOT_COUNT],
            tracks: std::array::from_fn(|_| TrackSlot::default()),
            fades_pending: false,
            paused: false,
            default_pair: [0.0; 2],
            tracks_ready: false,
            theme: ThemeState::default(),
            zone: ZoneState::default(),
            tables,
            oscillators,
            note_lengths: NoteLengths::default(),
        };
        music.stop_all(env);
        music
    }

    /// The asset id of a track.
    fn track_asset(track: i32) -> i32 {
        track.wrapping_add(FIRST_TRACK_ASSET)
    }

    /// Makes the sequence of `track` resident: if the cache has no entry for
    /// it, loads it (as a map asset if `map_asset` is set, which the
    /// original passes as its second argument) and counts a holder and a
    /// pin.
    #[doc(alias = "func_80016DA0")]
    pub fn load_track(&mut self, env: &mut dyn MusicEnvironment, track: i32, map_asset: bool) {
        let asset = Self::track_asset(track);
        if !env.asset_is_cached(asset) {
            if map_asset {
                env.mark_next_load_as_map_asset();
            }
            // The result is not used: the load is what counts.
            let _ = env.load_asset(asset);
            env.hold_last_asset();
            env.pin_last_asset();
        }
    }

    /// Gives the sequence of `track` back to the cache unless a slot plays
    /// it.
    #[doc(alias = "func_80016DF8")]
    pub fn unload_track(&mut self, env: &mut dyn MusicEnvironment, track: i32) {
        let asset = Self::track_asset(track);
        if env.asset_is_cached(asset) {
            if self.slots.iter().any(|slot| i32::from(slot.track) == track) {
                return;
            }
            env.unpin_asset(asset);
            env.release_asset(asset);
            env.evict_asset(asset);
        }
    }

    /// Gives back every track no slot plays.
    #[doc(alias = "func_80016E7C")]
    pub fn unload_unused_tracks(&mut self, env: &mut dyn MusicEnvironment) {
        for track in 0..i32::from(self.track_count) {
            self.unload_track(env, track);
        }
    }

    /// Starts `track` on a slot; track -1 stops the slot.
    ///
    /// A slot that plays another track is stopped first and waited for. The
    /// new track's sequence is taken from the cache, the player is told
    /// about it and its volume, and plays.
    ///
    /// # Panics
    ///
    /// If the cache has no sequence for the track (the original reads
    /// address 0).
    #[doc(alias = "func_80016ED0")]
    pub fn start_track(&mut self, env: &mut dyn MusicEnvironment, slot: usize, track: i32) {
        if track == -1 {
            if i32::from(self.slots[slot].track) != track {
                self.slots[slot].player.stop();
            }
            self.slots[slot].track = track as i16;
            return;
        }

        if self.slots[slot].track != -1 {
            self.start_track(env, slot, -1);
        }
        self.wait_until_stopped(env, slot);

        let entry = &mut self.slots[slot];
        entry.change_pending = false;
        entry.muted = false;
        entry.track = track as i16;
        entry.hold = false;
        let loaded = i32::from(entry.track);
        self.load_track(env, loaded, true);
        let data = env
            .load_asset(Self::track_asset(loaded))
            .expect("music: the cache has no sequence for the track");
        self.slots[slot].player.sequence = Some(CompactSequence::new(data));
        self.slots[slot].player.set_sequence();
        self.refresh_channels_of_slot(slot);
        if self.slots[slot].track != -1 {
            let mask = self.track_channel_mask(i32::from(self.slots[slot].track));
            self.set_channel_mask(slot, mask, 0.0);
        }
        self.ramp_tempo(slot, -1, 0.0);
        let volume = self.slots[slot].volume;
        self.slots[slot].player.set_volume(volume);
        self.slots[slot].player.play();
        self.slots[slot].settle_frames = PLAY_SETTLE_FRAMES;
    }

    /// The mask of the channels the slot's sequence has: one bit per track
    /// of the sequence's header, or all 32 bits if the player has no
    /// sequence.
    #[doc(alias = "func_80017070")]
    pub fn track_channel_mask_of_slot(&self, slot: usize) -> u32 {
        match self.slots[slot].player.target() {
            None => u32::MAX,
            Some(sequence) => {
                let tracks = header_word(sequence, 4);
                let shift = 0x20u32.wrapping_sub(tracks);
                // The shifts use the low five bits of the amount, as the
                // processor's do.
                u32::MAX.wrapping_shl(shift).wrapping_shr(shift)
            }
        }
    }

    /// The channels of the slot's player that are audible
    /// ([`SequencePlayer::channel_mask`]).
    #[doc(alias = "func_800170D4")]
    pub fn channel_mask_of_slot(&self, slot: usize) -> i32 {
        self.slots[slot].player.channel_mask as i32
    }

    /// The track the slot has loaded, or -1.
    #[doc(alias = "func_80017108")]
    pub fn slot_track(&self, slot: usize) -> i16 {
        self.slots[slot].track
    }

    /// The state of the slot's player (0 stopped, 1 playing, 2 stopping).
    #[doc(alias = "func_80017210")]
    pub fn slot_player_state(&self, slot: usize) -> i32 {
        self.slots[slot].player.state as i32
    }

    /// Switches a slot to `track`: stops the one it plays, waits for the
    /// player, takes the sequence off the player, unloads the old track and
    /// starts the new one. A slot that plays nothing, or the track it
    /// already plays, is started (or restarted) at once.
    #[doc(alias = "func_8001713C")]
    pub fn switch_track(&mut self, env: &mut dyn MusicEnvironment, slot: usize, track: i32) {
        let old_track = i32::from(self.slots[slot].track);
        if track == old_track || old_track == -1 {
            self.start_track(env, slot, track);
            return;
        }
        self.start_track(env, slot, -1);
        self.wait_until_stopped(env, slot);
        self.slots[slot].player.has_target = false;
        self.unload_track(env, old_track);
        self.start_track(env, slot, track);
    }

    /// Stops every slot and waits until every player has stopped.
    #[doc(alias = "func_80017244")]
    pub fn stop_all(&mut self, env: &mut dyn MusicEnvironment) {
        for slot in 0..SLOT_COUNT {
            self.start_track(env, slot, -1);
        }
        let _time = env.clock(&mut self.slots);
        loop {
            let mut busy = 0;
            for slot in 0..SLOT_COUNT {
                if self.slot_player_state(slot) != 0 {
                    busy += 1;
                }
            }
            let _time = env.clock(&mut self.slots);
            if busy == 0 {
                break;
            }
        }
    }

    /// Reads the clock once and then while the slot's player has not
    /// stopped: the original's busy-wait on the audio thread.
    fn wait_until_stopped(&mut self, env: &mut dyn MusicEnvironment, slot: usize) {
        let _time = env.clock(&mut self.slots);
        while self.slots[slot].player.state != PlayerState::Stopped {
            let _time = env.clock(&mut self.slots);
        }
    }

    /// Queues `track` for the slot at its default volume: the per-frame
    /// update starts it.
    #[doc(alias = "func_800172D4")]
    pub fn queue_track(&mut self, slot: usize, track: u32) {
        let entry = &mut self.slots[slot];
        entry.pending_track = track as i16;
        entry.change_pending = true;
        entry.hold = true;
        entry.muted = false;
        entry.volume = self.tables.track_volume(track as i32) as i16;
    }

    /// Takes a slot's track off the air at the next update: a track in
    /// `RESTARTED_TRACKS` (0x10 and 0x18) is queued to start again, any other is muted
    /// (stopped, kept loaded, volume 0).
    #[doc(alias = "func_80017330")]
    pub fn mute_or_restart(&mut self, slot: usize) {
        let entry = &mut self.slots[slot];
        if RESTARTED_TRACKS.contains(&entry.track) {
            entry.change_pending = true;
            entry.muted = false;
            entry.pending_track = entry.track;
        } else {
            entry.pending_track = -1;
            entry.muted = true;
            entry.change_pending = true;
            entry.hold = true;
            entry.volume = 0;
        }
    }

    /// Queues a muted slot to play again at `volume`.
    #[doc(alias = "func_800173B0")]
    pub fn queue_unmute(&mut self, slot: usize, volume: i16) {
        let entry = &mut self.slots[slot];
        entry.muted = true;
        entry.change_pending = true;
        entry.hold = true;
        entry.volume = volume;
        entry.pending_track = entry.track;
    }

    /// Sets the volume of a slot and of its player. Volume 0 on a slot that
    /// plays mutes it ([`Music::mute_or_restart`]); a volume on a muted slot
    /// queues it to play again ([`Music::queue_unmute`]).
    #[doc(alias = "func_80017404")]
    pub fn set_volume(&mut self, slot: usize, volume: i16) {
        self.slots[slot].volume = volume;
        self.slots[slot].player.set_volume(volume);
        if self.slots[slot].muted && volume != 0 {
            self.queue_unmute(slot, volume);
            return;
        }
        if !self.slots[slot].muted && volume == 0 && !self.is_idle(slot) {
            self.mute_or_restart(slot);
        }
    }

    /// Sets the slot's tempo at once (the ramp with no seconds,
    /// [`Music::ramp_tempo`]) while its player plays and no change waits.
    #[doc(alias = "func_800174C0")]
    pub fn set_tempo(&mut self, slot: usize, tempo: i32) {
        if !self.is_idle(slot) && !self.slots[slot].change_pending {
            self.ramp_tempo(slot, tempo, 0.0);
        }
    }

    /// Sets the adjustment of the effect mix of the slot's player
    /// ([`SequencePlayer::set_fx_mix_adjustment`]) unless the player is
    /// idle.
    ///
    /// The original takes the two floats as `s32` and passes them on
    /// unchanged to a callee that takes `f32` (the register carries the same
    /// bits; D).
    #[doc(alias = "func_80017534")]
    pub fn set_fx_mix_adjustment(&mut self, slot: usize, offset: f32, scale: f32) {
        if !self.is_idle(slot) {
            self.slots[slot].player.set_fx_mix_adjustment(offset, scale);
        }
    }

    /// Reads the position of the slot's sequence (`func_80025668` in the
    /// original) and does nothing with it. No caller in the game (decomp
    /// `dd255b2`).
    #[doc(alias = "func_800175A0")]
    pub fn read_sequence_ticks(&self, slot: usize) {
        if let Some(sequence) = &self.slots[slot].player.sequence {
            let _ = sequence.ticks();
        }
    }

    /// The per-frame update of the six slots: the changes that wait (a stop,
    /// a play, a switch to the pending track) and the settle counters.
    ///
    /// It also evicts the sound effects' waves that nothing asked for
    /// lately (`func_800E96B0(0)`), first.
    #[doc(alias = "func_800175F0")]
    pub fn update(
        &mut self,
        env: &mut dyn MusicEnvironment,
        banks: &mut SoundBanks,
        frames: &FrameCounter,
    ) {
        banks.evict_idle(Pool::SoundEffects, frames);
        for slot in 0..SLOT_COUNT {
            match self.slots[slot].player.state {
                PlayerState::Stopping => {}
                PlayerState::Playing => {
                    let entry = &mut self.slots[slot];
                    if entry.change_pending && !entry.hold && entry.settle_frames == 0 {
                        entry.player.stop();
                        if entry.muted {
                            entry.change_pending = false;
                        }
                    } else {
                        entry.hold = false;
                    }
                    if entry.settle_frames > 0 {
                        entry.settle_frames -= 1;
                    }
                }
                PlayerState::Stopped => {
                    let entry = &mut self.slots[slot];
                    // The queue's counter (player +0x58) is always 0.
                    if entry.change_pending && entry.settle_frames == 0 {
                        if entry.muted {
                            entry.player.play();
                            entry.settle_frames = PLAY_SETTLE_FRAMES;
                        } else {
                            let pending = i32::from(entry.pending_track);
                            self.switch_track(env, slot, pending);
                        }
                        let entry = &mut self.slots[slot];
                        entry.muted = false;
                        entry.change_pending = false;
                        entry.hold = false;
                        let volume = entry.volume;
                        self.set_volume(slot, volume);
                    }
                    let entry = &mut self.slots[slot];
                    if entry.settle_frames > 0 {
                        entry.settle_frames -= 1;
                    }
                }
            }
        }
    }

    /// Whether the slot's player has stopped and the slot is not muted.
    ///
    /// The original, `func_80017778`, has no `return` for a player that has
    /// not stopped; the code it compiles to leaves 0, which is what the port
    /// returns.
    #[doc(alias = "func_80017778")]
    pub fn is_idle(&self, slot: usize) -> bool {
        let entry = &self.slots[slot];
        entry.player.state == PlayerState::Stopped && !entry.muted
    }

    /// Whether the slot's player has stopped and the slot is muted.
    #[doc(alias = "func_800177C4")]
    pub fn is_muted_and_idle(&self, slot: usize) -> bool {
        let entry = &self.slots[slot];
        entry.player.state == PlayerState::Stopped && entry.muted
    }

    /// The slot's sequence player.
    #[doc(alias = "func_80017810")]
    pub fn player(&self, slot: usize) -> &SequencePlayer {
        &self.slots[slot].player
    }

    /// The slot's sequence player, to change.
    pub fn player_mut(&mut self, slot: usize) -> &mut SequencePlayer {
        &mut self.slots[slot].player
    }

    /// Makes the next [`Music::set_channel_mask`] of the slot write every
    /// channel, not only those that changed.
    #[doc(alias = "func_80017850")]
    pub fn refresh_channels_of_slot(&mut self, slot: usize) {
        self.refresh_channels[slot] = true;
    }

    /// Resets the level every channel returns to (0xFF) and makes every
    /// slot write all its channels next.
    #[doc(alias = "func_80017864")]
    pub fn reset_channel_state(&mut self) {
        self.channel_levels = [0xFF; CHANNELS];
        self.refresh_channels = [true; SLOT_COUNT];
    }

    /// Whether channel `channel` of the slot has to be written: when the
    /// slot refreshes or when its audible state differs from the last one.
    fn channel_changed(&self, slot: usize, mask: u32, channel: u32) -> bool {
        let bit = 1u32.wrapping_shl(channel);
        self.refresh_channels[slot] || (mask & bit) != (self.audible_channels[slot] & bit)
    }

    /// Switches the channels of a slot's sequence on and off: a channel in
    /// `mask` returns to its level ([`Music::channel_levels`]), one that is
    /// not goes to level 0. With `seconds` 0 the levels are set at once
    /// ([`SequencePlayer::set_channel_level`]); otherwise each channel
    /// fades ([`SequencePlayer::fade_channel`]) in that time. Returns
    /// whether the player has a sequence (the channels of a player without
    /// one are all 32, set at once).
    ///
    /// # Panics
    ///
    /// Where the conversion of the number of fade steps stops the console
    /// (a tempo of 0).
    #[doc(alias = "func_800178C4")]
    pub fn set_channel_mask(&mut self, slot: usize, mask: u32, seconds: f32) -> bool {
        let Some(sequence) = self.slots[slot].player.target() else {
            for channel in 0..CHANNELS as u32 {
                if self.channel_changed(slot, mask, channel) {
                    let level = if mask & 1u32.wrapping_shl(channel) != 0 {
                        self.channel_levels[channel as usize]
                    } else {
                        0
                    };
                    self.slots[slot]
                        .player
                        .set_channel_level(channel as i32, level);
                }
            }
            self.audible_channels[slot] = mask;
            self.channel_levels = [0xFF; CHANNELS];
            return false;
        };
        let division = header_word(sequence, 0);
        let count = header_word(sequence, 4);
        let tempo = self.slots[slot].player.tempo() as u32;
        let microseconds = seconds * self.tables.microseconds_per_second;
        let steps = truncate_to_u32(microseconds * u32_to_f32(division) / u32_to_f32(tempo));
        if steps == 0 {
            for channel in 0..count {
                if self.channel_changed(slot, mask, channel) {
                    let level = if mask & 1u32.wrapping_shl(channel) != 0 {
                        self.channel_levels[channel as usize]
                    } else {
                        0
                    };
                    self.slots[slot]
                        .player
                        .set_channel_level(channel as i32, level);
                }
            }
            self.audible_channels[slot] = mask;
        } else {
            for channel in 0..count {
                if self.channel_changed(slot, mask, channel) {
                    let level = if mask & 1u32.wrapping_shl(channel) != 0 {
                        self.channel_levels[channel as usize]
                    } else {
                        0
                    };
                    let player = &mut self.slots[slot].player;
                    player.channels[channel as usize].fade_time =
                        truncate_to_u32(seconds * FADE_TIME_UNITS_PER_SECOND) as u8;
                    player.fade_channel(channel as i32, level);
                }
            }
            self.audible_channels[slot] = mask;
        }
        for channel in 0..count {
            self.channel_levels[channel as usize] = 0xFF;
        }
        true
    }

    /// Asks for tempo `tempo` (microseconds per quarter note) on a slot's
    /// player: at once with `seconds` 0, otherwise as a ramp that
    /// [`Music::step_tempo_ramp`] follows, one step per update. A tempo of
    /// -1 cancels the ramp. Returns whether the player has a sequence.
    ///
    /// # Panics
    ///
    /// Where the conversion of the step stops the console.
    #[doc(alias = "func_80017D74")]
    pub fn ramp_tempo(&mut self, slot: usize, tempo: i32, seconds: f32) -> bool {
        if !self.slots[slot].player.has_target {
            self.tempo_target[slot] = -1;
            self.tempo_step[slot] = 0;
            return false;
        }
        if tempo == -1 {
            self.tempo_target[slot] = -1;
            self.tempo_step[slot] = 0;
            return true;
        }
        if tempo != self.tempo_target[slot] {
            let current = self.slots[slot].player.tempo();
            if seconds == 0.0 {
                self.slots[slot].player.set_tempo(tempo);
                self.tempo_target[slot] = tempo;
                return true;
            }
            let difference = if current < tempo {
                tempo.wrapping_sub(current)
            } else {
                current.wrapping_sub(tempo)
            };
            self.tempo_target[slot] = tempo;
            self.tempo_step[slot] =
                truncate_to_i32(difference as f32 / (seconds * RAMP_FRAMES_PER_SECOND));
        }
        true
    }

    /// One step of a slot's tempo ramp, while the player plays a sequence:
    /// the tempo moves by the step towards the target, and the ramp ends
    /// when it gets there.
    #[doc(alias = "func_80017EC0")]
    pub fn step_tempo_ramp(&mut self, slot: usize) {
        if !(self.slots[slot].player.has_target
            && self.tempo_step[slot] != 0
            && !self.is_idle(slot))
        {
            return;
        }
        let step = self.tempo_step[slot];
        let target = self.tempo_target[slot];
        let mut tempo = self.slots[slot].player.tempo();
        if tempo == target {
            self.tempo_step[slot] = 0;
            return;
        }
        if step.wrapping_add(tempo) < target {
            tempo = step.wrapping_add(tempo);
        } else if target < tempo.wrapping_sub(step) {
            tempo = tempo.wrapping_sub(step);
        } else {
            tempo = target;
            self.tempo_step[slot] = 0;
        }
        self.slots[slot].player.set_tempo(tempo);
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use bt_assets::sound::PoolLimits;

    use super::*;
    use crate::engine::{ClientId, VoiceConfig, VoiceId, VoiceStart};

    /// A ROM of zeros: the instrument table is empty.
    struct ZeroRom;

    impl RomSource for ZeroRom {
        fn read(&self, _offset: u32, dst: &mut [u8]) {
            dst.fill(0);
        }
    }

    #[derive(Default)]
    struct Synth {
        clients: u32,
    }

    impl Synthesizer for Synth {
        fn add_client(&mut self) -> ClientId {
            self.clients += 1;
            ClientId(self.clients)
        }
        fn fx_bus_count(&self) -> i32 {
            0
        }
        fn allocate_voice(&mut self, _: VoiceId, _: VoiceConfig) -> bool {
            true
        }
        fn start_voice(&mut self, _: VoiceId, _: VoiceStart) {}
        fn set_volume(&mut self, _: VoiceId, _: i16, _: i32) {}
        fn set_pan(&mut self, _: VoiceId, _: u8) {}
        fn set_pitch(&mut self, _: VoiceId, _: f32) {}
        fn set_fx_mix(&mut self, _: VoiceId, _: u8) {}
        fn set_fx_bus(&mut self, _: VoiceId, _: i16) {}
        fn stop_voice(&mut self, _: VoiceId) {}
        fn free_voice(&mut self, _: VoiceId) {}
        fn set_priority(&mut self, _: VoiceId, _: i16) {}
        fn set_filter_enabled(&mut self, _: VoiceId, _: u8) {}
        fn set_filter_frequency(&mut self, _: VoiceId, _: f32) {}
        fn set_delay(&mut self, _: VoiceId, _: u8) {}
        fn set_fx_parameter(&mut self, _: u8, _: i16, _: i32) {}
        fn set_fx_filter_parameter(&mut self, _: u8, _: u8, _: i32) {}
        fn samples_left(&self, _: ClientId) -> i32 {
            0
        }
    }

    /// An environment whose asset table has used entries up to `last_used`.
    struct Env {
        last_used: i32,
        probes: Vec<i32>,
        clock_reads: usize,
    }

    impl MusicEnvironment for Env {
        fn asset_type(&mut self, id: i32) -> u32 {
            self.probes.push(id);
            if id <= self.last_used {
                9
            } else {
                UNUSED_ASSET_TYPE
            }
        }
        fn asset_is_cached(&mut self, _: i32) -> bool {
            false
        }
        fn mark_next_load_as_map_asset(&mut self) {}
        fn load_asset(&mut self, _: i32) -> Option<Vec<u8>> {
            None
        }
        fn hold_last_asset(&mut self) {}
        fn pin_last_asset(&mut self) {}
        fn unpin_asset(&mut self, _: i32) {}
        fn release_asset(&mut self, _: i32) {}
        fn evict_asset(&mut self, _: i32) {}
        fn set_progress_flag(&mut self, _: i32) {}
        fn progress_flag(&mut self, _: i32) -> i32 {
            0
        }
        fn take_progress_flag(&mut self, _: i32) -> i32 {
            0
        }
        fn current_map(&mut self) -> i32 {
            0
        }
        fn game_mode(&mut self) -> u8 {
            0
        }
        fn clock(&mut self, _: &mut [MusicSlot; SLOT_COUNT]) -> u64 {
            self.clock_reads += 1;
            0
        }
    }

    /// A music in its start-up state, on an asset table with tracks up to 0x1EA0.
    pub(crate) fn started() -> Music {
        let (mut music, mut env) = start_up(0x1EA0);
        music.start_tracks(&mut env);
        music
    }

    fn start_up(last_used: i32) -> (Music, Env) {
        let limits = PoolLimits::from_words([50, 0], [79, 50]).unwrap();
        let mut banks = SoundBanks::new(limits);
        let mut env = Env {
            last_used,
            probes: Vec::new(),
            clock_reads: 0,
        };
        let music = Music::start_up(
            &ZeroRom,
            &mut banks,
            &mut env,
            &mut Synth::default(),
            MusicTables::default(),
            SemitoneRatios::from_words(0, 0),
        );
        (music, env)
    }

    #[test]
    fn the_track_count_is_the_last_used_asset_less_the_base() {
        let (music, env) = start_up(0x1E00);
        assert_eq!(music.track_count, 0x1E00 - 0x1DDC);
        // The probe starts at the last possible track and walks down to the
        // first used one.
        assert_eq!(env.probes.first(), Some(&0x1ED7));
        assert_eq!(env.probes.last(), Some(&0x1E00));
    }

    #[test]
    fn a_table_with_every_track_used_counts_them_all() {
        let (music, env) = start_up(0x1ED7);
        assert_eq!(music.track_count, 0x1ED7 - 0x1DDC);
        assert_eq!(env.probes, [0x1ED7]);
    }

    #[test]
    fn a_table_with_no_track_used_counts_one() {
        let (music, env) = start_up(0);
        // The walk stops below the first track without looking at it: the
        // count is one.
        assert_eq!(music.track_count, 1);
        assert_eq!(env.probes.last(), Some(&0x1DDE));
    }

    #[test]
    fn the_start_up_stops_every_slot() {
        let (music, env) = start_up(0x1EA0);
        // Two reads of the clock: the one before the loop and the one in it.
        assert_eq!(env.clock_reads, 2);
        for slot in &music.slots {
            assert_eq!(slot.track, -1);
            assert_eq!(slot.player.state, PlayerState::Stopped);
            // The stop is posted: the slot's track was 0, not -1.
            assert!(slot.player.queue.links[1].next.is_some());
            assert!(slot.player.oscillators_installed);
            assert_eq!(slot.player.channels.len(), 0x20);
            assert_eq!(slot.player.queue.items.len(), 0x78);
        }
    }
}

#[cfg(test)]
mod manager_tests {
    use super::tests::started;
    use crate::music::tracks::{INSTANT_STEP, fade_step};

    #[test]
    fn a_fade_without_time_is_the_largest_step() {
        assert_eq!(fade_step(0x55F0, 100, 200, 0.0), INSTANT_STEP);
    }

    #[test]
    fn a_fade_without_distance_is_one_step_and_a_target_of_minus_one_is_the_default() {
        assert_eq!(fade_step(0x55F0, 0x55F0, -1, 1.0), 1);
        assert_eq!(fade_step(0x55F0, 0x55F0, 0x55F0, 1.0), 1);
    }

    #[test]
    fn a_fade_takes_steps_of_the_distance_over_thirty_frames_a_second_plus_one() {
        // 3000 over 1 s down: 3000 / 30 + 1 = 101. Up it is -3000 / 30 + 1 =
        // -99, made positive: 99 (the original's rounding of the +1).
        assert_eq!(fade_step(0, 3000, 0, 1.0), 101);
        assert_eq!(fade_step(0, 0, 3000, 1.0), 99);
    }

    #[test]
    fn the_request_list_starts_with_the_base_request_and_takes_the_lowest() {
        let mut music = started();
        music.reset_requests(0, 0x5000, 7);
        assert_eq!(music.lowest_request(0), (0x5000, 7));
        // A lower request of owner 1 wins; its number is kept.
        let (volume, step) = music.add_volume_request(0, 0x2000, 3, 1);
        assert_eq!((volume, step), (0x2000, 3));
        assert_ne!(music.tracks[0].request_numbers[1], 0);
        // A negative volume removes it again and gives back its step.
        let (volume, step) = music.add_volume_request(0, -1, 9, 1);
        assert_eq!((volume, step), (0x5000, 3));
        assert_eq!(music.tracks[0].request_numbers[1], 0);
    }

    #[test]
    fn only_the_listed_tracks_duck_and_a_removal_undoes_an_addition() {
        let mut music = started();
        music.add_duck_for_track(2);
        music.add_duck_for_track(1);
        assert_eq!(music.theme.duck_counts[0xC], 1);
        assert_eq!(
            music.theme.duck_counts.iter().filter(|&&c| c != 0).count(),
            1
        );
        music.remove_duck_for_track(2);
        assert_eq!(music.theme.duck_counts[0xC], 0);
        music.add_duck_for_track(131);
        assert_eq!(music.theme.duck_counts[0xD], 1);
    }

    #[test]
    fn the_slot_search_prefers_the_track_then_the_first_free_slot() {
        let mut music = started();
        music.tracks[2].track = 5;
        music.tracks[4].track = 5;
        assert_eq!(music.track_slot_for(5), Some(2));
        // No slot has track 9: the first free one (a track below 0).
        for slot in 0..6 {
            music.tracks[slot].track = if slot == 3 || slot == 5 {
                -1
            } else {
                slot as i16
            };
        }
        assert_eq!(music.track_slot_for(9), Some(3));
        for slot in 0..6 {
            music.tracks[slot].track = slot as i16;
        }
        assert_eq!(music.track_slot_for(9), None);
    }
}
