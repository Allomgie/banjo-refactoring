//! The sequence player: plays a compact MIDI sequence on the voices of the
//! synthesizer, with Rare's channel fades, filter controllers and game
//! messages, and the tremolo and vibrato oscillators of its notes.
//!
//! # What is ported
//!
//! Rare's version of libultra's compact sequence player (`n_alCSPlayer`),
//! 48 functions of eleven TUs (decomp `dd255b2`):
//!
//! | Original | Rust |
//! |---|---|
//! | `core1/1E39740.c` `func_80021C10` | [`vibrato_depth`] |
//! | `func_80021C8C`, `func_80021E1C`, `func_80022060`, `func_80022084` | [`OscillatorPool::start`], [`OscillatorPool::update`], [`OscillatorPool::stop`], [`OscillatorPool::install`] |
//! | `core1/1E39CE0.c` `func_800221B0` | [`SequencePlayer::new`] |
//! | `func_8002241C` | [`SequencePlayer::run`] |
//! | `func_80022D1C` | [`SequencePlayer::next_sequence_event`] |
//! | `func_80022E20`, `func_80022ECC` | [`SequencePlayer::refresh_channel_volume`], [`SequencePlayer::refresh_channel_filter`] |
//! | `func_80023008` | [`SequencePlayer::handle_midi`] |
//! | `func_80024A5C` | [`SequencePlayer::handle_meta`] |
//! | `func_80024C9C` | [`insert_by_delay`] |
//! | `func_80024D90` | [`SequencePlayer::apply_tempo`] |
//! | `func_80024DD8` | [`SequencePlayer::post_next_sequence_event`] |
//! | `func_80024E70` | [`SequencePlayer::set_max_voices`] |
//! | `core1/1E3C9C0.c` `func_80024E90` | [`SequencePlayer::stop`] |
//! | `core1/1E3D9B0.c` `func_80025E80`, `func_80025ED0`, `func_80025F20` | [`SequencePlayer::set_sequence`], [`SequencePlayer::set_volume`], [`SequencePlayer::play`] |
//! | `core1/1E3DAA0.c` `func_80025F70`, `func_80025FE0`, `func_8002603C` | [`SequencePlayer::set_channel_fx_mix`], [`SequencePlayer::set_fx_mix_adjustment`], [`SequencePlayer::set_channel_fx_bus`] |
//! | `core1/1E3DBE0.c` `func_800260B0` | [`SequencePlayer::tempo`] |
//! | `core1/1E3DC30.c` `func_80026100` | [`SequencePlayer::reset_channel_fades`] |
//! | `func_80026188`, `func_800261D0`, `func_800262DC` | [`SequencePlayer::silence_channel`], [`SequencePlayer::enable_channel`], [`SequencePlayer::set_channel_level`] |
//! | `func_80026238`, `func_8002628C` | [`SequencePlayer::fade_channel`], [`SequencePlayer::set_channel_fx_flag`] |
//! | `core1/1E3DE60.c` `func_80026330` | [`SequencePlayer::set_tempo`] |
//! | `core1/1E3EDE0.c` `func_80028B74` | [`SemitoneRatios::ratio`] |
//! | `core1/1E411A0.c` `func_80029670`, `func_80029A04`, `func_80029B18` | [`SequencePlayer::unmap_voice`], [`SequencePlayer::map_voice`], [`SequencePlayer::find_voice`] |
//! | `func_8002976C`, `func_800298E4`, `func_8002A6A4` | [`SequencePlayer::release_voice`], [`SequencePlayer::drop_late_voice_end`], [`SequencePlayer::remove_oscillator_events`] |
//! | `func_80029BA0` | [`SequencePlayer::find_sample`] |
//! | `func_80029D54`, `func_80029E64`, `func_80029F5C`, `func_80029FA0` | [`SequencePlayer::voice_volume`], [`SequencePlayer::voice_fx_mix`], [`SequencePlayer::envelope_time_left`], [`SequencePlayer::voice_pan`] |
//! | `func_8002A024`, `func_8002A0CC`, `func_8002A150`, `func_8002A318` | [`SequencePlayer::reset_channels_for_sequence`], [`SequencePlayer::init_channels`], [`SequencePlayer::reset_channel`], [`SequencePlayer::set_channel_instrument`] |
//! | `core1/1E42810.c` `func_8002ACE0` | [`SequencePlayer::send_midi`] |
//!
//! Nothing is deferred. The other functions of `core1/1E3EDE0.c`,
//! `core1/1E411A0.c` and `core1/1E42810.c` (the reverb, the parameter events
//! of a physical voice, the envelope mixer) belong to
//! `bt_platform::audio_backend`; the player reaches them through
//! [`Synthesizer`].
//!
//! # What the player does
//!
//! The game hands the player a sequence ([`SequencePlayer::sequence`],
//! [`SequencePlayer::set_sequence`]) and posts [`SequencePlayer::play`]. The
//! player's handler ([`SequencePlayer::run`], called by the owner of the
//! players whenever the time it returned has passed) takes the events that
//! are due from its queue. A [`SeqEvent::NextSequenceEvent`] reads the next
//! event of the sequence and posts itself again for the event after it. A
//! note-on finds the sample of the channel's instrument for the key and
//! velocity, maps a voice, starts it on the synthesizer, and posts the
//! events of the note's life: the end of the attack
//! ([`SeqEvent::Envelope`]), the note-off after the note's duration
//! ([`SeqEvent::NoteOff`]), the updates of its oscillators, and at last
//! [`SeqEvent::VoiceEnd`], which gives the voice back. Controllers change the
//! channel and the voices that play on it.
//!
//! Rare's additions to libultra's player:
//!
//! - **32 channels**, one per track of the compact sequence: an event
//!   carries its channel in a byte of its own, not in the status.
//! - **Channel fades** ([`controller::FADE_TIME`], [`controller::FADE_TO`],
//!   [`controller::FADE_STEP`], [`controller::LEVEL`]): a level per channel
//!   that scales the volume of its voices and moves towards a target in
//!   steps, and a mask of the channels that are audible: a note-on of a
//!   channel that is not in the mask starts no voice. The music manager uses
//!   them for the layers of a tune.
//! - **A filter and a delay per voice** ([`controller::FILTER_SWITCH`],
//!   [`controller::FILTER_KEY`], [`controller::DELAY`]).
//! - **Effect buses** ([`controller::FX_BUS`]) and a player-wide adjustment
//!   of the effect mix ([`SeqEvent::FxMixAdjustment`]).
//! - **A relative tempo controller** ([`controller::TEMPO_OFFSET`]).
//! - **Messages to the game** ([`GameMessages`]): for the notes of a channel
//!   that asks for them, and for [`controller::GAME_MESSAGE`].
//!
//! # State: which part of the original became which field
//!
//! | Original | Rust |
//! |---|---|
//! | player +0x00 to +0x10 (the synthesizer's client node) | [`SequencePlayer::client`]; `samplesLeft` is [`Synthesizer::samples_left`] |
//! | +0x14 (the synthesizer, `D_800411F4`) | the `Synthesizer` of the [`Context`] |
//! | +0x18 (the target sequence) | [`SequencePlayer::sequence`], [`SequencePlayer::has_target`] |
//! | +0x1C | [`SequencePlayer::time`] |
//! | +0x20 (the bank) | dropped, see below |
//! | +0x24 | [`SequencePlayer::microseconds_per_tick`] |
//! | +0x28 | [`SequencePlayer::next_delta`] |
//! | +0x2C | [`SequencePlayer::state`] |
//! | +0x30 | [`SequencePlayer::channel_mask`] |
//! | +0x34 | [`SequencePlayer::volume`] |
//! | +0x36 (the number of channels), +0x60 (the channels) | [`SequencePlayer::channels`] |
//! | +0x37 | [`SequencePlayer::debug_flags`] |
//! | +0x38 | [`SequencePlayer::next_event`] |
//! | +0x48 | [`SequencePlayer::queue`] |
//! | +0x5C | [`SequencePlayer::frame_time`] |
//! | +0x64, +0x68, +0x6C (the mapped voices, first and last, and the free ones) | [`SequencePlayer::mapped_head`], [`SequencePlayer::mapped_tail`], [`SequencePlayer::free_head`], over [`SequencePlayer::voices`] and [`SequencePlayer::voice_next`] |
//! | +0x70, +0x74, +0x78 (the oscillator callbacks) | [`SequencePlayer::oscillators_installed`] and the [`Oscillators`] of the [`Context`] |
//! | +0x7C, +0x80 | [`SequencePlayer::fx_mix_offset`], [`SequencePlayer::fx_mix_scale`] |
//! | +0x84 (the game's message queue) | [`SequencePlayer::sends_messages`] and the [`GameMessages`] of the [`Context`] |
//! | +0x88, +0x89 | [`SequencePlayer::max_voices`], [`SequencePlayer::voice_count`] |
//! | `D_8007EA40`, `D_8007EA44` (the free oscillators, their block) | [`OscillatorPool`] |
//! | `D_8007EA50` (32 words, shared by all players) | [`NoteLengths`] |
//! | `D_80041D18`, `D_80041D1C` (initialised data) | [`SemitoneRatios`], read from the ROM |
//!
//! # Equivalence decisions
//!
//! - **Indices for pointers.** A voice is its index in
//!   [`SequencePlayer::voices`], its sample a `WaveSlot` of the wave cache
//!   (`bt_assets::sound`), an oscillator an [`OscillatorId`], the synthesizer's
//!   voice record inside a voice a `VoiceId` (module doc of [`super`]). The
//!   lists keep the original's order: a mapped voice goes to the end of the
//!   mapped list, an unmapped one to the front of the free list, and a new
//!   player's free list starts with its last voice.
//! - **The player owns the sequence struct.** In the original the music
//!   manager keeps one sequence struct beside each player, initialises it in
//!   place for every tune, and hands its address to the player
//!   (`func_80025E80`, one caller); the player's target is that address or
//!   null. Here the struct is [`SequencePlayer::sequence`], which the owner
//!   sets, and the pointer is [`SequencePlayer::has_target`]. So what the
//!   original's target shows at any time (the struct as it is now, also
//!   before the set-sequence event is handled) is what the port's shows. A
//!   set-sequence event that names another struct cannot be expressed; the
//!   game has none.
//! - **Events are an enum.** An event is 16 bytes in the original: a type
//!   code and fields that depend on it. [`SeqEvent`] has one variant per
//!   code the player knows, with the fields the player reads, and
//!   [`SeqEvent::Other`] for any other code (the handler ignores it). The
//!   bytes of an event that its type does not use are whatever the
//!   original's stack held; nothing reads them (assumption A), and the port
//!   does not carry them. That includes the tick count of a MIDI event.
//! - **The oscillators are a trait.** libultra lets the application give the
//!   player three callbacks (start, update, stop); the game installs one set
//!   for all six players, with one pool of oscillators behind it
//!   (`func_80022084`). The callbacks are [`Oscillators`], passed in the
//!   [`Context`] because the pool is shared; [`OscillatorPool`] is the game's
//!   implementation. A trait and not an enum, because the set is open by
//!   design (R-4.3): another implementation is another wave shape. The
//!   protocol is narrowed to what the game's callbacks do: a start that
//!   reports no delay has started nothing.
//! - **Messages are a callback.** The original sends a word to a message
//!   queue of the game (`osSendMesg`, without waiting) in the middle of the
//!   handling of an event. [`GameMessages::send`] is called at the same
//!   point, so the order of messages and synthesizer calls stays.
//! - **No interrupt masking**, as in the event queue.
//! - **The heap disappears.** `func_800221B0` and `func_80022084` take their
//!   blocks from the audio heap (`func_80020EE4`); the port makes `Vec`s
//!   (D-20). The audio heap is cleared at boot, and the port's fresh values
//!   are the same zeros.
//! - **`new` builds the whole player.** The original writes most fields of a
//!   block that is zero at boot. Its first call, `func_80026100`, runs
//!   before the channels exist and loops over the zero channel count of the
//!   block: it only fills the channel mask. The port does the same in that
//!   order.
//! - **The bank is dropped.** The word at +0x20 is cleared at start-up and
//!   passed to `func_8002A024`, which does not read it. A set-bank event
//!   (type 14) is ignored by the handler, as in the original.
//! - **The effect parameter event is two calls in one.** For an event of
//!   type 25 the original asks the synthesizer for the effect of a bus
//!   (`func_8002A940` or `func_8002A9B8`) and, if there is one, sets the
//!   parameter (`func_8002AA30` or `func_8002AA74`). The port makes one call
//!   ([`Synthesizer::set_fx_parameter`],
//!   [`Synthesizer::set_fx_filter_parameter`]); the test for the effect is
//!   the synthesizer's.
//! - **Reads through null stop the port.** A voice without a sample where
//!   one is read, a tempo controller without a sequence: the original reads
//!   low memory, the port panics ([`VOICE_WITHOUT_SAMPLE`],
//!   [`NO_SEQUENCE`]). A consistent player has neither.
//! - **An empty queue stops the handler.** `func_8002241C` loops while the
//!   next event has no delay, and an empty queue reports no delay, so the
//!   original never returns from it. [`SequencePlayer::run`] panics with
//!   [`QUEUE_RAN_EMPTY`]. The player's timer event is always in the queue
//!   (it posts itself again with the item kept for it).
//! - **An oscillator of an unknown kind stops the handler.** The game's
//!   oscillators know two kinds (tremolo 1, vibrato 0x80). For another kind
//!   the update callback leaves the handler's value unwritten, and the
//!   handler uses what its stack held. The port panics with
//!   [`OSCILLATOR_WITHOUT_VALUE`].
//! - **The sustain pedal's release reads the right voice (deviation).** When
//!   the sustain controller goes below 0x40, a voice whose note-off was held
//!   back is released. For the release time the original reads two locals
//!   that this path never sets (the channel and a voice): what a function
//!   that ran before left on the stack. The port uses the channel of the
//!   event and the voice that is released, which is what libultra's source
//!   does. Listed in `docs/DEVIATIONS.md` §1 and in the findings.
//! - **A float cast to an unsigned byte** (the tremolo's gain) follows the
//!   sequence IDO compiles: truncated, and all ones for a result below zero
//!   (a private helper; `docs/PORTING_GUIDE.md` §6.1 says such a cast wraps
//!   below zero, which this function's code does not do: see the findings).
//! - **Float order and traps.** Pitch and frequency products keep the
//!   original's grouping, in `f32`. Conversions go through
//!   `truncate_to_i32`, which panics where the console stops; the one
//!   division that can be 0 / 0 (the step of a fade) panics too. Integer
//!   divisions that the original guards (`break 7`) panic as Rust's do.
//! - **`SemitoneRatios::ratio(i32::MIN)` panics**, where the original's loop
//!   never ends, like [`cents_to_ratio`]. Far below any key (from about 1,500
//!   semitones down) the result is subnormal: the console flushes it to
//!   zero, the host keeps it (B-10, `docs/DEVIATIONS.md` §5; unreachable).
//! - **Functions without a caller** (decomp `dd255b2`):
//!   [`SequencePlayer::set_max_voices`], [`SequencePlayer::set_channel_fx_mix`],
//!   [`SequencePlayer::set_channel_fx_bus`], [`SequencePlayer::silence_channel`],
//!   [`SequencePlayer::enable_channel`] and
//!   [`SequencePlayer::set_channel_fx_flag`] have none.
//!
//! # Findings
//!
//! See `reports/porting/bt_audio/engine/seqplayer.md`.

