//! Loading and switching maps: the world's block, the game's block and the
//! level.
//!
//! The root of the world (`g1/manager.md`, from `core2/1EC3810.c`,
//! `core2/1E80A70.c` and `core2/1EA0AA0.c`). Wave 4b's step K0-D declared the
//! shared items: the ids T1 to T4 and T6, the world's block `WorldCore` (T5),
//! the game's block `GameCore` with the warp request `WarpRequest` (T31, T32;
//! Q-4b-5: one block, the warp request is `world::transit`'s typed part), the
//! state `WorldManager` (S1) with the state trait [`ManagerState`] (F1) and the
//! service trait [`ManagerWorld`] (F20 and the methods the plan adds by R-up
//! and R-leaf). The step `rest_manager` ports **the 32 functions of the
//! plan**, split over three files:
//!
//! | Original | Rust |
//! |---|---|
//! | `func_800EA05C`, `func_800EA090`, `func_800EA09C`, `func_800EA364` | [`WorldManager::current_map`], [`WorldManager::map_entrance`], [`WorldManager::world_state`], [`WorldManager::previous_map`] |
//! | `func_800EA334`, `func_800EA340`, `func_800EA34C`, `func_800EA358` | [`WorldManager::set_update_enabled`], [`WorldManager::update_enabled`], [`WorldManager::set_draw_enabled`], [`WorldManager::draw_enabled`] |
//! | `func_800EA068`, `func_800EA0A8`, `func_800EA0CC`, `func_800EA124`, `func_800EA148` | [`map_has`], [`free_world`], [`init_world`], [`check_world`], [`set_world_state`] |
//! | `func_800EA170` | [`update_world`] (with the private `update_simulation` and `update_presentation`) |
//! | `func_800A718C`, `func_800A72A4`, `func_800A7380`, `func_800A76F4` | [`map_change::reset_default_view`], [`map_change::load_map`], [`map_change::unload_map`], [`map_change::change_map`] |
//! | `func_800C71B0` to `func_800C7574` | [`environment_markers`] (F21 to F32) |
//!
//! Original globals: `D_80132DC0` is [`WorldManager::core`], `D_8012762C` is
//! [`WorldManager::level`], `D_80127630` is [`WorldManager::game`],
//! `D_8011A8A0`, `D_8011A904` and `D_8012AAF0` are
//! [`WorldManager::environment`]. The leaves' record in
//! [`WorldManager::map_states`] is 4d's [`MapStateStore`] (`map_state_store`).
//!
//! # Equivalence decisions
//!
//! - **The drivers are lists of up-calls** (4b §5.3 step 9): `update_world`,
//!   `load_map`, `unload_map` and `change_map` call the other modules through
//!   their service traits in the original's order and keep no state of their
//!   own. What the original calls and the port drops (the defragmentation and
//!   the heap's ageing, D-20, R-3.6): `func_800FFBE4`, `func_800BFCC4` (an empty
//!   function), `func_8001B50C`, `func_800ABA9C`, `func_80100534`,
//!   `func_800D154C` in the update, `func_801101C0` and `func_80081724` in the
//!   map's load, unload and change, and the loop of `func_800A71E0` after its
//!   first call.
//! - **The getters and setters are methods of [`WorldManager`].** The two
//!   switches store the low halfword of their argument (\[O1\]); the setters'
//!   `int` argument is the original's.
//! - **`check_world`** (`func_800EA124`) hands the world's block to the
//!   lifecycle's stripped assertion (`_gsworldDll_entrypoint_4`), which has no
//!   effect; `func_800EA124` itself has no caller in the game: the port does
//!   nothing.
//! - **`map_has`** (`func_800EA068`) has no `return` in the original; its
//!   result is the callee's, which the port returns.

use self::environment_markers::{EnvironmentMarkers, EnvironmentWorld, update_environment_markers};
use crate::actors::framework::world::{
    FrameworkWorld, LightingWorld, ModelRenderWorld, ModelWorld, MusicWorld, ParticleWorld,
    SoundWorld, SpriteWorld,
};
use crate::actors::player::party::PartyWorld;
use crate::actors::player::vitals::VitalsWorld;
use crate::session::SessionWorld;
use crate::subsystems::camera::CameraWorld;
use crate::subsystems::dialog::DialogWorld;
use crate::subsystems::paths::PathWorld;
use crate::subsystems::progress::ProgressWorld;
use crate::subsystems::timers::TimerWorld;
use crate::subsystems::ui::UiWorld;
use crate::world::mesh_fx::MeshFxWorld;
use crate::world::scene::SceneWorld;

