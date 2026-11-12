//! The asset table and the overlay table.
//!
//! Ported from `boot/1270.c` (`func_80000670`, the seed of the overlay table)
//! and from the six table queries of `core2/1EAED30.c` (`func_800D58FC`,
//! `func_800D593C`, `func_800D5950`, `func_800D59C0`, `func_800D5A6C`,
//! `func_800D5DB8`). 7 functions, all ported. The rest of `core2/1EAED30.c`,
//! the cache of loaded assets, is `bt_assets::cache`.
//!
//! # The asset table
//!
//! The ROM holds a table with one 32-bit word per asset, big-endian, and one
//! word more at the end. The word of an asset ([`AssetTableEntry`]) packs the
//! offset of its data, two flag bits and a four-bit type. The data of all
//! assets follows the table, back to back, so the stored size of an asset is the
//! difference between its offset and the next one. The queries read the table
//! from the ROM image at run time through a [`RomSource`]; nothing of its
//! contents is in the port (R-1.1, R-1.10).
//!
//! | Original | Rust |
//! |---|---|
//! | `func_800D58FC` | [`asset_type`] |
//! | `func_800D593C` | [`asset_count`] (and [`ASSET_COUNT`]) |
//! | `func_800D5950`, `func_800D5DB8` | [`stored_size`] |
//! | `func_800D59C0` | [`is_compressed`] |
//! | `func_800D5A6C` | [`rom_offset`] |
//!
//! `func_800D5950` and `func_800D5DB8` are the same function, once for the
//! level-2 cache's callers and once for the decryption loader's, so they are one
//! Rust function with both names. The stored size and the ROM offset are what the
//! loader of type-10 assets needs (`gldbDll_entrypoint_0`, `bt_rom::crypt`): it
//! reads [`stored_size`] bytes, rounded up to an even number, from
//! [`rom_offset`] with [`RomSource::read`] and hands them to
//! [`decrypt_asset`](crate::crypt::decrypt_asset).
//!
//! # The overlay table
//!
//! The game keeps the ROM range of each overlay it loads in a table of two
//! entries in the bss ([`OverlayRomTable`]); only the first is ever used, and it
//! holds the compressed range of core2. The boot code seeds it
//! ([`OverlayRomTable::seed_core2`]). The port links core2 statically, so the
//! range is only needed if code reads core2 from the ROM (the loader in
//! `core1/1E319F0.c` is not ported, ARCHITECTURE §5); the table and its seed are
//! kept because it is a ROM-describing table with a function of its own, and the
//! oracle compares the two constants against the build.
//!
//! # Equivalence decisions
//!
//! * **Where the table lies is a code constant.** The original keeps the ROM
//!   address of the table in an initialised word (`D_8011B900`) and the address
//!   of the first asset's data in a word that the cache sets when it starts
//!   (`D_8012B448`, `assets_ROM_START` plus `0xD9A4`). They describe the
//!   supported ROM (R-1.4) and are layout knowledge, like the offsets of
//!   `bt_rom::verify` (D-21, R-1.1): [`ASSET_TABLE_ROM_OFFSET`] and
//!   [`ASSET_DATA_ROM_OFFSET`]. The oracle reads the first from the build and
//!   compares the addresses that the original reads; the second is checked by
//!   the ROM test (the data starts where the table ends) and by the oracle of
//!   `bt_assets::cache`, which sets it.
//! * **The scratch words disappear.** Each query reads its table word or words
//!   into the globals `D_8012B440` and `D_8012B444` and works on those. Nothing
//!   else reads them between calls (they are written before every read in the
//!   cache, too), so the port works on locals. Note that the oracle's
//!   `rom_read_word` is a stub that writes nothing, which leaves the scratch words
//!   as they were; the adapter hands the same values to the port.
//! * **The ids are not checked.** The original adds `id * 4` to the table
//!   address in 32 bits and reads whatever lies there; the callers pass valid
//!   ids (0 to [`ASSET_COUNT`]; [`stored_size`] reads the word after the id, and
//!   the table has one word more for it). A read outside the ROM panics
//!   ([`RomSource`]). The address arithmetic wraps as in the original.
//! * **The stored size is a signed difference.** The original subtracts two
//!   unsigned offsets and returns it as `s32`; the port does the same, so an id
//!   whose next entry is smaller gives a negative size, as there.
//! * **The compressed flag.** The word has two flag bits; only the lower is
//!   used by the queries (it means compressed). What the upper means is open
//!   (the TU's open question).
//!
//! # Findings
//!
//! See `reports/porting/bt_rom/tables.md`.

use crate::read::RomSource;

/// The number of assets in the table (`func_800D593C`). The table has one word
/// more, the end of the last asset's data.
#[doc(alias = "func_800D593C")]
pub const ASSET_COUNT: i32 = 0x3666;

/// The start of the asset block of the cartridge (`assets_ROM_START`). The table
/// starts eight bytes into it.
pub const ASSETS_ROM_START: u32 = 0x5180;

