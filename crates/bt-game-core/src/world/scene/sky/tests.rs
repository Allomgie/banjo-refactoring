//! Unit tests of `world::scene::sky`. The tables' values are the tests' own, not the overlay's.

use super::*;
use crate::world::scene::Scene;
use crate::world::scene::sky_layers::SkyLayer;

/// A world that records every service call and answers from small tables of
/// the test.
#[derive(Default)]
struct Rec {
    scene: Scene,
    log: Vec<String>,
    map: u16,
    /// The bounds the layers' vertex lists answer, in the order they are asked.
    bounds: Vec<(IntVec3, IntVec3)>,
    /// Whether the models have a mesh-group section.
    groups: bool,
    /// An id the cache cannot give.
    missing: Option<i16>,
}

impl SceneState for Rec {
    fn scene(&self) -> &Scene {
        &self.scene
    }

    fn scene_mut(&mut self) -> &mut Scene {
        &mut self.scene
    }
}

impl SkyServices for Rec {
    fn current_map(&mut self) -> MapId {
        MapId(self.map)
    }

    fn cached_asset(&mut self, id: i16) -> Option<AssetRef> {
        self.log.push(format!("asset {id}"));
        (self.missing != Some(id)).then_some(AssetRef(0x1000 + u32::from(id.cast_unsigned())))
    }

    fn hold_last_asset(&mut self, hold: bool) {
        self.log.push(format!("hold last {hold}"));
    }

    fn pin_last_asset(&mut self, pin: bool) {
        self.log.push(format!("pin last {pin}"));
    }

    fn hold_asset(&mut self, id: i16, hold: bool) {
        self.log.push(format!("hold {id} {hold}"));
    }

    fn pin_asset(&mut self, id: i16, pin: bool) {
        self.log.push(format!("pin {id} {pin}"));
    }

    fn free_asset(&mut self, id: i16) {
        self.log.push(format!("free asset {id}"));
    }

    fn mark_map_asset(&mut self) {
        self.log.push("mark".into());
    }

    fn model_section(&mut self, model: AssetRef, section: Section) -> Option<ModelSectionRef> {
        assert_eq!(section, Section::VertexGroups);
        self.log.push(format!("section {:#x}", model.0));
        self.groups.then_some(ModelSectionRef(model.0 + 1))
    }

    fn model_vertices(&mut self, model: AssetRef) -> VertexBufferRef {
        self.log.push(format!("vertices {:#x}", model.0));
        VertexBufferRef(model.0 + 0x100)
    }

    fn vertex_bounds(&mut self, vertices: VertexBufferRef) -> (IntVec3, IntVec3) {
        self.log.push(format!("bounds {:#x}", vertices.0));
        self.bounds.remove(0)
    }

    fn copy_vertex_list(&mut self, vertices: VertexBufferRef) -> Option<VertexBufferRef> {
        self.log.push(format!("copy {:#x}", vertices.0));
        Some(VertexBufferRef(vertices.0 + 0x100))
    }

    fn free_vertex_list(&mut self, vertices: VertexBufferRef) {
        self.log.push(format!("free vertices {:#x}", vertices.0));
    }

    fn new_mesh_groups(&mut self, model_asset: i16) -> MeshGroupsRef {
        self.log.push(format!("groups {model_asset}"));
        MeshGroupsRef(0x2000 + u32::from(model_asset.cast_unsigned()))
    }

    fn free_mesh_groups(&mut self, groups: MeshGroupsRef) {
        self.log.push(format!("free groups {:#x}", groups.0));
    }

    fn create_mesh_effects(&mut self, owner: MeshGroupsRef, host: MeshEffectHost) {
        self.log.push(format!("effects {:#x} {}", owner.0, host.0));
    }

    fn load_model_textures(&mut self, model: AssetRef) -> Option<TextureBlockRef> {
        self.log.push(format!("textures {:#x}", model.0));
        Some(TextureBlockRef(model.0 + 0x200))
    }

    fn free_textures(&mut self, textures: TextureBlockRef) {
        self.log.push(format!("free textures {:#x}", textures.0));
    }

    fn new_model_points(&mut self) -> ModelPointsHandle {
        self.log.push("points".into());
        ModelPointsHandle(0x3000)
    }

    fn remove_model_points(&mut self, points: ModelPointsHandle) {
        self.log.push(format!("free points {:#x}", points.0));
    }
}

fn layer(model: i16, scale: f32, turn_rate: f32, second_vertex_set: i32) -> SkyLayerRow {
    SkyLayerRow {
        model,
        scale,
        turn_rate,
        second_vertex_set,
    }
}

