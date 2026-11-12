//! Instrument table and wave-record cache of the sound engine.
//!
//! Ported from `core2/1EC2350.c` (decomp `dd255b2`): the second half of that
//! translation unit, 17 functions. The first half is the sprite-frame animator
//! (`bt_render::sprite`); `func_800E8E70`, the blocking ROM read the cache
//! uses, is [`bt_rom::read::RomSource::read`]. The 17 functions are the
//! methods of [`SoundBanks`] and [`WaveRecord::loop_descriptor_offset`]: 15
//! items, because three originals are one method (see the table).
//!
//! # What the original does
//!
//! The sound data of the game sits in two blobs of the cartridge, which the
//! linker names `unknown2` and `unknown3`. `unknown2` is a table of
//! *instruments* followed by *wave records*; `unknown3` holds the samples.
//!
//! * The table starts with an 8-byte header whose first halfword is the number
//!   of instruments. Then come the 18-byte instrument entries. The wave
//!   records follow at the next multiple of four after the entries; each is
//!   [`WAVE_RECORD_SIZE`] bytes. The waves of all instruments are numbered
//!   one after the other (an instrument's *first wave index* is the sum of the
//!   wave counts of the instruments before it).
//! * At start-up the game reads the header and every instrument entry into
//!   RAM ([`SoundBanks::init`]) and builds the first-wave-index table.
//! * Wave records are read on demand, because RAM is small. The cache has 79
//!   slots in two pools; a lookup table maps a flat wave index and a pool to
//!   the slot that holds it. A slot has a reference count (the sound players
//!   hold waves while a voice uses them), the frame it was last asked for, and
//!   the instrument and wave it holds. A full pool first evicts the slots that
//!   nobody holds and nobody asked for since a given number of frames
//!   ([`SoundBanks::evict_older_than`]); the game does that every frame with
//!   200 frames ([`SoundBanks::evict_idle`]).
//! * A read goes through two PI handles, one per pool. A record read is staged
//!   in a scratch area, copied to its slot, and the pointer to the samples in
//!   it (an offset into `unknown3`) is turned into a cartridge address.
//!
//! The pool of sound effects (`func_800E9320`, used by the sound player of
//! core1) and the pool of the sequence player's instruments (`func_800E9300`)
//! are told apart by their callers. The mapping lists the meaning of the two
//! pools as an open question; the names [`Pool::SoundEffects`] and
//! [`Pool::Sequences`] follow the callers.
//!
//! # Shape of the port
//!
//! The state is one owned value, [`SoundBanks`], whose fields are the
//! original's globals (R-4.1). The ROM is read through a
//! [`RomSource`], and the frame counter comes from [`FrameCounter`]
//! (`bt_core::time`); both are parameters of the methods that need them, so
//! the value owns no ROM. The cache is kept, although RAM is no longer small,
//! because it is behaviour: which wave a caller gets depends on the pool's
//! counters, ages and reference counts (a pool that is full hands out another
//! wave than the one asked for, see the findings), and D-23 keeps what the
//! game can see.
//!
//! | Original | Rust |
//! |---|---|
//! | `func_800E9574` | [`SoundBanks::init`] |
//! | `func_800E94E4` | [`SoundBanks::reset_cache`] |
//! | `func_800E93CC` | [`SoundBanks::read_table_header`] |
//! | `func_800E9438` | [`SoundBanks::load_instruments`] |
//! | `func_800E9340` | [`SoundBanks::load_instrument`] |
//! | `func_800E9048` | [`SoundBanks::instrument_count`] |
//! | `func_800E9054` | [`SoundBanks::instrument_wave_count`] |
//! | `func_800E93AC` | [`SoundBanks::instrument`] |
//! | `func_800E90D8`, `func_800E9300`, `func_800E9320` | [`SoundBanks::wave`] |
//! | `func_800E8F8C` | [`SoundBanks::load_wave_record`] |
//! | `func_800E9070`, `func_800E90A4` | [`SoundBanks::retain_wave`], [`SoundBanks::release_wave`] |
//! | `func_800E95AC`, `func_800E96B0` | [`SoundBanks::evict_older_than`], [`SoundBanks::evict_idle`] |
//! | `func_800E8F68` | [`WaveRecord::loop_descriptor_offset`] |
//!
//! # Equivalence decisions
//!
//! * **The fields are public.** [`SoundBanks`] is the original's state
//!   without behaviour of its own beyond the methods; the oracle test builds
//!   it from the original's memory and compares the result field by field.
//! * **One block of RAM is several fields.** The original keeps the cache in
//!   one block (`D_8012D690`): the per-slot arrays, the staging area, the
//!   wave slots, the header and entries of the instrument table behind them,
//!   and the two pool counters at the end (`D_80132558`, which the reset
//!   function sees as a static of its own). The port has one field for each
//!   part, except that the four per-slot arrays and the wave slots are one
//!   array of [`CacheSlot`]s. The wave slots and the table do not overlap in
//!   use: slot 79 would lie on top of the header, and the pools never hand it
//!   out (see the findings), so [`WAVE_SLOTS`] is 79.
//! * **Wave records are bytes.** [`WaveRecord`] keeps the 0xD8 bytes of a
//!   record as the game's sound engine will read them (`bt_audio`); only the
//!   fields this module uses have accessors. The one the cache changes, the
//!   sample address, is stored as the cartridge address the original
//!   computes (offset plus [`SAMPLE_DATA_ROM`], a wrapping add).
//! * **Staging and the two PI handles disappear.** The original reads a wave
//!   record or an instrument into a scratch buffer and copies it to its
//!   place; the port reads into the place. The scratch buffer is read by no
//!   other function of the game (assumption A: `D_8012D960` has no other
//!   reference in the decomp). The pool argument of the original's read
//!   chooses the PI handle and message queue; the port has one ROM
//!   ([`RomSource`], and `bt_rom::read`'s equivalence argument), so the methods
//!   that read take no pool for it.
//! * **The heap block of the instrument loader goes.** `func_800E9438`
//!   allocates 0x12 bytes, reads each instrument into them, copies it to the
//!   table, and frees them. The port reads into the table (D-20).
//! * **Linker symbols are constants.** The table's cartridge offset
//!   ([`INSTRUMENT_TABLE_ROM`]) and the samples' ([`SAMPLE_DATA_ROM`]) are
//!   the linker symbols `unknown2_ROM_START` and `unknown3_ROM_START`. The
//!   decomp's build lists them in its map file (`__romPos`); the runner's
//!   image does not. They are layout constants of the supported ROM (R-1.4),
//!   not ROM content. The oracle test compares them through the log of the
//!   ROM reads (assumption A).
//! * **The pool limits are data.** The slot range of each pool is
//!   initialised data in the original (`D_80123514`, `D_8012351C`), indexed
//!   by the pool at run time, so it is ROM content (R-1.10): [`PoolLimits`]
//!   is built from the words read from the core2 data segment at start-up
//!   and handed to [`SoundBanks::new`], like the sine table (D-18). The
//!   oracle test builds it from the build's words; the tests here use
//!   made-up limits. (Decided by the author on 2026-11-10; the port had
//!   named constants before.)
//! * **Empty markers.** The original marks an empty slot with an instrument
//!   of `-1` ([`EMPTY_INSTRUMENT`]) and an unused map entry with `0xFF`; both
//!   are `None` here ([`CacheSlot::instrument`], [`SoundBanks::slot_of`]).
//!   An emptied slot keeps its wave number. No instrument the cache stores
//!   has the halfword -1: such a number is outside the instrument table, and
//!   the lookup stops before it is stored.
//! * **Typed indices.** A slot is a [`WaveSlot`], a pool a [`Pool`], and the
//!   pointer to a wave record that the original hands out is a [`WaveSlot`].
//!   The functions that took such a pointer and turned it back into a slot
//!   (`func_800E9070`, `func_800E90A4`) take the slot.
//! * **Counters wrap as the original's types.** A reference count is a byte;
//!   the pool counters are `int`s.
//! * **An unused parameter.** `func_800E9070` and `func_800E90A4` have a
//!   second parameter that nothing reads; the callers pass 0 or 1. The port
//!   has none.
//! * **Return values the C leaves in the register.** `func_800E9300` and
//!   `func_800E9320` are declared `void` but end with a call whose result
//!   stays in `$v0`; their callers use it as the pointer to the wave record.
//!   [`SoundBanks::wave`] returns it. `func_800E9574` (declared `int`) and
//!   `func_800E96B0` have no `return` and their callers ignore the register:
//!   the port returns nothing.
//! * **Out-of-range indices.** The original indexes its arrays unchecked: an
//!   instrument number or wave number outside the table reads or writes
//!   whatever lies there. The callers keep to the tables: the sequence player
//!   tests a program number against the instrument count before it stores it
//!   (`core1/1E39CE0.c`) and searches the waves of an instrument between 0 and
//!   its wave count (`core1/1E411A0.c`); the sound player passes sound ids
//!   from the game. The supported ROM fits the capacities (a test runs
//!   [`SoundBanks::init`] on it and checks them). The port indexes with the
//!   bounds check and panics.

