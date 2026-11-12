//! Rare's modified libultra audio library, ported faithfully (ARCHITECTURE
//! §4.7): the event queue, the sound player, the compact MIDI sequence and
//! its player.
//!
//! # What is ported here
//!
//! This file holds what the players share:
//!
//! - [`cents_to_ratio`], from `core1/1E3ECA0.c` (decomp `dd255b2`):
//!   `func_80027170`, libultra's `alCents2Ratio`. The other function of that
//!   TU, `func_80027200` (it clears the synthesizer's client list), belongs
//!   to `bt_platform::audio_backend`.
//! - [`Synthesizer`], the interface between the players and the synthesizer
//!   (`bt_platform::audio_backend`, ported in phase 2, ARCHITECTURE D-13).
//!   It is not an original function: every method stands for one call of a
//!   player into the synthesizer's API (the table below). The players are
//!   compared against the original with those calls replaced by stubs
//!   (R-7.4), and the test adapter implements the trait by recording them.
//!
//! A player that needs a wave record calls `SoundBanks::wave` of
//! `bt_assets::sound` itself. A lookup that misses reads the ROM, so the
//! players take the ROM (`bt_assets::RomSource`, the re-export of
//! `bt_rom`'s reading interface) and the game's frame counter, and pass
//! them on; they never read the ROM themselves (R-3.2, ARCHITECTURE D-26).
//!
//! The submodules are the event queue ([`evtq`]), the sound player
//! ([`sndplayer`]), the compact MIDI sequence ([`cseq`]) and the sequence
//! player ([`seqplayer`]).
//!
//! # The synthesizer interface
//!
//! | Method | Original call | What the original does |
//! |---|---|---|
//! | [`Synthesizer::add_client`] | `func_800267F0` (the sound player's copy of `alSynAddPlayer`) | links the player into the synthesizer's client list, which runs the player's handler |
//! | [`Synthesizer::allocate_voice`] | `func_800268D0` (`alSynAllocVoice`) | gives the voice a physical voice, stealing one if needed |
//! | [`Synthesizer::start_voice`] | `func_80026CB0` (`alSynStartVoiceParams`) | starts the wave with pitch, volume, pan and effect mix |
//! | [`Synthesizer::set_volume`] | `func_80026BE0` (`alSynSetVol`) | ramps the volume |
//! | [`Synthesizer::set_pan`] | `func_80026DE0` (`alSynSetPan`) | |
//! | [`Synthesizer::set_pitch`] | `func_80026E90` (`alSynSetPitch`) | |
//! | [`Synthesizer::set_fx_mix`] | `func_80026F40` (`alSynSetFXMix`) | |
//! | [`Synthesizer::stop_voice`] | `func_80026FF0` (`alSynStopVoice`) | |
//! | [`Synthesizer::free_voice`] | `func_80027090` (`alSynFreeVoice`) | |
//! | [`Synthesizer::set_fx_bus`] | a store into the voice record (`fxBus`) | |
//! | [`Synthesizer::fx_bus_count`] | a read of the synthesizer (`D_800411F4` + 0x3C) | |
//!
//! The sequence player uses the same methods (it registers through
//! `func_80026860`, the sequence players' copy of `alSynAddPlayer`) and these
//! on top:
//!
//! | Method | Original call | What the original does |
//! |---|---|---|
//! | [`Synthesizer::set_priority`] | `func_8002C5A0` (`alSynSetPriority`) | a store into the voice record |
//! | [`Synthesizer::set_filter_enabled`] | `func_8002A890` | posts Rare's parameter 0x12 to the physical voice |
//! | [`Synthesizer::set_filter_frequency`] | `func_8002A7E0` | posts Rare's parameter 0x13 |
//! | [`Synthesizer::set_delay`] | `func_8002AB30` | posts Rare's parameter 0x11 |
//! | [`Synthesizer::set_fx_parameter`] | `func_8002A940`, then `func_8002AA30` | finds the effect of a bus and sets a parameter of one of its delay sections |
//! | [`Synthesizer::set_fx_filter_parameter`] | `func_8002A9B8`, then `func_8002AA74` | finds the filter of a bus and sets a parameter of it |
//! | [`Synthesizer::samples_left`] | a read of the client node (+0x10, libultra's `samplesLeft`) | the synthesizer writes it before it runs the client's handler |
//!
//! # Equivalence decisions
//!
//! - **Voices are named, not embedded.** In the original a player embeds a
//!   voice record (libultra's `ALVoice`, 0x1C bytes) in each of its sound or
//!   note states and passes its address to the synthesizer, which keeps
//!   pointers in both directions and writes into the record (also into the
//!   record of another client, when it steals a voice). The port leaves the
//!   record to the synthesizer and names a voice by a [`VoiceId`]: the
//!   client the synthesizer returned from [`Synthesizer::add_client`] and
//!   the index of the state in that client. The two places where the sound
//!   player touches the record or the synthesizer directly are methods as
//!   well ([`Synthesizer::set_fx_bus`], [`Synthesizer::fx_bus_count`]).
//! - **Registration returns the client.** The original passes the player's
//!   own address and its handler; the synthesizer calls the handler from the
//!   audio frame. Here the owner of the players calls their handlers, and
//!   registration only yields the [`ClientId`] that names the client's
//!   voices.
//! - **The squaring loop is kept.** [`cents_to_ratio`] multiplies by
//!   squaring like the original, so the results are the same bit for bit; a
//!   `powf` would not be (R-4.5a).
//! - **`cents_to_ratio(i32::MIN)` panics.** The original negates the argument
//!   and shifts it right arithmetically until it is zero, which never happens
//!   for the one value whose negation is negative: the loop does not end. The
//!   port panics instead of hanging. No caller can pass it (the callers pass
//!   a key number times 100, a detune byte, a pitch bend or a vibrato depth).
//! - **Subnormal results (B-10).** Far below any pitch the game uses (from
//!   about -151,000 cents, 126 octaves down) the result is subnormal: the
//!   console flushes it to zero, the host keeps it. Listed in
//!   `docs/DEVIATIONS.md` §5; unreachable.