/// A table of two rows (maps 7 and 9) and the terminator row.
fn table() -> SkyTable {
    SkyTable {
        rows: vec![
            SkyRow {
                map: 7,
                layers: [layer(21, 1.5, 0.25, 0), layer(22, 2.5, -0.5, 1)],
            },
            SkyRow {
                map: 9,
                layers: [layer(31, 3.0, 1.0, 1), layer(0, 9.0, 9.0, 1)],
            },
            SkyRow {
                map: 0,
                layers: [layer(41, 0.5, 0.5, 0), SkyLayerRow::default()],
            },
        ],
    }
}

fn world(map: u16) -> Rec {
    Rec {
        scene: Scene {
            sky_table: table(),
            ..Scene::default()
        },
        map,
        groups: true,
        ..Rec::default()
    }
}

fn corner(x: i32, y: i32, z: i32) -> IntVec3 {
    IntVec3::new(x, y, z)
}

#[test]
fn the_row_of_a_map_is_found_or_the_terminator_answers() {
    let table = table();
    assert_eq!(table.row(MapId(7)).layers[0].model, 21);
    assert_eq!(table.row(MapId(9)).layers[0].model, 31);
    let terminator = table.row(MapId(8));
    assert_eq!(terminator.map, 0);
    assert_eq!(terminator.layers[0].model, 41);
    assert_eq!(table.row(MapId(0)).map, 0);
}

#[test]
fn an_early_terminator_hides_the_rows_behind_it() {
    let mut table = table();
    table.rows.insert(0, SkyRow::default());
    assert_eq!(table.row(MapId(7)).map, 0);
    assert_eq!(table.row(MapId(7)).layers[0].model, 0);
}

#[test]
#[should_panic(expected = "sky table: no terminator row")]
fn a_table_without_a_terminator_panics() {
    let mut table = table();
    table.rows.pop();
    let _ = table.row(MapId(8));
}

#[test]
fn the_default_table_is_the_terminator_alone() {
    let table = SkyTable::default();
    assert_eq!(table.rows.len(), 1);
    assert_eq!(table.row(MapId(5)).layers[0].model, 0);
}

fn put(bytes: &mut [u8], at: usize, value: &[u8]) {
    bytes[at..at + value.len()].copy_from_slice(value);
}

#[test]
fn the_table_is_read_from_its_bytes_up_to_the_terminator() {
    let mut bytes = vec![0u8; 3 * ROW_SIZE + 4];
    put(&mut bytes, 0, &7i16.to_be_bytes());
    put(&mut bytes, 4, &21i16.to_be_bytes());
    put(&mut bytes, 8, &1.5f32.to_be_bytes());
    put(&mut bytes, 0xC, &0.25f32.to_be_bytes());
    put(&mut bytes, 0x10, &1i32.to_be_bytes());
    put(&mut bytes, 0x14, &22i16.to_be_bytes());
    put(&mut bytes, 0x18, &2.5f32.to_be_bytes());
    put(&mut bytes, 0x1C, &(-0.5f32).to_be_bytes());
    put(&mut bytes, 0x20, &2i32.to_be_bytes());
    put(&mut bytes, ROW_SIZE, &9i16.to_be_bytes());
    put(&mut bytes, ROW_SIZE + 4, &31i16.to_be_bytes());
    // the third row is the terminator; a fourth one, if any, is never read
    put(&mut bytes, 2 * ROW_SIZE + 4, &41i16.to_be_bytes());
    let table = SkyTable::from_bytes(&bytes);
    assert_eq!(table.rows.len(), 3);
    assert_eq!(table.rows[0].map, 7);
    assert_eq!(table.rows[0].layers[0], layer(21, 1.5, 0.25, 1));
    assert_eq!(table.rows[0].layers[1], layer(22, 2.5, -0.5, 2));
    assert_eq!(table.rows[1].layers[0].model, 31);
    assert_eq!(table.rows[2].map, 0);
    assert_eq!(table.rows[2].layers[0].model, 41);
}

#[test]
#[should_panic(expected = "sky table: no terminator row")]
fn bytes_without_a_terminator_panic() {
    let mut bytes = vec![0u8; 2 * ROW_SIZE];
    put(&mut bytes, 0, &1i16.to_be_bytes());
    put(&mut bytes, ROW_SIZE, &2i16.to_be_bytes());
    let _ = SkyTable::from_bytes(&bytes);
}

