//! The dynamic camera: its components, modes, presets and node database
//! (ARCHITECTURE section 4.4).
//!
//! **Wave 4b's step K0-D declares this module's shared items; it ports no
//! original function.** What is declared here: the camera id [`CameraRef`] (T26),
//! the state [`Cameras`] (S10) with the state trait [`CameraState`] (F10), the
//! service trait [`CameraWorld`] (F29 and the methods `g3/views.md` section 0
//! adds) and [`ViewWorld`] (F30: `bt_render::camera`'s views, beside
//! [`CameraWorld`], Q-4b-3). The submodules are the files the seven plans of
//! this module name in their section 6, as far as the mapping allows
//! (`check_mapping.py tree` accepts a file only below a mapped module):
//! `g3/views.md`: [`views`], [`facades`], [`nodes`]; `g3/controller.md`:
//! [`controller`], [`underwater`], [`clip_planes`]; `g3/dynamic.md`: [`dynamic`]
//! (with the spring, which the plan puts in `dynamic/spring.rs`);
//! `g3/components.md`: [`components`] (one file for the plan's seven files);
//! `g3/collision.md`: [`collision`]; `g3/shakes.md`: [`shakes`];
//! `g3/player_control.md`: [`player_control`], [`region_tracker`],
//! [`map_settings`]. Each declares the records its plan puts there and is
//! filled by that plan's functions.
//!
//! Original globals: `D_801276D0` is [`Cameras::views`], `D_80119540` is
//! [`Cameras::nodes`], `D_8012CF90` is [`Cameras::shakes`]. The records of 4d
//! L1's leaves are provisional.

use crate::actors::framework::markers::MarkerId;
use crate::actors::framework::props::NodePropRef;
use crate::actors::player::PlayerSlot;
use crate::subsystems::camera::collision::EscapeSweeps;
use crate::subsystems::camera::controller::ControllerMode;
use crate::subsystems::camera::controller::Pod;
use crate::subsystems::camera::dynamic::{DynamicMode, ModeFlags, ModeHook};
use crate::subsystems::camera::nodes::NodeDatabase;
use crate::subsystems::camera::nodes::{NodeDataRef, NodeStrides};
use crate::subsystems::camera::player_control::{
    CameraTableSelection, MapCameraTables, PlayerCameraControl, ZoomPresetTables,
};
use crate::subsystems::camera::region_tracker::RegionTracker;
use crate::subsystems::camera::shakes::{ShakeAxis, ShakeRef, Shakes};
use crate::subsystems::camera::underwater::UnderwaterTables;
use crate::subsystems::camera::views::ViewSlots;
use crate::world::manager::{MapId, WorldState};
use bt_assets::level::stream::Reader;
use bt_core::math::vec3::{ShortVec3, Vec3};
use bt_render::gfx::display_list::DisplayList;
use bt_render::gfx::split_screen::ViewHandle;

pub mod clip_planes;
pub mod collision;
pub mod components;
pub mod controller;
pub mod deflect;
pub mod dynamic;
pub mod facades;
pub mod map_settings;
pub mod modes;
pub mod node_db;
pub mod nodes;
pub mod player_camera;
pub mod player_control;
pub mod pod;
pub mod region_tracker;
pub mod shakes;
pub mod start;
pub mod underwater;
pub mod views;
pub mod wibble;

/// A camera, as the actors' kit and the player ask for it: the view slot
/// that holds the camera's controller, which is the player's slot (O14: the
/// original passes a pointer to the controller). T26 of the 4b interface
/// plan.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CameraRef(pub u8);

/// The view slots (one per player slot and four more).
pub const VIEW_SLOT_COUNT: usize = 8;

/// S10 of the 4b interface plan, with the fields this group fixes [the
/// interface plan's two counts are `views.used` and `views.pane_count`].
#[derive(Debug, Default)]
pub struct Cameras {
    /// `D_801276D0` (unit `views`).
    pub views: ViewSlots,
    /// `D_80119540` (unit `views`) \[O4; D-20\].
    pub nodes: Option<Box<NodeDatabase>>,
    /// `D_8012CF90` (unit `shakes`).
    pub shakes: Shakes,
    /// `D_80137320`, `D_80137330`: the start placement the start leaf writes
    /// (unit `controller`, F7) \[O6 exception D7: the leaf's out-pointers\].
    pub start_position: Vec3,
    pub start_rotation: Vec3,
    /// `D_801270F0`, `D_80127100` (unit `player_control`) \[O14\].
    pub selection: CameraTableSelection,
    /// ROM content loaded at start-up (R-1.10): `D_8011951C`,
    /// `D_801247A0`'s flag words, `D_80124A38` to `D_80124A48`,
    /// `D_80124A50`/`D_80124A58`, the zoom presets, the map settings.
    pub node_strides: NodeStrides,
    pub mode_flags: ModeFlags,
    pub escape_sweeps: EscapeSweeps,
    pub underwater_tables: UnderwaterTables,
    pub zoom_presets: ZoomPresetTables,
    pub map_settings: MapCameraTables,
    /// The leaves' ROM tables (R-field, P4-06: Q-4dL1-33; L1's
    /// `LeafTables`: `dialog_framing` (`DialogFramingSteps`),
    /// `node_defaults`, `probe_ids`), loaded with the root's tables.
    pub leaf_tables: LeafTables,
    // The leaves' state (4d, R-field) follows here.
}

