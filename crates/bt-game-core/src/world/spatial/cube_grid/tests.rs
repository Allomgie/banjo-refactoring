//! Unit tests of the cube grid's set-up: a recording world and a scripted reader, the order of the services and the
//! values the oracle's draws reach rarely.

use super::*;
use crate::actors::framework::props::NodeLinks;
use crate::world::spatial::Spatial;
use bt_assets::level::stream::Reader;
use std::collections::VecDeque;

/// A world that records every service call as a line of text and answers from its fields.
#[derive(Default)]
struct World {
    spatial: Spatial<World>,
    log: Vec<String>,
    cube_size: i32,
    map: u16,
    bounds: ([i32; 3], [i32; 3]),
    runs: Vec<Vec<u32>>,
}

impl SpatialState for World {
    fn spatial(&self) -> &Spatial<Self> {
        &self.spatial
    }
    fn spatial_mut(&mut self) -> &mut Spatial<Self> {
        &mut self.spatial
    }
}

impl World {
    fn note(&mut self, text: impl Into<String>) {
        self.log.push(text.into());
    }
}

impl CubeGridWorld for World {
    fn gather_spawn_props(&mut self, cube: CubeRef, table: &mut [u32], total: &mut i32) {
        self.note(format!("gather {} {}", cube.0, table.len()));
        table[*total as usize] = cube.0 as u32 + 1;
        *total += 1;
    }
    fn spawn_gathered(&mut self, table: &[u32], total: i32) {
        self.note(format!(
            "spawn {total} {} {:?}",
            table.len(),
            &table[..total as usize]
        ));
    }
    fn map_cube_size(&mut self) -> i32 {
        self.cube_size
    }
    fn grid_bounds(&mut self, low: &mut IntVec3, high: &mut IntVec3, cube_size: i32) {
        self.note(format!("bounds {cube_size}"));
        *low = IntVec3::new(self.bounds.0[0], self.bounds.0[1], self.bounds.0[2]);
        *high = IntVec3::new(self.bounds.1[0], self.bounds.1[1], self.bounds.1[2]);
    }
    fn reset_cube(&mut self, cube: CubeRef, cell: Option<IntVec3>) {
        match cell {
            Some(cell) => self.note(format!("reset {} {},{},{}", cube.0, cell.x, cell.y, cell.z)),
            None => self.note(format!("reset {} outside", cube.0)),
        }
    }
    fn current_map(&mut self) -> MapId {
        MapId(self.map)
    }
    fn register_collision_providers(&mut self, cell_size: f32) {
        self.note(format!("providers {cell_size}"));
    }
    fn init_trigger_kinds(&mut self) {
        self.note("init kinds");
    }
    fn forget_carried_players(&mut self) {
        self.note("forget");
    }
    fn free_cube_props(&mut self, cube: CubeRef) {
        self.note(format!("free {}", cube.0));
    }
    fn add_node_prop(&mut self, bytes: &[u8]) {
        self.note(format!("node {} {}", bytes.len(), bytes[0]));
    }
    fn add_actor_prop(&mut self, bytes: &[u8]) {
        self.note(format!("actor {} {}", bytes.len(), bytes[0]));
    }
    fn collect_trigger_kinds(&mut self) {
        self.note("collect kinds");
    }
    fn set_up_cube_collectibles(&mut self, cube: CubeRef) {
        self.note(format!("collectibles {}", cube.0));
    }
    fn register_cube_zones(&mut self, cube: CubeRef, pass: i32) {
        self.note(format!("zones {} {pass}", cube.0));
    }
    fn merge_zone_groups(&mut self) {
        self.note("merge");
    }
    fn sort_zone_volumes(&mut self) {
        self.note("sort");
    }
    fn finish_zone_bounds(&mut self) {
        self.note("finish");
    }
    fn cube_node_props(&mut self, cube: CubeRef) -> Vec<NodeProp> {
        self.runs
            .get(cube.0 as usize)
            .map(|run| {
                run.iter()
                    .map(|&word| NodeProp {
                        links: NodeLinks(word),
                        ..NodeProp::default()
                    })
                    .collect()
            })
            .unwrap_or_default()
    }
}

/// A reader that answers from queues (an empty queue answers no) and fills what it reads with a counter.
#[derive(Default)]
struct Script {
    tags: VecDeque<bool>,
    counts: VecDeque<Option<u8>>,
    words: VecDeque<Option<u32>>,
    triples: VecDeque<Option<[u32; 3]>>,
    log: Vec<String>,
    fill: u8,
}

