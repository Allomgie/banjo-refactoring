//! Level 1 of the asset cache: the table of loaded assets with reference
//! counts, and the queue of deferred releases (`core2/1EAED30.c`).

use std::mem;

use bt_rom::compression;
use bt_rom::read::AsyncRomReads;
use bt_rom::read::RomSource;
use bt_rom::tables::AssetTableEntry;
use bt_rom::tables::{ASSET_DATA_ROM_OFFSET, ASSET_TABLE_ROM_OFFSET, rom_offset, stored_size};

use super::stream::StreamLoader;
use super::{AssetData, EncryptedAssetLoader, same_asset};

/// Capacity of the slot table (R-4.11). The lookup answers "full" when it
/// reaches this many loaded assets without a match.
#[doc(alias = "D_8012B450")]
pub const SLOT_CAPACITY: usize = 130;

/// The table type that is loaded through the gldb overlay (encrypted assets).
pub const ENCRYPTED_ASSET_TYPE: u32 = 10;

/// One loaded asset: the entry `i` of the three parallel arrays of the
/// original (`D_8012B450`, `D_8012B658`, `D_8012B6E0`).
#[derive(Clone)]
pub struct Slot {
    /// The asset (`D_8012B450`).
    pub asset: Option<AssetData>,
    /// How many holders there are (`D_8012B658`). A byte, as in the original.
    pub refcount: u8,
    /// The asset id (`D_8012B6E0`, a halfword).
    pub id: i16,
}

/// What [`SlotTable::release`] did (`func_800D56C4`).
#[derive(Clone, Debug)]
pub enum Release {
    /// The last holder let go: the slot is gone and the asset is freed
    /// (code 0). The asset is given back so the caller can see what was freed.
    Freed(AssetData),
    /// Another holder remains (code 1).
    StillHeld,
    /// The asset is in no slot (code 2).
    NotFound,
    /// There was no asset (code 3).
    Null,
}

impl Release {
    /// The code the original returns.
    pub fn code(&self) -> i32 {
        match self {
            Release::Freed(_) => 0,
            Release::StillHeld => 1,
            Release::NotFound => 2,
            Release::Null => 3,
        }
    }
}

/// One entry of the queue of deferred releases (a `local_type` of the
/// original: a count and the asset).
#[derive(Clone)]
pub struct Pending {
    /// How many releases are queued for the asset.
    pub count: i32,
    /// The asset (NULL can be queued too).
    pub asset: Option<AssetData>,
}

/// The slot table and the deferred releases.
#[doc(alias = "D_8012B450")]
#[doc(alias = "D_8012B658")]
#[doc(alias = "D_8012B6E0")]
#[derive(Clone)]
pub struct SlotTable {
    /// The 130 slots. The first `count` hold loaded assets, in the order they
    /// were loaded (a release moves the last one into the freed place); the
    /// rest keeps what earlier assets left, as the original's arrays do.
    pub slots: Vec<Slot>,
    /// The number of loaded assets (`D_8012B7E4`).
    pub count: u8,
    /// The slot the last lookup, load or release ended at (`D_8012B7E5`).
    pub last_slot: u8,
    /// Set by [`SlotTable::mark_map_asset`] for the next load and cleared by
    /// every load (`D_8012B7E6`). It picks the side of the heap the load
    /// allocates on, which the port does not have.
    pub map_asset_flag: u8,
    /// The size of the asset loaded last (`D_8012B7E8`).
    pub last_size: i32,
    /// The two queues of deferred releases (the vectors `D_8012B7F0` and
    /// `D_8012B7F4` point to). [`SlotTable::current`] takes new entries;
    /// [`SlotTable::flush_deferred`] switches to the other.
    pub queues: [Vec<Pending>; 2],
    /// The queue that takes new entries: what `D_8012B7F0` points to (0 or 1).
    pub current: usize,
}

/// The table word address of asset `id` (the 32-bit wrap of the original).
fn entry_address(id: i32) -> u32 {
    ASSET_TABLE_ROM_OFFSET.wrapping_add((id as u32).wrapping_mul(4))
}

impl Default for SlotTable {
    fn default() -> SlotTable {
        SlotTable::new()
    }
}

