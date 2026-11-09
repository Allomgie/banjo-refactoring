//! Level 2 of the asset cache: the frame-aged cache on top of the slot table
//! (`core2/1EAF950.c`, first half), with the get, touch and release wrappers
//! of `core2/1E993C0.c`.

use bt_core::time::FrameCounter;
use bt_rom::read::RomSource;
use bt_rom::tables::{asset_type, is_compressed};

use super::budget::MemoryBudget;
use super::slots::Release;
use super::{AnimatedTextures, AssetCache, AssetData, EncryptedAssetLoader};

/// Entries of the cache (R-4.11).
#[doc(alias = "D_8012B800")]
pub const ENTRY_CAPACITY: usize = 136;
/// The cache refuses a new asset when it holds this many entries.
pub const ENTRY_LIMIT: u32 = 135;
/// The id of an empty entry: all 14 bits set.
pub const EMPTY_ID: u16 = 0x3FFF;
/// Bits of an entry's age (a frame number).
pub const AGE_BITS: u32 = 27;
/// Bits of an entry's id.
pub const ID_BITS: u32 = 14;

/// The kind of an entry, from the table type of the asset (`func_800D674C`).
/// The kind decides how the entry is released. The mapping of the game's
/// asset types to kinds is [`kind_of_table_type`]; the values here are the
/// ones the code compares against.
pub mod kind {
    /// Never released (table type 1).
    pub const KEPT: u8 = 1;
    /// A model with its animated-texture slot (table type 0).
    pub const MODEL: u8 = 2;
    /// Table type 5.
    pub const TYPE_5: u8 = 3;
    /// Table types 3 and 10.
    pub const TYPE_3: u8 = 4;
    /// Table type 6.
    pub const TYPE_6: u8 = 5;
    /// Table type 7: released after a frame, or queued.
    pub const TYPE_7: u8 = 6;
    /// Table type 8: released after a frame, or queued.
    pub const TYPE_8: u8 = 7;
    /// Table type 2.
    pub const TYPE_2: u8 = 8;
    /// Table type 9.
    pub const TYPE_9: u8 = 9;
}

/// The kind a table type gets, or `None` for the types the original's switch
/// has no case for (4 and 11 to 15): the entry then keeps the kind of the
/// entry it takes the place of.
#[doc(alias = "func_800D674C")]
pub fn kind_of_table_type(table_type: u32) -> Option<u8> {
    match table_type {
        0 => Some(kind::MODEL),
        1 => Some(kind::KEPT),
        3 | 10 => Some(kind::TYPE_3),
        5 => Some(kind::TYPE_5),
        6 => Some(kind::TYPE_6),
        7 => Some(kind::TYPE_7),
        8 => Some(kind::TYPE_8),
        2 => Some(kind::TYPE_2),
        9 => Some(kind::TYPE_9),
        _ => None,
    }
}

/// One entry of the cache: 12 bytes in the original, in three words that the
/// decomp reads through several views (`S8012B800`, `LocalAsset`,
/// `LocalEntry_800D674C`, `LocalEntry_800D6550`, `LocalEntry_800D6E54`,
/// `EntryD725C`, `E_D7050`, `ImageStruct`). From the first bit of each word:
///
/// * word 0: `age` (27 bits), `kind` (4), `used_last_frame` (1);
/// * word 1: the asset pointer;
/// * word 2: `id` (14), `touched` (1), `touched_twice` (1), `holds` (4), `pins`
///   (4), `texture_slot` (8).
#[derive(Clone, Default)]
pub struct Entry {
    /// The frame the asset was last asked for (27 bits).
    pub age: u32,
    /// How the entry is released (4 bits); 0 marks an entry that is not in
    /// use, see [`kind`].
    pub kind: u8,
    /// A model that was asked for in the frame before (`busy`/`pinned`).
    pub used_last_frame: bool,
    /// The asset.
    pub asset: Option<AssetData>,
    /// The asset id (14 bits); [`EMPTY_ID`] in an empty entry.
    pub id: u16,
    /// A model that was asked for in this frame (`locked`/`blocked`).
    pub touched: bool,
    /// A model that was asked for twice in this frame (`active`).
    pub touched_twice: bool,
    /// Holders of the asset (4 bits, `refs`/`references`): an entry with
    /// holders is not collected.
    pub holds: u8,
    /// A second counter (4 bits) that only the defragmentation read.
    pub pins: u8,
    /// The animated-texture slot of a model (8 bits).
    pub texture_slot: u8,
}

