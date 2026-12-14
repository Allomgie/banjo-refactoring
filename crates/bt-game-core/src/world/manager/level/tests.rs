use super::*;
use crate::world::manager::WorldManager;

/// A world that records every call and answers from scripted values.
#[derive(Default)]
struct World {
    manager: WorldManager,
    log: Vec<String>,
    keep: i16,
    map_levels: Vec<(u16, u8)>,
    transformation: u8,
    replay: bool,
    count: i32,
    flags: Vec<u16>,
}

impl ManagerState for World {
    fn manager(&self) -> &WorldManager {
        &self.manager
    }
    fn manager_mut(&mut self) -> &mut WorldManager {
        &mut self.manager
    }
}

impl World {
    fn note(&mut self, line: &str) {
        self.log.push(line.to_string());
    }
}

impl LevelServices for World {
    fn keep_level(&mut self) -> i16 {
        self.note("keep_level");
        self.keep
    }
    fn clear_keep_level(&mut self) {
        self.note("clear_keep_level");
    }
    fn level_of_map(&mut self, map: MapId) -> LevelId {
        self.log.push(format!("level_of_map {}", map.0));
        let found = self.map_levels.iter().find(|entry| entry.0 == map.0);
        LevelId(found.map_or(0, |entry| entry.1))
    }
    fn clear_map_states(&mut self) {
        self.note("clear_map_states");
    }
    fn note_level_entered(&mut self) {
        self.note("note_level_entered");
    }
    fn clear_timers(&mut self) {
        self.note("clear_timers");
    }
    fn init_air(&mut self) {
        self.note("init_air");
    }
    fn reset_third_block(&mut self) {
        self.note("reset_third_block");
    }
    fn clear_shoe_times(&mut self) {
        self.note("clear_shoe_times");
    }
    fn reset_zone_music(&mut self) {
        self.note("reset_zone_music");
    }
    fn player_level_entered(&mut self) {
        self.note("player_level_entered");
    }
    fn save_air(&mut self) {
        self.note("save_air");
    }
    fn stop_timer_sounds(&mut self) {
        self.note("stop_timer_sounds");
    }
    fn free_map_states(&mut self) {
        self.note("free_map_states");
    }
    fn end_zone_music(&mut self) {
        self.note("end_zone_music");
    }
    fn starting_transformation(&mut self) -> TransformationId {
        self.note("starting_transformation");
        TransformationId(self.transformation)
    }
    fn in_replay_mode(&mut self) -> bool {
        self.note("in_replay_mode");
        self.replay
    }
    fn reset_to_return_point(&mut self, point: ReturnPoint) {
        self.log.push(format!(
            "reset_to_return_point {} {}",
            point.map.0, point.entrance
        ));
    }
    fn return_point_count(&mut self) -> i32 {
        self.note("return_point_count");
        self.count
    }
    fn level_flag(&mut self, flag: GameFlag) -> bool {
        self.log.push(format!("level_flag {}", flag.0));
        self.flags.contains(&flag.0)
    }
    fn set_level_flag(&mut self, flag: GameFlag) {
        self.log.push(format!("set_level_flag {}", flag.0));
    }
}

/// Made-up rules (not the overlay's): level 3 any map, level 4 from map 20 with the exits 5 and
/// -2, level 0x19 any, level 0x1A any.
fn rules() -> Vec<LevelRule> {
    vec![
        LevelRule {
            level: 3,
            flag: GameFlag(100),
            from_map: None,
            exits: [0, 0],
        },
        LevelRule {
            level: 4,
            flag: GameFlag(101),
            from_map: Some(MapId(20)),
            exits: [5, -2],
        },
    ]
}

fn world() -> World {
    let mut world = World::default();
    world.manager.levels = Levels {
        last_entered: 0,
        rules: rules(),
        features: (0..15).map(|i| 1 << (i % 8)).collect(),
    };
    world.transformation = 1;
    world
}

fn log(world: &mut World) -> Vec<String> {
    std::mem::take(&mut world.log)
}

#[test]
fn the_tables_are_read_as_big_endian_rows_and_minus_one_is_any_map() {
    let rows = [
        0, 7, 1, 2, 255, 255, 3, 4, // level 7, flag 0x102, any map, exits 3, 4
        0, 8, 0, 9, 0, 20, 0xFE, 0x80, // level 8, flag 9, map 20, exits -2, -128
    ];
    let levels = Levels::from_tables(&rows, &[1, 2, 3]);
    assert_eq!(
        levels.rules,
        vec![
            LevelRule {
                level: 7,
                flag: GameFlag(0x102),
                from_map: None,
                exits: [3, 4],
            },
            LevelRule {
                level: 8,
                flag: GameFlag(9),
                from_map: Some(MapId(20)),
                exits: [-2, -128],
            },
        ]
    );
    assert_eq!(levels.features, vec![1, 2, 3]);
    assert_eq!(levels.last_entered, 0);
}

#[test]
fn only_ten_rows_are_read() {
    let rows = [0u8; RULE_SIZE * (RULE_COUNT + 2)];
    assert_eq!(Levels::from_tables(&rows, &[]).rules.len(), 10);
}