impl SetupStream for Script {
    fn next_tag_is(&mut self, tag: u8) -> bool {
        self.log.push(format!("tag {tag}"));
        self.tags.pop_front().unwrap_or(false)
    }
    fn expect_u8(&mut self, tag: u8) -> Option<u8> {
        self.log.push(format!("u8 {tag:#x}"));
        self.counts.pop_front().flatten()
    }
    fn expect_bytes(&mut self, tag: u8, out: &mut [u8]) -> bool {
        self.log.push(format!("bytes {tag:#x} {}", out.len()));
        self.read_bytes(out);
        true
    }
    fn expect_u32(&mut self, tag: u8) -> Option<u32> {
        self.log.push(format!("u32 {tag:#x}"));
        self.words.pop_front().flatten()
    }
    fn expect_u32s(&mut self, tag: u8, out: &mut [u32]) -> bool {
        self.log.push(format!("u32s {tag} {}", out.len()));
        match self.triples.pop_front().flatten() {
            Some(words) => {
                out.copy_from_slice(&words);
                true
            }
            None => false,
        }
    }
    fn read_bytes(&mut self, out: &mut [u8]) {
        self.log.push(format!("read {}", out.len()));
        for byte in out {
            self.fill = self.fill.wrapping_add(1);
            *byte = self.fill;
        }
    }
    fn read_u32s(&mut self, out: &mut [u32]) {
        self.log.push(format!("words {}", out.len()));
        out.copy_from_slice(&[7, 8, 9][..out.len()]);
    }
}

fn world_with_cubes(count: i32) -> World {
    let mut world = World::default();
    world.spatial.grid.cube_count = count;
    world
}

#[test]
fn the_spawn_gathers_every_cube_into_a_table_of_500_words_and_spawns_once() {
    let mut world = world_with_cubes(3);
    spawn_actors_in_cubes(&mut world);
    assert_eq!(
        world.log,
        [
            "gather 0 500",
            "gather 1 500",
            "gather 2 500",
            "spawn 3 500 [1, 2, 3]"
        ]
    );
    let mut empty = world_with_cubes(0);
    spawn_actors_in_cubes(&mut empty);
    assert_eq!(empty.log, ["spawn 0 500 []"]);
}

#[test]
fn the_grid_is_sized_from_the_bounds_and_its_cells_are_reset_x_outermost() {
    let mut world = World {
        cube_size: 500,
        map: 0x136,
        bounds: ([-1, 0, -1], [0, 1, 0]),
        ..World::default()
    };
    build_cube_grid(&mut world);
    let grid = &world.spatial.grid;
    assert_eq!(grid.cube_size, 500);
    assert_eq!(grid.inverse_cube_size, 1.0 / 500.0);
    assert_eq!(
        (grid.min, grid.max),
        (IntVec3::new(-1, 0, -1), IntVec3::new(0, 1, 0))
    );
    assert_eq!(grid.dimensions, IntVec3::new(2, 2, 2));
    assert_eq!(grid.strides, [2, 4]);
    assert_eq!(grid.cube_count, 8);
    assert_eq!(grid.cubes.as_ref().map(Vec::len), Some(8));
    assert_eq!(grid.plain_nodes.len(), 8);
    let expected = [
        "bounds 500",
        "reset 0 -1,0,-1",
        "reset 4 -1,0,0",
        "reset 2 -1,1,-1",
        "reset 6 -1,1,0",
        "reset 1 0,0,-1",
        "reset 5 0,0,0",
        "reset 3 0,1,-1",
        "reset 7 0,1,0",
        "reset -1 outside",
        "providers 200",
        "init kinds",
        "forget",
    ];
    assert_eq!(world.log, expected);
}

#[test]
fn the_large_map_has_the_large_collision_cells() {
    let mut world = World {
        cube_size: 1,
        map: 0xD7,
        ..World::default()
    };
    build_cube_grid(&mut world);
    assert!(world.log.contains(&"providers 1000".to_string()));
    let mut other = World {
        cube_size: 1,
        map: 0xD6,
        ..World::default()
    };
    build_cube_grid(&mut other);
    assert!(other.log.contains(&"providers 200".to_string()));
}

#[test]
fn the_cube_size_is_the_low_halfword_of_the_map_s() {
    let mut world = World {
        cube_size: 40000,
        ..World::default()
    };
    build_cube_grid(&mut world);
    assert_eq!(world.spatial.grid.cube_size, 40000u32 as u16 as i16);
    assert_eq!(world.log[0], "bounds -25536");
}

#[test]
fn the_free_releases_every_cube_then_the_outside_and_drops_the_arrays() {
    let mut world = world_with_cubes(2);
    world.spatial.grid.cubes = Some(vec![Cube::default(); 2]);
    world.spatial.grid.plain_nodes = vec![0; 2];
    free_cube_grid_storage(&mut world);
    assert_eq!(world.log, ["free 0", "free 1", "free -1"]);
    assert!(world.spatial.grid.cubes.is_none());
    assert!(world.spatial.grid.plain_nodes.is_empty());
}