use bt_assets::sound::{Pool, SoundBanks, WaveRecord, WaveSlot};
use bt_core::collections::{LinkNode, link_insert_after, link_remove};
use bt_core::math::float::truncate_to_i32;
use bt_core::math::trig::sin_radians;

use super::cseq::{CompactSequence, EventKind};
use super::evtq::{EventQueue, FREE_LIST, HEAD_NODES, POST_AT_END, POSTED_LIST, TypedEvent};
use super::{ClientId, Synthesizer, VoiceConfig, VoiceId, VoiceStart, WaveSource, cents_to_ratio};

/// The channels the stop of a player walks, whatever the player has: the
/// tracks of a compact sequence.
pub const CHANNELS: usize = 32;
/// Microseconds between two timer events of a player, and between two
/// updates of an oscillator.
pub const UPDATE_INTERVAL: i32 = 0x3E80;
/// The microseconds per tick of a player without a sequence.
pub const DEFAULT_MICROSECONDS_PER_TICK: i32 = 0x1E8;
/// The volume of a new player.
pub const FULL_VOLUME: i16 = 0x7FFF;
/// The ramp of a volume change after the envelope's step has ended, in
/// microseconds.
pub const MIN_VOLUME_RAMP: i32 = 0x3E8;
/// Microseconds between the end of a voice's release and the event that
/// gives the voice back.
pub const VOICE_END_DELAY: i32 = 0x7D00;
/// Microseconds over which the voices fade when the player stops.
pub const STOP_FADE: i32 = 0xC350;
/// The shortest release of a voice that the sustain pedal lets go.
pub const MIN_PEDAL_RELEASE: i32 = 0x3E80;
/// The fade time a channel gets when a fade starts and none was set: 8
/// steps, at double speed upwards.
pub const DEFAULT_FADE_TIME: u8 = 0x88;
/// The level of a channel that is not faded: its voices play at the
/// channel's volume.
pub const NO_FADE: u8 = 0xFF;
/// The frequency of the key that [`controller::FILTER_KEY`] counts from.
pub const FILTER_BASE_FREQUENCY: f32 = 440.0;
/// The filter frequency of a voice start whose channel has the filter off.
pub const FILTER_OFF_FREQUENCY: f32 = 127.0;
/// Microseconds of a minute: what a tempo in beats per minute divides.
pub const MICROSECONDS_PER_MINUTE: i32 = 0x0393_8700;

/// Message of the panic of [`SequencePlayer::run`] when the queue is empty,
/// where the original never returns.
pub const QUEUE_RAN_EMPTY: &str = "the sequence player's event queue ran empty";
/// Message of the panic where the original reads the sample of a voice that
/// has none.
pub const VOICE_WITHOUT_SAMPLE: &str = "a voice of the sequence player without a sample";
/// Message of the panic where the original reads the sequence of a player
/// that has none.
pub const NO_SEQUENCE: &str = "the sequence player has no sequence";
/// Message of the panic where the original uses a value that the update of
/// an oscillator did not write.
pub const OSCILLATOR_WITHOUT_VALUE: &str = "an oscillator of an unknown kind gives no value";
/// Message of the panic where a fade divides 0 by 0, which stops the
/// console (an invalid operation). The harness reads "out of range" as the
/// console's floating-point exception.
pub const FADE_STEP_INVALID: &str = "the step of a fade, 0 / 0, is out of range";

/// The MIDI status codes the player knows (the high four bits of the status
/// byte).
pub mod status {
    pub const NOTE_OFF: u8 = 0x80;
    pub const NOTE_ON: u8 = 0x90;
    pub const POLY_PRESSURE: u8 = 0xA0;
    pub const CONTROLLER: u8 = 0xB0;
    pub const PROGRAM_CHANGE: u8 = 0xC0;
    pub const CHANNEL_PRESSURE: u8 = 0xD0;
    pub const PITCH_BEND: u8 = 0xE0;
    /// The status of a meta event.
    pub const META: u8 = 0xFF;
    /// The type of the tempo meta event.
    pub const META_TEMPO: u8 = 0x51;
}

/// The controllers the player knows: the standard ones, and Rare's.
pub mod controller {
    /// The channel's volume.
    pub const VOLUME: u8 = 0x07;
    /// The channel's pan.
    pub const PAN: u8 = 0x0A;
    /// The priority of the channel's voices.
    pub const PRIORITY: u8 = 0x10;
    /// Does nothing (Rare).
    pub const IGNORED: u8 = 0x1A;
    /// Sends the low three bits of the value to the game, with the position
    /// in the audio frame (Rare).
    pub const GAME_MESSAGE: u8 = 0x1E;
    /// The high seven bits of the instrument number of the next program
    /// change.
    pub const BANK_SELECT: u8 = 0x20;
    /// Switches the filter of the channel's voices on (not 0) or off (Rare).
    pub const FILTER_SWITCH: u8 = 0x21;
    /// The key of the filter's frequency, 0x40 for no offset from the note
    /// (Rare).
    pub const FILTER_KEY: u8 = 0x22;
    /// The delay amount of the channel's voices (Rare).
    pub const DELAY: u8 = 0x23;
    /// Changes the tempo by the value less 0x40, in beats per minute
    /// (Rare).
    pub const TEMPO_OFFSET: u8 = 0x29;
    /// The sustain pedal: from 0x40 on, note-offs are held back.
    pub const SUSTAIN: u8 = 0x40;
    /// Sets bit 7 of the channel's effect mix from bit 0 of the value, a
    /// flag the synthesizer gets with the mix (Rare).
    pub const FX_FLAG: u8 = 0x41;
    /// The channel's effect mix, the low seven bits.
    pub const FX_MIX: u8 = 0x5B;
    /// The effect bus of the channel's voices, if the synthesizer has it
    /// (Rare).
    pub const FX_BUS: u8 = 0x5C;
    /// Sets the channel's level and its fade target at once; level 0 takes
    /// the channel out of the mask (Rare).
    pub const LEVEL: u8 = 0xFC;
    /// The time of the channel's next fade: steps in the low seven bits,
    /// bit 7 for double speed upwards (Rare).
    pub const FADE_TIME: u8 = 0xFD;
    /// One step of a fade; the player posts it to itself (Rare).
    pub const FADE_STEP: u8 = 0xFE;
    /// Fades the channel's level to the value (Rare).
    pub const FADE_TO: u8 = 0xFF;
}

/// The values of [`Voice::envelope_phase`].
pub mod envelope_phase {
    pub const ATTACK: u8 = 0;
    pub const DECAY: u8 = 1;
    pub const RELEASE: u8 = 3;
}

/// The values of [`Voice::phase`].
pub mod note_phase {
    /// The note is on.
    pub const ON: u8 = 0;
    /// The note is on and the sustain pedal is down.
    pub const SUSTAINED: u8 = 2;
    /// The note is off: the voice is released.
    pub const RELEASED: u8 = 3;
    /// The note is off, and the pedal holds the voice.
    pub const HELD_BY_PEDAL: u8 = 4;
}

/// The bits of [`Voice::oscillators`].
pub mod oscillator_flag {
    pub const TREMOLO: u8 = 0x01;
    pub const VIBRATO: u8 = 0x02;
}

/// The bits of [`Channel::message_flags`]; the bits from bit 2 on are the
/// number the messages carry.
pub mod message_flag {
    /// A note-on of the channel sends a message.
    pub const NOTE_ON: u8 = 0x01;
    /// A note-off of the channel sends a message.
    pub const NOTE_OFF: u8 = 0x02;
}

/// The two ratios `func_80028B74` raises to a power: a semitone up and a
/// semitone down. They are initialised data of the original (`D_80041D18`,
/// `D_80041D1C`), so they are read from the ROM at start-up (R-1.10) and
/// handed to [`SequencePlayer::new`]; their values never appear in the
/// repository.
#[derive(Debug, Clone, Copy, PartialEq)]
#[doc(alias = "D_80041D18")]
#[doc(alias = "D_80041D1C")]
pub struct SemitoneRatios {
    up: f32,
    down: f32,
}

impl SemitoneRatios {
    /// The ratios from the two words of the data segment (`up` is
    /// `D_80041D18`, `down` is `D_80041D1C`).
    pub const fn from_words(up: u32, down: u32) -> SemitoneRatios {
        SemitoneRatios {
            up: f32::from_bits(up),
            down: f32::from_bits(down),
        }
    }

    /// The frequency ratio of an interval in semitones, computed by
    /// squaring the ratio of one semitone. The player uses it for the
    /// frequency of the per-voice filter.
    ///
    /// # Panics
    ///
    /// For `i32::MIN`, where the original's loop never ends.
    #[doc(alias = "func_80028B74")]
    pub fn ratio(&self, semitones: i32) -> f32 {
        assert!(
            semitones != i32::MIN,
            "SemitoneRatios::ratio(i32::MIN): the original never returns"
        );
        let (mut base, mut remaining) = if semitones >= 0 {
            (self.up, semitones)
        } else {
            (self.down, -semitones)
        };
        let mut ratio = 1.0f32;
        while remaining != 0 {
            if remaining & 1 != 0 {
                ratio *= base;
            }
            base *= base;
            remaining >>= 1;
        }
        ratio
    }
}

/// The base of [`vibrato_depth`], as the original's `float` literal.
const VIBRATO_DEPTH_BASE: f32 = 1.030_993;
/// Two pi, as the original's `float` literal.
const TWO_PI: f32 = 6.283_185_5;

/// The depth of a vibrato in cents for a depth setting: 1.030993 to the
/// power of the setting, computed by squaring.
#[doc(alias = "func_80021C10")]
pub fn vibrato_depth(setting: u8) -> f32 {
    let mut base = VIBRATO_DEPTH_BASE;
    let mut depth = 1.0f32;
    let mut remaining = setting;
    while remaining != 0 {
        if remaining & 1 != 0 {
            depth *= base;
        }
        base *= base;
        remaining >>= 1;
    }
    depth
}

/// An oscillator of an [`Oscillators`] implementation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct OscillatorId(pub usize);

/// The four oscillator settings of an instrument or a channel: for the
/// tremolo and for the vibrato.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct OscillatorSettings {
    /// The kind; 0 for none.
    pub kind: u8,
    pub rate: u8,
    pub depth: u8,
    pub delay: u8,
}

/// What a note asks of [`Oscillators::start`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OscillatorRequest {
    pub settings: OscillatorSettings,
    /// The channel's oscillator parameter, a seventh argument that Rare's
    /// player passes; the game's callback does not take it.
    pub parameter: u8,
}

/// What [`Oscillators::start`] gives back for an oscillator it started.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct OscillatorStart {
    pub oscillator: OscillatorId,
    /// Microseconds until the first update; never 0.
    pub delay: i32,
    /// The value until the first update; `None` leaves the player's default
    /// (127 for a tremolo, 1 for a vibrato).
    pub value: Option<f32>,
}

/// What [`Oscillators::update`] gives back.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct OscillatorUpdate {
    /// Microseconds until the next update.
    pub delay: i32,
    /// The new value: the tremolo's gain (0 to 127) or the vibrato's pitch
    /// ratio. `None` if the oscillator wrote none.
    pub value: Option<f32>,
}

/// The oscillator callbacks of the player (libultra's `initOsc`,
/// `updateOsc` and `stopOsc`): low-frequency oscillators for the tremolo and
/// the vibrato of a note.
pub trait Oscillators {
    /// Starts an oscillator, or returns `None` if it starts none.
    fn start(&mut self, request: OscillatorRequest) -> Option<OscillatorStart>;
    /// Advances an oscillator.
    fn update(&mut self, oscillator: OscillatorId) -> OscillatorUpdate;
    /// Ends an oscillator.
    fn stop(&mut self, oscillator: OscillatorId);
}

/// The kinds of oscillator the game's pool knows.
pub mod oscillator_kind {
    /// A sine on the volume.
    pub const TREMOLO: u8 = 1;
    /// A sine on the pitch.
    pub const VIBRATO: u8 = 0x80;
}

/// One oscillator of the pool (0x2C bytes in the original).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Oscillator {
    /// The kind (+0x4).
    pub kind: u8,
    /// The updates of one period of the sine (+0x22).
    pub period: u16,
    /// The update the sine is at (+0x24).
    pub step: u16,
    /// The amount (+0x28, four bytes, big-endian): for a tremolo the depth
    /// in the first byte and the centre in the second, for a vibrato the
    /// depth in cents as a float. The original overlays the two; the bytes
    /// stay as the last start of either kind left them.
    pub amount: [u8; 4],
}