/// The sorted array of cached assets.
#[doc(alias = "D_8012B800")]
#[derive(Clone)]
pub struct AgedCache {
    /// The 136 entries; the first `count` are in use, sorted by id. The rest
    /// holds what earlier entries left (an entry that is taken out keeps its
    /// other fields), and a new entry inherits the fields it does not set.
    pub entries: Vec<Entry>,
    /// Entries in use (`D_8012BE62`).
    pub count: i16,
    /// The entry that was asked for last (`D_8011B910`, -1 at the start).
    pub last_touched: i16,
    /// The id that was asked for last, cleared by `end_use`
    /// (`D_8012BE64`).
    pub last_id: i16,
    /// Where the collection goes on (the static `D_8011B914` of
    /// `func_800D6E54`).
    pub collect_cursor: i32,
}

impl Default for AgedCache {
    fn default() -> AgedCache {
        AgedCache::new()
    }
}

impl AgedCache {
    /// The state of the bss and the initialised words: all entries zero,
    /// `last_touched` -1 (the C initialiser of `D_8011B910`).
    pub fn new() -> AgedCache {
        AgedCache {
            entries: vec![Entry::default(); ENTRY_CAPACITY],
            count: 0,
            last_touched: -1,
            last_id: 0,
            collect_cursor: 0,
        }
    }

    /// Empties every entry and the count (`func_800D66AC`). Only the kind, the
    /// id and the asset of an entry are cleared.
    #[doc(alias = "func_800D66AC")]
    pub fn reset(&mut self) {
        for entry in &mut self.entries {
            entry.kind = 0;
            entry.id = EMPTY_ID;
            entry.asset = None;
        }
        self.last_touched = -1;
        self.count = 0;
    }

    fn count_usize(&self) -> usize {
        self.count as usize
    }

    /// Finds the entry for `id` by binary search (`func_800D6254`). The
    /// original's callers that pass no argument hand it whatever their own
    /// first argument was; the port passes it (category D).
    #[doc(alias = "func_800D6254")]
    pub fn find(&self, id: i32) -> Option<usize> {
        let mut hi = i32::from(self.count) - 1;
        let mut lo = 0;
        if hi < 0 {
            return None;
        }
        loop {
            let mid = (hi + lo) >> 1;
            let mid_id = i32::from(self.entries[mid as usize].id);
            if mid_id < id {
                lo = mid + 1;
            } else if id < mid_id {
                hi = mid - 1;
            } else {
                return Some(mid as usize);
            }
            if hi < lo {
                return None;
            }
        }
    }

    /// Whether the cache has an entry for `id` (`func_800D6C34`,
    /// `func_800D73CC`).
    #[doc(alias = "func_800D6C34")]
    #[doc(alias = "func_800D73CC")]
    pub fn contains(&self, id: i32) -> bool {
        self.find(id).is_some()
    }