#[test]
fn the_first_rule_of_a_level_is_found() {
    let mut levels = world().manager.levels;
    levels.rules.push(LevelRule {
        level: 3,
        flag: GameFlag(7),
        ..LevelRule::default()
    });
    assert_eq!(levels.rule(LevelId(3)).map(|r| r.flag), Some(GameFlag(100)));
    assert_eq!(levels.rule(LevelId(4)).map(|r| r.flag), Some(GameFlag(101)));
    assert_eq!(levels.rule(LevelId(5)), None);
}

#[test]
fn the_level_of_a_map_becomes_the_current_level() {
    let mut world = world();
    world.map_levels = vec![(9, 0x12)];
    assert_eq!(set_level_from_map(&mut world, MapId(9)), LevelId(0x12));
    assert_eq!(world.manager.level, LevelId(0x12));
    assert_eq!(log(&mut world), ["level_of_map 9"]);
}

#[test]
fn a_rule_without_a_map_sets_its_flag_and_counts() {
    let mut world = world();
    assert!(note_level_entry(&mut world, MapId(1), 1, LevelId(3)));
    assert_eq!(log(&mut world), ["set_level_flag 100"]);
}

#[test]
fn a_rule_with_a_map_applies_for_its_map_and_either_exit_only() {
    let mut world = world();
    for exit in [5, -2] {
        assert!(note_level_entry(&mut world, MapId(20), exit, LevelId(4)));
        assert_eq!(log(&mut world), ["set_level_flag 101"]);
    }
    world.flags = vec![101];
    for (map, exit) in [(20, 6), (21, 5), (21, 6), (20, 3)] {
        assert!(note_level_entry(&mut world, MapId(map), exit, LevelId(4)));
        assert_eq!(log(&mut world), ["level_flag 101"]);
    }
    world.flags.clear();
    assert!(!note_level_entry(&mut world, MapId(20), 6, LevelId(4)));
    assert_eq!(log(&mut world), ["level_flag 101"]);
}

#[test]
fn a_level_without_a_rule_counts_and_is_open() {
    let mut world = world();
    assert!(note_level_entry(&mut world, MapId(1), 1, LevelId(9)));
    assert!(level_is_open(&mut world, LevelId(9)));
    assert!(log(&mut world).is_empty());
}

#[test]
fn a_level_is_open_by_the_flag_of_its_rule() {
    let mut world = world();
    assert!(!level_is_open(&mut world, LevelId(3)));
    world.flags = vec![100];
    assert!(level_is_open(&mut world, LevelId(3)));
    assert!(!level_is_open(&mut world, LevelId(4)));
    assert_eq!(
        log(&mut world),
        ["level_flag 100", "level_flag 100", "level_flag 101"]
    );
}

#[test]
fn the_features_are_masked_for_the_levels_hub_to_0x1b_only() {
    let levels = world().manager.levels;
    assert_eq!(level_feature(&levels, LevelId(0xC), -1), 0);
    assert_eq!(level_feature(&levels, LevelId(0x1C), -1), 0);
    assert_eq!(level_feature(&levels, LevelId(0), -1), 0);
    assert_eq!(level_feature(&levels, HUB, -1), 1);
    assert_eq!(level_feature(&levels, LevelId(0xF), -1), 4);
    assert_eq!(level_feature(&levels, LevelId(0xF), 5), 4);
    assert_eq!(level_feature(&levels, LevelId(0xF), 3), 0);
    assert_eq!(level_feature(&levels, LAST_FEATURE_LEVEL, -1), 1 << 6);
}

#[test]
fn entering_a_level_works_in_the_originals_order() {
    let mut world = world();
    world.map_levels = vec![(20, 4)];
    world.manager.level = LevelId(2);
    world.count = 1;
    enter_level(&mut world, MapId(20), 5);
    assert_eq!(world.manager.level, LevelId(4));
    assert_eq!(world.manager.levels.last_entered, 4);
    assert_eq!(
        log(&mut world),
        [
            "level_of_map 20",
            "keep_level",
            "set_level_flag 101",
            "clear_map_states",
            "note_level_entered",
            "clear_timers",
            "init_air",
            "reset_third_block",
            "clear_shoe_times",
            "starting_transformation",
            "reset_to_return_point 20 5",
            "return_point_count",
            "reset_zone_music",
        ]
    );
}

#[test]
fn a_kept_level_is_cleared_and_nothing_else_is_done() {
    let mut world = world();
    world.keep = 1;
    world.map_levels = vec![(20, 4)];
    enter_level(&mut world, MapId(20), 5);
    assert_eq!(world.manager.level, LevelId(4));
    assert_eq!(world.manager.levels.last_entered, 0);
    assert_eq!(
        log(&mut world),
        ["level_of_map 20", "keep_level", "clear_keep_level"]
    );
}

#[test]
fn an_entry_a_rule_does_not_accept_does_not_change_the_last_entered_level_unless_its_flag_is_set() {
    let mut world = world();
    world.map_levels = vec![(21, 4)];
    world.manager.levels.last_entered = 9;
    world.count = 1;
    enter_level(&mut world, MapId(21), 5);
    assert_eq!(world.manager.levels.last_entered, 9);
    world.flags = vec![101];
    enter_level(&mut world, MapId(21), 5);
    assert_eq!(world.manager.levels.last_entered, 4);
}

