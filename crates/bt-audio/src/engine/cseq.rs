//! The compact MIDI sequence: the music format of the game and its parser.
//!
//! A piece of music is one asset: a header (the ticks per quarter note, the
//! number of tracks, one offset per track) followed by the tracks. A track
//! is a stream of delta times and events, one track per MIDI channel, and
//! the stream is compressed with back-references into itself. The sequence
//! player pulls the events out in time order ([`CompactSequence::next_event`])
//! and asks how long to wait for the next one
//! ([`CompactSequence::next_delta`]).
//!
//! # What is ported
//!
//! Rare's copy of libultra's `alCSeq` functions, from two translation units
//! of the decomp (`dd255b2`), eleven functions, all of them:
//!
//! | Original | Here | libultra |
//! |---|---|---|
//! | `func_80024EE0` | [`CompactSequence::new`] | `alCSeqNew` |
//! | `func_80025084` | [`CompactSequence::next_event`] | `alCSeqNextEvent` |
//! | `func_80025224` | [`CompactSequence::read_track_event`] | its event decoder |
//! | `func_80025668` | [`CompactSequence::ticks`] | `alCSeqGetTicks` |
//! | `func_80025680` | [`CompactSequence::restore_marker`] | `alCSeqSetLoc` |
//! | `func_80025750` | [`CompactSequence::marker`] | `alCSeqGetLoc` |
//! | `func_80025820` | [`CompactSequence::marker_before_tick`] | `alCSeqNewMarker` |
//! | `func_8002597C` | [`CompactSequence::loop_start_markers`] | none (Rare's) |
//! | `func_80025BF0` | [`CompactSequence::read_track_byte`] | `__getTrackByte` |
//! | `func_80025DE4` | [`CompactSequence::read_variable_length`] | `__readVarLen` |
//! | `func_8002ABE0` | [`CompactSequence::next_delta`] | `__alCSeqNextDelta` |
//!
//! The first ten are all of `core1/1E3CA10.c`; the last is one of the two
//! functions of `core1/1E42660.c` (the other, `func_8002AB30`, belongs to the
//! synthesizer). Nothing is deferred.
//!
//! # The format
//!
//! All numbers are big-endian.
//!
//! - **Header:** the division (ticks per quarter note) at 0, the number of
//!   tracks at 4 (at most [`MAX_TRACKS`]), then one 32-bit offset per track
//!   from the start of the data; an offset of 0 is a track that does not
//!   exist.
//! - **Track:** a delta time, an event, a delta time, an event, and so on.
//!   A delta time is a variable-length quantity (seven bits per byte, the
//!   high bit set on every byte but the last).
//! - **Events:** a MIDI message (a status byte with the high bit set, or
//!   none: then the last status of the track is used again), where a note-on
//!   also carries its duration as a variable-length quantity; or a meta
//!   event, `0xFF` and a type: `0x51` tempo (three bytes), `0x2F` end of
//!   track, `0x2E` loop start (two bytes), `0x2D` loop
//!   end (the loop count, the count that is left, and as four bytes the
//!   distance to jump back, counted from the byte behind them).
//! - **Back-references:** in the byte stream of a track, `0xFE` followed by
//!   a 16-bit distance and a length stands for that many bytes of the data,
//!   starting `distance` bytes before the `0xFE` (a length of 0 stands for
//!   256); `0xFE 0xFE` is one literal `0xFE`. A copy is not expanded
//!   again. The loop-end parameters are read past this mechanism, straight
//!   from the data.
//!
//! # State: which original field became which
//!
//! The original has no globals here. Its sequence struct (`TTCSeq`, libultra's
//! `ALCSeq`, 0x1D8 bytes) and its marker (`TTCSeqMarker`, 0x1CC bytes) hold
//! five parallel arrays of 32 entries; here they are one [`TrackCursor`] per
//! track.
//!
//! | Original | Here |
//! |---|---|
//! | `base` (pointer to the asset) | the bytes the sequence owns ([`CompactSequence::data`]) |
//! | `validTracks`, `lastTicks`, `lastDeltaTicks` | [`SequenceMarker`] fields of the same names |
//! | `qnpt` | [`CompactSequence::quarter_notes_per_tick`] |
//! | `deltaFlag` | a private `bool` (see [`CompactSequence::next_delta`]) |
//! | `curLoc[i]` | [`TrackCursor::position`] |
//! | `curBUPtr[i]`, `curBULen[i]` | [`TrackCursor::copy_position`], [`TrackCursor::copy_remaining`] |
//! | `lastStatus[i]` | [`TrackCursor::running_status`] |
//! | `evtDeltaTicks[i]` | [`TrackCursor::delta_ticks`] |
//!
//! # Equivalence decisions
//!
//! - **Offsets in place of pointers.** The original's cursors are pointers
//!   into the asset; here they are offsets from the start of the data, with
//!   `None` for the original's null pointer. The arithmetic is the same
//!   modulo 2^32, so a cursor that the data sends outside itself (a
//!   back-reference or a loop distance that is too large) is kept as the
//!   original keeps it. Markers hold offsets too, so they stay right when
//!   the bytes move.
//! - **Reads outside the data stop.** Where the original would read a byte
//!   that is not part of the sequence (a cursor outside the data, a null
//!   cursor, a header that names more than 32 tracks and so runs past the
//!   arrays of the struct), its result depends on what lies next to the
//!   asset in memory. The port panics there, with a message that starts
//!   with `compact sequence:`. No sequence of the ROM gets there, apart
//!   from the one read of the next point (the oracle test walks every one
//!   of them to its end).
//! - **The delta behind the end reads 0 past the data.** After every event
//!   but a track end the original reads the track's next delta, also after
//!   the event that ends the sequence. In six sequences of the ROM that
//!   event is the last thing in the asset, so the original reads at least
//!   one byte of whatever follows the asset in memory, adds it to the delta
//!   of the track that has just ended, and never uses it. The port reads
//!   those bytes as 0 (as the oracle's memory has them), so the dead
//!   track's delta and cursor are defined; everything else is unaffected.
//! - **Uninitialised reads stop too.** `func_80025084` picks the track with
//!   the smallest delta; when no track is valid (or every valid one waits
//!   0xFFFFFFFF ticks) the original reads the track number from a stack slot
//!   it never wrote. An unknown meta type leaves the caller's event
//!   unwritten, and the original then acts on whatever type was in it
//!   before (in the sequence player: uninitialised stack). In both cases
//!   [`CompactSequence::next_event`] panics. [`CompactSequence::read_track_event`]
//!   itself is exact: it returns [`EventKind::UnknownMeta`].
//! - **Values in place of out-parameters.** The original fills the caller's
//!   event, marker and delta; here they are return values. What the
//!   original leaves unwritten in the caller's memory (the duration of a
//!   message that is not a note-on, the marker entries of tracks the
//!   sequence does not have, the delta when no track is valid) does not
//!   exist or has the default value. [`CompactSequence::new`] likewise
//!   returns a fresh value where the original overwrites a struct and leaves
//!   as they were the entries of the tracks beyond the header's count and
//!   the delta of a track without an offset; those are read only if a
//!   marker of another sequence makes such a track valid.
//! - **The two scans keep their own position.** `func_80025820` and
//!   `func_8002597C` walk a second sequence struct on the stack over the
//!   same bytes. Walking with loops off resets every loop counter it
//!   passes, in the shared data, so both methods take `&mut self`.
//! - **The header's division as a float.** IDO converts the unsigned
//!   division through a signed conversion and adds 2^32 as a `float` when
//!   the high bit is set, which rounds twice; `u32_to_f32` does the same
//!   instead of Rust's single rounding.
//!
//! # The bytes are shared with the asset cache
//!
//! The loop-end handler writes the remaining loop count into the data. In
//! the original the data is the cached asset itself, so a count that was
//! running when the music stopped is still there when the same asset is
//! played again without leaving the cache. A caller that needs that keeps
//! the bytes alive across sequences with [`CompactSequence::into_data`].

