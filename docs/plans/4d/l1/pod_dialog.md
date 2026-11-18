# Plan: bt_game::subsystems::camera::pod::dialog (from overlays/nc/pod/dialog.c, decomp dd255b2)

Group L1, unit 7 of 8. Progress note and group questions: `modes.md`;
the pod: `pod.md`.

## 1. Summary

The conversation camera frames two participants (A, usually the player,
and B, the speaker), each given by the callers as a box (top, width,
depth, bottom), a position and a rotation. A shot (0 to 9: the current
view, side-on of A or B, close-ups, over the shoulder, pulled back, a
database node; 7 leaves) fixes the camera's position and focus; the
position is refined until both boxes sit centred and inside the screen;
lines of sight and the path are tested against the map, and a failing
shot is replaced by another. The camera then moves along a ten-point arc
(glide, cut or slow) and hands each frame's pose to the pod.

Shape: one record (S1) with the participants as an array of two (T4),
the path and its rotations and look points as arrays of ten (the C's
interleaved offsets are the adapter's). Pure geometry (projection,
bounds, interpolation, sphere clearance) are free functions without the
world; the shot functions that touch only the record are methods; the
functions that call the world or send events take `(world, camera)`
(pod I1). The framing steps' offsets are ROM content (T5).

## 2. Contract (ids C)

| Id | Original (callers) | Reads / writes | Calls | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `_2` (pod F24) | w all but the participants' boxes' padding | – | none | – | none | – | handle (D-20) | – |
| C2 | `func_80800000`, `func_8080008C`, `func_80800698`, `func_808006D4` (C5, C6, C8) | r participants, shot; w `mirrored` | bt_core `yaw_between`, `angle_difference` | none | – | none | participant 0/1 (literals) | – | – |
| C3 | `func_80800128`, `func_80800584`, `func_80800710`, `func_80800A98`, `func_80800B28`, `func_80800D10` (C5) | r participants, steps table; rw the shot's position (`path[9]`) | `pane_rect(0)`; bt_core matrix and vector helpers, `tan_degrees` | **`func_80800128`'s products when a corner lies in the camera's plane (z 0 and x or y 0: 0 × ∞, invalid operation)**, after C5's store of `state` | rect words as given | the centre's float to `i32` | steps 0 to 6 (literals); rect: top and bottom replaced by literals | the table from `DialogFramingSteps` | `func_80800128`'s result (no reader: G1) |
| C4 | `func_8080189C`, `func_80801A30`, `func_80801AC0`, `func_80801B98` (C5) | rw path, rotations, look points | bt_core `normalize_degrees`, `remap`, `distance`, the polar and angle helpers, `unwrap_keyframe_angles` | none | – | none | – | – | – |
| C5 | `func_80800338` (C7, C8, C10, itself) | w `state` first; state `Moving`: side (unless forced), speed 0, progress by movement, C9, C3 (shots other than 0/1), C4, line and path checks, then shot and movement changes with recursion | C9, C3, C4, C6; pod F21 (0xAC with the dialog as reply; then 0x58) | C3's | – | none | state 1/2 (literals) | – | – |
| C6 | `func_808013C0`, `func_80801504` (C5) | r aim points, path | `map_ray_hit(from, to, 0x860020, 30)` both ways per framed participant; nine segments | none | – | none | – | – | – |
| C7 | `func_80801058`, `_1` (pod F25) | r `rebuild_pending`, `state` | C5, C10 | as C5 | – | none | – | – | – |
| C8 | `func_808012A0`, `func_80801310`, `func_808017F4` (C5, C11) | w start pose, start look point, `path[0]`, `path_rotations[0]` and `[9]` | pod `player`; `in_climb_state`, `in_first_person_class`; unit 4 `player_camera_pose` or root `camera_pose(camera_of(player))`; C9 | none | – | none | – | – | – |
| C9 | `func_808023B4`, `func_80801DB8`, `func_80801E78`, `func_80801F88`, `func_80802048`, `func_8080230C` (C8) | rw `path[9]`, focus, look point (shot 8), start look point | shot 9: root `select_node(node)`, unit 5 `node_position`, `node_rotation`; bt_core helpers, `ray_hits_sphere` | none | `node` the byte | none | shots −1 to 9; others: only the clearance | – | the rotation read for shot 9 into a local (never used) |
| C10 | `func_808015CC` (C7) | r movement, progress, speed; w speed, progress, view pose | bt_core `remap`, `delta`, `parameter_after_arc_length` (closure: `catmull_rom_derivative`), `catmull_rom_position`; pod F21 (0x58); C5; pod `set_pose`, `set_field_of_view(40)` | **V7: a movement outside 0 to 2 reads two undefined locals** (asm: stack slots) | – | none | movement from callers' modes: data-driven (the dialog texts' camera codes, ROM; walked: 0 and 1 only, §9 V7); L3 passes 100 in a function without caller | – | – |
| C11 | `_4` to `_8` (pod F38 to F41; `su/mole` for `_8`) | `_4`: box per value changed by more than 10, radius, `moved`; `_5`: position if farther than 10, `moved`; `_6` rotation; `_7` side; `_8` node, returns 5 | `_5`: bt_core `within_distance` | V8: participant outside 0/1 | `_8` node as `u8` | `as u8` | participants 0/1 (all callers, grep); side −1, 0, 1 | – | – |
| C12 | `_9` (pod F37) | w `moved` 0, shot, movement; `rebuild_pending` | C8's F17 on the first shot; `main_player_send_interrupt_with_value(100, mode << 16 | shot)`; for shot 0 with mode 1 or shot 7: pod F21 (0x58), C5 (`Holding`) unless 4 | none | shot stored as `s8`, mode as `u8` | the shift (`wrapping_shl`) and the stores (`as i8`, `as u8`) | shots from L3's codes and wave 5; modes 0, 1, 100 | – | – |
| C13 | `_10`, `_11` (`bs/firstp`; L3) | – | – | none | – | none | query 0, 1; packed: shot low, mode high | – | – |

