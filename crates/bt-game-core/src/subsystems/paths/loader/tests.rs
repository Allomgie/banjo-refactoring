//! Unit tests of the loader: what the oracle cannot reach (its draws are one level's props and
//! one asset) and the boundaries of the chains.

use super::*;
use crate::actors::framework::props::node::{NodeLinks, NodeParameter, NodeShape};
use crate::subsystems::paths::Paths;
use crate::world::manager::WorldManager;

/// A world with a map's node props, the services' answers and the logs of what the loader did.
#[derive(Default)]
pub(super) struct TestWorld {
    pub paths: Paths,
    pub manager: WorldManager,
    pub props: Vec<NodeProp>,
    pub flag: i32,
    pub removed: Vec<u32>,
    pub index_writes: Vec<(NodePropRef, u8)>,
    pub asset: Vec<u8>,
    pub asset_asked: Vec<u16>,
}

impl PathState for TestWorld {
    fn paths(&self) -> &Paths {
        &self.paths
    }
    fn paths_mut(&mut self) -> &mut Paths {
        &mut self.paths
    }
}

impl ManagerState for TestWorld {
    fn manager(&self) -> &WorldManager {
        &self.manager
    }
    fn manager_mut(&mut self) -> &mut WorldManager {
        &mut self.manager
    }
}

impl PathLoaderServices for TestWorld {
    fn default_mode_flag(&mut self) -> i32 {
        self.flag
    }
    fn highest_prop_value(&mut self) -> u32 {
        self.props
            .iter()
            .map(|prop| prop.links.placement())
            .max()
            .unwrap_or(0)
    }
    fn all_node_props(&mut self) -> Vec<(NodePropRef, i32)> {
        self.props
            .iter()
            .enumerate()
            .map(|(index, prop)| (NodePropRef(index as u16), prop.links.placement() as i32))
            .collect()
    }
    fn node_by_placement(&mut self, placement: u32) -> Option<NodePropRef> {
        self.props
            .iter()
            .position(|prop| prop.links.placement() == placement)
            .map(|index| NodePropRef(index as u16))
    }
    fn node_prop(&mut self, prop: NodePropRef) -> NodeProp {
        self.props[prop.0 as usize]
    }
    fn set_node_path_index(&mut self, prop: NodePropRef, index: u8) {
        self.props[prop.0 as usize].reserved = index;
        self.index_writes.push((prop, index));
    }
    fn remove_node_by_placement(&mut self, placement: u32) {
        self.removed.push(placement);
    }
    fn cached_asset(&mut self, id: u16) -> Option<AssetRef> {
        self.asset_asked.push(id);
        (!self.asset.is_empty()).then_some(AssetRef(u32::from(id)))
    }
    fn asset_data(&mut self, _: AssetRef) -> AssetData {
        AssetData::from_vec(self.asset.clone())
    }
}

/// A point node prop: id `id`, leading to `next`, at (`id`, 2`id`, 3`id`).
pub(super) fn point(id: u32, next: u32) -> NodeProp {
    NodeProp {
        position: ShortVec3 {
            x: id as i16,
            y: 2 * id as i16,
            z: 3 * id as i16,
        },
        links: NodeLinks(id << 21 | next << 10),
        ..NodeProp::default()
    }
}

/// An event node prop: id `id`, leading to `next`, with the time `time`.
pub(super) fn event(id: u32, next: u32, time: f32) -> NodeProp {
    let bits = time.to_bits();
    NodeProp {
        position: ShortVec3 {
            x: (bits >> 16) as i16,
            y: bits as i16,
            z: 0,
        },
        shape: NodeShape(1),
        links: NodeLinks(id << 21 | next << 10),
        parameter: NodeParameter(0),
        ..NodeProp::default()
    }
}

/// A world with the props.
pub(super) fn world(props: Vec<NodeProp>) -> TestWorld {
    let mut world = TestWorld {
        props,
        ..TestWorld::default()
    };
    // Level 5 has no scripts in `rows`.
    world.manager.level = LevelId(5);
    world
}

