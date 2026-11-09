//! The asset cache: reference-counted slots, the frame-aged cache on top of
//! them, the streaming loader and the memory policy.
//!
//! Ported from five translation units of the decomp (`dd255b2`): the slot
//! table `core2/1EAED30.c`, the frame-aged cache `core2/1EAF950.c` (its first
//! half; the second half, the spline paths, is `bt_game::subsystems::paths`),
//! the streaming loader `core2/1EBE020.c`, the memory policy
//! `core2/1E837B0.c` (its first part; the second is the multiplayer
//! tournament) and the get/touch/release wrappers `core2/1E993C0.c`. The
//! decoder of the streaming loader is [`bt_rom::compression::Stream`], the
//! table queries are `bt_rom::tables`, the ROM reads `bt_rom::read`, and
//! `func_800E6A00` of the streaming TU is `bt_assets::anim`.
//!
//! # What the original does
//!
//! Every asset of the game is a numbered entry of a table in the ROM
//! (`bt_rom::tables`). Three levels sit between the game and the ROM:
//!
//! 1. **The slot table** ([`SlotTable`], `core2/1EAED30.c`) loads an asset by
//!    id the first time anyone asks for it, and keeps up to 130 loaded assets
//!    with a reference count each. A request for a loaded asset counts up; a
//!    release counts down and frees the asset with the last holder. A release
//!    can also be queued: two queues are flushed once per frame, so a queued
//!    asset goes two flushes later.
//! 2. **The frame-aged cache** ([`AgedCache`], first half of
//!    `core2/1EAF950.c`) is what almost every part of the game calls
//!    ([`AssetCache::get`], from about 80 translation units). It keeps up to
//!    135 of the loaded assets in an array sorted by id, with the frame each
//!    was last asked for, a kind that says how the entry is released, and a
//!    few counters. The map change evicts everything that is not one of the
//!    resident assets, and a garbage collection by age runs every frame.
//! 3. **The streaming loader** ([`StreamLoader`], `core2/1EBE020.c`) inflates
//!    an asset a little at a time, one step per frame, in one of four slots;
//!    the slot table takes the finished stream instead of loading the asset
//!    itself.
//!
//! The memory policy ([`MemoryBudget`]) picks, per map, how much free memory
//! counts as plenty, and how old an entry must be for the collection.
//!
//! # Shape of the port
//!
//! One owned value, [`AssetCache`], with the four parts as public fields; no
//! globals. The ROM, the frame counter and the collaborators the original
//! calls (the animated-texture slots, the gldb loader of encrypted assets,
//! the graphics wait) are parameters of the methods that need them, so the
//! value owns no ROM. A loaded asset is an [`AssetData`], a shared buffer; the
//! original hands out the heap pointer, and the cache compares and stores
//! those pointers, which the port does with [`AssetData::ptr_eq`].
//!
//! | Original | Rust |
//! |---|---|
//! | `func_800D5440`, `func_800D5E54` | [`SlotTable::defer_release`] |
//! | `func_800D5E28` | [`SlotTable::defer_release_and_clear`] |
//! | `func_800D54F0`, `func_800D5E94` | [`SlotTable::is_release_deferred`] |
//! | `func_800D55A0`, `func_800D5D70` | [`SlotTable::new`], [`StreamLoader::free_all`] |
//! | `func_800D55DC`, `func_800D5E74` | [`SlotTable::flush_deferred`] |
//! | `func_800D58CC` | [`SlotTable::flush_all_deferred`] |
//! | `func_800D56C4` | [`SlotTable::release`] |
//! | `func_800D5944`, `func_800D5FDC` | [`SlotTable::last_loaded_size`], [`SlotTable::set_last_loaded_size`] |
//! | `func_800D5A04`, `func_800D5FE8` | [`SlotTable::is_loaded`], [`SlotTable::loaded_asset`] |
//! | `func_800D5AB4` | [`SlotTable::find_slot`] |
//! | `func_800D5B24` | [`SlotTable::mark_map_asset`] |
//! | `func_800D5B34` | [`SlotTable::get`] |
//! | `func_800D5EB4` | [`SlotTable::load_into`] |
//! | `func_800E6950` | [`SlotTable::load_inflated`] |
//! | `func_800E4730`, `func_800E47CC` | [`StreamLoader::find_slot`], [`StreamLoader::free_slot`] |
//! | `func_800E488C` | [`StreamLoader::step`] |
//! | `func_800E4AF0`, `func_800E4BB8` | [`StreamLoader::is_streaming`], [`StreamLoader::cancel`] |
//! | `func_800E4B1C`, `func_800E4BF4`, `func_800E4CE8` | [`StreamLoader::free_slot_at`], [`StreamLoader::finish`], [`StreamLoader::free_all`] |
//! | `func_800D6060`, `func_800D61B4`, `func_800D6254` | [`AgedCache::open_gap`], [`AgedCache::remove`], [`AgedCache::find`] |
//! | `func_800D6378`, `func_800D6408` | [`AssetCache::evict_now`], [`AssetCache::evict_by_age`] |
//! | `func_800D66AC` | [`AgedCache::reset`] |
//! | `func_800D674C`, `func_800BFC34`, `func_800BFC94` | [`AssetCache::get`] |
//! | `func_800D6B0C`, `func_800BFC54` | [`AssetCache::touch`] |
//! | `func_800D62E4`, `func_800BFC74` | [`AgedCache::end_use`] |
//! | `func_800D6C34`, `func_800D73CC` | [`AgedCache::contains`] |
//! | `func_800D6C64`, `func_800D6CEC` | [`AssetCache::evict_all_but_resident`], [`AssetCache::free_entry`] |
//! | `func_800D6E54` | [`AssetCache::collect_garbage`] |
//! | `func_800D7050`, `func_800D70D0`, `func_800D70F8`, `func_800D7138` | [`AgedCache::adjust_holds`], [`AgedCache::adjust_holds_of_last`], [`AgedCache::adjust_holds_of`], [`AgedCache::holds_of`] |
//! | `func_800D7184`, `func_800D71F4`, `func_800D721C` | [`AgedCache::adjust_pins`], [`AgedCache::adjust_pins_of_last`], [`AgedCache::adjust_pins_of`] |
//! | `func_800D725C` | [`AssetCache::reload`] |
//! | `func_800D731C` | [`AgedCache::texture_slot_of`] |
//! | `func_800D738C`, `func_800D73AC` | [`AssetCache::table_type`], [`AssetCache::table_is_compressed`] |
//! | `func_800A9EC0`, `func_800A9F14`, `func_800A9F30` | [`MemoryBudget::select_for_map`], [`MemoryBudget::age_cutoff`], [`MemoryBudget::has_free_memory`] |
//!
//! # Equivalence decisions
//!
//! * **What is ported and what is not** (D-23, option B). What the game can
//!   see is ported: the reference counts, the ids a get returns, the frames a
//!   streamed asset takes, the frame ages the collection uses. What D-20
//!   already replaced is not: the defragmentation, the collection under memory
//!   pressure and the budgets on free memory. The functions that are replaced
//!   are listed below.
//! * **The heap is Rust ownership** (D-20). A loaded asset is an
//!   [`AssetData`]; `heap_alloc` is the `Vec` the loader fills, `heap_free` is
//!   the drop of the last holder. The functions that free report the freed
//!   assets to their caller (the oracle test compares the order of the frees).
//!   The side of the heap an allocation comes from (`D_8012B7E6`,
//!   `func_800D5B24`) is kept as a flag, because a state word is compared, but
//!   it changes nothing.
//! * **Stale entries are state.** The original's arrays keep what earlier
//!   entries left behind the count, and a new entry in the aged cache takes
//!   over the fields it does not set (the kind for the table types 4 and 11 to
//!   15, the lock bits and the busy bit of a model). The port keeps all 136
//!   entries and all 130 slots, so it does what the original does with them.
//! * **The 12-byte entry** is [`Entry`], with explicit fields for the bit
//!   fields the decomp reads through eight views (see `DECOMP_NOTES.md`). The
//!   counters are 4 bits wide and wrap there; the age is 27 bits and stores the
//!   frame truncated; the id is 14 bits and [`aged::EMPTY_ID`] marks an empty
//!   entry.
//! * **K&R functions get their arguments.** Several functions of the original
//!   are declared without parameters and work with whatever their caller left
//!   in `$a0` (category D): `func_800D62E4`, `func_800D6C34`, `func_800D6CEC`,
//!   `func_800D7138`, `func_800D731C`, `func_800D73CC`, `func_800D738C`,
//!   `func_800D73AC`, `func_800BFC54`, `func_800BFC74`, `func_800D5E54`,
//!   `func_800D5E74`, `func_800D5E94`, `func_800E4AF0`, `func_800E4BB8`. The
//!   port passes the id (or the asset) explicitly. `func_800BFC54` and
//!   `func_800D738C` are declared `void` and their callers use the register:
//!   the port returns the value.
//! * **Table words and reads of the ROM stay as the original makes them.**
//!   Every query of the table reads its word again, in the order of the
//!   original, and the loader reads in chunks of 0x1800 and 0x800 bytes. The
//!   oracle test compares the log of the reads (the table words are
//!   `rom_read_word`, a copy is `rom_dma_read`, the hand-written loader's
//!   reads are its asynchronous stubs). Two scratch words of the original
//!   (`D_8012B440`, `D_8012B444`) hold the last table words; every use
//!   writes them first, so the port has locals (assumption A).
//! * **Collaborators are traits.** [`EncryptedAssetLoader`] is the gldb
//!   overlay's loader of type 10 (a stub in the oracle test), and
//!   [`AnimatedTextures`] the model renderer's texture slots (`func_800DBA84`,
//!   `func_800DBBF8`, `func_800DBB9C`, a later wave). The wait for the graphics
//!   (`func_8001A2B0`) is a closure of [`SlotTable::flush_all_deferred`].
//! * **The heap's answers are fixed** (`bt_core::memory`): the threshold
//!   comparison [`MemoryBudget::has_free_memory`] takes the heap's answer as a
//!   parameter, and the collection asks for it only where the original does.
//!   The table of thresholds (`D_8011A480`, initialised data) is a field the
//!   owner reads from the ROM.
//! * **Streams.** [`StreamLoader::step`] starts the decoder in its first
//!   step; the buffers the original allocates (table pool, chunk, output)
//!   belong to the decoder. The stream is not stopped by an allocation
//!   failure, which the port has not. A step that meets a corrupt stream
//!   panics ("undefined in the port"); no asset of the ROM does.
//! * **Initialised words.** `D_8011B910` (the entry asked for last) starts at
//!   -1, the C initialiser; the data base `D_8012B448` is the constant of
//!   `bt_rom::tables`.
//!
//! # Not ported (replaced)
//!
//! | Original | What it does | Why |
//! |---|---|---|
//! | `func_800D5688`, `func_800D58AC` | defragment the two release queues | defragmentation, D-20/D-23 |
//! | `func_800D5804` | defragment an asset's block and update its slot | the same |
//! | `func_800E4C7C` | defragment the stream slots and `D_8012D570` | the same |
//! | `func_800E692C` | allocates the 0x40-byte block `D_8012D570` that only the defragmentation reads | nothing reads it |
//! | `func_800D6550`, `func_800D6D68` | the incremental defragmentation of the aged cache | the same |
//!
//! # Verification
//!
//! The oracle test (`port_tests/tests/assets_cache.rs`, the specifications
//! `cache*.toml`) compares 53 of the 60 ported functions with the original, and 4 more through their callers, over the
//! state of the cache, the log of the stubs and the order of the heap's
//! allocations and frees. What it cannot reach is in the report: the
//! functions that take a pointer into the entry array (`func_800D6378`,
//! `func_800D6408`, `func_800D61B4`, compared through their callers), the
//! steps of a stream after the first (`tests/cache_rom.rs` drives a stream to
//! its end against the synchronous loader) and queues that already hold
//! entries (`tests/cache_unit.rs`).
//!
//! # Findings
//!
//! See `reports/porting/bt_assets/cache.md`.