/// F10 of the 4b interface plan \[fixed there\].
#[allow(clippy::too_many_arguments)]
pub trait CameraState {
    fn cameras(&self) -> &Cameras;
    fn cameras_mut(&mut self) -> &mut Cameras;
}

/// L1's leaf tables (`Cameras::leaf_tables`: the dialog framing steps, the
/// node defaults, the probe ids; ROM content). **Provisional declaration of
/// wave 4b's step K0-D** (R-field, P4-06: Q-4dL1-33): the owner is 4d's L1.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LeafTables {}

/// L1's `node_db` flag mask (the argument of `node_has_flags`, Q-4dL1-36).
/// **Provisional declaration of wave 4b's step K0-D**: the owner is 4d's L1.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct NodeFlags(pub u32);

/// L1's first-person state (`first_person.md`, P2-105). **Provisional
/// declaration of wave 4b's step K0-D**: the owner is 4d's L1.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FirstPersonState(pub i32);

/// Up-calls into `subsystems::camera` and its leaves (`player_camera`,
/// `modes`, `node_db`, `pod`, `start`, `first_person`; 4b's F29 with the
/// methods the plans add by R-up, R-leaf and R-hook, and the demands of 4c
/// and wave 5). The first two methods are 4a's committed ones; `bt_game`'s
/// world implements every method by calling the root's function named in
/// the method's doc, or the leaf's for the R-leaf calls (`g3/views.md`
/// section 0).
#[allow(clippy::too_many_arguments)]
pub trait CameraWorld {
    /// Gives a camera a fixed place (`_ncfixposrot_entrypoint_8`; 4b's F29,
    /// the camera as a [`CameraRef`], row 7). Step R-D,
    /// `g3/navigation.md` C34.
    fn fix_camera(&mut self, camera: Option<CameraRef>, place: i32);
    /// Puts a player's camera behind the player at once
    /// (`_plcamera_entrypoint_8`; 4b's F29). Step R-D, `g3/navigation.md`.
    fn snap_player_camera(&mut self, player: PlayerSlot);
    /// `func_800A8D70` (`views::init_views`), `func_800A8F68`.
    fn init_views(&mut self, map: MapId, entrance: i32);
    fn free_views(&mut self);
    /// `func_800A8E9C`.
    fn update_cameras(&mut self);
    /// `func_800A8EF0`.
    fn draw_camera_effects(&mut self, list: &mut DisplayList, pane: i32);
    /// `func_800E1804` (`shakes::update_shakes`).
    fn update_shakes(&mut self);
    /// `func_800A51C0`.
    fn reset_main_camera(&mut self);
    /// `func_800A54F8`, `func_800A5524`.
    fn fix_main_camera(&mut self, place: i32);
    fn release_main_camera(&mut self);
    /// `func_800A5550`, `func_800A5598`.
    fn enter_camera_path(&mut self, node: NodePropRef, marker: MarkerId);
    fn leave_camera_path(&mut self, node: NodePropRef, marker: MarkerId);
    /// `func_800A92A8` / `func_800A5104` (the world's lifecycle).
    fn world_state_changed(&mut self, previous: WorldState, next: WorldState);
    /// `func_800A9318` / `func_800A5124`.
    fn start_cameras(&mut self, entrance: i32);
    /// `func_800A9378` (the frame driver of `bt_render::gfx`).
    fn update_clip_planes(&mut self);
    /// `func_800A8FDC`, `func_800A907C`, `func_800A91A8`, `func_800A91F4`,
    /// `func_800A9768` (4c's party; 4c INTERFACE row 1205).
    fn add_pane(&mut self) -> i32;
    fn bind_slot(
        &mut self,
        slot: usize,
        quadrant: Option<usize>,
        pane: Option<i32>,
    ) -> Option<usize>;
    fn show_slot_view(&mut self, slot: i32);
    fn release_slot(&mut self, slot: i32);
    fn pane_of_quadrant(&mut self, quadrant: i32) -> i32;
    /// `func_800A93E4`, `func_800A93F8`, `func_800A940C`, `func_800A9420`,
    /// `func_800A946C`, `func_800A9478` (row 1205; the names of 4c-3's and
    /// 5c-6's demands: `view_is_bound` is 4c-3's, 5c-6's `view_in_use` is
    /// the same function, Q-4b3-16). The slot is the player's slot.
    fn view_camera(&mut self, slot: usize) -> Option<CameraRef>;
    fn slot_view(&mut self, slot: usize) -> Option<ViewHandle>;
    fn pane_of_player(&mut self, slot: usize) -> i32;
    fn view_is_bound(&mut self, player: PlayerSlot) -> bool;
    /// `func_800A4CE8` (4c-3's `player_view_position`: the view's position
    /// of the player's slot).
    fn player_view_position(&mut self, player: PlayerSlot) -> Vec3;
    fn pane_count(&mut self) -> i32;
    fn player_of_pane(&mut self, pane: i32) -> Option<PlayerSlot>;
    /// `func_800A50B0`, `func_800A5144`, `func_800A5490` (4c).
    fn set_main_camera_mode(&mut self, mode: ControllerMode);
    fn update_main_camera_now(&mut self);
    fn main_camera_submerged(&mut self) -> bool;
    /// `func_800A55E0`, `func_800A5608`, `func_800A5630`, `func_800A56A4`,
    /// `func_800A58A8` (the world's lifecycle, the node leaves).
    fn create_node_database(&mut self);
    fn create_node_database_from(&mut self, slot_count: i32);
    /// `func_800A5654` (the manager's defrag pass).
    fn forget_current_node(&mut self);
    fn free_node_database(&mut self);
    fn reset_node_database(&mut self);
    fn set_node_kind(&mut self, node: i32, kind: i32);
    /// `func_800A5800`, `func_800A5854` (5c-6's `select_node`, `node_kind`).
    fn select_node(&mut self, node: i32) -> NodeDataRef;
    fn node_kind(&mut self, node: i32) -> u8;
    /// `func_8010FD88` (`controller::update_camera_now`; 5c-6's `apply_camera`),
    /// `func_8010FFB0` (`camera_pose`), `func_8010FE14` (`set_camera_pose`),
    /// `func_80110024` (`has_pod`, P2-44: the pod is `Camera::pod`),
    /// `func_8010FDA8`, `func_8010FDEC` (the
    /// queues), `func_8010F9C0` (`controller::set_mode`).
    fn apply_camera(&mut self, camera: CameraRef);
    fn camera_pose(&mut self, camera: CameraRef) -> (Vec3, Vec3);
    fn set_camera_pose(&mut self, camera: CameraRef, position: &Vec3, rotation: &Vec3);
    fn has_pod(&mut self, camera: CameraRef) -> bool;
    /// `func_800A4C88` (`player_camera`). The camera of a player's view slot; `None` when the slot
    /// has none \[D: the original has no return statement\]. New in 4c's step K0-E (D-4b-5):
    /// `set_active` asks it; the owner is 4b's `player_camera`.
    fn player_camera(&mut self, player: PlayerSlot) -> Option<CameraRef>;
    /// `_plcamera_entrypoint_12`. Queues a placement of a player's camera: position and rotation
    /// (4d's `queue_camera_placement`, L1's form P2-105). New in 4c's step K0-E (D-4b-5):
    /// `restore_camera` calls it; the owner is 4b's `pl/camera` facade.
    fn queue_camera_placement(&mut self, player: PlayerSlot, position: &Vec3, rotation: &Vec3);
    fn queue_camera_place(&mut self, camera: CameraRef, position: &Vec3, rotation: &Vec3);
    fn queue_camera_turn(&mut self, camera: CameraRef, yaw: f32);
    fn set_camera_mode(&mut self, camera: CameraRef, mode: ControllerMode);
    /// `func_800A4074` / `func_800A4030` / `func_800A4168`, `func_800A4B08`,
    /// `func_800A4CA8` and the other player-block functions (4c INTERFACE
    /// row 1204: methods with the slot and the blocks; `player_control`).
    fn reset_player_camera(
        &mut self,
        player: PlayerSlot,
        tracker: &mut RegionTracker,
        control: &mut PlayerCameraControl,
    );
    fn update_player_camera(
        &mut self,
        player: PlayerSlot,
        tracker: &mut RegionTracker,
        control: &mut PlayerCameraControl,
    );
    fn dynamic_camera_of(&mut self, player: PlayerSlot) -> Option<CameraRef>;
    /// `func_800A5AB0`, `func_800E1788`, `func_800E1748` (the world's lifecycle).
    fn select_map_camera_settings(&mut self);
    fn init_shakes(&mut self);
    fn stop_all_shakes(&mut self);
    /// `func_800E15CC`, `func_800E1610`, `func_800E1664`, `func_800E1720`,
    /// `func_800E148C`, `func_800E13F0`, `func_800E1410`, `func_800E144C`,
    /// `func_800E1378` (5-0 INTERFACE: the shake's starters; wave 5's demands).
    fn start_shake(&mut self, axis: ShakeAxis, amplitude: f32, decay: f32) -> ShakeRef;
    fn start_shake_at(
        &mut self,
        axis: ShakeAxis,
        amplitude: f32,
        decay: f32,
        position: &Vec3,
    ) -> ShakeRef;
    fn stop_shake(&mut self, shake: ShakeRef);
    fn set_shake_range(&mut self, shake: ShakeRef, near: f32, far: f32);
    fn set_shake_amplitude(&mut self, shake: ShakeRef, amplitude: f32);
    /// `func_800E144C` (`Shakes::set_decay`; 4d T3's demand, P2-36).
    fn set_shake_decay(&mut self, shake: ShakeRef, decay: f32);
    /// `player_control::set_zoom_scales` with the player's control block
    /// (4d T3's demand, P2-36).
    fn set_zoom_scales(&mut self, player: PlayerSlot, flat: f32, height: f32);
    /// `func_800A4C68` (`player_control::player_pane`), `func_800A5090`
    /// (`PlayerCameraControl::look_view`), `func_8010FFD8` of
    /// `func_800A4C88`'s camera (`Camera::is_submerged`) (4c-5's demands,
    /// P4-06: Q-4c5-7).
    fn player_pane(&mut self, player: PlayerSlot) -> i32;
    fn player_first_person_view(&mut self, player: PlayerSlot) -> Option<ViewHandle>;
    fn player_camera_submerged(&mut self, player: PlayerSlot) -> bool;
    /// `D_801247A0`'s hooks (unit `dynamic`, T2): runs the hook of the row,
    /// nothing for a row without it. `bt_game` implements it as the `match`
    /// over the 27 rows (the leaves' functions and `dynamic::look_at_focus`);
    /// a leaf's hook has the signature `fn(&mut W, CameraRef)`. A mode outside
    /// the rows panics (row V6).
    fn run_camera_mode(&mut self, camera: CameraRef, mode: DynamicMode, hook: ModeHook);
    /// `_ncba1p_entrypoint_1`, `_3`, `_5`, `_6`, `_7`, `_10`, `_13`: L1's
    /// `set_up`, `apply`, `set_state`, `set_head_position`,
    /// `set_head_angles`, `state`, `pose` (P2-105: L1's forms; the root's
    /// call of `_10` passes its dynamic camera, Q-4b3-12, P3-08).
    fn set_up_first_person(&mut self, camera: CameraRef);
    fn apply_first_person(&mut self, camera: CameraRef, position: &mut Vec3, rotation: &mut Vec3);
    fn set_first_person_state(&mut self, camera: CameraRef, state: FirstPersonState);
    fn set_first_person_position(&mut self, camera: CameraRef, position: &Vec3);
    fn set_first_person_angles(&mut self, camera: CameraRef, angles: &Vec3);
    fn first_person_state(&mut self, camera: CameraRef) -> FirstPersonState;
    fn first_person_pose(&mut self, camera: CameraRef) -> (Vec3, Vec3);
    /// `_ncfixposrot_entrypoint_6`, `_9` (L1's `apply_fixed_view`,
    /// `release_fixed_camera`; P4-06: Q-4dL1-39). Entry points 0, 1 and 2
    /// are `FixedView::new`, the drop of `Camera::fixed` and
    /// `FixedView::look_at`, which the root calls on its field.
    fn apply_fixed_view(&mut self, camera: CameraRef);
    fn release_fixed_camera(&mut self, camera: CameraRef);
    /// `_ncfixposrot_entrypoint_2` (L1's `FixedView::look_at`): the camera's
    /// fixed view looks at `target`; the camera has one (the facade tests
    /// `Camera::fixed`). Added by wave 4b's step `rest_camera_views_a` (D-4b-5:
    /// the fixed view on main is a provisional empty record, so the root
    /// reaches this entry point through the world like the two above;
    /// owner: 4d's L1).
    fn fixed_view_look_at(&mut self, camera: CameraRef, target: &Vec3);
    /// `_ncbaspline_entrypoint_1`, `_5`, `_6`, `_8`: L1's `reset`,
    /// `leave_path` (no prop: the C's further words are unread), `enter_path`,
    /// `finished` (P2-105).
    fn set_up_spline(&mut self, camera: CameraRef);
    fn leave_spline_path(&mut self, camera: CameraRef);
    fn enter_spline_path(&mut self, camera: CameraRef, node: NodePropRef);
    fn spline_finished(&mut self, camera: CameraRef) -> bool;
    /// `_ncbastring_entrypoint_4`, `_ncbatarget_entrypoint_4`, `_5`,
    /// `_ncbawaypoint_entrypoint_1`, `_ncbadolly_entrypoint_4`,
    /// `_ncbafixpos_entrypoint_4`, `_ncbaspiral_entrypoint_5` (P2-45: the
    /// root reaches them through these methods; `bt_game` forwards to L1's
    /// functions of the names N1, N2, N4: `string::update_distance`,
    /// `target::set_point` and `set_blend`, `waypoint::clear`, the starts).
    fn update_string_distance(&mut self, camera: CameraRef);
    fn set_target_mode_words(&mut self, camera: CameraRef, point: &Vec3, blend: f32);
    fn update_waypoint(&mut self, camera: CameraRef);
    fn start_dolly(&mut self, camera: CameraRef, volume: i32);
    fn start_fixed_position(&mut self, camera: CameraRef, volume: i32);
    fn start_spiral(&mut self, camera: CameraRef, volume: i32);
    /// `_cadbmgrDll_entrypoint_0`, `_1`, `_2` (L1's `create_database`,
    /// `free_database`, `insert_node`), and the `_cadbfunc` reads of
    /// `player_control::apply_camera_volume` as L1's typed getters (entry
    /// points 0, 2, 22, 24, 26, 29, 32, 34; `None` when the current node's
    /// kind has no such field) \[P4-06: Q-4dL1-36\].
    fn create_database(&mut self, slot_count: i32);
    fn free_database(&mut self);
    fn insert_node(&mut self, kind: i32, slot: i32) -> bool;
    fn node_position(&mut self) -> Option<Vec3>;
    fn node_rotation(&mut self) -> Option<Vec3>;
    fn node_pitch_range(&mut self) -> Option<i32>;
    fn node_number(&mut self) -> Option<i32>;
    fn node_zoom_level(&mut self) -> Option<i32>;
    fn node_has_flags(&mut self, mask: NodeFlags) -> Option<bool>;
    fn node_roll_factor(&mut self) -> Option<f32>;
    fn node_sway_amount(&mut self) -> Option<i32>;
    /// `_plcamera_entrypoint_0`, `_2` to `_7` (the main camera's facades;
    /// L1's forms, P2-105: `_0` takes the player and re-seats the camera,
    /// `_2`'s mode a `DynamicMode`, `_3`'s value a `u8`; `_6`, `_7` take
    /// the volumes of L9's deflections, P2-47). `_7` takes L1's name
    /// `deflect_player_camera_from_sphere` (`player_camera.md` §8 N4; was
    /// `deflect_player_camera_briefly`; part C's request, 2026-11-18). `_0`
    /// keeps `reset_player_camera_from_view`: L1's name `reset_player_camera`
    /// is this trait's F11 (`func_800A4074`, `player_control.md`), and L1
    /// reads "behind" as `_8`; one name is open (`APPLY_A.md` §3).
    fn reset_player_camera_from_view(&mut self, player: PlayerSlot);
    fn set_player_dynamic_mode(&mut self, player: PlayerSlot, mode: DynamicMode);
    fn set_player_dynamic_active(&mut self, player: PlayerSlot, active: u8);
    fn set_player_dynamic_position(&mut self, player: PlayerSlot, position: &Vec3);
    fn set_player_dynamic_rotation(&mut self, player: PlayerSlot, rotation: &Vec3);
    fn deflect_player_camera(
        &mut self,
        player: PlayerSlot,
        centre: &Vec3,
        top: f32,
        bottom: f32,
        radius: f32,
    );
    fn deflect_player_camera_from_sphere(
        &mut self,
        player: PlayerSlot,
        centre: &Vec3,
        height: f32,
        radius: f32,
    );
    /// `_ncpod_entrypoint_0`, `_1`, `_14` (P2-44: the pod is
    /// `Camera::pod`; `_2`, the pod's state, is dropped, D-20).
    fn create_pod(&mut self, player: PlayerSlot) -> Box<Pod>;
    fn free_pod(&mut self, camera: CameraRef);
    fn update_pod(&mut self, camera: CameraRef);
    /// `_ncstart_entrypoint_0`: writes `Cameras::start_position` and
    /// `start_rotation` when the entrance has a start \[O6 exception D7\].
    fn find_camera_start(&mut self, entrance: i32) -> bool;
    /// `_cadbio_entrypoint_0` (4d F3, kept for the import).
    fn load_camera_nodes(&mut self, file: &mut Reader);