impl Oscillator {
    /// The depth of a tremolo: how far the gain swings from the centre.
    pub const fn tremolo_depth(&self) -> u8 {
        self.amount[0]
    }

    /// The centre of a tremolo's gain.
    pub const fn tremolo_centre(&self) -> u8 {
        self.amount[1]
    }

    /// The depth of a vibrato in cents.
    pub const fn vibrato_cents(&self) -> f32 {
        f32::from_be_bytes(self.amount)
    }
}

/// The game's oscillators: a pool shared by all sequence players, with its
/// free list (`D_8007EA40`).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct OscillatorPool {
    /// The oscillators.
    pub states: Vec<Oscillator>,
    /// The link of each oscillator in the free list (+0x0).
    pub next: Vec<Option<usize>>,
    /// The first free oscillator.
    pub free_head: Option<usize>,
}

impl OscillatorPool {
    /// Makes the pool, all oscillators free in order, and installs the
    /// oscillators in the players' config.
    ///
    /// # Panics
    ///
    /// For a count below 1: the original then ends the list in memory it
    /// did not allocate.
    #[doc(alias = "func_80022084")]
    pub fn install(config: &mut SequencePlayerConfig, count: i32) -> OscillatorPool {
        assert!(count >= 1, "an oscillator pool needs an oscillator");
        let count = count as usize;
        let mut pool = OscillatorPool {
            states: vec![Oscillator::default(); count],
            next: vec![None; count],
            free_head: Some(0),
        };
        for index in 0..count - 1 {
            pool.next[index] = Some(index + 1);
        }
        config.oscillators = true;
        pool
    }

    /// Takes an oscillator from the free list and starts it.
    ///
    /// A delay setting of 0 starts nothing, and so does an empty pool. The
    /// first update is due after the delay setting times 2^14 microseconds.
    /// A tremolo swings by half the depth setting below a gain of 127; a
    /// vibrato swings by [`vibrato_depth`] cents. The period is 0x103 less
    /// the rate setting, in updates. An oscillator of another kind is
    /// taken and has no value.
    #[doc(alias = "func_80021C8C")]
    pub fn start(&mut self, settings: OscillatorSettings) -> Option<OscillatorStart> {
        if settings.delay == 0 {
            return None;
        }
        let index = self.free_head?;
        self.free_head = self.next[index];
        let state = &mut self.states[index];
        state.kind = settings.kind;
        let period = 0x103 - u16::from(settings.rate);
        let value = match settings.kind {
            oscillator_kind::TREMOLO => {
                state.step = 0;
                state.period = period;
                let depth = settings.depth >> 1;
                state.amount[0] = depth;
                state.amount[1] = 0x7F - depth;
                Some(f32::from(state.amount[1]))
            }
            oscillator_kind::VIBRATO => {
                state.amount = vibrato_depth(settings.depth).to_be_bytes();
                state.step = 0;
                state.period = period;
                Some(1.0)
            }
            _ => None,
        };
        Some(OscillatorStart {
            oscillator: OscillatorId(index),
            delay: i32::from(settings.delay) << 14,
            value,
        })
    }

    /// Advances an oscillator by one update and returns its value: the gain
    /// of a tremolo (the centre plus the depth times the sine), or the
    /// pitch ratio of a vibrato (the depth times the sine, in whole cents).
    /// The next update is due after [`UPDATE_INTERVAL`].
    ///
    /// # Panics
    ///
    /// Where the conversion of a vibrato's cents stops the console (a depth
    /// that is not a number of cents).
    #[doc(alias = "func_80021E1C")]
    pub fn update(&mut self, oscillator: OscillatorId) -> OscillatorUpdate {
        let state = &mut self.states[oscillator.0];
        let value = match state.kind {
            oscillator_kind::TREMOLO | oscillator_kind::VIBRATO => {
                state.step = state.step.wrapping_add(1);
                if state.step >= state.period {
                    state.step = 0;
                }
                let phase = f32::from(state.step) / f32::from(state.period);
                let sine = sin_radians(phase * TWO_PI);
                Some(if state.kind == oscillator_kind::TREMOLO {
                    let swing = f32::from(state.tremolo_depth()) * sine;
                    f32::from(state.tremolo_centre()) + swing
                } else {
                    cents_to_ratio(truncate_to_i32(sine * state.vibrato_cents()))
                })
            }
            _ => None,
        };
        OscillatorUpdate {
            delay: UPDATE_INTERVAL,
            value,
        }
    }

    /// Puts an oscillator at the front of the free list.
    #[doc(alias = "func_80022060")]
    pub fn stop(&mut self, oscillator: OscillatorId) {
        self.next[oscillator.0] = self.free_head;
        self.free_head = Some(oscillator.0);
    }
}

impl Oscillators for OscillatorPool {
    fn start(&mut self, request: OscillatorRequest) -> Option<OscillatorStart> {
        OscillatorPool::start(self, request.settings)
    }

    fn update(&mut self, oscillator: OscillatorId) -> OscillatorUpdate {
        OscillatorPool::update(self, oscillator)
    }

    fn stop(&mut self, oscillator: OscillatorId) {
        OscillatorPool::stop(self, oscillator);
    }
}

/// The game's side of the player's messages.
///
/// The original sends each message to a queue of the game without waiting
/// (`osSendMesg`); a full queue drops it, which is the implementation's
/// business. A message is one word:
///
/// - for a note-on of a channel with [`message_flag::NOTE_ON`]: the
///   channel's last note length in microseconds with the low byte replaced
///   by the channel's message number;
/// - for a note-off of a channel with [`message_flag::NOTE_OFF`]: the key
///   in bits 16 to 23, bit 3, and the channel's message number;
/// - for [`controller::GAME_MESSAGE`]: the low three bits of the value, bit
///   4, and from bit 8 on the samples left in the audio frame times 32.
pub trait GameMessages {
    fn send(&mut self, message: u32);
}

/// The length of the last note of each channel in microseconds, for the
/// note-on messages (`D_8007EA50`). One table for all players.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[doc(alias = "D_8007EA50")]
pub struct NoteLengths(pub [i32; CHANNELS]);

/// A MIDI message as the player handles it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct MidiMessage {
    /// The status; the player reads its high four bits ([`status`]).
    pub status: u8,
    /// The channel, 0 to 31.
    pub channel: u8,
    /// The key, the controller or the program.
    pub data1: u8,
    /// The velocity or the controller's value.
    pub data2: u8,
    /// The length of a note in ticks; 0 for a note without an end of its
    /// own. Only a note-on reads it.
    pub duration: i32,
}

/// Where a MIDI message comes from: the type code of its event.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MidiSource {
    /// The sequence (type 1).
    Sequence,
    /// The game, through the player's API (type 2).
    Api,
    /// The player's own note-off at the end of a note's duration (type
    /// 21).
    NoteOff,
}

/// An event of the sequence player. The type code of the original is given
/// with each variant.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum SeqEvent {
    /// Read the next event of the sequence (0). A cleared queue item reads
    /// as this.
    #[default]
    NextSequenceEvent,
    /// A MIDI message of the sequence (1). The sequence's messages are
    /// handled when they are read; in the queue the event is a fade step
    /// that a message of the sequence started, and the handler ignores it.
    SequenceMidi(MidiMessage),
    /// A MIDI message of the game (2).
    Midi(MidiMessage),
    /// A tempo change of the sequence (3) and its end (4): handled when
    /// they are read, ignored in the queue.
    SequenceTempo,
    SequenceEnd,
    /// The release of a voice is over: stop it and give it back (5).
    VoiceEnd {
        voice: usize,
    },
    /// The attack of a voice is over: ramp to `volume` over `delta`
    /// microseconds (6).
    Envelope {
        voice: usize,
        delta: i32,
        volume: u8,
    },
    /// A meta event of the game (7); the player knows the tempo.
    Meta {
        status: u8,
        meta_type: u8,
        data: [u8; 3],
    },
    /// The player's timer (9); it posts itself again.
    Timer,
    /// Set the player's volume (10).
    Volume(i16),
    /// Set the priority of a channel (12).
    Priority {
        channel: u8,
        priority: u8,
    },
    /// The player's sequence struct has a new sequence (13).
    SetSequence,
    /// Set the bank (14); ignored. The word is the original's pointer.
    SetBank(u32),
    /// Start playing (15).
    Play,
    /// The stop is over: give every voice back (16).
    Stop,
    /// Stop: release the voices (17).
    Stopping,
    /// The end of a note's duration (21).
    NoteOff(MidiMessage),
    /// Update the tremolo of a voice (22).
    Tremolo {
        voice: usize,
        oscillator: OscillatorId,
    },
    /// Update the vibrato of a voice (23).
    Vibrato {
        voice: usize,
        oscillator: OscillatorId,
        channel: u8,
    },
    /// Set the player-wide adjustment of the effect mix (24).
    FxMixAdjustment {
        offset: f32,
        scale: f32,
    },
    /// Set a parameter of an effect (25).
    FxParameter {
        bus: u8,
        parameter: u8,
        section: u8,
        value: i32,
    },
    /// The mark of "no event": the queue was empty (-1).
    None,
    /// Any other code; the handler ignores it.
    Other(i16),
}

impl TypedEvent for SeqEvent {
    fn type_code(&self) -> i16 {
        match *self {
            SeqEvent::NextSequenceEvent => 0,
            SeqEvent::SequenceMidi(_) => 1,
            SeqEvent::Midi(_) => 2,
            SeqEvent::SequenceTempo => 3,
            SeqEvent::SequenceEnd => 4,
            SeqEvent::VoiceEnd { .. } => 5,
            SeqEvent::Envelope { .. } => 6,
            SeqEvent::Meta { .. } => 7,
            SeqEvent::Timer => 9,
            SeqEvent::Volume(_) => 10,
            SeqEvent::Priority { .. } => 12,
            SeqEvent::SetSequence => 13,
            SeqEvent::SetBank(_) => 14,
            SeqEvent::Play => 15,
            SeqEvent::Stop => 16,
            SeqEvent::Stopping => 17,
            SeqEvent::NoteOff(_) => 21,
            SeqEvent::Tremolo { .. } => 22,
            SeqEvent::Vibrato { .. } => 23,
            SeqEvent::FxMixAdjustment { .. } => 24,
            SeqEvent::FxParameter { .. } => 25,
            SeqEvent::None => -1,
            SeqEvent::Other(code) => code,
        }
    }
}

/// Whether the player plays.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PlayerState {
    #[default]
    Stopped = 0,
    Playing = 1,
    /// The voices are fading; a [`SeqEvent::Stop`] is posted.
    Stopping = 2,
}

/// The fields of a wave record that the sequence player reads: libultra's
/// envelope, key map and sound in one record.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sample {
    /// Microseconds of the attack (+0x0).
    pub attack_time: i32,
    /// Microseconds of the decay (+0x4).
    pub decay_time: i32,
    /// Microseconds of the release (+0x8).
    pub release_time: i32,
    /// The envelope's gain at the end of the attack (+0xC).
    pub attack_volume: u8,
    /// The envelope's gain at the end of the decay (+0xD).
    pub decay_volume: u8,
    /// The velocities and keys the sample is for (+0x10 to +0x13).
    pub velocity_min: u8,
    pub velocity_max: u8,
    pub key_min: u8,
    pub key_max: u8,
    /// The key at which the sample plays at its own pitch (+0x14).
    pub key_base: u8,
    /// Cents on top (+0x15).
    pub detune: i8,
    /// The sample's pan (+0xD4).
    pub pan: u8,
    /// The sample's volume (+0xD5).
    pub volume: u8,
}

impl Sample {
    /// Reads the fields from a wave record.
    pub fn parse(record: &WaveRecord) -> Sample {
        let bytes = record.as_bytes();
        let word = |at: usize| {
            i32::from_be_bytes([bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]])
        };
        Sample {
            attack_time: word(0x0),
            decay_time: word(0x4),
            release_time: word(0x8),
            attack_volume: bytes[0xC],
            decay_volume: bytes[0xD],
            velocity_min: bytes[0x10],
            velocity_max: bytes[0x11],
            key_min: bytes[0x12],
            key_max: bytes[0x13],
            key_base: bytes[0x14],
            detune: bytes[0x15] as i8,
            pan: bytes[0xD4],
            volume: bytes[0xD5],
        }
    }
}

/// The state of one channel (0x38 bytes in the original).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Channel {
    /// The range of the pitch bend in cents (+0x0).
    pub bend_range: i16,
    /// libultra's effect id (+0x2); cleared by a reset, never read.
    pub fx_id: u8,
    /// The pan; 0x40 is the centre (+0x3).
    pub pan: u8,
    /// The priority of the channel's voices (+0x4).
    pub priority: u8,
    /// The volume (+0x5).
    pub volume: u8,
    /// The effect mix in the low seven bits, and Rare's flag in bit 7
    /// (+0x6).
    pub fx_mix: u8,
    /// The effect bus of the channel's voices (+0x7).
    pub fx_bus: u8,
    /// The sustain pedal; down from 0x40 on (+0x8).
    pub sustain: u8,
    /// The channel's level, which scales its volume by 256ths, or
    /// [`NO_FADE`] (+0x9).
    pub level: u8,
    /// The level a fade moves to (+0xA).
    pub fade_target: u8,
    /// The time of a fade ([`controller::FADE_TIME`]) (+0xB).
    pub fade_time: u8,
    /// The size of a fade's step in levels (+0xC).
    pub fade_step: f32,
    /// Which notes send a message to the game, and the messages' number
    /// ([`message_flag`]) (+0x10). The player only clears it.
    pub message_flags: u8,
    /// Whether the channel's voices have their filter on (+0x11).
    pub filter_enabled: u8,
    /// The key of the filter's frequency (+0x12).
    pub filter_key: u8,
    /// The delay amount of the channel's voices (+0x13).
    pub delay: u8,
    /// The ratio of the pitch bend (+0x14).
    pub pitch_bend: f32,
    /// The envelope of the instrument's first sample (+0x18, +0x1C, +0x20,
    /// +0x25, +0x26), the detune (+0x27) and the oscillator settings
    /// (+0x28, +0x2C) that a note uses in place of its own sample's and its
    /// instrument's while `use_channel_envelope` is set.
    pub attack_time: i32,
    pub decay_time: i32,
    pub release_time: i32,
    /// See [`Channel::attack_time`] (+0x24). A program change clears it and
    /// nothing in the player sets it.
    pub use_channel_envelope: u8,
    pub attack_volume: u8,
    pub decay_volume: u8,
    pub detune: i8,
    pub tremolo: OscillatorSettings,
    pub vibrato: OscillatorSettings,
    /// The parameter the channel's notes pass to the oscillators (+0x31).
    pub oscillator_parameter: u8,
    /// The high bits of the next program change (+0x32).
    pub bank_select: u8,
    /// The instrument (+0x33).
    pub instrument: u8,
    /// The number of the sample, among the instrument's, that the channel's
    /// last note found (+0x34).
    pub last_sample: u8,
}