**Exceptions.** O6: F8 returns the bounds pair (the C writes two
caller arrays); F3 returns the screen point with its flag (the C writes
an out array); F16 returns the pose (two out-pointers, its callers'
fields). O7: C5 stores `state` before anything that can stop (C3's
invalid operation): kept. **O9 stopping input:** a box corner of a
framed participant exactly in the camera's plane with x or y 0 in camera
space (a participant whose box encloses the camera's position on a
symmetric axis).

## 3. State

| Original | Class | Becomes |
|---|---|---|
| the block (0x21C) | game state | `DialogCamera` (S1) in `PodCamera::Dialog` |
| `D_80802A40` (8 offsets) | initialised data | `DialogFramingSteps` (T5), ROM content in the leaves' tables (`Cameras::leaf_tables`, R-field demand) |
| the locals of the framing loop | scratch | locals |

## 4. Types and 5. Functions

```rust
//! Unit 7 (`pod_dialog.md`): `bt_game::subsystems::camera::pod::dialog`,
//! the pod's conversation camera (`overlays/nc/pod/dialog.c`).

use super::{CameraStep, PodWorld};
use crate::g3::camera::CameraRef;
use crate::g3::iface::types::PlayerSlot;
use bt_core::math::vec3::Vec3;

/// T1. The shot (+0x211, `s8`) [O2: the value as the callers give it, its
/// low byte stored; L3's shot codes and wave 5's literals; the named ones
/// have cases].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DialogShot(pub i8);

impl DialogShot {
    pub const NONE: Self = Self(-1);
    pub const CURRENT_VIEW: Self = Self(0);
    pub const CURRENT_VIEW_AGAIN: Self = Self(1);
    pub const SIDE_ON_A: Self = Self(2);
    pub const CLOSE_UP_A: Self = Self(3);
    pub const OVER_THE_SHOULDER: Self = Self(4);
    pub const CLOSE_UP_B: Self = Self(5);
    pub const SIDE_ON_B: Self = Self(6);
    pub const LEAVE: Self = Self(7);
    pub const PULLED_BACK: Self = Self(8);
    pub const NODE: Self = Self(9);
}

/// T2. How the camera moves to a new shot (+0x213, the low byte of the
/// caller's mode) [O2: 0, 1, 2 have speeds; another value reads the
/// speeds' undefined locals, row V7].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DialogMove(pub u8);

impl DialogMove {
    pub const GLIDE: Self = Self(0);
    pub const CUT: Self = Self(1);
    pub const SLOW: Self = Self(2);
}

/// T3. The state (+0x210) [O5: closed set, the literals 1 and 2].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DialogState {
    Holding = 1,
    Moving = 2,
}

/// T4. One participant: the box, its radius, position and rotation
/// (A: +0x00, +0x20, +0x28, +0x40; B: +0x10, +0x24, +0x34, +0x4C).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Participant {
    /// Top, width, depth, bottom (the caller's four floats).
    pub bounds: [f32; 4],
    /// The larger of width and depth, set with a changed box.
    pub radius: f32,
    pub position: Vec3,
    pub rotation: Vec3,
}

/// T5. ROM content (R-1.10): the eight camera offsets of the framing steps
/// (`D_80802A40`), loaded with the leaves' tables (R-field demand on 4b-3).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DialogFramingSteps(pub [Vec3; 8]);

/// T6. A screen rectangle (left, top, right, bottom), `pane_rect`'s four
/// words.
pub type ScreenRect = [i32; 4];

/// S1. The dialog camera (0x21C bytes).
#[derive(Debug)]
pub struct DialogCamera {
    /// A and B.
    pub participants: [Participant; 2],
    /// +0x58: the camera path; the last point is the shot's position.
    pub path: [Vec3; 10],
    /// +0xD0: the rotations along it; the last is the shot's.
    pub path_rotations: [Vec3; 10],
    /// +0x148: the point the shot frames.
    pub focus: Vec3,
    /// +0x154.
    pub speed: f32,
    /// +0x158, +0x164: the camera's pose when the shot starts.
    pub start_position: Vec3,
    pub start_rotation: Vec3,
    /// +0x170, +0x17C: the pose handed to the pod.
    pub view_position: Vec3,
    pub view_rotation: Vec3,
    /// +0x188: the look points along the path.
    pub look_points: [Vec3; 10],
    /// +0x200: the first look point.
    pub start_look_point: Vec3,
    /// +0x20C: 0 to 1 along the path.
    pub progress: f32,
    /// +0x210.
    pub state: DialogState,
    /// +0x211.
    pub shot: DialogShot,
    /// +0x212, +0x214 to +0x217 [O1: 0/1 flag bytes, only tested].
    pub rebuild_pending: u8,
    /// +0x213.
    pub movement: DialogMove,
    pub mirrored: u8,
    pub side_forced: u8,
    pub moved: u8,
    /// Never set but at the creation: the zoom-in pass always runs.
    pub skip_zoom_in: u8,
    /// +0x218: shot 9's node [O2: the low byte of the caller's int].
    pub node: u8,
}

impl DialogCamera {
    /// F15. `ncpoddialog_entrypoint_0` (dereference) and `_3` (free) are
    /// dropped (D-20).
    #[doc(alias = "ncpoddialog_entrypoint_2")]
    pub fn new() -> Self { todo!() }
    /// F1. A participant's aim point (its position raised into its box).
    #[doc(alias = "func_80800000_ncpoddialog")]
    pub fn aim_point(&self, participant: usize) -> Vec3 { todo!() }
    /// F2. The side the shots mirror to, from where B stands seen from A.
    #[doc(alias = "func_8080008C_ncpoddialog")]
    pub fn choose_side(&mut self) { todo!() }
    /// F6, F7. Whether the shot frames B, A.
    #[doc(alias = "func_80800698_ncpoddialog")]
    pub fn frames_b(&self) -> bool { todo!() }
    #[doc(alias = "func_808006D4_ncpoddialog")]
    pub fn frames_a(&self) -> bool { todo!() }
    /// F8. The screen bounds of the framed boxes' corners seen from a pose
    /// [the C's unused sixth parameter dropped].
    #[doc(alias = "func_80800710_ncpoddialog")]
    pub fn project_boxes(&self, position: &Vec3, rotation: &Vec3, rect: &ScreenRect) -> ([f32; 2], [f32; 2]) { todo!() }
    /// F10. Moves the pose by step `step` and measures; false for steps 5
    /// and 6 when the bounds come within the margin.
    #[doc(alias = "func_80800B28_ncpoddialog")]
    pub fn framing_step(&self, steps: &DialogFramingSteps, position: &mut Vec3, rotation: &Vec3, rect: &ScreenRect, step: usize, centre: &mut [f32; 2], size: &mut [f32; 2]) -> bool { todo!() }
    /// F26. The path, the look points and the rotations between its ends.
    #[doc(alias = "func_80801B98_ncpoddialog")]
    pub fn build_path(&mut self) { todo!() }
    /// F27, F28, F29. The shots' positions.
    #[doc(alias = "func_80801DB8_ncpoddialog")]
    pub fn close_up(&mut self, participant: usize, angle: f32) { todo!() }
    #[doc(alias = "func_80801E78_ncpoddialog")]
    pub fn side_on(&mut self, participant: usize, flip: bool) { todo!() }
    #[doc(alias = "func_80801F88_ncpoddialog")]
    pub fn over_the_shoulder(&mut self, angle_offset: f32) { todo!() }
    /// F31. The sphere clearances the shot needs.
    #[doc(alias = "func_8080230C_ncpoddialog")]
    pub fn apply_clearance(&mut self) { todo!() }
    /// F33 to F37 (the entries of the pod's F38 to F41 and wave 5's
    /// `_8`). A participant outside 0 and 1 panics (row V8).
    #[doc(alias = "ncpoddialog_entrypoint_4")]
    pub fn set_participant_box(&mut self, participant: i32, bounds: &[f32; 4]) { todo!() }
    #[doc(alias = "ncpoddialog_entrypoint_5")]
    pub fn set_participant_position(&mut self, participant: i32, position: &Vec3) { todo!() }
    #[doc(alias = "ncpoddialog_entrypoint_6")]
    pub fn set_participant_rotation(&mut self, participant: i32, rotation: &Vec3) { todo!() }
    #[doc(alias = "ncpoddialog_entrypoint_7")]
    pub fn set_side(&mut self, side: i32) { todo!() }
    /// Returns 5 (`CameraStep::ANSWERED`) to its caller's message hook.
    #[doc(alias = "ncpoddialog_entrypoint_8")]
    pub fn set_node(&mut self, node: i32) -> CameraStep { todo!() }
}

/// F3. A point on the screen at the dialog's fixed field of view; the
/// result is true only on the rectangle's left edge (G1).
#[doc(alias = "func_80800128_ncpoddialog")]
pub fn project_point(point: &Vec3, position: &Vec3, rotation: &Vec3, rect: &ScreenRect) -> ([f32; 2], bool) { todo!() }
/// F5. Grows the bounds by a projected point: 2 first point, 1 grown, 0
/// not [the unused sixth parameter dropped].
#[doc(alias = "func_80800584_ncpoddialog")]
pub fn grow_screen_bounds(point: &Vec3, bounds_min: &mut [f32; 2], bounds_max: &mut [f32; 2], position: &Vec3, rotation: &Vec3, has_bounds: &mut bool, rect: &ScreenRect) -> i32 { todo!() }
/// F9. A position moved by an offset turned by a rotation.
#[doc(alias = "func_80800A98_ncpoddialog")]
pub fn offset_by_rotation(position: &mut Vec3, rotation: &Vec3, offset: &Vec3) { todo!() }
/// F23, F24, F25. Entries 1 to 8 between the ends (angles the short way
/// round; values; arc points).
#[doc(alias = "func_8080189C_ncpoddialog")]
pub fn interpolate_angles(angles: &mut [f32; 10]) { todo!() }
#[doc(alias = "func_80801A30_ncpoddialog")]
pub fn interpolate_values(values: &mut [f32; 10]) { todo!() }
#[doc(alias = "func_80801AC0_ncpoddialog")]
pub fn place_arc_points(path: &mut [Vec3; 10], angles: &[f32; 10], distances: &[f32; 10], centre: &Vec3) { todo!() }
/// F30. Swings the camera round a sphere between it and the focus.
#[doc(alias = "func_80802048_ncpoddialog")]
pub fn clear_sphere(focus: &Vec3, position: &mut Vec3, centre: &Vec3, radius: f32) { todo!() }
/// F39, F40. Shot queries [D: `_10` returns nothing in C; `_11`'s result
/// passes in `$v0`, read by `bs/firstp`].
#[doc(alias = "ncpoddialog_entrypoint_10")]
pub fn shot_is_close_up(packed: u32) -> bool { todo!() }
#[doc(alias = "ncpoddialog_entrypoint_11")]
pub fn shot_matches(shot: i32, mode: i32, query: i32) -> bool { todo!() }

/// The camera's dialog camera; panics when the pod has none (rows V1, V3).
pub fn dialog_camera_mut<W: PodWorld>(world: &mut W, camera: CameraRef) -> &mut DialogCamera { todo!() }

/// F4. The state; `Moving` rebuilds the shot, checks the line of sight and
/// the path, and may change the shot and rebuild again (recursion).
#[doc(alias = "func_80800338_ncpoddialog")]
pub fn set_dialog_state<W: PodWorld>(world: &mut W, camera: CameraRef, state: DialogState) -> CameraStep { todo!() }
/// F11. Centres and zooms the shot's position in up to ten steps a pass.
#[doc(alias = "func_80800D10_ncpoddialog")]
pub fn refine_framing<W: PodWorld>(world: &mut W, camera: CameraRef) { todo!() }
/// F12.
#[doc(alias = "func_80801058_ncpoddialog")]
pub fn rebuild_if_pending<W: PodWorld>(world: &mut W, camera: CameraRef) -> CameraStep { todo!() }
/// F14. The frame (pod F25).
#[doc(alias = "ncpoddialog_entrypoint_1")]
pub fn update_dialog_camera<W: PodWorld>(world: &mut W, camera: CameraRef) -> CameraStep { todo!() }
/// F16. The pose of the player's camera (the player camera's for first
/// person and climbing) [D: declared `int`, returns nothing; no reader].
#[doc(alias = "func_808012A0_ncpoddialog")]
pub fn read_camera_pose<W: PodWorld>(world: &mut W, player: PlayerSlot) -> (Vec3, Vec3) { todo!() }
/// F17. The start pose and the first look point.
#[doc(alias = "func_80801310_ncpoddialog")]
pub fn set_start_pose<W: PodWorld>(world: &mut W, camera: CameraRef) { todo!() }
/// F19, F20. Map rays from the shot's position to the framed aim points;
/// along the path.
#[doc(alias = "func_808013C0_ncpoddialog")]
pub fn has_line_of_sight<W: PodWorld>(world: &mut W, camera: CameraRef) -> bool { todo!() }
#[doc(alias = "func_80801504_ncpoddialog")]
pub fn path_is_clear<W: PodWorld>(world: &mut W, camera: CameraRef) -> bool { todo!() }
/// F21. One frame along the path; at its end event 0x58 and `Holding`.
/// Returns 0 or 4.
#[doc(alias = "func_808015CC_ncpoddialog")]
pub fn move_along_path<W: PodWorld>(world: &mut W, camera: CameraRef) -> CameraStep { todo!() }
/// F22. The shot's position and focus, the path's start from the camera.
#[doc(alias = "func_808017F4_ncpoddialog")]
pub fn set_up_shot<W: PodWorld>(world: &mut W, camera: CameraRef) { todo!() }
/// F32. The position and focus by shot (shot 9 from the node database).
#[doc(alias = "func_808023B4_ncpoddialog")]
pub fn compute_shot<W: PodWorld>(world: &mut W, camera: CameraRef) { todo!() }
/// F38. A new shot and movement; tells the main player (interrupt 100).
/// [D: calls F17 without arguments; the dialog and the camera pass in
/// `$a0`/`$a1`.]
#[doc(alias = "ncpoddialog_entrypoint_9")]
pub fn set_shot<W: PodWorld>(world: &mut W, camera: CameraRef, shot: i32, mode: i32) { todo!() }
```