//! * **Functions without a caller.** `func_800E8F68` has no caller anywhere
//!   in the game (decomp `dd255b2`). It is ported and verified like the
//!   others; its doc comment says so. The other functions the decomp lists
//!   without a caller (`func_800E8F8C`, `func_800E9340`, `func_800E93CC`,
//!   `func_800E9438`, `func_800E94E4`, `func_800E95AC`, `func_800E90D8`) are
//!   called by functions of this unit.
//!
//! # Findings
//!
//! See `reports/porting/bt_assets/sound.md`.

use bt_core::time::FrameCounter;
use bt_rom::read::RomSource;

/// Bytes of one wave record (`unknown2`, after the instrument entries).
pub const WAVE_RECORD_SIZE: usize = 0xD8;
/// Bytes of one instrument entry.
pub const INSTRUMENT_ENTRY_SIZE: usize = 18;
/// Bytes of the table header.
pub const TABLE_HEADER_SIZE: usize = 8;
/// Capacity of the instrument table in RAM (R-4.11): the room between the
/// header and the pool counters. [`SoundBanks::load_instruments`] panics for a
/// larger table; the original would write over the counters.
pub const INSTRUMENT_CAPACITY: usize = 120;
/// Capacity of the lookup table from a flat wave index to a cache slot
/// (R-4.11). A wave index outside it panics; the original would read the
/// variables behind the table.
pub const WAVE_INDEX_CAPACITY: usize = 940;
/// Slots of the wave cache, over both pools.
pub const WAVE_SLOTS: usize = 79;
/// Pools of the wave cache.
pub const POOL_COUNT: usize = 2;
/// The original's instrument number of a slot that holds no wave
/// ([`CacheSlot::instrument_word`]).
pub const EMPTY_INSTRUMENT: i16 = -1;
/// Frames without a request after which [`SoundBanks::evict_idle`] drops an
/// unreferenced wave.
pub const IDLE_FRAMES_BEFORE_EVICTION: u32 = 200;