/// One voice of the player: a note that sounds (0x44 bytes in the
/// original; the link is in [`SequencePlayer::voice_next`], the voice
/// record at +0x4 is the synthesizer's).
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Voice {
    /// The sample, as the slot of the wave cache that holds it (+0x20). A
    /// voice that was never mapped has none; a free voice keeps its last.
    pub sample: Option<WaveSlot>,
    /// The number of the sample in its instrument (+0x24) and the
    /// instrument (+0x26), as the note-on found them. Nothing reads them.
    pub sample_number: i16,
    pub instrument: i16,
    /// The player's time at which the envelope's step ends (+0x28).
    pub envelope_end: i32,
    /// The pitch ratio of the key (+0x2C).
    pub pitch: f32,
    /// The pitch ratio of the vibrato (+0x30).
    pub vibrato: f32,
    /// The envelope's gain (+0x34).
    pub envelope_gain: u8,
    /// The channel (+0x35), the key (+0x36) and the velocity (+0x37).
    pub channel: u8,
    pub key: u8,
    pub velocity: u8,
    /// Where the envelope is ([`envelope_phase`]) (+0x38).
    pub envelope_phase: u8,
    /// Where the note is ([`note_phase`]) (+0x39).
    pub phase: u8,
    /// The gain of the tremolo, 127 without one (+0x3A).
    pub tremolo: u8,
    /// Which oscillators the voice has ([`oscillator_flag`]) (+0x3B).
    pub oscillators: u8,
    /// The oscillators (+0x3C, +0x40); they keep their last value.
    pub tremolo_oscillator: Option<OscillatorId>,
    pub vibrato_oscillator: Option<OscillatorId>,
}

/// The sizes [`SequencePlayer::new`] is given (libultra's `ALSeqpConfig`;
/// its heap pointer has no counterpart).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SequencePlayerConfig {
    /// The number of voices; the player keeps the low byte as its limit.
    pub max_voices: i32,
    /// The number of items of the event queue.
    pub max_events: i32,
    /// The number of channels. The game's is [`CHANNELS`]; the stop of a
    /// player with fewer panics (the original walks 32 whatever it has).
    pub max_channels: u8,
    /// libultra's debug flags; stored, never read.
    pub debug_flags: u8,
    /// Whether the players get oscillators ([`OscillatorPool::install`]
    /// sets it).
    pub oscillators: bool,
}

/// What the handler needs besides the player.
pub struct Context<'a> {
    /// The synthesizer.
    pub synth: &'a mut dyn Synthesizer,
    /// The instrument table and the wave cache.
    pub banks: &'a mut SoundBanks,
    /// Loads a wave record that is not cached.
    pub waves: &'a mut dyn WaveSource,
    /// The oscillators of all players.
    pub oscillators: &'a mut dyn Oscillators,
    /// The game's side of the messages.
    pub messages: &'a mut dyn GameMessages,
    /// The note lengths of all players.
    pub note_lengths: &'a mut NoteLengths,
}

/// The sequence player.
#[derive(Debug, Clone, PartialEq)]
pub struct SequencePlayer {
    /// The player's name at the synthesizer.
    pub client: ClientId,
    /// The sequence struct that belongs to the player. The owner puts a new
    /// sequence here (while the player is stopped) and calls
    /// [`SequencePlayer::set_sequence`].
    pub sequence: Option<CompactSequence>,
    /// Whether the player's target is its sequence struct: set by the
    /// set-sequence event.
    pub has_target: bool,
    /// The player's clock in microseconds: the sum of the delays
    /// [`SequencePlayer::run`] has returned.
    pub time: i32,
    /// Microseconds per tick of the sequence.
    pub microseconds_per_tick: i32,
    /// The delay of the event that follows the current one.
    pub next_delta: i32,
    pub state: PlayerState,
    /// The channels that are audible, bit 0 for channel 0. A note-on of
    /// another channel starts no voice.
    pub channel_mask: u32,
    /// The player's volume, up to 0x7FFF.
    pub volume: i16,
    /// libultra's debug flags; never read.
    pub debug_flags: u8,
    /// The event the handler works on.
    pub next_event: SeqEvent,
    /// The events that are due later.
    pub queue: EventQueue<SeqEvent>,
    /// Microseconds between two timer events ([`UPDATE_INTERVAL`]).
    pub frame_time: i32,
    pub channels: Vec<Channel>,
    /// The pool of voices.
    pub voices: Vec<Voice>,
    /// The link of each voice in the mapped list or the free list.
    pub voice_next: Vec<Option<usize>>,
    /// The mapped voices, the oldest first.
    pub mapped_head: Option<usize>,
    pub mapped_tail: Option<usize>,
    /// The first free voice.
    pub free_head: Option<usize>,
    /// Whether notes start oscillators.
    pub oscillators_installed: bool,
    /// Added to every channel's effect mix, in 127ths.
    pub fx_mix_offset: f32,
    /// Multiplies every channel's effect mix after the offset.
    pub fx_mix_scale: f32,
    /// Whether the game listens to the player's messages (the original's
    /// pointer to the message queue is not null). Nothing in the player
    /// sets it.
    pub sends_messages: bool,
    /// The voices the player may map at once; one more can be mapped
    /// ([`SequencePlayer::map_voice`]).
    pub max_voices: u8,
    /// The voices that are mapped.
    pub voice_count: u8,
    /// The semitone ratios of the ROM.
    pub semitones: SemitoneRatios,
}

/// Puts an item that is in neither list of `queue` into the posted list by
/// its delay, which counts from now: behind every event that is due at the
/// same time or earlier. The item's delay becomes the delay after the
/// event before it.
///
/// It is the insertion of [`EventQueue::post`] for an item that holds its
/// event already; the tempo change uses it to move the note-offs.
#[doc(alias = "func_80024C9C")]
pub fn insert_by_delay(queue: &mut EventQueue<SeqEvent>, node: usize) {
    let item = node - HEAD_NODES;
    let mut before = POSTED_LIST;
    loop {
        let Some(next) = queue.links[before].next else {
            link_insert_after(&mut queue.links, node, before);
            return;
        };
        let delta = queue.items[item].delta;
        let next_delta = queue.items[next - HEAD_NODES].delta;
        if delta < next_delta {
            queue.items[next - HEAD_NODES].delta = next_delta.wrapping_sub(delta);
            link_insert_after(&mut queue.links, node, before);
            return;
        }
        queue.items[item].delta = delta.wrapping_sub(next_delta);
        before = next;
    }
}

/// A float as an unsigned integer, as IDO compiles the cast: the value is
/// truncated, and a result below zero becomes all ones (the sequence tests
/// the converted integer and loads -1). So -0.5 is 0 and -1.0 is
/// 0xFFFFFFFF.
///
/// # Panics
///
/// Where the conversion stops the console: from 2^31 on (the sequence has a
/// second try for those, but the first conversion already raises the
/// exception that cannot be masked), and for a value that is no number.
fn float_to_unsigned(value: f32) -> u32 {
    let truncated = truncate_to_i32(value);
    if truncated < 0 {
        u32::MAX
    } else {
        truncated as u32
    }
}

/// The bit of a channel in the channel mask. The original shifts by the
/// channel number, of which the processor takes the low five bits.
fn channel_bit(channel: u8) -> u32 {
    1u32.wrapping_shl(u32::from(channel))
}

impl SequencePlayer {
    /// Creates a player: the channels in their reset state, the voices all
    /// free (the last one first), the event queue, and registers it with
    /// the synthesizer. The player is stopped and has no sequence; its
    /// current event is the timer, which the first run posts.
    #[doc(alias = "func_800221B0")]
    pub fn new(
        config: &SequencePlayerConfig,
        semitones: SemitoneRatios,
        synth: &mut dyn Synthesizer,
    ) -> SequencePlayer {
        let voice_count = config.max_voices.max(0) as usize;
        let mut player = SequencePlayer {
            client: ClientId::default(),
            sequence: None,
            has_target: false,
            time: 0,
            microseconds_per_tick: 0,
            next_delta: 0,
            state: PlayerState::Stopped,
            channel_mask: 0,
            volume: 0,
            debug_flags: 0,
            next_event: SeqEvent::NextSequenceEvent,
            queue: EventQueue::default(),
            frame_time: 0,
            channels: Vec::new(),
            voices: vec![Voice::default(); voice_count],
            voice_next: vec![None; voice_count],
            mapped_head: None,
            mapped_tail: None,
            free_head: None,
            oscillators_installed: config.oscillators,
            fx_mix_offset: 0.0,
            fx_mix_scale: 1.0,
            sends_messages: false,
            max_voices: config.max_voices as u8,
            voice_count: 0,
            semitones,
        };
        // Before the channels exist: only the mask is filled.
        player.reset_channel_fades();
        player.microseconds_per_tick = DEFAULT_MICROSECONDS_PER_TICK;
        player.volume = FULL_VOLUME;
        player.debug_flags = config.debug_flags;
        player.frame_time = UPDATE_INTERVAL;
        player.next_event = SeqEvent::Timer;
        player.channels = vec![Channel::default(); usize::from(config.max_channels)];
        player.init_channels();
        for voice in 0..voice_count {
            player.voice_next[voice] = player.free_head;
            player.free_head = Some(voice);
        }
        player.queue = EventQueue::new(config.max_events.max(0) as usize);
        player.client = synth.add_client();
        player
    }

    /// The player's target: its sequence, once a set-sequence event has
    /// named it.
    pub fn target(&self) -> Option<&CompactSequence> {
        if self.has_target {
            self.sequence.as_ref()
        } else {
            None
        }
    }

    fn target_mut(&mut self) -> Option<&mut CompactSequence> {
        if self.has_target {
            self.sequence.as_mut()
        } else {
            None
        }
    }

    fn voice_id(&self, voice: usize) -> VoiceId {
        VoiceId {
            client: self.client,
            index: voice,
        }
    }

    /// Posts an event `delay` microseconds from now, unless the queue is
    /// down to its last item.
    fn post(&mut self, event: SeqEvent, delay: i32) {
        self.queue.post(event, delay, false);
    }