pub mod aged;
pub mod budget;
pub mod slots;
pub mod stream;

use std::cell::{Ref, RefCell, RefMut};
use std::rc::Rc;

pub use aged::{AgedCache, Entry, Eviction};
pub use budget::{MemoryBudget, ThresholdEntry};
pub use slots::{Release, Slot, SlotTable};
pub use stream::{StreamLoader, StreamSlot, StreamState};

/// A loaded asset: the bytes of the heap block the original hands out. A
/// clone is another holder of the same block; two are the same asset when
/// [`AssetData::ptr_eq`] says so (the original compares the pointers).
#[derive(Clone, Debug, Default)]
pub struct AssetData(Rc<RefCell<Vec<u8>>>);

impl AssetData {
    /// A new block holding `bytes`.
    pub fn from_vec(bytes: Vec<u8>) -> AssetData {
        AssetData(Rc::new(RefCell::new(bytes)))
    }

    /// Whether both are the same block.
    pub fn ptr_eq(&self, other: &AssetData) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }

    /// The bytes.
    pub fn bytes(&self) -> Ref<'_, Vec<u8>> {
        self.0.borrow()
    }

    /// The bytes, to write (an asset is changed in place, for example by a
    /// reload).
    pub fn bytes_mut(&self) -> RefMut<'_, Vec<u8>> {
        self.0.borrow_mut()
    }

    /// The size of the block in bytes.
    pub fn len(&self) -> usize {
        self.0.borrow().len()
    }

    /// Whether the block is empty.
    pub fn is_empty(&self) -> bool {
        self.0.borrow().is_empty()
    }

    /// The big-endian word at `offset`.
    ///
    /// # Panics
    ///
    /// If the word is not inside the block.
    pub fn read_i32(&self, offset: usize) -> i32 {
        let bytes = self.0.borrow();
        i32::from_be_bytes([
            bytes[offset],
            bytes[offset + 1],
            bytes[offset + 2],
            bytes[offset + 3],
        ])
    }
}