#[test]
fn a_two_layer_sky_loads_in_the_originals_order() {
    let mut world = world(7);
    world.bounds = vec![
        (corner(-30, 2, 0), corner(10, -50, 1)),
        (corner(5, 5, 5), corner(6, 60, -7)),
    ];
    load_sky_layers(&mut world);
    assert_eq!(
        world.log,
        [
            "asset 21",
            "textures 0x1015",
            "hold last true",
            "pin last true",
            "section 0x1015",
            "groups 21",
            "effects 0x2015 3",
            "points",
            "vertices 0x1015",
            "bounds 0x1115",
            "asset 22",
            "textures 0x1016",
            "hold last true",
            "pin last true",
            "section 0x1016",
            "groups 22",
            "effects 0x2016 3",
            "points",
            "vertices 0x1016",
            "bounds 0x1116",
            "mark",
            "copy 0x1116",
        ]
    );
    let sky = world.scene.sky;
    assert_eq!(sky.layers[0].model, Some(AssetRef(0x1015)));
    assert_eq!(sky.layers[0].textures, Some(TextureBlockRef(0x1215)));
    assert_eq!(sky.layers[0].mesh_groups, Some(MeshGroupsRef(0x2015)));
    assert_eq!(sky.layers[0].points, Some(ModelPointsHandle(0x3000)));
    assert_eq!(
        sky.layers[0].vertex_sets,
        [Some(VertexBufferRef(0x1115)), None]
    );
    assert_eq!(sky.layers[0].scale, 1.5);
    assert_eq!(sky.layers[0].turn_rate, 0.25);
    assert_eq!(
        sky.layers[1].vertex_sets,
        [Some(VertexBufferRef(0x1116)), Some(VertexBufferRef(0x1216))]
    );
    assert_eq!(sky.layers[1].scale, 2.5);
    assert_eq!(sky.layers[1].turn_rate, -0.5);
}

#[test]
fn the_far_distance_is_the_length_of_the_grown_extent_plus_the_margin() {
    let mut world = world(7);
    // the extent grows to 30, 50, 7 by the absolute values of the corners
    world.bounds = vec![
        (corner(-30, 2, 0), corner(10, -50, 1)),
        (corner(5, 5, 5), corner(6, 40, -7)),
    ];
    world.scene.sky.far = 1.0;
    world.scene.sky.time = 5.0;
    load_sky_layers(&mut world);
    // sqrt(30 * 30 + 50 * 50 + 7 * 7) = 58.7 truncates to 58
    assert_eq!(world.scene.sky.far, (58 + FAR_MARGIN) as f32);
    assert_eq!(world.scene.sky.time, 0.0);
}

#[test]
fn every_part_selector_is_one_and_the_highest_part_is_one() {
    let mut world = world(7);
    world.bounds = vec![
        (corner(0, 0, 0), corner(1, 1, 1)),
        (corner(0, 0, 0), corner(1, 1, 1)),
    ];
    world.scene.sky.part_selectors.highest = 40;
    world.scene.sky.part_selectors.values = [9; PartSelectors::CAPACITY];
    load_sky_layers(&mut world);
    let selectors = world.scene.sky.part_selectors;
    assert_eq!(selectors.highest, 1);
    assert!(selectors.values.iter().all(|value| *value == 1));
}

#[test]
fn a_layer_with_textures_keeps_them_and_a_layer_without_a_model_is_cleared() {
    let mut world = world(9);
    world.bounds = vec![(corner(1, 2, 3), corner(4, 5, 6))];
    world.scene.sky.layers[0].textures = Some(TextureBlockRef(0x77));
    world.scene.sky.layers[1] = SkyLayer {
        points: Some(ModelPointsHandle(1)),
        mesh_groups: Some(MeshGroupsRef(2)),
        model: Some(AssetRef(3)),
        textures: Some(TextureBlockRef(4)),
        vertex_sets: [Some(VertexBufferRef(5)), Some(VertexBufferRef(6))],
        turn_rate: 7.0,
        scale: 8.0,
        vertex_set: 1,
    };
    load_sky_layers(&mut world);
    assert!(!world.log.iter().any(|call| call.starts_with("textures")));
    let sky = world.scene.sky;
    assert_eq!(sky.layers[0].textures, Some(TextureBlockRef(0x77)));
    // the cleared layer keeps its textures, its scale and its turn rate
    assert_eq!(
        sky.layers[1],
        SkyLayer {
            textures: Some(TextureBlockRef(4)),
            turn_rate: 7.0,
            scale: 8.0,
            ..SkyLayer::default()
        }
    );
}

#[test]
fn a_model_without_a_mesh_group_section_gets_no_groups() {
    let mut world = world(7);
    world.groups = false;
    world.bounds = vec![
        (corner(1, 1, 1), corner(2, 2, 2)),
        (corner(1, 1, 1), corner(2, 2, 2)),
    ];
    load_sky_layers(&mut world);
    assert!(!world.log.iter().any(|call| call.starts_with("groups")));
    assert!(!world.log.iter().any(|call| call.starts_with("effects")));
    assert_eq!(world.scene.sky.layers[0].mesh_groups, None);
    assert_eq!(world.scene.sky.layers[1].mesh_groups, None);
}

