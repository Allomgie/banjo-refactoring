//! Acceptance test of `bt_rom::verify` against the developer's ROM (R-1.8,
//! R-1.6): the code checksum over the eight regions of the decompressed NTSC-U
//! ROM equals the values in its build data, so the layout constants of the
//! module (the regions, the segments, the offset of the build data) are right.
//! Skipped without a ROM: set `BT_DECOMPRESSED_ROM` to the path of the
//! decompressed ROM (the decompressed form that the decompilation builds from
//! the developer's ROM). Nothing of the ROM is written anywhere.

use bt_rom::verify::{
    CODE_REGIONS, CodeCrcCheck, CrcSource, DecompressedRom, REGION_COUNT, check_code_regions,
};

fn rom() -> Option<Vec<u8>> {
    let path = std::env::var_os("BT_DECOMPRESSED_ROM")?;
    Some(std::fs::read(path).expect("BT_DECOMPRESSED_ROM is not readable"))
}

#[test]
fn the_code_of_the_supported_rom_matches_its_build_data() {
    let Some(rom) = rom() else {
        eprintln!("skipped: BT_DECOMPRESSED_ROM is not set");
        return;
    };
    assert_eq!(check_code_regions(&DecompressedRom(&rom)), Ok(()));
}

#[test]
fn a_changed_code_byte_is_found_in_its_region() {
    let Some(mut rom) = rom() else {
        eprintln!("skipped: BT_DECOMPRESSED_ROM is not set");
        return;
    };
    // Flip a bit of the first word of every region in turn.
    for (index, region) in CODE_REGIONS.iter().enumerate() {
        let offset = bt_rom::verify::code_rom_offset(region.address).unwrap() as usize;
        let length =
            DecompressedRom(&rom).build_data_word(u32::from(region.build_data_word) * 4 + 8);
        rom[offset] ^= 0x01;
        let result = check_code_regions(&DecompressedRom(&rom));
        rom[offset] ^= 0x01;
        if length == 0 {
            // The build data of one region is empty: nothing is checked.
            assert_eq!(result, Ok(()), "region {index} has no bytes");
            continue;
        }
        // A region can overlap the start of a later one; the first one
        // whose sums differ is reported.
        let found = result.expect_err("the change must be found").region;
        assert!(found <= index, "region {index} reported as {found}");
    }
}

#[test]
fn every_region_is_walked_to_its_end() {
    let Some(rom) = rom() else {
        eprintln!("skipped: BT_DECOMPRESSED_ROM is not set");
        return;
    };
    let source = DecompressedRom(&rom);
    let mut check = CodeCrcCheck::default();
    check.restart(&source);
    let mut steps = 0u64;
    let mut seen = [false; REGION_COUNT];
    while check.region != REGION_COUNT {
        seen[check.region] = true;
        assert!(check.advance(&source));
        steps += 1;
    }
    assert!(seen.iter().all(|s| *s), "every region is visited");
    // One step per word, plus one to compare each region.
    let words: u64 = CODE_REGIONS
        .iter()
        .map(|r| u64::from(source.build_data_word(u32::from(r.build_data_word) * 4 + 8)) / 4)
        .sum();
    assert_eq!(steps, words + REGION_COUNT as u64);
}
