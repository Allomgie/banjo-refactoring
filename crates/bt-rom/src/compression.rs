//! Rare's compression: rarezip, a DEFLATE (RFC 1951) stream behind a two-byte
//! header, and the decoder that unpacks it.
//!
//! Ported from the three inflates of the game: the one of core1
//! (`core1/1E33CF0.c` and the hand-written unit `core1/1E33E20`) and its
//! exact copy in the boot segment (`boot/1140.c` and the hand-written unit at
//! `0x12A0`); the decoder of core2's streaming loader (`core2/1EBE020.c`, the
//! seven functions after the stream slots); and core2's hand-written loader
//! (`core2/1EF0820`, with the table builder and the storage set-up of
//! `core2/1EF01E0.c`).
//!
//! # How the original works
//!
//! A compressed asset or code segment is a two-byte header, the inflated size
//! divided by 16 ([`inflated_size`]), followed by a raw DEFLATE stream. The
//! hand-written core (`func_8001C324`) inflates the stream from a source
//! buffer into a destination buffer, with gzip's decoder: a block header,
//! then a stored, a fixed-Huffman or a dynamic-Huffman block, until the last
//! block. Its tables are built by gzip's `huft_build` into a work buffer. Over
//! every byte it writes, it keeps two checksums ([`Checksums`]). It ends by
//! giving back the unused whole bytes of its bit buffer, which leaves the
//! source pointer at the end of the stream.
//!
//! core2 has two more decoders of the same format, written apart from the
//! first. The streaming loader of the asset cache inflates an asset a little
//! at a time, one step per frame: it reads the ROM itself, 0x1800 bytes at a
//! time, and a step of a dynamic block ends after a budget of codes. The
//! hand-written loader of core2 inflates an asset at once from the ROM,
//! reading it into the two halves of a buffer in turn. Neither checks the
//! stream, and neither keeps checksums.
//!
//! The C front-end around the core1 inflate keeps the results in globals: the size of the
//! last output (`func_8001C2D8`), the two checksums (`func_8001C26C`,
//! `func_8001C28C`) and the end of the stream (`func_8001D30C`). Its callers
//! are the loader of code segments and overlays, which compare the checksums
//! with expected values, and the asset loader.
//!
//! # Shape of the port
//!
//! * [`inflate`] is `func_8001C324` and its front-end: it returns what the
//!   globals held, as an [`Inflated`] or an [`InflateFailure`].
//! * [`Inflated::aligned_len`] is the advance of the destination cursor of
//!   `func_8001C1E0` (the output size rounded up to 16);
//!   [`Inflated::input_len`] the advance of its source cursor.
//! * [`inflated_size`] reads the header.
//! * [`Stream`] is the streaming decoder: one method per function the cache
//!   calls (`func_800E4D28`, `func_800E5EC0`, `func_800E4E54`,
//!   `func_800E659C`, `func_800E6728`); the cache itself (the four stream
//!   slots, their buffers and states) is not part of this module.
//! * [`load`] is core2's hand-written loader (`func_80117248`), with its
//!   reads through [`AsyncRomReads`].
//! * All three run on one decoder, which keeps the original's table
//!   builder; they differ in where the bytes come from and in the checks.
//! * The six DEFLATE tables of the original are items derived from RFC 1951
//!   (R-1.10b, `docs/ROM_CONTENT_EXCEPTIONS.md`): [`CODE_LENGTH_ORDER`],
//!   [`LENGTH_BASE`], [`LENGTH_EXTRA_BITS`], [`DISTANCE_BASE`],
//!   [`DISTANCE_EXTRA_BITS`] and [`low_bits`].
//!
//! # Equivalence decisions
//!
//! * **The globals become return values.** The size, the checksums and the
//!   end of the stream are fields of the result. After a failure the
//!   original keeps the checksums of the bytes written so far, sets the size
//!   to 0 and leaves the end pointer of the previous call; the port returns
//!   the checksums and the written bytes in [`InflateFailure`].
//! * **The destination limit is a parameter.** The original computes it from
//!   the addresses: `0x7000_0000`, lowered to the distance from the
//!   destination to the source, or to the work buffer, whichever lies above
//!   the destination and is nearer. The port has no addresses; the caller
//!   passes the same number ([`NO_LIMIT`] where nothing lies above). As in
//!   the original, a stored block or a match must end below the limit, a
//!   literal is written without a check.
//! * **The fixed tables.** The original builds the tables of fixed-Huffman
//!   blocks once at boot (`func_8001D1E0`, through `func_8001C1C0`) and
//!   fails on every such block without them. The port builds them itself
//!   in every call; `func_8001C1C0` has no counterpart.
//! * **core2 keeps core1's checks.** The two decoders of core2 check
//!   nothing: a corrupt stream writes past its buffer or reads stale table
//!   entries. The port fails there as [`inflate`] does (DEVIATIONS.md). No
//!   asset of the ROM reaches a check.
//! * **The output of core2 is bounded by its buffer.** The streaming loader
//!   writes into a heap block of [`inflated_size`] bytes, the loader into the
//!   buffer its caller allocated with that size. A corrupt stream writes past
//!   it in the original; the port fails with [`InflateError::Undefined`].
//! * **The ROM reads stay as the original makes them.** [`Stream`] reads
//!   [`STREAM_CHUNK`] bytes at a time from the next offset, [`load`] reads
//!   0x800 bytes at a time and starts and waits for its reads in the
//!   original's order. The bytes decoded are the same either way; the reads
//!   are kept because the oracle compares them and the cache keeps the
//!   stream's position.
//! * **The table storage set-up** (`func_801168F0`, which points core2's
//!   loader at its two buffers) has no counterpart: [`load`] has its own.
//! * **The interrupt lock.** `func_8001C2F0` calls the core with interrupts
//!   disabled; that is the OS (`bt_platform::os`), the port has no
//!   interrupts.
//! * **The table builder keeps the original's structure.** For a valid
//!   stream any decoder gives the same bytes. For a corrupt one the
//!   original's tables decide what happens, and the port builds the same
//!   tables in the same way (gzip's `huft_build`, entries `op`, `bits`,
//!   `value`, sub-tables in one pool per block), including two leftovers the
//!   original has: the list of symbols sorted by length is kept between the
//!   tables of one call, and an entry for unused code space takes the value of
//!   the entry built before it.
//!
//! # Corrupt streams
//!
//! These cases need a corrupt stream; no asset of the ROM reaches them. What
//! the original does with them is part of its behaviour and ported as such:
//!
//! * **Errors.** Block type 3; a stored block whose length does not match its
//!   complement; more than 286 literal/length or 30 distance codes; a repeat
//!   code past the end of the code lengths; an incomplete literal/length or
//!   distance code (except one whose longest code has 1 bit); a code that
//!   falls into unused code space; a stored block or match that reaches the
//!   limit. The result is an [`InflateFailure`].
//! * **An error inside a fixed-Huffman block is ignored** (the original's
//!   `inflate_fixed` always reports success): decoding goes on with the next
//!   block header at the current bit position, and the output size stays at
//!   the start of that block, so the next block writes over its bytes.
//! * **The code-length code is not checked**, so an incomplete one decodes
//!   its unused space as the code built before it.
//!
//! Where the original's result depends on memory outside the stream, the
//! port cannot follow it, and it fails or reads zeros instead (DEVIATIONS.md):
//!
//! * Past the end of the stream the original reads the memory after the
//!   source buffer; the port reads zeros, up to 4 bytes (a valid stream
//!   looks at most 2 bytes ahead), and fails beyond.
//! * A distance that reaches before the start of the output reads the
//!   memory before the destination; the port fails.
//! * Over-subscribed code lengths below the longest length make the
//!   original's table builder loop over a count that wrapped below zero; the
//!   port fails.
//! * An empty table (all code lengths zero), a table entry the builder did
//!   not write in this block, a leftover symbol that the code-length table
//!   looks up in its missing base table, and a leftover symbol past the
//!   distance codes that a distance table looks up past its tables: the
//!   original reads stale or unmapped memory; the port fails when it reaches
//!   such an entry (the code-length case already while building).
//! * A leftover symbol from a slot of the sorted list that no table of the
//!   call has written comes from whatever the stack held before the call;
//!   the port fails when it decodes such an entry.
//! * Tables that do not fit the work buffer (0x2800 bytes): the original
//!   writes over the memory after it; the port fails.
//!
//! # Findings
//!
//! See `reports/porting/bt_rom/compression.md`.

use crate::read::{AsyncRomReads, RomSource};

/// The destination limit when nothing lies above the destination: the
/// original's starting value before it looks at the source and the work
/// buffer.
pub const NO_LIMIT: usize = 0x7000_0000;

/// The order in which a dynamic block header lists the lengths of the
/// code-length codes (RFC 1951 §3.2.7).
#[doc(alias = "border")]
#[doc(alias = "boot_border")]
#[doc(alias = "D_801231F0")]
#[doc(alias = "D_80126640")]
#[rustfmt::skip]
pub const CODE_LENGTH_ORDER: [usize; 19] = [
    16, 17, 18, 0, 8, 7, 9, 6, 10, 5, 11, 4, 12, 3, 13, 2, 14, 1, 15, // lint: allow(data-literal) R-1.10b
];

/// The number of length codes, 257 to 285 (RFC 1951 §3.2.5).
pub const LENGTH_CODES: usize = 29;

/// The number of distance codes, 0 to 29 (RFC 1951 §3.2.5).
pub const DISTANCE_CODES: usize = 30;

/// The extra bits of the length codes 257 to 285 (RFC 1951 §3.2.5): none for
/// the first eight, then one more every four codes; none for code 285.
#[doc(alias = "cplext")]
#[doc(alias = "boot_cplext")]
#[doc(alias = "D_80123244")]
#[doc(alias = "D_80126692")]
pub const LENGTH_EXTRA_BITS: [u8; LENGTH_CODES] = length_extra_bits();

