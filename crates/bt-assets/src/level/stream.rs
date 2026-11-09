//! The level set-up stream: a tagged byte stream over a map's set-up data,
//! read by the world and the cube, light and camera-database parsers.
//!
//! # What is ported
//!
//! All 26 functions of `overlays/gs/maker.c` (decomp `dd255b2`, overlay
//! `gsmaker`, `gsmaker_entrypoint_0` to `gsmaker_entrypoint_25`). The original
//! is one object of 0x24 bytes with a mode word: 2 reads an asset through the
//! cache, 3 reads a block of memory the caller gives, 4 writes into a buffer
//! that doubles when it is full (mode 1 is tested once, by the tag match, and
//! made by nothing). Every operation (copy a byte, a halfword, a word or an array;
//! match a tag; expect a tag and then copy a value) reads in modes 2 and 3
//! and writes in mode 4, so the same calls serve a reader and a writer. Here
//! the three modes are two types:
//!
//! - [`Reader`] is modes 2 and 3 (an asset the cache holds, or a block of
//!   bytes);
//! - [`Writer`] is mode 4.
//!
//! | Original | Reader | Writer |
//! |---|---|---|
//! | `gsmaker_entrypoint_0` (free the stream) | [`Reader::close`] | [`Writer::discard`] |
//! | `gsmaker_entrypoint_1`, `_3` (open an asset) | [`Reader::open_asset`] | |
//! | `gsmaker_entrypoint_2` (open a map's set-up) | [`Reader::open_map_setup`] | |
//! | `gsmaker_entrypoint_4` (open a block) | [`Reader::from_memory`] | |
//! | `gsmaker_entrypoint_5` (open a write stream) | | [`Writer::new`] |
//! | `gsmaker_entrypoint_6` (take the data out) | | [`Writer::finish`] |
//! | `_7` (a byte) | [`Reader::read_u8`] | [`Writer::write_u8`] |
//! | `_8`, `_13` (bytes) | [`Reader::read_bytes`] | [`Writer::write_bytes`] |
//! | `_14` (a halfword) | [`Reader::read_u16`] | [`Writer::write_u16`] |
//! | `_15` (halfwords) | [`Reader::read_u16s`] | [`Writer::write_u16s`] |
//! | `_9`, `_11` (a word) | [`Reader::read_u32`] | [`Writer::write_u32`] |
//! | `_10`, `_12` (words) | [`Reader::read_u32s`] | [`Writer::write_u32s`] |
//! | `_16` (match a tag) | [`Reader::next_tag_is`] | [`Writer::write_tag`] |
//! | `_17` (tag, byte) | [`Reader::expect_u8`] | [`Writer::write_tagged_u8`] |
//! | `_18`, `_23` (tag, bytes) | [`Reader::expect_bytes`] | [`Writer::write_tagged_bytes`] |
//! | `_24` (tag, halfword) | [`Reader::expect_u16`] | [`Writer::write_tagged_u16`] |
//! | `_25` (tag, halfwords) | [`Reader::expect_u16s`] | [`Writer::write_tagged_u16s`] |
//! | `_19`, `_21` (tag, word) | [`Reader::expect_u32`] | [`Writer::write_tagged_u32`] |
//! | `_20`, `_22` (tag, words) | [`Reader::expect_u32s`] | [`Writer::write_tagged_u32s`] |
//!
//! `_9` and `_11`, `_10` and `_12`, `_8` and `_13` (in modes 2 and 3) are
//! copies of each other and are merged (porting guide §6.7); each original
//! stays in the specification and is compared with the one function.
//!
//! # The format
//!
//! The set-up data of a map is the asset `map + 0x955` ([`SETUP_ASSET_BASE`]).
//! It is a sequence of records, each a tag byte followed by what the tag
//! says: bytes, big-endian halfwords or words, or arrays of them. The tags
//! mean something to the parsers that call the stream (the world loop knows
//! 0 to 7, the cube parser 0 to 0xB, the light parser 0 to 9, the camera
//! database 0 to 0x14), not to the stream, which only compares them. A
//! stream copies bytes: the original's copies are `memcpy`s of 1, 2 or 4
//! bytes into the caller's variable, so on the console they put the
//! big-endian value in memory. The typed reads here return the number the
//! bytes spell (the caller converts a float with `f32::from_bits`).
//!
//! # Equivalence decisions
//!
//! - **E.** The original hands out a pointer into the asset and moves it on;
//!   a [`Reader`] holds the asset ([`AssetData`]) and an index (R-4.8). A
//!   stream over memory owns a copy of the block (the original reads the
//!   caller's block as it is at each read; nothing writes to it while a
//!   stream reads it; no caller in the game opens a stream over memory).
//! - **E.** The stream object, its 0x24-byte heap block, is not kept: the
//!   allocator is replaced (D-20). The oracle still sees the block through
//!   the adapter, which builds its contents from the Rust state.
//! - **E.** The buffer of a write stream is a `Vec`; its growth is the
//!   `Vec`'s. [`Writer::capacity`] keeps the size of the original's block
//!   (0x20 bytes at the start, doubled while the data does not fit), which
//!   the adapter reports to the oracle as the reallocations the original
//!   makes; nothing in the game can see them.
//! - **E.** A length or count is a `usize` (a slice). The original takes a
//!   signed 32-bit number: a zero or negative count of an array does
//!   nothing, which is an empty slice here, and a negative size of
//!   `gsmaker_entrypoint_13` and `_23` copies nothing but moves the cursor
//!   back. No caller passes a negative size (the sizes are constants or a
//!   count read from the file times a constant, (G, latent) for a corrupt
//!   file).
//! - **E.** A tag is a `u8`. The original takes an `s32` and compares it
//!   with the byte it read; every caller passes a constant from 0 to 0x14.
//! - **E.** The writer functions return nothing. The original returns 1 for
//!   every tagged write (it does not test whether the write worked).
//! - **E.** Mode 1 and any other mode are not represented: nothing creates
//!   them. A stream in mode 1 would do nothing on a read and answer 1 to a
//!   tag, like a write stream that does not write.
//! - **E.** Out-of-memory (`heap_alloc` giving NULL, `gsmaker_entrypoint_1`
//!   frees the stream and answers NULL) does not exist here; the NULL answer
//!   for an asset the cache cannot give does.
//! - **Reads past the end** of the data are undefined in the original (it
//!   reads whatever follows the block); here they panic with a message that
//!   starts with "undefined in the port". Whether the parsers that read the
//!   set-up assets ever read past their end is for the wave that ports them;
//!   `tests/level_stream_rom.rs` opens the set-up asset of every map and
//!   reads its first tag.
//!
//! # Findings
//!
//! See `reports/porting/bt_assets/level/stream.md`.

