//! `world::manager::map_load` (TU `gc/sectionDll.c`): the two hooks that run
//! when a map is prepared and released. Preparing sizes the per-player
//! display buffers for the multiplayer levels and tells the party and the
//! health display; releasing saves the settings if asked, frees the buffers
//! and stops the pads.
//!
//! | Original | Rust |
//! |---|---|
//! | `gcsectionDll_entrypoint_0` | [`prepare_map`] |
//! | `gcsectionDll_entrypoint_1` | [`release_map`] |
//!
//! Equivalence decisions:
//!
//! * The functions take the world through one narrow trait,
//!   [`MapLoadServices`], which names every call of the hooks to another
//!   module (the plan's bound alias of seven wide traits would make every
//!   implementor carry hundreds of methods). The concrete world forwards
//!   each method to the module that owns the callee; the map table comes
//!   from [`MapLoadServices::map_table`], since `WorldManager` has no field
//!   for it.
//! * The original's second argument of `gcsectionDll_entrypoint_0` is not
//!   read; [`prepare_map`] takes the map only.
//! * The original sizes the buffers by the game's mode inside
//!   `func_8001A578`; the service takes the count of players only, and the
//!   owner of the arena supplies the mode.
//! * A split-screen level (0xF to 0x1F) asks the record of a map without a
//!   row: the original reads beside the table, the port panics (G-L7-2).
//! * `gcsectionDll_entrypoint_1` reads the level before it calls anything
//!   (the original's order).

use super::map_table::MapTable;
use super::{LevelId, ManagerState, MapId, MapOptions};

/// The levels whose maps get per-player buffers (named by behaviour).
const SPLIT_SCREEN_LEVELS: std::ops::Range<u8> = 0x0F..0x20;
/// The levels `release_map` frees buffers for (named by behaviour).
const BUFFER_LEVELS: std::ops::Range<u8> = 1..0x20;
/// The multiplayer quiz map (`MP_QUIZ`).
const MP_QUIZ: MapId = MapId(0x189);

/// Every call of the hooks to another module. State, not a call:
/// [`map_table`](Self::map_table).
pub trait MapLoadServices {
    /// `D_80800210_gcsectionDll`: the map table (ROM content, loaded by the
    /// world).
    fn map_table(&self) -> &MapTable;
    /// `_gclevel_entrypoint_2`: stores the level of `map` and returns it.
    fn set_map_level(&mut self, map: MapId) -> LevelId;
    /// `_gcstatusDll_entrypoint_11`: the number of players.
    fn player_count(&mut self) -> i32;
    /// `func_8001A578`: allocates the map's per-player buffers for that many
    /// players (the game's mode decides inside).
    fn allocate_map_buffers(&mut self, players: i32);
    /// `func_800F9178`: a section starts (the party).
    fn party_section_started(&mut self);
    /// `func_800A13B0`: the health display for a new map.
    fn prepare_health_display(&mut self, map: MapId);
    /// `func_800D389C`: the saved game's pending write.
    fn flush_saved_game(&mut self);
    /// `_glglobalsettings_entrypoint_2`: saves the settings if they changed
    /// (the result is not used).
    fn save_settings_if_changed(&mut self) -> i32;
    /// `func_8001A63C`: frees the map's buffers.
    fn free_map_buffers(&mut self);
    /// `func_80018634`: stops the pads' motors.
    fn stop_pads(&mut self);
    /// `func_800C0A2C`: empty in the original; the pause layer's reset.
    fn reset_pause_layer(&mut self);
}

/// The bound of the hooks: the manager's state (the level) and the services.
pub trait MapLoadWorld: ManagerState + MapLoadServices {}
impl<W: ManagerState + MapLoadServices> MapLoadWorld for W {}

/// F6 \[fixed\]. Prepares `map`: stores its level; on the levels 0xF to 0x1F
/// sizes the per-player buffers (for the players of a split-screen map, for
/// none on the quiz map), then tells the party and the health display.
///
/// # Panics
///
/// "map table: no record" for a map without a row on those levels (G-L7-2).
#[doc(alias = "gcsectionDll_entrypoint_0")]
pub fn prepare_map<W: MapLoadWorld>(world: &mut W, map: MapId) {
    let level = world.set_map_level(map);
    if SPLIT_SCREEN_LEVELS.contains(&level.0) {
        let table = world.map_table();
        let split_screen = table.record_has(table.record(map), MapOptions::SPLIT_SCREEN);
        if split_screen {
            let players = world.player_count();
            world.allocate_map_buffers(players);
        } else if map == MP_QUIZ {
            world.allocate_map_buffers(0);
        }
        world.party_section_started();
        world.prepare_health_display(map);
    }
}

/// F7 \[fixed\]. Releases the map: the settings saved if asked, the buffers
/// freed on the levels that have them, the pads stopped.
#[doc(alias = "gcsectionDll_entrypoint_1")]
pub fn release_map<W: MapLoadWorld>(world: &mut W, save_settings: bool) {
    let level = world.manager().level;
    if save_settings {
        world.flush_saved_game();
        world.save_settings_if_changed();
    }
    if BUFFER_LEVELS.contains(&level.0) {
        world.free_map_buffers();
    }
    world.stop_pads();
    world.reset_pause_layer();
}