/// The shortest length of each length code 257 to 285 (RFC 1951 §3.2.5):
/// 3, and each next one past the lengths the extra bits of the code before
/// cover; code 285 is the length 258.
#[doc(alias = "cplens")]
#[doc(alias = "boot_cplens")]
#[doc(alias = "D_80123204")]
#[doc(alias = "D_80126654")]
pub const LENGTH_BASE: [u16; LENGTH_CODES] = length_base();

/// The extra bits of the distance codes 0 to 29 (RFC 1951 §3.2.5): none for
/// the first four, then one more every two codes.
#[doc(alias = "cpdext")]
#[doc(alias = "boot_cpdext")]
#[doc(alias = "D_801232A0")]
#[doc(alias = "D_801266EE")]
pub const DISTANCE_EXTRA_BITS: [u8; DISTANCE_CODES] = distance_extra_bits();

/// The shortest distance of each distance code 0 to 29 (RFC 1951 §3.2.5): 1,
/// and each next one past the distances the extra bits of the code before
/// cover.
#[doc(alias = "cpdist")]
#[doc(alias = "boot_cpdist")]
#[doc(alias = "D_80123264")]
#[doc(alias = "D_801266B2")]
pub const DISTANCE_BASE: [u16; DISTANCE_CODES] = distance_base();

const fn length_extra_bits() -> [u8; LENGTH_CODES] {
    let mut bits = [0u8; LENGTH_CODES];
    let mut i = 8;
    while i < LENGTH_CODES - 1 {
        bits[i] = ((i - 4) / 4) as u8;
        i += 1;
    }
    bits
}

const fn length_base() -> [u16; LENGTH_CODES] {
    let extra = length_extra_bits();
    let mut base = [0u16; LENGTH_CODES];
    base[0] = 3;
    let mut i = 1;
    while i < LENGTH_CODES - 1 {
        base[i] = base[i - 1] + (1 << extra[i - 1]);
        i += 1;
    }
    base[LENGTH_CODES - 1] = 258;
    base
}

const fn distance_extra_bits() -> [u8; DISTANCE_CODES] {
    let mut bits = [0u8; DISTANCE_CODES];
    let mut i = 4;
    while i < DISTANCE_CODES {
        bits[i] = (i / 2 - 1) as u8;
        i += 1;
    }
    bits
}

const fn distance_base() -> [u16; DISTANCE_CODES] {
    let extra = distance_extra_bits();
    let mut base = [0u16; DISTANCE_CODES];
    base[0] = 1;
    let mut i = 1;
    while i < DISTANCE_CODES {
        base[i] = base[i - 1] + (1 << extra[i - 1]);
        i += 1;
    }
    base
}

/// The mask of the low `n` bits, `n` from 0 to 16.
#[doc(alias = "mask_bits")]
#[doc(alias = "boot_mask_bits")]
#[doc(alias = "D_801232C0")]
#[doc(alias = "D_8012670C")]
pub const fn low_bits(n: u32) -> u32 {
    (1 << n) - 1
}

/// The inflated size the two-byte header of a compressed block announces: the
/// big-endian header times 16. The streaming loader of core2 allocates this
/// much (`(word >> 16) << 4`); the stream itself may end up to 15 bytes
/// earlier.
///
/// # Panics
///
/// If `stored` is shorter than the header.
pub fn inflated_size(stored: &[u8]) -> usize {
    usize::from(u16::from_be_bytes([stored[0], stored[1]])) << 4
}

/// The two checksums the original keeps over every byte it writes (Rare's
/// "CRC1" and "CRC2", `D_8003F760` and `D_8003F764`). For each byte `b`, in
/// order: `sum += b`, then `mix ^= b << (sum & 0x17)`, both wrapping.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Checksums {
    /// The sum of the bytes (`func_8001C26C`).
    #[doc(alias = "func_8001C26C")]
    #[doc(alias = "func_8001D31C")]
    #[doc(alias = "func_800005EC")]
    #[doc(alias = "func_800016CC")]
    pub sum: u32,
    /// Each byte shifted by 0 to 7 or 16 to 23 bits, picked by the running
    /// sum, XORed together (`func_8001C28C`).
    #[doc(alias = "func_8001C28C")]
    #[doc(alias = "func_8001D32C")]
    #[doc(alias = "func_8000060C")]
    #[doc(alias = "func_800016DC")]
    pub mix: u32,
}

impl Checksums {
    fn add(&mut self, byte: u8) {
        self.sum = self.sum.wrapping_add(u32::from(byte));
        self.mix ^= u32::from(byte) << (self.sum & 0x17);
    }
}

/// A stream that inflated without error.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Inflated {
    output: Vec<u8>,
    len: usize,
    input_len: usize,
    checksums: Checksums,
}

impl Inflated {
    /// The inflated bytes (the first [`Inflated::len`] bytes of the output).
    pub fn data(&self) -> &[u8] {
        &self.output[..self.len]
    }

    /// The output size the original returns and keeps (`func_8001C2D8`).
    #[doc(alias = "func_8001C2D8")]
    #[doc(alias = "func_80000658")]
    pub fn len(&self) -> usize {
        self.len
    }

    /// Whether the stream inflated to nothing.
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Every byte the decoder wrote into the destination. Longer than
    /// [`Inflated::data`] only after an error inside a fixed-Huffman block
    /// that a later block did not write over (see the module doc).
    pub fn written(&self) -> &[u8] {
        &self.output
    }

    /// The bytes of the stored block the decoder used, header included: where
    /// the original leaves the source pointer (`func_8001D30C`, the advance
    /// of `func_8001C1E0`).
    #[doc(alias = "func_8001D30C")]
    #[doc(alias = "func_800016BC")]
    pub fn input_len(&self) -> usize {
        self.input_len
    }

    /// The output size rounded up to 16, the advance of the destination
    /// cursor of `func_8001C1E0`.
    pub fn aligned_len(&self) -> usize {
        self.len.next_multiple_of(16)
    }

    /// The checksums over the written bytes.
    pub fn checksums(&self) -> Checksums {
        self.checksums
    }
}

/// Why a stream did not inflate.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InflateError {
    /// A block header of type 3.
    BadBlockType,
    /// A stored block whose length does not match its complement.
    StoredLength,
    /// More than 286 literal/length or 30 distance codes.
    TooManyCodes,
    /// A repeat code past the end of the code lengths.
    RepeatPastEnd,
    /// An incomplete literal/length or distance code.
    IncompleteCode,
    /// A code in unused code space.
    InvalidCode,
    /// A stored block or a match that reaches the destination limit.
    PastLimit,
    /// The original's result depends on memory outside the stream (see the
    /// module doc); the port stops.
    Undefined,
}

/// A stream that did not inflate: the state the original leaves behind.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InflateFailure {
    /// What went wrong.
    pub error: InflateError,
    /// The checksums over the bytes written before the error.
    pub checksums: Checksums,
    /// The bytes written before the error.
    pub written: Vec<u8>,
}

/// Inflates a compressed block: the two-byte header, then the DEFLATE stream.
///
/// `limit` is the destination limit of the original (see the module doc):
/// [`NO_LIMIT`], or the distance in bytes from the destination to the source
/// or the work buffer above it.
#[doc(alias = "func_8001C324")]
#[doc(alias = "func_8001C2F0")]
#[doc(alias = "func_8001C2AC")]
#[doc(alias = "func_8001C1E0")]
#[doc(alias = "inflate_block")]
#[doc(alias = "inflate_dynamic")]
#[doc(alias = "inflate_stored")]
#[doc(alias = "inflate_fixed")]
#[doc(alias = "inflate_codes")]
#[doc(alias = "huft_build")]
#[doc(alias = "func_800006D4")]
#[doc(alias = "func_800006A0")]
#[doc(alias = "func_8000062C")]
#[doc(alias = "func_80000560")]
#[doc(alias = "boot_inflate")]
pub fn inflate(stored: &[u8], limit: usize) -> Result<Inflated, InflateFailure> {
    let mut decoder = Decoder::new(limit, UNBOUNDED, WORK_BUFFER_ENTRIES);
    let mut input = BitInput::new(Slice {
        stream: stored,
        pos: 2,
    });
    match decoder.run(&mut input) {
        Ok(()) => Ok(Inflated {
            len: decoder.len,
            input_len: input.source.pos,
            checksums: decoder.checksums,
            output: decoder.output,
        }),
        Err(error) => Err(InflateFailure {
            error,
            checksums: decoder.checksums,
            written: decoder.output,
        }),
    }
}

/// The bytes the streaming loader reads from the ROM at a time
/// (`func_8001311C`).
pub const STREAM_CHUNK: usize = 0x1800;

/// The code budget the cache gives each stream (`limit` of a stream slot):
/// a call of [`Stream::decode_step`] yields after `budget + 2` codes.
pub const STREAM_CODE_BUDGET: i16 = 0x9C4;

/// The type of a block, as [`Stream::block_header`] reads it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Block {
    /// Type 0: the bytes follow as they are ([`Stream::stored_block`]).
    Stored,
    /// Type 1: the fixed Huffman codes ([`Stream::fixed_block`]).
    Fixed,
    /// Type 2: the codes follow in the block header
    /// ([`Stream::prepare_dynamic`], then [`Stream::decode_step`]).
    Dynamic,
}

/// Where a stream stands in its input: the fields of the original's stream
/// struct that the decoder moves.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StreamPosition {
    /// The bit buffer.
    pub bits: u32,
    /// How many bits it holds.
    pub bit_count: u32,
    /// The next byte to read in the chunk.
    pub cursor: usize,
    /// The ROM offset of the next chunk.
    pub next_chunk: u32,
}

/// An asset inflated a little at a time: the decoder of core2's streaming
/// loader (`core2/1EBE020.c`). The cache of streamed assets drives it, one
/// step per frame, through the calls of its state machine (`func_800E488C`):
/// [`Stream::start`], then for each block [`Stream::block_header`] and the
/// call for its type, until the last block.
///
/// The stream reads the ROM itself, [`STREAM_CHUNK`] bytes at a time, as the
/// original does. It writes into its own buffer of [`Stream::inflated_size`]
/// bytes, the heap block the cache allocates.
pub struct Stream {
    decoder: Decoder,
    chunk: Box<[u8; STREAM_CHUNK]>,
    cursor: usize,
    next_chunk: u32,
    bits: u32,
    bit_count: u32,
    codes: Option<Codes>,
    last: bool,
    inflated_size: usize,
}