impl SlotTable {
    /// The state `func_800D5D70` sets up: nothing loaded, empty queues.
    /// (The original also frees the stream slots there, see
    /// [`StreamLoader::free_all`].)
    pub fn new() -> SlotTable {
        SlotTable {
            slots: vec![
                Slot {
                    asset: None,
                    refcount: 0,
                    id: 0,
                };
                SLOT_CAPACITY
            ],
            count: 0,
            last_slot: 0,
            map_asset_flag: 0,
            last_size: 0,
            queues: [Vec::new(), Vec::new()],
            current: 0,
        }
    }

    /// Sets the table up for a new game (`func_800D5D70` and `func_800D55A0`,
    /// which it calls): nothing loaded, the flag clear, two empty queues.
    /// The index of the last slot and the size of the last asset stay, as the
    /// original leaves them.
    #[doc(alias = "func_800D5D70")]
    #[doc(alias = "func_800D55A0")]
    pub fn init(&mut self) {
        self.map_asset_flag = 0;
        self.queues = [Vec::new(), Vec::new()];
        self.current = 0;
        self.count = 0;
    }

    /// The slots that hold loaded assets.
    pub fn loaded(&self) -> &[Slot] {
        &self.slots[..usize::from(self.count)]
    }

    /// Queues one release of `asset` for later (`func_800D5440`, and
    /// `func_800D5E54`, which is the same call). A second request for the same
    /// asset in the same queue only counts up.
    #[doc(alias = "func_800D5440")]
    #[doc(alias = "func_800D5E54")]
    pub fn defer_release(&mut self, asset: Option<&AssetData>) {
        let queue = &mut self.queues[self.current];
        match queue
            .iter_mut()
            .find(|p| same_asset(p.asset.as_ref(), asset))
        {
            Some(pending) => pending.count = pending.count.wrapping_add(1),
            None => queue.push(Pending {
                count: 1,
                asset: asset.cloned(),
            }),
        }
    }

    /// Queues a release of the asset behind `reference` and clears the
    /// reference (`func_800D5E28`). No caller in the game (decomp `dd255b2`).
    #[doc(alias = "func_800D5E28")]
    pub fn defer_release_and_clear(&mut self, reference: &mut Option<AssetData>) {
        let asset = reference.clone();
        self.defer_release(asset.as_ref());
        *reference = None;
    }

    /// Whether a release of `asset` is queued, in either queue
    /// (`func_800D54F0`, `func_800D5E94`).
    #[doc(alias = "func_800D54F0")]
    #[doc(alias = "func_800D5E94")]
    pub fn is_release_deferred(&self, asset: Option<&AssetData>) -> bool {
        self.queues
            .iter()
            .any(|queue| queue.iter().any(|p| same_asset(p.asset.as_ref(), asset)))
    }

    /// Switches to the other queue and carries out the releases it holds, the
    /// ones queued before the last switch (`func_800D55DC`, `func_800D5E74`). An
    /// asset queued now is therefore released at the second flush after it.
    ///
    /// Returns the assets the releases freed, in order.
    #[doc(alias = "func_800D55DC")]
    #[doc(alias = "func_800D5E74")]
    pub fn flush_deferred(&mut self) -> Vec<AssetData> {
        self.current ^= 1;
        let pending = mem::take(&mut self.queues[self.current]);
        let mut freed = Vec::new();
        for entry in &pending {
            for _ in 0..entry.count {
                if let Release::Freed(asset) = self.release(entry.asset.as_ref()) {
                    freed.push(asset);
                }
            }
        }
        freed
    }

    /// Carries out every queued release (`func_800D58CC`): first the
    /// graphics have to be done with the assets (`wait_for_graphics`, the
    /// original's `func_8001A2B0`, which waits for the graphics tasks), then
    /// both queues are flushed.
    ///
    /// Returns the assets the releases freed, in order.
    #[doc(alias = "func_800D58CC")]
    pub fn flush_all_deferred(&mut self, wait_for_graphics: impl FnOnce()) -> Vec<AssetData> {
        wait_for_graphics();
        let mut freed = self.flush_deferred();
        freed.extend(self.flush_deferred());
        freed
    }