#[test]
fn the_last_entered_level_keeps_the_low_byte() {
    let mut world = world();
    world.map_levels = vec![(1, 0xFF)];
    world.count = 1;
    enter_level(&mut world, MapId(1), 0);
    assert_eq!(world.manager.levels.last_entered, -1);
}

#[test]
fn leaving_a_level_works_in_the_originals_order_unless_the_level_is_kept() {
    let mut world = world();
    leave_level(&mut world);
    assert_eq!(
        log(&mut world),
        [
            "keep_level",
            "player_level_entered",
            "save_air",
            "stop_timer_sounds",
            "free_map_states",
            "end_zone_music"
        ]
    );
    world.keep = -1;
    leave_level(&mut world);
    assert_eq!(log(&mut world), ["keep_level"]);
}

fn update(world: &mut World, old: u8, new: u8, map: u16, exit: i32) -> Vec<String> {
    update_return_point(world, LevelId(old), LevelId(new), MapId(map), exit);
    log(world)
}

#[test]
fn an_unchanged_level_pushes_only_when_there_is_no_return_point() {
    let mut world = world();
    world.count = 1;
    assert_eq!(update(&mut world, 5, 5, 30, 2), ["return_point_count"]);
    world.count = 0;
    assert_eq!(
        update(&mut world, 5, 5, 30, 2),
        ["return_point_count", "reset_to_return_point 30 2"]
    );
}

#[test]
fn a_change_asks_the_replay_only_when_the_transformation_is_not_the_first() {
    let mut world = world();
    world.count = 1;
    assert_eq!(
        update(&mut world, 5, 6, 30, 2),
        [
            "starting_transformation",
            "reset_to_return_point 30 2",
            "return_point_count"
        ]
    );
    world.transformation = 2;
    assert_eq!(
        update(&mut world, 5, 6, 30, 2),
        [
            "starting_transformation",
            "in_replay_mode",
            "return_point_count"
        ]
    );
    world.replay = true;
    assert_eq!(
        update(&mut world, 5, 6, 30, 2),
        [
            "starting_transformation",
            "in_replay_mode",
            "reset_to_return_point 30 2",
            "return_point_count"
        ]
    );
}

#[test]
fn the_hub_never_pushes_and_the_away_level_pushes_unless_it_comes_from_the_hub() {
    let mut world = world();
    world.count = 0;
    assert_eq!(
        update(&mut world, 5, 0xD, 30, 2),
        ["starting_transformation"]
    );
    assert_eq!(
        update(&mut world, 0xD, 0x19, 30, 2),
        ["starting_transformation"]
    );
    world.count = 1;
    assert_eq!(
        update(&mut world, 6, 0x19, 30, 2),
        [
            "starting_transformation",
            "reset_to_return_point 30 2",
            "return_point_count"
        ]
    );
}

#[test]
fn the_level_of_jinjo_village_returns_to_the_village_by_its_third_exit() {
    let mut world = world();
    world.count = 1;
    assert_eq!(
        update(&mut world, 6, 0x1A, 30, 2),
        [
            "starting_transformation",
            "reset_to_return_point 322 3",
            "return_point_count"
        ]
    );
    world.count = 0;
    world.transformation = 2;
    world.replay = true;
    assert_eq!(
        update(&mut world, 0x1A, 0x1A, 0x194, 7),
        ["return_point_count", "reset_to_return_point 349 1"]
    );
}

#[test]
fn the_about_to_bob_map_is_replaced_only_by_the_count_push() {
    let mut world = world();
    world.count = 1;
    assert_eq!(
        update(&mut world, 5, 6, 0x194, 7),
        [
            "starting_transformation",
            "reset_to_return_point 404 7",
            "return_point_count"
        ]
    );
    world.count = 0;
    assert_eq!(
        update(&mut world, 5, 6, 0x194, 7),
        [
            "starting_transformation",
            "reset_to_return_point 404 7",
            "return_point_count",
            "reset_to_return_point 349 1"
        ]
    );
}

#[test]
fn the_exit_of_a_return_point_is_cut_to_a_halfword() {
    let mut world = world();
    world.count = 0;
    assert_eq!(
        update(&mut world, 5, 5, 30, 0x1_0005),
        ["return_point_count", "reset_to_return_point 30 5"]
    );
}

#[test]
fn the_named_levels_and_maps_have_the_plans_values() {
    // the levels' constants name the behaviour the plan fixes
    assert_eq!(
        (HUB.0, RETURNS_ONLY_FROM_AWAY.0, RETURNS_TO_JINJO_VILLAGE.0),
        (0xD, 0x19, 0x1A)
    );
    assert_eq!(LAST_FEATURE_LEVEL.0, 0x1B);
    assert_eq!(
        (JV_JINJO_VILLAGE.0, CK_CAULDRON_KEEP.0, CS_ABOUT_TO_BOB.0),
        (0x142, 0x15D, 0x194)
    );
}