    /// Finds where a new entry for `id` goes and opens a gap there
    /// (`func_800D6060`): the entries from that index on move up by one.
    #[doc(alias = "func_800D6060")]
    pub fn open_gap(&mut self, id: i32) -> usize {
        let count = i32::from(self.count);
        let mut hi = count - 1;
        let mut mid = 0;
        let mut lo = 0;
        while lo <= hi {
            mid = (hi + lo) >> 1;
            if i32::from(self.entries[mid as usize].id) < id {
                lo = mid + 1;
                if lo < count {
                    if id < i32::from(self.entries[lo as usize].id) {
                        mid = lo;
                        break;
                    }
                } else {
                    mid = count;
                    break;
                }
            } else {
                hi = mid - 1;
                if hi >= 0 {
                    if i32::from(self.entries[hi as usize].id) < id {
                        break;
                    }
                } else {
                    mid = 0;
                    break;
                }
            }
        }
        if mid < 0 {
            mid = 0;
        } else if count < mid {
            mid = count;
        }
        if mid < count {
            let (from, to) = (mid as usize, count as usize);
            for i in (from..to).rev() {
                self.entries[i + 1] = self.entries[i].clone();
            }
        }
        mid as usize
    }

    /// Takes the entry at `index` out and closes the gap (`func_800D61B4`):
    /// the entries behind it move down; the entry that falls out of use keeps
    /// its fields except its kind (0) and its id ([`EMPTY_ID`]).
    ///
    /// # Panics
    ///
    /// With no entry in use: the original then counts below zero and clears
    /// the memory before the array. The game does not get there, since an
    /// entry that is not in use has the kind 0 and is never taken out.
    #[doc(alias = "func_800D61B4")]
    pub fn remove(&mut self, index: usize) {
        assert!(
            self.count > 0,
            "undefined in the port: an entry is taken out of an empty cache"
        );
        let count = self.count_usize();
        for i in index..count.saturating_sub(1) {
            self.entries[i] = self.entries[i + 1].clone();
        }
        self.count -= 1;
        let vacated = &mut self.entries[self.count as usize];
        vacated.kind = 0;
        vacated.id = EMPTY_ID;
    }

    /// Adds one holder to the entry at `index`, or takes one away
    /// (`func_800D7050`). The counter is 4 bits wide.
    #[doc(alias = "func_800D7050")]
    pub fn adjust_holds(&mut self, index: usize, increment: bool) {
        let entry = &mut self.entries[index];
        entry.holds = if increment {
            entry.holds.wrapping_add(1)
        } else {
            entry.holds.wrapping_sub(1)
        } & 0xF;
    }

    /// Adjusts the holders of the entry asked for last (`func_800D70D0`).
    ///
    /// # Panics
    ///
    /// If nothing was asked for yet (the original writes before the array).
    #[doc(alias = "func_800D70D0")]
    pub fn adjust_holds_of_last(&mut self, increment: bool) {
        let index = self.last_touched_index();
        self.adjust_holds(index, increment);
    }

    /// Adjusts the holders of the entry for `id`; whether there is one
    /// (`func_800D70F8`).
    #[doc(alias = "func_800D70F8")]
    pub fn adjust_holds_of(&mut self, id: i32, increment: bool) -> bool {
        match self.find(id) {
            Some(index) => {
                self.adjust_holds(index, increment);
                true
            }
            None => false,
        }
    }

    /// The holders of the entry for `id`, or `None` (`func_800D7138`; the
    /// original answers `0xFFFFFFFF`). Like several other users of
    /// `func_800D6254` it is called with the id in the caller's register.
    /// No caller in the game (decomp `dd255b2`).
    #[doc(alias = "func_800D7138")]
    pub fn holds_of(&self, id: i32) -> Option<u8> {
        self.find(id).map(|index| self.entries[index].holds)
    }

    /// Adds one to the entry's second counter, or takes one away
    /// (`func_800D7184`). Only the defragmentation read it.
    #[doc(alias = "func_800D7184")]
    pub fn adjust_pins(&mut self, index: usize, increment: bool) {
        let entry = &mut self.entries[index];
        entry.pins = if increment {
            entry.pins.wrapping_add(1)
        } else {
            entry.pins.wrapping_sub(1)
        } & 0xF;
    }

    /// [`AgedCache::adjust_pins`] for the entry asked for last
    /// (`func_800D71F4`).
    #[doc(alias = "func_800D71F4")]
    pub fn adjust_pins_of_last(&mut self, increment: bool) {
        let index = self.last_touched_index();
        self.adjust_pins(index, increment);
    }