fn ids(world: &TestWorld, path: usize) -> Vec<i32> {
    world.paths.registry.paths[path].path.node_ids.clone()
}

fn times(world: &TestWorld, path: usize) -> Vec<f32> {
    world.paths.registry.paths[path]
        .nodes
        .iter()
        .map(|node| node.t)
        .collect()
}

// ---- the table of script assets ----

fn rows() -> PathLoader {
    PathLoader {
        script_assets: vec![
            ScriptAssetRow {
                level: 3,
                asset: 11,
            },
            ScriptAssetRow { level: 5, asset: 0 },
            ScriptAssetRow {
                level: -1,
                asset: 7,
            },
        ],
        b_spline_command: [0, 0x2D0001],
    }
}

#[test]
fn a_level_takes_its_own_row_or_the_default() {
    let loader = rows();
    assert_eq!(script_asset_for_level(&loader, LevelId(3)), 11);
    assert_eq!(script_asset_for_level(&loader, LevelId(5)), 0);
    assert_eq!(script_asset_for_level(&loader, LevelId(4)), 7);
    assert_eq!(script_asset_for_level(&loader, LevelId(0)), 7);
}

#[test]
#[should_panic(expected = "paths: the script asset table has no default row")]
fn a_table_without_a_default_row_stops() {
    let loader = PathLoader {
        script_assets: vec![ScriptAssetRow {
            level: 3,
            asset: 11,
        }],
        ..PathLoader::default()
    };
    script_asset_for_level(&loader, LevelId(4));
}

#[test]
fn a_row_for_level_zero_is_not_the_default() {
    let loader = PathLoader {
        script_assets: vec![
            ScriptAssetRow { level: 0, asset: 2 },
            ScriptAssetRow {
                level: -1,
                asset: 9,
            },
        ],
        ..PathLoader::default()
    };
    assert_eq!(script_asset_for_level(&loader, LevelId(0)), 2);
}

// ---- the paths ----

#[test]
fn a_map_without_node_props_has_no_paths_and_seven_focus_slots() {
    let mut world = world(vec![]);
    world.paths.registry.paths = vec![Default::default()];
    world.paths.loader = rows();
    world.flag = 1;
    build_paths(&mut world);
    let registry = &world.paths.registry;
    assert!(registry.paths.is_empty());
    assert_eq!(registry.focus, vec![PathFocus::default(); 7]);
    assert!(registry.intro_sync_clock);
}

#[test]
fn the_intro_flag_is_its_low_byte_not_zero() {
    for (flag, expected) in [
        (0, false),
        (1, true),
        (2, true),
        (0x100, false),
        (0x1FF, true),
    ] {
        let mut world = world(vec![]);
        world.paths.loader = rows();
        world.flag = flag;
        build_paths(&mut world);
        assert_eq!(world.paths.registry.intro_sync_clock, expected, "{flag}");
    }
}

#[test]
fn a_chain_becomes_a_path_through_its_points() {
    let mut world = world(vec![point(2, 3), point(1, 2), point(3, 0)]);
    world.paths.loader = rows();
    world.flag = 1;
    build_paths(&mut world);
    let registry = &world.paths.registry;
    assert_eq!(registry.paths.len(), 1);
    let path = &registry.paths[0].path;
    assert_eq!(path.start_node, 1);
    assert_eq!(path.subtype, 0);
    assert!(path.intro_sync);
    assert_eq!(path.loop_parameter, 0.0);
    assert_eq!(path.node_ids, vec![1, 2, 3]);
    assert_eq!(
        path.points,
        vec![
            Vec3 {
                x: 1.0,
                y: 2.0,
                z: 3.0
            },
            Vec3 {
                x: 2.0,
                y: 4.0,
                z: 6.0
            },
            Vec3 {
                x: 3.0,
                y: 6.0,
                z: 9.0
            },
        ]
    );
    assert!(registry.paths[0].nodes.is_empty());
}