    /// The player's handler: carries out the current event and every event
    /// that is due at the same time, and returns the microseconds until the
    /// next one. The owner calls it again after that time.
    ///
    /// # Panics
    ///
    /// With [`QUEUE_RAN_EMPTY`] if the queue is empty, where the original
    /// never returns; with [`OSCILLATOR_WITHOUT_VALUE`]; and where the
    /// handling of an event does.
    #[doc(alias = "func_8002241C")]
    pub fn run(&mut self, ctx: &mut Context<'_>) -> i32 {
        loop {
            match self.next_event {
                SeqEvent::NextSequenceEvent => self.next_sequence_event(ctx),
                SeqEvent::Timer => self.queue.post(SeqEvent::Timer, self.frame_time, true),
                SeqEvent::VoiceEnd { voice } => self.end_voice(ctx, voice),
                SeqEvent::Envelope {
                    voice,
                    delta,
                    volume,
                } => {
                    let state = &mut self.voices[voice];
                    if state.envelope_phase == envelope_phase::ATTACK {
                        state.envelope_phase = envelope_phase::DECAY;
                    }
                    state.envelope_end = self.time.wrapping_add(delta);
                    state.envelope_gain = volume;
                    let level = self.voice_volume(ctx.banks, voice);
                    ctx.synth.set_volume(self.voice_id(voice), level, delta);
                }
                SeqEvent::Tremolo { voice, oscillator } => {
                    let update = ctx.oscillators.update(oscillator);
                    let value = update.value.expect(OSCILLATOR_WITHOUT_VALUE);
                    // A gain around 0 to 127; below zero (a tremolo deeper
                    // than its centre) the conversion gives 0xFF.
                    self.voices[voice].tremolo = float_to_unsigned(value) as u8;
                    self.ramp_voice_volume(ctx, voice);
                    self.post(SeqEvent::Tremolo { voice, oscillator }, update.delay);
                }
                SeqEvent::Vibrato {
                    voice,
                    oscillator,
                    channel,
                } => {
                    let update = ctx.oscillators.update(oscillator);
                    let value = update.value.expect(OSCILLATOR_WITHOUT_VALUE);
                    self.voices[voice].vibrato = value;
                    let state = self.voices[voice];
                    let settings = self.channels[usize::from(channel)];
                    let id = self.voice_id(voice);
                    ctx.synth
                        .set_pitch(id, state.pitch * state.vibrato * settings.pitch_bend);
                    if settings.filter_enabled != 0 {
                        let key_base = self.sample_of(ctx.banks, voice).key_base;
                        let semitones = (i32::from(settings.filter_key)
                            + (i32::from(state.key) - i32::from(key_base)))
                            - 0x40;
                        let frequency = (FILTER_BASE_FREQUENCY
                            * self.semitones.ratio(semitones)
                            * settings.pitch_bend)
                            * state.vibrato;
                        ctx.synth.set_filter_frequency(id, frequency);
                    }
                    self.post(
                        SeqEvent::Vibrato {
                            voice,
                            oscillator,
                            channel,
                        },
                        update.delay,
                    );
                }
                SeqEvent::Midi(mut message) => {
                    self.midi(ctx, MidiSource::Api, &mut message, true);
                }
                SeqEvent::NoteOff(mut message) => {
                    self.midi(ctx, MidiSource::NoteOff, &mut message, true);
                }
                SeqEvent::Meta {
                    status,
                    meta_type,
                    data,
                } => self.handle_meta(status, meta_type, data),
                SeqEvent::Volume(volume) => {
                    self.volume = volume;
                    let mut current = self.mapped_head;
                    while let Some(voice) = current {
                        self.ramp_voice_volume(ctx, voice);
                        current = self.voice_next[voice];
                    }
                }
                SeqEvent::FxMixAdjustment { offset, scale } => {
                    self.fx_mix_offset = offset;
                    self.fx_mix_scale = scale;
                    let mut current = self.mapped_head;
                    while let Some(voice) = current {
                        if self.voices[voice].envelope_phase != envelope_phase::RELEASE {
                            let mix = self.voice_fx_mix(voice);
                            ctx.synth.set_fx_mix(self.voice_id(voice), mix);
                        }
                        current = self.voice_next[voice];
                    }
                }
                SeqEvent::FxParameter {
                    bus,
                    parameter,
                    section,
                    value,
                } => {
                    if parameter < 8 {
                        let which = (i16::from(section) << 3) | i16::from(parameter & 7);
                        ctx.synth.set_fx_parameter(bus, which, value);
                    } else {
                        ctx.synth.set_fx_filter_parameter(bus, parameter, value);
                    }
                }
                SeqEvent::Play => {
                    if self.state != PlayerState::Playing {
                        self.state = PlayerState::Playing;
                        self.post_next_sequence_event();
                    }
                }
                SeqEvent::Stop => {
                    if self.state == PlayerState::Stopping {
                        while let Some(voice) = self.mapped_head {
                            self.end_voice(ctx, voice);
                        }
                        self.state = PlayerState::Stopped;
                    }
                }
                SeqEvent::Stopping => {
                    if self.state == PlayerState::Playing {
                        self.begin_stop(ctx);
                    }
                }
                SeqEvent::Priority { channel, priority } => {
                    self.channels[usize::from(channel)].priority = priority;
                }
                SeqEvent::SetSequence => {
                    self.has_target = true;
                    self.channel_mask = u32::MAX;
                    self.reset_channels_for_sequence(ctx.banks, ctx.waves);
                }
                SeqEvent::SetBank(_)
                | SeqEvent::SequenceMidi(_)
                | SeqEvent::SequenceTempo
                | SeqEvent::SequenceEnd
                | SeqEvent::None
                | SeqEvent::Other(_) => {}
            }
            match self.queue.next_event() {
                Some((event, delta)) => {
                    self.next_event = event;
                    self.next_delta = delta;
                }
                None => panic!("{QUEUE_RAN_EMPTY}"),
            }
            if self.next_delta != 0 {
                break;
            }
        }
        self.time = self.time.wrapping_add(self.next_delta);
        self.next_delta
    }

    /// Stops a voice on the synthesizer, frees it there, ends its
    /// oscillators and unmaps it.
    fn end_voice(&mut self, ctx: &mut Context<'_>, voice: usize) {
        let id = self.voice_id(voice);
        ctx.synth.stop_voice(id);
        ctx.synth.free_voice(id);
        if self.voices[voice].oscillators != 0 {
            self.remove_oscillator_events(ctx.oscillators, voice);
        }
        self.unmap_voice(ctx.banks, voice);
    }

    /// Ramps a voice to its volume over what is left of its envelope step.
    fn ramp_voice_volume(&mut self, ctx: &mut Context<'_>, voice: usize) {
        let level = self.voice_volume(ctx.banks, voice);
        let ramp = self.envelope_time_left(voice, self.time);
        ctx.synth.set_volume(self.voice_id(voice), level, ramp);
    }

    /// The stop of a playing player: the events of the sequence and the
    /// game's MIDI messages leave the queue, every voice fades out over
    /// [`STOP_FADE`] (unless it ends sooner by itself), every channel's
    /// fade jumps to its target, and a [`SeqEvent::Stop`] is posted behind
    /// everything else.
    fn begin_stop(&mut self, ctx: &mut Context<'_>) {
        self.queue.flush_type(0);
        self.queue.flush_type(21);
        self.queue.flush_type(2);
        let mut current = self.mapped_head;
        while let Some(voice) = current {
            if self.drop_late_voice_end(voice, STOP_FADE) {
                self.release_voice(ctx.synth, voice, STOP_FADE);
            }
            current = self.voice_next[voice];
        }
        for channel in 0..CHANNELS {
            let settings = &mut self.channels[channel];
            settings.level = settings.fade_target;
            if settings.level == 0 {
                self.channel_mask &= !channel_bit(channel as u8);
            } else {
                self.channel_mask |= channel_bit(channel as u8);
            }
        }
        self.state = PlayerState::Stopping;
        self.post(SeqEvent::Stop, POST_AT_END);
    }

    /// Reads the next event of the sequence and carries it out: a MIDI
    /// message or a tempo change, after which the event behind it is
    /// posted; the end of the sequence, which stops the player once every
    /// other event has run; a track's end or a loop marker, which only
    /// posts the next event. Does nothing without a target.
    ///
    /// # Panics
    ///
    /// Where `CompactSequence::next_event` does (a sequence that has ended,
    /// a meta event of an unknown type: the original then switches on an
    /// event that nobody wrote).
    #[doc(alias = "func_80022D1C")]
    pub fn next_sequence_event(&mut self, ctx: &mut Context<'_>) {
        let Some(sequence) = self.target_mut() else {
            return;
        };
        match sequence.next_event(true).kind {
            EventKind::Midi {
                status,
                channel,
                byte1,
                byte2,
                duration,
            } => {
                let mut message = MidiMessage {
                    status,
                    channel,
                    data1: byte1,
                    data2: byte2,
                    duration: duration.unwrap_or(0) as i32,
                };
                self.handle_midi(ctx, MidiSource::Sequence, &mut message);
                self.post_next_sequence_event();
            }
            EventKind::Tempo { bytes } => {
                self.handle_meta(status::META, status::META_TEMPO, bytes);
                self.post_next_sequence_event();
            }
            EventKind::SequenceEnd => {
                self.state = PlayerState::Stopping;
                self.post(SeqEvent::Stop, POST_AT_END);
            }
            EventKind::TrackEnd | EventKind::LoopStart { .. } | EventKind::LoopEnd => {
                self.post_next_sequence_event();
            }
            EventKind::UnknownMeta { .. } => {}
        }
    }

    /// Ramps every voice of a channel that is not released to its volume.
    #[doc(alias = "func_80022E20")]
    pub fn refresh_channel_volume(&mut self, ctx: &mut Context<'_>, channel: u8) {
        let mut current = self.mapped_head;
        while let Some(voice) = current {
            let state = &self.voices[voice];
            if state.channel == channel && state.envelope_phase != envelope_phase::RELEASE {
                self.ramp_voice_volume(ctx, voice);
            }
            current = self.voice_next[voice];
        }
    }

    /// Sends the channel's filter switch to each of its voices and, if the
    /// filter is on, its frequency: [`FILTER_BASE_FREQUENCY`] moved by the
    /// voice's key over its sample's key and by the channel's filter key
    /// (0x40 for none, read as a signed byte), times the pitch bend.
    #[doc(alias = "func_80022ECC")]
    pub fn refresh_channel_filter(&mut self, ctx: &mut Context<'_>, channel: u8) {
        let settings = self.channels[usize::from(channel)];
        // The original computes the offset in a signed byte.
        let offset = (i32::from(settings.filter_key as i8) - 0x40) as i8;
        let mut current = self.mapped_head;
        while let Some(voice) = current {
            let state = self.voices[voice];
            if state.channel == channel {
                let id = self.voice_id(voice);
                ctx.synth.set_filter_enabled(id, settings.filter_enabled);
                if settings.filter_enabled != 0 {
                    let key_base = self.sample_of(ctx.banks, voice).key_base;
                    let semitones = i32::from(state.key) - i32::from(key_base) + i32::from(offset);
                    let frequency = self.semitones.ratio(semitones)
                        * FILTER_BASE_FREQUENCY
                        * settings.pitch_bend;
                    ctx.synth.set_filter_frequency(id, frequency);
                }
            }
            current = self.voice_next[voice];
        }
    }

    /// Carries out a MIDI message: note on and off, the two pressures,
    /// the controllers ([`controller`]), program change and pitch bend. A
    /// status the player does not know does nothing.
    ///
    /// A fade ([`controller::FADE_TO`]) that starts at once turns the
    /// message into its first step ([`controller::FADE_STEP`]), which is
    /// why the message is mutable; each step posts the next one as an event
    /// of the same `source`.
    ///
    /// # Panics
    ///
    /// Where a conversion or a guarded division stops the console (a fade
    /// step that is not a number, a tempo of zero), with
    /// [`FADE_STEP_INVALID`], [`NO_SEQUENCE`] and [`VOICE_WITHOUT_SAMPLE`],
    /// and for a channel the player does not have.
    #[doc(alias = "func_80023008")]
    pub fn handle_midi(
        &mut self,
        ctx: &mut Context<'_>,
        source: MidiSource,
        message: &mut MidiMessage,
    ) {
        self.midi(ctx, source, message, false);
    }

    /// [`SequencePlayer::handle_midi`]; `current` says that the message is
    /// the player's current event, which the handler passes in place: a
    /// change of the message is then a change of that event.
    fn midi(
        &mut self,
        ctx: &mut Context<'_>,
        source: MidiSource,
        message: &mut MidiMessage,
        current: bool,
    ) {
        let channel = message.channel;
        match message.status & 0xF0 {
            status::NOTE_ON if message.data2 != 0 => self.note_on(ctx, message),
            status::NOTE_ON | status::NOTE_OFF => self.note_off(ctx, message),
            status::POLY_PRESSURE => {
                let Some(voice) = self.find_voice(message.data1, channel) else {
                    return;
                };
                self.voices[voice].velocity = message.data2;
                self.ramp_voice_volume(ctx, voice);
            }
            status::CHANNEL_PRESSURE => {
                let mut current = self.mapped_head;
                while let Some(voice) = current {
                    if self.voices[voice].channel == channel {
                        self.voices[voice].velocity = message.data1;
                        self.ramp_voice_volume(ctx, voice);
                    }
                    current = self.voice_next[voice];
                }
            }
            status::CONTROLLER => self.control_change(ctx, source, message, current),
            status::PROGRAM_CHANGE => {
                let bank = i32::from(self.channels[usize::from(channel)].bank_select);
                let instrument = (bank << 7) + i32::from(message.data1);
                if instrument < ctx.banks.instrument_count() {
                    self.set_channel_instrument(ctx.banks, ctx.waves, instrument, channel);
                }
            }
            status::PITCH_BEND => {
                let raw = ((i32::from(message.data2) << 7) + i32::from(message.data1)) - 0x2000;
                let range = i32::from(self.channels[usize::from(channel)].bend_range);
                let ratio = cents_to_ratio(range.wrapping_mul(raw) / 8192);
                self.channels[usize::from(channel)].pitch_bend = ratio;
                let mut current = self.mapped_head;
                while let Some(voice) = current {
                    let state = self.voices[voice];
                    if state.channel == channel {
                        let id = self.voice_id(voice);
                        ctx.synth.set_pitch(id, state.pitch * ratio * state.vibrato);
                        let settings = self.channels[usize::from(channel)];
                        if settings.filter_enabled != 0 {
                            let key_base = self.sample_of(ctx.banks, voice).key_base;
                            let semitones = (i32::from(state.key) - i32::from(key_base))
                                + i32::from(settings.filter_key)
                                - 0x40;
                            let frequency = FILTER_BASE_FREQUENCY
                                * self.semitones.ratio(semitones)
                                * ratio
                                * state.vibrato;
                            ctx.synth.set_filter_frequency(id, frequency);
                        }
                    }
                    current = self.voice_next[voice];
                }
            }
            _ => {}
        }
    }

    /// The event of a MIDI message from `source`.
    fn midi_event(source: MidiSource, message: MidiMessage) -> SeqEvent {
        match source {
            MidiSource::Sequence => SeqEvent::SequenceMidi(message),
            MidiSource::Api => SeqEvent::Midi(message),
            MidiSource::NoteOff => SeqEvent::NoteOff(message),
        }
    }

    /// Posts the note-off of a note with a duration, and remembers the
    /// note's length for the channel.
    fn post_note_off(&mut self, ctx: &mut Context<'_>, message: &MidiMessage) {
        if message.duration == 0 {
            return;
        }
        let note_off = MidiMessage {
            status: status::NOTE_OFF,
            channel: message.channel,
            data1: message.data1,
            data2: 0,
            duration: 0,
        };
        let length = self.microseconds_per_tick.wrapping_mul(message.duration);
        ctx.note_lengths.0[usize::from(message.channel)] = length;
        self.post(SeqEvent::NoteOff(note_off), length);
    }