pub mod cseq;
pub mod evtq;
pub mod seqplayer;
pub mod sndplayer;

use bt_assets::sound::WaveSlot;

/// The ratio of one cent, `2^(1/1200)`, as the original's `float` literal.
const CENT_UP: f32 = 1.000_577_8;
/// The ratio of minus one cent, `2^(-1/1200)`, as the original's literal.
const CENT_DOWN: f32 = 0.999_422_55;

/// The frequency ratio of an interval in cents (hundredths of a semitone):
/// `2^(cents / 1200)`, computed by squaring the ratio of one cent.
///
/// The players use it for the pitch of a key relative to the sample's key,
/// for detune, pitch bend and vibrato.
///
/// # Panics
///
/// For `i32::MIN`, where the original's loop never ends (see the module
/// documentation).
#[doc(alias = "func_80027170")]
pub fn cents_to_ratio(cents: i32) -> f32 {
    assert!(
        cents != i32::MIN,
        "cents_to_ratio(i32::MIN): the original never returns"
    );
    let base = if cents >= 0 { CENT_UP } else { CENT_DOWN };
    power_by_squaring(base, cents.unsigned_abs())
}

/// `base` to the power of `exponent`, in the players' order: the result is
/// multiplied by the base's square powers from the lowest bit of the
/// exponent up, each in `f32`. The three originals that do this
/// (`func_80027170`, `func_80028B74`, `func_80021C10`) loop over a
/// non-negative `s32` or a `u8`, whose bits are the same.
pub(crate) fn power_by_squaring(base: f32, exponent: u32) -> f32 {
    let mut base = base;
    let mut remaining = exponent;
    let mut power = 1.0f32;
    while remaining != 0 {
        if remaining & 1 != 0 {
            power *= base;
        }
        base *= base;
        remaining >>= 1;
    }
    power
}

/// A client of the synthesizer: a player that owns voices. The synthesizer
/// hands it out when the player registers ([`Synthesizer::add_client`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct ClientId(pub u32);

/// One voice of a client: the voice record that the original embeds in the
/// client's state number `index`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct VoiceId {
    /// The player that owns the voice.
    pub client: ClientId,
    /// The index of the sound or note state in that player.
    pub index: usize,
}

/// What a client asks for when it allocates a voice (libultra's
/// `ALVoiceConfig`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VoiceConfig {
    /// The priority; a voice of the same or a lower priority may be stolen
    /// for it.
    pub priority: i16,
    /// The effect bus the voice feeds.
    pub fx_bus: i16,
    /// libultra's `unityPitch` flag (play the sample at its own rate), a
    /// byte the synthesizer tests against 0. Both players pass 0.
    pub unity_pitch: bool,
}