    /// [`AgedCache::adjust_pins`] for the entry for `id`; whether there is one
    /// (`func_800D721C`).
    #[doc(alias = "func_800D721C")]
    pub fn adjust_pins_of(&mut self, id: i32, increment: bool) -> bool {
        match self.find(id) {
            Some(index) => {
                self.adjust_pins(index, increment);
                true
            }
            None => false,
        }
    }

    fn last_touched_index(&self) -> usize {
        usize::try_from(self.last_touched)
            .unwrap_or_else(|_| panic!("undefined in the port: no entry was asked for yet"))
    }

    /// The animated-texture slot of the model `id` (`func_800D731C`), or 0
    /// for another kind of entry or no entry.
    #[doc(alias = "func_800D731C")]
    pub fn texture_slot_of(&self, id: i32) -> u8 {
        match self.find(id) {
            Some(index) if self.entries[index].kind == kind::MODEL => {
                self.entries[index].texture_slot
            }
            _ => 0,
        }
    }

    /// Ends the use of the model asked for last (`func_800D62E4`, through
    /// `func_800BFC74`): if something was asked for, the model's "touched"
    /// mark goes unless it was touched twice. `id` is the id the caller holds
    /// in its register; the original looks the entry up with it.
    ///
    /// # Panics
    ///
    /// If `id` has no entry (the original then changes the memory before the
    /// array).
    #[doc(alias = "func_800D62E4")]
    #[doc(alias = "func_800BFC74")]
    pub fn end_use(&mut self, id: i32) {
        if self.last_id != 0 {
            let index = self.find(id).unwrap_or_else(|| {
                panic!("undefined in the port: the entry for {id} is not cached")
            });
            let entry = &mut self.entries[index];
            if entry.kind == kind::MODEL && entry.touched && !entry.touched_twice {
                entry.touched = false;
            }
            self.last_id = 0;
        }
    }
}

/// What taking an entry out of the cache gave (`func_800D6408`,
/// `func_800D6CEC`).
#[derive(Clone, Debug)]
pub enum Eviction {
    /// The entry has holders and stays (1, `func_800D6CEC` only).
    Held,
    /// There is no entry for the id (2, `func_800D6CEC` only).
    NotCached,
    /// The slot table released the asset (the original's codes 0 to 3).
    Released(Release),
    /// The release was queued for later (-1).
    Deferred,
    /// The kind has no release, and the original returns nothing defined.
    Undefined,
}

impl Eviction {
    /// The code the original returns, or `None` where it is undefined.
    pub fn code(&self) -> Option<i32> {
        match self {
            Eviction::Held => Some(1),
            Eviction::NotCached => Some(2),
            Eviction::Released(release) => Some(release.code()),
            Eviction::Deferred => Some(-1),
            Eviction::Undefined => None,
        }
    }

    /// The asset the eviction freed, if it did.
    pub fn freed(&self) -> Option<&AssetData> {
        match self {
            Eviction::Released(Release::Freed(asset)) => Some(asset),
            _ => None,
        }
    }
}