    /// A note-on: finds the sample, maps a voice and starts it.
    ///
    /// A player that does not play, or a channel that is not in the mask,
    /// starts no voice and only posts the note-off. A key and velocity
    /// without a sample, or no free voice, does nothing at all. The voice's
    /// envelope and oscillators come from the sample and the instrument, or
    /// from the channel ([`Channel::use_channel_envelope`]).
    fn note_on(&mut self, ctx: &mut Context<'_>, message: &MidiMessage) {
        let (channel, key, velocity) = (message.channel, message.data1, message.data2);
        if self.state != PlayerState::Playing || self.channel_mask & channel_bit(channel) == 0 {
            self.post_note_off(ctx, message);
            return;
        }
        let Some(slot) = self.find_sample(ctx.banks, ctx.waves, key, velocity, channel) else {
            return;
        };
        let settings = self.channels[usize::from(channel)];
        let config = VoiceConfig {
            priority: i16::from(settings.priority),
            fx_bus: i16::from(settings.fx_bus),
            unity_pitch: 0,
        };
        let Some(voice) = self.map_voice(ctx.banks, key, velocity, channel, slot) else {
            return;
        };
        let id = self.voice_id(voice);
        // The original ignores the answer: a voice that got no physical
        // voice goes through its life without a sound.
        ctx.synth.allocate_voice(id, config);
        let sample = Sample::parse(&ctx.banks.waves[slot.index()]);
        let own_envelope = settings.use_channel_envelope != 0;
        let mut cents =
            (i32::from(sample.detune) + (i32::from(key) - i32::from(sample.key_base)) * 100) as i16;
        if own_envelope {
            cents = cents.wrapping_add(i16::from(settings.detune));
        }
        {
            let state = &mut self.voices[voice];
            state.instrument = i16::from(settings.instrument);
            state.sample_number = i16::from(settings.last_sample);
            state.sample = Some(slot);
            state.envelope_phase = envelope_phase::ATTACK;
            state.phase = if settings.sustain >= 0x40 {
                note_phase::SUSTAINED
            } else {
                note_phase::ON
            };
            state.pitch = cents_to_ratio(i32::from(cents));
            let (gain, attack) = if own_envelope {
                (settings.attack_volume, settings.attack_time)
            } else {
                (sample.attack_volume, sample.attack_time)
            };
            state.envelope_gain = gain;
            state.envelope_end = self.time.wrapping_add(attack);
            state.oscillators = 0;
        }

        let (tremolo, vibrato) = if own_envelope {
            (settings.tremolo, settings.vibrato)
        } else {
            let entry = ctx.banks.instrument(usize::from(settings.instrument));
            let bytes = entry.as_bytes();
            let at = |from: usize| OscillatorSettings {
                kind: bytes[from],
                rate: bytes[from + 1],
                depth: bytes[from + 2],
                delay: bytes[from + 3],
            };
            (at(4), at(8))
        };
        let mut gain = 127.0f32;
        if tremolo.kind != 0
            && self.oscillators_installed
            && let Some(start) = ctx.oscillators.start(OscillatorRequest {
                settings: tremolo,
                parameter: settings.oscillator_parameter,
            })
        {
            gain = start.value.unwrap_or(gain);
            let oscillator = start.oscillator;
            self.post(SeqEvent::Tremolo { voice, oscillator }, start.delay);
            self.voices[voice].oscillators |= oscillator_flag::TREMOLO;
            self.voices[voice].tremolo_oscillator = Some(oscillator);
        }
        // 127, or the centre of a tremolo: a byte.
        self.voices[voice].tremolo = float_to_unsigned(gain) as u8;
        let mut bend = 1.0f32;
        if vibrato.kind != 0
            && self.oscillators_installed
            && let Some(start) = ctx.oscillators.start(OscillatorRequest {
                settings: vibrato,
                parameter: settings.oscillator_parameter,
            })
        {
            bend = start.value.unwrap_or(bend);
            let oscillator = start.oscillator;
            self.post(
                SeqEvent::Vibrato {
                    voice,
                    oscillator,
                    channel,
                },
                start.delay,
            );
            self.voices[voice].oscillators |= oscillator_flag::VIBRATO;
            self.voices[voice].vibrato_oscillator = Some(oscillator);
        }
        self.voices[voice].vibrato = bend;

        let state = self.voices[voice];
        let pitch = state.pitch * settings.pitch_bend * state.vibrato;
        let fx_mix = self.voice_fx_mix(voice);
        let filter_frequency = if settings.filter_enabled != 0 {
            let semitones = i32::from(cents) / 100 + i32::from(settings.filter_key) - 0x40;
            FILTER_BASE_FREQUENCY * self.semitones.ratio(semitones) * settings.pitch_bend
        } else {
            FILTER_OFF_FREQUENCY
        };
        let pan = self.voice_pan(ctx.banks, voice);
        let volume = self.voice_volume(ctx.banks, voice);
        let (attack, decay, decay_volume) = if own_envelope {
            (
                settings.attack_time,
                settings.decay_time,
                settings.decay_volume,
            )
        } else {
            (sample.attack_time, sample.decay_time, sample.decay_volume)
        };
        ctx.synth.start_voice(
            id,
            VoiceStart {
                wave: slot,
                pitch,
                volume,
                pan,
                fx_mix,
                attack_time: attack,
                filter_enabled: settings.filter_enabled,
                filter_frequency,
                delay: settings.delay,
            },
        );
        self.post(
            SeqEvent::Envelope {
                voice,
                delta: decay,
                volume: decay_volume,
            },
            attack,
        );
        self.post_note_off(ctx, message);
        if settings.message_flags & message_flag::NOTE_ON != 0 && self.sends_messages {
            let length = ctx.note_lengths.0[usize::from(channel)] as u32;
            ctx.messages
                .send((length & !0xFF) | u32::from(settings.message_flags >> 2));
        }
    }

    /// A note-off (or a note-on with velocity 0): releases the voice of the
    /// key over its release time, or leaves it to the sustain pedal.
    fn note_off(&mut self, ctx: &mut Context<'_>, message: &MidiMessage) {
        let (channel, key) = (message.channel, message.data1);
        let Some(voice) = self.find_voice(key, channel) else {
            return;
        };
        let settings = self.channels[usize::from(channel)];
        if self.voices[voice].phase == note_phase::SUSTAINED {
            self.voices[voice].phase = note_phase::HELD_BY_PEDAL;
        } else {
            self.voices[voice].phase = note_phase::RELEASED;
            let release = if settings.use_channel_envelope != 0 {
                settings.release_time
            } else {
                self.sample_of(ctx.banks, voice).release_time
            };
            self.release_voice(ctx.synth, voice, release);
        }
        if settings.message_flags & message_flag::NOTE_OFF != 0 && self.sends_messages {
            ctx.messages
                .send(((u32::from(key) << 16) | 8) | u32::from(settings.message_flags >> 2));
        }
    }

    /// A controller ([`controller`]).
    fn control_change(
        &mut self,
        ctx: &mut Context<'_>,
        source: MidiSource,
        message: &mut MidiMessage,
        current: bool,
    ) {
        let channel = message.channel;
        let index = usize::from(channel);
        let value = message.data2;
        match message.data1 {
            controller::PAN => {
                self.channels[index].pan = value;
                let mut current = self.mapped_head;
                while let Some(voice) = current {
                    if self.voices[voice].channel == channel {
                        let pan = self.voice_pan(ctx.banks, voice);
                        ctx.synth.set_pan(self.voice_id(voice), pan);
                    }
                    current = self.voice_next[voice];
                }
            }
            controller::FADE_TIME => self.channels[index].fade_time = value,
            controller::FADE_TO => {
                let settings = &mut self.channels[index];
                if settings.fade_time == 0 {
                    settings.fade_time = DEFAULT_FADE_TIME;
                }
                if settings.fade_target == value {
                    return;
                }
                let distance = (i32::from(value) - i32::from(settings.level)) as f32;
                let steps = f32::from(settings.fade_time & 0x7F);
                assert!(
                    distance != 0.0 || steps != 0.0,
                    "{FADE_STEP_INVALID}: the original raises a floating-point exception here"
                );
                let mut step = distance / steps;
                if step < 0.0 {
                    step = -step;
                }
                settings.fade_step = step;
                let idle = settings.fade_target == settings.level;
                settings.fade_target = value;
                if !idle {
                    // A fade is under way: its next step goes to the new
                    // target.
                    return;
                }
                message.data1 = controller::FADE_STEP;
                if current {
                    self.next_event = Self::midi_event(source, *message);
                }
                self.fade_step(ctx, source, message);
            }
            controller::FADE_STEP => self.fade_step(ctx, source, message),
            controller::LEVEL => {
                self.channels[index].level = value;
                self.channels[index].fade_target = value;
                if value == 0 {
                    self.channel_mask &= !channel_bit(channel);
                } else {
                    self.channel_mask |= channel_bit(channel);
                }
                self.refresh_channel_volume(ctx, channel);
            }
            controller::FILTER_SWITCH => {
                self.channels[index].filter_enabled = value;
                self.refresh_channel_filter(ctx, channel);
            }
            controller::FILTER_KEY => {
                self.channels[index].filter_key = value;
                self.refresh_channel_filter(ctx, channel);
            }
            controller::DELAY => {
                self.channels[index].delay = value;
                let mut current = self.mapped_head;
                while let Some(voice) = current {
                    if self.voices[voice].channel == channel {
                        ctx.synth.set_delay(self.voice_id(voice), value);
                    }
                    current = self.voice_next[voice];
                }
            }
            controller::GAME_MESSAGE => {
                if self.sends_messages {
                    let position = (ctx.synth.samples_left(self.client) as u32) << 5;
                    ctx.messages
                        .send((u32::from(value & 7) | 0x10) | (position & !0xFF));
                }
            }
            controller::VOLUME => {
                self.channels[index].volume = value;
                self.refresh_channel_volume(ctx, channel);
            }
            controller::PRIORITY => self.channels[index].priority = value,
            controller::SUSTAIN => {
                self.channels[index].sustain = value;
                let mut current = self.mapped_head;
                while let Some(voice) = current {
                    let state = self.voices[voice];
                    if state.channel == channel && state.phase != note_phase::RELEASED {
                        if value >= 0x40 {
                            if state.phase == note_phase::ON {
                                self.voices[voice].phase = note_phase::SUSTAINED;
                            }
                        } else if state.phase == note_phase::SUSTAINED {
                            self.voices[voice].phase = note_phase::ON;
                        } else if state.phase == note_phase::HELD_BY_PEDAL {
                            self.voices[voice].phase = note_phase::RELEASED;
                            // Deviation: the original reads the channel
                            // and the voice of this choice from two locals
                            // that this path never sets (module doc).
                            let settings = self.channels[index];
                            let release = if settings.use_channel_envelope != 0 {
                                settings.release_time
                            } else {
                                self.sample_of(ctx.banks, voice).release_time
                            };
                            self.release_voice(ctx.synth, voice, release.max(MIN_PEDAL_RELEASE));
                        }
                    }
                    current = self.voice_next[voice];
                }
            }
            controller::FX_MIX => {
                let settings = &mut self.channels[index];
                settings.fx_mix = (settings.fx_mix & 0x80) | value;
                let flag = settings.fx_mix >> 7;
                self.set_fx_flag(ctx, channel, flag);
            }
            controller::FX_FLAG => self.set_fx_flag(ctx, channel, value),
            controller::FX_BUS => {
                if i32::from(value) < ctx.synth.fx_bus_count() {
                    self.channels[index].fx_bus = value;
                }
            }
            controller::BANK_SELECT => self.channels[index].bank_select = value,
            controller::TEMPO_OFFSET => {
                let quarter = self.target().expect(NO_SEQUENCE).quarter_notes_per_tick();
                let per_quarter = truncate_to_i32(self.microseconds_per_tick as f32 / quarter);
                let beats = MICROSECONDS_PER_MINUTE / per_quarter;
                let beats = (beats.wrapping_add(i32::from(value))).wrapping_sub(0x40);
                self.apply_tempo((MICROSECONDS_PER_MINUTE / beats) as f32);
            }
            _ => {}
        }
    }

    /// Sets bit 7 of the channel's effect mix from the low bit of `flag`,
    /// and sends the mix as it is to each of the channel's voices that is
    /// not released.
    fn set_fx_flag(&mut self, ctx: &mut Context<'_>, channel: u8, flag: u8) {
        let settings = &mut self.channels[usize::from(channel)];
        settings.fx_mix = (settings.fx_mix & 0x7F) | (flag << 7);
        let mix = settings.fx_mix;
        let mut current = self.mapped_head;
        while let Some(voice) = current {
            let state = &self.voices[voice];
            if state.channel == channel && state.envelope_phase != envelope_phase::RELEASE {
                ctx.synth.set_fx_mix(self.voice_id(voice), mix);
            }
            current = self.voice_next[voice];
        }
    }

    /// One step of a channel's fade: the level moves towards the target by
    /// the whole levels of the fade's step (at least one; upwards twice
    /// the step if the fade time has bit 7), and unless it has arrived the
    /// next step is posted, 100 ticks times the part of the step that the
    /// whole levels are. A level of 0 takes the channel out of the mask.
    fn fade_step(&mut self, ctx: &mut Context<'_>, source: MidiSource, message: &MidiMessage) {
        let channel = message.channel;
        let settings = self.channels[usize::from(channel)];
        let mut speed = settings.fade_step;
        let mut change = i32::from(settings.fade_target) - i32::from(settings.level);
        let interval;
        if change > 0 {
            if settings.fade_time & 0x80 != 0 {
                speed *= 2.0;
            }
            let mut whole = truncate_to_i32(speed);
            if whole == 0 {
                whole = 1;
                interval = 1.0 / speed;
            } else {
                interval = whole as f32 / speed;
            }
            change = change.min(whole);
        } else {
            let mut whole = truncate_to_i32(speed);
            if whole == 0 {
                whole = 1;
                // Not the reciprocal, unlike the way up.
                interval = speed;
            } else {
                interval = whole as f32 / speed;
            }
            change = change.max(whole.wrapping_neg());
        }
        let level = settings.level.wrapping_add(change as u8);
        self.channels[usize::from(channel)].level = level;
        if level != settings.fade_target {
            let ticks = self.microseconds_per_tick.wrapping_mul(100) as f32;
            let delay = truncate_to_i32(ticks * interval);
            self.post(Self::midi_event(source, *message), delay);
        }
        if level != 0 {
            self.channel_mask |= channel_bit(channel);
        } else {
            self.channel_mask &= !channel_bit(channel);
        }
        self.refresh_channel_volume(ctx, channel);
    }