/// The most tracks a sequence can have: the size of the original's
/// per-track arrays.
pub const MAX_TRACKS: usize = 32;

/// Header: the division, ticks per quarter note.
const DIVISION_OFFSET: u32 = 0;
/// Header: the number of tracks.
const TRACK_COUNT_OFFSET: u32 = 4;
/// Header: the first of the track offsets.
const TRACK_OFFSETS_OFFSET: u32 = 8;

/// In a track's byte stream: a back-reference follows, or a second one of
/// this for a literal.
const BACK_REFERENCE: u8 = 0xFE;
/// The bytes of a back-reference after its marker byte up to the end of its
/// length byte, plus the marker itself: the distance counts from there.
const BACK_REFERENCE_SIZE: u32 = 4;
/// A remaining loop count that is never counted down.
const LOOP_FOREVER: u8 = 0xFF;
/// The bytes of a loop end after its meta type: two counts and the distance.
const LOOP_END_SIZE: u32 = 6;

/// The bit that makes a byte of a track a status byte.
const STATUS_BIT: u8 = 0x80;
/// The bits of a status byte that are the kind of message (the others are
/// the channel).
const STATUS_MASK: u8 = 0xF0;

/// The MIDI status codes (the high four bits of a status byte) and the meta
/// events of the format. The sequence player switches on the same codes.
pub mod status {
    /// A note-off.
    pub const NOTE_OFF: u8 = 0x80;
    /// A note-on.
    pub const NOTE_ON: u8 = 0x90;
    /// Polyphonic key pressure.
    pub const POLY_PRESSURE: u8 = 0xA0;
    /// A controller change.
    pub const CONTROLLER: u8 = 0xB0;
    /// A program change, which has one data byte.
    pub const PROGRAM_CHANGE: u8 = 0xC0;
    /// Channel pressure, which has one data byte.
    pub const CHANNEL_PRESSURE: u8 = 0xD0;
    /// A pitch bend.
    pub const PITCH_BEND: u8 = 0xE0;
    /// The status of a meta event.
    pub const META: u8 = 0xFF;
    /// The type of the tempo meta event.
    pub const META_TEMPO: u8 = 0x51;
    /// The type of the meta event that ends a track.
    pub const META_END_OF_TRACK: u8 = 0x2F;
    /// The type of the meta event that starts a loop.
    pub const META_LOOP_START: u8 = 0x2E;
    /// The type of the meta event that ends a loop.
    pub const META_LOOP_END: u8 = 0x2D;
}

use status::{
    CHANNEL_PRESSURE, META, META_END_OF_TRACK, META_LOOP_END, META_LOOP_START, META_TEMPO, NOTE_ON,
    PROGRAM_CHANGE,
};

/// Where one track stands: the original's `curLoc`, `curBUPtr`, `curBULen`,
/// `lastStatus` and `evtDeltaTicks` entries of a track.
///
/// Positions are offsets from the start of the sequence data; `None` is the
/// original's null pointer (a track that does not exist, or no
/// back-reference yet).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TrackCursor {
    /// The next byte of the track in the data.
    pub position: Option<u32>,
    /// The next byte of the running back-reference.
    pub copy_position: Option<u32>,
    /// How many bytes the running back-reference still has; while it is not
    /// 0 the track's bytes come from `copy_position`.
    pub copy_remaining: u8,
    /// The status of the last MIDI message with a status byte, which a
    /// message without one uses again; 0 after a tempo or loop event.
    pub running_status: u8,
    /// The ticks until the track's next event, counted from the last event
    /// of the sequence once the deltas are up to date.
    pub delta_ticks: u32,
}

