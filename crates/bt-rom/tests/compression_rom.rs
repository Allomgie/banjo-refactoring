//! Acceptance test of `bt_rom::compression` against the developer's ROM
//! (R-1.6): every compressed asset of the supported ROM, the encrypted ones
//! (type 10) after decryption, inflates without error, to the size its header
//! announces (at most 15 bytes less), and uses its stored bytes and no more
//! than the rounding to an even size. Skipped without a ROM: set `BT_ROM` to
//! the path of the NTSC-U ROM (a `.z64` file). Nothing of the ROM is written
//! anywhere. That the port inflates every asset exactly as the original does
//! is the oracle test of the runner (`port_tests/tests/compression.rs`).

use bt_rom::compression::{NO_LIMIT, inflate, inflated_size};
use bt_rom::crypt::{Cic6105, decrypt_asset};
use bt_rom::read::RomImage;
use bt_rom::tables::{asset_count, asset_type, is_compressed, rom_offset, stored_size};

/// The type of the encrypted assets (`bt_rom::crypt`).
const TYPE_ENCRYPTED: u32 = 10;

fn rom() -> Option<Vec<u8>> {
    let path = std::env::var_os("BT_ROM")?;
    Some(std::fs::read(path).expect("BT_ROM is not readable"))
}

#[test]
fn every_compressed_asset_inflates_to_its_announced_size() {
    let Some(bytes) = rom() else {
        eprintln!("skipped: BT_ROM is not set");
        return;
    };
    let image = RomImage(&bytes);
    let mut cic = Cic6105;
    let mut inflated_assets = 0;
    let mut total = 0usize;
    for id in 0..asset_count() {
        let size = stored_size(&image, id) as usize;
        if size == 0 {
            continue;
        }
        let start = rom_offset(&image, id) as usize;
        let stored = if asset_type(&image, id) == TYPE_ENCRYPTED {
            // The loader reads the size rounded up to even.
            let mut stored = bytes[start..start + size + (size & 1)].to_vec();
            decrypt_asset(&mut cic, id, &mut stored, size as i32);
            stored
        } else if is_compressed(&image, id) {
            bytes[start..start + size].to_vec()
        } else {
            continue;
        };
        let inflated =
            inflate(&stored, NO_LIMIT).unwrap_or_else(|f| panic!("asset {id:#x}: {:?}", f.error));
        let announced = inflated_size(&stored);
        assert!(
            (announced.saturating_sub(15)..=announced).contains(&inflated.len()),
            "asset {id:#x}: announced {announced}, inflated {}",
            inflated.len()
        );
        assert!(
            inflated.input_len() <= stored.len(),
            "asset {id:#x}: read past the stored bytes"
        );
        assert_eq!(inflated.written().len(), inflated.len(), "asset {id:#x}");
        inflated_assets += 1;
        total += inflated.len();
    }
    assert!(
        inflated_assets > 10_000,
        "only {inflated_assets} compressed assets"
    );
    eprintln!(
        "{inflated_assets} assets inflate, {} KB in all",
        total / 1024
    );
}