/// Whether two optional assets are the same pointer (NULL is NULL).
pub(crate) fn same_asset(a: Option<&AssetData>, b: Option<&AssetData>) -> bool {
    match (a, b) {
        (None, None) => true,
        (Some(a), Some(b)) => a.ptr_eq(b),
        _ => false,
    }
}

/// The loader of encrypted assets (table type 10): the gldb overlay's entry 0
/// (`_gldbDll_entrypoint_0`), which reads the stored bytes, decrypts them with
/// `bt_rom::crypt` and inflates them. A later wave ports the overlay; the
/// cache calls it through this trait.
pub trait EncryptedAssetLoader {
    /// Loads asset `id`: its bytes, and its size (what the original stores in
    /// the size of the last loaded asset).
    fn load(&mut self, id: i32) -> (AssetData, i32);
}

/// The animated-texture slots of the model renderer (`core2/1EB52C0.c`, a
/// later wave): a model whose header points to animation data gets a slot,
/// and gives it back when the cache evicts it.
pub trait AnimatedTextures {
    /// Takes a free slot (`func_800DBA84`).
    fn allocate(&mut self) -> u8;
    /// Sets the animation data of a slot (`func_800DBBF8`): the data starts
    /// `offset` bytes into `asset`.
    fn set_animation(&mut self, slot: u8, asset: &AssetData, offset: i32);
    /// Gives a slot back (`func_800DBB9C`).
    fn free(&mut self, slot: u8);
}