impl AssetCache {
    /// Takes the entry at `index` out and releases its asset by kind
    /// (`func_800D6408`): kinds 6 and 7 release at once when they were not
    /// asked for in this or the last frame, and queue the release otherwise;
    /// a model does the same unless it is in use; kinds 3, 4, 5, 8, 9 release
    /// at once; kind 1 is not released. A model also gives its
    /// animated-texture slot back.
    #[doc(alias = "func_800D6408")]
    pub fn evict_by_age(
        &mut self,
        index: usize,
        frames: &FrameCounter,
        textures: &mut impl AnimatedTextures,
    ) -> Eviction {
        let entry = self.aged.entries[index].clone();
        let stale = (entry.age as i32) + 1 < frames.frames();
        let result = match entry.kind {
            kind::TYPE_7 | kind::TYPE_8 => {
                if stale {
                    Eviction::Released(self.slots.release(entry.asset.as_ref()))
                } else {
                    self.slots.defer_release(entry.asset.as_ref());
                    Eviction::Deferred
                }
            }
            kind::MODEL => {
                let result = if stale
                    || (!entry.touched && !entry.touched_twice && !entry.used_last_frame)
                {
                    Eviction::Released(self.slots.release(entry.asset.as_ref()))
                } else {
                    self.slots.defer_release(entry.asset.as_ref());
                    Eviction::Deferred
                };
                if entry.texture_slot != 0 {
                    textures.free(entry.texture_slot);
                    self.aged.entries[index].texture_slot = 0;
                }
                result
            }
            kind::TYPE_5 | kind::TYPE_3 | kind::TYPE_6 | kind::TYPE_2 | kind::TYPE_9 => {
                Eviction::Released(self.slots.release(entry.asset.as_ref()))
            }
            _ => Eviction::Undefined,
        };
        self.aged.remove(index);
        result
    }

    /// Takes the entry at `index` out and releases its asset at once
    /// (`func_800D6378`): the garbage collection's way. Kind 1 is not
    /// released; a model gives its animated-texture slot back.
    #[doc(alias = "func_800D6378")]
    pub fn evict_now(
        &mut self,
        index: usize,
        textures: &mut impl AnimatedTextures,
    ) -> Option<Release> {
        let entry = self.aged.entries[index].clone();
        let result = match entry.kind {
            kind::KEPT => None,
            kind::MODEL => {
                let release = self.slots.release(entry.asset.as_ref());
                if entry.texture_slot != 0 {
                    textures.free(entry.texture_slot);
                    self.aged.entries[index].texture_slot = 0;
                }
                Some(release)
            }
            3..=9 => Some(self.slots.release(entry.asset.as_ref())),
            _ => None,
        };
        self.aged.remove(index);
        result
    }

    /// Evicts every entry whose id is outside `0x1DDD..=0x1ED7`, last first
    /// (`func_800D6C64`). The ids in between are the assets that stay for
    /// the whole game.
    ///
    /// Returns the assets that were freed, in order.
    #[doc(alias = "func_800D6C64")]
    pub fn evict_all_but_resident(
        &mut self,
        frames: &FrameCounter,
        textures: &mut impl AnimatedTextures,
    ) -> Vec<AssetData> {
        let mut freed = Vec::new();
        let mut i = i32::from(self.aged.count) - 1;
        while i >= 0 {
            let id = u32::from(self.aged.entries[i as usize].id);
            if id <= 0x1DDC || id >= 0x1ED8 {
                freed.extend(
                    self.evict_by_age(i as usize, frames, textures)
                        .freed()
                        .cloned(),
                );
            }
            i -= 1;
        }
        freed
    }

    /// Evicts the entry for `id` unless it has holders (`func_800D6CEC`):
    /// the original's codes are 1 (held), 2 (no entry) or those of
    /// [`AssetCache::evict_by_age`]. The original's callers pass the id in the
    /// register they got it in.
    #[doc(alias = "func_800D6CEC")]
    pub fn free_entry(
        &mut self,
        id: i32,
        frames: &FrameCounter,
        textures: &mut impl AnimatedTextures,
    ) -> Eviction {
        match self.aged.find(id) {
            Some(index) => {
                if self.aged.entries[index].holds != 0 {
                    Eviction::Held
                } else {
                    self.evict_by_age(index, frames, textures)
                }
            }
            None => Eviction::NotCached,
        }
    }

