# Plan 4b-3 / `controller`: a slot's camera, its underwater state, its clip planes

Group planner 4b-3, 2026-11-17. Decomp `dd255b2`. The group's shared part
(cut, conventions C1 to C12, DEVIATIONS rows, demands, all questions) is
§0 of [`views.md`](views.md).

## 1. Summary

The camera of a view slot (`1EE92B0`, `heap_alloc(0x40)`): its mode
(none, dynamic, fixed, pod), the queued placement or turn, the frame's
update by mode, the start placement, the copy for the two-player duo, the
pose through the view. Its underwater state (`1EEE770`, 6 of 8 functions:
the other two belong to other modules): the map's tint, the submerged test
by a ray to the water's surface, the wobble. Its clip planes (`1EED8E0`):
the far plane from the play bounds, the near plane from seven edge probes,
the players' and the cube markers' spheres and the walls. 50 functions, 699 lines of C.

**Tally.** 50 C functions: 45 planned into 43 declarations (2 of them merged into another function, PORTING_GUIDE §6.7), 0 split, 0 deferred, 5 dropped (`func_80110068`, `func_80114C7C`, `func_80114CD4`, `func_801150F8`, `func_80115324`).

## 2. Contract

| C id | Rust (id) | Original callers | Reads / writes | Calls | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|---|
| `func_8010F9C0` (1EE92B0, 40 lines) | `set_mode` (F1) | subsystems::camera::modes::fixed_pos_rot 4; subsystems::camera::pod 3; actors::bosses::terry 1; actors::player::lifecycle 1; in: `set_main_camera_mode`, `create_camera`, `free_camera` | mode, fixed, pod, dynamic (+0x04 to +0x16) | `_ncfixposrot_entrypoint_1`, `_ncpod_entrypoint_1`, `set_player_control`, `_ncfixposrot_entrypoint_0`, `create_dynamic_camera`, `_ncpod_entrypoint_0` | the leaf calls (fixed, pod) and the dynamic camera's (de)activation | — | — | O5: literals 1, 2, 3, 6, 8 (Terry 6; Q-4b3-6) | — | — |
| `func_8010FAE4` (1EE92B0, 6 lines) | `mode` (F11) | subsystems::camera::modes::waypoint 1; subsystems::camera::pod 1; in: `camera_is_dynamic`, `main_camera_mode` | — | — | — | — | — | — | merged with `func_8010FFA8` | — |
| `func_8010FAEC` (1EE92B0, 10 lines) | `draw_camera_effect` (F6) | in: `draw_camera_effects` | — | `view_is_shown`, `func_80114FA4` | the calls out (C3) | — | — | — | — | — |
| `func_8010FB34` (1EE92B0, 23 lines) | `create_camera` (F2) | in: `bind_slot` | the new camera; reads game flag 0x6B5 (`GameFlag::START_UNDERWATER`, P1-08) | `heap_alloc`, `new`, `func_800DA298`, `create_underwater`, `create_dynamic_camera`, `set_mode` | the calls out (C3) | — | — | — | C4: the box stored before the dynamic camera is made | — |
| `func_8010FBD4` (1EE92B0, 14 lines) | `free_camera` (F3) | in: `release_slot` | — | `set_mode`, `free_dynamic_camera`, `func_801150F8`, `func_80114C7C`, `heap_free` | the mode's exit, the dynamic camera's free (its exit hook) | — | — | — | — | — |
| `func_8010FC38` (1EE92B0, 27 lines) | `update_camera` (F4) | in: `update_cameras`, `update_camera_now` | the view's pose | `update_dynamic_camera`, `_ncfixposrot_entrypoint_6`, `_ncpod_entrypoint_14`, `func_800CA8B4`, `apply_shakes`, `func_800CA628`, `update_underwater` | the mode's update; the shakes; the underwater ray | — | — | — | — | — |
| `func_8010FD08` (1EE92B0, 9 lines) | `update_camera_now` (F5) | in: `update_camera_now`, `start_camera` | `updating_now` 1 then 0 | `update_camera` | — | — | — | — | — | — |
| `func_8010FD38` (1EE92B0, 4 lines) | `set_near_override` (F12) | actors::player::states::first_person::camera 1; subsystems::minigame::saucer_of_peril 1; subsystems::paths::script 1 | — | `set_near_override` | — | — | — | — | — | — |
| `func_8010FD60` (1EE92B0, 4 lines) | `set_near_once` (F13) | actors::player::states::first_person::camera 2 | — | `set_near_once` | — | — | — | — | — | — |
| `func_8010FD88` (1EE92B0, 4 lines) | `update_camera_now` (F5) | subsystems::camera::pod 4; subsystems::camera::player_camera 2; subsystems::minigame::tower_of_tragedy 1; in: `update_main_camera_now` | — | `update_camera_now` | — | — | — | — | — | — |
| `func_8010FDA8` (1EE92B0, 6 lines) | `queue_place` (F14) | subsystems::camera::player_camera 1 | — | `func_800EE7F8` | the calls out (C3) | — | — | — | — | — |
| `func_8010FDEC` (1EE92B0, 5 lines) | `queue_turn` (F15) | subsystems::camera::player_camera 1 | — | — | — | — | — | — | — | — |
| `func_8010FE00` (1EE92B0, 5 lines) | `set_runs` (F16) | in: `world_state_changed` | — | — | — | — | — | — | D: the first argument unread | — |
| `func_8010FE14` (1EE92B0, 5 lines) | `set_camera_pose` (F24) | actors::bosses::terry 1; subsystems::camera::modes::fixed_pos_rot 1; subsystems::camera::player_camera 1; subsystems::camera::pod 1; in: `start_camera`, `update_dynamic_camera`, `place_behind` | — | `func_800CA628` | the calls out (C3) | — | — | — | D: K&R, the vectors pass through | — |
| `func_8010FE34` (1EE92B0, 38 lines) | `start_camera` (F7) | in: `start_cameras` | the request; `Cameras::start_position`/`start_rotation` (written by the leaf); globals D_80137320, D_80137330 | `set_camera_pose`, `reset_from_camera`, `place_behind`, `update_camera_now`, `_ncstart_entrypoint_0`, `reset_from_player`, `rotation_from_focus_to`, `func_800CA5B8`, `func_800CA668`, `func_800CAF34` | the calls out (C3) | request codes 0x28, 0x29 | — | — | O6 exception D7 (the leaf's out-pointers are the root's globals) | — |
| `func_8010FF80` (1EE92B0, 4 lines) | `view` (F17) | in: `place_behind`, `avoid_walls`, `update_probes`, `update_planes` … | — | — | — | — | — | — | — | — |
| `func_8010FF88` (1EE92B0, 4 lines) | `near_and_far` (F18) | none (no caller in the game) | — | `near_and_far` | — | — | — | — | D: K&R out-pointers; O6 returned | — |
| `func_8010FFA8` (1EE92B0, 6 lines) | `mode` (F11) | bt_audio::sfx 2 | — | — | — | — | — | — | — | — |
| `func_8010FFB0` (1EE92B0, 5 lines) | `camera_pose` (F25) | subsystems::minigame::tower_of_tragedy 2; actors::bosses::terry 1; bt_audio::sfx 1; interactables::cannon 1; +4 modules; in: `copy_camera`, `create_dynamic_camera`, `reset_from_camera` | — | `func_800CA8B4` | the calls out (C3) | — | — | — | D: K&R out-pointers; O6 returned | — |
| `func_8010FFD0` (1EE92B0, 4 lines) | `updating_now` (F19) | in: `follow`, `follow_with_collision`, `follow_flat_with_collision`, `update_target` … | — | — | — | — | — | — | — | — |
| `func_8010FFD8` (1EE92B0, 12 lines) | `is_submerged` (F20) | actors::player::appearance 1; bt_audio::sfx 1; bt_render::effects 1; in: `main_camera_submerged` | — | `underwater_submerged` | — | — | — | — | — | — |
| `func_80110014` (1EE92B0, 4 lines) | `dynamic` (F21) | subsystems::camera::player_camera 12; actors::bosses::hag1 1; actors::bosses::klungo 1; actors::bosses::old_king_coal 1; +5 modules; in: `dynamic_camera_of`, `enter_camera_path`, `leave_camera_path`, `lower_to_players` | — | — | — | — | — | — | — | — |
| `func_8011001C` (1EE92B0, 4 lines) | `fixed` (F22) | subsystems::camera::modes::fixed_pos_rot 4; in: `set_main_fixed_camera_place` | — | — | — | — | — | — | — | — |
| `func_80110024` (1EE92B0, 8 lines) | `has_pod` (F10; P2-44) | subsystems::camera::pod 21; subsystems::camera::pod::dialog 6; subsystems::minigame::tower_of_tragedy 5; subsystems::camera::pod::node_cam 4; +3 modules | — | `_ncpod_entrypoint_2` | the calls out (C3) | 0 → `None` | — | — | D: the second parameter overwritten | — |
| `func_80110060` (1EE92B0, 4 lines) | `clip_planes_mut` (F23) | in: `resolve_move` | — | — | — | — | — | — | — | — |
| `func_80110068` (1EE92B0, 15 lines) | dropped (D-20: the defrag; nothing to port) | in: `func_800A95C4` | — | `defrag`, `func_80110FCC`, `func_80115324`, `func_80114CD4` | the calls out (C3) | — | — | — | — | — |
| `func_801100E4` (1EE92B0, 15 lines) | `copy_camera` (F9) | actors::player::party::duo 1 | — | `func_800CA314`, `camera_pose`, `set_position`, `set_rotation`, `copy_components` | the dynamic camera's copy (collision release and set-up, the first-person leaf) | — | — | — | — | — |
| `func_80110164` (1EE92B0, 9 lines) | `update_clip_planes` (F8) | in: `update_clip_planes` | — | `update_planes`, `near_and_far`, `func_800CA6C0` | the calls out (C3) | — | — | — | — | — |
| `func_80114E80` (1EEE770, 13 lines) | `tint_index` (F26) | in: `create_underwater` | ROM table (T5); globals D_80124A50 | — | — | — | — | — | — | — |
| `func_801150F0` (1EEE770, 4 lines) | `underwater_submerged` (F29) | in: `is_submerged` | — | — | — | — | — | — | — | — |
| `func_801150F8` (1EEE770, 4 lines) | the drop of `Camera::underwater` (D-20) | in: `free_camera` | — | `heap_free` | the calls out (C3) | — | — | — | — | — |
| `func_80115118` (1EEE770, 27 lines) | `create_underwater` (F27) | in: `create_camera` | the current map (twice); ROM tables (T5); globals D_80124A58 | `heap_alloc`, `func_800EA05C`, `tint_index` | the calls out (C3) | — | — | — | — | the depth is left unset (C5) |
| `func_801151C4` (1EEE770, 37 lines) | `update_underwater` (F28) | in: `update_camera` | submerged, depth | `view`, `func_800CA7E4`, `func_800BEAAC`, `func_800EFA4C`, `func_800BEF00`, `func_80114EEC` | the calls out (C3) | material mask `ALL_MATERIALS`, bit 17 (Q-4b3-4) | — | — | — | — |
| `func_80115324` (1EEE770, 5 lines) | dropped (D-20: the defrag; nothing to port) | in: `func_80110068` | — | `defrag` | the calls out (C3) | — | — | — | — | — |
| `func_80113FF0` (1EED8E0, 19 lines) | `nearest_probe` (F31) | in: `probe` | — | — | — | -1 → `None` | — | — | — | — |
| `func_8011413C` (1EED8E0, 9 lines) | `probe_end` (F36) | in: `probe` | — | `func_800CB0E8`, `func_800CA740`, `func_800EF334` | the calls out (C3) | — | — | — | — | — |
| `func_80114184` (1EED8E0, 54 lines) | `probe` (F37) | in: `near_from_surroundings` | — | `nearest_probe`, `func_800CA8F4`, `func_800EEAA4`, `func_800EFB24`, `probe_end`, `func_800EF04C`, `func_800C6A7C`, `func_800EEAD4`, `func_800EF3DC` | the calls out (C3) | mask bits 23, 17, 5 (Q-4b3-4) | — | `trace` false has no caller (kept) | D: the bare `return` leaves the nearest index in `$v0` | — |
| `func_801143A4` (1EED8E0, 15 lines) | `lower_to_sphere` (F38) | in: `lower_to_players`, `lower_to_markers` | — | `func_800CA8F4`, `func_800EFB24`, `func_800EEAA4`, `func_800CACEC` | the calls out (C3) | — | — | — | — | — |
| `func_80114444` (1EED8E0, 7 lines) | `target_radius_factor` (F39) | in: `lower_to_players` | — | `func_800F5410` | the calls out (C3) | — | — | — | D: the slot argument unread | — |
| `func_8011447C` (1EED8E0, 18 lines) | `lower_to_players` (F40) | in: `near_from_surroundings` | — | `func_800F5898`, `func_800F6BE4`, `func_800F6438`, `func_800F6640`, `func_800F6690`, `target_sphere`, `dynamic`, `func_800F5EF8`, `lower_to_sphere`, `target_radius_factor` | the calls out (C3) | — | — | — | — | — |
| `func_8011458C` (1EED8E0, 46 lines) | `lower_to_markers` (F41) | in: `near_from_surroundings` | reads the cube props and the markers' bits (4a names them) | `func_800BE444`, `func_800E9E88`, `func_800E9EB4`, `func_80106790`, `func_801072A8`, `func_800EC75C`, `lower_to_sphere` | the calls out (C3) | — | — | — | — | — |
| `func_80114774` (1EED8E0, 31 lines) | `near_from_surroundings` (F42) | in: `update_planes` | — | `func_800F0E00`, `probe`, `func_800F13F0`, `lower_to_players`, `lower_to_markers`, `func_800C954C`, `func_800C9588` | the calls out (C3) | — | — | — | — | — |
| `func_8011490C` (1EED8E0, 54 lines) | `update_planes` (F43) | in: `update_clip_planes` | near, far, override, `has_triangle` | `view`, `func_800BED18`, `func_800CA8F4`, `func_800BCC58`, `func_800EE84C`, `func_800BCC28`, `func_800E36D0`, `func_800F13F0`, `near_from_surroundings`, `func_800C5190`, `pane` | the calls out (C3) | — | — | — | C6: the planes taken out of the camera and put back | — |
| `func_80114BD4` (1EED8E0, 16 lines) | `new` (F30) | in: `create_camera` | — | `heap_alloc` | the calls out (C3) | — | — | — | D: no return statement; the block's address stays in `$v0` (the game uses it) | near, far, triangle unset (C5) |
| `func_80114C7C` (1EED8E0, 4 lines) | the drop (D-20); `ClipPlanes` is inline | in: `free_camera` | — | `heap_free` | the calls out (C3) | — | — | — | — | — |
| `func_80114C9C` (1EED8E0, 5 lines) | `near_and_far` (F32) | in: `near_and_far`, `update_clip_planes` | — | — | — | — | — | — | — | — |
| `func_80114CB0` (1EED8E0, 5 lines) | `set_near_override` (F33) | in: `set_near_override` | — | — | — | — | — | — | — | — |
| `func_80114CC0` (1EED8E0, 5 lines) | `set_near_once` (F34) | in: `set_near_once` | — | — | — | — | — | — | — | — |
| `func_80114CD4` (1EED8E0, 4 lines) | dropped (D-20: the defrag; nothing to port) | in: `func_80110068` | — | `defrag` | the calls out (C3) | — | — | — | — | — |
| `func_80114CF4` (1EED8E0, 23 lines) | `store_triangle` (F35) | in: `resolve_move` | — | `func_800EE7F8` | the calls out (C3) | bit 18 (Q-4b3-4) | — | — | D: K&R | — |