/// Where the table of asset words starts in the ROM (the value of
/// `D_8011B900`). This offset and [`ASSET_DATA_ROM_OFFSET`] are layout
/// constants of the supported ROM, like the checksum regions of D-21, not
/// ROM data (decided by the author, 2026-11-08).
#[doc(alias = "D_8011B900")]
pub const ASSET_TABLE_ROM_OFFSET: u32 = ASSETS_ROM_START + 8;

/// Where the data of the assets starts in the ROM: the offset in a table word is
/// relative to it. `assets_ROM_START + 0xD9A4` (`func_800D5D70` sets
/// `D_8012B448` to it); it is the end of the table.
#[doc(alias = "D_8012B448")]
pub const ASSET_DATA_ROM_OFFSET: u32 = ASSETS_ROM_START + 0xD9A4;

/// One word of the asset table.
///
/// From the high bit down: 26 bits of offset (relative to
/// [`ASSET_DATA_ROM_OFFSET`]), 2 bits of flags, 4 bits of type. The C declares
/// it as a bitfield struct (`AssetD5B34`, with the views `LocalRomEntry` and
/// the word `raw` of the union `Union_D_8012B440`); IDO packs the first field
/// into the high bits.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AssetTableEntry(pub u32);

impl AssetTableEntry {
    /// The type, the low four bits. 10 means encrypted (`bt_rom::crypt`).
    pub fn asset_type(self) -> u32 {
        self.0 & 0xF
    }

    /// The two flag bits.
    pub fn flags(self) -> u32 {
        (self.0 >> 4) & 3
    }

    /// Whether the data is compressed (the lower flag bit).
    pub fn is_compressed(self) -> bool {
        self.flags() & 1 != 0
    }

    /// The offset of the data, relative to [`ASSET_DATA_ROM_OFFSET`].
    pub fn data_offset(self) -> u32 {
        self.0 >> 6
    }
}

/// The ROM address of the table word of asset `id`, with the 32-bit wrap of
/// the original's `id * 4`.
fn entry_address(id: i32) -> u32 {
    ASSET_TABLE_ROM_OFFSET.wrapping_add((id as u32).wrapping_mul(4))
}

/// The table word of asset `id`.
fn entry(rom: &impl RomSource, id: i32) -> AssetTableEntry {
    AssetTableEntry(rom.read_word(entry_address(id)))
}

/// The type of asset `id` (`func_800D58FC`): 0 to 15.
#[doc(alias = "func_800D58FC")]
pub fn asset_type(rom: &impl RomSource, id: i32) -> u32 {
    entry(rom, id).asset_type()
}

/// The number of assets in the table (`func_800D593C`).
#[doc(alias = "func_800D593C")]
pub fn asset_count() -> i32 {
    ASSET_COUNT
}

/// The size in bytes of asset `id` as stored in the ROM, before any rounding
/// (`func_800D5950`, `func_800D5DB8`): the distance from its offset to the next
/// word's. The words are read in that order, asset first.
#[doc(alias = "func_800D5950")]
#[doc(alias = "func_800D5DB8")]
pub fn stored_size(rom: &impl RomSource, id: i32) -> i32 {
    let this = entry(rom, id);
    let next = AssetTableEntry(rom.read_word(entry_address(id).wrapping_add(4)));
    next.data_offset().wrapping_sub(this.data_offset()) as i32
}

/// Whether asset `id` is stored compressed (`func_800D59C0`).
#[doc(alias = "func_800D59C0")]
pub fn is_compressed(rom: &impl RomSource, id: i32) -> bool {
    entry(rom, id).is_compressed()
}

/// The ROM offset of the stored data of asset `id` (`func_800D5A6C`).
#[doc(alias = "func_800D5A6C")]
pub fn rom_offset(rom: &impl RomSource, id: i32) -> u32 {
    ASSET_DATA_ROM_OFFSET.wrapping_add(entry(rom, id).data_offset())
}

/// The first byte of the compressed core1 in the ROM
/// (`core1_compressed_ROM_START`), which the boot code reads and inflates.
pub const CORE1_COMPRESSED_ROM_START: u32 = 0x01E2_9B60;

/// The end of the compressed core1 in the ROM (`core1_compressed_ROM_END`):
/// core2's begins there.
pub const CORE1_COMPRESSED_ROM_END: u32 = CORE2_COMPRESSED_ROM_START;

const _: () = assert!(CORE1_COMPRESSED_ROM_START < CORE1_COMPRESSED_ROM_END);

/// The first byte of the compressed core2 in the ROM (`core2_compressed_ROM_START`).
pub const CORE2_COMPRESSED_ROM_START: u32 = 0x01E4_2550;

/// The end of the compressed core2 in the ROM (`core2_compressed_ROM_END`).
pub const CORE2_COMPRESSED_ROM_END: u32 = 0x01E8_99B0;