    /// The garbage collection by age (`func_800D6E54`). `mode` 1 is the
    /// light pass that the frame loop runs (8 entries, and only when memory
    /// is short or the cache is more than 85% full), 2 and 3 are the passes of
    /// the map change (all entries; 3 also takes the kinds 1, 2, 5, 6, 7, 8
    /// whatever their age). `memory_is_plentiful` is asked only when the
    /// light pass is not already due ([`MemoryBudget::has_free_memory`]
    /// answers it).
    ///
    /// Returns the assets that were freed, in order.
    #[doc(alias = "func_800D6E54")]
    pub fn collect_garbage(
        &mut self,
        mode: i32,
        frames: &FrameCounter,
        memory_is_plentiful: impl FnOnce() -> bool,
        textures: &mut impl AnimatedTextures,
    ) -> Vec<AssetData> {
        let mut freed = Vec::new();
        // The fill ratio of the 136 entries, as the original computes it.
        let load = f32::from(self.aged.count) * 0.007_352_941_f32;
        if load > 0.85_f32 || !memory_is_plentiful() || mode != 1 {
            let cutoff = frames.frames().wrapping_sub(MemoryBudget::age_cutoff(mode));
            let mut budget = if mode == 1 {
                8
            } else {
                i32::from(self.aged.count) - 1
            };
            while budget >= 0 {
                let cursor = self.aged.collect_cursor as usize;
                let entry = &self.aged.entries[cursor];
                // The kinds 1, 2, 5, 6, 7 and 8 (a model and the kinds of the
                // table types 1, 6, 7, 8 and 2).
                let by_mode = mode == 3 && matches!(entry.kind, 1 | 2 | 5 | 6 | 7 | 8);
                if entry.kind != 0 && entry.holds == 0 && ((entry.age as i32) < cutoff || by_mode) {
                    if let Some(Release::Freed(asset)) = self.evict_now(cursor, textures) {
                        freed.push(asset);
                    }
                    if self.aged.collect_cursor > 0 {
                        self.aged.collect_cursor -= 1;
                    }
                }
                if self.aged.collect_cursor >= i32::from(self.aged.count) - 1 {
                    self.aged.collect_cursor = 0;
                } else {
                    self.aged.collect_cursor += 1;
                }
                budget -= 1;
            }
        }
        freed
    }

    /// Gives the asset for `id`, loading it on a miss (`func_800D674C`,
    /// `func_800BFC34`, `func_800BFC94`), and counts the use in this frame.
    /// `None` when the cache is full (135 entries) or the slot table cannot
    /// load it.
    ///
    /// A new entry takes the place its id sorts to; the fields the kind does
    /// not set keep what the entry there held. A model (table type 0) gets an
    /// animated-texture slot if its header (the word at +0x2C) points to
    /// animation data.
    #[doc(alias = "func_800D674C")]
    #[doc(alias = "func_800BFC34")]
    #[doc(alias = "func_800BFC94")]
    pub fn get<R: RomSource>(
        &mut self,
        rom: &R,
        frames: &FrameCounter,
        encrypted: &mut impl EncryptedAssetLoader,
        textures: &mut impl AnimatedTextures,
        id: i32,
    ) -> Option<AssetData> {
        let frame = frames.frames();
        if let Some(index) = self.aged.find(id) {
            self.aged.last_touched = index as i16;
            self.aged.last_id = id as i16;
            let entry = &mut self.aged.entries[index];
            if entry.kind == kind::MODEL {
                if frame == entry.age as i32 {
                    if entry.touched {
                        entry.touched_twice = true;
                    } else {
                        entry.touched = true;
                    }
                } else {
                    if frame == (entry.age as i32).wrapping_add(1) {
                        entry.used_last_frame = entry.touched || entry.touched_twice;
                    }
                    entry.touched = true;
                    entry.touched_twice = false;
                }
            }
            entry.age = (frame as u32) & AGE_MASK;
            return entry.asset.clone();
        }
        if (self.aged.count as i32 as u32) >= ENTRY_LIMIT {
            return None;
        }
        let table_type = asset_type(rom, id);
        let asset = self.slots.get(rom, &mut self.streams, encrypted, id);
        let Some(asset) = asset else {
            self.aged.last_id = 0;
            return None;
        };
        let index = self.aged.open_gap(id);
        self.aged.count += 1;
        self.aged.last_touched = index as i16;
        let entry = &mut self.aged.entries[index];
        entry.age = (frame as u32) & AGE_MASK;
        entry.asset = Some(asset.clone());
        entry.holds = 0;
        entry.pins = 0;
        entry.id = (id as u32 & ID_MASK) as u16;
        self.aged.last_id = id as i16;
        if table_type == 0 {
            entry.kind = kind::MODEL;
            entry.touched = true;
            entry.touched_twice = false;
            entry.texture_slot = 0;
            // The header's word at +0x2C is the offset of the animation data
            // (0 for none).
            let offset = asset.read_i32(0x2C);
            if offset != 0 {
                let slot = textures.allocate();
                entry.texture_slot = slot;
                textures.set_animation(slot, &asset, offset);
            }
        } else if let Some(kind) = kind_of_table_type(table_type) {
            entry.kind = kind;
        }
        Some(asset)
    }