## 3. State

`Camera` (T4) is owned by `ViewSlot::camera` (`views` T2). It holds the
mode, the view (`ViewHandle`), the dynamic camera (`Option<Box<…>>`, unit
`dynamic`), the fixed camera's and the pod's handles (4d's leaves), the
underwater state (`bt_render`'s `UnderwaterView`, `Option`), the clip
planes (`ClipPlanes`, by value: D-20, the separate block becomes a
field), the request (T3), `runs` and `updating_now`. The underwater
tables are ROM content in `Cameras` (T5).

## 4. Types

- T1 `ControllerMode(i16)` [O2 newtype: callers pass literals; Terry's 6
  has no case in the switches and is kept].
- T2 `RequestCode` [O2 enum: stored only by this unit's two queue methods
  and cleared by the start].
- T3 `CameraRequest` [O3: the code and the two vectors stay one block,
  the turn's yaw is the first vector's word].
- T4 `Camera`; T5 `UnderwaterTables`; T6 `ClipPlanes`; T7 `ProbeRecord`;
  `PROBE_COUNT`, `PROBE_RING`.

## 5. Functions

F1 to F43 (declarations below). The camera's functions that call the
world are free functions over `CameraRef` (C1); the pure state accessors
are methods (F11 to F23, F30 to F35).

**O6/O7 exceptions of the unit.**
- O6: `near_and_far` (F18, F32), `camera_pose` (F25) and `probe_end`
  (F36) return what the original writes through out-pointers; none of
  them is an exception.
- D7 (O6 exception): `start_camera` (F7) calls the start leaf through
  `CameraWorld::find_camera_start`, which writes `Cameras::start_position`
  and `start_rotation` (the leaf's out-pointers point there in the
  original; the store order is the leaf's).
- O7: C4 (`create_camera` stores the box in the slot before the dynamic
  camera is made; the original stores the pointer after; no reader
  between, checked against the leaves' entry points); C6 (`update_planes`
  takes the clip planes out of the camera, `mem::take`, and puts them
  back; the world calls between do not read them: the players' and
  markers' lookups and the collision).

## 6. The cut

The three TU parts are one unit because the underwater state and the
clip planes are the camera's own blocks (created, updated and freed only
by it). `func_80115324` (underwater defrag), `func_80114CD4` (clip planes'
defrag) and `func_80110068` (the camera's defrag) are dropped (D-20);
`func_80114C7C` (the clip planes' free) is the drop of the field.

## 7. Idioms

- `func_8010FD88` is `func_8010FD08` with the flag set around it, and
  `func_8010FFA8` is a copy of `func_8010FAE4`: merged (PORTING_GUIDE §6.7;
  both aliases on the one function).
- The mode switch of `update_camera` is a `match` on `ControllerMode`;
  a mode without a case (`TERRY`) does nothing, as in the
  original.
- The seven probes' ring index: `PROBE_RING` slots plus the triangle
  record, as the original's array.

## 8. Names

`Camera`, `ControllerMode`, `CameraRequest`, `RequestCode::{None, Place,
Turn}`, `ClipPlanes`, `ProbeRecord`, `UnderwaterTables`; `set_runs` (the
world state's broadcast), `updating_now` (the original's flag of
`func_8010FD88`).

## 9. For the specification and the adapter

- The adapter maps a slot's controller pointer to `CameraRef` (C2), the
  clip planes' pointer (+0x24) to the field, the underwater pointer to the
  `Option`.
- `UnderwaterView::camera` holds `CameraRef.0` (Q-4b3-9).
- `draw_camera_effect` writes into the display list: snapshot kind `trace`
  (the commands written), as `bt_render`'s underwater draw.
- Snapshot kind of the rest: `snapshot`.

## 10. Considered and rejected

- `ClipPlanes` as `Option<Box<…>>` (the original's block): rejected, it is
  created with the camera and freed with it (D-20).
- An enum for `ControllerMode`: rejected, Terry's mode 6 has no case in
  the switches and must stay storable.

## 11. Open questions

Of §0.7: Q-4b3-3 (`ViewHandle`), Q-4b3-4 (the water bit), Q-4b3-5 (flag
0x6B5), Q-4b3-6 (the controller's mode), Q-4b3-9 (`UnderwaterView`).

## 12. Checks

- The declarations compile (`cargo check`, 2026-11-17).
- Not checked: the leaves `nc/pod`, `nc/fixposrot` against the calls (4d).

## Declarations (`src/controller.rs`)

```rust
//! `subsystems::camera`, unit `controller` (plan `controller.md`): the
//! camera of a view slot (`core2/1EE92B0.c`), its underwater state
//! (`core2/1EEE770.c`, the four functions the mapping gives the camera) and
//! its clip planes (`core2/1EED8E0.c`). Port files:
//! `subsystems/camera/controller.rs`, `underwater.rs`, `clip_planes.rs`.

use crate::camera::{CameraRef, CameraState, CameraWorld};
use crate::dynamic::DynamicCamera;
use crate::standins::*;
use bt_core::math::vec3::Vec3;
use bt_render::effects::underwater::UnderwaterView;
use bt_render::gfx::display_list::DisplayList;
use bt_render::gfx::split_screen::ViewHandle;

// =================================================================== types

/// T1 [fixed]. The controller's mode (`s16` at +0x16) [O2: a newtype, because
/// Terry's `func_80801F44` stores 6, which has no case; 0 is the value before
/// the first `set_mode` and the "not running" value of the update].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ControllerMode(pub i16);

impl ControllerMode {
    pub const UNSET: Self = Self(0);
    pub const NONE: Self = Self(1);
    pub const DYNAMIC: Self = Self(2);
    pub const FIXED: Self = Self(3);
    /// Terry's value (no case in the switch; behaves as `NONE`).
    pub const TERRY: Self = Self(6);
    pub const POD: Self = Self(8);
}

/// T2 [fixed]. The request byte at +0x20 [O2: an enum; stored only by the
/// two queues and the start, compared only].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum RequestCode {
    #[default]
    None = 0,
    /// 0x28: place the camera (`func_8010FDA8`).
    Place = 0x28,
    /// 0x29: turn the camera (`func_8010FDEC`).
    Turn = 0x29,
}

/// T3 [fixed]. The queued request (+0x20 to +0x3F) [O3: the code and the
/// two payloads keep their storage; the place's vectors and the turn's yaw
/// do not overlap].
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CameraRequest {
    /// +0x20.
    pub code: RequestCode,
    /// +0x24, +0x30: the place's position and rotation.
    pub position: Vec3,
    pub rotation: Vec3,
    /// +0x3C: the turn's yaw.
    pub yaw: f32,
}

/// T4 [fixed]. The camera of a view slot (`heap_alloc(0x40)` by
/// `func_8010FB34`) [D-20: the box in `ViewSlot::camera`].
#[derive(Debug)]
pub struct Camera {
    /// +0x00: the slot's view.
    pub view: ViewHandle,
    /// +0x04: the dynamic camera [O4: tested by `set_mode`, `free_camera`,
    /// `copy_camera`; created with the camera, so `None` only while it is
    /// created (C4)].
    pub dynamic: Option<Box<DynamicCamera>>,
    /// +0x08: the fixed view while the mode is `FIXED` [O4; L1's
    /// `FixedView`, created by `set_mode` with `FixedView::new` and dropped
    /// on leaving the mode (R-object; P4-06: Q-4dL1-39)].
    pub fixed: Option<Box<FixedView>>,
    /// +0x0C: the underwater state, present when the game flag
    /// `GameFlag::START_UNDERWATER` (P; 0x6B5, P1-08) was set at the
    /// creation [O4; `bt_render`'s struct; the slot as `camera`, P2-20].
    pub underwater: Option<UnderwaterView>,
    /// +0x10: the clip planes (always present) [D-20: the block is inline].
    pub clip: ClipPlanes,
    /// +0x14: the pod while the mode is `POD` [R-object, P2-44: L1's `Pod`,
    /// created by `CameraWorld::create_pod`, freed by `free_pod`; `None`
    /// is the original's 0].
    pub pod: Option<Box<Pod>>,
    /// +0x16.
    pub mode: ControllerMode,
    /// +0x18: the world plays [O1: stored as a comparison's 0/1, only tested].
    pub runs: bool,
    /// +0x19: an update of the moment runs [O1: `func_8010FFD0` returns the
    /// byte as a number, so it stays an integer; predicate `is_updating_now`].
    pub updating_now: u8,
    /// +0x1C: the player (the slot's index).
    pub player: PlayerSlot,
    /// +0x20 to +0x3F.
    pub request: CameraRequest,
}

// =================================================================== camera: world functions

/// F1 [fixed]. Leaves the old mode and enters `mode` unless it is the
/// current one: the fixed camera's free, the pod's free (field cleared), or
/// the dynamic camera's deactivation; the store; then the fixed camera's
/// creation, the dynamic camera's activation (its creation if there is none)
/// or the pod's creation. `NONE`, `TERRY`, `UNSET` have no case.
/// [O5: `mode` is any `i16`; callers pass literals 1, 2, 3, 6, 8; Q-4b3-6.]
#[doc(alias = "func_8010F9C0")]
pub fn set_mode<W: CameraState + CameraWorld + PlayerWorld>(world: &mut W, camera: CameraRef, mode: ControllerMode) { todo!() }

/// F2 [fixed]. Creates the slot's camera: the clip planes, the underwater
/// state if game flag 0x6B5 is set, the player, the dynamic camera
/// (`dynamic::create_dynamic_camera`), no fixed camera or pod, mode
/// `UNSET`, then `set_mode(NONE)`. The view is the slot's (stored first).
/// C4: the box is stored in the slot before the dynamic camera is made.
#[doc(alias = "func_8010FB34")]
pub fn create_camera<W: CameraState + CameraWorld + ManagerWorld + ProgressWorld + PlayerWorld + ViewWorld>(
    world: &mut W,
    camera: CameraRef,
    view: ViewHandle,
    player: PlayerSlot,
) { todo!() }

/// F3 [fixed]. Frees the slot's camera: `set_mode(NONE)`, the dynamic
/// camera's free (`dynamic::free_dynamic_camera`), the underwater state,
/// the clip planes, the box.
#[doc(alias = "func_8010FBD4")]
pub fn free_camera<W: CameraState + CameraWorld + PlayerWorld>(world: &mut W, camera: CameraRef) { todo!() }

/// F4 [fixed]. A frame of the camera: the mode's update (`DYNAMIC`:
/// `dynamic::update_dynamic_camera`; `FIXED`, `POD`: the leaf's update with
/// the camera) unless neither `runs` nor `updating_now` is set; then the
/// view's pose through the shakes (`shakes::apply_shakes`) back into the
/// view; then the underwater update (`update_underwater`).
#[doc(alias = "func_8010FC38")]
pub fn update_camera<W: CameraState + CameraWorld + ViewWorld + SceneWorld + SpatialWorld + UnderwaterWorld>(world: &mut W, camera: CameraRef) { todo!() }

/// F5 [fixed]. `update_camera` with `updating_now` set around it.
/// `func_8010FD88` is the same call [D: K&R, the camera passes through;
/// merged, PORTING_GUIDE §6.7].
#[doc(alias = "func_8010FD08")]
#[doc(alias = "func_8010FD88")]
pub fn update_camera_now<W: CameraState + CameraWorld + ViewWorld + SceneWorld + SpatialWorld + UnderwaterWorld>(world: &mut W, camera: CameraRef) { todo!() }

/// F6 [fixed]. The underwater tint when the camera has the state and its
/// slot's view is shown (`views::view_is_shown` with the camera's player).
#[doc(alias = "func_8010FAEC")]
pub fn draw_camera_effect<W: CameraState + crate::standins::GfxWorld + UnderwaterWorld>(world: &mut W, list: &mut DisplayList, camera: CameraRef) { todo!() }

/// F7 [fixed]. Applies the queued request or the start placement for the
/// entrance: a request in the mode `DYNAMIC` (cleared in any mode) places
/// or turns the dynamic camera and updates now; else the start
/// (`CameraWorld::find_camera_start`, which writes `Cameras::start_position`
/// and `start_rotation`) is applied to the view (position, rotation,
/// rebuild) and to the dynamic camera, or, when there is none, the dynamic
/// camera is reset from the player (`dynamic::reset_from_player`) and
/// updated now. [D: the turn's yaw is handed on as the word it is stored as;
/// the same register.]
#[doc(alias = "func_8010FE34")]
pub fn start_camera<W: CameraState + CameraWorld + ViewWorld + PlayerWorld + SceneWorld + SpatialWorld + UnderwaterWorld>(world: &mut W, camera: CameraRef, entrance: i32) { todo!() }

/// F8 [fixed]. The clip planes of a frame (`ClipPlanes::update`), then the
/// view's clip range from them.
#[doc(alias = "func_80110164")]
pub fn update_clip_planes<W: CameraState + CameraWorld + ViewWorld + SceneWorld + CollisionWorld + PlayerWorld + MarkerAccess + RenderEffectsWorld + SpatialWorld>(world: &mut W, camera: CameraRef) { todo!() }

/// F9 [fixed]. Copies a camera into another (the 2-player duo): the view,
/// and, when the target has a dynamic camera, the source's pose and the
/// components (`dynamic::copy_components`). Nothing when both are the same.
#[doc(alias = "func_801100E4")]
pub fn copy_camera<W: CameraState + ViewWorld>(world: &mut W, to: CameraRef, from: CameraRef) { todo!() }

/// F10 [fixed; P2-44, Q-4dL1-20]. Whether the camera has a pod (the
/// original's `_ncpod_entrypoint_2` call, the pod's state, is dropped,
/// D-20: the leaves read `Camera::pod`). Kept for the adapter and wave 5.
/// [D: the second parameter is overwritten before it is read; not a
/// parameter.]
#[doc(alias = "func_80110024")]
pub fn has_pod<W: CameraState>(world: &W, camera: CameraRef) -> bool { todo!() }

// `func_80110068` (the defrag of the camera and its blocks) is dropped (D-20).

// =================================================================== camera: state methods

impl Camera {
    /// F11 [fixed]. The mode. `func_8010FFA8` is a copy [merged].
    #[doc(alias = "func_8010FAE4")]
    #[doc(alias = "func_8010FFA8")]
    pub fn mode(&self) -> ControllerMode { todo!() }

    /// F12 [fixed]. The clip planes' near override (`ClipPlanes::set_near_override`).
    #[doc(alias = "func_8010FD38")]
    pub fn set_near_override(&mut self, near: f32) { todo!() }

    /// F13 [fixed]. The one-frame near override (`ClipPlanes::set_near_once`).
    #[doc(alias = "func_8010FD60")]
    pub fn set_near_once(&mut self, near: f32) { todo!() }

    /// F14 [fixed]. Queues a placement (code `Place`, the two vectors).
    #[doc(alias = "func_8010FDA8")]
    pub fn queue_place(&mut self, position: &Vec3, rotation: &Vec3) { todo!() }

    /// F15 [fixed]. Queues a turn (code `Turn`, the yaw).
    #[doc(alias = "func_8010FDEC")]
    pub fn queue_turn(&mut self, yaw: f32) { todo!() }

    /// F16 [fixed]. `runs` = `next` is `WorldState::PLAYING` [D: the first
    /// argument passes through unread].
    #[doc(alias = "func_8010FE00")]
    pub fn set_runs(&mut self, next: crate::iface::types::WorldState) { todo!() }

    /// F17 [fixed]. The view.
    #[doc(alias = "func_8010FF80")]
    pub fn view(&self) -> ViewHandle { todo!() }

    /// F18 [fixed]. The clip planes' near and far plane [D: K&R, the two
    /// out-pointers pass through; O6: returned].
    #[doc(alias = "func_8010FF88")]
    pub fn near_and_far(&self) -> (f32, f32) { todo!() }

    /// F19 [fixed]. `updating_now` as the byte.
    #[doc(alias = "func_8010FFD0")]
    pub fn updating_now(&self) -> u8 { todo!() }
    pub fn is_updating_now(&self) -> bool { todo!() }

    /// F20 [fixed]. Whether the camera is under water: the state's flag,
    /// false without the state.
    #[doc(alias = "func_8010FFD8")]
    pub fn is_submerged(&self) -> bool { todo!() }

    /// F21 [fixed]. The dynamic camera [O4].
    #[doc(alias = "func_80110014")]
    pub fn dynamic(&self) -> Option<&DynamicCamera> { todo!() }
    pub fn dynamic_mut(&mut self) -> Option<&mut DynamicCamera> { todo!() }

    /// F22 [fixed]. The fixed view [O4; P4-06].
    #[doc(alias = "func_8011001C")]
    pub fn fixed(&self) -> Option<&FixedView> { todo!() }

    /// F23 [fixed]. The clip planes.
    #[doc(alias = "func_80110060")]
    pub fn clip_planes_mut(&mut self) -> &mut ClipPlanes { todo!() }
}

/// F24 [fixed]. Sets the view's pose (`ViewWorld::set_view_pose`) [D: K&R,
/// the two vectors pass through].
#[doc(alias = "func_8010FE14")]
pub fn set_camera_pose<W: CameraState + ViewWorld>(world: &mut W, camera: CameraRef, position: &Vec3, rotation: &Vec3) { todo!() }

/// F25 [fixed]. The view's pose [D: K&R, the out-pointers pass through;
/// O6: returned].
#[doc(alias = "func_8010FFB0")]
pub fn camera_pose<W: CameraState + ViewWorld>(world: &mut W, camera: CameraRef) -> (Vec3, Vec3) { todo!() }

// =================================================================== underwater (1EEE770)

/// T5 [fixed]. ROM content (`D_80124A50`, `D_80124A58`): the maps of the
/// tint table, and the maps without the effect; loaded by `bt_game` (R-1.10).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct UnderwaterTables {
    /// The first byte of each tint entry, up to the terminating 0 entry.
    pub tint_maps: Vec<u8>,
    /// The maps that turn the effect off, up to the terminating 0.
    pub excluded_maps: Vec<i16>,
}

impl UnderwaterTables {
    /// F26 [fixed]. The index of the map's tint entry: the first entry whose
    /// map byte equals `map`, else the index of the terminator.
    #[doc(alias = "func_80114E80")]
    pub fn tint_index(&self, map: MapId) -> i32 { todo!() }
}

/// F27 [fixed]. A new underwater state of a camera: the camera, the map's
/// tint index, not submerged, not wobbled, enabled unless the current map
/// (as an `s16`) is excluded, phase 0. [The depth is not set: the original's
/// block is not cleared; it is written before every read (C5).]
#[doc(alias = "func_80115118")]
pub fn create_underwater<W: CameraState + ManagerWorld>(world: &mut W, camera: CameraRef) -> UnderwaterView { todo!() }

/// F28 [fixed]. A frame of the underwater state: from the view's position,
/// with the section's water height (`SceneWorld::section_value_at`) a
/// short ray up to it or else a long ray up, through `map_segment_hit`
/// with the material mask; submerged when the camera is under the surface;
/// then, when submerged, the depth and the wobble
/// (`UnderwaterWorld::wobble_underwater`).
#[doc(alias = "func_801151C4")]
pub fn update_underwater<W: CameraState + ViewWorld + SceneWorld + SpatialWorld + UnderwaterWorld>(world: &mut W, camera: CameraRef) { todo!() }

/// F29 [fixed]. The submerged flag (`UnderwaterView::submerged`), read by
/// `Camera::is_submerged`.
#[doc(alias = "func_801150F0")]
pub fn underwater_submerged(view: &UnderwaterView) -> bool { todo!() }

// `func_801150F8` (the free) is the drop of the `Option` [D-20];
// `func_80115324` (defrag) is dropped.

// =================================================================== clip planes (1EED8E0)

/// The number of probe records: six directions in a ring and the stored
/// triangle's.
pub const PROBE_COUNT: usize = 7;
/// The ring's length: the record after it holds the stored triangle.
pub const PROBE_RING: usize = 6;

/// T6 [fixed]. The clip planes of a camera (`heap_alloc` by `func_80114BD4`,
/// 0x9C bytes) [D-20: inline in `Camera`].
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ClipPlanes {
    /// +0x00: the next ring record (0 to 5).
    pub ring_position: i16,
    /// +0x02: every hit so far is a wall of water or a wall [O1].
    pub near_wall: bool,
    /// +0x03: a triangle is stored this frame [O1].
    pub has_triangle: bool,
    /// +0x04: the override lasts one frame [O1].
    pub override_once: bool,
    /// +0x08: the near plane's override; 0 is none.
    pub near_override: f32,
    /// +0x0C, +0x10.
    pub near: f32,
    pub far: f32,
    /// +0x14: the stored triangle's vertices, +0x38 its flags, +0x3C its
    /// normal (`store_triangle`).
    pub triangle: [Vec3; 3],
    pub triangle_flags: SurfaceFlags,
    pub triangle_normal: Vec3,
    /// +0x48: the probe records, 12 bytes each.
    pub probes: [ProbeRecord; PROBE_COUNT],
}

/// T7 [fixed]. A probe's record.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ProbeRecord {
    /// +0: the surface's flags, 0 for no hit.
    pub flags: SurfaceFlags,
    /// +4: the distance, -1 for no hit.
    pub distance: f32,
    /// +8: [O1: stored 0/1, tested].
    pub valid: bool,
}

impl ClipPlanes {
    /// F30 [fixed]. The cleared state (ring 0, flags clear, no override,
    /// every record empty). [D: the original has no return statement; the
    /// block's address stays in `$v0`, which the caller stores. The near,
    /// far and triangle are not set: written before every read (C5).]
    #[doc(alias = "func_80114BD4")]
    pub fn new() -> Self { todo!() }

    /// F31 [fixed]. The nearest valid record, `None` (-1) if none; the first
    /// of equal distances.
    #[doc(alias = "func_80113FF0")]
    pub fn nearest_probe(&self) -> Option<usize> { todo!() }

    /// F32 [fixed]. The near and far plane [O6: returned].
    #[doc(alias = "func_80114C9C")]
    pub fn near_and_far(&self) -> (f32, f32) { todo!() }

    /// F33 [fixed]. A lasting near override (clears `override_once`).
    #[doc(alias = "func_80114CB0")]
    pub fn set_near_override(&mut self, near: f32) { todo!() }

    /// F34 [fixed]. A near override for one frame.
    #[doc(alias = "func_80114CC0")]
    pub fn set_near_once(&mut self, near: f32) { todo!() }

    /// F35 [fixed]. Stores a triangle the camera's collision hit (vertices,
    /// flags, normal; `has_triangle`) unless its flags have bit 18.
    #[doc(alias = "func_80114CF4")]
    pub fn store_triangle(&mut self, vertices: &[Vec3; 3], flags: SurfaceFlags, normal: &Vec3) { todo!() }
}

/// F36 [fixed]. The probe's end point: the view's edge ray `direction - 1`,
/// or its forward vector for 0, scaled to `length` [O6: returned].
#[doc(alias = "func_8011413C")]
pub fn probe_end<W: ViewWorld>(world: &mut W, view: ViewHandle, length: f32, direction: i32) -> Vec3 { todo!() }

/// F37 [fixed]. One probe of a frame: the stored triangle's record (when the
/// view looks at it at less than a threshold), the ring record from a
/// segment through the collision world with `skip`, the ring's step, the
/// near-wall flag from the records; returns the nearest record. With
/// `trace` false only the last step [D: the original's bare `return`; the
/// nearest record's index stays in `$v0`]. No caller passes false.
#[doc(alias = "func_80114184")]
pub fn probe<W: ViewWorld + CollisionWorld>(world: &mut W, clip: &mut ClipPlanes, view: ViewHandle, length: f32, trace: bool, skip: SurfaceFlags) -> Option<usize> { todo!() }

/// F38 [fixed]. Lowers `nearest` to a visible sphere's distance along the
/// view; returns whether it did.
#[doc(alias = "func_801143A4")]
pub fn lower_to_sphere<W: ViewWorld>(world: &mut W, view: ViewHandle, centre: &Vec3, radius: f32, nearest: &mut f32) -> bool { todo!() }

/// F39 [fixed]. The radius factor of another player's target: one value for
/// the main player's one transformation, another otherwise [D: the caller
/// passes the slot, not read].
#[doc(alias = "func_80114444")]
pub fn target_radius_factor<W: PlayerWorld>(world: &mut W) -> f32 { todo!() }

/// F40 [fixed]. Lowers `nearest` for every player in use, present, visible
/// and drawn (`dynamic::DynamicCamera::target_sphere` of its camera) [the
/// in-use test is made twice, as the original].
#[doc(alias = "func_8011447C")]
pub fn lower_to_players<W: CameraState + ViewWorld + PlayerWorld>(world: &mut W, view: ViewHandle, nearest: &mut f32) -> bool { todo!() }

/// F41 [fixed]. Lowers `nearest` for the marker actors of the cubes around
/// `position` (the bits and the marker's two halfwords tested, the actor's
/// two bits, the bounds times a factor); stops at a negative distance (set
/// to 0); a minimum of 25 when any was found.
#[doc(alias = "func_8011458C")]
pub fn lower_to_markers<W: ViewWorld + SpatialWorld + MarkerAccess>(world: &mut W, view: ViewHandle, position: &Vec3, nearest: &mut f32) -> bool { todo!() }

/// F42 [fixed]. The near plane from the walls (a probe with the wall mask),
/// the other players, the marker actors and the main transition, with a
/// minimum of 25 near a wall and 10 otherwise.
#[doc(alias = "func_80114774")]
pub fn near_from_surroundings<W: CameraState + ViewWorld + CollisionWorld + PlayerWorld + SpatialWorld + MarkerAccess + RenderEffectsWorld>(world: &mut W, clip: &mut ClipPlanes, view: ViewHandle, position: &Vec3) -> f32 { todo!() }

/// F43 [fixed]. The planes of a frame: the far plane from the play bounds
/// (with the mirror's reflection) seen from the view, clamped; the near
/// plane from it, the override or the surroundings; both scaled by the
/// pane's zoom; the one-frame override cleared; `has_triangle` cleared.
/// [The clip planes are taken out of the camera for the call and put back
/// (C6).]
#[doc(alias = "func_8011490C")]
pub fn update_planes<W: CameraState + ViewWorld + SceneWorld + CollisionWorld + PlayerWorld + SpatialWorld + MarkerAccess + RenderEffectsWorld>(world: &mut W, camera: CameraRef) { todo!() }

// `func_80114C7C` (the free) is the drop [D-20]; `func_80114CD4` (defrag) is dropped.
```