/// The parameters of a voice start (`func_80026CB0`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct VoiceStart {
    /// The wave record whose wave table (at +0x18 of the record) is played.
    pub wave: WaveSlot,
    /// The pitch as a frequency ratio.
    pub pitch: f32,
    /// The volume the attack ramps to.
    pub volume: i16,
    /// The pan, 0 (left) to 127 (right).
    pub pan: u8,
    /// The effect mix, 0 to 127; bit 7 is passed through as the sound's own
    /// bit 7.
    pub fx_mix: u8,
    /// The length of the volume ramp in microseconds (the attack time).
    pub attack_time: i32,
    /// Rare's additions to the voice start, which the synthesizer stores in
    /// the physical voice: a flag, a frequency and a delay amount. The
    /// sequence player fills them per channel (a filter switch and cutoff,
    /// and the channel's delay byte, by the names of its locals); the sound
    /// player passes zero for all three. The flag is the channel's
    /// controller value as the sequence set it: the players test it against
    /// 0, but the synthesizer stores the byte, so it stays one.
    pub filter_enabled: u8,
    /// See [`VoiceStart::filter_enabled`].
    pub filter_frequency: f32,
    /// See [`VoiceStart::filter_enabled`].
    pub delay: u8,
}

/// The synthesizer as the players use it: one method per call of the
/// original into the synthesizer's API (see the module documentation).
/// `bt_platform::audio_backend` implements it.
pub trait Synthesizer {
    /// Registers a player and returns the name of the client.
    fn add_client(&mut self) -> ClientId;

    /// The number of effect buses.
    fn fx_bus_count(&self) -> i32;

    /// Gives the voice a physical voice. Returns `false` if none is free and
    /// none can be stolen.
    fn allocate_voice(&mut self, voice: VoiceId, config: VoiceConfig) -> bool;

    /// Starts a wave on the voice.
    fn start_voice(&mut self, voice: VoiceId, start: VoiceStart);

    /// Ramps the voice to `volume` over `ramp_time` microseconds.
    fn set_volume(&mut self, voice: VoiceId, volume: i16, ramp_time: i32);

    /// Sets the pan, 0 to 127.
    fn set_pan(&mut self, voice: VoiceId, pan: u8);

    /// Sets the pitch as a frequency ratio.
    fn set_pitch(&mut self, voice: VoiceId, ratio: f32);

    /// Sets the effect mix.
    fn set_fx_mix(&mut self, voice: VoiceId, mix: u8);

    /// Moves a voice that is playing to another effect bus.
    fn set_fx_bus(&mut self, voice: VoiceId, bus: i16);

    /// Stops the voice.
    fn stop_voice(&mut self, voice: VoiceId);

    /// Returns the voice's physical voice to the synthesizer.
    fn free_voice(&mut self, voice: VoiceId);

    /// Sets the priority of a voice that is allocated: a voice of the same
    /// or a lower priority may be stolen.
    fn set_priority(&mut self, voice: VoiceId, priority: i16);

    /// Switches Rare's per-voice filter on (not 0) or off (see
    /// [`VoiceStart::filter_enabled`]).
    fn set_filter_enabled(&mut self, voice: VoiceId, enabled: u8);

    /// Sets the frequency of Rare's per-voice filter (see
    /// [`VoiceStart::filter_frequency`]).
    fn set_filter_frequency(&mut self, voice: VoiceId, frequency: f32);

    /// Sets Rare's delay amount of a voice (see [`VoiceStart::delay`]).
    fn set_delay(&mut self, voice: VoiceId, delay: u8);

    /// Sets a parameter of the effect of bus `bus`: `parameter` is the
    /// number of a delay section times 8 plus the parameter's own number
    /// (0 to 7). Does nothing if the bus has no such effect.
    fn set_fx_parameter(&mut self, bus: u8, parameter: i16, value: i32);

    /// Sets parameter `parameter` (8 or above) of the filter of bus `bus`.
    /// Does nothing if the bus has no such effect.
    fn set_fx_filter_parameter(&mut self, bus: u8, parameter: u8, value: i32);

    /// The samples of the current audio frame that are left when the
    /// client's handler runs (libultra's `samplesLeft` of the client).
    fn samples_left(&self, client: ClientId) -> i32;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zero_cents_is_unison() {
        assert_eq!(cents_to_ratio(0), 1.0);
    }

    #[test]
    fn one_cent_is_the_literal() {
        assert_eq!(cents_to_ratio(1), CENT_UP);
        assert_eq!(cents_to_ratio(-1), CENT_DOWN);
    }

    #[test]
    fn an_octave_is_about_two() {
        assert!((cents_to_ratio(1200) - 2.0).abs() < 1e-3);
        assert!((cents_to_ratio(-1200) - 0.5).abs() < 1e-3);
    }

    #[test]
    #[should_panic(expected = "never returns")]
    fn the_smallest_integer_panics() {
        cents_to_ratio(i32::MIN);
    }
}