use bt_core::time::FrameCounter;
use bt_rom::read::RomSource;

use crate::cache::{AnimatedTextures, AssetCache, AssetData, EncryptedAssetLoader, Eviction};

/// The first asset id of the map set-up data: the set-up of map `m` is the
/// asset `m + 0x955` (`gsmaker_entrypoint_2`).
pub const SETUP_ASSET_BASE: i32 = 0x955;

/// The size of the buffer a write stream starts with (`gsmaker_entrypoint_5`).
pub const WRITER_INITIAL_CAPACITY: usize = 0x20;

/// A stream that reads: an asset the cache holds (mode 2) or a block of
/// memory (mode 3).
#[derive(Clone, Debug)]
pub struct Reader {
    data: AssetData,
    position: usize,
    /// The tag that was read by a failed match and waits for the next one
    /// (the original keeps -1 for none).
    peeked: Option<u8>,
    /// The asset id, for a stream the cache holds an asset for.
    asset_id: Option<i16>,
}

impl Reader {
    /// Opens a stream over asset `id` (`gsmaker_entrypoint_1`, and
    /// `gsmaker_entrypoint_3`, which adds its two arguments first): the cache
    /// gives the asset, and the stream takes a hold and a pin on its entry
    /// until [`Reader::close`]. `None` when the cache gives nothing.
    /// `gsmaker_entrypoint_3` has no caller in the game (decomp `dd255b2`).
    ///
    /// The id is kept as a halfword, as the original does. The hold and the
    /// pin are taken on the entry asked for last, also when the cache gave
    /// nothing (the original does not test before it counts).
    ///
    /// # Panics
    ///
    /// When the cache has no entry asked for last to count on (the
    /// original then changes the memory before the array, see
    /// [`crate::cache::AgedCache::adjust_holds_of_last`]).
    #[doc(alias = "gsmaker_entrypoint_1")]
    #[doc(alias = "gsmaker_entrypoint_3")]
    pub fn open_asset<R: RomSource>(
        cache: &mut AssetCache,
        rom: &R,
        frames: &FrameCounter,
        encrypted: &mut impl EncryptedAssetLoader,
        textures: &mut impl AnimatedTextures,
        id: i32,
    ) -> Option<Reader> {
        let asset_id = id as i16;
        let data = cache.get(rom, frames, encrypted, textures, i32::from(asset_id));
        cache.aged.adjust_holds_of_last(true);
        cache.aged.adjust_pins_of_last(true);
        data.map(|data| Reader::over_asset(asset_id, data))
    }