/// Cartridge offset of the instrument table (`unknown2_ROM_START`).
pub const INSTRUMENT_TABLE_ROM: u32 = 0x01A1_4580;
/// Cartridge offset of the sample data (`unknown3_ROM_START`), which the
/// sample addresses of the wave records are relative to.
pub const SAMPLE_DATA_ROM: u32 = 0x01A4_6560;

/// Message of the panic of [`SoundBanks::wave`] when a pool that reports free
/// room has no free slot (see the findings).
pub const NO_FREE_SLOT: &str = "wave pool reports free room but has no free slot";

/// One of the two pools of the wave cache.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[doc(alias = "pool")]
pub enum Pool {
    /// Pool 0: the sound effects of the sound player (`func_800E9320`).
    SoundEffects = 0,
    /// Pool 1: the waves of the sequence player's instruments
    /// (`func_800E9300`).
    Sequences = 1,
}

impl Pool {
    /// The pool of the original's `pool` argument (0 or 1).
    pub const fn from_index(index: i32) -> Option<Pool> {
        match index {
            0 => Some(Pool::SoundEffects),
            1 => Some(Pool::Sequences),
            _ => None,
        }
    }

    /// The pool's number in the original.
    pub const fn index(self) -> usize {
        self as usize
    }
}

/// The slots each pool owns: initialised data of the original
/// (`D_8012351C`, the first slot per pool, and `D_80123514`, the end per
/// pool), which the code indexes at run time (R-1.10). The words are read
/// from the core2 data segment of the ROM at start-up, like the sine table
/// (D-18); their values never appear in the repository.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[doc(alias = "D_80123514")]
#[doc(alias = "D_8012351C")]
pub struct PoolLimits {
    first: [usize; POOL_COUNT],
    end: [usize; POOL_COUNT],
}

/// Why words are not pool limits.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PoolLimitsError {
    /// The pool whose range is wrong.
    pub pool: usize,
    /// Its first slot and its end, as read.
    pub first: i32,
    pub end: i32,
}

impl std::fmt::Display for PoolLimitsError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "pool {}: slots {}..{} do not lie in the {WAVE_SLOTS} slots of the cache",
            self.pool, self.first, self.end
        )
    }
}

impl std::error::Error for PoolLimitsError {}

impl PoolLimits {
    /// The limits from the words of the original's two arrays, by pool
    /// (`first` = `D_8012351C`, `end` = `D_80123514`), as signed words.
    ///
    /// # Errors
    ///
    /// If a pool's range does not lie inside the [`WAVE_SLOTS`] slots
    /// (`0 <= first <= end <= WAVE_SLOTS`). The original checks nothing; the
    /// port refuses data it could not index.
    pub fn from_words(
        first: [i32; POOL_COUNT],
        end: [i32; POOL_COUNT],
    ) -> Result<PoolLimits, PoolLimitsError> {
        let mut limits = PoolLimits {
            first: [0; POOL_COUNT],
            end: [0; POOL_COUNT],
        };
        for (pool, (&f, &e)) in first.iter().zip(&end).enumerate() {
            let error = PoolLimitsError {
                pool,
                first: f,
                end: e,
            };
            let (start, stop) = match (usize::try_from(f), usize::try_from(e)) {
                (Ok(start), Ok(stop)) if start <= stop && stop <= WAVE_SLOTS => (start, stop),
                _ => return Err(error),
            };
            limits.first[pool] = start;
            limits.end[pool] = stop;
        }
        Ok(limits)
    }

    /// The slots `pool` owns, first to last: `D_8012351C[pool]` up to
    /// `D_80123514[pool]` (exclusive).
    pub fn slots(&self, pool: Pool) -> std::ops::Range<usize> {
        self.first[pool.index()]..self.end[pool.index()]
    }

    /// The number of slots of `pool`.
    pub fn capacity(&self, pool: Pool) -> i32 {
        let slots = self.slots(pool);
        (slots.end - slots.start) as i32
    }
}

/// A slot of the wave cache: the pointer to a cached wave record that the
/// original hands out.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct WaveSlot(u8);

impl WaveSlot {
    /// The slot with this index, if the cache has it.
    pub const fn new(index: usize) -> Option<WaveSlot> {
        if index < WAVE_SLOTS {
            Some(WaveSlot(index as u8))
        } else {
            None
        }
    }

    /// The slot's index.
    pub const fn index(self) -> usize {
        self.0 as usize
    }
}

/// One wave record, as it lies in the cache: [`WAVE_RECORD_SIZE`] bytes, big-endian.
///
/// Only the fields this module reads have accessors; the rest is for the
/// audio engine.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WaveRecord([u8; WAVE_RECORD_SIZE]);