const _: () = assert!(CORE2_COMPRESSED_ROM_START < CORE2_COMPRESSED_ROM_END);

/// The entries of the overlay ROM table (`D_80012010`).
pub const OVERLAY_TABLE_LEN: usize = 2;

/// The ROM range of one overlay: the original's `OverlayEntry`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct OverlayRomRange {
    /// The first byte of the compressed overlay.
    pub rom_start: u32,
    /// One past the last byte.
    pub rom_end: u32,
}

/// The overlay ROM table: [`OVERLAY_TABLE_LEN`] ranges, zero until seeded as the
/// bss is.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[doc(alias = "D_80012010")]
pub struct OverlayRomTable {
    pub entries: [OverlayRomRange; OVERLAY_TABLE_LEN],
}

impl OverlayRomTable {
    /// Writes the compressed ROM range of core2 into entry 0
    /// (`func_80000670`). The other entry is left alone.
    #[doc(alias = "func_80000670")]
    pub fn seed_core2(&mut self) {
        self.entries[0] = OverlayRomRange {
            rom_start: CORE2_COMPRESSED_ROM_START,
            rom_end: CORE2_COMPRESSED_ROM_END,
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::read::RomImage;

    /// A ROM with the table at its place: word `i` holds `words[i]`.
    fn rom_with(words: &[u32]) -> Vec<u8> {
        let mut rom = vec![0u8; ASSET_TABLE_ROM_OFFSET as usize];
        for word in words {
            rom.extend_from_slice(&word.to_be_bytes());
        }
        rom
    }

    /// A word from its parts.
    fn word(offset: u32, flags: u32, kind: u32) -> u32 {
        (offset << 6) | (flags << 4) | kind
    }

    #[test]
    fn the_data_starts_where_the_table_ends() {
        assert_eq!(
            ASSET_TABLE_ROM_OFFSET + 4 * (ASSET_COUNT as u32 + 1),
            ASSET_DATA_ROM_OFFSET
        );
    }

    #[test]
    fn a_word_is_cut_into_offset_flags_and_type() {
        let entry = AssetTableEntry(word(0x123_4567, 0b10, 10));
        assert_eq!(entry.data_offset(), 0x123_4567);
        assert_eq!(entry.flags(), 0b10);
        assert!(!entry.is_compressed());
        assert_eq!(entry.asset_type(), 10);
        let entry = AssetTableEntry(word(3, 0b11, 0xF));
        assert!(entry.is_compressed());
        assert_eq!(entry.asset_type(), 15);
        assert!(AssetTableEntry(word(0, 0b01, 0)).is_compressed());
    }

    #[test]
    fn the_queries_read_the_table_word_of_the_id() {
        let bytes = rom_with(&[
            word(0, 0, 0),
            word(100, 1, 5),
            word(250, 0, 10),
            word(251, 0, 0),
        ]);
        let rom = RomImage(&bytes);
        assert_eq!(asset_type(&rom, 1), 5);
        assert_eq!(asset_type(&rom, 2), 10);
        assert!(is_compressed(&rom, 1));
        assert!(!is_compressed(&rom, 2));
        assert_eq!(stored_size(&rom, 0), 100);
        assert_eq!(stored_size(&rom, 1), 150);
        assert_eq!(stored_size(&rom, 2), 1);
        assert_eq!(rom_offset(&rom, 0), ASSET_DATA_ROM_OFFSET);
        assert_eq!(rom_offset(&rom, 2), ASSET_DATA_ROM_OFFSET + 250);
        assert_eq!(asset_count(), 0x3666);
    }

    #[test]
    fn a_decreasing_offset_gives_a_negative_size() {
        let bytes = rom_with(&[word(10, 0, 0), word(4, 0, 0)]);
        assert_eq!(stored_size(&RomImage(&bytes), 0), -6);
    }

    #[test]
    fn the_core2_range_is_that_of_the_supported_build() {
        // The linker symbols core2_compressed_ROM_START and _END of the
        // NTSC-U build (layout of the supported ROM, R-1.4, D-21).
        assert_eq!(CORE2_COMPRESSED_ROM_START, 0x01E4_2550);
        assert_eq!(CORE2_COMPRESSED_ROM_END, 0x01E8_99B0);
    }

    #[test]
    fn the_overlay_table_starts_empty_and_seeds_the_first_entry() {
        let mut table = OverlayRomTable::default();
        assert_eq!(table.entries, [OverlayRomRange::default(); 2]);
        table.entries[1] = OverlayRomRange {
            rom_start: 7,
            rom_end: 9,
        };
        table.seed_core2();
        assert_eq!(table.entries[0].rom_start, CORE2_COMPRESSED_ROM_START);
        assert_eq!(table.entries[0].rom_end, CORE2_COMPRESSED_ROM_END);
        assert_eq!(table.entries[1].rom_start, 7);
    }
}