#[test]
fn the_paths_come_in_the_order_of_their_heads() {
    let mut world = world(vec![
        point(1, 2),
        point(2, 0),
        point(3, 4),
        point(4, 0),
        point(5, 6),
        point(6, 0),
    ]);
    world.paths.loader = rows();
    build_paths(&mut world);
    assert_eq!(world.paths.registry.paths.len(), 3);
    assert_eq!(
        (ids(&world, 0), ids(&world, 1), ids(&world, 2)),
        (vec![1, 2], vec![3, 4], vec![5, 6])
    );
}

#[test]
fn a_next_id_beyond_the_table_or_minus_one_ends_the_chain() {
    // The highest id is 3; node 2 leads to id 40, beyond the table.
    let mut world = world(vec![point(1, 2), point(2, 40), point(3, 0)]);
    world.paths.loader = rows();
    build_paths(&mut world);
    assert_eq!(world.paths.registry.paths.len(), 1);
    assert_eq!(ids(&world, 0), vec![1, 2]);
}

#[test]
fn a_node_that_is_led_to_is_no_head() {
    let mut world = world(vec![point(1, 2), point(2, 3), point(3, 0)]);
    world.paths.loader = rows();
    build_paths(&mut world);
    assert_eq!(world.paths.registry.paths.len(), 1);
}

#[test]
fn a_closed_chain_repeats_its_head_as_its_last_point() {
    // 1 leads to 2, 2 leads to 3, 3 leads back to 2: node 1 is the only head.
    let mut world = world(vec![point(1, 2), point(2, 3), point(3, 2)]);
    world.paths.loader = rows();
    build_paths(&mut world);
    assert_eq!(world.paths.registry.paths.len(), 1);
    assert_eq!(ids(&world, 0), vec![1, 2, 3, 2]);
}

#[test]
fn the_events_of_a_chain_are_sorted_by_their_times() {
    let mut world = world(vec![
        point(1, 2),
        event(2, 3, 0.75),
        event(3, 4, 0.25),
        point(4, 5),
        event(5, 6, 0.5),
        point(6, 0),
    ]);
    world.paths.loader = rows();
    build_paths(&mut world);
    assert_eq!(ids(&world, 0), vec![1, 4, 6]);
    assert_eq!(times(&world, 0), vec![0.25, 0.5, 0.75]);
}

#[test]
fn events_of_equal_times_keep_their_order() {
    let mut world = world(vec![
        point(1, 2),
        event(2, 3, 0.5),
        event(3, 4, 0.5),
        event(4, 5, 0.5),
        point(5, 0),
    ]);
    world.paths.loader = rows();
    build_paths(&mut world);
    let order: Vec<u8> = world.paths.registry.paths[0]
        .nodes
        .iter()
        .map(|node| node.animation.path_index())
        .collect();
    assert_eq!(order, vec![0, 0, 0]);
    assert_eq!(world.index_writes.len(), 3);
    let mut events = vec![
        PathNode {
            t: 0.5,
            control: NodeControl(2),
            ..PathNode::default()
        },
        PathNode {
            t: 0.5,
            control: NodeControl(3),
            ..PathNode::default()
        },
        PathNode {
            t: 0.5,
            control: NodeControl(4),
            ..PathNode::default()
        },
    ];
    sort_events(&mut events);
    let controls: Vec<u32> = events.iter().map(|node| node.control.0).collect();
    assert_eq!(controls, vec![2, 3, 4]);
}

#[test]
fn a_nan_time_never_moves_in_the_sort() {
    let mut events = vec![
        PathNode {
            t: 3.0,
            control: NodeControl(1),
            ..PathNode::default()
        },
        PathNode {
            t: f32::NAN,
            control: NodeControl(2),
            ..PathNode::default()
        },
        PathNode {
            t: 1.0,
            control: NodeControl(3),
            ..PathNode::default()
        },
    ];
    sort_events(&mut events);
    let controls: Vec<u32> = events.iter().map(|node| node.control.0).collect();
    // 3.0 > NaN and NaN > 1.0 are false: no exchange at all.
    assert_eq!(controls, vec![1, 2, 3]);
    let mut events = vec![
        PathNode {
            t: 3.0,
            control: NodeControl(1),
            ..PathNode::default()
        },
        PathNode {
            t: 1.0,
            control: NodeControl(2),
            ..PathNode::default()
        },
        PathNode {
            t: 2.0,
            control: NodeControl(3),
            ..PathNode::default()
        },
        PathNode {
            t: 0.0,
            control: NodeControl(4),
            ..PathNode::default()
        },
    ];
    sort_events(&mut events);
    let controls: Vec<u32> = events.iter().map(|node| node.control.0).collect();
    assert_eq!(controls, vec![4, 2, 3, 1]);
}