impl Stream {
    /// Starts the stream of the asset at `offset`: reads the first chunk and
    /// the header (state 1 of the cache, without its allocations).
    pub fn start(rom: &impl RomSource, offset: u32) -> Stream {
        let mut chunk = Box::new([0u8; STREAM_CHUNK]);
        rom.read(offset, &mut chunk[..]);
        let inflated_size = inflated_size(&chunk[..2]);
        Stream {
            decoder: Decoder::new(NO_LIMIT, inflated_size, CORE2_POOL_ENTRIES),
            chunk,
            cursor: 2,
            next_chunk: offset + STREAM_CHUNK as u32,
            bits: 0,
            bit_count: 0,
            codes: None,
            last: false,
            inflated_size,
        }
    }

    /// The size of the output buffer: the header times 16.
    pub fn inflated_size(&self) -> usize {
        self.inflated_size
    }

    /// Reads the header of the next block (`func_800E4D28`): whether it is
    /// the last one, and its type. The cache sets the table pool back to its
    /// start before (`count = 0`); here that is part of the call.
    ///
    /// # Errors
    ///
    /// [`InflateError::BadBlockType`] for type 3, where the original's
    /// cache reads the next header at once.
    #[doc(alias = "func_800E4D28")]
    pub fn block_header(&mut self, rom: &impl RomSource) -> Result<Block, InflateError> {
        self.decoder.pool.clear();
        self.codes = None;
        self.with_input(rom, |_, input| {
            let last = input.take(1) != 0;
            let block = input.take(2);
            Ok((last, block))
        })
        .and_then(|(last, block)| {
            self.last = last;
            match block {
                0 => Ok(Block::Stored),
                1 => Ok(Block::Fixed),
                2 => Ok(Block::Dynamic),
                _ => Err(InflateError::BadBlockType),
            }
        })
    }

    /// Reads the code lengths of a dynamic block and builds its tables
    /// (`func_800E5EC0`, with its table builder `func_800E589C`).
    #[doc(alias = "func_800E5EC0")]
    #[doc(alias = "func_800E589C")]
    pub fn prepare_dynamic(&mut self, rom: &impl RomSource) -> Result<(), InflateError> {
        let codes = self.with_input(rom, |decoder, input| decoder.prepare_dynamic(input))?;
        self.codes = Some(codes);
        Ok(())
    }

    /// Decodes codes of a dynamic block (`func_800E4E54`) until the end of
    /// the block, or until `budget + 2` codes are done (the end of the block
    /// does not count). Returns whether the block goes on.
    ///
    /// # Panics
    ///
    /// Without [`Stream::prepare_dynamic`] for this block.
    #[doc(alias = "func_800E4E54")]
    pub fn decode_step(&mut self, rom: &impl RomSource, budget: i16) -> Result<bool, InflateError> {
        let codes = self
            .codes
            .expect("decode_step needs the tables of a dynamic block");
        let progress = self.with_input(rom, |decoder, input| {
            decoder.dynamic_codes(input, &codes, Some(i32::from(budget)))
        })?;
        Ok(progress == Progress::Yielded)
    }

    /// Decodes a whole fixed-Huffman block (`func_800E659C`, which builds the
    /// fixed tables for the block, and `func_800E5390`).
    #[doc(alias = "func_800E659C")]
    #[doc(alias = "func_800E5390")]
    pub fn fixed_block(&mut self, rom: &impl RomSource) -> Result<(), InflateError> {
        self.with_input(rom, |decoder, input| decoder.fixed_block(input, None))?;
        Ok(())
    }

    /// Copies a stored block (`func_800E6728`).
    #[doc(alias = "func_800E6728")]
    pub fn stored_block(&mut self, rom: &impl RomSource) -> Result<(), InflateError> {
        self.with_input(rom, |decoder, input| decoder.stored_block(input))
    }

    /// Whether the block read last is the last of the stream.
    pub fn is_last(&self) -> bool {
        self.last
    }

    /// The bytes written so far.
    pub fn written(&self) -> &[u8] {
        &self.decoder.output[..self.decoder.len]
    }

    /// Where the stream stands in its input.
    pub fn position(&self) -> StreamPosition {
        StreamPosition {
            bits: self.bits,
            bit_count: self.bit_count,
            cursor: self.cursor,
            next_chunk: self.next_chunk,
        }
    }

    /// The output: the bytes written.
    pub fn into_output(self) -> Vec<u8> {
        let mut output = self.decoder.output;
        output.truncate(self.decoder.len);
        output
    }

    /// Runs `step` with the bit buffer and the chunk reader of the stream,
    /// and keeps where the input stands afterwards, also after an error.
    fn with_input<R: RomSource, T>(
        &mut self,
        rom: &R,
        step: impl FnOnce(&mut Decoder, &mut BitInput<Chunks<'_, R>>) -> Result<T, InflateError>,
    ) -> Result<T, InflateError> {
        let mut input = BitInput {
            source: Chunks {
                rom,
                chunk: &mut self.chunk,
                cursor: self.cursor,
                next_chunk: self.next_chunk,
            },
            bits: self.bits,
            count: self.bit_count,
        };
        let result = step(&mut self.decoder, &mut input);
        self.cursor = input.source.cursor;
        self.next_chunk = input.source.next_chunk;
        self.bits = input.bits;
        self.bit_count = input.count;
        result
    }
}

/// The streaming loader's input: a chunk of the ROM, read again from the
/// next offset when the cursor reaches its end.
struct Chunks<'a, R> {
    rom: &'a R,
    chunk: &'a mut [u8; STREAM_CHUNK],
    cursor: usize,
    next_chunk: u32,
}

impl<R: RomSource> ByteSource for Chunks<'_, R> {
    fn next_byte(&mut self) -> u8 {
        if self.cursor >= STREAM_CHUNK {
            self.cursor = 0;
            self.rom.read(self.next_chunk, &mut self.chunk[..]);
            self.next_chunk += STREAM_CHUNK as u32;
        }
        let byte = self.chunk[self.cursor];
        self.cursor += 1;
        byte
    }

    /// The stream reads on into the ROM after the asset, which the port has.
    fn overrun(&self) -> bool {
        false
    }
}

/// The half of its buffer core2's loader reads at a time.
const LOAD_HALF: usize = 0x800;

/// Loads and inflates the asset whose `stored_len` bytes start at `offset`
/// (`func_80117248`, the hand-written loader of core2, through the
/// synchronous load by asset id, `func_800E6950`).
///
/// The loader reads the ROM into the two halves of a buffer of 0x1000 bytes
/// (`D_80011000`), 0x800 bytes at a time, and decodes one half while the read
/// of the other one runs: the first read waits at once, then each read is
/// started when the decoder enters the other half and waited for when it
/// reaches it. These are the asynchronous reads of `bt_rom::read`, which
/// count the reads in `reads`; after the last block the loader waits for
/// every read. The output is at most [`inflated_size`] bytes, the buffer the
/// caller allocates. The original returns the end of the output in the
/// destination (its only caller ignores it); the port returns the output.
///
/// # Errors
///
/// As [`inflate`] for a corrupt stream, without its checksums (see the
/// module doc); [`InflateError::Undefined`] where the decoder waits for a
/// read that was never started (the original waits for ever).
#[doc(alias = "func_80117248")]
#[doc(alias = "func_80116F30")]
#[doc(alias = "func_80117448")]
#[doc(alias = "func_801174F4")]
#[doc(alias = "func_80117824")]
#[doc(alias = "func_8011797C")]
#[doc(alias = "func_80117A08")]
#[doc(alias = "func_80116914")]
pub fn load(
    rom: &impl RomSource,
    reads: &mut AsyncRomReads,
    offset: u32,
    stored_len: u32,
) -> Result<Vec<u8>, InflateError> {
    let mut source = DoubleBuffer {
        rom,
        reads,
        buffer: [0; 2 * LOAD_HALF],
        index: 2,
        next: offset,
        remaining: stored_len,
        consumed: 2,
        stored_len: stored_len as usize,
        waited_for_nothing: false,
    };
    let first = source.read_size();
    source
        .reads
        .start_and_finish(rom, source.next, &mut source.buffer[..first]);
    source.advance(first);
    source.start_half(LOAD_HALF);
    let capacity = inflated_size(&source.buffer[..2]);
    let mut decoder = Decoder::new(NO_LIMIT, capacity, CORE2_POOL_ENTRIES);
    let mut input = BitInput::new(source);
    let result = decoder.run_core2(&mut input);
    input.source.reads.finish_all();
    result?;
    let mut output = decoder.output;
    output.truncate(decoder.len);
    Ok(output)
}

/// The input of core2's loader: two halves of a buffer, refilled from the ROM
/// while the other one is decoded (`func_80116F30`).
struct DoubleBuffer<'a, R> {
    rom: &'a R,
    reads: &'a mut AsyncRomReads,
    buffer: [u8; 2 * LOAD_HALF],
    /// The next byte to read in the buffer.
    index: usize,
    /// The ROM offset of the next read, and the stored bytes not yet read.
    next: u32,
    remaining: u32,
    /// The bytes of the stream read so far.
    consumed: usize,
    stored_len: usize,
    /// The decoder waited for a read that was never started.
    waited_for_nothing: bool,
}

impl<R: RomSource> DoubleBuffer<'_, R> {
    fn read_size(&self) -> usize {
        (self.remaining as usize).min(LOAD_HALF)
    }

    fn advance(&mut self, size: usize) {
        self.next += size as u32;
        self.remaining -= size as u32;
    }

    /// Starts the read of the next stored bytes into the half at `half`, if
    /// any are left.
    fn start_half(&mut self, half: usize) {
        if self.remaining != 0 {
            let size = self.read_size();
            self.reads
                .start(self.rom, self.next, &mut self.buffer[half..half + size]);
            self.advance(size);
        }
    }

    /// Waits for the read of the half the decoder enters.
    fn wait(&mut self) {
        if self.reads.pending() as i32 <= 0 {
            self.waited_for_nothing = true;
        }
        self.reads.finish_one();
    }
}