| Id | Original(s) | Rust item | Kind | Contract row | fixed/preferred |
|---|---|---|---|---|---|
| – | `ncpoddialog_entrypoint_0`, `_3` | – | dropped (D-20) | C1 | fixed |
| F15 | `ncpoddialog_entrypoint_2` | `DialogCamera::new` | ported | C1 | fixed |
| F1, F2, F6, F7 | `func_80800000`, `func_8080008C`, `func_80800698`, `func_808006D4` | `aim_point`, `choose_side`, `frames_b`, `frames_a` | ported | C2 | fixed |
| F3, F5, F8, F9, F10 | `func_80800128`, `func_80800584`, `func_80800710`, `func_80800A98`, `func_80800B28` | `project_point`, `grow_screen_bounds`, `project_boxes`, `offset_by_rotation`, `framing_step` | ported | C3 | fixed |
| F11 | `func_80800D10` | `refine_framing` | ported | C3 | fixed |
| F4 | `func_80800338` | `set_dialog_state` | ported | C5 | fixed |
| F12, F14 | `func_80801058`, `ncpoddialog_entrypoint_1` | `rebuild_if_pending`, `update_dialog_camera` | ported | C7 | fixed |
| F16, F17, F22 | `func_808012A0`, `func_80801310`, `func_808017F4` | `read_camera_pose`, `set_start_pose`, `set_up_shot` | ported | C8 | fixed |
| F19, F20 | `func_808013C0`, `func_80801504` | `has_line_of_sight`, `path_is_clear` | ported | C6 | fixed |
| F21 | `func_808015CC` | `move_along_path` | ported | C10 | fixed |
| F23 to F26 | `func_8080189C`, `func_80801A30`, `func_80801AC0`, `func_80801B98` | `interpolate_angles`, `interpolate_values`, `place_arc_points`, `build_path` | ported | C4 | fixed |
| F27 to F32 | `func_80801DB8`, `func_80801E78`, `func_80801F88`, `func_80802048`, `func_8080230C`, `func_808023B4` | `close_up`, `side_on`, `over_the_shoulder`, `clear_sphere`, `apply_clearance`, `compute_shot` | ported | C9 | fixed |
| F33 to F37 | `ncpoddialog_entrypoint_4` to `_8` | `set_participant_box`, `_position`, `_rotation`, `set_side`, `set_node` | ported | C11 | fixed |
| F38 | `ncpoddialog_entrypoint_9` | `set_shot` | ported | C12 | fixed |
| F39, F40 | `ncpoddialog_entrypoint_10`, `_11` | `shot_is_close_up`, `shot_matches` | ported | C13 | fixed |
| – | (accessor) | `dialog_camera_mut` | helper (V1, V3) | – | preferred |