    /// A stream over asset `id`, which the caller has from the cache and has
    /// already taken a hold and a pin on (what [`Reader::open_asset`] does
    /// after the cache gave the asset).
    pub fn over_asset(id: i16, data: AssetData) -> Reader {
        Reader {
            data,
            position: 0,
            peeked: None,
            asset_id: Some(id),
        }
    }

    /// Opens the set-up stream of map `map` (`gsmaker_entrypoint_2`): asset
    /// `map + 0x955`, see [`Reader::open_asset`].
    #[doc(alias = "gsmaker_entrypoint_2")]
    pub fn open_map_setup<R: RomSource>(
        cache: &mut AssetCache,
        rom: &R,
        frames: &FrameCounter,
        encrypted: &mut impl EncryptedAssetLoader,
        textures: &mut impl AnimatedTextures,
        map: i32,
    ) -> Option<Reader> {
        Reader::open_asset(
            cache,
            rom,
            frames,
            encrypted,
            textures,
            map.wrapping_add(SETUP_ASSET_BASE),
        )
    }

    /// Opens a stream over a block of memory (`gsmaker_entrypoint_4`). No
    /// caller in the game (decomp `dd255b2`).
    #[doc(alias = "gsmaker_entrypoint_4")]
    pub fn from_memory(bytes: Vec<u8>) -> Reader {
        Reader {
            data: AssetData::from_vec(bytes),
            position: 0,
            peeked: None,
            asset_id: None,
        }
    }

    /// Ends the stream (`gsmaker_entrypoint_0`, modes 2 and 3). A stream over
    /// an asset gives up its pin and its hold and asks the cache to free the
    /// entry (which does nothing while others hold it); what that did is
    /// returned. A stream over memory releases nothing.
    #[doc(alias = "gsmaker_entrypoint_0")]
    pub fn close(
        self,
        cache: &mut AssetCache,
        frames: &FrameCounter,
        textures: &mut impl AnimatedTextures,
    ) -> Option<Eviction> {
        let id = i32::from(self.asset_id?);
        cache.aged.adjust_pins_of(id, false);
        cache.aged.adjust_holds_of(id, false);
        Some(cache.free_entry(id, frames, textures))
    }

    /// Where the next read starts, in bytes from the start of the data.
    pub fn position(&self) -> usize {
        self.position
    }

    /// Moves the read position (the original keeps it as a pointer).
    pub fn seek(&mut self, position: usize) {
        self.position = position;
    }

    /// The tag that a failed match left waiting, if any.
    pub fn peeked(&self) -> Option<u8> {
        self.peeked
    }

    /// Sets the waiting tag.
    pub fn set_peeked(&mut self, peeked: Option<u8>) {
        self.peeked = peeked;
    }

    /// The asset id of a stream over an asset.
    pub fn asset_id(&self) -> Option<i16> {
        self.asset_id
    }

    /// The data the stream reads.
    pub fn data(&self) -> &AssetData {
        &self.data
    }

    /// Whether the read position is at the end of the data.
    pub fn is_at_end(&self) -> bool {
        self.position >= self.data.len()
    }