#[cfg(test)]
mod tests {
    use super::super::WorldManager;
    use super::super::map_table::MapRecord;
    use super::*;

    #[derive(Default)]
    struct Rec {
        manager: WorldManager,
        table: MapTable,
        level_of_map: u8,
        players: i32,
        log: Vec<String>,
    }

    impl ManagerState for Rec {
        fn manager(&self) -> &WorldManager {
            &self.manager
        }
        fn manager_mut(&mut self) -> &mut WorldManager {
            &mut self.manager
        }
    }

    impl MapLoadServices for Rec {
        fn map_table(&self) -> &MapTable {
            &self.table
        }
        fn set_map_level(&mut self, map: MapId) -> LevelId {
            self.log.push(format!("set_map_level {}", map.0));
            LevelId(self.level_of_map)
        }
        fn player_count(&mut self) -> i32 {
            self.log.push("player_count".into());
            self.players
        }
        fn allocate_map_buffers(&mut self, players: i32) {
            self.log.push(format!("allocate {players}"));
        }
        fn party_section_started(&mut self) {
            self.log.push("party".into());
        }
        fn prepare_health_display(&mut self, map: MapId) {
            self.log.push(format!("health {}", map.0));
        }
        fn flush_saved_game(&mut self) {
            self.log.push("flush".into());
        }
        fn save_settings_if_changed(&mut self) -> i32 {
            self.log.push("settings".into());
            0
        }
        fn free_map_buffers(&mut self) {
            self.log.push("free".into());
        }
        fn stop_pads(&mut self) {
            self.log.push("pads".into());
        }
        fn reset_pause_layer(&mut self) {
            self.log.push("pause".into());
        }
    }

    /// Map 5 is a split-screen map, map 6 is not, map 0x189 is the quiz.
    fn world(level: u8) -> Rec {
        let row = |map, options| MapRecord {
            map: MapId(map),
            options: MapOptions(options),
            level: LevelId(0),
        };
        Rec {
            table: MapTable {
                rows: vec![
                    row(1, 0),
                    row(5, 0x20),
                    row(6, 0x1),
                    row(0x189, 0),
                    row(0, 0),
                ],
            },
            level_of_map: level,
            players: 3,
            ..Rec::default()
        }
    }

    #[test]
    fn a_split_screen_map_allocates_for_its_players() {
        let mut world = world(0x10);
        prepare_map(&mut world, MapId(5));
        assert_eq!(
            world.log,
            [
                "set_map_level 5",
                "player_count",
                "allocate 3",
                "party",
                "health 5"
            ]
        );
    }

    #[test]
    fn the_quiz_allocates_for_no_players() {
        let mut world = world(0x10);
        prepare_map(&mut world, MapId(0x189));
        assert_eq!(
            world.log,
            ["set_map_level 393", "allocate 0", "party", "health 393"]
        );
    }

    #[test]
    fn another_map_allocates_nothing() {
        let mut world = world(0x10);
        prepare_map(&mut world, MapId(6));
        assert_eq!(world.log, ["set_map_level 6", "party", "health 6"]);
    }

    #[test]
    fn only_the_levels_from_0xf_to_0x1f_prepare_anything() {
        for (level, prepares) in [(0xE, false), (0xF, true), (0x1F, true), (0x20, false)] {
            let mut world = world(level);
            prepare_map(&mut world, MapId(5));
            assert_eq!(world.log.len() > 1, prepares, "level {level:#x}");
        }
    }

    #[test]
    #[should_panic(expected = "map table: no record")]
    fn preparing_an_unknown_map_on_a_split_screen_level_panics() {
        prepare_map(&mut world(0x10), MapId(99));
    }

    #[test]
    fn an_unknown_map_on_another_level_is_not_asked() {
        let mut world = world(2);
        prepare_map(&mut world, MapId(99));
        assert_eq!(world.log, ["set_map_level 99"]);
    }

    #[test]
    fn releasing_without_saving_frees_and_stops() {
        let mut world = world(0);
        world.manager.level = LevelId(1);
        release_map(&mut world, false);
        assert_eq!(world.log, ["free", "pads", "pause"]);
    }

    #[test]
    fn releasing_with_saving_saves_first() {
        let mut world = world(0);
        world.manager.level = LevelId(0x1F);
        release_map(&mut world, true);
        assert_eq!(world.log, ["flush", "settings", "free", "pads", "pause"]);
    }

    #[test]
    fn the_buffers_are_freed_on_levels_1_to_0x1f_only() {
        for (level, frees) in [(0, false), (1, true), (0x1F, true), (0x20, false)] {
            let mut world = world(0);
            world.manager.level = LevelId(level);
            release_map(&mut world, false);
            assert_eq!(
                world.log.contains(&"free".to_string()),
                frees,
                "level {level:#x}"
            );
        }
    }
}
