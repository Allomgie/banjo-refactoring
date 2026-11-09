//! Acceptance test of `bt_assets::model` and its submodules against the
//! developer's ROM (R-1.6): every model of the ROM (asset type 0) parses, so
//! the checks that the original lacks (see the module docs) never fire on
//! real data. Skipped without a ROM: set `BT_ROM` to the path of the NTSC-U
//! ROM (a `.z64` file). Nothing of the ROM is written anywhere or printed.

use bt_assets::model::skeleton::Skeleton;
use bt_assets::model::vertex_groups::VertexGroups;
use bt_assets::model::vertex_normals::VertexNormals;
use bt_assets::model::{Model, Section};
use bt_rom::compression::{NO_LIMIT, inflate};
use bt_rom::read::RomImage;
use bt_rom::tables::{asset_count, asset_type, is_compressed, rom_offset, stored_size};

/// The asset type of the models.
const TYPE_MODEL: u32 = 0;

fn rom() -> Option<Vec<u8>> {
    let path = std::env::var_os("BT_ROM")?;
    Some(std::fs::read(path).expect("BT_ROM is not readable"))
}

/// The inflated bytes of every model of the ROM, with its asset id.
fn models(bytes: &[u8]) -> Vec<(i32, Vec<u8>)> {
    let rom = RomImage(bytes);
    (0..asset_count())
        .filter(|&id| asset_type(&rom, id) == TYPE_MODEL && stored_size(&rom, id) > 0)
        .map(|id| {
            let start = rom_offset(&rom, id) as usize;
            let stored = &bytes[start..start + stored_size(&rom, id) as usize];
            let data = if is_compressed(&rom, id) {
                inflate(stored, NO_LIMIT)
                    .unwrap_or_else(|_| panic!("asset {id} does not inflate"))
                    .data()
                    .to_vec()
            } else {
                stored.to_vec()
            };
            (id, data)
        })
        .collect()
}

#[test]
fn every_model_of_the_rom_parses() {
    let Some(bytes) = rom() else {
        eprintln!("skipped: BT_ROM is not set");
        return;
    };
    let models = models(&bytes);
    assert_eq!(models.len(), 1145, "the models of the supported ROM");
    let (mut skeletons, mut groups, mut normals) = (0, 0, 0);
    for (id, data) in models {
        let model = Model::new(data);
        // Every model has a vertex list that fits in the file.
        let list = model
            .vertex_list()
            .unwrap_or_else(|e| panic!("asset {id}: vertex list: {e}"));
        assert_eq!(list.vertex_count(), model.vertex_count(), "asset {id}");
        let section = |s: Section| {
            model
                .section_offset(s)
                .map(|o| &model.as_bytes()[o as usize..])
        };
        if let Some(bytes) = section(Section::Skeleton) {
            Skeleton::parse(bytes).unwrap_or_else(|e| panic!("asset {id}: skeleton: {e}"));
            skeletons += 1;
        }
        if let Some(bytes) = section(Section::VertexGroups) {
            VertexGroups::parse(bytes).unwrap_or_else(|e| panic!("asset {id}: vertex groups: {e}"));
            groups += 1;
        }
        if section(Section::VertexNormals).is_some() {
            VertexNormals::of_model(&model)
                .unwrap_or_else(|e| panic!("asset {id}: vertex normals: {e}"));
            normals += 1;
        }
    }
    // How many models have each section (counts, not content).
    assert_eq!((skeletons, groups, normals), (445, 187, 320));
}
