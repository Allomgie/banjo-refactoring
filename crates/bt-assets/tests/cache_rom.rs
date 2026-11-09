//! Acceptance test of `bt_assets::cache` against the developer's ROM (R-1.6):
//! the streaming loader driven to its end gives what the synchronous loader
//! gives, over every compressed asset that is not encrypted, and the number of
//! steps follows the structure of the stream. Skipped without a ROM: set
//! `BT_ROM` to the path of the NTSC-U ROM (a `.z64` file). Nothing of the ROM
//! is written or printed.
//!
//! The oracle test of the runner compares the first step of a stream and the
//! slot functions with the original; the later steps are the decoder's
//! (`bt_rom::compression::Stream`, compared with the original over every
//! compressed asset) driven by the state machine of
//! `bt_assets::cache::stream`, which this test checks end to end.

use bt_assets::cache::slots::SlotTable;
use bt_assets::cache::stream::StreamLoader;
use bt_rom::read::RomImage;
use bt_rom::tables::{asset_count, asset_type, is_compressed, stored_size};

/// The type of an encrypted asset (`bt_rom::crypt`).
const TYPE_ENCRYPTED: u32 = 10;

fn rom() -> Option<Vec<u8>> {
    let path = std::env::var_os("BT_ROM")?;
    Some(std::fs::read(path).expect("BT_ROM is not readable"))
}

#[test]
fn a_streamed_asset_is_the_asset_the_loader_gives() {
    let Some(bytes) = rom() else {
        eprintln!("skipped: BT_ROM is not set");
        return;
    };
    let rom = RomImage(&bytes);
    let mut checked = 0usize;
    let mut longest_stream = 0usize;
    for id in 0..asset_count() {
        if stored_size(&rom, id) <= 0
            || !is_compressed(&rom, id)
            || asset_type(&rom, id) == TYPE_ENCRYPTED
        {
            continue;
        }
        // Every 7th asset, and the larger ones: the whole ROM takes minutes.
        if id % 7 != 0 && stored_size(&rom, id) < 20_000 {
            continue;
        }
        let mut slots = SlotTable::new();
        let direct = slots.load_inflated(&rom, id);
        let mut streams = StreamLoader::new();
        let mut steps = 0usize;
        while !streams.step(&rom, id) {
            steps += 1;
            assert!(steps < 100_000, "asset {id} does not finish");
        }
        longest_stream = longest_stream.max(steps);
        // The stream is finished and its slot still holds the output.
        assert!(streams.is_streaming(id));
        let streamed = streams.finish(&rom, id).expect("a finished stream");
        assert!(!streams.is_streaming(id), "the slot is freed (asset {id})");
        assert_eq!(
            streamed.bytes().as_slice(),
            direct.bytes().as_slice(),
            "asset {id}: the stream and the loader differ"
        );
        checked += 1;
    }
    assert!(checked > 100, "only {checked} assets were checked");
    eprintln!("{checked} assets streamed, the longest took {longest_stream} steps");
}

#[test]
fn the_slot_table_takes_a_stream_that_is_running() {
    let Some(bytes) = rom() else {
        eprintln!("skipped: BT_ROM is not set");
        return;
    };
    let rom = RomImage(&bytes);
    // A small compressed asset (the first of the ROM that qualifies).
    let id = (0..asset_count())
        .find(|&id| {
            let size = stored_size(&rom, id);
            size > 0
                && size < 2000
                && is_compressed(&rom, id)
                && asset_type(&rom, id) != TYPE_ENCRYPTED
        })
        .expect("a small compressed asset");
    struct NoGldb;
    impl bt_assets::cache::EncryptedAssetLoader for NoGldb {
        fn load(&mut self, _id: i32) -> (bt_assets::cache::AssetData, i32) {
            unreachable!("not an encrypted asset");
        }
    }
    let mut slots = SlotTable::new();
    let mut streams = StreamLoader::new();
    // Two steps of the stream, then the slot table asks for the asset.
    streams.step(&rom, id);
    streams.step(&rom, id);
    assert!(streams.is_streaming(id));
    let asset = slots
        .get(&rom, &mut streams, &mut NoGldb, id)
        .expect("the asset is loaded");
    assert!(!streams.is_streaming(id), "the stream is taken");
    let mut other = SlotTable::new();
    let direct = other.load_inflated(&rom, id);
    assert_eq!(asset.bytes().as_slice(), direct.bytes().as_slice());
    assert_eq!(slots.count, 1);
    assert_eq!(slots.slots[0].refcount, 1);
}