    /// Lets go of one reference to `asset` (`func_800D56C4`): the last one
    /// frees the asset and moves the last slot into its place.
    #[doc(alias = "func_800D56C4")]
    pub fn release(&mut self, asset: Option<&AssetData>) -> Release {
        let Some(asset) = asset else {
            return Release::Null;
        };
        let Some(index) = self
            .loaded()
            .iter()
            .position(|slot| slot.asset.as_ref().is_some_and(|a| a.ptr_eq(asset)))
        else {
            return Release::NotFound;
        };
        self.last_slot = index as u8;
        if self.slots[index].refcount == 1 {
            let freed = self.slots[index]
                .asset
                .clone()
                .expect("the slot was found by its asset");
            self.count -= 1;
            let last = usize::from(self.count);
            self.slots[index] = self.slots[last].clone();
            Release::Freed(freed)
        } else {
            self.slots[index].refcount = self.slots[index].refcount.wrapping_sub(1);
            Release::StillHeld
        }
    }

    /// The size of the asset loaded last (`func_800D5944`).
    #[doc(alias = "func_800D5944")]
    pub fn last_loaded_size(&self) -> i32 {
        self.last_size
    }

    /// Sets the size of the asset loaded last (`func_800D5FDC`).
    #[doc(alias = "func_800D5FDC")]
    pub fn set_last_loaded_size(&mut self, size: i32) {
        self.last_size = size;
    }

    /// Whether asset `id` is loaded (`func_800D5A04`). No caller in the game
    /// (decomp `dd255b2`).
    #[doc(alias = "func_800D5A04")]
    pub fn is_loaded(&self, id: i32) -> bool {
        self.loaded().iter().any(|slot| i32::from(slot.id) == id)
    }

    /// The loaded asset with this id, if any (`func_800D5FE8`). No caller in
    /// the game (decomp `dd255b2`).
    #[doc(alias = "func_800D5FE8")]
    pub fn loaded_asset(&self, id: i32) -> Option<AssetData> {
        self.loaded()
            .iter()
            .find(|slot| i32::from(slot.id) == id)
            .and_then(|slot| slot.asset.clone())
    }

    /// Finds the slot of asset `id` (`func_800D5AB4`): its index, or the
    /// number of loaded assets when it is not loaded; `None` when it is not
    /// loaded and the table is full. Records the index in
    /// [`SlotTable::last_slot`].
    #[doc(alias = "func_800D5AB4")]
    pub fn find_slot(&mut self, id: u32) -> Option<usize> {
        let index = self
            .loaded()
            .iter()
            .position(|slot| slot.id as i32 as u32 == id)
            .unwrap_or(usize::from(self.count));
        self.last_slot = index as u8;
        (index != SLOT_CAPACITY).then_some(index)
    }

    /// Marks the next load as a map asset (`func_800D5B24`): the original
    /// then allocates it on the other side of the heap.
    #[doc(alias = "func_800D5B24")]
    pub fn mark_map_asset(&mut self) {
        self.map_asset_flag = 1;
    }

    /// Gives asset `id`, loading it if it is not loaded, and counts a
    /// reference (`func_800D5B34`). `None` when the table is full.
    ///
    /// The load takes the asset from the stream loader if it is being
    /// streamed (finishing the stream), else through the gldb loader for type
    /// 10, else inflates it, else reads it as it is.
    #[doc(alias = "func_800D5B34")]
    pub fn get<R: RomSource>(
        &mut self,
        rom: &R,
        streams: &mut StreamLoader,
        encrypted: &mut impl EncryptedAssetLoader,
        id: i32,
    ) -> Option<AssetData> {
        self.map_asset_flag = 0;
        let index = self.find_slot(id as u32)?;
        if index < usize::from(self.count) {
            let slot = &mut self.slots[index];
            slot.refcount = slot.refcount.wrapping_add(1);
            return slot.asset.clone();
        }
        let entry = AssetTableEntry(rom.read_word(entry_address(id)));
        let asset = if streams.is_streaming(id) {
            streams.finish(rom, id)
        } else if entry.asset_type() == ENCRYPTED_ASSET_TYPE {
            let (asset, size) = encrypted.load(id);
            self.last_size = size;
            Some(asset)
        } else if entry.flags() & 1 != 0 {
            Some(self.load_inflated(rom, id))
        } else {
            // Read as it is: the size is the distance to the next table word.
            let next = AssetTableEntry(rom.read_word(entry_address(id).wrapping_add(4)));
            let this = AssetTableEntry(rom.read_word(entry_address(id)));
            let size = next.data_offset().wrapping_sub(this.data_offset()) as i32;
            self.last_size = size;
            let size = usize::try_from(size + (size & 1))
                .expect("undefined in the port: the asset has a negative size");
            let mut bytes = vec![0u8; size];
            rom.read(
                ASSET_DATA_ROM_OFFSET.wrapping_add(this.data_offset()),
                &mut bytes,
            );
            Some(AssetData::from_vec(bytes))
        };
        self.last_slot = self.count;
        self.slots[usize::from(self.count)] = Slot {
            asset: asset.clone(),
            refcount: 1,
            id: id as i16,
        };
        self.count += 1;
        asset
    }