impl<R: RomSource> ByteSource for DoubleBuffer<'_, R> {
    fn next_byte(&mut self) -> u8 {
        if self.index == LOAD_HALF {
            self.wait();
            self.start_half(0);
        } else if self.index == 2 * LOAD_HALF {
            self.index = 0;
            self.wait();
            self.start_half(LOAD_HALF);
        }
        let byte = self.buffer[self.index];
        self.index += 1;
        self.consumed += 1;
        byte
    }

    /// Past the stored bytes the buffer holds what an earlier read left in
    /// it, which a valid stream does not use beyond its look-ahead.
    fn overrun(&self) -> bool {
        self.waited_for_nothing || self.consumed > self.stored_len + PAST_END
    }
}

/// Where the decoder's bytes come from: a stored block in memory (core1 and
/// boot), or the ROM read in chunks (the loaders of core2).
trait ByteSource {
    /// The next byte of the stream.
    fn next_byte(&mut self) -> u8;

    /// Whether the decoder read further than the port can follow.
    fn overrun(&self) -> bool;
}

/// A stored block in memory, read from `pos`.
struct Slice<'a> {
    stream: &'a [u8],
    /// The next byte to read, counted from the start of the header.
    pos: usize,
}

/// How far the port reads zeros past the end of a stored block. A valid
/// stream looks at most two bytes ahead of its last bit; a stream that reads
/// further depends on the memory after the original's source buffer.
const PAST_END: usize = 4;

impl ByteSource for Slice<'_> {
    fn next_byte(&mut self) -> u8 {
        let byte = self.stream.get(self.pos).copied().unwrap_or(0);
        self.pos += 1;
        byte
    }

    fn overrun(&self) -> bool {
        self.pos > self.stream.len() + PAST_END
    }
}

/// Bits read from a source, lowest first, as the original's bit buffer.
struct BitInput<S> {
    source: S,
    bits: u32,
    count: u32,
}

impl<S: ByteSource> BitInput<S> {
    fn new(source: S) -> BitInput<S> {
        BitInput {
            source,
            bits: 0,
            count: 0,
        }
    }

    /// Makes sure `n` bits are in the buffer, reading whole bytes.
    fn need(&mut self, n: u32) {
        while self.count < n {
            let byte = self.source.next_byte();
            self.bits |= u32::from(byte) << self.count;
            self.count += 8;
        }
    }

    /// Fails where the decoder read further than the port can follow.
    fn overrun(&self) -> Result<(), InflateError> {
        if self.source.overrun() {
            Err(InflateError::Undefined)
        } else {
            Ok(())
        }
    }

    fn peek(&self, n: u32) -> u32 {
        self.bits & low_bits(n)
    }

    fn skip(&mut self, n: u32) {
        self.bits >>= n;
        self.count -= n;
    }

    /// Reads `n` bits.
    fn take(&mut self, n: u32) -> u32 {
        self.need(n);
        let value = self.peek(n);
        self.skip(n);
        value
    }
}

/// One entry of a decoding table: gzip's `struct huft`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Entry {
    /// [`OP_LITERAL`], [`OP_END`], [`OP_INVALID`], 16 plus the index bits of
    /// a sub-table, or else the extra bits of a length or distance.
    op: u8,
    /// The bits of the code this entry consumes.
    bits: u8,
    /// The literal, the base length or distance, or the pool index of the
    /// sub-table.
    value: u16,
}

const OP_END: u8 = 15;
const OP_LITERAL: u8 = 16;
/// Unused code space; the original's marker, also its "extra bits" of the
/// length codes 286 and 287.
const OP_INVALID: u8 = 99;
/// Port only: an entry the table builder did not write in this block.
const OP_UNWRITTEN: u8 = 0xFF;
/// Port only: an entry whose value the original reads from outside its
/// tables.
const OP_UNDEFINED: u8 = 0xFE;

const UNWRITTEN: Entry = Entry {
    op: OP_UNWRITTEN,
    bits: 0,
    value: 0,
};

/// Which base and extra-bits table a builder uses for the symbols at and
/// above its first coded symbol.
#[derive(Clone, Copy)]
enum Coded {
    /// None (the code-length code: every symbol is plain).
    Nothing,
    Lengths,
    Distances,
}

/// The result of building one table.
struct Table {
    /// The pool index of the root table; `None` for an empty code (the
    /// original's table pointer 0).
    root: Option<usize>,
    /// The index bits of the root table.
    lookup_bits: u32,
    /// Whether the code leaves code space unused and its longest code is
    /// longer than 1 bit: the builder's result 1.
    incomplete: bool,
}

/// The longest code length plus one.
const MAX_LENGTHS: usize = 17;

/// The most symbols a code has (the fixed literal/length code).
const MAX_SYMBOLS: usize = 288;

/// The original's list of symbols sorted by code length (`v[]` on the stack
/// of the core), which keeps what an earlier table of the same call left in
/// it beyond the symbols of the current one.
struct SortedSymbols {
    list: [u32; MAX_SYMBOLS],
    /// How many slots of `list` this call has written; the others hold what
    /// the stack held before the call.
    known: usize,
}

impl SortedSymbols {
    fn new() -> SortedSymbols {
        SortedSymbols {
            list: [0; MAX_SYMBOLS],
            known: 0,
        }
    }
}

/// How many entries the work buffer of the core1 inflate holds
/// (`D_8000E800`, 0x2800 bytes of 4-byte entries), where it builds the tables
/// of a dynamic block. The tables of a valid stream need far fewer; a corrupt
/// code can ask for more, and the original then writes over the memory after
/// the buffer.
const WORK_BUFFER_ENTRIES: usize = 0x2800 / 4;

/// How many entries the table pools of core2 hold: the same 0x2800 bytes (a
/// heap block of the streamer, `D_8000E800` for the loader), of 8-byte
/// entries, whose sub-table link is a pointer.
const CORE2_POOL_ENTRIES: usize = 0x2800 / 8;

/// No bound: the fixed tables, which the original builds elsewhere.
const UNBOUNDED: usize = usize::MAX;

/// Writes an entry of a table. Past its pool the original writes over other
/// memory, which the port cannot follow.
fn store(
    pool: &mut [Entry],
    index: usize,
    entry: Entry,
    entries: usize,
) -> Result<(), InflateError> {
    if index >= entries {
        return Err(InflateError::Undefined);
    }
    pool[index] = entry;
    Ok(())
}

/// Builds a decoding table into `pool`: gzip's `huft_build` as the original
/// has it (no check for over-subscription, the result is "incomplete").
/// `symbols` is the original's list of symbols sorted by length, which keeps
/// what an earlier build left beyond the symbols of this one.
fn build_table(
    pool: &mut Vec<Entry>,
    symbols: &mut SortedSymbols,
    lengths: &[u32],
    plain: u32,
    coded: Coded,
    requested_bits: u32,
    entries: usize,
) -> Result<Table, InflateError> {
    let n = lengths.len();
    let mut count = [0u32; MAX_LENGTHS];
    for &len in lengths {
        count[len as usize] += 1;
    }
    if count[0] as usize == n {
        return Ok(Table {
            root: None,
            lookup_bits: 0,
            incomplete: false,
        });
    }
    let shortest = (1..MAX_LENGTHS)
        .find(|&len| count[len] != 0)
        .unwrap_or(MAX_LENGTHS);
    let longest = (1..MAX_LENGTHS)
        .rev()
        .find(|&len| count[len] != 0)
        .unwrap_or(0);
    let lookup = requested_bits.max(shortest as u32).min(longest as u32);

    // The code space left for the longest length; the original gives that
    // length exactly this many codes, so a shortage becomes unused space.
    let mut space: i32 = 1 << shortest;
    for &codes in &count[shortest..longest] {
        space = (space - codes as i32) << 1;
    }
    if space < 0 {
        return Err(InflateError::Undefined);
    }
    let unused = space - count[longest] as i32;
    count[longest] = space as u32;

    // Where each length starts in the sorted list.
    let mut offsets = [0u32; MAX_LENGTHS];
    for len in 2..=longest {
        offsets[len] = offsets[len - 1] + count[len - 1];
    }
    for (symbol, &len) in (0u32..).zip(lengths) {
        if len != 0 {
            symbols.list[offsets[len as usize] as usize] = symbol;
            offsets[len as usize] += 1;
        }
    }
    symbols.known = symbols.known.max(n - count[0] as usize);

    offsets[0] = 0;
    let lookup_i = lookup as i32;
    let mut code: u32 = 0;
    let mut next = 0usize;
    let mut level: i32 = -1;
    let mut prefix: i32 = -lookup_i;
    let mut tables = [0usize; MAX_LENGTHS];
    let mut table = 0usize;
    let mut size: usize = 0;
    let mut root = None;
    // Reused from entry to entry, as the original's `r`.
    let mut entry = Entry {
        op: 0,
        bits: 0,
        value: 0,
    };
    // Whether `entry.value` comes from a slot of the list the port cannot
    // know.
    let mut unknown = false;
    for len in shortest..=longest {
        let len_i = len as i32;
        let mut remaining = count[len];
        while remaining > 0 {
            remaining -= 1;
            // A new sub-table for each level the code reaches past.
            while len_i > prefix + lookup_i {
                level += 1;
                prefix += lookup_i;
                let limit = (longest as i32 - prefix).min(lookup_i);
                let mut bits = len_i - prefix;
                let mut free = 1u32 << bits;
                if free > remaining + 1 {
                    free -= remaining + 1;
                    let mut at = len;
                    loop {
                        bits += 1;
                        if bits >= limit {
                            break;
                        }
                        free <<= 1;
                        at += 1;
                        if free <= count[at] {
                            break;
                        }
                        free -= count[at];
                    }
                }
                size = 1 << bits;
                let header = pool.len();
                // The original clears the link field of the header entry.
                if header >= entries {
                    return Err(InflateError::Undefined);
                }
                pool.resize(header + 1 + size, UNWRITTEN);
                table = header + 1;
                if level == 0 {
                    root = Some(table);
                }
                tables[level as usize] = table;
                if level > 0 {
                    offsets[level as usize] = code;
                    entry = Entry {
                        op: 16 + bits as u8,
                        bits: lookup as u8,
                        value: table as u16,
                    };
                    unknown = false;
                    let slot = (code >> (prefix - lookup_i)) as usize;
                    store(pool, tables[level as usize - 1] + slot, entry, entries)?;
                }
            }
            entry.bits = (len_i - prefix) as u8;
            if next >= n {
                // Unused code space. The code-length table decodes it with
                // the value of the entry before it; if that value is unknown,
                // so is this one.
                entry.op = if unknown && matches!(coded, Coded::Nothing) {
                    OP_UNDEFINED
                } else {
                    OP_INVALID
                };
            } else if next >= symbols.known {
                // A leftover symbol from before the call.
                next += 1;
                entry.op = OP_UNDEFINED;
                unknown = true;
            } else {
                let symbol = symbols.list[next];
                next += 1;
                unknown = false;
                if symbol < plain {
                    entry.op = if symbol < 256 { OP_LITERAL } else { OP_END };
                    entry.value = symbol as u16;
                } else {
                    let i = (symbol - plain) as usize;
                    (entry.op, entry.value) = match coded {
                        Coded::Lengths if i < LENGTH_CODES => {
                            (LENGTH_EXTRA_BITS[i], LENGTH_BASE[i])
                        }
                        Coded::Lengths => (OP_INVALID, 0),
                        Coded::Distances if i < DISTANCE_CODES => {
                            (DISTANCE_EXTRA_BITS[i], DISTANCE_BASE[i])
                        }
                        // A leftover symbol past the distance codes: the
                        // original reads past its distance tables. The entry
                        // is only reached by a corrupt stream.
                        Coded::Distances => (OP_UNDEFINED, 0),
                        // The code-length code has no base table: the
                        // original reads at address 0 and stops.
                        Coded::Nothing => return Err(InflateError::Undefined),
                    };
                }
            }
            let step = 1usize << (len_i - prefix);
            let mut slot = (code >> prefix) as usize;
            while slot < size {
                store(pool, table + slot, entry, entries)?;
                slot += step;
            }
            // The next code, counted with its bits reversed.
            let mut bit = 1u32 << (len - 1);
            while code & bit != 0 {
                code ^= bit;
                bit >>= 1;
            }
            code ^= bit;
            // Back up over the tables this code finished.
            while code & low_bits(prefix as u32) != offsets[level as usize] {
                level -= 1;
                prefix -= lookup_i;
            }
        }
    }
    Ok(Table {
        root,
        lookup_bits: lookup,
        incomplete: unused != 0 && longest != 1,
    })
}