/// A position in a sequence that can be taken and gone back to: the
/// original's `TTCSeqMarker` (libultra's `ALCSeqMarker`), and the same
/// fields of the sequence itself.
#[doc(alias = "TTCSeqMarker")]
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SequenceMarker {
    /// One bit per track that has not ended (bit 0 is track 0).
    pub valid_tracks: u32,
    /// The time of the last event, in ticks from the start.
    pub last_ticks: u32,
    /// The delta of the last event: what the tracks' deltas are still to be
    /// reduced by.
    pub last_delta_ticks: u32,
    /// The tracks, by number.
    pub tracks: [TrackCursor; MAX_TRACKS],
}

/// What an event of a sequence is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EventKind {
    /// A MIDI message (type 1).
    Midi {
        /// The status with the channel bits cleared, or the track's running
        /// status as it is.
        status: u8,
        /// The track the message is from, which is its MIDI channel.
        channel: u8,
        byte1: u8,
        /// 0 for the two messages that have one data byte (program change
        /// and channel pressure).
        byte2: u8,
        /// The length of the note in ticks, for a note-on only.
        duration: Option<u32>,
    },
    /// A tempo change (type 3): the microseconds per quarter note,
    /// big-endian, as in a standard MIDI file.
    Tempo { bytes: [u8; 3] },
    /// The last track ended (type 4).
    SequenceEnd,
    /// A track ended and others go on (type 0x12).
    TrackEnd,
    /// The start of a loop (type 0x13).
    LoopStart {
        /// The number of the loop, which [`CompactSequence::loop_start_markers`]
        /// looks for.
        number: u8,
        /// The byte after the number. The parser passes it on; nothing
        /// reads it.
        trailer: u8,
    },
    /// The end of a loop (type 0x14); the track has jumped back or gone on.
    LoopEnd,
    /// A meta event of a type the parser does not know. The original
    /// returns without writing the event.
    UnknownMeta { meta_type: u8 },
}

impl EventKind {
    /// The original's event type code, which the sequence player switches
    /// on; `None` for [`EventKind::UnknownMeta`], which has none.
    pub fn type_code(&self) -> Option<i16> {
        match self {
            EventKind::Midi { .. } => Some(1),
            EventKind::Tempo { .. } => Some(3),
            EventKind::SequenceEnd => Some(4),
            EventKind::TrackEnd => Some(0x12),
            EventKind::LoopStart { .. } => Some(0x13),
            EventKind::LoopEnd => Some(0x14),
            EventKind::UnknownMeta { .. } => None,
        }
    }
}

/// An event with its time.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SequenceEvent {
    /// The ticks from the event before it to this one.
    pub delta_ticks: u32,
    pub kind: EventKind,
}

/// A compact MIDI sequence being read: the original's `TTCSeq` (libultra's
/// `ALCSeq`) together with the asset bytes it points to.
#[doc(alias = "TTCSeq")]
#[derive(Debug, Clone, PartialEq)]
pub struct CompactSequence {
    data: Vec<u8>,
    position: Position,
    quarter_notes_per_tick: f32,
}

/// Where a reading of the sequence stands: the tracks' cursors, and whether
/// their deltas still have the delta of the last event to lose. The
/// sequence has one; each scan has one of its own over the same bytes.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct Position {
    location: SequenceMarker,
    deltas_pending: bool,
}

/// `u32` to `f32` as IDO compiles the cast: a signed conversion, and for a
/// value with the high bit set 2^32 added in single precision, which rounds
/// a second time.
fn u32_to_f32(value: u32) -> f32 {
    let signed = value as i32;
    let converted = signed as f32;
    if signed < 0 {
        converted + 4_294_967_296.0
    } else {
        converted
    }
}

/// The byte of the data at `position`.
///
/// # Panics
///
/// If the position is outside the data.
fn byte_at(data: &[u8], position: u32) -> u8 {
    match data.get(position as usize) {
        Some(byte) => *byte,
        None => panic!(
            "compact sequence: read at offset {position:#x}, outside the {:#x} bytes of the data",
            data.len()
        ),
    }
}

/// A byte of a track's stream. With `behind_the_end` (the delta that is read
/// behind the event that ends the sequence, see `Reader::next_event`) a
/// position outside the data reads as 0.
fn stream_byte(data: &[u8], position: u32, behind_the_end: bool) -> u8 {
    if behind_the_end && position as usize >= data.len() {
        return 0;
    }
    byte_at(data, position)
}

/// A big-endian word of the data.
fn word_at(data: &[u8], position: u32) -> u32 {
    (0..4).fold(0, |word, i| {
        word << 8 | u32::from(byte_at(data, position.wrapping_add(i)))
    })
}

/// The number of tracks the header names.
///
/// # Panics
///
/// If it is more than [`MAX_TRACKS`]: the original's loops then run past the
/// per-track arrays of its struct.
fn track_count(data: &[u8]) -> usize {
    let count = word_at(data, TRACK_COUNT_OFFSET) as usize;
    assert!(
        count <= MAX_TRACKS,
        "compact sequence: the header names {count} tracks, more than {MAX_TRACKS}"
    );
    count
}

/// The cursor the bytes of a track come from, unwrapped.
fn expect_cursor(cursor: Option<u32>, track: usize) -> u32 {
    match cursor {
        Some(position) => position,
        None => panic!("compact sequence: track {track} is read through a null cursor"),
    }
}

