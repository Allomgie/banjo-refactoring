//! Acceptance test of `bt_rom::tables` and `bt_rom::read` against the
//! developer's ROM (R-1.6): the layout constants (where the asset table and the
//! asset data lie, the ROM range of core2) describe the supported ROM, and the
//! queries give a consistent table. Skipped without a ROM: set `BT_ROM` to the
//! path of the NTSC-U ROM (a `.z64` file). Nothing of the ROM is written
//! anywhere.

use bt_rom::crypt::{Cic6105, decrypt_asset};
use bt_rom::read::{RomImage, RomSource};
use bt_rom::tables::{
    ASSET_COUNT, ASSET_DATA_ROM_OFFSET, CORE2_COMPRESSED_ROM_END, CORE2_COMPRESSED_ROM_START,
    OverlayRomTable, asset_type, is_compressed, rom_offset, stored_size,
};

/// The type of an encrypted asset (`bt_rom::crypt`).
const TYPE_ENCRYPTED: u32 = 10;

fn rom() -> Option<Vec<u8>> {
    let path = std::env::var_os("BT_ROM")?;
    Some(std::fs::read(path).expect("BT_ROM is not readable"))
}

#[test]
fn the_asset_table_is_consistent() {
    let Some(bytes) = rom() else {
        eprintln!("skipped: BT_ROM is not set");
        return;
    };
    let rom = RomImage(&bytes);
    // The first asset's data starts at the data base.
    assert_eq!(rom_offset(&rom, 0), ASSET_DATA_ROM_OFFSET);
    let mut expected_start = ASSET_DATA_ROM_OFFSET;
    let mut types = [0usize; 16];
    for id in 0..ASSET_COUNT {
        // The data of the assets follows back to back, in the order of the
        // table, and lies inside the ROM.
        assert_eq!(rom_offset(&rom, id), expected_start, "asset {id}");
        let size = stored_size(&rom, id);
        assert!(size >= 0, "asset {id} has size {size}");
        expected_start += size as u32;
        assert!(expected_start as usize <= bytes.len(), "asset {id}");
        types[asset_type(&rom, id) as usize] += 1;
    }
    // The extra word at the end is the end of the data, and the ROM goes on
    // after it.
    assert_eq!(rom_offset(&rom, ASSET_COUNT), expected_start);
    assert!(
        (0..ASSET_COUNT).any(|id| is_compressed(&rom, id)),
        "no asset is compressed"
    );
    // The encrypted assets (Q-9): 235 in the supported ROM, ids 2549 to 2814.
    assert_eq!(types[TYPE_ENCRYPTED as usize], 235);
    let encrypted: Vec<i32> = (0..ASSET_COUNT)
        .filter(|id| asset_type(&rom, *id) == TYPE_ENCRYPTED)
        .collect();
    assert_eq!((encrypted[0], encrypted[encrypted.len() - 1]), (2549, 2814));
}

#[test]
fn the_loader_of_encrypted_assets_works_on_the_queries() {
    let Some(bytes) = rom() else {
        eprintln!("skipped: BT_ROM is not set");
        return;
    };
    let rom = RomImage(&bytes);
    let mut cic = Cic6105;
    let mut checked = 0;
    for id in (0..ASSET_COUNT).filter(|id| asset_type(&rom, *id) == TYPE_ENCRYPTED) {
        // What the loader of `gldbDll_entrypoint_0` does around `decrypt_asset`:
        // the stored size, rounded up to even, read from the ROM offset.
        let size = stored_size(&rom, id);
        let aligned = size + (size & 1);
        let mut stored = vec![0u8; aligned as usize];
        rom.read(rom_offset(&rom, id), &mut stored);
        let unpacked = decrypt_asset(&mut cic, id, &mut stored, size);
        // The header holds the size of the unpacked asset in 16-byte units.
        assert!(unpacked > 0, "asset {id}: header gives {unpacked}");
        checked += 1;
    }
    assert_eq!(checked, 235);
}

#[test]
fn core2_lies_inside_the_rom() {
    let Some(bytes) = rom() else {
        eprintln!("skipped: BT_ROM is not set");
        return;
    };
    assert!(CORE2_COMPRESSED_ROM_END as usize <= bytes.len());
    // The seed puts that range in entry 0 and leaves entry 1.
    let mut table = OverlayRomTable::default();
    table.seed_core2();
    assert_eq!(table.entries[0].rom_start, CORE2_COMPRESSED_ROM_START);
    assert_eq!(table.entries[0].rom_end, CORE2_COMPRESSED_ROM_END);
    assert_eq!(table.entries[1], Default::default());
}

#[test]
fn a_read_of_the_rom_is_the_slice() {
    let Some(bytes) = rom() else {
        eprintln!("skipped: BT_ROM is not set");
        return;
    };
    let rom = RomImage(&bytes);
    // Across the 128 KB cut of the original's read, at the end of the image.
    for (offset, len) in [(0x5188u32, 0x1800usize), (0x1_0000, 0x4_0001), (0x20000, 1)] {
        let mut dst = vec![0u8; len];
        rom.read(offset, &mut dst);
        assert_eq!(dst[..], bytes[offset as usize..offset as usize + len]);
    }
    let last = bytes.len() as u32 - 8;
    assert_eq!(
        rom.read_word(last + 4),
        u32::from_be_bytes(bytes[bytes.len() - 4..].try_into().unwrap())
    );
}