    /// Copies the next `out.len()` bytes and moves on (`gsmaker_entrypoint_13`,
    /// and `gsmaker_entrypoint_8`, which does it byte by byte).
    ///
    /// # Panics
    ///
    /// When the data ends first (undefined in the original).
    #[doc(alias = "gsmaker_entrypoint_8")]
    #[doc(alias = "gsmaker_entrypoint_13")]
    pub fn read_bytes(&mut self, out: &mut [u8]) {
        let data = self.data.bytes();
        let end = self
            .position
            .checked_add(out.len())
            .filter(|end| *end <= data.len())
            .unwrap_or_else(|| {
                panic!(
                    "undefined in the port: a read of {} bytes at {} goes past the end of the \
                     {} bytes of data",
                    out.len(),
                    self.position,
                    data.len()
                )
            });
        out.copy_from_slice(&data[self.position..end]);
        self.position = end;
    }

    /// Reads one byte (`gsmaker_entrypoint_7`).
    #[doc(alias = "gsmaker_entrypoint_7")]
    pub fn read_u8(&mut self) -> u8 {
        let mut bytes = [0; 1];
        self.read_bytes(&mut bytes);
        bytes[0]
    }

    /// Reads a big-endian halfword (`gsmaker_entrypoint_14`).
    #[doc(alias = "gsmaker_entrypoint_14")]
    pub fn read_u16(&mut self) -> u16 {
        let mut bytes = [0; 2];
        self.read_bytes(&mut bytes);
        u16::from_be_bytes(bytes)
    }

    /// Reads halfwords until `out` is full (`gsmaker_entrypoint_15`).
    #[doc(alias = "gsmaker_entrypoint_15")]
    pub fn read_u16s(&mut self, out: &mut [u16]) {
        for value in out {
            *value = self.read_u16();
        }
    }

    /// Reads a big-endian word (`gsmaker_entrypoint_9`, and
    /// `gsmaker_entrypoint_11`, its copy).
    #[doc(alias = "gsmaker_entrypoint_9")]
    #[doc(alias = "gsmaker_entrypoint_11")]
    pub fn read_u32(&mut self) -> u32 {
        let mut bytes = [0; 4];
        self.read_bytes(&mut bytes);
        u32::from_be_bytes(bytes)
    }

    /// Reads words until `out` is full (`gsmaker_entrypoint_10`, and
    /// `gsmaker_entrypoint_12`, its copy).
    #[doc(alias = "gsmaker_entrypoint_10")]
    #[doc(alias = "gsmaker_entrypoint_12")]
    pub fn read_u32s(&mut self, out: &mut [u32]) {
        for value in out {
            *value = self.read_u32();
        }
    }

    /// Whether the next tag is `tag` (`gsmaker_entrypoint_16`). The stream
    /// reads one tag ahead: a tag that does not match is kept and offered to
    /// the next call, which is how a parser tries one tag after another.
    #[doc(alias = "gsmaker_entrypoint_16")]
    pub fn next_tag_is(&mut self, tag: u8) -> bool {
        match self.peeked {
            None => {
                let read = self.read_u8();
                if read == tag {
                    true
                } else {
                    self.peeked = Some(read);
                    false
                }
            }
            Some(peeked) => {
                if peeked == tag {
                    self.peeked = None;
                    true
                } else {
                    false
                }
            }
        }
    }

    /// Expects `tag` and then reads a byte (`gsmaker_entrypoint_17`).
    #[doc(alias = "gsmaker_entrypoint_17")]
    pub fn expect_u8(&mut self, tag: u8) -> Option<u8> {
        self.next_tag_is(tag).then(|| self.read_u8())
    }

    /// Expects `tag` and then reads bytes until `out` is full
    /// (`gsmaker_entrypoint_18`, and `gsmaker_entrypoint_23`, which copies in
    /// one go and has no caller in the game, decomp `dd255b2`). Whether the
    /// tag matched.
    #[doc(alias = "gsmaker_entrypoint_18")]
    #[doc(alias = "gsmaker_entrypoint_23")]
    pub fn expect_bytes(&mut self, tag: u8, out: &mut [u8]) -> bool {
        let matched = self.next_tag_is(tag);
        if matched {
            self.read_bytes(out);
        }
        matched
    }

