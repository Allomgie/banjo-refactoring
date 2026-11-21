//! Loading and switching maps: the world's block, the game's block and the
//! level.
//!
//! **Wave 4b's step K0-D declares this module's shared items; it ports no
//! original function.** What is declared here: the ids T1 to T4 and T6, the
//! world's block `WorldCore` (T5), the game's block `GameCore` with the warp
//! request `WarpRequest` (T31, T32; Q-4b-5: one block, the warp request is
//! `world::transit`'s typed part), the state `WorldManager` (S1) with the
//! state trait [`ManagerState`] (F1) and the service trait [`ManagerWorld`]
//! (F20 and the methods `g1/manager.md` adds by R-up and R-leaf). The
//! functions of the TUs `core2/1EC3810.c`, `core2/1E80A70.c` and
//! `core2/1EA0AA0.c` come with the unit `g1/manager.md`: its files are
//! [`map_change`] and [`environment_markers`], the rest are methods on
//! [`WorldManager`] and free functions of this file.
//!
//! Original globals: `D_80132DC0` is [`WorldManager::core`], `D_8012762C` is
//! [`WorldManager::level`], `D_80127630` is [`WorldManager::game`],
//! `D_8011A8A0`, `D_8011A904` and `D_8012AAF0` are
//! [`WorldManager::environment`]. The leaves' record in
//! [`WorldManager::map_states`] is 4d's: provisional until it ports it.

use self::environment_markers::EnvironmentMarkers;

pub mod environment_markers;
pub mod map_change;

/// T1 \[fixed, 4b\]. A map (`map_e`). \[O2\]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct MapId(pub u16);

impl MapId {
    /// No map: what a warp request holds when nothing is asked for.
    pub const NONE: MapId = MapId(0);
}

/// T2 \[fixed, 4b\]. A level (`D_8012762C`). \[O2\]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct LevelId(pub u8);

/// T3 [fixed, 4b; `LOADING` preferred]. What the world does in a frame. \[O2\]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct WorldState(pub i16);

impl WorldState {
    /// The actors are not updated.
    pub const HELD: Self = Self(1);
    /// The game is played.
    pub const PLAYING: Self = Self(2);
    /// A map is set up or left (the lifecycle stores it; the loading mode asks for it).
    pub const LOADING: Self = Self(3);
}

/// T4 \[fixed, 4b\]. Options of a map in the map table. \[O2, R-bit\]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct MapOptions(pub u32);

impl MapOptions {
    /// The frame's draw lists take every actor, without the walk over the
    /// cubes (`func_800BD594`). \[fixed: group 1 decides on the bit\]
    pub const DRAWS_ALL_ACTORS: Self = Self(0x200);
    /// Bit 0 \[P, P1-05: Q-4dT1-15\]: the map melts the snowball (T1's name).
    pub const MELTS_SNOW: Self = Self(0x1);
    /// Bit 5 [P, L7 `map_table.md`]: a split-screen map (T2's `VERSUS`
    /// for the same bit dropped: APPLY_DECISIONS #26).
    pub const SPLIT_SCREEN: Self = Self(0x20);
    /// Bit 6 \[P, P1-05: Q-4dT2-2\]: a multiplayer arena (T2's name; T3's
    /// `SUBMARINE_ARENA` proposal for the same bit uses it).
    pub const DEATHMATCH: Self = Self(0x40);
    /// Bit 7 [P, L7 `map_model.md`]: the map has environment zones.
    pub const ZONES: Self = Self(0x80);
    /// Bit 10 \[P, P1-05: Q-4dT2-2\]: the clockwork's short fuse (T2's name).
    pub const SHORT_FUSE: Self = Self(0x400);
    /// Bit 11 \[P, P1-05: Q-4dT2-2\]: a minigame map (T2's name).
    pub const MINIGAME: Self = Self(0x800);
    /// Bit 14 \[P, P1-05: Q-4dT2-2\]: the players' attacks hit each other
    /// (T2's name).
    pub const PLAYERS_HIT_PLAYERS: Self = Self(0x4000);
}