impl Default for WaveRecord {
    fn default() -> WaveRecord {
        WaveRecord([0; WAVE_RECORD_SIZE])
    }
}

impl WaveRecord {
    /// The record with these bytes.
    pub const fn from_bytes(bytes: [u8; WAVE_RECORD_SIZE]) -> WaveRecord {
        WaveRecord(bytes)
    }

    /// The record's bytes.
    pub const fn as_bytes(&self) -> &[u8; WAVE_RECORD_SIZE] {
        &self.0
    }

    /// The address of the sample data. In the ROM it is an offset into
    /// `unknown3`; once the cache has loaded the record it is the cartridge
    /// address ([`SAMPLE_DATA_ROM`] added).
    pub fn sample_address(&self) -> u32 {
        u32::from_be_bytes([self.0[0x18], self.0[0x19], self.0[0x1A], self.0[0x1B]])
    }

    fn set_sample_address(&mut self, address: u32) {
        self.0[0x18..0x1C].copy_from_slice(&address.to_be_bytes());
    }

    /// The offset of the descriptor at +0x20 (two words), if its two words
    /// differ; `None` if they are equal. The mapping guesses a loop-point
    /// check (the descriptor would be a loop start and end); that is open.
    ///
    /// No caller in the game (decomp `dd255b2`).
    #[doc(alias = "func_800E8F68")]
    pub fn loop_descriptor_offset(&self) -> Option<usize> {
        const DESCRIPTOR: usize = 0x20;
        if self.0[DESCRIPTOR..DESCRIPTOR + 4] != self.0[DESCRIPTOR + 4..DESCRIPTOR + 8] {
            Some(DESCRIPTOR)
        } else {
            None
        }
    }
}

/// One instrument entry of the table: [`INSTRUMENT_ENTRY_SIZE`] bytes, big-endian.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Instrument([u8; INSTRUMENT_ENTRY_SIZE]);

impl Instrument {
    /// The entry with these bytes.
    pub const fn from_bytes(bytes: [u8; INSTRUMENT_ENTRY_SIZE]) -> Instrument {
        Instrument(bytes)
    }

    /// The entry's bytes.
    pub const fn as_bytes(&self) -> &[u8; INSTRUMENT_ENTRY_SIZE] {
        &self.0
    }

    /// Volume of the instrument's channel (the sequence player copies it).
    pub const fn volume(&self) -> u8 {
        self.0[0]
    }

    /// Pan of the instrument's channel.
    pub const fn pan(&self) -> u8 {
        self.0[1]
    }

    /// Priority of the instrument's channel.
    pub const fn priority(&self) -> u8 {
        self.0[2]
    }

    /// The tremolo of the instrument's notes (+0x4 to +0x7): kind, rate,
    /// depth and delay, as the sequence player reads them.
    pub const fn tremolo(&self) -> [u8; 4] {
        [self.0[4], self.0[5], self.0[6], self.0[7]]
    }

    /// The vibrato of the instrument's notes (+0x8 to +0xB), in the order
    /// of [`Instrument::tremolo`].
    pub const fn vibrato(&self) -> [u8; 4] {
        [self.0[8], self.0[9], self.0[0xA], self.0[0xB]]
    }

    /// The range of the pitch bend of the instrument's channel in cents (a
    /// signed halfword at +0xC).
    pub const fn bend_range(&self) -> i16 {
        i16::from_be_bytes([self.0[0xC], self.0[0xD]])
    }

    /// How many wave records the instrument has (a signed halfword).
    pub const fn wave_count(&self) -> i16 {
        i16::from_be_bytes([self.0[0xE], self.0[0xF]])
    }
}

/// One slot of the wave cache: the original's per-slot arrays (the
/// reference counts, the frames of last use, the instruments and the waves)
/// and the slot's wave record, as one value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CacheSlot {
    /// The number of holders of the wave.
    pub refcount: u8,
    /// The frame the wave was last asked for.
    pub last_used: i32,
    /// The instrument of the wave the slot holds; `None` for an empty slot.
    pub instrument: Option<i16>,
    /// The number of the wave in its instrument. An emptied slot keeps it.
    pub wave: i16,
    /// The wave record.
    pub record: WaveRecord,
}

impl CacheSlot {
    /// A slot before start-up: zero everywhere, as the original's bss, so
    /// it holds instrument 0, wave 0.
    pub const ZEROED: CacheSlot = CacheSlot {
        refcount: 0,
        last_used: 0,
        instrument: Some(0),
        wave: 0,
        record: WaveRecord([0; WAVE_RECORD_SIZE]),
    };

    /// The instrument as the original's halfword: [`EMPTY_INSTRUMENT`] for
    /// an empty slot.
    pub const fn instrument_word(&self) -> i16 {
        match self.instrument {
            Some(instrument) => instrument,
            None => EMPTY_INSTRUMENT,
        }
    }

    /// The instrument of the original's halfword.
    pub const fn instrument_from_word(word: i16) -> Option<i16> {
        if word == EMPTY_INSTRUMENT {
            None
        } else {
            Some(word)
        }
    }
}