    /// A meta event: a tempo change sets the microseconds per tick
    /// ([`SequencePlayer::apply_tempo`]) and moves every posted note-off to
    /// its time in the new tempo (its ticks from now stay). Any other meta
    /// event does nothing.
    ///
    /// # Panics
    ///
    /// If a note-off is posted and the old microseconds per tick are 0 (the
    /// original's guarded division), and where
    /// [`SequencePlayer::apply_tempo`] does.
    #[doc(alias = "func_80024A5C")]
    pub fn handle_meta(&mut self, status: u8, meta_type: u8, data: [u8; 3]) {
        if status != status::META || meta_type != status::META_TEMPO {
            return;
        }
        let old = self.microseconds_per_tick;
        let tempo = i32::from(data[0]) << 16 | i32::from(data[1]) << 8 | i32::from(data[2]);
        self.apply_tempo(tempo as f32);

        // The note-offs leave the queue with their times from now; the
        // first one found heads a list, the others go in right behind it.
        let queue = &mut self.queue;
        let mut elapsed = 0i32;
        let mut removed_head: Option<usize> = None;
        let mut current = queue.links[POSTED_LIST].next;
        while let Some(node) = current {
            let delta = queue.items[node - HEAD_NODES].delta;
            elapsed = elapsed.wrapping_add(delta);
            let next = queue.links[node].next;
            if matches!(queue.items[node - HEAD_NODES].event, SeqEvent::NoteOff(_)) {
                link_remove(&mut queue.links, node);
                match removed_head {
                    Some(head) => link_insert_after(&mut queue.links, node, head),
                    None => {
                        queue.links[node] = LinkNode::default();
                        removed_head = Some(node);
                    }
                }
                let due = elapsed;
                if let Some(next) = next {
                    elapsed = elapsed.wrapping_sub(delta);
                    let next_delta = &mut queue.items[next - HEAD_NODES].delta;
                    *next_delta = next_delta.wrapping_add(delta);
                }
                queue.items[node - HEAD_NODES].delta = due;
            }
            current = next;
        }

        let mut current = removed_head;
        while let Some(node) = current {
            let next = queue.links[node].next;
            let ticks = (queue.items[node - HEAD_NODES].delta / old) as u32;
            queue.items[node - HEAD_NODES].delta =
                ticks.wrapping_mul(self.microseconds_per_tick as u32) as i32;
            insert_by_delay(queue, node);
            current = next;
        }
    }

    /// Sets the microseconds per tick from a tempo in microseconds per
    /// quarter note; without a target, the default.
    ///
    /// # Panics
    ///
    /// Where the conversion stops the console (a sequence whose division is
    /// 0).
    #[doc(alias = "func_80024D90")]
    pub fn apply_tempo(&mut self, tempo: f32) {
        self.microseconds_per_tick = match self.target() {
            Some(sequence) => truncate_to_i32(tempo * sequence.quarter_notes_per_tick()),
            None => DEFAULT_MICROSECONDS_PER_TICK,
        };
    }

    /// Posts the event that reads the next event of the sequence, due when
    /// that event is: only while the player plays and its sequence has an
    /// event left.
    #[doc(alias = "func_80024DD8")]
    pub fn post_next_sequence_event(&mut self) {
        if self.state != PlayerState::Playing {
            return;
        }
        let Some(sequence) = self.target_mut() else {
            return;
        };
        let Some(ticks) = sequence.next_delta() else {
            return;
        };
        let delay = self.microseconds_per_tick.wrapping_mul(ticks as i32);
        self.post(SeqEvent::NextSequenceEvent, delay);
    }

    /// Sets the number of voices the player may map at once.
    ///
    /// No caller in the game (decomp `dd255b2`).
    #[doc(alias = "func_80024E70")]
    pub fn set_max_voices(&mut self, max_voices: u8) {
        self.max_voices = max_voices;
    }

    /// Asks the player to stop.
    #[doc(alias = "func_80024E90")]
    pub fn stop(&mut self) {
        self.post(SeqEvent::Stopping, 0);
    }

    /// Tells the player that its sequence struct holds a new sequence
    /// ([`SequencePlayer::sequence`]).
    #[doc(alias = "func_80025E80")]
    pub fn set_sequence(&mut self) {
        self.post(SeqEvent::SetSequence, 0);
    }

    /// Asks for a new volume of the player.
    #[doc(alias = "func_80025ED0")]
    pub fn set_volume(&mut self, volume: i16) {
        self.post(SeqEvent::Volume(volume), 0);
    }

    /// Asks the player to play.
    #[doc(alias = "func_80025F20")]
    pub fn play(&mut self) {
        self.post(SeqEvent::Play, 0);
    }

    /// Posts [`controller::FX_MIX`] for a channel.
    ///
    /// No caller in the game (decomp `dd255b2`).
    #[doc(alias = "func_80025F70")]
    pub fn set_channel_fx_mix(&mut self, channel: u8, fx_mix: u8) {
        self.post_controller(channel, controller::FX_MIX, fx_mix);
    }

    /// Asks for a new adjustment of every channel's effect mix: `offset`
    /// (in 127ths) is added, the sum multiplied by `scale`.
    #[doc(alias = "func_80025FE0")]
    pub fn set_fx_mix_adjustment(&mut self, offset: f32, scale: f32) {
        self.post(SeqEvent::FxMixAdjustment { offset, scale }, 0);
    }

    /// Posts [`controller::FX_BUS`] for a channel.
    ///
    /// No caller in the game (decomp `dd255b2`).
    #[doc(alias = "func_8002603C")]
    pub fn set_channel_fx_bus(&mut self, channel: u8, bus: u8) {
        self.post_controller(channel, controller::FX_BUS, bus);
    }

    /// Posts a controller message without a delay. The two functions that
    /// build it themselves leave the duration unwritten; only a note-on
    /// reads it.
    fn post_controller(&mut self, channel: u8, controller: u8, value: u8) {
        self.send_midi(0, status::CONTROLLER, channel, controller, value);
    }

    /// The tempo of the sequence in microseconds per quarter note; 0
    /// without a target.
    ///
    /// # Panics
    ///
    /// Where the conversion stops the console (a sequence whose division is
    /// 0).
    #[doc(alias = "func_800260B0")]
    pub fn tempo(&self) -> i32 {
        match self.target() {
            Some(sequence) => truncate_to_i32(
                self.microseconds_per_tick as f32 / sequence.quarter_notes_per_tick(),
            ),
            None => 0,
        }
    }

    /// Puts every channel in the mask and takes every channel's fade away
    /// (level and target [`NO_FADE`]).
    #[doc(alias = "func_80026100")]
    pub fn reset_channel_fades(&mut self) {
        self.channel_mask = u32::MAX;
        for channel in &mut self.channels {
            channel.fade_target = NO_FADE;
            channel.level = NO_FADE;
        }
    }

    /// Posts [`controller::LEVEL`] 0 for a channel: the channel falls
    /// silent and leaves the mask. The channel number is cut to a byte.
    ///
    /// No caller in the game (decomp `dd255b2`).
    #[doc(alias = "func_80026188")]
    pub fn silence_channel(&mut self, channel: i32) {
        self.post_controller(channel as u8, controller::LEVEL, 0);
    }

    /// Puts a channel in the mask at once and posts
    /// [`controller::LEVEL`] [`NO_FADE`] for it.
    ///
    /// No caller in the game (decomp `dd255b2`).
    #[doc(alias = "func_800261D0")]
    pub fn enable_channel(&mut self, channel: i32) {
        self.channel_mask |= 1u32.wrapping_shl(channel as u32);
        self.post_controller(channel as u8, controller::LEVEL, NO_FADE);
    }

    /// Posts [`controller::FADE_TO`] for a channel.
    #[doc(alias = "func_80026238")]
    pub fn fade_channel(&mut self, channel: i32, level: u8) {
        self.post_controller(channel as u8, controller::FADE_TO, level);
    }

    /// Posts [`controller::FX_FLAG`] for a channel.
    ///
    /// No caller in the game (decomp `dd255b2`).
    #[doc(alias = "func_8002628C")]
    pub fn set_channel_fx_flag(&mut self, channel: i32, flag: u8) {
        self.post_controller(channel as u8, controller::FX_FLAG, flag);
    }

    /// Posts [`controller::LEVEL`] for a channel.
    #[doc(alias = "func_800262DC")]
    pub fn set_channel_level(&mut self, channel: i32, level: u8) {
        self.post_controller(channel as u8, controller::LEVEL, level);
    }

    /// Asks for a new tempo, in microseconds per quarter note (the low 24
    /// bits).
    #[doc(alias = "func_80026330")]
    pub fn set_tempo(&mut self, tempo: i32) {
        let event = SeqEvent::Meta {
            status: status::META,
            meta_type: status::META_TEMPO,
            data: [(tempo >> 16) as u8, (tempo >> 8) as u8, tempo as u8],
        };
        self.post(event, 0);
    }

    /// Posts a MIDI message of the game, due after `delay` microseconds.
    #[doc(alias = "func_8002ACE0")]
    pub fn send_midi(&mut self, delay: i32, status: u8, channel: u8, data1: u8, data2: u8) {
        let message = MidiMessage {
            status,
            channel,
            data1,
            data2,
            duration: 0,
        };
        self.post(SeqEvent::Midi(message), delay);
    }

    /// The sample of a voice.
    fn sample_of(&self, banks: &SoundBanks, voice: usize) -> Sample {
        let slot = self.voices[voice].sample.expect(VOICE_WITHOUT_SAMPLE);
        Sample::parse(&banks.waves[slot.index()])
    }

    /// Takes a voice out of the mapped list and puts it at the front of the
    /// free list; its sample has one holder less. Does nothing for a voice
    /// that is not mapped.
    ///
    /// # Panics
    ///
    /// With [`VOICE_WITHOUT_SAMPLE`] for a mapped voice that has none.
    #[doc(alias = "func_80029670")]
    pub fn unmap_voice(&mut self, banks: &mut SoundBanks, voice: usize) {
        let mut previous = None;
        let mut current = self.mapped_head;
        while let Some(candidate) = current {
            if candidate == voice {
                match previous {
                    Some(previous) => self.voice_next[previous] = self.voice_next[voice],
                    None => self.mapped_head = self.voice_next[voice],
                }
                if self.mapped_tail == Some(voice) {
                    self.mapped_tail = previous;
                }
                banks.release_wave(self.voices[voice].sample.expect(VOICE_WITHOUT_SAMPLE));
                self.voice_next[voice] = self.free_head;
                self.free_head = Some(voice);
                self.voice_count = self.voice_count.wrapping_sub(1);
                return;
            }
            previous = Some(candidate);
            current = self.voice_next[candidate];
        }
    }

    /// Releases a voice: its volume ramps to 0 over `time` microseconds,
    /// its priority drops to 0 (so that the synthesizer may steal it), and
    /// [`VOICE_END_DELAY`] after the ramp a [`SeqEvent::VoiceEnd`] gives it
    /// back. A voice that is still in its attack loses the event that would
    /// end the attack.
    #[doc(alias = "func_8002976C")]
    pub fn release_voice(&mut self, synth: &mut dyn Synthesizer, voice: usize, time: i32) {
        if self.voices[voice].envelope_phase == envelope_phase::ATTACK {
            self.queue.remove_where(
                |event| matches!(event, SeqEvent::Envelope { voice: of, .. } if *of == voice),
            );
        }
        let state = &mut self.voices[voice];
        state.velocity = 0;
        state.envelope_phase = envelope_phase::RELEASE;
        state.envelope_gain = 0;
        state.envelope_end = self.time.wrapping_add(time);
        let id = self.voice_id(voice);
        synth.set_priority(id, 0);
        synth.set_volume(id, 0, time);
        self.post(
            SeqEvent::VoiceEnd { voice },
            time.wrapping_add(VOICE_END_DELAY),
        );
    }

    /// Looks for the first posted [`SeqEvent::VoiceEnd`] of a voice. If it
    /// is due later than `limit` microseconds from now it is taken out of
    /// the queue. Returns whether the voice has no such event any more: the
    /// caller then releases it over `limit`.
    #[doc(alias = "func_800298E4")]
    pub fn drop_late_voice_end(&mut self, voice: usize, limit: i32) -> bool {
        let queue = &mut self.queue;
        let mut due = 0i32;
        let mut current = queue.links[POSTED_LIST].next;
        while let Some(node) = current {
            let next = queue.links[node].next;
            let item = queue.items[node - HEAD_NODES];
            due = due.wrapping_add(item.delta);
            if item.event == (SeqEvent::VoiceEnd { voice }) {
                if due <= limit {
                    return false;
                }
                if let Some(next) = next {
                    let delta = &mut queue.items[next - HEAD_NODES].delta;
                    *delta = delta.wrapping_add(item.delta);
                }
                link_remove(&mut queue.links, node);
                link_insert_after(&mut queue.links, node, FREE_LIST);
                return true;
            }
            current = next;
        }
        true
    }

    /// Maps a free voice for a note: it goes to the end of the mapped list,
    /// and the sample gets one more holder. `None` if no voice is free or
    /// the player has more voices mapped than its limit (so one more than
    /// the limit can be mapped).
    #[doc(alias = "func_80029A04")]
    pub fn map_voice(
        &mut self,
        banks: &mut SoundBanks,
        key: u8,
        velocity: u8,
        channel: u8,
        sample: WaveSlot,
    ) -> Option<usize> {
        if self.voice_count > self.max_voices {
            return None;
        }
        let voice = self.free_head?;
        self.free_head = self.voice_next[voice];
        self.voice_next[voice] = None;
        match self.mapped_head {
            None => self.mapped_head = Some(voice),
            Some(_) => {
                let tail = self.mapped_tail.expect("a mapped list without a tail");
                self.voice_next[tail] = Some(voice);
            }
        }
        self.mapped_tail = Some(voice);
        let state = &mut self.voices[voice];
        state.channel = channel;
        state.key = key;
        state.velocity = velocity;
        state.envelope_end = 0;
        self.voice_count = self.voice_count.wrapping_add(1);
        banks.retain_wave(sample);
        Some(voice)
    }