/// T6 \[fixed, 4b\]. A record of the map table. \[O14\]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct MapRecordRef(pub u16);

/// T5 \[fixed, 4b; the two placeholders named\]. `D_80132DC0` (0x10 bytes).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct WorldCore {
    /// +0x00.
    pub state: WorldState,
    /// +0x02.
    pub map: MapId,
    /// +0x04 \[O14\].
    pub map_record: Option<MapRecordRef>,
    /// +0x08: the entrance the map was entered by (the lifecycle stores the
    /// low halfword of what `init_world` gets).
    pub entrance: i16,
    /// +0x0A \[O1: the setter stores the low halfword of its argument\].
    pub update_enabled: i16,
    /// +0x0C \[O1, as +0x0A\].
    pub draw_enabled: i16,
    /// +0x0E: the map before this one (the lifecycle copies `map` here).
    pub previous_map: MapId,
}

/// T7 \[fixed\]. The kind of warp the game is asked to make (`D_80127630`
/// +0x12): the setter stores the low byte of its argument, the game's
/// update switches on it. \[O2\]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct WarpKind(pub u8);

impl WarpKind {
    pub const NONE: Self = Self(0);
    /// Load the map and play.
    pub const PLAY: Self = Self(1);
    /// Load the map and stay in the game's mode.
    pub const KEEP_MODE: Self = Self(2);
    /// Load the map for a special sequence.
    pub const SPECIAL_SEQUENCE: Self = Self(3);
}

/// T8 [fixed, 4b T32; `kind` and the four flags named]. The warp request
/// (`D_80127630` +0x10..+0x18); `world::transit`'s part of [`GameCore`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct WarpRequest {
    /// +0x10.
    pub map: MapId,
    /// +0x12 \[O2\] (4b's `pending`: Q-4b1-1).
    pub kind: WarpKind,
    /// +0x13.
    pub entrance: u8,
    /// +0x14: the screen transition of the warp, 0 for none.
    pub transition: u8,
    /// +0x15 [O1: copied from `reload_level_next`, which holds 0 or 1; read as a number by `change_map`].
    pub reload_level: u8,
    /// +0x16 [O1 form: every writer stores 0 or 1; `change_map` passes the byte on as a test].
    pub reset_game: u8,
    /// +0x17: the entry of the transition list (`request_listed_transition`).
    pub transition_entry: u8,
    /// +0x18: makes the next same-game warp reload the level (set by Chuffy).
    pub reload_level_next: u8,
}

/// T9 \[fixed, 4b T31; the fields group 1's functions touch are named\]. The
/// game's block `D_80127630` (0x20 bytes).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GameCore {
    /// +0x00: saved before a map change and restored after it; no other
    /// reader in group 1 (name: Q-4b1-9).
    pub carried_over: i16,
    /// +0x02 \[O2\].
    pub mode: i16,
    /// +0x04: `session`'s.
    pub unknown_04: i16,
    /// +0x06 [O1: the two setters store 1 and 0, the getter returns the
    /// halfword]: the next change of map neither leaves nor enters a level.
    pub keep_level: i16,
    /// +0x08..+0x0F: `session`'s (the game's timer, the pause delay).
    pub unknown_08: [u8; 8],
    /// +0x10..+0x18.
    pub warp: WarpRequest,
    /// +0x19: `session`'s.
    pub unknown_19: u8,
    /// +0x1A: a queued change of mode: the mode plus one, 0 for none [O4:
    /// stored as the low byte of the sum, so the raw byte is kept].
    pub queued_mode: u8,
    /// +0x1B: the queued change's second argument.
    pub queued_mode_fade_in: u8,
    /// +0x1C: the mode the game goes to after the running map change; 2 otherwise.
    pub mode_after_load: u8,
    /// +0x1D..+0x1F: `session`'s.
    pub unknown_1d: [u8; 3],
}

impl GameCore {
    /// The modes group 1 tests (`session` owns the value space).
    pub const MODE_LOADING: i16 = 2;
    pub const MODE_PAUSED: i16 = 4;
}