/// The state of the instrument table and the wave cache: the original's
/// globals `D_80131CE0` and the block behind it, `D_8012D690`, `D_80132560`,
/// `D_80132650`, `D_80123510` and `D_80123524`.
///
/// A fresh value is the original's state before the start-up code runs: all
/// zero (the bss and the data). Call [`SoundBanks::init`] to fill it from the
/// ROM.
#[derive(Debug, Clone, PartialEq, Eq)]
#[doc(alias = "D_8012D690")]
pub struct SoundBanks {
    /// Number of instruments in the table (`D_80131CE0`, the first halfword
    /// of the ROM header).
    pub instrument_count: i16,
    /// The other six bytes of the ROM header. Nothing in the game reads them.
    pub header_rest: [u8; TABLE_HEADER_SIZE - 2],
    /// The instrument entries.
    pub instruments: [Instrument; INSTRUMENT_CAPACITY],
    /// Per instrument, the flat index of its first wave record
    /// (`D_80132560`, halfwords).
    pub first_wave: [u16; INSTRUMENT_CAPACITY],
    /// Cartridge offset of the wave records (`D_80123524`).
    pub wave_records_rom: u32,
    /// Set when start-up has loaded the table (`D_80123510`). Nothing reads
    /// it.
    pub ready: bool,
    /// The slots of the wave cache.
    pub slots: [CacheSlot; WAVE_SLOTS],
    /// Per pool, the number of slots in use.
    pub used_count: [i32; POOL_COUNT],
    /// Per flat wave index and pool, the slot that holds the wave
    /// (`D_80132650`, 0xFF for none).
    pub slot_of: [[Option<WaveSlot>; POOL_COUNT]; WAVE_INDEX_CAPACITY],
    /// The slots of each pool (`D_80123514`, `D_8012351C`).
    pub limits: PoolLimits,
}

impl SoundBanks {
    /// The state before start-up: zero everywhere, as the original's bss,
    /// with the pool limits read from the ROM. That is not an empty cache:
    /// every slot holds instrument 0, wave 0, and every entry of the lookup
    /// table says slot 0, until [`reset_cache`](SoundBanks::reset_cache) runs
    /// (it is the first thing [`init`](SoundBanks::init) does).
    pub fn new(limits: PoolLimits) -> SoundBanks {
        SoundBanks {
            limits,
            instrument_count: 0,
            header_rest: [0; TABLE_HEADER_SIZE - 2],
            instruments: [Instrument::default(); INSTRUMENT_CAPACITY],
            first_wave: [0; INSTRUMENT_CAPACITY],
            wave_records_rom: 0,
            ready: false,
            slots: [CacheSlot::ZEROED; WAVE_SLOTS],
            used_count: [0; POOL_COUNT],
            slot_of: [[WaveSlot::new(0); POOL_COUNT]; WAVE_INDEX_CAPACITY],
        }
    }

    /// Start-up: empties the cache, reads the table header and every
    /// instrument entry (`func_800E9574`, called once at boot).
    #[doc(alias = "func_800E9574")]
    pub fn init(&mut self, rom: &impl RomSource) {
        self.reset_cache();
        self.read_table_header(rom);
        self.load_instruments(rom);
        self.ready = true;
    }

    /// Empties both pools and the lookup table (`func_800E94E4`).
    #[doc(alias = "func_800E94E4")]
    pub fn reset_cache(&mut self) {
        for slot in &mut self.slots {
            slot.refcount = 0;
            slot.last_used = 0;
            slot.instrument = None;
            slot.wave = -1;
        }
        self.used_count = [0; POOL_COUNT];
        self.slot_of = [[None; POOL_COUNT]; WAVE_INDEX_CAPACITY];
    }

    /// Reads the 8-byte table header and works out where the wave records
    /// start (`func_800E93CC`): behind the instrument entries, rounded up to a
    /// multiple of four.
    #[doc(alias = "func_800E93CC")]
    pub fn read_table_header(&mut self, rom: &impl RomSource) {
        let mut header = [0u8; TABLE_HEADER_SIZE];
        rom.read(INSTRUMENT_TABLE_ROM, &mut header);
        self.instrument_count = i16::from_be_bytes([header[0], header[1]]);
        self.header_rest.copy_from_slice(&header[2..]);
        let entries_end = i32::from(self.instrument_count) * INSTRUMENT_ENTRY_SIZE as i32 + 11;
        self.wave_records_rom = ((entries_end & -4) as u32).wrapping_add(INSTRUMENT_TABLE_ROM);
    }

    /// Reads every instrument entry and builds the first-wave-index table
    /// (`func_800E9438`).
    ///
    /// # Panics
    ///
    /// If the header announces more than [`INSTRUMENT_CAPACITY`] instruments.
    #[doc(alias = "func_800E9438")]
    pub fn load_instruments(&mut self, rom: &impl RomSource) {
        let mut total: i32 = 0;
        for index in 0..self.instrument_count.max(0) as usize {
            self.load_instrument(rom, index);
            self.first_wave[index] = total as u16;
            total = total.wrapping_add(i32::from(self.instruments[index].wave_count()));
        }
    }

    /// Reads instrument entry `index` from the ROM (`func_800E9340`).
    #[doc(alias = "func_800E9340")]
    pub fn load_instrument(&mut self, rom: &impl RomSource, index: usize) {
        let offset = (index * INSTRUMENT_ENTRY_SIZE) as u32;
        let mut entry = [0u8; INSTRUMENT_ENTRY_SIZE];
        rom.read(
            INSTRUMENT_TABLE_ROM
                .wrapping_add(offset)
                .wrapping_add(TABLE_HEADER_SIZE as u32),
            &mut entry,
        );
        self.instruments[index] = Instrument(entry);
    }