#[test]
fn an_event_gets_the_index_of_its_path_in_its_node_and_in_its_prop() {
    let mut world = world(vec![
        point(1, 2),
        point(2, 0),
        point(3, 4),
        event(4, 5, 0.5),
        point(5, 0),
    ]);
    world.paths.loader = rows();
    build_paths(&mut world);
    assert_eq!(world.paths.registry.paths.len(), 2);
    let node = world.paths.registry.paths[1].nodes[0];
    assert_eq!(node.animation.path_index(), 1);
    assert_eq!(node.t, 0.5);
    assert_eq!(world.index_writes, vec![(NodePropRef(3), 1)]);
    assert_eq!(world.props[3].reserved, 1);
}

#[test]
fn an_event_node_keeps_the_words_of_its_prop() {
    let mut prop = event(2, 3, 0.5);
    prop.position.z = 0x1234;
    prop.shape = NodeShape(0x00C1);
    prop.id = 0xABCD;
    prop.trigger = 0xEF;
    prop.parameter = NodeParameter(0x5500_0001);
    let mut world = world(vec![point(1, 2), prop, point(3, 0)]);
    world.paths.loader = rows();
    build_paths(&mut world);
    let node = world.paths.registry.paths[0].nodes[0];
    assert_eq!(node.t, 0.5);
    assert_eq!(node.control, NodeControl(0x1234_00C1));
    assert_eq!(node.animation, NodeAnimation(0xABCD_EF00));
    assert_eq!(node.action, NodeAction(0x5500_0001));
    assert_eq!(node.link, NodeLink(2 << 21 | 3 << 10));
}

#[test]
fn an_event_on_no_chain_is_removed_from_the_map() {
    // Event 2 is led to by nobody and leads nowhere; event 4 is led to by 3.
    let mut world = world(vec![
        point(1, 0),
        event(2, 0, 0.5),
        point(3, 4),
        event(4, 5, 0.5),
        point(5, 0),
    ]);
    world.paths.loader = rows();
    build_paths(&mut world);
    assert_eq!(world.removed, vec![2]);
}

#[test]
fn removed_events_are_removed_in_id_order() {
    let mut world = world(vec![event(3, 0, 1.0), event(1, 0, 1.0), event(2, 0, 1.0)]);
    world.paths.loader = rows();
    build_paths(&mut world);
    assert_eq!(world.removed, vec![1, 2, 3]);
    assert!(world.paths.registry.paths.is_empty());
}

#[test]
fn an_event_that_leads_somewhere_without_a_predecessor_stays() {
    let mut world = world(vec![event(1, 2, 1.0), point(2, 0)]);
    world.paths.loader = rows();
    build_paths(&mut world);
    assert!(world.removed.is_empty());
}

#[test]
fn a_chain_may_end_in_a_point_after_events() {
    let mut world = world(vec![point(1, 2), event(2, 3, 0.5), point(3, 0)]);
    world.paths.loader = rows();
    build_paths(&mut world);
    assert_eq!(ids(&world, 0), vec![1, 3]);
    assert_eq!(times(&world, 0), vec![0.5]);
}

#[test]
#[should_panic(expected = "paths: a chain ends in an event node, its walk leaves the table")]
fn a_chain_that_ends_in_an_event_walks_off_the_table() {
    let mut world = world(vec![point(1, 2), event(2, 0, 0.5)]);
    world.paths.loader = rows();
    build_paths(&mut world);
}

#[test]
#[should_panic(expected = "paths: a chain reaches a node no prop has")]
fn a_chain_into_an_id_without_a_prop_stops() {
    // Node 1 leads to node 2, which has no prop; node 3 gives the table its length.
    let mut world = world(vec![point(1, 2), point(3, 0)]);
    world.paths.loader = rows();
    build_paths(&mut world);
}