#[test]
fn a_map_without_a_row_loads_the_terminators_layers() {
    let mut world = world(8);
    world.bounds = vec![(corner(1, 1, 1), corner(2, 2, 2))];
    load_sky_layers(&mut world);
    assert_eq!(world.log.first().map(String::as_str), Some("asset 41"));
    assert_eq!(world.scene.sky.layers[0].scale, 0.5);
    assert_eq!(world.scene.sky.layers[1].model, None);
}

#[test]
#[should_panic(expected = "sky: asset 21 is not available")]
fn an_asset_the_cache_cannot_give_panics() {
    let mut world = world(7);
    world.missing = Some(21);
    load_sky_layers(&mut world);
}

#[test]
#[should_panic(expected = "out of range")]
fn a_bound_the_float_cannot_hold_traps_as_the_console_does() {
    let mut world = world(7);
    world.bounds = vec![
        (corner(i32::MIN, 0, 0), corner(0, 0, 0)),
        (corner(0, 0, 0), corner(0, 0, 0)),
    ];
    load_sky_layers(&mut world);
}

#[test]
fn the_free_undoes_every_layer_and_releases_by_the_current_maps_row() {
    let mut world = world(9);
    // the layers were loaded for map 7; the current map is 9 now (G-L7-15)
    world.scene.sky.layers[0] = SkyLayer {
        points: Some(ModelPointsHandle(0x10)),
        mesh_groups: Some(MeshGroupsRef(0x11)),
        model: Some(AssetRef(0x12)),
        textures: Some(TextureBlockRef(0x13)),
        vertex_sets: [Some(VertexBufferRef(0x14)), Some(VertexBufferRef(0x15))],
        turn_rate: 1.0,
        scale: 2.0,
        vertex_set: 1,
    };
    world.scene.sky.layers[1].model = Some(AssetRef(0x22));
    free_sky_layers(&mut world);
    assert_eq!(
        world.log,
        [
            "free points 0x10",
            "free groups 0x11",
            "free textures 0x13",
            "free vertices 0x15",
            "hold 31 false",
            "pin 31 false",
            "free asset 31",
            "hold 0 false",
            "pin 0 false",
            "free asset 0",
        ]
    );
    let sky = world.scene.sky;
    // the first vertex set is only cleared; scale, turn rate and vertex set stay
    assert_eq!(
        sky.layers[0],
        SkyLayer {
            turn_rate: 1.0,
            scale: 2.0,
            vertex_set: 1,
            ..SkyLayer::default()
        }
    );
    assert_eq!(sky.layers[1].model, None);
}

#[test]
fn the_free_of_an_empty_sky_calls_nothing() {
    let mut world = world(7);
    free_sky_layers(&mut world);
    assert!(world.log.is_empty());
}

#[test]
fn the_textures_of_a_map_replace_the_layers_handles() {
    let mut world = world(1);
    world.scene.sky.layers[0].textures = Some(TextureBlockRef(0x1));
    world.scene.sky.layers[1].textures = Some(TextureBlockRef(0x2));
    load_sky_layer_textures(&mut world, MapId(7));
    assert_eq!(
        world.log,
        [
            "mark",
            "asset 21",
            "textures 0x1015",
            "mark",
            "asset 22",
            "textures 0x1016"
        ]
    );
    assert_eq!(
        world.scene.sky.layers[0].textures,
        Some(TextureBlockRef(0x1215))
    );
    assert_eq!(
        world.scene.sky.layers[1].textures,
        Some(TextureBlockRef(0x1216))
    );
}

#[test]
fn a_layer_without_a_model_keeps_its_textures_when_a_maps_textures_load() {
    let mut world = world(1);
    world.scene.sky.layers[1].textures = Some(TextureBlockRef(0x2));
    load_sky_layer_textures(&mut world, MapId(9));
    assert_eq!(
        world.scene.sky.layers[1].textures,
        Some(TextureBlockRef(0x2))
    );
    assert_eq!(
        world.scene.sky.layers[0].textures,
        Some(TextureBlockRef(0x1000 + 31 + 0x200))
    );
}

#[test]
fn every_map_has_a_sky() {
    for map in [0, 7, 8, 9, 500] {
        let mut world = world(map);
        assert!(map_has_sky(&mut world));
    }
}

#[test]
#[should_panic(expected = "sky table: no terminator row")]
fn the_sky_check_still_looks_the_row_up() {
    // The original runs the row lookup before it answers; a table without a
    // matching row or terminator makes the lookup (not the answer) fail.
    let mut world = world(5);
    world.scene.sky_table = SkyTable {
        rows: vec![SkyRow {
            map: 7,
            ..SkyRow::default()
        }],
    };
    let _ = map_has_sky(&mut world);
}