    /// The number of instruments (`func_800E9048`, the halfword widened to an
    /// `int`).
    #[doc(alias = "func_800E9048")]
    pub fn instrument_count(&self) -> i32 {
        i32::from(self.instrument_count)
    }

    /// How many waves instrument `index` has (`func_800E9054`).
    #[doc(alias = "func_800E9054")]
    pub fn instrument_wave_count(&self, index: usize) -> i16 {
        self.instruments[index].wave_count()
    }

    /// Instrument entry `index` (`func_800E93AC`; the original returns the
    /// address).
    #[doc(alias = "func_800E93AC")]
    pub fn instrument(&self, index: usize) -> &Instrument {
        &self.instruments[index]
    }

    /// The wave record in `slot`.
    pub fn record(&self, slot: WaveSlot) -> &WaveRecord {
        &self.slots[slot.index()].record
    }

    /// Reads wave `wave` of instrument `instrument` from the ROM into `slot`
    /// and turns its sample address into a cartridge address
    /// (`func_800E8F8C`).
    ///
    /// The record's place in the ROM is the wave records' start plus
    /// `first_wave[instrument] + wave` times [`WAVE_RECORD_SIZE`]. The
    /// slot's bookkeeping (instrument, wave, last use, lookup table) is the
    /// caller's, see [`SoundBanks::wave`].
    #[doc(alias = "func_800E8F8C")]
    pub fn load_wave_record(
        &mut self,
        rom: &impl RomSource,
        slot: WaveSlot,
        instrument: i32,
        wave: i32,
    ) {
        let index = self.flat_wave(instrument, wave);
        let address = self
            .wave_records_rom
            .wrapping_add((index as u32).wrapping_mul(WAVE_RECORD_SIZE as u32));
        let mut bytes = [0u8; WAVE_RECORD_SIZE];
        rom.read(address, &mut bytes);
        let mut record = WaveRecord(bytes);
        record.set_sample_address(record.sample_address().wrapping_add(SAMPLE_DATA_ROM));
        self.slots[slot.index()].record = record;
    }

    /// Counts one more holder of the wave in `slot` (`func_800E9070`).
    #[doc(alias = "func_800E9070")]
    pub fn retain_wave(&mut self, slot: WaveSlot) {
        let count = &mut self.slots[slot.index()].refcount;
        *count = count.wrapping_add(1);
    }

    /// Counts one holder less of the wave in `slot` (`func_800E90A4`).
    #[doc(alias = "func_800E90A4")]
    pub fn release_wave(&mut self, slot: WaveSlot) {
        let count = &mut self.slots[slot.index()].refcount;
        *count = count.wrapping_sub(1);
    }

    /// The flat index of a wave: its instrument's first wave index plus its
    /// number in the instrument. A negative instrument panics as one past
    /// the table.
    fn flat_wave(&self, instrument: i32, wave: i32) -> i32 {
        i32::from(self.first_wave[instrument as usize]).wrapping_add(wave)
    }

    /// [`SoundBanks::flat_wave`] as an index of the lookup table.
    fn flat_index(&self, instrument: i32, wave: i32) -> usize {
        let index = self.flat_wave(instrument, wave);
        usize::try_from(index)
            .ok()
            .filter(|index| *index < WAVE_INDEX_CAPACITY)
            .unwrap_or_else(|| panic!("wave index {index} is outside the lookup table"))
    }

    /// The slot that holds wave `wave` of instrument `instrument` in `pool`,
    /// loading it from the ROM if it is not cached (`func_800E90D8`, and
    /// `func_800E9300` and `func_800E9320`, which call it for the sequence
    /// pool and the sound-effect pool).
    ///
    /// A hit marks the slot as used now. A miss in a pool that is full first
    /// evicts what nobody holds ([`evict_older_than`](SoundBanks::evict_older_than)
    /// with age 0); if the pool is still full it marks its *first* slot as
    /// used and returns that slot, whatever it holds (category G, see the
    /// findings). Otherwise the first free slot of the pool is loaded.
    ///
    /// # Panics
    ///
    /// With [`NO_FREE_SLOT`] if the pool's counter says there is room and no
    /// slot of the pool is empty, and the pool ends with the cache: the
    /// original then loads into the slot after the pool's last one, which
    /// lies on top of the instrument table's header. The counter and the
    /// slots are kept together by the methods of this type, so it cannot
    /// happen in a running game. (For a pool that ends inside the cache the
    /// slot after its last one belongs to the next pool; there the original,
    /// and the port, load into that slot.) With a message if the instrument
    /// or the wave index is outside the tables.
    #[doc(alias = "func_800E90D8")]
    #[doc(alias = "func_800E9300")]
    #[doc(alias = "func_800E9320")]
    pub fn wave(
        &mut self,
        rom: &impl RomSource,
        frames: &FrameCounter,
        instrument: i32,
        wave: i32,
        pool: Pool,
    ) -> WaveSlot {
        let key = self.flat_index(instrument, wave);
        let now = frames.frames();
        if let Some(slot) = self.slot_of[key][pool.index()] {
            self.slots[slot.index()].last_used = now;
            return slot;
        }
        let range = self.limits.slots(pool);
        let capacity = self.limits.capacity(pool);
        if self.used_count[pool.index()] >= capacity {
            self.evict_older_than(0, pool, frames);
            if self.used_count[pool.index()] >= capacity {
                let first = WaveSlot::new(range.start).expect("a pool starts inside the cache");
                self.slots[first.index()].last_used = now;
                return first;
            }
        }
        let free = range
            .clone()
            .find(|slot| self.slots[*slot].instrument.is_none());
        let slot =
            WaveSlot::new(free.unwrap_or(range.end)).unwrap_or_else(|| panic!("{NO_FREE_SLOT}"));
        self.load_wave_record(rom, slot, instrument, wave);
        let entry = &mut self.slots[slot.index()];
        entry.instrument = Some(instrument as i16);
        entry.wave = wave as i16;
        entry.last_used = now;
        self.used_count[pool.index()] = self.used_count[pool.index()].wrapping_add(1);
        self.slot_of[key][pool.index()] = Some(slot);
        slot
    }