#[test]
fn the_section_reads_every_cell_of_its_box_then_collects_the_kinds() {
    let mut world = World::default();
    let mut script = Script {
        triples: VecDeque::from([Some([0, 0, 0])]),
        tags: VecDeque::from([true, true, true, true]),
        ..Script::default()
    };
    // A stream whose word read gives the high corner (0, 1, 0).
    struct Corner(Script);
    impl SetupStream for Corner {
        fn next_tag_is(&mut self, tag: u8) -> bool {
            self.0.next_tag_is(tag)
        }
        fn expect_u8(&mut self, tag: u8) -> Option<u8> {
            self.0.expect_u8(tag)
        }
        fn expect_bytes(&mut self, tag: u8, out: &mut [u8]) -> bool {
            self.0.expect_bytes(tag, out)
        }
        fn expect_u32(&mut self, tag: u8) -> Option<u32> {
            self.0.expect_u32(tag)
        }
        fn expect_u32s(&mut self, tag: u8, out: &mut [u32]) -> bool {
            self.0.expect_u32s(tag, out)
        }
        fn read_bytes(&mut self, out: &mut [u8]) {
            self.0.read_bytes(out);
        }
        fn read_u32s(&mut self, out: &mut [u32]) {
            self.0.log.push("words 3".into());
            out.copy_from_slice(&[0, 1, 0]);
        }
    }
    script.tags = VecDeque::from([true, true, true, true, true]);
    let mut stream = Corner(script);
    read_cube_section(&mut world, &mut stream);
    // Two cells (x 0, y 0 to 1, z 0): each one's first test of the end tag says yes; then tag 0, then the kinds.
    assert_eq!(
        stream.0.log,
        ["u32s 1 3", "words 3", "tag 1", "tag 1", "tag 0"]
    );
    assert_eq!(world.log, ["collect kinds"]);
}

#[test]
fn the_extra_section_reads_the_extra_props_then_the_end_tag_and_the_kinds() {
    let mut world = World::default();
    let mut script = Script {
        words: VecDeque::from([Some(1), Some(2)]),
        ..Script::default()
    };
    read_cube_extra_section(&mut world, &mut script);
    assert_eq!(
        script.log,
        ["u32 0xa", "read 20", "u32 0x8", "read 24", "tag 1"]
    );
    assert_eq!(
        world.log,
        ["node 20 1", "actor 12 21", "actor 12 33", "collect kinds"]
    );
}

#[test]
fn the_props_are_read_in_whole_records_and_skipped_ones_are_read_but_not_added() {
    let mut world = World::default();
    let mut script = Script {
        counts: VecDeque::from([Some(2), Some(1)]),
        ..Script::default()
    };
    read_cube_props(&mut world, &mut script, false);
    assert_eq!(
        script.log,
        [
            "u8 0xa",
            "bytes 0xb 40",
            "read 40",
            "u8 0x8",
            "bytes 0x9 12",
            "read 12"
        ]
    );
    assert_eq!(world.log, ["node 20 1", "node 20 21", "actor 12 41"]);
    let mut skipping = World::default();
    let mut script = Script {
        counts: VecDeque::from([Some(2), Some(1)]),
        ..Script::default()
    };
    read_cube_props(&mut skipping, &mut script, true);
    assert!(skipping.log.is_empty());
    assert_eq!(script.log.len(), 6);
}

#[test]
fn a_cell_reads_its_records_until_the_end_tag() {
    let mut world = World::default();
    // Not at the end; a record of tag 0 (three words), then not at the end: tag 2 fails and tag 3 is a props record,
    // then the end.
    let mut script = Script {
        tags: VecDeque::from([false, false, true, true]),
        triples: VecDeque::from([Some([1, 2, 3]), None, None]),
        counts: VecDeque::from([Some(1), None]),
        ..Script::default()
    };
    read_cube(&mut world, &mut script, false);
    assert_eq!(
        script.log,
        [
            "tag 1",
            "u32s 0 3",
            "words 3",
            "tag 1",
            "u32s 0 3",
            "u32s 2 3",
            "tag 3",
            "u8 0xa",
            "bytes 0xb 20",
            "read 20",
            "u8 0x8",
            "tag 1",
        ]
    );
    assert_eq!(world.log, ["node 20 1"]);
    let mut at_end = Script {
        tags: VecDeque::from([true]),
        ..Script::default()
    };
    read_cube(&mut world, &mut at_end, false);
    assert_eq!(at_end.log, ["tag 1"]);
}

#[test]
fn a_known_second_record_is_not_a_props_record() {
    let mut world = World::default();
    let mut script = Script {
        tags: VecDeque::from([false, true]),
        triples: VecDeque::from([None, Some([4, 5, 6])]),
        ..Script::default()
    };
    read_cube(&mut world, &mut script, false);
    assert_eq!(script.log, ["tag 1", "u32s 0 3", "u32s 2 3", "tag 1"]);
    assert!(world.log.is_empty());
}