/// The two tables of a block of codes.
#[derive(Debug, Clone, Copy)]
struct Codes {
    literal: Option<usize>,
    distance: Option<usize>,
    literal_bits: u32,
    distance_bits: u32,
}

/// How a block of codes ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Progress {
    /// At the end of the block.
    Done,
    /// The code budget of the call ran out.
    Yielded,
}

/// The state of the decoder apart from its input: what the original keeps in
/// the work buffer, the destination, its globals and its stack frame.
struct Decoder {
    limit: usize,
    /// How far the output may grow: past it the original writes over memory
    /// the port does not have (a heap block of core2).
    capacity: usize,
    /// How many entries the table pool holds.
    pool_entries: usize,
    /// Everything written into the destination.
    output: Vec<u8>,
    /// The output size as the original keeps it between blocks.
    len: usize,
    checksums: Checksums,
    /// The table pool of the current block (the work buffer).
    pool: Vec<Entry>,
    /// The fixed tables and their pool (built at boot in the original).
    fixed_pool: Vec<Entry>,
    fixed: Codes,
    /// The original's sorted symbol list, kept between the tables of a call.
    symbols: SortedSymbols,
    /// The code lengths of a dynamic block.
    lengths: [u32; 286 + 30],
}

impl Decoder {
    fn new(limit: usize, capacity: usize, pool_entries: usize) -> Decoder {
        let mut fixed_pool = Vec::new();
        let fixed = fixed_codes(&mut fixed_pool);
        Decoder {
            limit,
            capacity,
            pool_entries,
            output: Vec::new(),
            len: 0,
            checksums: Checksums::default(),
            pool: Vec::new(),
            fixed_pool,
            fixed,
            symbols: SortedSymbols::new(),
            lengths: [0; 286 + 30],
        }
    }

    /// The block loop of the core1 inflate (`inflate`), then the unused
    /// whole bytes of the bit buffer go back to the stream.
    fn run(&mut self, input: &mut BitInput<Slice<'_>>) -> Result<(), InflateError> {
        loop {
            input.overrun()?;
            self.pool.clear();
            let last = input.take(1) != 0;
            match input.take(2) {
                0 => self.stored_block(input)?,
                1 => {
                    // The original ignores an error here; where the port
                    // cannot follow the original, it still stops.
                    if let Err(InflateError::Undefined) = self.fixed_block(input, None) {
                        return Err(InflateError::Undefined);
                    }
                }
                2 => {
                    let codes = self.prepare_dynamic(input)?;
                    self.dynamic_codes(input, &codes, None)?;
                }
                _ => return Err(InflateError::BadBlockType),
            }
            if last {
                break;
            }
        }
        while input.count >= 8 {
            input.count -= 8;
            input.source.pos -= 1;
        }
        Ok(())
    }

    fn put(&mut self, at: usize, byte: u8) -> Result<(), InflateError> {
        if at >= self.capacity {
            return Err(InflateError::Undefined);
        }
        if at >= self.output.len() {
            self.output.resize(at + 1, 0);
        }
        self.output[at] = byte;
        self.checksums.add(byte);
        Ok(())
    }

    /// The block loop of core2's loader (`func_80117448`): no checks of its
    /// own, no unwinding at the end.
    fn run_core2<S: ByteSource>(&mut self, input: &mut BitInput<S>) -> Result<(), InflateError> {
        loop {
            input.overrun()?;
            self.pool.clear();
            let last = input.take(1) != 0;
            match input.take(2) {
                0 => self.stored_block(input)?,
                1 => {
                    self.fixed_block(input, None)?;
                }
                2 => {
                    let codes = self.prepare_dynamic(input)?;
                    self.dynamic_codes(input, &codes, None)?;
                }
                _ => return Err(InflateError::BadBlockType),
            }
            if last {
                return Ok(());
            }
        }
    }

    fn stored_block<S: ByteSource>(&mut self, input: &mut BitInput<S>) -> Result<(), InflateError> {
        input.skip(input.count & 7);
        let len = input.take(16) as usize;
        input.need(16);
        if len as u32 != !input.bits & 0xFFFF {
            return Err(InflateError::StoredLength);
        }
        input.skip(16);
        if self.len + len >= self.limit {
            return Err(InflateError::PastLimit);
        }
        for i in 0..len {
            let byte = input.take(8) as u8;
            input.overrun()?;
            self.put(self.len + i, byte)?;
        }
        self.len += len;
        Ok(())
    }

    fn fixed_block<S: ByteSource>(
        &mut self,
        input: &mut BitInput<S>,
        budget: Option<i32>,
    ) -> Result<Progress, InflateError> {
        let codes = self.fixed;
        let pool = std::mem::take(&mut self.fixed_pool);
        let result = self.decode_codes(input, &pool, &codes, budget);
        self.fixed_pool = pool;
        result
    }

    /// Codes of a dynamic block with the tables [`Decoder::prepare_dynamic`]
    /// built.
    fn dynamic_codes<S: ByteSource>(
        &mut self,
        input: &mut BitInput<S>,
        codes: &Codes,
        budget: Option<i32>,
    ) -> Result<Progress, InflateError> {
        let pool = std::mem::take(&mut self.pool);
        let result = self.decode_codes(input, &pool, codes, budget);
        self.pool = pool;
        result
    }

    /// The header of a dynamic block: the code lengths and the two tables.
    fn prepare_dynamic<S: ByteSource>(
        &mut self,
        input: &mut BitInput<S>,
    ) -> Result<Codes, InflateError> {
        let literals = input.take(5) as usize + 257;
        let distances = input.take(5) as usize + 1;
        let code_lengths = input.take(4) as usize + 4;
        if literals > 286 || distances > 30 {
            return Err(InflateError::TooManyCodes);
        }
        for &symbol in &CODE_LENGTH_ORDER[..code_lengths] {
            self.lengths[symbol] = input.take(3);
        }
        for &symbol in &CODE_LENGTH_ORDER[code_lengths..] {
            self.lengths[symbol] = 0;
        }
        // The original does not check this table.
        let table = build_table(
            &mut self.pool,
            &mut self.symbols,
            &self.lengths[..19],
            19,
            Coded::Nothing,
            7,
            self.pool_entries,
        )?;
        let root = table.root.ok_or(InflateError::Undefined)?;
        let total = literals + distances;
        let mut i = 0;
        let mut previous = 0;
        while i < total {
            input.overrun()?;
            input.need(table.lookup_bits);
            let entry = lookup(&self.pool, root + input.peek(table.lookup_bits) as usize)?;
            input.skip(u32::from(entry.bits));
            let (repeat, value) = match entry.value {
                length @ 0..=15 => {
                    previous = u32::from(length);
                    (1, previous)
                }
                16 => (input.take(2) as usize + 3, previous),
                17 => {
                    previous = 0;
                    (input.take(3) as usize + 3, 0)
                }
                _ => {
                    previous = 0;
                    (input.take(7) as usize + 11, 0)
                }
            };
            if entry.value >= 16 && i + repeat > total {
                return Err(InflateError::RepeatPastEnd);
            }
            self.lengths[i..i + repeat].fill(value);
            i += repeat;
        }
        let literal = build_table(
            &mut self.pool,
            &mut self.symbols,
            &self.lengths[..literals],
            257,
            Coded::Lengths,
            9,
            self.pool_entries,
        )?;
        if literal.incomplete {
            return Err(InflateError::IncompleteCode);
        }
        let distance = build_table(
            &mut self.pool,
            &mut self.symbols,
            &self.lengths[literals..total],
            0,
            Coded::Distances,
            6,
            self.pool_entries,
        )?;
        if distance.incomplete {
            return Err(InflateError::IncompleteCode);
        }
        Ok(Codes {
            literal: literal.root,
            distance: distance.root,
            literal_bits: literal.lookup_bits,
            distance_bits: distance.lookup_bits,
        })
    }