/// A leaf's record: what the maps of a level keep (`D_80127194`; 4d L7
/// `map_state_store`, T9). **Provisional declaration of wave 4b's step
/// K0-D** (R-field, P4-04: Q-4dL7-7): the owner is 4d's leaf, which
/// completes it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MapStateStore {}

/// S1 \[fixed, 4b\]. The state of `world::manager`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct WorldManager {
    /// `D_80132DC0`.
    pub core: WorldCore,
    /// `D_8012762C` (the leaf `level` writes it).
    pub level: LevelId,
    /// `D_80127630`.
    pub game: GameCore,
    /// `D_8011A8A0`'s run-time part, `D_8011A904`, `D_8012AAF0`.
    pub environment: EnvironmentMarkers,
    /// NEW \[P4-04: Q-4dL7-7; R-field\]: what the maps of a level keep
    /// (`D_80127194`), 4d L7's `MapStateStore`.
    pub map_states: MapStateStore,
}

/// F1 \[fixed, 4b\]. The state trait.
pub trait ManagerState {
    fn manager(&self) -> &WorldManager;
    fn manager_mut(&mut self) -> &mut WorldManager;
}

/// Up-calls into `world::manager` and its leaves (`map_table`, `level`,
/// `map_state_store`, `lifecycle`; 4b's F20, with the methods the plans add
/// by R-up and R-leaf). **State, not a call:** `current_level` and `game`.
///
/// The first ten methods are the interface plan's F20; the rest are the
/// root's functions that other modules call, and the leaves' functions the
/// root calls, as `g1/manager.md` names them. The concrete `World` forwards
/// each to the function or leaf entry point its doc names.
pub trait ManagerWorld {
    /// The map of the world's block (`func_800EA05C`).
    fn current_map(&mut self) -> MapId;
    /// Whether the current map's record has the options (the map table's
    /// test; `func_800EA068` with `_gcsectionDll_entrypoint_3`).
    fn map_has(&mut self, options: MapOptions) -> bool;
    /// The world's state (`func_800EA09C`).
    fn world_state(&mut self) -> WorldState;
    /// The level (`D_8012762C`): state, not a call (4b F20; row 5 of
    /// INTERFACE 5.2.3: `&self`).
    fn current_level(&self) -> LevelId;
    /// A map's record in the map table (`_gcsectionDll_entrypoint_2` and
    /// `_4`).
    fn map_record(&mut self, map: MapId) -> Option<MapRecordRef>;
    /// A map's level.
    fn map_level(&mut self, map: MapId) -> LevelId;
    /// Whether the current level has the features of `mask`: the level's
    /// feature word masked (`_gclevel_entrypoint_4`; 4b interface plan F39's
    /// `level_feature`).
    fn level_feature(&mut self, mask: i32) -> i32;
    /// Restores the state the map stored for itself
    /// (`_cosectionstor_entrypoint_4`; 4b's `restore_map_state(MapId)`, row
    /// 5). Step R-D, `g2/spawn_respawn.md` §5.4 (C45).
    fn restore_map_state(&mut self, map: MapId);
    /// `func_800EA34C`.
    fn set_draw_enabled(&mut self, enabled: i32);
    /// `_gcsectionDll_entrypoint_3`.
    fn record_has(&mut self, record: Option<MapRecordRef>, options: MapOptions) -> bool;
    // the root's functions that other modules call (R-up)
    /// `func_800EA090` (5a-1's name).
    fn map_entrance(&mut self) -> i16;
    /// `func_800EA364`.
    fn previous_map(&mut self) -> MapId;
    /// `func_800EA334`.
    fn set_update_enabled(&mut self, enabled: i32);
    /// `func_800EA340`: the halfword as it is.
    fn update_enabled(&mut self) -> i16;
    /// `func_800EA358`: the halfword as it is.
    fn draw_enabled(&mut self) -> i16;
    /// `D_80132DCC`: state, not a call (the scene's draw pass reads the word itself).
    fn draw_switch(&self) -> i16;
    /// `func_800EA148`.
    fn set_world_state(&mut self, state: WorldState);
    /// `func_800EA170`.
    fn update_world(&mut self) -> bool;
    /// `func_800A72A4`, `func_800A7380`, `func_800A76F4` (`session` calls them).
    fn load_map(&mut self, map: MapId, entrance: i32, reload_level: bool, reset_game: bool);
    fn unload_map(&mut self, flush: bool);
    fn change_map(&mut self, mode: i16);
    /// `func_800C73A4`, `func_800C7500`, `func_800C7574` (the leaf `lifecycle` calls them).
    fn load_environment_markers(&mut self);
    fn leave_environment_markers(&mut self);
    fn environment_state_changed(&mut self, next: WorldState);
    /// `D_80127630`: state, not a call. `world::transit` and `session` read
    /// and write their parts of the block through it (Q-4b-5).
    fn game(&self) -> &GameCore;
    fn game_mut(&mut self) -> &mut GameCore;
    // the leaves' functions the root calls (R-leaf; named here by R-up)
    /// `_gsworldDll_entrypoint_1`: frees the map's subsystems, in the lifecycle's order.
    fn free_map_subsystems(&mut self);
    /// `_gsworldDll_entrypoint_2`: sets the map's subsystems up; stores the map, its record and the entrance.
    fn init_map_subsystems(&mut self, map: MapId, entrance: i32, setup_mode: i32);
    /// `_gsworldDll_entrypoint_3`: tells the subsystems of the change, then stores the state.
    fn apply_world_state(&mut self, state: WorldState);
    /// `_cosectionstor_entrypoint_3`.
    fn store_map_state(&mut self, map: MapId);
    /// `_gclevel_entrypoint_0`, `_gclevel_entrypoint_1`.
    fn enter_level(&mut self, map: MapId, entrance: i32);
    fn leave_level(&mut self);
    /// `_gcsectionDll_entrypoint_0`, `_gcsectionDll_entrypoint_1`.
    /// The entrance is not read (P2-31: Q-4dL7-13): the map only.
    fn prepare_map(&mut self, map: MapId);
    /// NEW \[P4-04: Q-4dL7-17\]: L7 `level::set_level_from_map` (the map's level
    /// into `WorldManager::level`).
    fn set_level_from_map(&mut self, map: MapId) -> LevelId;
    /// NEW \[P4-04: Q-4dL7-8\]: `_gcsectionDll_entrypoint_5`, whether the map
    /// table knows the map.
    fn map_known(&mut self, map: MapId) -> bool;
    fn release_map(&mut self, save_settings: bool);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_ids_and_the_constants_have_the_plans_values() {
        assert_eq!(MapId::NONE, MapId(0));
        assert_eq!(WorldState::HELD, WorldState(1));
        assert_eq!(WorldState::PLAYING, WorldState(2));
        assert_eq!(WorldState::LOADING, WorldState(3));
        assert_eq!(WarpKind::NONE.0, 0);
        assert_eq!(WarpKind::PLAY.0, 1);
        assert_eq!(WarpKind::KEEP_MODE.0, 2);
        assert_eq!(WarpKind::SPECIAL_SEQUENCE.0, 3);
        assert_eq!(GameCore::MODE_LOADING, 2);
        assert_eq!(GameCore::MODE_PAUSED, 4);
    }

    #[test]
    fn the_map_options_are_the_bits_the_plans_name() {
        assert_eq!(MapOptions::MELTS_SNOW.0, 1 << 0);
        assert_eq!(MapOptions::SPLIT_SCREEN.0, 1 << 5);
        assert_eq!(MapOptions::DEATHMATCH.0, 1 << 6);
        assert_eq!(MapOptions::ZONES.0, 1 << 7);
        assert_eq!(MapOptions::DRAWS_ALL_ACTORS.0, 1 << 9);
        assert_eq!(MapOptions::SHORT_FUSE.0, 1 << 10);
        assert_eq!(MapOptions::MINIGAME.0, 1 << 11);
        assert_eq!(MapOptions::PLAYERS_HIT_PLAYERS.0, 1 << 14);
    }
}