pub mod environment_markers;
pub mod level;
pub mod lifecycle;
pub mod map_change;
pub mod map_load;
pub mod map_state_store;
pub mod map_table;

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
    /// +0x04: set when memory ran out (`session::game::mark_memory_purged`);
    /// the pause screen reads it.
    pub memory_purged: i16,
    /// +0x06 [O1: the two setters store 1 and 0, the getter returns the
    /// halfword]: the next change of map neither leaves nor enters a level.
    pub keep_level: i16,
    /// +0x08: seconds since the game started, stepped by every update.
    pub timer: f32,
    /// +0x0C: seconds in the playing mode since it was entered; pausing is
    /// refused below the threshold.
    pub pause_delay: f32,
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
    /// The game plays (added by `session`).
    pub const MODE_PLAYING: i16 = 3;
    pub const MODE_PAUSED: i16 = 4;
    /// A special sequence (an intro, an ending, a demo) plays.
    pub const MODE_SPECIAL_SEQUENCE: i16 = 5;
}

pub use level::{LevelRule, Levels};
pub use map_state_store::MapStateStore;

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
    /// NEW \[P4-04: Q-4dL7-7; R-leaf\]: the leaf `level`'s state (`D_8012762D` and the overlay's
    /// two tables).
    pub levels: Levels,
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

    // -- Wave 4d's step 4d-0 (INTERFACE 5.2.1): the methods 4d adds, each required; the owner's plan names the rest (R-up).
    /// `_gclevel_entrypoint_3`. Whether a level is open; `true` for a level without a rule.
    fn level_is_open(&mut self, level: crate::world::manager::LevelId) -> bool;
}

// ---------------------------------------------------------------- the world's block (F3-F16)

impl WorldManager {
    /// F3 \[fixed\]. The map of the world's block.
    #[doc(alias = "func_800EA05C")]
    pub fn current_map(&self) -> MapId {
        self.core.map
    }

    /// F5 \[fixed\]. The entrance the map was entered by, the halfword as it is.
    #[doc(alias = "func_800EA090")]
    pub fn map_entrance(&self) -> i16 {
        self.core.entrance
    }

    /// F6 \[fixed\]. The world's state.
    #[doc(alias = "func_800EA09C")]
    pub fn world_state(&self) -> WorldState {
        self.core.state
    }

    /// F12 \[fixed\]. Switches the world's update on or off: stores the low
    /// halfword of its argument \[O1\].
    #[doc(alias = "func_800EA334")]
    pub fn set_update_enabled(&mut self, enabled: i32) {
        self.core.update_enabled = enabled as i16;
    }

    /// F13 \[fixed\]. The update switch, the halfword as it is.
    #[doc(alias = "func_800EA340")]
    pub fn update_enabled(&self) -> i16 {
        self.core.update_enabled
    }

    /// F14 \[fixed\]. Switches the world's draw on or off: stores the low
    /// halfword of its argument \[O1\].
    #[doc(alias = "func_800EA34C")]
    pub fn set_draw_enabled(&mut self, enabled: i32) {
        self.core.draw_enabled = enabled as i16;
    }

    /// F15 \[fixed\]. The draw switch, the halfword as it is.
    #[doc(alias = "func_800EA358")]
    pub fn draw_enabled(&self) -> i16 {
        self.core.draw_enabled
    }

    /// F16 \[fixed\]. The map before this one. One caller, in wave 5.
    #[doc(alias = "func_800EA364")]
    pub fn previous_map(&self) -> MapId {
        self.core.previous_map
    }
}

/// F4 \[fixed, 4b\]. Whether the current map's record has the options: the
/// map table's test with the record of the world's block. \[D\]: the original
/// has no `return`; the callee's result stays in the result register.
#[doc(alias = "func_800EA068")]
pub fn map_has<W: ManagerState + ManagerWorld>(world: &mut W, options: MapOptions) -> bool {
    let record = world.manager().core.map_record;
    world.record_has(record, options)
}

/// F7 \[fixed\]. Frees the map's subsystems (the lifecycle's step with the
/// world's block).
#[doc(alias = "func_800EA0A8")]
pub fn free_world<W: ManagerWorld>(world: &mut W) {
    world.free_map_subsystems();
}