    /// Literals and matches until the end of the block (`inflate_codes`), or
    /// until the code budget of the call runs out: the core2 streamer yields
    /// after the code that finds more than `budget` codes done before it.
    /// The output size is kept at the end of the block and when yielding.
    fn decode_codes<S: ByteSource>(
        &mut self,
        input: &mut BitInput<S>,
        pool: &[Entry],
        codes: &Codes,
        budget: Option<i32>,
    ) -> Result<Progress, InflateError> {
        let mut len = self.len;
        let mut done = 0;
        loop {
            let entry = decode(input, pool, codes.literal, codes.literal_bits)?;
            match entry.op {
                OP_LITERAL => {
                    self.put(len, entry.value as u8)?;
                    len += 1;
                }
                OP_END => break,
                extra => {
                    let length = usize::from(entry.value) + input.take(u32::from(extra)) as usize;
                    let entry = decode(input, pool, codes.distance, codes.distance_bits)?;
                    let distance =
                        usize::from(entry.value) + input.take(u32::from(entry.op)) as usize;
                    if len + length >= self.limit {
                        return Err(InflateError::PastLimit);
                    }
                    let from = len.checked_sub(distance).ok_or(InflateError::Undefined)?;
                    for i in 0..length {
                        let byte = self.output[from + i];
                        self.put(len + i, byte)?;
                    }
                    len += length;
                }
            }
            if budget.is_some_and(|budget| budget < done) {
                self.len = len;
                return Ok(Progress::Yielded);
            }
            done += 1;
        }
        self.len = len;
        Ok(Progress::Done)
    }
}

/// An entry of the pool; an entry the port cannot know fails.
fn lookup(pool: &[Entry], index: usize) -> Result<Entry, InflateError> {
    match pool.get(index) {
        Some(entry) if entry.op != OP_UNWRITTEN && entry.op != OP_UNDEFINED => Ok(*entry),
        _ => Err(InflateError::Undefined),
    }
}

/// Decodes one code with a table: the root entry, then the sub-tables.
/// Returns the final entry after its bits are consumed.
fn decode<S: ByteSource>(
    input: &mut BitInput<S>,
    pool: &[Entry],
    root: Option<usize>,
    bits: u32,
) -> Result<Entry, InflateError> {
    let root = root.ok_or(InflateError::Undefined)?;
    input.overrun()?;
    input.need(bits);
    let mut entry = lookup(pool, root + input.peek(bits) as usize)?;
    while entry.op > OP_LITERAL {
        if entry.op == OP_INVALID {
            return Err(InflateError::InvalidCode);
        }
        input.skip(u32::from(entry.bits));
        let sub_bits = u32::from(entry.op - 16);
        input.need(sub_bits);
        let index = usize::from(entry.value) + input.peek(sub_bits) as usize;
        entry = lookup(pool, index)?;
    }
    input.skip(u32::from(entry.bits));
    Ok(entry)
}