/// The three levels of the asset cache and the memory policy.
pub struct AssetCache {
    /// Level 1: the slot table with reference counts.
    pub slots: SlotTable,
    /// Level 2: the frame-aged cache.
    pub aged: AgedCache,
    /// Level 3: the streaming loader.
    pub streams: StreamLoader,
    /// The memory policy.
    pub budget: MemoryBudget,
}

impl Default for AssetCache {
    fn default() -> AssetCache {
        AssetCache::new([ThresholdEntry::default(); budget::THRESHOLD_ROWS])
    }
}

impl AssetCache {
    /// Sets the slot table up and frees the stream slots (`func_800D5D70`).
    /// The aged cache is reset by its own function ([`AgedCache::reset`]).
    #[doc(alias = "func_800D5D70")]
    pub fn init(&mut self) {
        self.slots.init();
        self.streams.free_all();
    }

    /// A cache as the game starts it (`func_800D5D70`): nothing loaded, no
    /// stream, empty entries. `table` is the table of thresholds from the ROM.
    pub fn new(table: [ThresholdEntry; budget::THRESHOLD_ROWS]) -> AssetCache {
        AssetCache {
            slots: SlotTable::new(),
            aged: AgedCache::new(),
            streams: StreamLoader::new(),
            budget: MemoryBudget::new(table),
        }
    }
}