/// F8 \[fixed\]. Sets a map up: the level theme's preload, the animated
/// textures' reset, the map model's and the sky's load, then the lifecycle's
/// set-up, in this order. `setup_mode` goes to the lifecycle as it comes (its
/// one caller passes 0).
#[doc(alias = "func_800EA0CC")]
pub fn init_world<W>(world: &mut W, map: MapId, entrance: i32, setup_mode: i32)
where
    W: ManagerWorld + MusicWorld + ModelRenderWorld + SceneWorld,
{
    world.preload_level_theme(map);
    world.reset_animated_textures();
    world.load_map_model(map);
    world.load_sky_textures(map);
    world.init_map_subsystems(map, entrance, setup_mode);
}

/// F9 \[fixed\]. The lifecycle's stripped assertion: the original hands the
/// world's block to `_gsworldDll_entrypoint_4`, which does nothing observable
/// (P2-30: Q-4dL7-2, the mapping gives it to `none::matching_artifact`). No
/// caller in the game (decomp `dd255b2`).
#[doc(alias = "func_800EA124")]
pub fn check_world<W: ManagerWorld>(world: &mut W) {
    let _ = world;
}

/// F10 \[fixed\]. Changes the world's state through the lifecycle, which tells
/// the subsystems and stores it.
#[doc(alias = "func_800EA148")]
pub fn set_world_state<W: ManagerWorld>(world: &mut W, state: WorldState) {
    world.apply_world_state(state);
}

/// What [`update_world`] reaches: one bound for the driver.
pub trait WorldUpdate:
    EnvironmentWorld
    + PathWorld
    + UiWorld
    + SessionWorld
    + ParticleWorld
    + MeshFxWorld
    + FrameworkWorld
    + SoundWorld
    + PartyWorld
    + SceneWorld
    + CameraWorld
    + VitalsWorld
    + TimerWorld
    + ProgressWorld
    + LightingWorld
    + ModelWorld
    + ModelRenderWorld
    + SpriteWorld
    + DialogWorld
{
}

impl<W> WorldUpdate for W where
    W: EnvironmentWorld
        + PathWorld
        + UiWorld
        + SessionWorld
        + ParticleWorld
        + MeshFxWorld
        + FrameworkWorld
        + SoundWorld
        + PartyWorld
        + SceneWorld
        + CameraWorld
        + VitalsWorld
        + TimerWorld
        + ProgressWorld
        + LightingWorld
        + ModelWorld
        + ModelRenderWorld
        + SpriteWorld
        + DialogWorld
{
}

/// F11 \[fixed\]. A frame of the world: the steps of `g1/manager.md` §6.1 in
/// the original's order; always `true`.
///
/// Always: the frame throttle counts the frame, the path clock and the
/// counters' slots advance, and unless the game is paused the weather. Then
/// nothing more while the update switch is 0. Otherwise the simulation's steps
/// (`update_simulation`) and the presentation's (`update_presentation`) follow.
#[doc(alias = "func_800EA170")]
pub fn update_world<W: WorldUpdate>(world: &mut W) -> bool {
    world.frame_throttle_mut().advance();
    world.advance_path_clock();
    world.update_counter_slots();
    if world.game_mode() != GameCore::MODE_PAUSED {
        world.update_weather();
    }
    if world.manager().update_enabled() == 0 {
        return true;
    }
    update_simulation(world);
    update_presentation(world);
    true
}

/// H1 \[preferred\]. The steps of [`update_world`] that run only while the
/// update is enabled, up to the timers and counters; while the world plays,
/// the health display and the play time.
fn update_simulation<W: WorldUpdate>(world: &mut W) {
    world.update_mesh_bounce_before_actors();
    if world.has_map_mesh_effects() {
        world.update_map_mesh_effects();
    }
    world.update_world_objects();
    world.free_finished_channels();
    world.update_mesh_bounce_after_actors();
    world.update_players();
    world.update_map_sections();
    world.update_shared_emitters();
    world.age_pose_buffers();
    world.update_shakes();
    world.update_cameras();
    world.update_air();
    world.update_timers();
    world.update_counters();
    if world.manager().world_state() == WorldState::PLAYING {
        world.update_health_display();
        world.update_play_time();
    }
}

/// H2 \[preferred\]. The rest of an enabled frame: from the map tint to the
/// lights' end of frame.
fn update_presentation<W: WorldUpdate>(world: &mut W) {
    world.update_map_tint();
    if world.has_light_tweens() {
        world.update_light_tweens();
    }
    world.collect_unused_assets(1);
    world.advance_sky();
    world.update_emitters();
    world.advance_animated_textures();
    world.advance_sprite_animations();
    world.end_dialog_line();
    world.update_dialog();
    world.release_stale_resources(true);
    update_environment_markers(world);
    world.release_pending_vertex_instances();
    world.finish_frame();
    world.update_map_lighting();
    world.end_light_frame();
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