#[test]
#[should_panic(expected = "paths: a path of more than 255 points")]
fn a_path_of_more_than_255_points_stops() {
    let mut props: Vec<NodeProp> = (1..256).map(|id| point(id, id + 1)).collect();
    props.push(point(256, 0));
    let mut world = world(props);
    world.paths.loader = rows();
    build_paths(&mut world);
}

#[test]
fn a_path_of_255_points_is_built() {
    let mut props: Vec<NodeProp> = (1..255).map(|id| point(id, id + 1)).collect();
    props.push(point(255, 0));
    let mut world = world(props);
    world.paths.loader = rows();
    build_paths(&mut world);
    assert_eq!(world.paths.registry.paths[0].path.points.len(), 255);
}

#[test]
fn the_paths_are_replaced_and_the_clock_is_reset() {
    let mut world = world(vec![point(1, 2), point(2, 0)]);
    world.paths.loader = rows();
    world.paths.registry.clock = 5.0;
    world.paths.registry.previous_clock = 4.0;
    world.paths.registry.script_asset = 99;
    world.paths.registry.paths = vec![Default::default(), Default::default()];
    build_paths(&mut world);
    let registry = &world.paths.registry;
    assert_eq!((registry.clock, registry.previous_clock), (0.0, 0.0));
    assert_eq!(registry.paths.len(), 1);
}

#[test]
fn freeing_empties_the_registry_but_keeps_the_clock() {
    let mut world = world(vec![point(1, 2), point(2, 0)]);
    world.paths.loader = rows();
    build_paths(&mut world);
    world.paths.registry.clock = 3.0;
    world.paths.registry.script_asset = 7;
    free_path_data(&mut world);
    let registry = &world.paths.registry;
    assert!(registry.paths.is_empty() && registry.focus.is_empty());
    assert_eq!(registry.script_asset, 0);
    assert_eq!(registry.scripts, PathScripts::default());
    assert_eq!(registry.clock, 3.0);
}

// ---- the scripts ----

/// A scripts asset of two programs and three variables: the words, then the asset's bytes.
fn script_words() -> Vec<i32> {
    vec![
        0x10005,
        0,
        0x2D0001,
        0,
        2, // program 0: the B-spline command, then the end
        0x10006,
        5,
        0x00070001,
        0,
        2, // program 1: no B-spline
        0,
        2,
        3, // the end of the scripts' words ...
        0x0003_0009,
        0x0012_00FF,
        0x0003_0010, // ... three variables
        4,
    ]
}

fn bytes(words: &[i32]) -> Vec<u8> {
    words.iter().flat_map(|word| word.to_be_bytes()).collect()
}

fn scripted_world(words: &[i32]) -> TestWorld {
    let mut world = world(vec![]);
    world.paths.loader = rows();
    world.manager.level = LevelId(3);
    world.asset = bytes(words);
    world
}

#[test]
fn the_level_without_scripts_loads_none() {
    let mut world = scripted_world(&script_words());
    world.manager.level = LevelId(5);
    load_path_programs(&mut world);
    assert_eq!(world.paths.registry.scripts, PathScripts::default());
    assert_eq!(world.paths.registry.script_asset, 0);
    assert!(world.asset_asked.is_empty());
}

#[test]
fn the_scripts_asset_is_cached_by_the_levels_id() {
    let mut world = scripted_world(&script_words());
    load_path_programs(&mut world);
    assert_eq!(world.asset_asked, vec![11]);
    assert_eq!(world.paths.registry.script_asset, 11);
}

#[test]
fn the_programs_start_at_the_first_word_and_after_each_end() {
    let mut world = scripted_world(&script_words());
    load_path_programs(&mut world);
    let programs = &world.paths.registry.scripts.programs;
    assert_eq!(
        programs
            .iter()
            .map(|program| program.start)
            .collect::<Vec<_>>(),
        vec![0, 5]
    );
    assert_eq!(programs[0].timing, ScriptTiming(0x10005));
    assert_eq!(programs[1].timing, ScriptTiming(0x10006));
}