/// A [`Position`] in some sequence data, with the parser's functions.
struct Reader<'a> {
    data: &'a mut [u8],
    position: &'a mut Position,
}

impl<'a> Reader<'a> {
    fn new(data: &'a mut [u8], position: &'a mut Position) -> Reader<'a> {
        Reader { data, position }
    }

    /// The start of the sequence: `func_80024EE0` without the division.
    fn rewind(&mut self) {
        self.position.location.valid_tracks = 0;
        self.position.location.last_delta_ticks = 0;
        self.position.location.last_ticks = 0;
        self.position.deltas_pending = true;
        for track in 0..track_count(self.data) {
            let cursor = &mut self.position.location.tracks[track];
            cursor.running_status = 0;
            cursor.copy_position = None;
            cursor.copy_remaining = 0;
            let offset = word_at(self.data, TRACK_OFFSETS_OFFSET + 4 * track as u32);
            if offset != 0 {
                self.position.location.valid_tracks |= 1 << track;
                cursor.position = Some(offset);
                let delta = self.read_variable_length(track);
                self.position.location.tracks[track].delta_ticks = delta;
            } else {
                cursor.position = None;
            }
        }
    }

    fn read_track_byte(&mut self, track: usize) -> u8 {
        self.track_byte(track, false)
    }

    /// [`Reader::read_track_byte`], where with `behind_the_end` a position
    /// outside the data reads as 0 ([`stream_byte`]).
    fn track_byte(&mut self, track: usize, behind_the_end: bool) -> u8 {
        let cursor = &mut self.position.location.tracks[track];
        if cursor.copy_remaining != 0 {
            let position = expect_cursor(cursor.copy_position, track);
            let byte = stream_byte(self.data, position, behind_the_end);
            cursor.copy_position = Some(position.wrapping_add(1));
            cursor.copy_remaining -= 1;
            return byte;
        }
        let mut position = expect_cursor(cursor.position, track);
        let mut next = || {
            let byte = stream_byte(self.data, position, behind_the_end);
            position = position.wrapping_add(1);
            cursor.position = Some(position);
            byte
        };
        let byte = next();
        if byte != BACK_REFERENCE {
            return byte;
        }
        let distance_high = next();
        if distance_high == BACK_REFERENCE {
            // Two of them are one literal.
            return byte;
        }
        let distance_low = next();
        let length = next();
        let distance = u32::from(distance_high) << 8 | u32::from(distance_low);
        // The distance counts back from the marker byte; the cursor is four
        // bytes past it.
        let copy = position.wrapping_sub(distance + BACK_REFERENCE_SIZE);
        let byte = stream_byte(self.data, copy, behind_the_end);
        cursor.copy_position = Some(copy.wrapping_add(1));
        // A length of 0 wraps: the next 255 bytes are copied too.
        cursor.copy_remaining = length.wrapping_sub(1);
        byte
    }

    fn read_variable_length(&mut self, track: usize) -> u32 {
        self.variable_length(track, false)
    }

    /// [`Reader::read_variable_length`], with the leniency of
    /// [`Reader::track_byte`].
    fn variable_length(&mut self, track: usize, behind_the_end: bool) -> u32 {
        let mut value = u32::from(self.track_byte(track, behind_the_end));
        if value & 0x80 != 0 {
            value &= 0x7F;
            loop {
                let byte = u32::from(self.track_byte(track, behind_the_end));
                // Bits shifted past 32 are lost, as in the original.
                value = (value << 7) + (byte & 0x7F);
                if byte & 0x80 == 0 {
                    break;
                }
            }
        }
        value
    }

    fn read_track_event(&mut self, track: usize, loops_on: bool) -> EventKind {
        let status = self.read_track_byte(track);
        if status == META {
            let meta_type = self.read_track_byte(track);
            return match meta_type {
                META_TEMPO => {
                    let bytes = [
                        self.read_track_byte(track),
                        self.read_track_byte(track),
                        self.read_track_byte(track),
                    ];
                    self.position.location.tracks[track].running_status = 0;
                    EventKind::Tempo { bytes }
                }
                META_END_OF_TRACK => {
                    // A toggle, as in the original: ending a track that is
                    // not valid makes it valid.
                    self.position.location.valid_tracks ^= 1 << track;
                    if self.position.location.valid_tracks != 0 {
                        EventKind::TrackEnd
                    } else {
                        EventKind::SequenceEnd
                    }
                }
                META_LOOP_START => {
                    let number = self.read_track_byte(track);
                    let trailer = self.read_track_byte(track);
                    self.position.location.tracks[track].running_status = 0;
                    EventKind::LoopStart { number, trailer }
                }
                META_LOOP_END => {
                    self.end_loop(track, loops_on);
                    EventKind::LoopEnd
                }
                _ => EventKind::UnknownMeta { meta_type },
            };
        }
        let (status, byte1) = if status & STATUS_BIT != 0 {
            let masked = status & STATUS_MASK;
            let byte1 = self.read_track_byte(track);
            self.position.location.tracks[track].running_status = masked;
            (masked, byte1)
        } else {
            (self.position.location.tracks[track].running_status, status)
        };
        let kind = status & STATUS_MASK;
        let mut byte2 = 0;
        let mut duration = None;
        if kind != PROGRAM_CHANGE && kind != CHANNEL_PRESSURE {
            byte2 = self.read_track_byte(track);
            if kind == NOTE_ON {
                duration = Some(self.read_variable_length(track));
            }
        }
        EventKind::Midi {
            status,
            channel: track as u8,
            byte1,
            byte2,
            duration,
        }
    }

    /// The loop-end parameters, read straight from the data (not through a
    /// running back-reference): the loop count, the count that is left, and
    /// the distance back to the loop start.
    fn end_loop(&mut self, track: usize, loops_on: bool) {
        let cursor = &mut self.position.location.tracks[track];
        let position = expect_cursor(cursor.position, track);
        let count = byte_at(self.data, position);
        let left_at = position.wrapping_add(1);
        let left = byte_at(self.data, left_at);
        let after = position.wrapping_add(LOOP_END_SIZE);
        if left == 0 || !loops_on {
            // The loop is over, or loops are off: go on behind it, with the
            // counter loaded for the next time round.
            self.data[left_at as usize] = count;
            cursor.position = Some(after);
        } else {
            if left != LOOP_FOREVER {
                self.data[left_at as usize] = left - 1;
            }
            let distance = word_at(self.data, position.wrapping_add(2));
            cursor.position = Some(after.wrapping_sub(distance));
        }
        cursor.running_status = 0;
    }

    /// Brings the deltas of the valid tracks up to date and returns the
    /// smallest with its track (the first of equals); 0xFFFFFFFF and no
    /// track if none is below that.
    fn smallest_delta(&mut self) -> (u32, Option<usize>) {
        let mut smallest = u32::MAX;
        let mut first = None;
        let last_delta = self.position.location.last_delta_ticks;
        for track in 0..track_count(self.data) {
            if (self.position.location.valid_tracks >> track) & 1 == 0 {
                continue;
            }
            let cursor = &mut self.position.location.tracks[track];
            if self.position.deltas_pending {
                cursor.delta_ticks = cursor.delta_ticks.wrapping_sub(last_delta);
            }
            if cursor.delta_ticks < smallest {
                smallest = cursor.delta_ticks;
                first = Some(track);
            }
        }
        (smallest, first)
    }

    fn next_event(&mut self, loops_on: bool) -> SequenceEvent {
        let (delta_ticks, track) = self.smallest_delta();
        let Some(track) = track else {
            panic!(
                "compact sequence: no track has a next event; the original reads the track \
                 number from an uninitialised stack slot here"
            );
        };
        let kind = self.read_track_event(track, loops_on);
        if let EventKind::UnknownMeta { meta_type } = kind {
            panic!(
                "compact sequence: unknown meta event {meta_type:#04x}; the original leaves the \
                 event unwritten and goes on with the type its caller's memory held"
            );
        }
        self.position.location.last_ticks =
            self.position.location.last_ticks.wrapping_add(delta_ticks);
        self.position.location.last_delta_ticks = delta_ticks;
        if kind != EventKind::TrackEnd {
            // Also after the end of the sequence: the original reads one
            // more delta behind the last end-of-track event. Where that
            // event is the last thing in the data (six sequences of the
            // ROM), the read is past the asset; the bytes there read as 0
            // here. Nothing uses the value: the track has ended.
            let delta = self.variable_length(track, kind == EventKind::SequenceEnd);
            let cursor = &mut self.position.location.tracks[track];
            cursor.delta_ticks = cursor.delta_ticks.wrapping_add(delta);
        }
        self.position.deltas_pending = true;
        SequenceEvent { delta_ticks, kind }
    }

    fn marker(&self) -> SequenceMarker {
        marker_of(self.data, &self.position.location)
    }
}