    /// Marks the asset for `id` as used in this frame and gives it
    /// (`func_800D6B0C`, `func_800BFC54`), or `None` if it is not cached.
    #[doc(alias = "func_800D6B0C")]
    #[doc(alias = "func_800BFC54")]
    pub fn touch(&mut self, frames: &FrameCounter, id: i32) -> Option<AssetData> {
        let index = self.aged.find(id)?;
        self.aged.last_id = id as i16;
        let frame = frames.frames();
        let entry = &mut self.aged.entries[index];
        if entry.kind == kind::MODEL {
            if entry.age as i32 == frame {
                if entry.touched {
                    entry.touched_twice = true;
                } else {
                    entry.touched = true;
                }
            } else {
                entry.touched = true;
            }
        }
        entry.age = (frame as u32) & AGE_MASK;
        entry.asset.clone()
    }

    /// Reloads a cached asset into its own buffer and gives it
    /// (`func_800D725C`), or gets it when it is not cached. `None` when the
    /// reload gives 0. No caller in the game (decomp `dd255b2`).
    #[doc(alias = "func_800D725C")]
    pub fn reload<R: RomSource>(
        &mut self,
        rom: &R,
        frames: &FrameCounter,
        encrypted: &mut impl EncryptedAssetLoader,
        textures: &mut impl AnimatedTextures,
        id: i32,
    ) -> Option<AssetData> {
        let Some(index) = self.aged.find(id) else {
            return self.get(rom, frames, encrypted, textures, id);
        };
        self.aged.last_touched = index as i16;
        self.aged.entries[index].age = (frames.frames() as u32) & AGE_MASK;
        let capacity = bt_rom::tables::stored_size(rom, id);
        let asset = self.aged.entries[index].asset.clone();
        // An entry without an asset is not one the game keeps (the original
        // then allocates a block, loads into it and still answers 0).
        let asset = asset.expect("undefined in the port: a cached entry holds no asset");
        let size = self
            .slots
            .load_into(rom, id, &mut asset.bytes_mut(), capacity);
        (size != 0).then_some(asset)
    }

    /// The type of asset `id` in the asset table (`func_800D738C`): the
    /// original passes the id on to the table query and the callers use its
    /// answer.
    #[doc(alias = "func_800D738C")]
    pub fn table_type(rom: &impl RomSource, id: i32) -> u32 {
        asset_type(rom, id)
    }

    /// Whether asset `id` is stored compressed (`func_800D73AC`; no caller in
    /// the game, decomp `dd255b2`).
    #[doc(alias = "func_800D73AC")]
    pub fn table_is_compressed(rom: &impl RomSource, id: i32) -> bool {
        is_compressed(rom, id)
    }
}

/// The mask of an age: 27 bits.
const AGE_MASK: u32 = (1 << AGE_BITS) - 1;
/// The mask of an id: 14 bits.
const ID_MASK: u32 = (1 << ID_BITS) - 1;