/// The tables of fixed-Huffman blocks (`func_8001D1E0`): literal/length codes
/// 0 to 143 have 8 bits, 144 to 255 have 9, 256 to 279 have 7, 280 to 287
/// have 8; the 30 distance codes have 5 bits (RFC 1951 §3.2.6).
#[doc(alias = "func_8001D1E0")]
#[doc(alias = "func_80001590")]
#[doc(alias = "func_8001C1C0")]
#[doc(alias = "func_80000540")]
fn fixed_codes(pool: &mut Vec<Entry>) -> Codes {
    let mut lengths = [0u32; MAX_SYMBOLS];
    lengths[..144].fill(8);
    lengths[144..256].fill(9);
    lengths[256..280].fill(7);
    lengths[280..].fill(8);
    let mut symbols = SortedSymbols::new();
    let literal = build_table(
        pool,
        &mut symbols,
        &lengths,
        257,
        Coded::Lengths,
        7,
        UNBOUNDED,
    )
    .expect("the fixed literal/length code is complete");
    let distance = build_table(
        pool,
        &mut symbols,
        &[5; DISTANCE_CODES],
        0,
        Coded::Distances,
        5,
        UNBOUNDED,
    )
    .expect("the fixed distance code is complete");
    Codes {
        literal: literal.root,
        distance: distance.root,
        literal_bits: 7,
        distance_bits: 5,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Builds a compressed block bit by bit: the header, then DEFLATE bits.
    struct Builder {
        bytes: Vec<u8>,
        pending: u32,
        filled: u32,
    }

    impl Builder {
        fn new() -> Builder {
            Builder {
                bytes: vec![0, 0],
                pending: 0,
                filled: 0,
            }
        }

        fn bit(&mut self, bit: u32) {
            self.pending |= bit << self.filled;
            self.filled += 1;
            if self.filled == 8 {
                self.bytes.push(self.pending as u8);
                self.pending = 0;
                self.filled = 0;
            }
        }

        /// A value, lowest bit first (header fields, extra bits).
        fn bits(&mut self, value: u32, count: u32) -> &mut Builder {
            for i in 0..count {
                self.bit((value >> i) & 1);
            }
            self
        }

        /// A Huffman code, highest bit first.
        fn code(&mut self, code: u32, len: u32) -> &mut Builder {
            for i in (0..len).rev() {
                self.bit((code >> i) & 1);
            }
            self
        }

        fn block(&mut self, last: bool, kind: u32) -> &mut Builder {
            self.bits(u32::from(last), 1).bits(kind, 2)
        }

        /// A symbol of the fixed literal/length code.
        fn fixed(&mut self, symbol: u32) -> &mut Builder {
            match symbol {
                0..=143 => self.code(0x30 + symbol, 8),
                144..=255 => self.code(0x190 + symbol - 144, 9),
                256..=279 => self.code(symbol - 256, 7),
                _ => self.code(0xC0 + symbol - 280, 8),
            }
        }

        /// A match of length 3 to 10 and distance 1 to 4 in a fixed block.
        fn fixed_match(&mut self, length: u32, distance: u32) -> &mut Builder {
            self.fixed(257 + length - 3).code(distance - 1, 5)
        }

        fn align(&mut self) -> &mut Builder {
            if self.filled > 0 {
                self.bytes.push(self.pending as u8);
                self.pending = 0;
                self.filled = 0;
            }
            self
        }

        fn bytes(&mut self, bytes: &[u8]) -> &mut Builder {
            self.bytes.extend_from_slice(bytes);
            self
        }

        /// A stored block's length, its complement and its bytes.
        fn stored(&mut self, data: &[u8]) -> &mut Builder {
            let len = data.len() as u16;
            self.align()
                .bytes(&len.to_le_bytes())
                .bytes(&(!len).to_le_bytes())
                .bytes(data)
        }

        fn finish(&mut self, size: usize) -> Vec<u8> {
            self.align();
            let header = size.div_ceil(16) as u16;
            self.bytes[..2].copy_from_slice(&header.to_be_bytes());
            self.bytes.clone()
        }
    }

    fn checksums_of(bytes: &[u8]) -> Checksums {
        let mut sum = 0u32;
        let mut mix = 0u32;
        for &b in bytes {
            sum = sum.wrapping_add(u32::from(b));
            mix ^= u32::from(b) << (sum & 0x17);
        }
        Checksums { sum, mix }
    }

    fn fixed_text() -> Vec<u8> {
        b"the quick brown fox jumps over the lazy dog; ".repeat(3)
    }

    /// zlib (level 9, raw) of [`fixed_text`] behind the header: one
    /// fixed-Huffman block (own text, the same stream as the runner's test of
    /// `sd`).
    #[rustfmt::skip]
    const FIXED_STREAM: &[u8] = &[
        0x00, 0x09, 0x2B, 0xC9, 0x48, 0x55, 0x28, 0x2C, 0xCD, 0x4C, // lint: allow(data-literal) own text, zlib
        0xCE, 0x56, 0x48, 0x2A, 0xCA, 0x2F, 0xCF, 0x53, 0x48, 0xCB, // lint: allow(data-literal) own text, zlib
        0xAF, 0x50, 0xC8, 0x2A, 0xCD, 0x2D, 0x28, 0x56, 0xC8, 0x2F, // lint: allow(data-literal) own text, zlib
        0x4B, 0x2D, 0x52, 0x28, 0x01, 0x4A, 0xE7, 0x24, 0x56, 0x55, // lint: allow(data-literal) own text, zlib
        0x2A, 0xA4, 0xE4, 0xA7, 0x5B, 0x83, 0x79, 0xB4, 0x51, 0x0C, // lint: allow(data-literal) own text, zlib
        0x00, // lint: allow(data-literal) own text, zlib
    ];

    #[test]
    fn the_tables_follow_rfc_1951() {
        assert_eq!(LENGTH_BASE[0], 3);
        assert_eq!(LENGTH_BASE[8], 11);
        assert_eq!(LENGTH_BASE[27], 227);
        assert_eq!(LENGTH_BASE[28], 258);
        assert_eq!(LENGTH_EXTRA_BITS[7], 0);
        assert_eq!(LENGTH_EXTRA_BITS[8], 1);
        assert_eq!(LENGTH_EXTRA_BITS[27], 5);
        assert_eq!(LENGTH_EXTRA_BITS[28], 0);
        assert_eq!(DISTANCE_BASE[4], 5);
        assert_eq!(DISTANCE_BASE[29], 24577);
        assert_eq!(DISTANCE_EXTRA_BITS[3], 0);
        assert_eq!(DISTANCE_EXTRA_BITS[29], 13);
        assert_eq!(low_bits(0), 0);
        assert_eq!(low_bits(16), 0xFFFF);
    }

    #[test]
    fn a_fixed_block_from_zlib_inflates() {
        let inflated = inflate(FIXED_STREAM, NO_LIMIT).unwrap();
        assert_eq!(inflated.data(), fixed_text());
        assert_eq!(inflated.written(), fixed_text());
        assert_eq!(inflated.input_len(), FIXED_STREAM.len());
        assert_eq!(inflated.checksums(), checksums_of(&fixed_text()));
        assert_eq!(inflated.aligned_len(), 144);
        assert!(inflated.len() <= inflated_size(FIXED_STREAM));
    }

    #[test]
    fn a_dynamic_block_inflates() {
        // A one-bit literal/length code: 256 (end of block) is "0"; the
        // unused "1" decodes as the symbol the code-length table left in the
        // sorted list (0: the code-length symbols sorted were 18, 0, 1).
        let mut s = Builder::new();
        s.block(true, 2).bits(0, 5).bits(0, 5).bits(14, 4);
        for symbol in &CODE_LENGTH_ORDER[..18] {
            let len = match symbol {
                18 => 1,
                0 | 1 => 2,
                _ => 0,
            };
            s.bits(len, 3);
        }
        // Code-length codes: 18 is "0", 0 is "10", 1 is "11".
        s.code(0, 1).bits(127, 7); // 138 zeros
        s.code(0, 1).bits(107, 7); // 118 zeros: 256 so far
        s.code(0b11, 2); // symbol 256 has length 1
        s.code(0b10, 2); // the one distance code has length 0
        s.code(1, 1).code(1, 1).code(0, 1);
        let stream = s.finish(2);
        let inflated = inflate(&stream, NO_LIMIT).unwrap();
        assert_eq!(inflated.data(), [0, 0]);
        assert_eq!(inflated.input_len(), stream.len());
    }

    #[test]
    fn a_stored_block_copies_its_bytes() {
        let stream = Builder::new()
            .block(true, 0)
            .stored(b"stored bytes")
            .finish(12);
        let inflated = inflate(&stream, NO_LIMIT).unwrap();
        assert_eq!(inflated.data(), b"stored bytes");
        assert_eq!(inflated.input_len(), stream.len());
        assert_eq!(inflated.checksums(), checksums_of(b"stored bytes"));
    }

    #[test]
    fn matches_copy_earlier_output_and_may_overlap() {
        let stream = Builder::new()
            .block(true, 1)
            .fixed(u32::from(b'a'))
            .fixed(u32::from(b'b'))
            .fixed_match(7, 2)
            .fixed(256)
            .finish(9);
        let inflated = inflate(&stream, NO_LIMIT).unwrap();
        assert_eq!(inflated.data(), b"ababababa");
    }

    #[test]
    fn block_type_3_fails() {
        let stream = Builder::new().block(true, 3).finish(0);
        assert_eq!(
            inflate(&stream, NO_LIMIT).unwrap_err().error,
            InflateError::BadBlockType
        );
    }

    #[test]
    fn a_stored_length_must_match_its_complement() {
        let mut s = Builder::new();
        s.block(true, 0)
            .align()
            .bytes(&[5, 0, 0xFA, 0xFE])
            .bytes(b"abcde");
        let stream = s.finish(5);
        assert_eq!(
            inflate(&stream, NO_LIMIT).unwrap_err().error,
            InflateError::StoredLength
        );
    }

    #[test]
    fn a_stored_block_must_end_below_the_limit() {
        let stream = Builder::new().block(true, 0).stored(b"abcde").finish(5);
        assert_eq!(
            inflate(&stream, 5).unwrap_err().error,
            InflateError::PastLimit
        );
        assert_eq!(inflate(&stream, 6).unwrap().data(), b"abcde");
    }

    #[test]
    fn literals_are_written_past_the_limit_matches_stop_the_block() {
        let literals = Builder::new()
            .block(true, 1)
            .fixed(u32::from(b'a'))
            .fixed(u32::from(b'b'))
            .fixed(u32::from(b'c'))
            .fixed(256)
            .finish(3);
        assert_eq!(inflate(&literals, 1).unwrap().data(), b"abc");
        let with_match = Builder::new()
            .block(true, 1)
            .fixed(u32::from(b'a'))
            .fixed(u32::from(b'b'))
            .fixed(u32::from(b'c'))
            .fixed_match(3, 3)
            .fixed(256)
            .finish(6);
        // In a fixed block the error is ignored: the output size stays at
        // the block's start, the literals before it stay written.
        let stopped = inflate(&with_match, 6).unwrap();
        assert_eq!(stopped.len(), 0);
        assert_eq!(stopped.written(), b"abc");
        assert_eq!(stopped.checksums(), checksums_of(b"abc"));
        assert_eq!(inflate(&with_match, 7).unwrap().data(), b"abcabc");
    }

    /// A dynamic block (last) with a small complete code: literals a, b, c
    /// have 2 bits ("00", "01", "10"), the end of the block 256 and the length
    /// code 257 (length 3) have 3 bits ("110", "111"); distance codes 0 and 2
    /// (distance 3) have 1 bit ("0", "1").
    fn dynamic_abc(s: &mut Builder) {
        // 258 literal/length codes, 3 distance codes, 18 code-length codes.
        s.block(true, 2).bits(1, 5).bits(2, 5).bits(14, 4);
        // Code-length codes: 18 has 1 bit ("0"); 0, 1, 2, 3 have 3 bits
        // ("100", "101", "110", "111").
        for symbol in &CODE_LENGTH_ORDER[..18] {
            let len = match symbol {
                18 => 1,
                0..=3 => 3,
                _ => 0,
            };
            s.bits(len, 3);
        }
        s.code(0, 1).bits(97 - 11, 7); // 0 to 96: no code
        s.code(0b110, 3).code(0b110, 3).code(0b110, 3); // a, b, c: 2 bits
        s.code(0, 1).bits(138 - 11, 7).code(0, 1).bits(18 - 11, 7); // 100 to 255
        s.code(0b111, 3).code(0b111, 3); // 256, 257: 3 bits
        s.code(0b101, 3).code(0b100, 3).code(0b101, 3); // distances 1, 0, 1
    }

    #[test]
    fn a_match_past_the_limit_fails_in_a_dynamic_block() {
        let mut s = Builder::new();
        dynamic_abc(&mut s);
        s.code(0b00, 2).code(0b01, 2).code(0b10, 2);
        s.code(0b111, 3).code(1, 1).code(0b110, 3);
        let stream = s.finish(6);
        let failure = inflate(&stream, 6).unwrap_err();
        assert_eq!(failure.error, InflateError::PastLimit);
        assert_eq!(failure.written, b"abc");
        assert_eq!(failure.checksums, checksums_of(b"abc"));
        let inflated = inflate(&stream, 7).unwrap();
        assert_eq!(inflated.data(), b"abcabc");
        assert_eq!(inflated.input_len(), stream.len());
    }

    #[test]
    fn a_distance_before_the_output_start_is_undefined() {
        let stream = Builder::new()
            .block(true, 1)
            .fixed(u32::from(b'a'))
            .fixed_match(3, 2)
            .fixed(256)
            .finish(4);
        assert_eq!(
            inflate(&stream, NO_LIMIT).unwrap_err().error,
            InflateError::Undefined
        );
    }

    #[test]
    fn an_error_in_a_fixed_block_is_ignored() {
        // Code 287 is unused space. Its first 7 bits lead to a sub-table,
        // whose entry for the last bit is invalid: the block stops with that
        // bit (1) unread, and it becomes the "last" bit of the next block
        // header; then "fixed", literal 1 and the end of the block.
        let stream = Builder::new()
            .block(false, 1)
            .fixed(u32::from(b'a'))
            .fixed(u32::from(b'b'))
            .fixed(u32::from(b'c'))
            .fixed(287)
            .bits(1, 2)
            .fixed(1)
            .fixed(256)
            .finish(1);
        let inflated = inflate(&stream, NO_LIMIT).unwrap();
        assert_eq!(inflated.data(), [1]);
        assert_eq!(inflated.written(), [1, b'b', b'c']);
        assert_eq!(inflated.checksums(), checksums_of(&[b'a', b'b', b'c', 1]));
    }

    #[test]
    fn too_many_literal_codes_fail() {
        let stream = Builder::new()
            .block(true, 2)
            .bits(30, 5)
            .bits(0, 5)
            .bits(0, 4)
            .finish(0);
        assert_eq!(
            inflate(&stream, NO_LIMIT).unwrap_err().error,
            InflateError::TooManyCodes
        );
    }

    #[test]
    fn a_repeat_past_the_end_fails() {
        let mut s = Builder::new();
        s.block(true, 2).bits(0, 5).bits(0, 5).bits(0, 4);
        // Code-length codes 16, 17, 18, 0: 18 and 0 have one bit.
        s.bits(0, 3).bits(0, 3).bits(1, 3).bits(1, 3);
        // 0 is "0", 18 is "1": 138 zeros, then 138 more of 258.
        s.code(1, 1).bits(127, 7).code(1, 1).bits(127, 7);
        let stream = s.finish(0);
        assert_eq!(
            inflate(&stream, NO_LIMIT).unwrap_err().error,
            InflateError::RepeatPastEnd
        );
    }

    #[test]
    fn an_incomplete_literal_code_fails() {
        let mut s = Builder::new();
        s.block(true, 2).bits(0, 5).bits(0, 5).bits(12, 4);
        for symbol in &CODE_LENGTH_ORDER[..16] {
            let len = match symbol {
                18 => 1,
                0 | 2 => 2,
                _ => 0,
            };
            s.bits(len, 3);
        }
        // 18 is "0", 0 is "10", 2 is "11": 256 zeros, length 2 for 256, and
        // length 0 for the distance code.
        s.code(0, 1)
            .bits(127, 7)
            .code(0, 1)
            .bits(107, 7)
            .code(0b11, 2)
            .code(0b10, 2);
        let stream = s.finish(0);
        assert_eq!(
            inflate(&stream, NO_LIMIT).unwrap_err().error,
            InflateError::IncompleteCode
        );
    }

    /// A ROM with `stream` at offset 0x40 and room for the chunk reads
    /// after it.
    fn rom_with(stream: &[u8]) -> Vec<u8> {
        let mut rom = vec![0xA5; 0x40];
        rom.extend_from_slice(stream);
        rom.resize(rom.len() + 2 * STREAM_CHUNK, 0x5A);
        rom
    }

    /// Runs a stream to its end as the cache does; returns the output and
    /// the number of calls of `decode_step`.
    fn stream_all(rom: &[u8], budget: i16) -> (Vec<u8>, usize) {
        let rom = crate::read::RomImage(rom);
        let mut stream = Stream::start(&rom, 0x40);
        let mut steps = 0;
        loop {
            match stream.block_header(&rom).unwrap() {
                Block::Stored => stream.stored_block(&rom).unwrap(),
                Block::Fixed => stream.fixed_block(&rom).unwrap(),
                Block::Dynamic => {
                    stream.prepare_dynamic(&rom).unwrap();
                    loop {
                        steps += 1;
                        if !stream.decode_step(&rom, budget).unwrap() {
                            break;
                        }
                    }
                }
            }
            if stream.is_last() {
                break;
            }
        }
        (stream.into_output(), steps)
    }

    fn three_blocks() -> Vec<u8> {
        let mut s = Builder::new();
        s.block(false, 0).stored(b"first ").block(false, 1);
        s.fixed(u32::from(b'a'))
            .fixed(u32::from(b'b'))
            .fixed(u32::from(b'c'))
            .fixed_match(5, 3)
            .fixed(256);
        dynamic_abc(&mut s);
        s.code(0b00, 2).code(0b111, 3).code(1, 1).code(0b110, 3);
        s.finish(18)
    }

    #[test]
    fn a_stream_inflates_as_the_whole_inflate() {
        let stream = three_blocks();
        let whole = inflate(&stream, NO_LIMIT).unwrap();
        let (output, steps) = stream_all(&rom_with(&stream), STREAM_CODE_BUDGET);
        assert_eq!(output, whole.data());
        assert_eq!(steps, 1);
    }

    #[test]
    fn a_step_yields_after_the_budget_plus_two_codes() {
        let mut s = Builder::new();
        dynamic_abc(&mut s);
        for _ in 0..10 {
            s.code(0b00, 2);
        }
        s.code(0b110, 3);
        let stream = s.finish(10);
        let rom = rom_with(&stream);
        let image = crate::read::RomImage(&rom);
        let mut stream = Stream::start(&image, 0x40);
        assert_eq!(stream.inflated_size(), 16);
        assert_eq!(stream.block_header(&image), Ok(Block::Dynamic));
        assert!(stream.is_last());
        stream.prepare_dynamic(&image).unwrap();
        // Budget 2: four codes a call; the end of the block does not count.
        assert_eq!(stream.decode_step(&image, 2), Ok(true));
        assert_eq!(stream.written(), b"aaaa");
        assert_eq!(stream.decode_step(&image, 2), Ok(true));
        assert_eq!(stream.written().len(), 8);
        assert_eq!(stream.decode_step(&image, 2), Ok(false));
        assert_eq!(stream.written(), b"aaaaaaaaaa");
    }

    #[test]
    fn a_stream_reads_the_next_chunk_when_one_ends() {
        let data: Vec<u8> = (0..0x2000u32).map(|i| (i * 7) as u8).collect();
        let mut s = Builder::new();
        s.block(true, 0).stored(&data);
        let stream = s.finish(data.len());
        let rom = rom_with(&stream);
        let image = crate::read::RomImage(&rom);
        let mut stream = Stream::start(&image, 0x40);
        assert_eq!(stream.position().cursor, 2);
        assert_eq!(stream.position().next_chunk, 0x40 + STREAM_CHUNK as u32);
        assert_eq!(stream.block_header(&image), Ok(Block::Stored));
        stream.stored_block(&image).unwrap();
        assert_eq!(stream.position().next_chunk, 0x40 + 2 * STREAM_CHUNK as u32);
        assert_eq!(stream.into_output(), data);
    }

    #[test]
    fn a_stream_does_not_write_past_its_buffer() {
        // The header announces 16 bytes, the block holds 17.
        let mut s = Builder::new();
        s.block(true, 0).stored(&[1; 17]);
        let stream = s.finish(16);
        let rom = rom_with(&stream);
        let image = crate::read::RomImage(&rom);
        let mut stream = Stream::start(&image, 0x40);
        stream.block_header(&image).unwrap();
        assert_eq!(stream.stored_block(&image), Err(InflateError::Undefined));
    }

    /// A ROM that counts its reads.
    struct CountedRom<'a>(crate::read::RomImage<'a>, std::cell::Cell<usize>);

    impl RomSource for CountedRom<'_> {
        fn read(&self, offset: u32, dst: &mut [u8]) {
            self.1.set(self.1.get() + 1);
            self.0.read(offset, dst);
        }
    }

    #[test]
    fn load_inflates_as_the_whole_inflate() {
        let stream = three_blocks();
        let rom = rom_with(&stream);
        let mut reads = AsyncRomReads::new();
        let output = load(
            &crate::read::RomImage(&rom),
            &mut reads,
            0x40,
            stream.len() as u32,
        );
        assert_eq!(output.unwrap(), inflate(&stream, NO_LIMIT).unwrap().data());
        assert_eq!(reads.pending(), 0);
    }

    #[test]
    fn load_reads_the_halves_of_its_buffer_in_turn() {
        // 0x1900 stored bytes: four reads of 0x800 and one of the rest, the
        // buffer wraps once.
        let data: Vec<u8> = (0..0x1900u32).map(|i| (i * 13) as u8).collect();
        let mut s = Builder::new();
        s.block(true, 0).stored(&data);
        let stream = s.finish(data.len());
        let rom = rom_with(&stream);
        let counted = CountedRom(crate::read::RomImage(&rom), Default::default());
        let mut reads = AsyncRomReads::new();
        let output = load(&counted, &mut reads, 0x40, stream.len() as u32).unwrap();
        assert_eq!(output, data);
        assert_eq!(counted.1.get(), stream.len().div_ceil(LOAD_HALF));
        assert_eq!(reads.pending(), 0);
    }

    /// Two dynamic blocks. The first leaves the symbol list sorted as 0 to 29
    /// (its distance code has 30 codes: 0 and 1 of 4 bits, the rest of 5). The
    /// second has an incomplete code-length code, 18 of 1 bit and 0 of 7 bits:
    /// the other 63 codes of 7 bits take the leftover symbols 2 to 18 of the
    /// list, then unused code space, whose entries take the value of the entry
    /// before them (18). Codes in that space (7-bit code 82) are read as 18, a run
    /// of zeros. Output: `a`, 253, 254.
    fn reused_value_stream(s: &mut Builder) -> Vec<u8> {
        // Block 1: literal/length code 'a' and 256 of 1 bit; 30 distance codes.
        s.block(false, 2).bits(0, 5).bits(29, 5).bits(14, 4);
        for symbol in &CODE_LENGTH_ORDER[..18] {
            let len = match symbol {
                1 | 4 | 5 | 18 => 2,
                _ => 0,
            };
            s.bits(len, 3);
        }
        // Code-length codes: 1 is 00, 4 is 01, 5 is 10, 18 is 11.
        s.code(0b11, 2).bits(97 - 11, 7); // 0 to 96: no code
        s.code(0b00, 2); // 'a': 1 bit
        s.code(0b11, 2)
            .bits(138 - 11, 7)
            .code(0b11, 2)
            .bits(20 - 11, 7); // 98 to 255
        s.code(0b00, 2); // 256: 1 bit
        s.code(0b01, 2).code(0b01, 2); // distances 0 and 1: 4 bits
        for _ in 0..28 {
            s.code(0b10, 2); // distances 2 to 29: 5 bits
        }
        s.code(0, 1).code(1, 1); // 'a', end of block
        // Block 2 (last): 257 literal/length codes, 1 distance code, 4
        // code-length codes (16, 17, 18, 0) of 0, 0, 1 and 7 bits.
        s.block(true, 2).bits(0, 5).bits(0, 5).bits(0, 4);
        s.bits(0, 3).bits(0, 3).bits(1, 3).bits(7, 3);
        s.code(82, 7).bits(127, 7); // unused space, read as 18: 138 zeros
        s.code(82, 7).bits(104, 7); // again: 115 zeros, 253 so far
        s.code(65, 7); // leftover symbol 2: length 2 for 253
        s.code(79, 7).bits(0, 2); // leftover 16: the length 3 more times (254 to 256)
        s.code(64, 7); // symbol 0: the one distance code has no length
        // Literal/length codes of 2 bits: 253 is 00, 254 is 01, 256 is 11.
        s.code(0b00, 2).code(0b01, 2).code(0b11, 2);
        s.finish(3)
    }

    #[test]
    fn unused_space_of_the_code_length_code_reuses_the_entry_before_it() {
        let stream = reused_value_stream(&mut Builder::new());
        let inflated = inflate(&stream, NO_LIMIT).unwrap();
        assert_eq!(inflated.data(), [b'a', 253, 254]);
        assert_eq!(inflated.input_len(), stream.len());
    }

    #[test]
    fn load_waits_for_the_reads_it_started() {
        // Padding after the stream: the loader starts the read of the second
        // half and never enters it; it waits for the read at the end.
        let mut stream = three_blocks();
        stream.resize(0x910, 0);
        let rom = rom_with(&stream);
        let mut reads = AsyncRomReads::new();
        let output = load(
            &crate::read::RomImage(&rom),
            &mut reads,
            0x40,
            stream.len() as u32,
        );
        assert_eq!(output.unwrap(), inflate(&stream, NO_LIMIT).unwrap().data());
        assert_eq!(reads.pending(), 0);
    }

    #[test]
    fn the_header_gives_the_size_in_units_of_16() {
        assert_eq!(inflated_size(&[0x01, 0x02]), 0x1020);
    }
}