#[test]
fn the_collectibles_are_set_up_per_cube_in_order() {
    let mut world = world_with_cubes(3);
    finish_cubes(&mut world);
    assert_eq!(
        world.log,
        ["collectibles 0", "collectibles 1", "collectibles 2"]
    );
}

#[test]
fn the_zones_are_two_passes_with_the_merge_between_and_the_sort_and_close_after() {
    let mut world = world_with_cubes(2);
    collect_zones_in_cubes(&mut world);
    assert_eq!(
        world.log,
        [
            "zones 0 0",
            "zones 1 0",
            "merge",
            "zones 0 1",
            "zones 1 1",
            "sort",
            "finish"
        ]
    );
}

#[test]
fn the_highest_value_is_the_top_eleven_bits_of_any_node_s_links() {
    let mut world = world_with_cubes(3);
    world.runs = vec![
        vec![5 << 21, 0x1FFFFF],
        vec![],
        vec![9 << 21 | 0x1FFFFF, 3 << 21],
    ];
    assert_eq!(highest_prop_value(&mut world), 9);
    world.runs = vec![vec![0x7FF << 21]];
    assert_eq!(highest_prop_value(&mut world), 0x7FF);
    let mut none = world_with_cubes(0);
    none.runs = vec![vec![u32::MAX]];
    assert_eq!(highest_prop_value(&mut none), 0);
}

/// A stream of tagged records as the readers see them: each trait method of the real reader reads what the same
/// call on the reader's own function reads.
fn tagged_stream() -> Reader {
    use bt_assets::level::stream::Writer;
    let mut writer = Writer::new();
    writer.write_tagged_u8(0xA, 7);
    writer.write_tagged_bytes(0xB, &[1, 2, 3, 4]);
    writer.write_tagged_u32(0xC, 0x1122_3344);
    writer.write_tagged_u32s(0xD, &[5, 6, 7]);
    writer.write_u32s(&[8, 9, 10]);
    writer.write_bytes(&[11, 12]);
    writer.write_tag(1);
    Reader::from_memory(writer.data().to_vec())
}

#[test]
fn the_real_reader_answers_each_method_as_its_own_function() {
    let mut stream = tagged_stream();
    // A wrong tag finds nothing and keeps the tag for the next call.
    assert_eq!(SetupStream::expect_u8(&mut stream, 0xB), None);
    assert_eq!(SetupStream::expect_u8(&mut stream, 0xA), Some(7));
    let mut bytes = [0u8; 4];
    assert!(!SetupStream::expect_bytes(&mut stream, 0xC, &mut bytes));
    assert!(SetupStream::expect_bytes(&mut stream, 0xB, &mut bytes));
    assert_eq!(bytes, [1, 2, 3, 4]);
    assert_eq!(SetupStream::expect_u32(&mut stream, 0xD), None);
    assert_eq!(SetupStream::expect_u32(&mut stream, 0xC), Some(0x1122_3344));
    let mut words = [0u32; 3];
    assert!(!SetupStream::expect_u32s(&mut stream, 0xC, &mut words));
    assert!(SetupStream::expect_u32s(&mut stream, 0xD, &mut words));
    assert_eq!(words, [5, 6, 7]);
    SetupStream::read_u32s(&mut stream, &mut words);
    assert_eq!(words, [8, 9, 10]);
    let mut two = [0u8; 2];
    SetupStream::read_bytes(&mut stream, &mut two);
    assert_eq!(two, [11, 12]);
    assert!(!SetupStream::next_tag_is(&mut stream, 2));
    assert!(SetupStream::next_tag_is(&mut stream, 1));
}

#[test]
fn a_prop_count_with_the_sign_bit_is_refused_as_the_originals_negative_size() {
    assert_eq!(extra_count(0), 0);
    assert_eq!(extra_count(3), 3);
    assert_eq!(extra_count(i32::MAX as u32), i32::MAX as usize);
    assert!(std::panic::catch_unwind(|| extra_count(0x8000_0000)).is_err());
    assert!(std::panic::catch_unwind(|| extra_count(u32::MAX)).is_err());
}

#[test]
fn a_cell_with_no_props_adds_nothing_and_reads_nothing_into_its_buffers() {
    let mut world = World::default();
    let mut script = Script {
        counts: VecDeque::from([Some(0), Some(0)]),
        ..Script::default()
    };
    read_cube_props(&mut world, &mut script, false);
    assert!(world.log.is_empty());
    assert_eq!(
        script.log,
        [
            "u8 0xa",
            "bytes 0xb 0",
            "read 0",
            "u8 0x8",
            "bytes 0x9 0",
            "read 0"
        ]
    );
}