40 functions: 38 ported, 2 dropped. No merge (the two framed-participant
blocks of F8 and of F19 differ in what they read; one private helper each
for "one participant's box corners" and "one participant's ray pair").

## 6. The cut

`pod/dialog.rs`: record and methods, then pure geometry, then world
functions. F4 (about 70 lines of C, recursive): keep the recursion (at
most three levels: shot 8/9 change, movement change, shot 4/8 change;
each changes a byte the next level tests). F32 is a `match` over the
shot calling F27 to F29 and two inline cases (shots 0/1 and 8; shot 9
reads the node); the inline cases of 8 and 9 become private helpers.
F11's four centring loops: one private helper "repeat step k while the
centre is on one side, at most ten times".

## 7. Idioms

- **I1 (fixed). `func_80800B28` passes its `max` array as F8's `min`
  argument and back.** The names follow the use (F8 returns min, max);
  the port keeps which value lands where, not the C's local names.
- **I2 (fixed). G1.** `func_80800128` tests the left edge twice and never
  the right one; its result has no reader. Reproduced (defined, wrong).
- **I3 (fixed).** `func_808015CC` leaves `speed` unchanged between 0.15
  and 0.85 of the path (the last edge value carries).

## 8. Names

| Id | Original | Rust |
|---|---|---|
| N1 | `dialog` (pod) | `DialogCamera` (beside L3's conversation `camera`) |
| N2 | `unk211` | `shot` (`DialogShot`); 7 `LEAVE` (no set-up; `_9` ends the move) |
| N3 | `unk213` | `movement` (`DialogMove`): glide, cut, slow |
| N4 | +0x20/+0x24 ("weights") | `Participant::radius` (the larger of width and depth; F28's distance, F30's sphere) |
| N5 | +0x214, +0x215, +0x216, +0x217 | `mirrored`, `side_forced`, `moved`, `skip_zoom_in` |
| N6 | `PodPath`'s `out` (+0x188) | `look_points` |
| N7 | L3's `dialog_shot_matches`, `dialog_shot_is_close_up` | `shot_matches`, `shot_is_close_up` |

## 9. For the specification and the adapter

- **Layout:** boxes +0x00 (A) / +0x10 (B), radii +0x20/+0x24, positions
  +0x28/+0x34, rotations +0x40/+0x4C, path +0x58, rotations +0xD0, focus
  +0x148, speed +0x154, start pose +0x158/+0x164, view pose
  +0x170/+0x17C, look points +0x188, start look point +0x200, progress
  +0x20C, bytes +0x210 to +0x218, +0x219 to +0x21B padding.
- **Thresholds:** box values ±10 (9.99, 10, 10.01 apart) in F33; distance
  10 in F34; progress 0.15, 0.85, 1.0 (each ±1 ulp) in F21; the angle
  ±90 and 0 in F2; 178 in F23; radius × 0.75 against 5 and the 5
  iterations in F30; the margin 20 and step counts 10 in F10/F11; shots
  −1, 0 to 9, 10, −128 and the movements 0 to 2, 3, 100 in F38.
- **Stubs, in order:** `pane_rect`, `map_ray_hit` (hit / no hit per
  call), pod F21 (answers 3, 4, 5), the main player's interrupt, the
  player-state tests, `player_camera_pose`, `camera_pose`, the node
  getters, `delta`.
- **Panics (DEVIATIONS rows):** V7 "dialog camera: movement without
  speeds" (glitch candidate, Q-4dL1-32 (a)). The row states the walked
  domain (O5): the movement is data-driven (the dialog camera's variant
  from the camera codes of the dialog texts, ROM, and literal codes at
  `func_800C01A8`'s callers); the ROM walk of the case check (1,692
  dialog assets, 1,298 camera lines) finds no code from 50 to 99, so the
  movement is 0 or 1 in play; the only source of 100,
  `gcdialogcamera_entrypoint_2`, has no caller (`CASE_CHECKS_W4.md`,
  Q-4dL1-32);
  V8 "dialog camera: participant out of range" (the C writes into the
  next fields).
- **ROM content:** `DialogFramingSteps` read once at start-up with the
  leaves' tables.

## 10. Considered and rejected

- `[f32; 8]` boxes and parallel arrays as in the C: rejected, one
  `Participant` per side (the adapter maps the interleaving).
- A shot enum with data: rejected, shots are numbers from data (O2).

## 11. Open questions

- **Q-4dL1-32 (author).** V7: the speeds of a movement outside 0 to 2 are
  stack garbage (asm). Only L3's `gcdialogcamera_entrypoint_2` passes 100,
  and it has no caller. Options: (a) panic per the rule; (b) treat as
  `CUT`. Recommendation (a).
  **Answered (2026-11-18, P1-22):** (a): panic with the unique message of
  V7 and a DEVIATIONS row marked as a glitch candidate, stating the walked
  domain (the ROM's camera codes give 0 and 1 only; §9 V7).
- **Q-4dL1-33 (demand on 4b-3, R-field; see `modes.md`).** The table
  `DialogFramingSteps` joins the leaves' ROM tables in `Cameras`.
  **Answered (2026-11-18, P4-06):** 4b-3's plan takes
  `DialogFramingSteps` into `Cameras` (applied by the 4b-3 plan's editor).
- **Q-4dL1-34 (correction to the interface plan F3).** The pod's dialog
  entries are: `_9`/`_10`/`_11` participant box/position/rotation, `_7`
  shot and mode, `_12` side (L3's names "shot values/position/vector"
  read the participants as shots).
  **Answered (2026-11-18, P2-104):** L1's names hold (`pod.md` N7); L3
  renames its calls, and the interface's F3 rows are corrected.

## 12. Checks

- [x] C of all 40 functions read in full; each once in the table.
- [x] Contract complete; stop points (C3, C10) and wraps (C3, C11, C12).
- [x] Thresholds with bands; the node byte (O2).
- [x] The table as ROM content without values.
- [x] O6 exceptions stated; O9 stopping input given.
- [x] F4, F11, F32 with helpers; no signature over seven parameters
      but `framing_step` (eight with `self`; kept: the C's own, and each
      is a distinct value) — preferred.
- [x] No bodies, formulas or quoted C.
- [x] Declarations compile.
- Not checked: whether any wave-5 caller passes a participant other than
  0 or 1 through a variable (grep shows literals only).