    /// Expects `tag` and then reads a halfword (`gsmaker_entrypoint_24`).
    #[doc(alias = "gsmaker_entrypoint_24")]
    pub fn expect_u16(&mut self, tag: u8) -> Option<u16> {
        self.next_tag_is(tag).then(|| self.read_u16())
    }

    /// Expects `tag` and then reads halfwords until `out` is full
    /// (`gsmaker_entrypoint_25`). Whether the tag matched. No caller in the
    /// game (decomp `dd255b2`).
    #[doc(alias = "gsmaker_entrypoint_25")]
    pub fn expect_u16s(&mut self, tag: u8, out: &mut [u16]) -> bool {
        let matched = self.next_tag_is(tag);
        if matched {
            self.read_u16s(out);
        }
        matched
    }

    /// Expects `tag` and then reads a word (`gsmaker_entrypoint_19`, and
    /// `gsmaker_entrypoint_21`, its copy).
    #[doc(alias = "gsmaker_entrypoint_19")]
    #[doc(alias = "gsmaker_entrypoint_21")]
    pub fn expect_u32(&mut self, tag: u8) -> Option<u32> {
        self.next_tag_is(tag).then(|| self.read_u32())
    }

    /// Expects `tag` and then reads words until `out` is full
    /// (`gsmaker_entrypoint_20`, and `gsmaker_entrypoint_22`, its copy).
    /// Whether the tag matched.
    #[doc(alias = "gsmaker_entrypoint_20")]
    #[doc(alias = "gsmaker_entrypoint_22")]
    pub fn expect_u32s(&mut self, tag: u8, out: &mut [u32]) -> bool {
        let matched = self.next_tag_is(tag);
        if matched {
            self.read_u32s(out);
        }
        matched
    }
}

/// A stream that writes (mode 4): bytes are appended to a buffer that starts
/// at [`WRITER_INITIAL_CAPACITY`] bytes and doubles while the data does not
/// fit.
///
/// No caller writes in the game (decomp `dd255b2`): every parser in the game
/// reads. The write functions are ported like the others.
#[derive(Clone, Debug)]
pub struct Writer {
    data: Vec<u8>,
    /// The size of the original's buffer.
    capacity: usize,
}

impl Default for Writer {
    fn default() -> Writer {
        Writer::new()
    }
}

impl Writer {
    /// Opens a write stream (`gsmaker_entrypoint_5`). No caller in the game
    /// (decomp `dd255b2`).
    #[doc(alias = "gsmaker_entrypoint_5")]
    pub fn new() -> Writer {
        Writer {
            data: Vec::new(),
            capacity: WRITER_INITIAL_CAPACITY,
        }
    }

    /// A write stream that already holds `data` in a buffer of `capacity`
    /// bytes (for a test that starts from a state of the original).
    ///
    /// # Panics
    ///
    /// If the data does not fit the capacity, or the capacity is zero (the
    /// original then never ends its doubling).
    pub fn from_parts(data: Vec<u8>, capacity: usize) -> Writer {
        assert!(
            capacity > 0 && data.len() <= capacity,
            "undefined in the port: a write stream of {} bytes in {capacity}",
            data.len()
        );
        Writer { data, capacity }
    }

    /// The bytes written so far.
    pub fn data(&self) -> &[u8] {
        &self.data
    }

    /// The number of bytes written so far.
    pub fn len(&self) -> usize {
        self.data.len()
    }

    /// Whether nothing was written.
    pub fn is_empty(&self) -> bool {
        self.data.is_empty()
    }

    /// The size the original's buffer has now: 0x20 at the start, and each
    /// time the data would not fit, doubled until it does.
    pub fn capacity(&self) -> usize {
        self.capacity
    }

    /// Appends bytes (`gsmaker_entrypoint_13`, and `gsmaker_entrypoint_8`,
    /// which does it byte by byte).
    #[doc(alias = "gsmaker_entrypoint_8")]
    #[doc(alias = "gsmaker_entrypoint_13")]
    pub fn write_bytes(&mut self, bytes: &[u8]) {
        let needed = self.data.len() + bytes.len();
        if self.capacity < needed {
            let mut capacity = self.capacity * 2;
            while capacity < needed {
                capacity *= 2;
            }
            self.capacity = capacity;
        }
        self.data.extend_from_slice(bytes);
    }

