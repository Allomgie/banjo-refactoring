//! Acceptance test of `bt_assets::level::stream` against the developer's ROM
//! (R-1.6): the set-up asset of every map opens through the asset cache (the
//! encrypted loader, decryption and inflate, is the one of `bt_rom`), the
//! stream reads it the way the world loop does at its start (the first tag is
//! one the loop knows), the asset is held while the stream is open, and
//! closing the stream gives the hold back. Skipped without a ROM: set
//! `BT_ROM` to the path of the NTSC-U ROM (a `.z64` file). Nothing of the ROM
//! is written or printed.
//!
//! That the port does what the original does is the oracle test of the runner
//! (`port_tests/tests/level_stream.rs`); it cannot read the assets themselves,
//! because the loader of the encrypted set-up assets is a stub there (a later
//! wave ports the gldb overlay).

use bt_assets::cache::{AnimatedTextures, AssetCache, AssetData, EncryptedAssetLoader};
use bt_assets::level::stream::{Reader, SETUP_ASSET_BASE};
use bt_core::time::FrameCounter;
use bt_rom::compression::{NO_LIMIT, inflate};
use bt_rom::crypt::{Cic6105, decrypt_asset};
use bt_rom::read::RomImage;
use bt_rom::tables::{asset_type, rom_offset, stored_size};

/// The maps the world loop is called for (`gsworld`): the ids of the map
/// enum, `MAP_A0_NULL` to `MAP_1A9_JRL_SEA_BOTTOM`.
const FIRST_MAP: i32 = 0xA0;
const LAST_MAP: i32 = 0x1A9;
/// The tags the world loop dispatches on (it also stops at 0).
const WORLD_TAGS: std::ops::RangeInclusive<u8> = 0..=7;

fn rom() -> Option<Vec<u8>> {
    let path = std::env::var_os("BT_ROM")?;
    Some(std::fs::read(path).expect("BT_ROM is not readable"))
}

/// The loader of the encrypted assets (the gldb overlay): read the stored
/// bytes, decrypt them, inflate them.
struct Gldb<'a>(RomImage<'a>);

impl EncryptedAssetLoader for Gldb<'_> {
    fn load(&mut self, id: i32) -> (AssetData, i32) {
        let size = stored_size(&self.0, id) as usize;
        let start = rom_offset(&self.0, id) as usize;
        let mut bytes = self.0.0[start..start + size + (size & 1)].to_vec();
        decrypt_asset(&mut Cic6105, id, &mut bytes, size as i32);
        bytes.truncate(size);
        let inflated = inflate(&bytes, NO_LIMIT)
            .unwrap_or_else(|f| panic!("asset {id} does not inflate: {:?}", f.error));
        let data = inflated.data().to_vec();
        let length = data.len() as i32;
        (AssetData::from_vec(data), length)
    }
}

/// The set-up assets are not models, so no animated-texture slot is used.
struct NoTextures;

impl AnimatedTextures for NoTextures {
    fn allocate(&mut self) -> u8 {
        unreachable!("a set-up asset is not a model")
    }
    fn set_animation(&mut self, _slot: u8, _asset: &AssetData, _offset: i32) {
        unreachable!("a set-up asset is not a model")
    }
    fn free(&mut self, _slot: u8) {
        unreachable!("a set-up asset is not a model")
    }
}

#[test]
fn the_setup_asset_of_every_map_opens_reads_and_closes() {
    let Some(bytes) = rom() else {
        eprintln!("skipped: BT_ROM is not set");
        return;
    };
    let rom = RomImage(&bytes);
    let frames = FrameCounter::from_frames(1);
    let mut opened = 0usize;
    let mut cache = AssetCache::default();
    for map in FIRST_MAP..=LAST_MAP {
        let id = map + SETUP_ASSET_BASE;
        if stored_size(&rom, id) <= 0 {
            continue;
        }
        let mut reader = Reader::open_map_setup(
            &mut cache,
            &rom,
            &frames,
            &mut Gldb(RomImage(&bytes)),
            &mut NoTextures,
            map,
        )
        .unwrap_or_else(|| panic!("the set-up asset {id} of map {map:#x} does not load"));
        assert_eq!(reader.asset_id(), Some(id as i16));
        assert!(!reader.data().is_empty(), "map {map:#x}: empty asset");
        // The stream holds the entry while it is open.
        let index = cache.aged.find(id).expect("the asset is cached");
        assert_eq!(cache.aged.entries[index].holds, 1, "map {map:#x}");
        assert_eq!(cache.aged.entries[index].pins, 1, "map {map:#x}");
        // The world loop asks for its tags one after the other: the first tag of the
        // data is one of them (the byte is read once, and the tag a failed match
        // leaves is offered to the next call).
        assert!(
            WORLD_TAGS.clone().any(|tag| reader.next_tag_is(tag)),
            "map {map:#x}: the first tag is not a tag of the world loop"
        );
        assert_eq!(reader.position(), 1);
        assert_eq!(reader.peeked(), None);
        assert_eq!(
            asset_type(&rom, id),
            10,
            "map {map:#x}: the set-up asset is the encrypted type"
        );
        // Closing gives the hold back, and the entry goes (nothing else holds it).
        let eviction = reader.close(&mut cache, &frames, &mut NoTextures);
        assert!(eviction.is_some(), "map {map:#x}");
        assert!(
            !cache.aged.contains(id) || cache.aged.holds_of(id) == Some(0),
            "map {map:#x}: the hold stays"
        );
        opened += 1;
    }
    assert!(opened > 100, "only {opened} maps have a set-up asset");
    eprintln!("{opened} set-up assets opened and closed");
}