/// A position as a marker: the entries of the tracks the header names; the
/// others stay at their default.
fn marker_of(data: &[u8], location: &SequenceMarker) -> SequenceMarker {
    let mut marker = SequenceMarker {
        valid_tracks: location.valid_tracks,
        last_ticks: location.last_ticks,
        last_delta_ticks: location.last_delta_ticks,
        ..SequenceMarker::default()
    };
    let count = track_count(data);
    marker.tracks[..count].copy_from_slice(&location.tracks[..count]);
    marker
}

impl CompactSequence {
    /// Starts a sequence at its beginning: every track the header gives an
    /// offset is valid and has its first delta read.
    ///
    /// # Panics
    ///
    /// If the data sends a read outside itself, here and in every method
    /// that reads the data (see the module documentation).
    #[doc(alias = "func_80024EE0")]
    pub fn new(data: Vec<u8>) -> CompactSequence {
        // The rewind sets the deltas pending.
        let mut sequence = CompactSequence {
            data,
            position: Position::default(),
            quarter_notes_per_tick: 0.0,
        };
        sequence.reader().rewind();
        // A division of 0 gives infinity, as on the console (no trap).
        sequence.quarter_notes_per_tick =
            1.0 / u32_to_f32(word_at(&sequence.data, DIVISION_OFFSET));
        sequence
    }

    /// A sequence in a given state, over its data: for loading a state, and
    /// for the oracle test.
    pub fn from_parts(
        data: Vec<u8>,
        location: SequenceMarker,
        quarter_notes_per_tick: f32,
        deltas_pending: bool,
    ) -> CompactSequence {
        CompactSequence {
            data,
            position: Position {
                location,
                deltas_pending,
            },
            quarter_notes_per_tick,
        }
    }