#[test]
fn a_program_that_starts_with_the_b_spline_command_is_marked() {
    let mut world = scripted_world(&script_words());
    load_path_programs(&mut world);
    let programs = &world.paths.registry.scripts.programs;
    assert!(programs[0].starts_b_spline);
    assert!(!programs[1].starts_b_spline);
}

#[test]
fn both_words_of_the_b_spline_command_count() {
    let mut words = script_words();
    words[2] = 0x2D0002;
    let mut world = scripted_world(&words);
    load_path_programs(&mut world);
    assert!(!world.paths.registry.scripts.programs[0].starts_b_spline);
    let mut words = script_words();
    words[1] = 1;
    let mut world = scripted_world(&words);
    load_path_programs(&mut world);
    assert!(!world.paths.registry.scripts.programs[0].starts_b_spline);
}

#[test]
fn every_word_is_decoded_as_a_command() {
    let words = script_words();
    let mut world = scripted_world(&words);
    load_path_programs(&mut world);
    let scripts = &world.paths.registry.scripts;
    assert_eq!(scripts.commands.len(), words.len());
    for (index, command) in scripts.commands.iter().enumerate() {
        assert_eq!(
            *command,
            PathScriptCommand::decode(&words, index),
            "{index}"
        );
    }
}

#[test]
fn the_variables_set_both_tables() {
    let mut world = scripted_world(&script_words());
    load_path_programs(&mut world);
    let registry = &world.paths.registry;
    assert_eq!(
        (registry.barriers[3], registry.barrier_starts[3]),
        (0x10, 0x10)
    );
    assert_eq!(
        (registry.barriers[0x12], registry.barrier_starts[0x12]),
        (0xFF, 0xFF)
    );
    assert_eq!(registry.barriers[4], 0);
}

#[test]
fn a_variable_word_takes_bits_22_to_16_and_the_low_byte() {
    let mut words = script_words();
    let at = words.len() - 2;
    words[at] = 0x7FFF_1234u32 as i32;
    let mut world = scripted_world(&words);
    load_path_programs(&mut world);
    let registry = &world.paths.registry;
    assert_eq!(registry.barriers[0x7F], 0x34);
    assert_eq!(registry.barrier_starts[0x7F], 0x34);
}

#[test]
#[should_panic(expected = "paths: the scripts asset ends before its end marker")]
fn an_asset_that_ends_before_the_end_of_the_scripts_stops() {
    let mut words = script_words();
    words.truncate(9);
    let mut world = scripted_world(&words);
    load_path_programs(&mut world);
}

#[test]
#[should_panic(expected = "paths: the scripts asset ends before its end marker")]
fn an_asset_without_the_variables_end_stops() {
    let mut words = script_words();
    words.pop();
    let mut world = scripted_world(&words);
    load_path_programs(&mut world);
}

#[test]
#[should_panic(expected = "paths: the cache has no script asset")]
fn a_cache_without_the_asset_stops() {
    let mut world = scripted_world(&[]);
    load_path_programs(&mut world);
}

#[test]
fn the_scan_counts_time_words_in_commands_too() {
    // A command word equal to a time word counts in the first scan but starts no program.
    let words = [0x10005, 0, 0x10005, 0, 2, 0, 2, 3, 4];
    assert_eq!(count_programs(&words), 2);
    assert_eq!(program_starts(&words), (vec![0], 8));
}

#[test]
fn a_program_start_needs_the_pair_before_it() {
    let words = [0x10005, 7, 0, 2, 0x10006, 1, 0, 2, 3, 4];
    assert_eq!(program_starts(&words), (vec![0, 4], 9));
    assert_eq!(count_programs(&words), 2);
}

#[test]
fn a_word_other_than_a_time_word_or_the_end_after_the_pair_starts_over() {
    // After 0, 2 comes 9: the machine starts over, and 0, 2, 3 later ends the scripts.
    let words = [0x10005, 0, 2, 9, 0, 2, 3, 4];
    assert_eq!(program_starts(&words), (vec![0], 7));
}