    /// Empties the slots of `pool` that nobody holds and that were last used
    /// more than `min_age` frames ago (`func_800E95AC`).
    ///
    /// The age is the difference of the frame counters as an unsigned number,
    /// so a slot "used in the future" counts as very old.
    #[doc(alias = "func_800E95AC")]
    pub fn evict_older_than(&mut self, min_age: u32, pool: Pool, frames: &FrameCounter) {
        let now = frames.frames();
        for slot in self.limits.slots(pool) {
            let CacheSlot {
                refcount,
                last_used,
                instrument,
                wave,
                ..
            } = self.slots[slot];
            let Some(instrument) = instrument else {
                continue;
            };
            if refcount != 0 {
                continue;
            }
            if min_age >= now.wrapping_sub(last_used) as u32 {
                continue;
            }
            let key = self.flat_index(i32::from(instrument), i32::from(wave));
            self.slot_of[key][pool.index()] = None;
            self.slots[slot].instrument = None;
            self.used_count[pool.index()] = self.used_count[pool.index()].wrapping_sub(1);
        }
    }

    /// Evicts the waves of `pool` that nobody holds and nobody asked for in
    /// the last [`IDLE_FRAMES_BEFORE_EVICTION`] frames (`func_800E96B0`). The
    /// game calls it every frame, for each pool.
    #[doc(alias = "func_800E96B0")]
    pub fn evict_idle(&mut self, pool: Pool, frames: &FrameCounter) {
        self.evict_older_than(IDLE_FRAMES_BEFORE_EVICTION, pool, frames);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bt_rom::read::RomImage;

    /// Made-up pool limits (not the game's): the sequences own slots 0 to
    /// 49, the sound effects 50 to 78.
    fn limits() -> PoolLimits {
        PoolLimits::from_words([50, 0], [WAVE_SLOTS as i32, 50]).unwrap()
    }

    /// A ROM of zeros with a table at [`INSTRUMENT_TABLE_ROM`]: the header,
    /// `waves` waves per instrument, and wave records whose first byte holds
    /// their flat index and whose sample address is their flat index too.
    fn rom_with_table(instruments: &[i16]) -> Vec<u8> {
        let mut rom = vec![0u8; INSTRUMENT_TABLE_ROM as usize + 0x4000];
        let base = INSTRUMENT_TABLE_ROM as usize;
        rom[base..base + 2].copy_from_slice(&(instruments.len() as i16).to_be_bytes());
        for (i, waves) in instruments.iter().enumerate() {
            let entry = base + 8 + i * INSTRUMENT_ENTRY_SIZE;
            rom[entry] = 100 + i as u8;
            rom[entry + 0xE..entry + 0x10].copy_from_slice(&waves.to_be_bytes());
        }
        let records = base + ((instruments.len() * INSTRUMENT_ENTRY_SIZE + 11) & !3);
        let total: i32 = instruments.iter().map(|w| i32::from(*w)).sum();
        for flat in 0..total as usize {
            let record = records + flat * WAVE_RECORD_SIZE;
            rom[record] = flat as u8;
            rom[record + 0x18..record + 0x1C].copy_from_slice(&(flat as u32).to_be_bytes());
        }
        rom
    }

    #[test]
    fn init_reads_the_header_the_entries_and_the_first_wave_indices() {
        let rom = rom_with_table(&[3, 0, 5, 2]);
        let mut banks = SoundBanks::new(limits());
        banks.init(&RomImage(&rom));
        assert!(banks.ready);
        assert_eq!(banks.instrument_count(), 4);
        assert_eq!(&banks.first_wave[..4], &[0, 3, 3, 8]);
        assert_eq!(banks.instrument_wave_count(2), 5);
        assert_eq!(banks.instrument(1).volume(), 101);
        // Entries end at 8 + 4 * 18 = 80, rounded up to 4 after adding 3.
        assert_eq!(banks.wave_records_rom, INSTRUMENT_TABLE_ROM + 80);
        assert!(banks.slot_of.iter().all(|pair| *pair == [None, None]));
        assert!(banks.slots.iter().all(|slot| slot.instrument.is_none()));
    }

    #[test]
    fn a_wave_is_loaded_once_and_its_sample_address_is_relocated() {
        let rom = rom_with_table(&[3, 0, 5, 2]);
        let rom = RomImage(&rom);
        let mut banks = SoundBanks::new(limits());
        banks.init(&rom);
        let frames = FrameCounter::from_frames(7);
        let first = banks.wave(&rom, &frames, 2, 1, Pool::Sequences);
        assert_eq!(first, WaveSlot::new(0).unwrap());
        assert_eq!(banks.record(first).as_bytes()[0], 4);
        assert_eq!(banks.record(first).sample_address(), 4 + SAMPLE_DATA_ROM);
        assert_eq!(banks.used_count, [0, 1]);
        assert_eq!(banks.slots[0].last_used, 7);
        // A second request hits and only refreshes the frame.
        let again = banks.wave(&rom, &FrameCounter::from_frames(9), 2, 1, Pool::Sequences);
        assert_eq!(again, first);
        assert_eq!(banks.used_count, [0, 1]);
        assert_eq!(banks.slots[0].last_used, 9);
        // The other pool has its own copy, in its own slots.
        let effect = banks.wave(&rom, &frames, 2, 1, Pool::SoundEffects);
        assert_eq!(effect, WaveSlot::new(50).unwrap());
        assert_eq!(banks.used_count, [1, 1]);
    }

    #[test]
    fn eviction_drops_only_old_unreferenced_waves() {
        let rom = rom_with_table(&[4]);
        let rom = RomImage(&rom);
        let mut banks = SoundBanks::new(limits());
        banks.init(&rom);
        let held = banks.wave(&rom, &FrameCounter::from_frames(0), 0, 0, Pool::Sequences);
        let idle = banks.wave(&rom, &FrameCounter::from_frames(0), 0, 1, Pool::Sequences);
        let fresh = banks.wave(&rom, &FrameCounter::from_frames(150), 0, 2, Pool::Sequences);
        banks.retain_wave(held);
        // 200 frames have not passed for any of them yet.
        banks.evict_idle(Pool::Sequences, &FrameCounter::from_frames(200));
        assert_eq!(banks.used_count[1], 3);
        banks.evict_idle(Pool::Sequences, &FrameCounter::from_frames(201));
        assert_eq!(banks.used_count[1], 2);
        assert_eq!(banks.slots[idle.index()].instrument, None);
        assert_eq!(banks.slot_of[1][1], None);
        assert_eq!(banks.slot_of[0][1], Some(held));
        assert_eq!(banks.slot_of[2][1], Some(fresh));
        // Once released, the held wave goes too.
        banks.release_wave(held);
        banks.evict_idle(Pool::Sequences, &FrameCounter::from_frames(201));
        assert_eq!(banks.used_count[1], 1);
        // The freed slot is reused first.
        let reused = banks.wave(&rom, &FrameCounter::from_frames(202), 0, 3, Pool::Sequences);
        assert_eq!(reused, WaveSlot::new(0).unwrap());
    }

    #[test]
    fn a_full_pool_of_held_waves_hands_out_its_first_slot() {
        let rom = rom_with_table(&[40]);
        let rom = RomImage(&rom);
        let mut banks = SoundBanks::new(limits());
        banks.init(&rom);
        let frames = FrameCounter::from_frames(1);
        for wave in 0..limits().capacity(Pool::SoundEffects) {
            let slot = banks.wave(&rom, &frames, 0, wave, Pool::SoundEffects);
            banks.retain_wave(slot);
        }
        assert_eq!(banks.used_count[0], 29);
        let other = banks.wave(
            &rom,
            &FrameCounter::from_frames(5),
            0,
            35,
            Pool::SoundEffects,
        );
        assert_eq!(other, WaveSlot::new(50).unwrap());
        assert_eq!(banks.slots[50].wave, 0, "the first slot still holds wave 0");
        assert_eq!(banks.slots[50].last_used, 5);
        assert_eq!(banks.used_count[0], 29);
    }

    #[test]
    fn reference_counts_wrap_like_bytes() {
        let mut banks = SoundBanks::new(limits());
        let slot = WaveSlot::new(3).unwrap();
        banks.release_wave(slot);
        assert_eq!(banks.slots[3].refcount, 255);
        banks.retain_wave(slot);
        assert_eq!(banks.slots[3].refcount, 0);
    }

    #[test]
    fn the_loop_descriptor_is_reported_when_its_words_differ() {
        let mut record = WaveRecord::default();
        assert_eq!(record.loop_descriptor_offset(), None);
        let mut bytes = *record.as_bytes();
        bytes[0x27] = 1;
        record = WaveRecord::from_bytes(bytes);
        assert_eq!(record.loop_descriptor_offset(), Some(0x20));
    }

    #[test]
    fn slots_and_pools() {
        assert_eq!(WaveSlot::new(78).map(WaveSlot::index), Some(78));
        assert_eq!(WaveSlot::new(79), None);
        assert_eq!(Pool::from_index(1), Some(Pool::Sequences));
        assert_eq!(Pool::from_index(2), None);
        assert_eq!(limits().slots(Pool::SoundEffects), 50..WAVE_SLOTS);
        assert_eq!(limits().capacity(Pool::Sequences), 50);
        assert!(PoolLimits::from_words([0, 0], [80, 0]).is_err());
        assert!(PoolLimits::from_words([5, 0], [4, 0]).is_err());
        assert!(PoolLimits::from_words([0, -1], [0, 0]).is_err());
    }
}
