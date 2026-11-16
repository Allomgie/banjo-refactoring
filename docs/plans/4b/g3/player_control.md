# Plan 4b-3 / `player_control`: the player's camera control, the region tracker, the camera tables

Group planner 4b-3, 2026-11-17. Decomp `dd255b2`. The group's shared part
is §0 of [`views.md`](views.md).

## 1. Summary

The camera's part of the player (`1E7D460`): the control block at
Player+0x38 (the control mode, the zoom and its preset, the forced and
state cameras, the look view) and its frame, which picks the dynamic
camera's mode from the player's state, the camera volume, the spline, the
transformation and first person; the zoom and C-button inputs; the
lookups of a player's view, pane and camera. The region tracker
(`1E6A480`, the interface plan's `RegionTracker`, Player+0x2C): the
camera-volume region set near the player or the camera. The zoom presets
(`1E7F220`) and the per-map camera settings (`1E7F3A0`): ROM tables and
their selection by level and map. 58 functions, 824 lines of C.

**Tally.** 58 C functions: 56 planned into 56 declarations (0 of them merged into another function, PORTING_GUIDE §6.7), 0 split, 0 deferred, 2 dropped (`func_80090B90`, `func_800A3B70`).

## 2. Contract

| C id | Rust (id) | Original callers | Reads / writes | Calls | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|---|
| `func_800A3B70` (1E7D460, 4 lines) | dropped (the block's size; a typed field) | actors::player::lifecycle 1 | — | — | — | — | — | — | — | — |
| `func_800A3B78` (1E7D460, 9 lines) | `set_dynamic_mode` (F5) | in: `set_control_mode`, `apply_camera_volume`, `update_player_camera`, `force_camera` … | — | `dynamic_camera_of`, `switch_mode` | — | — | — | — | — | — |
| `func_800A3BA8` (1E7D460, 45 lines) | `apply_zoom` (F6) | in: `set_zoom`, `set_preset`, `set_zoom_scales` | — | `dynamic_camera_of`, `set_distances`, `reset_current` | — | — | — | — | — | — |
| `func_800A3D78` (1E7D460, 12 lines) | `set_zoom` (F7) | in: `set_preset`, `set_control_mode`, `zoom_input`, `apply_camera_volume` … | — | `apply_zoom` | — | — | — | — | D: K&R; a fourth argument from `set_zoom_from_distance` unread | — |
| `func_800A3DAC` (1E7D460, 4 lines) | `zoom` (F25) | in: `set_preset`, `set_control_mode`, `apply_camera_volume` | — | — | — | — | — | — | — | — |
| `func_800A3DB8` (1E7D460, 28 lines) | `set_preset` (F8) | in: `reset_player_camera`, `apply_camera_volume` | — | `zoom_preset_values`, `zoom`, `set_zoom`, `apply_zoom` | — | — | — | — | — | — |
| `func_800A3EC8` (1E7D460, 17 lines) | `set_slope_suppressed` (F9) | in: `reset_player_camera`, `apply_camera_volume` | — | `dynamic_camera_of`, `set_slope_suppressed` | — | — | — | — | — | — |
| `func_800A3F14` (1E7D460, 46 lines) | `set_control_mode` (F10) | in: `reset_player_camera`, `apply_camera_volume`, `transformation_mode`, `update_follow_mode` … | — | `set_always_follow`, `set_zoom`, `set_dynamic_mode`, `zoom` | — | — | — | modes from 4c literals | D: no return value | — |
| `func_800A4030` (1E7D460, 9 lines) | `reset_player_camera_keep_view` (F11) | actors::player::lifecycle 1 | — | `reset_player_camera` | — | — | — | — | — | — |
| `func_800A4074` (1E7D460, 27 lines) | `reset_player_camera` (F11) | in: `reset_player_camera_keep_view`, `restart_player_camera` | — | `select_zoom_presets`, `reset_region_tracker`, `set_control_mode`, `set_preset`, `set_slope_suppressed`, `_batimer_set` | the calls out (C3) | — | — | — | — | — |
| `func_800A4160` (1E7D460, 3 lines) | `player_camera_hook` (F12) | actors::player::lifecycle 1 | — | — | — | — | — | — | — | empty |
| `func_800A4168` (1E7D460, 5 lines) | `restart_player_camera` (F11) | actors::player::lifecycle 1 | — | `reset_player_camera` | — | — | — | — | — | — |
| `func_800A4190` (1E7D460, 35 lines) | `zoom_input` (F13) | in: `apply_camera_volume`, `transformation_mode`, `update_forced_mode`, `update_state_mode` … | — | `camera_is_dynamic`, `func_800F65D0`, `func_8009CC68`, `func_800F3ED0`, `_batimer_get`, `bainput_should_exit_first_person`, `func_8009DB04`, `set_zoom`, `_batimer_set` | the calls out (C3) | — | — | — | — | — |
| `func_800A4338` (1E7D460, 130 lines) | `apply_camera_volume` (F14) | in: `update_forced_mode`, `update_follow_mode`, `update_player_camera` | the control block; the node database (current node) | `region_set`, `found_last_frame`, `kind_of`, `has_kind`, `zoom_of`, `set_preset`, `pitch_range_of`, `set_slope_suppressed`, `slope`, `set_zoom`, `report_distance`, `dynamic_camera_of`, `turn_back`, `set_avoidance_disabled`, `avoidance`, `set_sway_amount`, `sway_amount`, `set_roll_factor`, `roll`, `bs_getCurrentState`, `select`, `_cadbfunc_entrypoint_26`, `_cadbfunc_entrypoint_29`, `zoom`, `_cadbfunc_entrypoint_22`, `_cadbfunc_entrypoint_24`, `_cadbfunc_entrypoint_34`, `_cadbfunc_entrypoint_32`, `func_8009CA70`, `set_dynamic_mode`, `_ncbadolly_entrypoint_4`, `set_control_mode`, `_ncbafixpos_entrypoint_4`, `_cadbfunc_entrypoint_0`, `_cadbfunc_entrypoint_2`, `func_800CA628`, `player_view`, `reset_from_camera`, `_ncbaspiral_entrypoint_5`, `zoom_input` | the node leaf's reads and the modes' starts | — | — | — | — | — |
| `func_800A4878` (1E7D460, 18 lines) | `c_button_input` (F15) | in: `transformation_mode`, `update_forced_mode`, `update_state_mode`, `update_follow_mode` | — | `dynamic_camera_of`, `c_button_turn_if_allowed`, `camera_is_dynamic`, `func_8009CC68`, `func_800F65D0`, `bainput_func_80097B4C`, `bainput_should_rotate_camera_left`, `bainput_should_rotate_camera_right` | the calls out (C3) | — | — | — | — | — |
| `func_800A4978` (1E7D460, 26 lines) | `transformation_mode` (F16) | in: `update_follow_mode` | — | `func_800F40EC`, `func_800A3274`, `set_control_mode`, `c_button_input`, `zoom_input` | the calls out (C3) | — | — | — | — | — |
| `func_800A4A14` (1E7D460, 8 lines) | `update_forced_mode` (F17) | in: `update_player_camera` | — | `apply_camera_volume`, `zoom_input`, `c_button_input` | — | — | — | — | — | — |
| `func_800A4A4C` (1E7D460, 5 lines) | `update_state_mode` (F17) | in: `update_player_camera` | — | `zoom_input`, `c_button_input` | — | — | — | — | D: K&R, the player passes through | — |
| `func_800A4A74` (1E7D460, 15 lines) | `update_follow_mode` (F17) | in: `update_player_camera` | — | `apply_camera_volume`, `transformation_mode`, `zoom_input`, `c_button_input`, `set_control_mode` | — | — | — | — | — | — |
| `func_800A4AD0` (1E7D460, 10 lines) | `update_spline_mode` (F17) | in: `update_player_camera` | — | `dynamic_camera_of`, `_ncbaspline_entrypoint_8`, `set_control_mode` | the calls out (C3) | — | — | — | — | — |
| `func_800A4B08` (1E7D460, 44 lines) | `update_player_camera` (F18) | actors::player::lifecycle 2 | — | `_batimer_decrement`, `func_800F65D0`, `update_region_tracker`, `set_always_follow`, `apply_camera_volume`, `set_control_mode`, `set_dynamic_mode`, `update_forced_mode`, `update_state_mode`, `update_spline_mode`, `update_follow_mode` | the calls out (C3) | — | — | — | — | — |
| `func_800A4C48` (1E7D460, 5 lines) | `player_view` (F19) | actors::player::state_machine 2; actors::transformations::detonator::states 2; actors::player::input 1; actors::player::movement::flight 1; +3 modules; in: `apply_camera_volume`, `player_view_position`, `player_view_vector` | — | `view` | — | — | — | — | — | — |
| `func_800A4C68` (1E7D460, 4 lines) | `player_pane` (F19) | actors::player::states::die 4; actors::player::states::jiggy_dance 4; actors::player::appearance 3; subsystems::minigame::multiplayer_fps 3; +9 modules | — | `pane` | — | — | — | — | D: no return statement, `$v0` returned | — |
| `func_800A4C88` (1E7D460, 5 lines) | `player_camera` (F19) | actors::player::states::first_person::camera 3; actors::player::api 1; actors::player::appearance 1; actors::player::lifecycle 1; +1 modules; in: `dynamic_camera_of`, `camera_is_dynamic` | — | `camera` | — | — | — | — | D: no return statement, `$v0` returned | — |
| `func_800A4CA8` (1E7D460, 14 lines) | `dynamic_camera_of` (F19) | actors::player::abilities::first_person 9; actors::player::states::first_person::camera 5; actors::player::states::rest 5; actors::player::movement::flight 3; +16 modules; in: `update_region_tracker`, `set_dynamic_mode`, `apply_zoom`, `set_slope_suppressed` … | — | `player_camera`, `dynamic` | — | — | — | — | — | — |
| `func_800A4CE8` (1E7D460, 4 lines) | `player_view_position` (F20) | actors::player::abilities::eggs::fire 1; actors::player::states::first_person::combat 1 | — | `func_800CA7E4`, `player_view` | the calls out (C3) | — | — | — | O6: returned | — |
| `func_800A4D14` (1E7D460, 7 lines) | `player_view_vector` (F20) | none (no caller in the game) | — | `player_view`, `func_800CA9D8` | the calls out (C3) | — | — | — | O6: returned | — |
| `func_800A4D40` (1E7D460, 7 lines) | `camera_is_dynamic` (F21) | actors::player::input 1; actors::player::states::first_person::camera 1; in: `zoom_input`, `c_button_input` | — | `player_camera`, `mode` | — | — | — | — | D: declared without parameters, the player passes through | — |
| `func_800A4D6C` (1E7D460, 6 lines) | `set_zoom_scales` (F22) | actors::transformations::clockwork_kazooie::states 2; actors::transformations::golden_goliath 2; actors::transformations::snowball 2; actors::transformations::trex::states 2 | — | `apply_zoom` | — | — | — | — | — | — |
| `func_800A4DA4` (1E7D460, 16 lines) | `force_camera` (F23) | actors::player::states::kazooie::fly 3; actors::player::movement::flight 2; actors::player::states::fly 2; actors::player::states::timeout 2; +13 modules | — | `set_control_mode`, `set_dynamic_mode` | — | — | — | — | — | — |
| `func_800A4DFC` (1E7D460, 5 lines) | `set_state_camera` (F23) | actors::player::states::die 2; actors::player::states::jiggy_dance 2; actors::player::states::choke_die 1; actors::player::states::crash_out 1; +5 modules | — | `set_control_mode`, `set_dynamic_mode` | — | — | — | — | — | — |
| `func_800A4E30` (1E7D460, 7 lines) | `clear_forced_camera` (F23) | actors::player::states::fly 3; actors::player::states::kazooie::fly 3; actors::player::states::die 2; actors::player::states::jiggy_dance 2; +18 modules | — | `set_control_mode` | — | — | — | — | — | — |
| `func_800A4E74` (1E7D460, 4 lines) | `enter_spline_mode` (F23) | actors::player::api 1 | — | `set_control_mode` | — | — | — | — | — | — |
| `func_800A4E94` (1E7D460, 8 lines) | `enter_first_person` (F23) | actors::player::states::drone::look 1; in: `open_look_view` | — | `set_control_mode`, `dynamic_camera_of`, `enter_first_person` | — | — | — | — | — | — |
| `func_800A4EC8` (1E7D460, 8 lines) | `leave_first_person` (F23) | actors::player::abilities::first_person 1; actors::player::states::drone::look 1; in: `close_look_view` | — | `set_control_mode`, `dynamic_camera_of`, `leave_first_person` | — | — | — | — | — | — |
| `func_800A4EFC` (1E7D460, 29 lines) | `set_zoom_from_distance` (F24) | in: `report_distance` | — | `set_zoom`, `found_last_frame` | — | — | — | — | — | — |
| `func_800A5004` (1E7D460, 8 lines) | `open_look_view` (F25) | actors::player::states::first_person::camera 1 | — | `func_800CA334`, `enter_first_person` | the calls out (C3) | — | — | — | — | — |
| `func_800A5044` (1E7D460, 9 lines) | `close_look_view` (F25) | actors::player::states::first_person::camera 1 | — | `leave_first_person`, `func_800CA364` | the calls out (C3) | — | — | — | — | — |
| `func_800A5090` (1E7D460, 4 lines) | `look_view` (F25) | actors::player::states::first_person::camera 3; actors::player::appearance 1 | — | — | — | — | — | — | — | — |
| `func_800A509C` (1E7D460, 5 lines) | `block_input` (F25) | in: `notify_player_record` | — | — | — | — | — | — | — | — |
| `func_80090B90` (1E6A480, 4 lines) | dropped (the block's size; a typed field) | actors::player::lifecycle 1 | — | — | — | — | — | — | — | — |
| `func_80090B98` (1E6A480, 8 lines) | `reset_region_tracker` (F1) | in: `reset_player_camera` | — | `func_8009C128` | the calls out (C3) | — | — | — | — | — |
| `func_80090C00` (1E6A480, 4 lines) | `set_region_set_enabled` (F2) | none (no caller in the game) | — | `func_800CBB70` | the calls out (C3) | — | — | — | the player unread | — |
| `func_80090C28` (1E6A480, 4 lines) | `set_always_follow` (F4) | in: `set_control_mode`, `update_player_camera` | — | — | — | — | — | — | — | — |
| `func_80090C34` (1E6A480, 54 lines) | `update_region_tracker` (F3) | in: `update_player_camera` | — | `func_8008E37C`, `player_isStable`, `func_800F3ED0`, `bs_getCurrentState`, `func_8009C128`, `func_800CCDF4`, `position`, `dynamic_camera_of`, `func_800CBBC0` | the calls out (C3) | — | — | — | the decomp's second copy (`NONMATCHING` stub) is the same function | — |
| `func_80090E24` (1E6A480, 4 lines) | `region_set` (F4) | none (no caller in the game) | — | — | — | — | — | — | — | — |
| `func_80090E30` (1E6A480, 4 lines) | `found_last_frame` (F4) | none (no caller in the game) | — | — | — | — | — | — | — | — |
| `func_800A5930` (1E7F220, 11 lines) | `find_zoom_preset` (F26) | in: `zoom_preset_values` | globals D_801270F0 | `func_800EA05C` | the calls out (C3) | — | — | — | O14: the entry's index | — |
| `func_800A59B8` (1E7F220, 16 lines) | `zoom_preset_values` (F27) | in: `set_preset` | — | `find_zoom_preset` | — | — | — | — | O6: nine out-pointers returned | — |
| `func_800A5A4C` (1E7F220, 11 lines) | `select_zoom_presets` (F28) | in: `reset_player_camera` | globals D_80119BC0, D_80119BD8, D_801270F0, D_8012762C | — | — | — | — | — | — | — |
| `func_800A5AB0` (1E7F3A0, 20 lines) | `select_map_camera_settings` (F29) | world::manager::lifecycle 1 | globals D_8011A1B0, D_8011A1BC, D_80127100, D_8012762C | `func_800EA05C` | the calls out (C3) | — | — | — | D: the map getter's argument unread | — |
| `func_800A5B6C` (1E7F3A0, 4 lines) | `sway_amount` (F30) | in: `apply_camera_volume` | globals D_80127100 | — | — | — | — | — | — | — |
| `func_800A5B7C` (1E7F3A0, 4 lines) | `pitch_range_of` (F30) | in: `apply_camera_volume` | globals D_80127100 | — | — | — | — | — | — | — |
| `func_800A5B8C` (1E7F3A0, 5 lines) | `roll` (F30) | in: `apply_camera_volume` | globals D_80127100 | — | — | — | — | — | — | — |
| `func_800A5B9C` (1E7F3A0, 4 lines) | `zoom_of` (F30) | in: `apply_camera_volume` | globals D_80127100 | — | — | — | — | — | — | — |
| `func_800A5BAC` (1E7F3A0, 4 lines) | `turn_back` (F30) | in: `apply_camera_volume` | globals D_80127100 | — | — | — | — | — | — | — |
| `func_800A5BBC` (1E7F3A0, 4 lines) | `slope` (F30) | in: `apply_camera_volume` | globals D_80127100 | — | — | — | — | — | — | — |
| `func_800A5BCC` (1E7F3A0, 4 lines) | `avoidance` (F30) | in: `apply_camera_volume` | globals D_80127100 | — | — | — | — | — | — | — |

## 3. State

The two blocks are 4c's `Player` fields that 4b owns (4b INTERFACE §3.3,
4c INTERFACE row 1204): `PlayerCameraControl` (T2, Player+0x38) and the
interface plan's `RegionTracker` (Player+0x2C, re-exported), with this
unit's three accessors as the extension trait `RegionTrackerExt`. A
function that reads one takes the world, the player's slot and the
block(s); 4c copies the blocks out and back. The two ROM
tables (T3, T4) and the selection (T5) are in `Cameras` (§0.3).

## 4. Types

- T1 `ControlMode(u8)` [O2 newtype: 0 to 9 named; `set_control_mode`'s
  callers in 4c pass literals].
- T2 `PlayerCameraControl` (0x40 bytes, every byte named, O1 per field).
- T3 `ZoomPresetTables`, `ZoomPreset`; T4 `MapCameraTables`,
  `MapCameraSettings`; T5 `CameraTableSelection`.

## 5. Functions

F1 to F30. The functions over the player take `player: PlayerSlot` and
the blocks as `&mut` (the interface plan's lifecycle signatures:
`reset_player_camera(player, tracker, control)`,
`update_player_camera`).

**O6/O7 exceptions of the unit.**
- O6: `player_view_position` (F20) and `zoom_preset_values` (F27, nine
  out-pointers) return values. No exception.
- O7: none; the control block and the tracker are written in the
  original's order around the calls into the camera (`switch_mode`
  through `set_dynamic_mode`, the leaves through `CameraWorld`).
- `player_camera_hook` (F12) is empty [D: the argument is not read].
- `func_800A4C68`, `func_800A4C88` [D: no return statement; the callee's
  result stays in `$v0` and is the value returned].

## 6. The cut

The four TU parts are the player's side of the camera: they read the
player through `PlayerWorld` (the demands on 4c, Q-4b3-14) and write the
camera through `CameraWorld` and `dynamic`. The size functions
`func_80090B90`, `func_800A3B70` are dropped (D-20: the blocks are fields).

## 7. Idioms

- `apply_camera_volume` (F14, 130 lines) gets helpers (C12), one per
  volume kind (parameters, dolly, fixed position, spiral, static view),
  each reading the node data through the node database's leaf.
- `update_region_tracker` (F3, 54 lines) gets helpers (C11): the follow
  decision and the region search.
- The four mode updates of a frame (F17) stay one function each as the
  original (`update_forced_mode`, `update_state_mode`,
  `update_follow_mode`, `update_spline_mode`).
- `MapCameraSettings`' seven getters (F30) read the selected entry.

## 8. Names

`PlayerCameraControl`, `ControlMode::{OFF, FORCED, FOLLOW, STATE, VOLUME,
SPLINE, SWIM, TORPEDO, SUB, FIRST_PERSON}`, `ZoomPreset`,
`MapCameraSettings`, `CameraTableSelection`, `RegionTrackerExt`;
`apply_camera_volume`, `zoom_input`, `c_button_input`,
`transformation_mode`, `force_camera`, `set_state_camera`,
`open_look_view`, `close_look_view`, `dynamic_camera_of` (5c-6's
demand), `player_view_position` (4c-3's demand).

## 9. For the specification and the adapter

- The adapter maps Player+0x38 to `PlayerCameraControl` and Player+0x2C
  to `RegionTracker`.
- The decomp's second copy of `func_80090C34` (under `NONMATCHING`) is a
  stub of the same function; the plan follows the full one.
- Snapshot kind: `snapshot`.

## 10. Considered and rejected

- `ControlMode` as an enum: rejected, the callers in 4c store literals
  that the port does not see yet; kept a newtype (O5).
- The tables as code constants: rejected, they are initialised data (ROM
  content, R-1.10).

## 11. Open questions

Of §0.7: Q-4b3-6, Q-4b3-14 (the 4c demands), Q-4b3-15 (`func_80090E24`,
`func_80090E30`), Q-4b3-16 (`view_is_bound`).

## 12. Checks

- The declarations compile (`cargo check`, 2026-11-17).
- Not checked: 4c's final `PlayerWorld` names and the player record's
  layout (4c's plans).

## Declarations (`src/player_control.rs`)

```rust
//! `subsystems::camera`, unit `player_control` (plan `player_control.md`):
//! the player's camera control (`core2/1E7D460.c`, the block at Player+0x38),
//! the region tracker (`core2/1E6A480.c`, Player+0x2C), the zoom presets per
//! level (`core2/1E7F220.c`) and the camera settings per map
//! (`core2/1E7F3A0.c`). Port files: `subsystems/camera/player_control.rs`,
//! `region_tracker.rs`, `map_settings.rs`.
//!
//! The two blocks are 4c's `Player` fields that 4b owns (4b INTERFACE §3.3,
//! 4c INTERFACE row 1204): a function that reads one takes the world, the
//! player's slot and the block(s); 4c copies the blocks out and back. The
//! size functions (`func_80090B90`, `func_800A3B70`) are dropped (the
//! block is a typed field).

use crate::camera::{CameraRef, CameraState, CameraWorld};
use crate::controller::ControllerMode;
use crate::dynamic::DynamicMode;
pub use crate::iface::state::RegionTracker;
use crate::standins::*;
use bt_core::math::vec3::Vec3;
use bt_render::gfx::split_screen::ViewHandle;

// =================================================================== types

/// T1 [fixed]. The control's mode (`u8` at +0x06) [O2: a newtype; values 0
/// to 9 written by this unit and its callers in 4c (`set_control_mode`'s
/// callers pass literals)].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ControlMode(pub u8);

impl ControlMode {
    pub const OFF: Self = Self(0);
    /// 1: the camera type forced by the player's state.
    pub const FORCED: Self = Self(1);
    /// 2: the normal follow camera.
    pub const FOLLOW: Self = Self(2);
    /// 3: a type the state sets (`set_state_camera`).
    pub const STATE: Self = Self(3);
    /// 4: a camera volume's mode runs.
    pub const VOLUME: Self = Self(4);
    /// 5: the spline.
    pub const SPLINE: Self = Self(5);
    /// 6, 7, 8: the swim, the torpedo, the sub (by transformation).
    pub const SWIM: Self = Self(6);
    pub const TORPEDO: Self = Self(7);
    pub const SUB: Self = Self(8);
    /// 9: first person.
    pub const FIRST_PERSON: Self = Self(9);
}

/// T2 [fixed]. Player+0x38, 0x40 bytes: the player's camera control
/// [L1: every byte is named; O1 notes per field].
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PlayerCameraControl {
    /// +0x00: the dynamic mode the player's state forces (0 none) [O2: the
    /// raw byte, a `DynamicMode`'s low byte].
    pub forced_mode: u8,
    /// +0x01: the zoom preset (0xFF none).
    pub preset: u8,
    /// +0x02: the zoom (1 near, 2 middle, 3 far, 4 the torpedo's).
    pub zoom: u8,
    /// +0x03: the zoom before a parameter volume.
    pub saved_zoom: u8,
    /// +0x04: the zoom the map or the volume asks for (0 none; the player's
    /// zoom input is off while set).
    pub requested_zoom: u8,
    /// +0x05: the C-button turn goes back behind the player each frame
    /// [O1: a byte from map data and the node's bits; tested].
    pub auto_turn_back: u8,
    /// +0x06.
    pub mode: ControlMode,
    /// +0x07: handed to the pitch (`Pitch::set_slope_suppressed`); 0xFF none.
    pub slope_suppressed: u8,
    /// +0x08 to +0x2B: per zoom 1 to 3, the near, far and height
    /// (`preset_values`).
    pub presets: [[i32; 3]; 3],
    /// +0x2C, +0x30: the transformation's scales of the flat values and the
    /// height.
    pub scale_flat: f32,
    pub scale_height: f32,
    /// +0x34: the pitch's range of the preset (`s16`).
    pub pitch_range: i16,
    /// +0x36: the last static volume (-1 none).
    pub static_volume: i16,
    /// +0x38: the parameter volume loaded, plus one (0 none).
    pub loaded_volume: u8,
    /// +0x39: the far zoom is not offered [O1].
    pub no_far_zoom: u8,
    /// +0x3A: the zoom before the torpedo.
    pub zoom_before_torpedo: u8,
    /// +0x3B: the zoom and C-button input is off this frame [O1].
    pub input_blocked: u8,
    /// +0x3C: a second view of the first-person look (`open_look_view`)
    /// [O4: 0 is none].
    pub look_view: Option<ViewHandle>,
}

/// T3 [fixed]. ROM content (`D_80119BC0`, `D_80119BD8` and the lists they
/// point to): per level, its list of zoom presets (map, preset, nine values),
/// and the default list; loaded by `bt_game` (R-1.10).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ZoomPresetTables {
    pub default: Vec<ZoomPreset>,
    pub by_level: Vec<(i32, Vec<ZoomPreset>)>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ZoomPreset {
    pub map: i16,
    pub preset: i16,
    pub values: [i16; 9],
}

/// T4 [fixed]. ROM content (`D_8011A1B0`, `D_8011A1BC` and the lists): per
/// level, the camera settings per map (12 bytes each).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MapCameraTables {
    pub default: Vec<MapCameraSettings>,
    pub by_level: Vec<(i32, Vec<MapCameraSettings>)>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct MapCameraSettings {
    /// +0x00.
    pub map: i16,
    /// +0x02, +0x03 (`s8`): the sway amount, the pitch range.
    pub sway: i8,
    pub pitch_range: i8,
    /// +0x04.
    pub roll_factor: f32,
    /// +0x08 to +0x0B: the zoom, the turn back, the slope's suppression, the
    /// avoidance's switch.
    pub zoom: u8,
    pub auto_turn_back: u8,
    pub slope_suppressed: u8,
    pub avoidance_disabled: u8,
}

/// T5 [fixed]. Which list and entry the current level and map use
/// (`D_801270F0`, `D_80127100`) [O14: the list's index in the table and
/// the entry's index], fields of `Cameras`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CameraTableSelection {
    /// `None`: the default list.
    pub zoom_list: Option<usize>,
    pub map_list: Option<usize>,
    pub map_entry: usize,
}

// =================================================================== region tracker (1E6A480)

/// F1 [fixed]. Clears the tracker (no volume, set -1, not following, nothing
/// found) and takes the player's own position.
#[doc(alias = "func_80090B98")]
pub fn reset_region_tracker<W: PlayerWorld>(world: &mut W, player: PlayerSlot, tracker: &mut RegionTracker) { todo!() }

/// F2 [fixed]. Turns a region set on or off (`SpatialWorld::set_region_set_enabled`)
/// [the player is not read].
#[doc(alias = "func_80090C00")]
pub fn set_region_set_enabled<W: SpatialWorld>(world: &mut W, set: i32, enabled: i32) { todo!() }

/// F3 [fixed]. A frame of the tracker (54 lines; helpers C11): the found
/// flags shifted; the position follows the player when asked, when the
/// player is stable, flies, moves in the one way or is in the one state;
/// none in the other way; the region near the position (300, kinds 1 or 6),
/// else near the camera's position (900) when it is the same set; the set
/// stored or -1. [The decomp's second copy under `NONMATCHING` is a stub of
/// the same function.]
#[doc(alias = "func_80090C34")]
pub fn update_region_tracker<W: CameraState + SpatialWorld + PlayerWorld>(world: &mut W, player: PlayerSlot, tracker: &mut RegionTracker) { todo!() }

impl RegionTrackerExt for RegionTracker {}
/// F4 [fixed]. The three accessors of the tracker (methods of the interface
/// plan's struct, by an extension trait in the scratch crate only).
pub trait RegionTrackerExt {
    #[doc(alias = "func_80090C28")]
    fn set_always_follow(&mut self, on: u8) { todo!() }
    /// The region's set, -1 none [O4: returned as the word].
    #[doc(alias = "func_80090E24")]
    fn region_set(&self) -> i32 { todo!() }
    /// [O1: returned as the byte.] (`func_80090E24` and `func_80090E30` are
    /// not in the input list's 351: its pattern stops at the `NONMATCHING`
    /// block; the mapping's "all" includes them.)
    #[doc(alias = "func_80090E30")]
    fn found_last_frame(&self) -> u8 { todo!() }
}

// =================================================================== player's camera (1E7D460)

/// F5 [fixed]. The dynamic camera's mode of the player's camera, if it has
/// one (`dynamic::switch_mode`).
#[doc(alias = "func_800A3B78")]
pub fn set_dynamic_mode<W: CameraState + CameraWorld + PlayerWorld>(world: &mut W, player: PlayerSlot, mode: DynamicMode) { todo!() }

/// F6 [fixed]. The distances of the zoom (1 to 3 the preset's values times
/// the scales, 4 the torpedo's literals) with the pitch range; with
/// `reset` the distance's current range.
#[doc(alias = "func_800A3BA8")]
pub fn apply_zoom<W: CameraState + PlayerWorld>(world: &mut W, player: PlayerSlot, control: &PlayerCameraControl, reset: bool) { todo!() }

/// F7 [fixed]. A new zoom (nothing when the same) [D: K&R; `set_zoom_from_distance`
/// passes a fourth argument, not read].
#[doc(alias = "func_800A3D78")]
pub fn set_zoom<W: CameraState + PlayerWorld>(world: &mut W, player: PlayerSlot, control: &mut PlayerCameraControl, zoom: u8, reset: bool) { todo!() }

/// F8 [fixed]. A new preset, pitch range or far-zoom flag (nothing when all
/// three are the same): the values, then the zoom (the far zoom falls back
/// to the middle one when it has no values or is not offered).
#[doc(alias = "func_800A3DB8")]
pub fn set_preset<W: CameraState + ManagerWorld + PlayerWorld>(world: &mut W, player: PlayerSlot, control: &mut PlayerCameraControl, preset: u8, pitch_range: i16, no_far_zoom: u8, reset: bool) { todo!() }

/// F9 [fixed]. A new slope suppression, handed to the pitch.
#[doc(alias = "func_800A3EC8")]
pub fn set_slope_suppressed<W: CameraState + PlayerWorld>(world: &mut W, player: PlayerSlot, control: &mut PlayerCameraControl, value: u8) { todo!() }

/// F10 [fixed]. A new mode: leaving 5 makes the tracker follow; leaving the
/// torpedo restores its zoom; entering 2, 6, 7, 8 sets the dynamic mode
/// (the torpedo also saves the zoom and takes zoom 4). [D: no return value.]
#[doc(alias = "func_800A3F14")]
pub fn set_control_mode<W: CameraState + CameraWorld + PlayerWorld>(world: &mut W, player: PlayerSlot, tracker: &mut RegionTracker, control: &mut PlayerCameraControl, mode: ControlMode) { todo!() }

/// F11 [fixed]. `CameraWorld::reset_player_camera` (4c's lifecycle): the
/// tables of the level, the tracker's reset, the control cleared, the mode,
/// zoom 2, no preset, the preset 0, no slope value, the timer 7. With the
/// first-person mode kept (`func_800A4030`) or the follow mode
/// (`func_800A4168`, which first forgets the look view).
#[doc(alias = "func_800A4074")]
pub fn reset_player_camera<W: CameraState + CameraWorld + ManagerWorld + PlayerWorld>(world: &mut W, player: PlayerSlot, tracker: &mut RegionTracker, control: &mut PlayerCameraControl, mode: ControlMode) { todo!() }
#[doc(alias = "func_800A4030")]
pub fn reset_player_camera_keep_view<W: CameraState + CameraWorld + ManagerWorld + PlayerWorld>(world: &mut W, player: PlayerSlot, tracker: &mut RegionTracker, control: &mut PlayerCameraControl) { todo!() }
#[doc(alias = "func_800A4168")]
pub fn restart_player_camera<W: CameraState + CameraWorld + ManagerWorld + PlayerWorld>(world: &mut W, player: PlayerSlot, tracker: &mut RegionTracker, control: &mut PlayerCameraControl) { todo!() }

/// F12 [fixed]. Empty. [D: the argument is not read.]
#[doc(alias = "func_800A4160")]
pub fn player_camera_hook(player: PlayerSlot) { todo!() }

/// F13 [fixed]. The zoom input: when the camera is dynamic, the slot in use,
/// the player free, not in the one way, the timer run out and the input
/// asks; unless a zoom is requested or input is blocked: the next zoom by
/// the current one (a sound each), the timer.
#[doc(alias = "func_800A4190")]
pub fn zoom_input<W: CameraState + ManagerWorld + PlayerWorld>(world: &mut W, player: PlayerSlot, control: &mut PlayerCameraControl) { todo!() }

/// F14 [fixed]. The camera volume the player is in (130 lines; helpers C12,
/// one per volume kind): none (or a loaded parameter volume left): the
/// map's settings; kind 4 the volume's parameters; 3 the dolly, 1 the fixed
/// position, 7 the spiral (each a mode of the dynamic camera and
/// `ControlMode::VOLUME`; `true`); 2 the static view. Reads the node data
/// through the node database's leaf (`_cadbfunc_entrypoint_*`).
#[doc(alias = "func_800A4338")]
pub fn apply_camera_volume<W: CameraState + CameraWorld + ManagerWorld + PlayerWorld + ViewWorld>(world: &mut W, player: PlayerSlot, tracker: &mut RegionTracker, control: &mut PlayerCameraControl) -> bool { todo!() }

/// F15 [fixed]. The C-button input: the turn back each frame when asked, or
/// the input's turn (back, left, right) through `c_button_turn_if_allowed`.
#[doc(alias = "func_800A4878")]
pub fn c_button_input<W: CameraState + PlayerWorld + CollisionWorld>(world: &mut W, player: PlayerSlot, control: &PlayerCameraControl) -> i32 { todo!() }

/// F16 [fixed]. The transformation's mode (only in the one game state): the
/// torpedo (11, the saved zoom's mark), the sub (12), else the swim; then
/// the inputs; `true`.
#[doc(alias = "func_800A4978")]
pub fn transformation_mode<W: CameraState + CameraWorld + ManagerWorld + PlayerWorld + CollisionWorld>(world: &mut W, player: PlayerSlot, tracker: &mut RegionTracker, control: &mut PlayerCameraControl) -> bool { todo!() }

/// F17 [fixed]. The mode updates of a frame (forced, state, spline, follow)
/// [`func_800A4A4C`: D, K&R, the player passes through to `zoom_input`].
#[doc(alias = "func_800A4A14")]
pub fn update_forced_mode<W: CameraState + CameraWorld + ManagerWorld + PlayerWorld + ViewWorld + CollisionWorld>(world: &mut W, player: PlayerSlot, tracker: &mut RegionTracker, control: &mut PlayerCameraControl) { todo!() }
#[doc(alias = "func_800A4A4C")]
pub fn update_state_mode<W: CameraState + ManagerWorld + PlayerWorld + CollisionWorld>(world: &mut W, player: PlayerSlot, control: &mut PlayerCameraControl) { todo!() }
#[doc(alias = "func_800A4A74")]
pub fn update_follow_mode<W: CameraState + CameraWorld + ManagerWorld + PlayerWorld + ViewWorld + CollisionWorld>(world: &mut W, player: PlayerSlot, tracker: &mut RegionTracker, control: &mut PlayerCameraControl) { todo!() }
#[doc(alias = "func_800A4AD0")]
pub fn update_spline_mode<W: CameraState + CameraWorld + PlayerWorld>(world: &mut W, player: PlayerSlot, tracker: &mut RegionTracker, control: &mut PlayerCameraControl) { todo!() }

/// F18 [fixed]. `CameraWorld::update_player_camera` (4c's lifecycle, a frame):
/// the timer, the tracker's update when the slot is in use, the follow off,
/// the mode's update, the input unblocked.
#[doc(alias = "func_800A4B08")]
pub fn update_player_camera<W: CameraState + CameraWorld + ManagerWorld + PlayerWorld + ViewWorld + SpatialWorld + CollisionWorld>(world: &mut W, player: PlayerSlot, tracker: &mut RegionTracker, control: &mut PlayerCameraControl) { todo!() }

/// F19 [fixed]. The player's view, pane, camera and dynamic camera by the
/// slot (`views::ViewSlots`) [D: `func_800A4C68` and `func_800A4C88` have no
/// return statement; the callee's result stays in `$v0`]. `dynamic_camera_of`
/// is `func_800A4CA8` (43 callers in 4c): `None` without a camera.
#[doc(alias = "func_800A4C48")]
pub fn player_view<W: CameraState>(world: &mut W, player: PlayerSlot) -> Option<ViewHandle> { todo!() }
#[doc(alias = "func_800A4C68")]
pub fn player_pane<W: CameraState>(world: &mut W, player: PlayerSlot) -> i32 { todo!() }
#[doc(alias = "func_800A4C88")]
pub fn player_camera<W: CameraState>(world: &mut W, player: PlayerSlot) -> Option<CameraRef> { todo!() }
#[doc(alias = "func_800A4CA8")]
pub fn dynamic_camera_of<W: CameraState>(world: &mut W, player: PlayerSlot) -> Option<CameraRef> { todo!() }

/// F20 [fixed]. The view's position; the view's other vector
/// (`func_800CA9D8`) [O6: returned].
#[doc(alias = "func_800A4CE8")]
pub fn player_view_position<W: CameraState + ViewWorld>(world: &mut W, player: PlayerSlot) -> Vec3 { todo!() }
#[doc(alias = "func_800A4D14")]
pub fn player_view_vector<W: CameraState + ViewWorld>(world: &mut W, player: PlayerSlot) -> Vec3 { todo!() }

/// F21 [fixed]. Whether the player's camera is in the dynamic mode [D:
/// declared without parameters; the player passes through].
#[doc(alias = "func_800A4D40")]
pub fn camera_is_dynamic<W: CameraState>(world: &mut W, player: PlayerSlot) -> bool { todo!() }

/// F22 [fixed]. The transformation's scales, then the zoom applied with reset.
#[doc(alias = "func_800A4D6C")]
pub fn set_zoom_scales<W: CameraState + PlayerWorld>(world: &mut W, player: PlayerSlot, control: &mut PlayerCameraControl, flat: f32, height: f32) { todo!() }

/// F23 [fixed]. The state's camera: forced (stored; outside the volume and
/// spline modes, mode 1 and the dynamic mode), the state's (mode 3 and the
/// dynamic mode), the forced type cleared (back to follow outside 4 and 5),
/// the spline mode, first person in and out (the dynamic camera's
/// `enter_first_person`, `leave_first_person`).
#[doc(alias = "func_800A4DA4")]
pub fn force_camera<W: CameraState + CameraWorld + PlayerWorld>(world: &mut W, player: PlayerSlot, tracker: &mut RegionTracker, control: &mut PlayerCameraControl, mode: u8) { todo!() }
#[doc(alias = "func_800A4DFC")]
pub fn set_state_camera<W: CameraState + CameraWorld + PlayerWorld>(world: &mut W, player: PlayerSlot, tracker: &mut RegionTracker, control: &mut PlayerCameraControl, mode: DynamicMode) { todo!() }
#[doc(alias = "func_800A4E30")]
pub fn clear_forced_camera<W: CameraState + CameraWorld + PlayerWorld>(world: &mut W, player: PlayerSlot, tracker: &mut RegionTracker, control: &mut PlayerCameraControl) { todo!() }
#[doc(alias = "func_800A4E74")]
pub fn enter_spline_mode<W: CameraState + CameraWorld + PlayerWorld>(world: &mut W, player: PlayerSlot, tracker: &mut RegionTracker, control: &mut PlayerCameraControl) { todo!() }
#[doc(alias = "func_800A4E94")]
pub fn enter_first_person<W: CameraState + CameraWorld + PlayerWorld>(world: &mut W, player: PlayerSlot, tracker: &mut RegionTracker, control: &mut PlayerCameraControl) { todo!() }
#[doc(alias = "func_800A4EC8")]
pub fn leave_first_person<W: CameraState + CameraWorld + PlayerWorld>(world: &mut W, player: PlayerSlot, tracker: &mut RegionTracker, control: &mut PlayerCameraControl) { todo!() }

/// F24 [fixed]. The zoom nearest to a distance (the three presets' first
/// values) unless a zoom is requested; nothing without a player
/// (`dynamic::report_distance`'s call).
#[doc(alias = "func_800A4EFC")]
pub fn set_zoom_from_distance<W: CameraState + PlayerWorld>(world: &mut W, player: PlayerSlot, tracker: &RegionTracker, control: &mut PlayerCameraControl, distance: f32) { todo!() }

/// F25 [fixed]. The look view: created with first person entered, freed
/// with first person left; the handle; the input blocked for a frame
/// (`func_800A509C`).
#[doc(alias = "func_800A5004")]
pub fn open_look_view<W: CameraState + CameraWorld + PlayerWorld + ViewWorld>(world: &mut W, player: PlayerSlot, tracker: &mut RegionTracker, control: &mut PlayerCameraControl) { todo!() }
#[doc(alias = "func_800A5044")]
pub fn close_look_view<W: CameraState + CameraWorld + PlayerWorld + ViewWorld>(world: &mut W, player: PlayerSlot, tracker: &mut RegionTracker, control: &mut PlayerCameraControl) { todo!() }

impl PlayerCameraControl {
    #[doc(alias = "func_800A3DAC")]
    pub fn zoom(&self) -> u8 { todo!() }
    #[doc(alias = "func_800A5090")]
    pub fn look_view(&self) -> Option<ViewHandle> { todo!() }
    #[doc(alias = "func_800A509C")]
    pub fn block_input(&mut self) { todo!() }
}

// =================================================================== tables (1E7F220, 1E7F3A0)

/// F26 [fixed]. The preset of the current map with the number, or the
/// list's terminator [O14: the entry's index].
#[doc(alias = "func_800A5930")]
pub fn find_zoom_preset<W: CameraState + ManagerWorld>(world: &mut W, preset: i32) -> usize { todo!() }

/// F27 [fixed]. The preset's nine values widened to words [O6: nine
/// out-pointers, returned].
#[doc(alias = "func_800A59B8")]
pub fn zoom_preset_values<W: CameraState + ManagerWorld>(world: &mut W, preset: i32) -> [[i32; 3]; 3] { todo!() }

/// F28 [fixed]. The level's list of presets (the default when none).
#[doc(alias = "func_800A5A4C")]
pub fn select_zoom_presets<W: CameraState + ManagerWorld>(world: &mut W) { todo!() }

/// F29 [fixed]. `CameraWorld::select_map_camera_settings` (the world's
/// lifecycle): the level's list and the current map's entry (the terminator
/// when absent) [D: the map's getter is called with the level as an unused
/// argument].
#[doc(alias = "func_800A5AB0")]
pub fn select_map_camera_settings<W: CameraState + ManagerWorld>(world: &mut W) { todo!() }

/// F30 [fixed]. The current map's settings (seven getters of the selected
/// entry).
impl MapCameraSettings {
    #[doc(alias = "func_800A5B6C")]
    pub fn sway_amount(&self) -> i8 { todo!() }
    #[doc(alias = "func_800A5B7C")]
    pub fn pitch_range_of(&self) -> i32 { todo!() }
    #[doc(alias = "func_800A5B8C")]
    pub fn roll(&self) -> f32 { todo!() }
    #[doc(alias = "func_800A5B9C")]
    pub fn zoom_of(&self) -> i32 { todo!() }
    #[doc(alias = "func_800A5BAC")]
    pub fn turn_back(&self) -> i32 { todo!() }
    #[doc(alias = "func_800A5BBC")]
    pub fn slope(&self) -> i32 { todo!() }
    #[doc(alias = "func_800A5BCC")]
    pub fn avoidance(&self) -> i32 { todo!() }
}

/// The settings of the map selected (`Cameras::selection`).
pub fn current_map_settings<W: CameraState>(world: &W) -> MapCameraSettings { todo!() }
```