#[test]
#[should_panic(expected = "paths: the scripts asset ends before its end marker")]
fn the_second_scan_does_not_read_the_first_word() {
    // Word 0 is a 0 word: the first scan reads it (state 1) and ends at the 3 word, the second
    // starts over at word 1 and never sees the pair.
    let words = [0, 2, 3, 4];
    assert_eq!(count_programs(&words), 0);
    program_starts(&words);
}

#[test]
#[should_panic(expected = "paths: more programs recorded than counted")]
fn more_programs_recorded_than_counted_stops() {
    // Word 0 starts a program but is no time word: the second scan records it, the first counts none.
    let mut words = script_words();
    words[0] = 0;
    // Make the second scan see the header words as before: the first word is no time word.
    let mut world = scripted_world(&words);
    // 0, 0, 0x2D0001: the first scan counts only program 1; the second records word 0 and word 5.
    load_path_programs(&mut world);
}

// ---- the B-spline marks ----

/// A world with the scripts of [`script_words`] and a path whose first event has the given words.
fn marked_world(control: u32, action: u32) -> TestWorld {
    let mut first = event(2, 3, 0.5);
    first.shape = NodeShape(control as u16);
    first.parameter = NodeParameter(action);
    let mut world = scripted_world(&script_words());
    world.props = vec![point(1, 2), first, point(3, 0)];
    world
}

#[test]
fn a_path_whose_first_event_starts_the_b_spline_program_becomes_a_b_spline() {
    let mut world = marked_world(1, 0x0100_0001);
    build_paths(&mut world);
    assert_eq!(world.paths.registry.paths[0].path.subtype, 1);
}

#[test]
fn a_path_whose_script_does_not_start_with_it_stays_as_it_was() {
    let mut world = marked_world(1, 0x0200_0001);
    build_paths(&mut world);
    assert_eq!(world.paths.registry.paths[0].path.subtype, 0);
}

#[test]
fn the_marks_need_the_timed_bit_the_action_bit_and_a_script() {
    for action in [0x0100_0000, 0x0000_0001] {
        let mut world = marked_world(1, action);
        build_paths(&mut world);
        assert_eq!(world.paths.registry.paths[0].path.subtype, 0, "{action:#x}");
    }
    // Control bit 0 is the shape's bit 0, which makes the node an event: clearing it makes a
    // point of it, and the path has no events then.
    let mut world = marked_world(0, 0x0100_0001);
    build_paths(&mut world);
    assert!(world.paths.registry.paths[0].nodes.is_empty());
    assert_eq!(world.paths.registry.paths[0].path.subtype, 0);
}

#[test]
fn without_programs_no_path_is_marked() {
    let mut world = marked_world(1, 0x0100_0001);
    world.manager.level = LevelId(5);
    build_paths(&mut world);
    assert_eq!(world.paths.registry.paths[0].path.subtype, 0);
}

#[test]
#[should_panic(expected = "paths: script 3 is beyond the recorded programs")]
fn a_script_beyond_the_programs_stops() {
    let mut world = marked_world(1, 0x0300_0001);
    build_paths(&mut world);
}

#[test]
fn the_scripts_are_loaded_after_the_paths() {
    let mut world = marked_world(1, 0x0100_0001);
    world.paths.registry.scripts = PathScripts {
        commands: vec![None; 3],
        programs: vec![],
    };
    build_paths(&mut world);
    assert_eq!(world.paths.registry.scripts.programs.len(), 2);
    assert_eq!(world.paths.registry.script_asset, 11);
}

#[test]
fn the_build_asks_the_cache_for_the_scripts_twice() {
    // The load, then the B-spline marks (the original reads the programs' first words through the
    // pointer the cache gives again).
    let mut world = marked_world(1, 0x0100_0001);
    build_paths(&mut world);
    assert_eq!(world.asset_asked, vec![11, 11]);
}

#[test]
fn a_level_without_scripts_asks_the_cache_for_nothing() {
    let mut world = marked_world(1, 0x0100_0001);
    world.manager.level = LevelId(5);
    build_paths(&mut world);
    assert!(world.asset_asked.is_empty());
}