    // -- Wave 4d's step 4d-0 (INTERFACE 5.2.1): the methods 4d adds, each required; the owner's plan names the rest (R-up).
    /// `_ncbadie_entrypoint_3`. Stores the height the death camera derives its pitch from.
    fn set_death_camera_height(
        &mut self,
        camera: Option<crate::subsystems::camera::CameraRef>,
        height: f32,
    );
    /// `_ncbadive_entrypoint_4`. Stores the dive camera's direction, normalised (L1's `dive::set_direction`; P2-105).
    fn set_dive_camera_direction(
        &mut self,
        camera: Option<crate::subsystems::camera::CameraRef>,
        direction: &bt_core::math::vec3::Vec3,
    );
    /// `_ncbafly_entrypoint_4`. Empty in this build; the callers pass three floats (L1's `fly::hook_4`; P2-105) \[D\].
    fn fly_camera_hook_4(
        &mut self,
        camera: Option<crate::subsystems::camera::CameraRef>,
        first: f32,
        second: f32,
        third: f32,
    );
    /// `_ncbafly_entrypoint_5`. Empty in this build; the callers pass a flag (L1's `fly::hook_5`; P2-105).
    fn fly_camera_hook_5(
        &mut self,
        camera: Option<crate::subsystems::camera::CameraRef>,
        flag: i32,
    );
    /// `_ncba1p_entrypoint_2`. Puts the first-person camera into state 2 and evaluates it once.
    fn begin_first_person_view(&mut self, camera: Option<crate::subsystems::camera::CameraRef>);
    /// `_ncba1p_entrypoint_4`. Stores the first-person camera's smoothing (the low byte; the callers pass 0 and 1) (L1's `set_smooth`, N1; P2-105).
    fn set_first_person_smooth(
        &mut self,
        camera: Option<crate::subsystems::camera::CameraRef>,
        smooth: u8,
    );
    /// `_ncba1p_entrypoint_8`. The head's three angles (L1's `head_angles`, N2; P2-105).
    fn first_person_angles(
        &mut self,
        camera: Option<crate::subsystems::camera::CameraRef>,
    ) -> bt_core::math::vec3::Vec3;
    /// `_ncba1p_entrypoint_11`. The first-person camera's timer (L1's `timer`, N1; P2-105).
    fn first_person_timer(&mut self, camera: Option<crate::subsystems::camera::CameraRef>) -> f32;
    /// `_ncba1p_entrypoint_12`. Stores the timer (L1's `set_timer`, N1; P2-105).
    fn set_first_person_timer(
        &mut self,
        camera: Option<crate::subsystems::camera::CameraRef>,
        timer: f32,
    );
    /// `_plcamera_entrypoint_11`. Turns a player's camera towards a point, with a probe of the map between them.
    fn look_from_player_at(
        &mut self,
        player: crate::actors::player::PlayerSlot,
        position: &bt_core::math::vec3::Vec3,
    );
    /// `_plcamera_entrypoint_13`. Queues a turn of a player's camera to a yaw (the caller passes a float; L1's form; P2-105).
    fn queue_player_camera_turn(&mut self, player: crate::actors::player::PlayerSlot, yaw: f32);
    /// `_plcamera_entrypoint_14`. The pose of a player's camera: position and rotation (no words are set; L1's form; P2-105) \[O6: returned\].
    fn player_camera_pose(
        &mut self,
        player: crate::actors::player::PlayerSlot,
    ) -> (bt_core::math::vec3::Vec3, bt_core::math::vec3::Vec3);
    /// `_capod_entrypoint_13`. Enters the pod with a node camera for the main player; `false` without a main player or when the pod is taken (L1's name and form, P3-17).
    fn main_enter_pod_with_node_camera(
        &mut self,
        track: Option<crate::actors::framework::markers::MarkerId>,
        target: Option<crate::actors::framework::markers::MarkerId>,
        node: i32,
        flags: crate::subsystems::camera::pod::PodFlags,
    ) -> bool;
    /// `_capod_entrypoint_21`. Starts a fixed camera for the main player (P: a node, a target, a word and the pod's flags, as `_13` had before P3-17).
    fn start_fixed_camera(&mut self, place: i32, target: i32, argument: i32, flags: u32) -> bool;
    /// `_capod_entrypoint_14`. Releases the pod and gives the camera back to the player; `keep_view` keeps the view (L1's name, N7; P3-17) \[D\].
    fn main_release_pod(&mut self, keep_view: bool) -> i32;
    /// `_capod_entrypoint_17`. Whether the running node camera has passed a mark (L1's name, N7; P2-104) \[D\].
    fn main_node_camera_passed(&mut self, mark: f32) -> bool;
    /// `_capod_entrypoint_2`. Puts the main player's camera into the pod mode; `false` if it is in it already (P: `target`, `kind`).
    fn enter_pod(&mut self, target: i32, kind: i32, flags: u32) -> bool;
    /// `_capod_entrypoint_3`. Leaves the pod mode; `keep` skips the return move \[D\].
    fn leave_pod(&mut self, keep: bool) -> i32;
    /// `_capod_entrypoint_4`. The pod's owner; -1 without a pod (L1's name, N7; P2-104).
    fn main_pod_owner(&mut self) -> i32;
    /// `_capod_entrypoint_5`. Stores the pod's flags.
    fn set_pod_flags(&mut self, flags: u32);
    /// `_capod_entrypoint_8`. Replaces the pod's sub-camera by one of a kind (dialog, node, fixed) (L1's name, N7; P2-104).
    fn main_set_pod_camera_kind(&mut self, kind: crate::subsystems::camera::pod::PodCameraKind);
    /// `_capod_entrypoint_0`. Sends a message to the pod's target actor; -1 without one (the reply is L1's `PodReply`; a conversation passes its marker as the marker variant: P2-108).
    fn message_pod_target(
        &mut self,
        message: crate::actors::framework::messages::Message,
        argument: i32,
        reply: crate::subsystems::camera::pod::PodReply,
    ) -> i32;
    /// `_capod_entrypoint_7`. Stores the dialog camera's shot and its mode (L1's name, N7; P2-104).
    fn main_set_dialog_shot(&mut self, shot: i32, variant: i32);
    /// `_capod_entrypoint_9`. Stores a dialog participant's box (L1's name, N7; P2-104).
    fn main_set_dialog_participant_box(&mut self, participant: i32, bounds: &[f32; 4]);
    /// `_capod_entrypoint_10`. Stores a dialog participant's position (L1's name, N7; P2-104).
    fn main_set_dialog_participant_position(
        &mut self,
        participant: i32,
        position: &bt_core::math::vec3::Vec3,
    );
    /// `_capod_entrypoint_11`. Stores a dialog participant's rotation (L1's name, N7; P2-104).
    fn main_set_dialog_participant_rotation(
        &mut self,
        participant: i32,
        rotation: &bt_core::math::vec3::Vec3,
    );
    /// `_ncpoddialog_entrypoint_11`. Whether a dialog shot and mode match a query (0: shot 0 or 7; 1: mode 1 and shot 0 or 1).
    fn dialog_shot_matches(&mut self, shot: i32, mode: i32, query: i32) -> bool;
    /// `_ncpoddialog_entrypoint_10`. `dialog_shot_matches` for a packed word (shot low, mode high) and query 1 \[D: declared without a result\].
    fn dialog_shot_is_close_up(&mut self, packed: u32) -> bool;
}