    /// Appends a byte (`gsmaker_entrypoint_7`).
    #[doc(alias = "gsmaker_entrypoint_7")]
    pub fn write_u8(&mut self, value: u8) {
        self.write_bytes(&[value]);
    }

    /// Appends a big-endian halfword (`gsmaker_entrypoint_14`).
    #[doc(alias = "gsmaker_entrypoint_14")]
    pub fn write_u16(&mut self, value: u16) {
        self.write_bytes(&value.to_be_bytes());
    }

    /// Appends halfwords (`gsmaker_entrypoint_15`).
    #[doc(alias = "gsmaker_entrypoint_15")]
    pub fn write_u16s(&mut self, values: &[u16]) {
        for value in values {
            self.write_u16(*value);
        }
    }

    /// Appends a big-endian word (`gsmaker_entrypoint_9`, and
    /// `gsmaker_entrypoint_11`, its copy).
    #[doc(alias = "gsmaker_entrypoint_9")]
    #[doc(alias = "gsmaker_entrypoint_11")]
    pub fn write_u32(&mut self, value: u32) {
        self.write_bytes(&value.to_be_bytes());
    }

    /// Appends words (`gsmaker_entrypoint_10`, and `gsmaker_entrypoint_12`,
    /// its copy).
    #[doc(alias = "gsmaker_entrypoint_10")]
    #[doc(alias = "gsmaker_entrypoint_12")]
    pub fn write_u32s(&mut self, values: &[u32]) {
        for value in values {
            self.write_u32(*value);
        }
    }

    /// Appends a tag (`gsmaker_entrypoint_16` on a write stream, which
    /// writes the tag and answers 1).
    #[doc(alias = "gsmaker_entrypoint_16")]
    pub fn write_tag(&mut self, tag: u8) {
        self.write_u8(tag);
    }

    /// Appends a tag and a byte (`gsmaker_entrypoint_17`).
    #[doc(alias = "gsmaker_entrypoint_17")]
    pub fn write_tagged_u8(&mut self, tag: u8, value: u8) {
        self.write_tag(tag);
        self.write_u8(value);
    }

    /// Appends a tag and bytes (`gsmaker_entrypoint_18`, and
    /// `gsmaker_entrypoint_23`).
    #[doc(alias = "gsmaker_entrypoint_18")]
    #[doc(alias = "gsmaker_entrypoint_23")]
    pub fn write_tagged_bytes(&mut self, tag: u8, bytes: &[u8]) {
        self.write_tag(tag);
        self.write_bytes(bytes);
    }

    /// Appends a tag and a halfword (`gsmaker_entrypoint_24`).
    #[doc(alias = "gsmaker_entrypoint_24")]
    pub fn write_tagged_u16(&mut self, tag: u8, value: u16) {
        self.write_tag(tag);
        self.write_u16(value);
    }

    /// Appends a tag and halfwords (`gsmaker_entrypoint_25`).
    #[doc(alias = "gsmaker_entrypoint_25")]
    pub fn write_tagged_u16s(&mut self, tag: u8, values: &[u16]) {
        self.write_tag(tag);
        self.write_u16s(values);
    }

    /// Appends a tag and a word (`gsmaker_entrypoint_19`, and
    /// `gsmaker_entrypoint_21`, its copy).
    #[doc(alias = "gsmaker_entrypoint_19")]
    #[doc(alias = "gsmaker_entrypoint_21")]
    pub fn write_tagged_u32(&mut self, tag: u8, value: u32) {
        self.write_tag(tag);
        self.write_u32(value);
    }

    /// Appends a tag and words (`gsmaker_entrypoint_20`, and
    /// `gsmaker_entrypoint_22`, its copy).
    #[doc(alias = "gsmaker_entrypoint_20")]
    #[doc(alias = "gsmaker_entrypoint_22")]
    pub fn write_tagged_u32s(&mut self, tag: u8, values: &[u32]) {
        self.write_tag(tag);
        self.write_u32s(values);
    }