#[test]
#[should_panic(expected = "paths: script 1 is beyond the recorded programs")]
fn a_script_with_no_programs_recorded_stops() {
    let mut world = marked_world(1, 0x0100_0001);
    build_paths(&mut world);
    world.paths.registry.scripts.programs.clear();
    super::mark_b_spline_paths(&mut world);
}

#[test]
#[should_panic(expected = "paths: the walk of a chain goes round through event nodes only")]
fn a_chain_that_goes_round_through_events_only_stops() {
    // 1 (point) leads to 2 and 3 (events) which lead to each other: the walk wants a second point.
    let mut world = world(vec![
        point(1, 2),
        event(2, 3, 0.5),
        event(3, 2, 0.25),
        point(4, 0),
    ]);
    world.paths.loader = rows();
    build_paths(&mut world);
}

#[test]
fn a_build_drops_the_scripts_of_the_map_before() {
    let mut world = world(vec![point(1, 0)]);
    world.paths.loader = rows();
    world.manager.level = LevelId(5);
    world.paths.registry.scripts = PathScripts {
        commands: vec![None; 3],
        programs: vec![],
    };
    build_paths(&mut world);
    assert_eq!(world.paths.registry.scripts, PathScripts::default());
}

#[test]
fn the_end_of_a_chain_beyond_the_table_is_normalised_for_node_one_too() {
    // Node 1 leads to id 9, beyond the table of three entries: its next becomes the end.
    let mut world = world(vec![point(2, 1), point(1, 9)]);
    world.paths.loader = rows();
    build_paths(&mut world);
    assert_eq!(world.paths.registry.paths[0].path.points.len(), 2);
}

#[test]
#[should_panic(expected = "paths: the scripts asset ends before its end marker")]
fn the_first_scan_starts_before_any_pair() {
    // A 2 word at the start is no end: the scan needs the pair 0, 2 before the 3.
    count_programs(&[2, 3]);
}

#[test]
#[should_panic(expected = "paths: the scripts asset ends before its end marker")]
fn the_first_scan_needs_the_pair_directly_before_the_three() {
    count_programs(&[0, 2, 2, 3]);
}

#[test]
#[should_panic(expected = "paths: the scripts asset ends before its end marker")]
fn the_first_scan_needs_the_two_directly_after_the_zero() {
    count_programs(&[0, 5, 2, 3]);
}

#[test]
#[should_panic(expected = "paths: a chain ends in an event node, its walk leaves the table")]
fn a_prop_of_id_zero_is_no_node() {
    // The prop with id 0 is left out: the walk of the chain that ends in an event node still
    // finds no node 0.
    let mut world = world(vec![point(1, 2), event(2, 0, 0.5), point(0, 1)]);
    world.paths.loader = rows();
    build_paths(&mut world);
}

#[test]
fn two_chains_through_one_node_both_count_it() {
    // The count's marks are reset for every chain, node 1 included (node 1 leads on, so the first
    // chain marks it).
    let mut world = world(vec![point(2, 1), point(4, 1), point(1, 3), point(3, 0)]);
    world.paths.loader = rows();
    build_paths(&mut world);
    let counts: Vec<usize> = world
        .paths
        .registry
        .paths
        .iter()
        .map(|p| p.path.points.len())
        .collect();
    assert_eq!(counts, vec![3, 3]);
}

#[test]
#[should_panic(expected = "paths: the scripts asset ends before its end marker")]
fn the_second_scan_needs_the_pair_directly_before_the_three() {
    program_starts(&[0x10005, 0, 2, 2, 3]);
}

#[test]
#[should_panic(expected = "paths: the scripts asset ends before its end marker")]
fn the_second_scan_needs_the_two_directly_after_the_zero() {
    program_starts(&[0x10005, 0, 5, 2, 3]);
}

#[test]
#[should_panic(expected = "paths: the scripts asset ends before its end marker")]
fn the_second_scan_needs_the_zero_before_the_two() {
    program_starts(&[0x10005, 7, 2, 3]);
}