/// Up-calls into `bt_render::camera`'s views (4b's F30, R-lower form 2,
/// Q-4b-3): the view the frame draws or updates now, and the views of the
/// view slots by handle. The first three methods are 4a's (stage F committed
/// `camera_position` in `CameraWorld`), the next ten are `g1/scene_map.md`'s
/// and `g1/scene_draw.md`'s additions, the rest `g3/views.md`'s.
#[allow(clippy::too_many_arguments)]
pub trait ViewWorld {
    /// The camera's position in whole units on the grid (`func_800E3A30`).
    /// `g3/damage_targets.md` C26.
    fn camera_grid_position(&mut self) -> ShortVec3;
    /// The camera's yaw (`func_800E3A80`). `g3/talk_control.md` C20, C23.
    fn camera_yaw(&mut self) -> f32;
    /// Where the camera is. The original's `func_800E3980`.
    fn camera_position(&mut self) -> Vec3;
    /// NEW `func_800E3958`.
    fn camera_forward(&mut self) -> Vec3;
    /// NEW `func_800E3CB8`: near and far.
    fn clip_range(&mut self) -> (f32, f32);
    /// NEW `func_800E3C8C`.
    fn set_clip_range(&mut self, near: f32, far: f32);
    /// NEW `func_800E42C0`.
    fn view_scale(&mut self) -> f32;
    /// NEW `func_800E3D0C`.
    fn box_is_visible(&mut self, low: &Vec3, high: &Vec3) -> bool;
    /// NEW `func_800E44FC`.
    fn load_perspective(&mut self, list: &mut DisplayList);
    /// NEW `func_800E3BFC`, `func_800E3C58`, `func_800E3900`, `func_800E3CE8`.
    fn set_camera_position(&mut self, x: f32, y: f32, z: f32);
    fn set_camera_rotation(&mut self, pitch: f32, yaw: f32, roll: f32);
    fn advance_camera(&mut self, distance: f32);
    fn rebuild_camera(&mut self);
    /// NEW. `func_800CA334`, `func_800CA364`.
    fn create_view(&mut self) -> ViewHandle;
    fn free_view(&mut self, view: ViewHandle);
    /// NEW. `func_800CA3A4` (`View::advance`).
    fn advance_view(&mut self, view: ViewHandle, amount: f32);
    /// NEW. `func_800CA5B8`, `func_800CA668`, `func_800CA628`.
    fn set_view_position(&mut self, view: ViewHandle, position: &Vec3);
    fn set_view_rotation(&mut self, view: ViewHandle, rotation: &Vec3);
    fn set_view_pose(&mut self, view: ViewHandle, position: &Vec3, rotation: &Vec3);
    /// NEW. `func_800CA6C0`.
    fn set_view_clip_range(&mut self, view: ViewHandle, near: f32, far: f32);
    /// NEW. `func_800CA7E4`, `func_800CA8B4`, `func_800CA8F4`, `func_800CA740`.
    fn view_position(&mut self, view: ViewHandle) -> Vec3;
    fn view_pose(&mut self, view: ViewHandle) -> (Vec3, Vec3);
    fn view_position_and_forward(&mut self, view: ViewHandle) -> (Vec3, Vec3);
    fn view_forward(&mut self, view: ViewHandle) -> Vec3;
    /// NEW, step `rest_camera_player_control_b` (D-4b-5). `func_800CA9D8`
    /// (owner: `bt_render::camera::view::View::rotation`): the view's rotation
    /// (pitch, yaw, roll in degrees), which the original copies into the caller's
    /// vector.
    fn view_rotation(&mut self, view: ViewHandle) -> Vec3;
    /// NEW. `func_800CB0E8`: the ray along one of the view's edges.
    fn view_edge_ray(&mut self, view: ViewHandle, edge: i32) -> Vec3;
    /// NEW. `func_800CACEC`.
    fn view_sphere_visible(&mut self, view: ViewHandle, centre: &Vec3, radius: f32) -> bool;
    /// NEW. `func_800CAF34`.
    fn rebuild_view(&mut self, view: ViewHandle);
    /// NEW. `func_800CA314`: copies one view into another.
    fn copy_view(&mut self, to: ViewHandle, from: ViewHandle);
    /// NEW. `func_800C5190` (`ViewLenses::zoom`).
    fn pane_zoom(&mut self, pane: i32) -> f32;
    /// NEW. `func_800C4B90` (`ViewLenses::add_shake`).
    fn add_lens_shake(&mut self, pane: i32, first: f32, second: f32);
    /// NEW, step K0-D-b. `func_800CA7A4` (`View::camera_to_world`): the
    /// rotation from a view's camera space to the world, of its last rebuild.
    /// `g3/collision.md` F15 (`update_probes` sets the matrix stack to it).
    fn view_camera_to_world(&mut self, view: ViewHandle) -> bt_core::math::matrix::Mat4;
    /// NEW, wave-5 pre-step PS-2 (D-W5-19). `func_800E3A58` (owner:
    /// `bt_render::camera::view::View::rotation`): the rotation (pitch, yaw,
    /// roll in degrees) of the view the frame draws or updates now.
    fn current_view_rotation(&mut self) -> Vec3;
    /// NEW, wave-5 pre-step PS-2 (D-W5-19). `func_800E3E8C`
    /// (`bt_render::camera::current::sphere_is_visible`): whether a sphere may
    /// be visible in the view the frame draws or updates now.
    fn current_view_sees_sphere(&mut self, centre: &Vec3, radius: f32) -> bool;
}