    /// The oldest mapped voice of a key and channel whose note is still on.
    #[doc(alias = "func_80029B18")]
    pub fn find_voice(&self, key: u8, channel: u8) -> Option<usize> {
        let mut current = self.mapped_head;
        while let Some(voice) = current {
            let state = &self.voices[voice];
            if state.key == key
                && state.channel == channel
                && state.phase != note_phase::RELEASED
                && state.phase != note_phase::HELD_BY_PEDAL
            {
                return Some(voice);
            }
            current = self.voice_next[voice];
        }
        None
    }

    /// The sample of the channel's instrument for a key and a velocity: a
    /// binary search over the instrument's samples, which are ordered by
    /// key range and, within one, by velocity range. Each sample looked at
    /// is loaded into the wave cache. The channel remembers the number of
    /// the sample found.
    #[doc(alias = "func_80029BA0")]
    pub fn find_sample(
        &mut self,
        banks: &mut SoundBanks,
        waves: &mut dyn WaveSource,
        key: u8,
        velocity: u8,
        channel: u8,
    ) -> Option<WaveSlot> {
        let instrument = i32::from(self.channels[usize::from(channel)].instrument);
        let mut low = 1i32;
        let mut high = i32::from(banks.instrument_wave_count(instrument as usize));
        while high >= low {
            let middle = (low + high) / 2;
            let slot = waves.wave(banks, instrument, middle - 1, Pool::Sequences);
            let sample = Sample::parse(&banks.waves[slot.index()]);
            if key >= sample.key_min
                && key <= sample.key_max
                && velocity >= sample.velocity_min
                && velocity <= sample.velocity_max
            {
                self.channels[usize::from(channel)].last_sample = (middle - 1) as u8;
                return Some(slot);
            }
            if key < sample.key_min || (velocity < sample.velocity_min && key <= sample.key_max) {
                high = middle - 1;
            } else {
                low = middle + 1;
            }
        }
        None
    }

    /// The volume of a voice for the synthesizer: the tremolo, the velocity
    /// and the envelope's gain, times the channel's volume, the sample's
    /// and the player's, times the channel's level if it has one.
    ///
    /// # Panics
    ///
    /// With [`VOICE_WITHOUT_SAMPLE`].
    #[doc(alias = "func_80029D54")]
    pub fn voice_volume(&self, banks: &SoundBanks, voice: usize) -> i16 {
        let state = &self.voices[voice];
        let sample = self.sample_of(banks, voice);
        let channel = &self.channels[usize::from(state.channel)];
        let voice_gain = ((i32::from(state.tremolo)
            * i32::from(state.velocity)
            * i32::from(state.envelope_gain))
            >> 6) as u32;
        let mut channel_gain = ((i32::from(channel.volume)
            * (i32::from(sample.volume) * i32::from(self.volume)))
            >> 14) as u32;
        if channel.level != NO_FADE {
            channel_gain = (u32::from(channel.level)
                .wrapping_mul(channel_gain)
                .wrapping_add(1))
                >> 8;
        }
        (voice_gain.wrapping_mul(channel_gain) >> 15) as i16
    }

    /// The effect mix of a voice: the low seven bits of the channel's mix
    /// plus the player's offset, times the player's scale, within 0 to
    /// 127; bit 7 of the channel's mix is passed on.
    ///
    /// # Panics
    ///
    /// Where a conversion stops the console (an offset or a scale that is
    /// not a small number).
    #[doc(alias = "func_80029E64")]
    pub fn voice_fx_mix(&self, voice: usize) -> u8 {
        let mix = self.channels[usize::from(self.voices[voice].channel)].fx_mix;
        let shifted =
            i32::from(mix & 0x7F).wrapping_add(truncate_to_i32(self.fx_mix_offset * 127.0));
        let scaled = truncate_to_i32(shifted as f32 * self.fx_mix_scale);
        scaled.clamp(0, 0x7F) as u8 | (mix & 0x80)
    }

    /// The microseconds from `time` to the end of the voice's envelope
    /// step; [`MIN_VOLUME_RAMP`] once the step has ended.
    #[doc(alias = "func_80029F5C")]
    pub fn envelope_time_left(&self, voice: usize, time: i32) -> i32 {
        let left = self.voices[voice].envelope_end.wrapping_sub(time);
        if left >= 0 { left } else { MIN_VOLUME_RAMP }
    }

    /// The pan of a voice: the channel's pan moved by the sample's offset
    /// from the centre, within 0 to 127.
    ///
    /// # Panics
    ///
    /// With [`VOICE_WITHOUT_SAMPLE`].
    #[doc(alias = "func_80029FA0")]
    pub fn voice_pan(&self, banks: &SoundBanks, voice: usize) -> u8 {
        let channel = &self.channels[usize::from(self.voices[voice].channel)];
        let pan = i32::from(channel.pan) + i32::from(self.sample_of(banks, voice).pan) - 0x40;
        pan.clamp(0, 0x7F) as u8
    }

    /// Resets every channel for a new sequence and gives it the first
    /// instrument of the table that has samples.
    ///
    /// # Panics
    ///
    /// If no instrument has samples (the original searches on behind the
    /// table).
    #[doc(alias = "func_8002A024")]
    pub fn reset_channels_for_sequence(
        &mut self,
        banks: &mut SoundBanks,
        waves: &mut dyn WaveSource,
    ) {
        let mut instrument = 0usize;
        while banks.instrument_wave_count(instrument) == 0 {
            instrument += 1;
        }
        for channel in 0..self.channels.len() {
            self.reset_channel(channel);
            self.set_channel_instrument(banks, waves, instrument as i32, channel as u8);
        }
    }

    /// Start-up of the channels: instrument 0, and the reset state.
    #[doc(alias = "func_8002A0CC")]
    pub fn init_channels(&mut self) {
        for channel in 0..self.channels.len() {
            self.channels[channel].instrument = 0;
            self.reset_channel(channel);
        }
    }

    /// Puts a channel in its reset state: centre pan, full volume,
    /// priority 5, a bend range of 200 cents, no pitch bend, no fade, no
    /// effect, filter and delay off. The instrument, the envelope and the
    /// oscillator settings stay.
    #[doc(alias = "func_8002A150")]
    pub fn reset_channel(&mut self, channel: usize) {
        let settings = &mut self.channels[channel];
        settings.fx_id = 0;
        settings.fx_mix = 0;
        settings.pan = 0x40;
        settings.volume = 0x7F;
        settings.priority = 5;
        settings.sustain = 0;
        settings.bend_range = 200;
        settings.pitch_bend = 1.0;
        settings.message_flags = 0;
        settings.level = NO_FADE;
        settings.fade_target = NO_FADE;
        settings.fade_time = 0;
        settings.fx_bus = 0;
        settings.delay = 0;
        settings.filter_key = 0;
        settings.filter_enabled = 0;
        settings.bank_select = 0;
    }

    /// Gives a channel an instrument: its pan, volume, priority and bend
    /// range, and, if the instrument has samples, the envelope of its first
    /// sample and its oscillator settings as the channel's own (which the
    /// notes do not use: the switch for them is cleared).
    ///
    /// # Panics
    ///
    /// For an instrument outside the table.
    #[doc(alias = "func_8002A318")]
    pub fn set_channel_instrument(
        &mut self,
        banks: &mut SoundBanks,
        waves: &mut dyn WaveSource,
        instrument: i32,
        channel: u8,
    ) {
        let entry = *banks.instrument(instrument as usize);
        let bytes = entry.as_bytes();
        let settings = &mut self.channels[usize::from(channel)];
        settings.instrument = instrument as u8;
        settings.pan = entry.pan();
        settings.volume = entry.volume();
        settings.priority = entry.priority();
        settings.bend_range = i16::from_be_bytes([bytes[0xC], bytes[0xD]]);
        if banks.instrument_wave_count(instrument as usize) == 0 {
            return;
        }
        let slot = waves.wave(banks, instrument, 0, Pool::Sequences);
        let sample = Sample::parse(&banks.waves[slot.index()]);
        let settings = &mut self.channels[usize::from(channel)];
        settings.attack_time = sample.attack_time;
        settings.decay_time = sample.decay_time;
        settings.release_time = sample.release_time;
        settings.attack_volume = sample.attack_volume;
        settings.decay_volume = sample.decay_volume;
        settings.detune = 0;
        let at = |from: usize| OscillatorSettings {
            kind: bytes[from],
            rate: bytes[from + 1],
            depth: bytes[from + 2],
            delay: bytes[from + 3],
        };
        settings.tremolo = at(4);
        settings.vibrato = at(8);
        settings.use_channel_envelope = 0;
        settings.oscillator_parameter = 0;
    }

    /// Takes the posted oscillator updates of a voice out of the queue and
    /// stops their oscillators, until the voice has none left.
    #[doc(alias = "func_8002A6A4")]
    pub fn remove_oscillator_events(&mut self, oscillators: &mut dyn Oscillators, voice: usize) {
        let mut current = self.queue.links[POSTED_LIST].next;
        while let Some(node) = current {
            let next = self.queue.links[node].next;
            let item = self.queue.items[node - HEAD_NODES];
            let found = match item.event {
                SeqEvent::Tremolo {
                    voice: of,
                    oscillator,
                } if of == voice => Some((oscillator, oscillator_flag::TREMOLO)),
                SeqEvent::Vibrato {
                    voice: of,
                    oscillator,
                    ..
                } if of == voice => Some((oscillator, oscillator_flag::VIBRATO)),
                _ => None,
            };
            if let Some((oscillator, flag)) = found {
                oscillators.stop(oscillator);
                link_remove(&mut self.queue.links, node);
                if let Some(next) = next {
                    let delta = &mut self.queue.items[next - HEAD_NODES].delta;
                    *delta = delta.wrapping_add(item.delta);
                }
                link_insert_after(&mut self.queue.links, node, FREE_LIST);
                self.voices[voice].oscillators &= !flag;
                if self.voices[voice].oscillators == 0 {
                    return;
                }
            }
            current = next;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Made-up semitone ratios (not the ROM's words): an octave up and
    /// down, so that the powers are exact.
    fn octaves() -> SemitoneRatios {
        SemitoneRatios::from_words(2.0f32.to_bits(), 0.5f32.to_bits())
    }

    #[test]
    fn a_power_of_the_ratio_is_built_by_squaring() {
        let ratios = octaves();
        assert_eq!(ratios.ratio(0), 1.0);
        assert_eq!(ratios.ratio(5), 32.0);
        assert_eq!(ratios.ratio(-3), 0.125);
    }

    #[test]
    #[should_panic(expected = "never returns")]
    fn the_smallest_power_panics() {
        octaves().ratio(i32::MIN);
    }

    #[test]
    fn the_vibrato_depth_grows_with_the_setting() {
        assert_eq!(vibrato_depth(0), 1.0);
        assert_eq!(vibrato_depth(1), VIBRATO_DEPTH_BASE);
        assert!(vibrato_depth(255) > vibrato_depth(254));
    }

    #[test]
    fn a_new_pool_hands_out_its_oscillators_in_order() {
        let mut config = SequencePlayerConfig {
            max_voices: 2,
            max_events: 4,
            max_channels: 2,
            debug_flags: 0,
            oscillators: false,
        };
        let mut pool = OscillatorPool::install(&mut config, 3);
        assert!(config.oscillators);
        let settings = OscillatorSettings {
            kind: oscillator_kind::TREMOLO,
            rate: 0x83,
            depth: 100,
            delay: 2,
        };
        let first = pool.start(settings).unwrap();
        assert_eq!(first.oscillator, OscillatorId(0));
        assert_eq!(first.delay, 2 << 14);
        assert_eq!(first.value, Some(77.0));
        assert_eq!(pool.states[0].period, 0x80);
        assert_eq!(pool.start(settings).unwrap().oscillator, OscillatorId(1));
        pool.stop(OscillatorId(0));
        assert_eq!(pool.start(settings).unwrap().oscillator, OscillatorId(0));
        // No delay, no oscillator.
        assert!(
            pool.start(OscillatorSettings {
                delay: 0,
                ..settings
            })
            .is_none()
        );
    }

    #[test]
    fn an_item_is_inserted_by_its_delay() {
        let mut queue = EventQueue::<SeqEvent>::new(4);
        queue.post(SeqEvent::Play, 10, false);
        queue.post(SeqEvent::Stop, 30, false);
        // Take the next free item by hand, as the tempo change holds one.
        let node = queue.links[FREE_LIST].next.unwrap();
        link_remove(&mut queue.links, node);
        queue.items[node - HEAD_NODES].event = SeqEvent::Timer;
        queue.items[node - HEAD_NODES].delta = 10;
        insert_by_delay(&mut queue, node);
        assert_eq!(queue.next_event(), Some((SeqEvent::Play, 10)));
        assert_eq!(queue.next_event(), Some((SeqEvent::Timer, 0)));
        assert_eq!(queue.next_event(), Some((SeqEvent::Stop, 20)));
    }

    #[test]
    fn a_negative_float_is_all_ones_as_an_unsigned() {
        assert_eq!(float_to_unsigned(126.9), 126);
        assert_eq!(float_to_unsigned(-0.5), 0);
        assert_eq!(float_to_unsigned(-1.0), u32::MAX);
        assert_eq!(float_to_unsigned(-47.3), u32::MAX);
    }

    #[test]
    fn the_type_codes_are_the_originals() {
        assert_eq!(SeqEvent::default().type_code(), 0);
        assert_eq!(SeqEvent::Stopping.type_code(), 17);
        assert_eq!(SeqEvent::NoteOff(MidiMessage::default()).type_code(), 21);
        assert_eq!(SeqEvent::None.type_code(), -1);
        assert_eq!(SeqEvent::Other(8).type_code(), 8);
    }
}
