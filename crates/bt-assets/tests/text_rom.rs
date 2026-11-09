//! Acceptance test of `bt_assets::text` and `bt_assets::texture::model_textures`
//! against the developer's ROM (R-1.6): the checks that the original lacks
//! (see the module docs) never fire on real data. Skipped without a ROM: set
//! `BT_ROM` to the path of the NTSC-U ROM (a `.z64` file). Nothing of the ROM
//! is written anywhere or printed.
//!
//! - Every text asset (the ids 0x1848 to 0x1C6B, asset type 3) has its
//!   language-0 block inside the asset, and a search for every string number
//!   walks entries that lie inside the asset.
//! - Every model whose texture section has the flag loads its textures, and
//!   they fit the size the header declares (the original writes past its block
//!   otherwise). The oracle test of the runner compares the models whose block
//!   fits its served heap; this test covers all of them.

use bt_assets::cache::SlotTable;
use bt_assets::model::Model;
use bt_assets::text::dialog::{has_alternate_marker, language_block_offset};
use bt_assets::text::strings::find_string;
use bt_assets::texture::model_textures::{HEADER_SIZE, LOAD_TEXTURES_FLAG, ModelTextures};
use bt_rom::compression::{NO_LIMIT, inflate};
use bt_rom::read::RomImage;
use bt_rom::tables::{asset_count, asset_type, is_compressed, rom_offset, stored_size};

const TYPE_MODEL: u32 = 0;
const TYPE_TEXT: u32 = 3;
const TEXT_IDS: std::ops::RangeInclusive<i32> = 0x1848..=0x1C6B;

fn rom() -> Option<Vec<u8>> {
    let path = std::env::var_os("BT_ROM")?;
    Some(std::fs::read(path).expect("BT_ROM is not readable"))
}

/// The inflated bytes of asset `id`.
fn asset(bytes: &[u8], id: i32) -> Vec<u8> {
    let rom = RomImage(bytes);
    let start = rom_offset(&rom, id) as usize;
    let stored = &bytes[start..start + stored_size(&rom, id) as usize];
    if is_compressed(&rom, id) {
        inflate(stored, NO_LIMIT)
            .unwrap_or_else(|_| panic!("asset {id} does not inflate"))
            .data()
            .to_vec()
    } else {
        stored.to_vec()
    }
}

#[test]
fn every_text_asset_has_its_language_block_inside() {
    let Some(bytes) = rom() else {
        eprintln!("skipped: BT_ROM is not set");
        return;
    };
    let rom = RomImage(&bytes);
    let (mut tables, mut strings_found, mut searched, mut not_a_string_table) = (0, 0, 0, 0);
    let mut marked_strings = 0;
    for id in TEXT_IDS {
        if asset_type(&rom, id) != TYPE_TEXT || stored_size(&rom, id) <= 0 {
            continue;
        }
        let data = asset(&bytes, id);
        if data.len() < 3 {
            continue;
        }
        let block = language_block_offset(&data, 0);
        assert!(block < data.len(), "asset {id}: the block is outside");
        tables += 1;
        // The search of a string table reads only entries inside the asset.
        // (A search that leaves the asset panics: caught, counted, and none
        // does.)
        let found = std::panic::catch_unwind(|| {
            let strings: Vec<_> = (-128..=127)
                .filter_map(|number| find_string(&data, number, 0))
                .collect();
            let marked = strings
                .iter()
                .filter(|s| has_alternate_marker(&data[s.offset..s.offset + s.len]))
                .count();
            (strings.len(), marked)
        });
        match found {
            Ok((count, marked)) => {
                strings_found += count;
                marked_strings += marked;
                searched += 1;
            }
            Err(_) => not_a_string_table += 1,
        }
    }
    eprintln!(
        "{tables} text assets, {searched} searched without leaving the asset ({strings_found} strings found by number, {marked_strings} with the alternate-text marker), {not_a_string_table} leave the asset"
    );
    assert!(tables > 400, "only {tables} text assets");
    assert_eq!(
        not_a_string_table, 0,
        "a text asset is searched out of its bounds"
    );
    assert!(strings_found > 1000, "only {strings_found} strings found");
}

#[test]
fn every_model_texture_section_loads_and_fits_its_declared_size() {
    let Some(bytes) = rom() else {
        eprintln!("skipped: BT_ROM is not set");
        return;
    };
    let rom = RomImage(&bytes);
    let (mut sections, mut textures, mut largest_block) = (0, 0, 0usize);
    for id in 0..asset_count() {
        if asset_type(&rom, id) != TYPE_MODEL || stored_size(&rom, id) <= 0 {
            continue;
        }
        let model = Model::new(asset(&bytes, id));
        let Ok(start) = usize::try_from(model.texture_section_offset()) else {
            continue;
        };
        if start == 0 || start + HEADER_SIZE > model.as_bytes().len() {
            continue;
        }
        let section = &model.as_bytes()[start..];
        if i16::from_be_bytes([section[6], section[7]]) & LOAD_TEXTURES_FLAG == 0 {
            continue;
        }
        let mut slots = SlotTable::new();
        let loaded = ModelTextures::load(&mut slots, &rom, Some(section))
            .unwrap_or_else(|| panic!("model {id}: the flag is set but nothing loads"));
        // The textures fit the declared size (packed_block panics otherwise).
        let block = loaded.packed_block();
        largest_block = largest_block.max(block.len());
        textures += loaded.textures.len();
        sections += 1;
    }
    eprintln!(
        "{sections} sections with {textures} textures, the largest block {largest_block} bytes"
    );
    assert!(sections > 100, "only {sections} sections");
}