    /// Takes the written bytes out and ends the stream
    /// (`gsmaker_entrypoint_6`). The original shrinks the buffer to the size
    /// of the data and hands it out with the size. No caller in the game
    /// (decomp `dd255b2`).
    #[doc(alias = "gsmaker_entrypoint_6")]
    pub fn finish(self) -> Vec<u8> {
        self.data
    }

    /// Ends the stream without taking the data (`gsmaker_entrypoint_0` on a
    /// write stream). The original frees the stream object and leaves its
    /// buffer allocated; here the buffer goes with the writer.
    #[doc(alias = "gsmaker_entrypoint_0")]
    pub fn discard(self) {}
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_are_big_endian_and_move_on() {
        let mut reader = Reader::from_memory(vec![1, 2, 3, 4, 5, 6, 7, 8]);
        assert_eq!(reader.read_u8(), 1);
        assert_eq!(reader.read_u16(), 0x0203);
        assert_eq!(reader.read_u32(), 0x0405_0607);
        assert_eq!(reader.position(), 7);
        assert!(!reader.is_at_end());
        assert_eq!(reader.read_u8(), 8);
        assert!(reader.is_at_end());
    }

    #[test]
    fn a_failed_tag_match_is_offered_to_the_next_call() {
        let mut reader = Reader::from_memory(vec![5, 9, 7]);
        assert!(!reader.next_tag_is(1));
        assert_eq!(reader.peeked(), Some(5));
        assert!(!reader.next_tag_is(2));
        assert_eq!(reader.position(), 1);
        assert!(reader.next_tag_is(5));
        assert_eq!(reader.peeked(), None);
        assert_eq!(reader.expect_u8(9), Some(7));
    }

    #[test]
    fn a_matching_tag_reads_the_value_and_a_missing_one_reads_nothing() {
        let mut reader = Reader::from_memory(vec![3, 0, 1, 0, 2]);
        let mut out = [0u16; 2];
        assert!(!reader.expect_u16s(4, &mut out));
        assert_eq!(out, [0, 0]);
        assert!(reader.expect_u16s(3, &mut out));
        assert_eq!(out, [1, 2]);
    }

    #[test]
    fn a_read_up_to_the_end_works_and_an_empty_read_at_the_end_too() {
        let mut reader = Reader::from_memory(vec![1, 2, 3, 4]);
        let mut out = [0u8; 4];
        reader.read_bytes(&mut out);
        assert_eq!(out, [1, 2, 3, 4]);
        assert!(reader.is_at_end());
        reader.read_bytes(&mut []);
        assert_eq!(reader.position(), 4);
    }

    #[test]
    #[should_panic(expected = "undefined in the port")]
    fn a_read_past_the_end_panics() {
        let mut reader = Reader::from_memory(vec![1, 2, 3]);
        reader.read_u32();
    }

    #[test]
    fn the_writer_doubles_until_the_data_fits() {
        let mut writer = Writer::new();
        assert_eq!(writer.capacity(), 0x20);
        writer.write_bytes(&[0; 0x20]);
        assert_eq!(writer.capacity(), 0x20);
        writer.write_u8(1);
        assert_eq!(writer.capacity(), 0x40);
        writer.write_bytes(&[0; 0x100]);
        assert_eq!(writer.capacity(), 0x200);
        assert_eq!(writer.len(), 0x121);
    }

    #[test]
    fn what_the_writer_writes_the_reader_reads() {
        let mut writer = Writer::new();
        writer.write_tagged_u32s(7, &[1, 0xDEAD_BEEF]);
        writer.write_tagged_u16(8, 0x1234);
        writer.write_tag(0);
        let bytes = writer.finish();
        let mut reader = Reader::from_memory(bytes);
        let mut words = [0u32; 2];
        assert!(reader.expect_u32s(7, &mut words));
        assert_eq!(words, [1, 0xDEAD_BEEF]);
        assert_eq!(reader.expect_u16(8), Some(0x1234));
        assert!(reader.next_tag_is(0));
        assert!(reader.is_at_end());
    }
}