    /// Loads and inflates an asset into a new buffer (`func_800E6950` with no
    /// destination), and sets the size of the last loaded asset to the
    /// inflated size.
    #[doc(alias = "func_800E6950")]
    pub fn load_inflated(&mut self, rom: &impl RomSource, id: i32) -> AssetData {
        let mut bytes = self.inflate(rom, id);
        // The block is as big as the header says; what the stream does not
        // write is zero here (the original leaves what the heap held).
        bytes.resize(self.last_size as usize, 0);
        AssetData::from_vec(bytes)
    }

    /// The inflated bytes of asset `id` (`func_800E6950`): the size comes from
    /// the header word, the stored size from the table.
    fn inflate(&mut self, rom: &impl RomSource, id: i32) -> Vec<u8> {
        let offset = rom_offset(rom, id);
        let header = rom.read_word(offset);
        self.last_size = ((header >> 16) << 4) as i32;
        let stored = stored_size(rom, id);
        let mut reads = AsyncRomReads::new();
        compression::load(rom, &mut reads, offset, stored as u32).unwrap_or_else(|error| {
            panic!("undefined in the port: asset {id} inflates to {error:?}")
        })
    }

    /// Inflates asset `id` into a buffer of the caller's (`func_800E6950` with a
    /// destination), and sets the size of the last loaded asset to the
    /// inflated size. The original writes without a bound; the port panics
    /// ("undefined in the port") when the output does not fit.
    #[doc(alias = "func_800E6950")]
    pub fn inflate_into(&mut self, rom: &impl RomSource, id: i32, dest: &mut [u8]) {
        let output = self.inflate(rom, id);
        assert!(
            output.len() <= dest.len(),
            "undefined in the port: the inflated asset {id} does not fit the buffer"
        );
        dest[..output.len()].copy_from_slice(&output);
    }

    /// Reads asset `id` into the caller's buffer (`func_800D5EB4`). Returns
    /// the size (an uncompressed asset's size rounded up to 16, the inflated
    /// size of a compressed one), or 0 when the table is full or the buffer
    /// is smaller than an uncompressed asset.
    ///
    /// `capacity` is the size the caller says the buffer has: the original
    /// checks it only for an uncompressed asset, and a compressed asset is
    /// written without a check, which the port cannot do into a slice that is
    /// too small (it panics, "undefined in the port").
    #[doc(alias = "func_800D5EB4")]
    pub fn load_into(
        &mut self,
        rom: &impl RomSource,
        id: i32,
        buffer: &mut [u8],
        capacity: i32,
    ) -> i32 {
        if self.find_slot(id as u32).is_none() {
            return 0;
        }
        let entry = AssetTableEntry(rom.read_word(entry_address(id)));
        if entry.flags() & 1 != 0 {
            self.inflate_into(rom, id, buffer);
            self.last_size
        } else {
            let next = AssetTableEntry(rom.read_word(entry_address(id).wrapping_add(4)));
            let mut size = next.data_offset().wrapping_sub(entry.data_offset()) as i32;
            if size & 1 != 0 {
                size += 1;
            }
            let rem = size & 0xF;
            let result = if rem != 0 { size - rem + 0x10 } else { size };
            if capacity >= size {
                let len = size as usize;
                rom.read(
                    entry.data_offset().wrapping_add(ASSET_DATA_ROM_OFFSET),
                    &mut buffer[..len],
                );
                result
            } else {
                0
            }
        }
    }
}