    fn reader(&mut self) -> Reader<'_> {
        Reader::new(&mut self.data, &mut self.position)
    }

    /// The bytes of the sequence, with the loop counters as the parser left
    /// them.
    pub fn data(&self) -> &[u8] {
        &self.data
    }

    /// Gives the bytes back, with the loop counters as the parser left them.
    pub fn into_data(self) -> Vec<u8> {
        self.data
    }

    /// The whole position, also the entries of tracks the header does not
    /// name ([`CompactSequence::marker`] leaves those out).
    pub fn location(&self) -> &SequenceMarker {
        &self.position.location
    }

    /// The quarter notes per tick: 1 over the header's division. The
    /// sequence player multiplies the tempo with it.
    pub fn quarter_notes_per_tick(&self) -> f32 {
        self.quarter_notes_per_tick
    }

    /// Whether the tracks' deltas still have the delta of the last event to
    /// lose: set by a new sequence and by every event, cleared by
    /// [`CompactSequence::next_delta`].
    pub fn deltas_pending(&self) -> bool {
        self.position.deltas_pending
    }

    /// The next event in time order: the one of the track with the smallest
    /// delta, the lowest track first among equals. With `loops_on` false a
    /// loop end never jumps back.
    ///
    /// After the event the track's next delta is read, also behind the event
    /// that ends the sequence (bytes past the data read as 0 there); only an
    /// event that ends a track while others go on reads nothing more.
    ///
    /// # Panics
    ///
    /// If no track has a next event (the caller asks
    /// [`CompactSequence::next_delta`] first, or stops at
    /// [`EventKind::SequenceEnd`]), or at a meta event of an unknown type;
    /// the original reads uninitialised memory in both cases.
    #[doc(alias = "func_80025084")]
    pub fn next_event(&mut self, loops_on: bool) -> SequenceEvent {
        self.reader().next_event(loops_on)
    }

    /// Decodes the next event of one track, without looking at the deltas.
    /// [`CompactSequence::next_event`] is its only caller in the game.
    ///
    /// # Panics
    ///
    /// If `track` is not below [`MAX_TRACKS`].
    #[doc(alias = "func_80025224")]
    pub fn read_track_event(&mut self, track: usize, loops_on: bool) -> EventKind {
        self.reader().read_track_event(track, loops_on)
    }

    /// The time of the last event, in ticks from the start of the sequence.
    #[doc(alias = "func_80025668")]
    pub fn ticks(&self) -> u32 {
        self.position.location.last_ticks
    }

    /// Goes to a marked position: the marker's entries of the tracks the
    /// header names replace the sequence's.
    ///
    /// No caller in the game (decomp `dd255b2`).
    #[doc(alias = "func_80025680")]
    pub fn restore_marker(&mut self, marker: &SequenceMarker) {
        self.position.location.valid_tracks = marker.valid_tracks;
        self.position.location.last_ticks = marker.last_ticks;
        self.position.location.last_delta_ticks = marker.last_delta_ticks;
        let count = track_count(&self.data);
        self.position.location.tracks[..count].copy_from_slice(&marker.tracks[..count]);
    }

    /// Marks the current position: the entries of the tracks the header
    /// names; the others are at their default.
    ///
    /// No caller in the game (decomp `dd255b2`).
    #[doc(alias = "func_80025750")]
    pub fn marker(&self) -> SequenceMarker {
        marker_of(&self.data, &self.position.location)
    }

    /// Marks the position in front of the first event that is at or after
    /// `ticks`, or in front of the event that ends the sequence if it ends
    /// earlier. The sequence is walked from its start with loops off, at
    /// least one event far; its own position stays, but every loop counter
    /// on the way is reset in the data.
    ///
    /// No caller in the game (decomp `dd255b2`).
    #[doc(alias = "func_80025820")]
    pub fn marker_before_tick(&mut self, ticks: u32) -> SequenceMarker {
        let mut position = Position::default();
        let mut walk = Reader::new(&mut self.data, &mut position);
        walk.rewind();
        loop {
            let marker = walk.marker();
            let event = walk.next_event(false);
            if event.kind == EventKind::SequenceEnd || walk.position.location.last_ticks >= ticks {
                return marker;
            }
        }
    }

    /// Looks for the loop starts with the numbers `first_number` to
    /// `first_number + count - 1` and marks the position in front of each;
    /// `None` for a number the sequence does not have. The sequence is
    /// walked from its start with loops off until all are found or it ends;
    /// its own position stays, but every loop counter on the way is reset
    /// in the data.
    ///
    /// The original takes a marker whose time is 0 for one that is not set
    /// yet. A loop start in front of which no time has passed is therefore
    /// marked again by the next loop start with its number, and each time
    /// counts as one more found, so the walk can stop before the others are
    /// found. That is kept.
    ///
    /// No caller in the game (decomp `dd255b2`).
    #[doc(alias = "func_8002597C")]
    pub fn loop_start_markers(
        &mut self,
        first_number: u32,
        count: usize,
    ) -> Vec<Option<SequenceMarker>> {
        let mut position = Position::default();
        let mut walk = Reader::new(&mut self.data, &mut position);
        walk.rewind();
        let mut markers: Vec<Option<SequenceMarker>> = vec![None; count];
        let mut remaining = count as i32;
        loop {
            let marker = walk.marker();
            let event = walk.next_event(false);
            match event.kind {
                EventKind::LoopStart { number, .. } => {
                    let number = u32::from(number);
                    if number >= first_number && number < first_number.wrapping_add(count as u32) {
                        let slot = &mut markers[(number - first_number) as usize];
                        if slot.as_ref().is_none_or(|set| set.last_ticks == 0) {
                            *slot = Some(marker);
                            remaining -= 1;
                            if remaining <= 0 {
                                return markers;
                            }
                        }
                    }
                }
                EventKind::SequenceEnd => return markers,
                _ => {}
            }
        }
    }

    /// The next byte of a track's stream, with back-references expanded.
    #[doc(alias = "func_80025BF0")]
    pub fn read_track_byte(&mut self, track: usize) -> u8 {
        self.reader().read_track_byte(track)
    }

    /// A variable-length quantity from a track's stream: seven bits per
    /// byte, most significant first, the high bit set on every byte but the
    /// last. There is no limit on the length; bits beyond 32 are lost.
    #[doc(alias = "func_80025DE4")]
    pub fn read_variable_length(&mut self, track: usize) -> u32 {
        self.reader().read_variable_length(track)
    }

    /// The ticks until the next event, or `None` when no track is valid any
    /// more. The first call after an event reduces the deltas of the valid
    /// tracks by that event's delta; [`CompactSequence::next_event`] does the
    /// same if this was not called in between.
    ///
    /// The result is 0xFFFFFFFF if none of the valid tracks is one the
    /// header names.
    #[doc(alias = "func_8002ABE0")]
    pub fn next_delta(&mut self) -> Option<u32> {
        if self.position.location.valid_tracks == 0 {
            return None;
        }
        let (smallest, _) = self.reader().smallest_delta();
        self.position.deltas_pending = false;
        Some(smallest)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A sequence with the given division and tracks, each at an offset
    /// behind the header (an empty track gets offset 0).
    fn sequence(division: u32, tracks: &[&[u8]]) -> Vec<u8> {
        let mut data = Vec::new();
        data.extend_from_slice(&division.to_be_bytes());
        data.extend_from_slice(&(tracks.len() as u32).to_be_bytes());
        let mut offset = 8 + 4 * tracks.len() as u32;
        for track in tracks {
            let entry = if track.is_empty() { 0 } else { offset };
            data.extend_from_slice(&entry.to_be_bytes());
            offset += track.len() as u32;
        }
        for track in tracks {
            data.extend_from_slice(track);
        }
        // Room for the delta that is read behind the last event.
        data.push(0);
        data
    }

    fn midi(status: u8, channel: u8, byte1: u8, byte2: u8, duration: Option<u32>) -> EventKind {
        EventKind::Midi {
            status,
            channel,
            byte1,
            byte2,
            duration,
        }
    }

    #[test]
    fn events_come_in_time_order_with_running_status() {
        let data = sequence(
            480,
            &[
                &[
                    0x00, 0x93, 60, 100, 0x81, 0x00, // tick 0: note-on, 128 ticks long
                    0x10, 62, 90, 0x05, // tick 16: the same status again
                    0x00, 0xFF, 0x2F, // the end
                ],
                &[],
                // Tick 8: program change (one data byte); then the end.
                &[0x08, 0xC7, 5, 0x00, 0xFF, 0x2F],
            ],
        );
        let mut seq = CompactSequence::new(data);
        assert_eq!(seq.quarter_notes_per_tick(), 1.0 / 480.0);
        assert_eq!(seq.location().valid_tracks, 0b101);
        assert_eq!(seq.location().tracks[1].position, None);
        assert_eq!(seq.next_delta(), Some(0));

        let event = seq.next_event(true);
        assert_eq!(event.delta_ticks, 0);
        assert_eq!(event.kind, midi(0x90, 0, 60, 100, Some(128)));
        assert_eq!(seq.next_delta(), Some(8));
        let event = seq.next_event(true);
        assert_eq!(event.delta_ticks, 8);
        assert_eq!(event.kind, midi(0xC0, 2, 5, 0, None));
        // Without next_delta in between, next_event updates the deltas.
        let event = seq.next_event(true);
        assert_eq!((event.delta_ticks, event.kind), (0, EventKind::TrackEnd));
        let event = seq.next_event(true);
        assert_eq!(event.delta_ticks, 8);
        assert_eq!(event.kind, midi(0x90, 0, 62, 90, Some(5)));
        assert_eq!(seq.ticks(), 16);
        let event = seq.next_event(true);
        assert_eq!((event.delta_ticks, event.kind), (0, EventKind::SequenceEnd));
        assert_eq!(seq.next_delta(), None);
    }

    #[test]
    fn back_references_copy_earlier_bytes() {
        // The stream 1 2 3, a back-reference to those three, a literal 0xFE
        // and 9. The marker byte is at stream offset 3; the distance 3
        // counts back from it.
        let track = [1, 2, 3, 0xFE, 0x00, 0x03, 3, 0xFE, 0xFE, 9];
        let mut seq = CompactSequence::from_parts(
            sequence(1, &[&track]),
            SequenceMarker::default(),
            0.0,
            true,
        );
        seq.position.location.tracks[0].position = Some(12);
        let bytes: Vec<u8> = (0..8).map(|_| seq.read_track_byte(0)).collect();
        assert_eq!(bytes, [1, 2, 3, 1, 2, 3, 0xFE, 9]);
    }

    #[test]
    fn a_back_reference_of_length_zero_copies_256_bytes() {
        let mut track = vec![7, 0xFE, 0x00, 0x01, 0];
        track.resize(300, 0x55);
        let mut seq = CompactSequence::from_parts(
            sequence(1, &[&track]),
            SequenceMarker::default(),
            0.0,
            true,
        );
        seq.position.location.tracks[0].position = Some(13);
        assert_eq!(seq.read_track_byte(0), 7);
        assert_eq!(seq.location().tracks[0].copy_remaining, 255);
    }

    #[test]
    fn variable_lengths() {
        let track = [
            0x00, 0x7F, // one byte each
            0x81, 0x00, // two bytes
            0xFF, 0xFF, 0x7F, // three
            0x8F, 0xFF, 0xFF, 0xFF, 0x7F, // five
        ];
        let mut seq = CompactSequence::from_parts(
            sequence(1, &[&track]),
            SequenceMarker::default(),
            0.0,
            true,
        );
        seq.position.location.tracks[0].position = Some(12);
        assert_eq!(seq.read_variable_length(0), 0);
        assert_eq!(seq.read_variable_length(0), 0x7F);
        assert_eq!(seq.read_variable_length(0), 0x80);
        assert_eq!(seq.read_variable_length(0), 0x1F_FFFF);
        // Five bytes: the top bits fall off.
        assert_eq!(seq.read_variable_length(0), 0xFFFF_FFFF);
    }

    /// One track: a loop start, a note, a loop end that goes round twice,
    /// then the end.
    fn looped() -> Vec<u8> {
        sequence(
            96,
            &[&[
                0x00, 0xFF, 0x2E, 4, 0xFF, // loop 4 starts
                0x02, 0x90, 60, 100, 0x01, // a note at +2
                0x02, 0xFF, 0x2D, 2, 2, 0, 0, 0, 14, // loop end: back to the note's delta
                0x00, 0xFF, 0x2F,
            ]],
        )
    }

    #[test]
    fn a_loop_goes_round_and_reloads_its_counter() {
        let mut seq = CompactSequence::new(looped());
        let mut kinds = Vec::new();
        loop {
            let event = seq.next_event(true);
            kinds.push(event.kind.type_code().unwrap());
            if event.kind == EventKind::SequenceEnd {
                break;
            }
        }
        assert_eq!(kinds, [0x13, 1, 0x14, 1, 0x14, 1, 0x14, 4]);
        assert_eq!(seq.ticks(), 12);
        // The counter is loaded again for the next time.
        assert_eq!(seq.data()[12 + 14], 2);
    }

    #[test]
    fn loops_off_goes_straight_through() {
        let mut seq = CompactSequence::new(looped());
        let kinds: Vec<i16> = (0..4)
            .map(|_| seq.next_event(false).kind.type_code().unwrap())
            .collect();
        assert_eq!(kinds, [0x13, 1, 0x14, 4]);
    }

    #[test]
    fn markers_restore_a_position() {
        let mut seq = CompactSequence::new(looped());
        seq.next_event(true);
        let marker = seq.marker();
        let first = seq.next_event(true);
        seq.next_event(true);
        seq.restore_marker(&marker);
        assert_eq!(seq.next_event(true), first);
    }

    #[test]
    fn marker_before_tick_stops_in_front_of_the_event() {
        let mut seq = CompactSequence::new(looped());
        let start = seq.clone();
        // The note is at tick 2: the marker is in front of it.
        let marker = seq.marker_before_tick(1);
        assert_eq!(marker.last_ticks, 0);
        seq.restore_marker(&marker);
        assert_eq!(seq.next_event(true).kind, midi(0x90, 0, 60, 100, Some(1)));
        // Beyond the end: in front of the event that ends the sequence.
        let mut seq = start;
        let marker = seq.marker_before_tick(u32::MAX);
        seq.restore_marker(&marker);
        assert_eq!(seq.next_event(true).kind, EventKind::SequenceEnd);
    }

    #[test]
    fn loop_start_markers_find_the_numbers_asked_for() {
        let mut seq = CompactSequence::new(sequence(
            96,
            &[&[
                0x05, 0xFF, 0x2E, 4, 0xFF, // tick 5: loop 4 starts
                0x03, 0x90, 60, 100, 0x01, // tick 8: a note
                0x02, 0xFF, 0x2E, 6, 0xFF, // tick 10: loop 6 starts
                0x00, 0xFF, 0x2F,
            ]],
        ));
        let markers = seq.loop_start_markers(5, 2);
        assert_eq!(markers[0], None);
        // In front of loop 6 the last event was the note at tick 8.
        assert_eq!(markers[1].as_ref().unwrap().last_ticks, 8);
        assert_eq!(seq.loop_start_markers(0, 0), Vec::new());
    }

    #[test]
    fn the_division_is_converted_as_ido_does() {
        assert_eq!(u32_to_f32(480), 480.0);
        assert_eq!(u32_to_f32(0x8000_0000), 2_147_483_648.0);
        // 2^31 + 129: the signed value rounds to -(2^31 - 128), and the sum
        // 2^31 + 128 is a tie that rounds down. One rounding would give
        // 2^31 + 256.
        assert_eq!(u32_to_f32(0x8000_0081), 2_147_483_648.0);
        assert_eq!(0x8000_0081u32 as f32, 2_147_483_904.0);
        let seq = CompactSequence::new(sequence(0, &[]));
        assert_eq!(seq.quarter_notes_per_tick(), f32::INFINITY);
    }

    #[test]
    fn the_delta_behind_the_end_may_lie_past_the_data() {
        let mut data = sequence(96, &[&[0x00, 0xFF, 0x2F]]);
        data.pop();
        let end = data.len() as u32;
        let mut seq = CompactSequence::new(data);
        assert_eq!(seq.next_event(true).kind, EventKind::SequenceEnd);
        assert_eq!(seq.location().tracks[0].delta_ticks, 0);
        assert_eq!(seq.location().tracks[0].position, Some(end + 1));
    }

    #[test]
    fn markers_leave_out_the_tracks_the_header_does_not_name() {
        let mut location = SequenceMarker::default();
        location.tracks[1].delta_ticks = 7;
        location.tracks[2].delta_ticks = 9;
        let seq = CompactSequence::from_parts(sequence(96, &[&[], &[]]), location, 0.0, true);
        let marker = seq.marker();
        assert_eq!(marker.tracks[1].delta_ticks, 7);
        assert_eq!(marker.tracks[2], TrackCursor::default());
    }

    #[test]
    #[should_panic(expected = "compact sequence: no track has a next event")]
    fn next_event_without_a_track_stops() {
        CompactSequence::new(sequence(96, &[])).next_event(true);
    }

    #[test]
    #[should_panic(expected = "compact sequence: read at offset")]
    fn a_read_outside_the_data_stops() {
        let mut seq = CompactSequence::new(sequence(96, &[&[0x00, 0x90, 1]]));
        seq.next_event(true);
    }
}
