# Plan: bt_game::subsystems::camera::pod::node_cam and ::fixed (from overlays/nc/pod/ucam.c, overlays/nc/pod/fixpos.c, decomp dd255b2)

Group L1, unit 8 of 8. Progress note and group questions: `modes.md`.
The pod and the helpers this unit shares (`TrackedMarker`, `LookAt`,
`is_still_there`, `update_look_at`, `SubCameraFlags`, `CameraStep`):
`pod.md`.

## 1. Summary

Two sub-cameras of the pod. The **node camera** (`ucam`)
follows a spline built from a chain of
camera-database nodes: kind 5 a spline of positions, kind 6 a spline
relative to an actor (the tracked target or the actor the node names),
kind 8 a timed spline. It advances by the game's or the intro sync's frame
time, may look at the look-at point, tells the pod's target of its
progress (event 14), of a cut (12) and of its end (11), then holds or
releases. The **fixed camera** stands at one node and looks at the
look-at point. Both hand their pose and lens to the pod each frame.

Shape: two records held in the pod's `PodCamera` enum; the splines are
L8's `SplineFollower` (T19) and `TimedSpline` (T20), owned in `Option<Box>`
(D-20); the world functions take `(world, camera)` and look their record
up again after each world call (pod I1).

## 2. Contract (ids C)

| Id | Original (callers) | Reads / writes | Calls | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `ncpoducam_0`, `func_80800000` (pod F24; C9) | w all but +0x20, +0x64 (the port writes +0x64 as 0: Q-4dL1-28, DEVIATIONS row) | `default_mode_flag` | none | `intro_sync` the result's low byte | `as u8` | – | handles from the `Option`s | +0x20 never written here (V4); +0x64's heap leftover (not reproduced) |
| C2 | `ncpoducam_2` to `_5`, `_9` to `_11` (pod F32 to F35, F42 to F45) | the one field each; `_2` then C9(1) | `_3`: the stamp | none | `_2` node as `s16`; `_4` flags as `s16` | `as i16` of the node and the flags | node: wave 5's literals; flags: literals (pod §9) | – | – |
| C3 | `func_80800160`, `ncpoducam_6` | w the splines | – | none | – | none | – | the frees are the drops | – |
| C4 | `func_808003A8` (C6, kind 6) | r spline samples 0 to 2, flags, target, node; rw anchor (smoothing 0.1), position, rotation, fov | root `select_node`; L1 `node_number`; `actor_by_placement`; `actor_of_marker`; bt_core angle and vector helpers; pod F11; L8 `scalar`, `set_position` | V4 via F9 when `RELATIVE_TO_TARGET` | – | none | node kind 6 (the record's) | – | – |
| C5 | `func_80800704` (C6, kind 5) | r samples; w position, rotation, fov, zoom | L8 `vector_sample`, `scalar`, `set_position`; pod F11 | V4 | – | none | – | – | – |
| C6 | `func_80800A94`, `func_80800A18` (C10) | r kind, view | C4 / C5 / kind 8: L8 `sample`, `vector_sample`, `scalar`; pod `set_pose`, `set_field_of_view`, `set_zoom` (kinds 5 and 8 at fov 40) | none | – | none | kinds 5, 6, 8; any other: the pod gets the unchanged view | – | – |
| C7 | `func_808007D0`, `func_80800944` (C10) | r kind, `intro_sync` | L8 `sample_speed(progress)` … `sample`; `intro_sync_frame_time` or bt_core `delta`; kind 8: L8 `time`, `set_previous_time`, `advance_timed_spline`; kinds 5/6 `correct_speed` | L8's (C12 of L8's timed spline) | – | none | – | – | – |
| C8 | `func_80800854`, `func_80800B74` (C10) | w `last_answer`; C8b: state | pod F21 (events 14, 12, 11; node as the argument; no reply); L8 `cut_jumped` / `is_finished`; C9(2 or 3) | none | the answers as they are | none | – | – | – |
| C9 | `func_8080145C` (C2, C8) | w state; state 1: C3, C1's view reset, kind, a builder; state 3: pod F24(NONE) | root `node_kind`; C11 | the builders' | kind: the node's byte | none | states 1, 2, 3 (literals) | – | – |
| C10 | `ncpoducam_7` (pod F25) | r state, flags, `first_frame_done` | C7, C8, C6 by state (state 2: C8a then C6 only) | none (`ADVANCE_FIRST` reads the byte the creation set to 0: the first frame is skipped once, DEVIATIONS row V5) | – | none | – | – | – |
| C11 | `func_80800CB8`, `func_80800D28`, `func_80800F64`, `func_80801274` (C9) | w the spline | root `select_node`; L1 `node_position`, `node_rotation`, `node_speed`, `node_field_of_view`, `node_zoom`, `node_distance`, `node_number`, `node_has_flags`, `next_node`; L8 `new`, `set_cut_key`, `set_key_flags`, `set_unwraps_channel`, channel views; bt_core `unwrap_keyframe_angles` (`func_800F0EF0`), the vector helpers | **a chain that loops never ends (data: the map's setup)** | the flag test's 0/1 handed on as the key flag | key time `as i16` from the node's word | chains of the setup file; `count` 0 makes empty splines (L8's domain) | – | – |
| C12 | `ncpoducam_8` (pod F42) | r kind, timed spline | L8 `crosses_this_frame(time, frame_time)` | V6 (Q-4dL1-29) | – | none | `time` from wave 5's caller | – | – |
| C13 | `ncpodfixpos_0` to `_5`, `func_80800118` (pod F24, F33, F35) | w the record; state 1: node position, rotation, smoothing 0 | root `select_node`; L1 `node_position`, `node_rotation`; the stamp | none | node and flags as `s16` | `as i16` | as C2 | the frees are the drops | +0x40, +0x41 (written, never read) |
| C14 | `ncpodfixpos_6` (pod F25) | r state, look-at, pose | pod F11; bt_core `pitch_and_yaw_between_points`, `normalize_degrees`; pod `set_pose`, `set_field_of_view`, `set_zoom` at fov 40 | none | – | none | states 0, 1 | – | – |

**Exceptions.** O6: the field getters of unit 5 return `Option` (the C
returns "found" and writes through the pointer only then); the builders
write the channel only on `Some`, as the C. O7: C9 stores the state before
the builder or the release, as the C (the release frees the record
whose state was just written). None else.

## 3. State

| Original | Class | Becomes |
|---|---|---|
| the node camera's block (0x68) | game state | `NodeCamera` (S1) in `PodCamera::Node` |
| its +0x00/+0x02 handles | mechanism | `Option<Box<…>>` of L8's records (D-20) |
| the fixed camera's block (0x44) | game state | `PodFixedCamera` in `PodCamera::Fixed` |
| locals of the builders (channel cursors) | scratch | indices into L8's channel slices |

No globals, no initialised data.

## 4. Types and 5. Functions

```rust
//! Unit 8 (`pod_node_cam.md`), part 1: `bt_game::subsystems::camera::pod::node_cam`,
//! the pod's node camera (`overlays/nc/pod/ucam.c`): a camera along a
//! spline built from a chain of camera-database nodes.

use super::{CameraStep, LookAt, PodWorld, SubCameraFlags};
use crate::g3::camera::CameraRef;
use crate::l8::spline_follower::SplineFollower;
use crate::l8::timed_spline::TimedSpline;
use bt_core::math::vec3::Vec3;
use bt_game_core::actors::framework::markers::MarkerId;

/// T1. The node kind the camera runs (+0x60, the node's kind byte) [O2:
/// the database's kind byte; 5, 6 and 8 have cases, any other builds no
/// spline and runs without one; 0xFF before the start].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NodeCameraKind(pub u8);

impl NodeCameraKind {
    pub const POSITION_SPLINE: Self = Self(5);
    pub const RELATIVE_SPLINE: Self = Self(6);
    pub const TIMED_SPLINE: Self = Self(8);
    pub const UNSET: Self = Self(0xFF);
}

/// T2. The camera's state (+0x5C) [O5: closed set; written only with the
/// literals 0 to 3].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NodeCameraState {
    Idle = 0,
    Running = 1,
    Holding = 2,
    Released = 3,
}

/// S1. The node camera (0x68 bytes).
#[derive(Debug)]
pub struct NodeCamera {
    /// +0x00: kinds 5 and 6 (L8 T19) [O4; D-20: the handle].
    pub spline: Option<Box<SplineFollower>>,
    /// +0x02: kind 8 (L8 T20) [O4; D-20].
    pub timed_spline: Option<Box<TimedSpline>>,
    /// +0x04, +0x10: the view.
    pub position: Vec3,
    pub rotation: Vec3,
    /// +0x1C, +0x20, +0x3C, +0x63.
    pub look_at: LookAt,
    /// +0x24, +0x30: kind 6's anchor (the actor's pose, smoothed).
    pub anchor_position: Vec3,
    pub anchor_rotation: Vec3,
    /// +0x48.
    pub flags: SubCameraFlags,
    /// +0x4C: the last event's answer (written, never read; kept).
    pub last_answer: CameraStep,
    /// +0x50, +0x54.
    pub field_of_view: f32,
    pub zoom: f32,
    /// +0x58: the first node of the chain.
    pub node: i16,
    /// +0x5C.
    pub state: NodeCameraState,
    /// +0x60.
    pub kind: NodeCameraKind,
    /// +0x62: set to 0 at the creation, never read (kept, O10 not claimed).
    pub unknown_62: u8,
    /// +0x64: the first frame of `ADVANCE_FIRST` is behind [O1; never
    /// initialised by the original (an uncleared heap block); the port
    /// creates it as 0, so the first frame is skipped once: DEVIATIONS row
    /// V5, Q-4dL1-28 (b)].
    pub first_frame_done: u8,
    /// +0x65: the intro sync's flag at the creation [O1].
    pub intro_sync: u8,
}

impl NodeCamera {
    /// F2. The view's reset at a start.
    #[doc(alias = "func_80800000_ncpoducam")]
    pub fn reset_view(&mut self) { todo!() }
    /// F6, F7 [O5: the `s16` store of the pod's word].
    #[doc(alias = "ncpoducam_entrypoint_4")]
    pub fn set_flags(&mut self, flags: SubCameraFlags) { todo!() }
    #[doc(alias = "ncpoducam_entrypoint_5")]
    pub fn flags(&self) -> SubCameraFlags { todo!() }
    /// F8. Drops both splines (the handles' frees).
    #[doc(alias = "func_80800160_ncpoducam")]
    pub fn free_splines(&mut self) { todo!() }
    /// F20, F21 (0 for another kind).
    #[doc(alias = "ncpoducam_entrypoint_9")]
    pub fn passed(&self, mark: f32) -> bool { todo!() }
    #[doc(alias = "ncpoducam_entrypoint_10")]
    pub fn progress(&self) -> f32 { todo!() }
    /// F22 [D: K&R with one parameter; the point arrives in `$a1` from the
    /// pod's entry point 31, asm checked].
    #[doc(alias = "ncpoducam_entrypoint_11")]
    pub fn set_look_point(&mut self, point: &Vec3) { todo!() }
}

/// F1. A node camera (`ncpoducam_entrypoint_1`, the handle's dereference,
/// and `ncpoducam_entrypoint_6`, the free, are dropped: D-20).
#[doc(alias = "ncpoducam_entrypoint_0")]
pub fn create_node_camera<W: PodWorld>(world: &mut W) -> NodeCamera { todo!() }

/// The camera's node camera; panics when the pod has none (rows V1, V3).
pub fn node_camera_mut<W: PodWorld>(world: &mut W, camera: CameraRef) -> &mut NodeCamera { todo!() }

/// F3 [D: declared `s32`, returns nothing; no caller reads it].
#[doc(alias = "ncpoducam_entrypoint_2")]
pub fn start_at_node<W: PodWorld>(world: &mut W, camera: CameraRef, node: i16) { todo!() }
/// F4. The target and its running number.
#[doc(alias = "ncpoducam_entrypoint_3")]
pub fn track_target<W: PodWorld>(world: &mut W, camera: CameraRef, target: MarkerId) { todo!() }

/// F9, F10. The view of kinds 6 and 5 [O5: the second parameter is 0 at
/// the only caller; not a parameter].
#[doc(alias = "func_808003A8_ncpoducam")]
pub fn relative_spline_view<W: PodWorld>(world: &mut W, camera: CameraRef) { todo!() }
#[doc(alias = "func_80800704_ncpoducam")]
pub fn position_spline_view<W: PodWorld>(world: &mut W, camera: CameraRef) { todo!() }

/// F11. One step of the spline of kinds 5 and 6 [D: K&R `int`, returns
/// nothing; the caller ignores it].
#[doc(alias = "func_808007D0_ncpoducam")]
pub fn step_spline<W: PodWorld>(world: &mut W, camera: CameraRef) { todo!() }
/// F12. Events 14 (each frame) and 12 (a cut jumped) to the pod.
#[doc(alias = "func_80800854_ncpoducam")]
pub fn report_progress<W: PodWorld>(world: &mut W, camera: CameraRef) -> CameraStep { todo!() }
/// F13. Advances by the intro sync's or the game's frame time.
#[doc(alias = "func_80800944_ncpoducam")]
pub fn advance_time<W: PodWorld>(world: &mut W, camera: CameraRef) { todo!() }
/// F14. The view of kind 8.
#[doc(alias = "func_80800A18_ncpoducam")]
pub fn timed_spline_view<W: PodWorld>(world: &mut W, camera: CameraRef) { todo!() }
/// F15. The view by kind, then the pod's pose and lens.
#[doc(alias = "func_80800A94_ncpoducam")]
pub fn apply_view<W: PodWorld>(world: &mut W, camera: CameraRef) { todo!() }
/// F16. The end: event 11, then hold (state 2) or release (state 3).
#[doc(alias = "func_80800B74_ncpoducam")]
pub fn check_end<W: PodWorld>(world: &mut W, camera: CameraRef) -> CameraStep { todo!() }
/// F17. The number of nodes in the chain [D: the second parameter is
/// unused].
#[doc(alias = "func_80800CB8_ncpoducam")]
pub fn chain_length<W: PodWorld>(world: &mut W, node: i16) -> i32 { todo!() }
/// F18a to F18c. The splines from the chain (kinds 8, 6, 5).
#[doc(alias = "func_80800D28_ncpoducam")]
pub fn build_timed_spline<W: PodWorld>(world: &mut W, camera: CameraRef) { todo!() }
#[doc(alias = "func_80800F64_ncpoducam")]
pub fn build_relative_spline<W: PodWorld>(world: &mut W, camera: CameraRef) { todo!() }
#[doc(alias = "func_80801274_ncpoducam")]
pub fn build_position_spline<W: PodWorld>(world: &mut W, camera: CameraRef) { todo!() }
/// F19. The state; `Running` builds the spline, `Released` ends the pod's
/// sub-camera (the pod's `set_pod_camera_kind(NONE)`).
#[doc(alias = "func_8080145C_ncpoducam")]
pub fn set_state<W: PodWorld>(world: &mut W, camera: CameraRef, state: NodeCameraState) { todo!() }
/// F5. The frame.
#[doc(alias = "ncpoducam_entrypoint_7")]
pub fn update_node_camera<W: PodWorld>(world: &mut W, camera: CameraRef) -> CameraStep { todo!() }
/// F23. Kind 8 only (false otherwise) [D: the timed spline's query takes
/// the frame time as a second value that the C does not pass, Q-4dL1-29].
#[doc(alias = "ncpoducam_entrypoint_8")]
pub fn crosses_this_frame<W: PodWorld>(world: &mut W, camera: CameraRef, time: f32) -> bool { todo!() }
```

```rust
//! Unit 8 (`pod_node_cam.md`), part 2: `bt_game::subsystems::camera::pod::fixed`,
//! the pod's fixed camera (`overlays/nc/pod/fixpos.c`): placed at a
//! camera-database node, looking at the look-at point.

use super::{CameraStep, LookAt, PodWorld, SubCameraFlags};
use crate::g3::camera::CameraRef;
use bt_core::math::vec3::Vec3;
use bt_game_core::actors::framework::markers::MarkerId;

/// T1. The fixed camera's state (+0x3C) [O5: closed set, literals 0 and 1].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PodFixedState {
    Idle = 0,
    AtNode = 1,
}

/// S1. The fixed camera (0x44 bytes).
#[derive(Debug)]
pub struct PodFixedCamera {
    /// +0x00, +0x0C.
    pub position: Vec3,
    pub rotation: Vec3,
    /// +0x18, +0x1C, +0x20, +0x42.
    pub look_at: LookAt,
    /// +0x2C.
    pub flags: SubCameraFlags,
    /// +0x30, +0x34: 40 and 1 from the creation on (no setter).
    pub field_of_view: f32,
    pub zoom: f32,
    /// +0x38 (-1 before the start).
    pub node: i16,
    /// +0x3C.
    pub state: PodFixedState,
    /// +0x40, +0x41: set to 0 at the creation, never read (kept).
    pub unknown_40: [u8; 2],
}

impl PodFixedCamera {
    /// F1. `ncpodfixpos_entrypoint_1` (free) and `_2` (the handle's
    /// dereference) are dropped (D-20).
    #[doc(alias = "ncpodfixpos_entrypoint_0")]
    pub fn new() -> Self { todo!() }
    /// F5 [O5: the `s16` store].
    #[doc(alias = "ncpodfixpos_entrypoint_5")]
    pub fn set_flags(&mut self, flags: SubCameraFlags) { todo!() }
}

/// The camera's fixed camera; panics when the pod has none (rows V1, V3).
pub fn fixed_camera_mut<W: PodWorld>(world: &mut W, camera: CameraRef) -> &mut PodFixedCamera { todo!() }

/// F2. The state; `AtNode` reads the node's position and rotation.
/// [D: the second parameter is unused.]
#[doc(alias = "func_80800118_ncpodfixpos")]
pub fn set_fixed_state<W: PodWorld>(world: &mut W, camera: CameraRef, state: PodFixedState) { todo!() }
/// F3 [D: the second parameter, the camera, is unused].
#[doc(alias = "ncpodfixpos_entrypoint_3")]
pub fn start_fixed_at_node<W: PodWorld>(world: &mut W, camera: CameraRef, node: i16) { todo!() }
/// F4.
#[doc(alias = "ncpodfixpos_entrypoint_4")]
pub fn track_fixed_target<W: PodWorld>(world: &mut W, camera: CameraRef, target: MarkerId) { todo!() }
/// F6. The frame: the look-at, then the pod's pose and lens; returns 3.
#[doc(alias = "ncpodfixpos_entrypoint_6")]
pub fn update_fixed_camera<W: PodWorld>(world: &mut W, camera: CameraRef) -> CameraStep { todo!() }
```

| Id | Original(s) | Rust item | Kind | Contract row | fixed/preferred |
|---|---|---|---|---|---|
| F1 | `ncpoducam_entrypoint_0` | `create_node_camera` | ported | C1 | fixed |
| – | `ncpoducam_entrypoint_1`, `_6` | – | dropped (D-20: the dereference; the free is the drop, with F8's) | C3 | fixed |
| F2 | `func_80800000_ncpoducam` | `NodeCamera::reset_view` | ported | C1 | fixed |
| F3, F4 | `ncpoducam_entrypoint_2`, `_3` | `start_at_node`, `track_target` | ported | C2 | fixed |
| F6, F7 | `ncpoducam_entrypoint_4`, `_5` | `NodeCamera::set_flags`, `flags` | ported | C2 | fixed |
| F8 | `func_80800160_ncpoducam` | `NodeCamera::free_splines` | ported | C3 | fixed |
| – | `func_808001F0_ncpoducam`, `func_8080021C_ncpoducam` | pod F9, F11 | merged (§6.7) | pod C6, C4/C5 here | fixed |
| F9, F10 | `func_808003A8_ncpoducam`, `func_80800704_ncpoducam` | `relative_spline_view`, `position_spline_view` | ported | C4, C5 | fixed |
| F11, F13 | `func_808007D0_ncpoducam`, `func_80800944_ncpoducam` | `step_spline`, `advance_time` | ported | C7 | fixed |
| F12, F16 | `func_80800854_ncpoducam`, `func_80800B74_ncpoducam` | `report_progress`, `check_end` | ported | C8 | fixed |
| F14, F15 | `func_80800A18_ncpoducam`, `func_80800A94_ncpoducam` | `timed_spline_view`, `apply_view` | ported | C6 | fixed |
| F17, F18a-c | `func_80800CB8`, `func_80800D28`, `func_80800F64`, `func_80801274` (`_ncpoducam`) | `chain_length`, `build_timed_spline`, `build_relative_spline`, `build_position_spline` | ported | C11 | fixed |
| F19 | `func_8080145C_ncpoducam` | `set_state` | ported | C9 | fixed |
| F5 | `ncpoducam_entrypoint_7` | `update_node_camera` | ported | C10 | fixed |
| F20, F21, F22 | `ncpoducam_entrypoint_9`, `_10`, `_11` | `NodeCamera::passed`, `progress`, `set_look_point` | ported | C2 | fixed |
| F23 | `ncpoducam_entrypoint_8` | `crosses_this_frame` | ported | C12 | fixed |
| – | (accessor) | `node_camera_mut`, `fixed_camera_mut` | helper (V1, V3) | – | preferred |
| X1 | `ncpodfixpos_entrypoint_0` | `PodFixedCamera::new` | ported | C13 | fixed |
| – | `ncpodfixpos_entrypoint_1`, `_2` | – | dropped (D-20) | C13 | fixed |
| – | `func_80800000_ncpodfixpos`, `func_808001A8_ncpodfixpos` | pod F9, F11 | merged (§6.7) | – | fixed |
| X2 | `func_80800118_ncpodfixpos` | `set_fixed_state` | ported | C13 | fixed |
| X3, X4, X5 | `ncpodfixpos_entrypoint_3`, `_4`, `_5` | `start_fixed_at_node`, `track_fixed_target`, `PodFixedCamera::set_flags` | ported | C13 | fixed |
| X6 | `ncpodfixpos_entrypoint_6` | `update_fixed_camera` | ported | C14 | fixed |

39 functions: 29 node camera (25 ported, 2 merged into pod items, 2
dropped), 10 fixed camera (6 ported, 2
merged, 2 dropped). Environment: `PodWorld` (pod.md).

**[D] cases.** `func_808007D0` and `ncpoducam_2` declare a result and
return none (no reader); `ncpoducam_11` is called with one argument and
reads the point from the caller's `$a1` (asm); `func_80800CB8`'s second
parameter and `func_80800118`'s/`ncpodfixpos_3`'s second are unused; the
view functions' second parameter is 0 at their only caller (narrowed,
O5: no data reaches it).

## 6. The cut

`pod/node_cam.rs`: record and entries, then the view functions (F9,
F10, F14, F15), the frame (F5, F11 to F13, F16), the builders (F17,
F18a to c, F19). F18b (about 60 lines of C) has two passes: the node
pass and the roll pass; one private helper per pass. `pod/fixed.rs`
alone. The node loop "select, read the fields, next" is in three
builders with different fields: one private iterator over the chain's
nodes (`chain(world, node)` yielding each node after `select_node`),
not a shared field reader.

## 7. Idioms

- **I1 (fixed). The fall-through switches.** `func_808007D0` and
  `func_80800854` fall from kinds 5/6 into 8's empty case; the Rust
  `match` names 5 and 6 together and 8 alone; no other behaviour.
- **I2 (fixed). Kind 8's flags.** The node's flag test writes 0/1 into a
  float local whose bits go on as the key's `on`; the port hands the
  test's result on as L8's `on` (L8 C2 reads the bits).
- **I3 (fixed).** `ncpoducam_7` state 2 runs the progress report and the
  view but neither the step nor the end check.

## 8. Names

| Id | Original | Rust |
|---|---|---|
| N1 | `ucam` | `node_cam`, `NodeCamera` (the camera of the node chain; the mapping's "pod node camera") |
| N2 | +0x60 | `NodeCameraKind` 5 `POSITION_SPLINE`, 6 `RELATIVE_SPLINE`, 8 `TIMED_SPLINE` |
| N3 | +0x5C | `NodeCameraState` |
| N4 | +0x24/+0x30 | `anchor_position`, `anchor_rotation` (kind 6's frame) |
| N5 | `fixpos` (pod) | `fixed`, `PodFixedCamera` (beside the controller's `FixedView`, unit 4) |
| N6 | `_cadbfunc` getters used | unit 5's names (`node_speed` = `_10`, `node_field_of_view` = `_12`, `node_zoom` = `_14`, `next_node` = `_16`, `node_distance` = `_18`, `node_number` = `_24`, `node_has_flags` = `_29`) |

## 9. For the specification and the adapter

- **Layouts**: node camera 0x68 as `NodeCamera`'s docs; fixed camera
  0x44 as `PodFixedCamera`'s; the adapter derives the handles and builds
  L8's blocks from the `Box`es (L8 §9).
- **Thresholds:** fov `== 40.0` (pod §9's band) in F15 and X6; node
  `-1` ends a chain (−1, 0, 0x7FFF as next node); event answers 4 and
  non-4 (3, 5, −1) after each of F12's and F16's sends.
- **Stubs, in order:** pod F21 (answers as above), the root's
  `select_node`/`node_kind`, the node getters (each `Some`/`None`), L8's
  methods (L8 provides fakes), `default_mode_flag`,
  `intro_sync_frame_time`/`delta`, `actor_by_placement` (an actor or
  none), `actor_of_marker`, `model_centre`, `aim_offset`,
  `player_position_of`.
- **Panics (DEVIATIONS rows):** V4 "node camera: tracked number never
  written" (`TRACK_TARGET` or `RELATIVE_TO_TARGET` without `track_target`
  first; reachability unknown: glitch candidate); V6 "node camera: the
  crossing test has no frame time" (Q-4dL1-29: only if the porter's
  trace finds no caller that defines the register, P2-01).
- **DEVIATIONS row without a panic:** V5 "the first frame is skipped
  once" (Q-4dL1-28 (b), P1-25): the original reads +0x64 from an
  uncleared heap block (`func_8001B668`), the port takes 0. Reached in
  ordinary play (the intro's camera passes `ADVANCE_FIRST`, case check
  Q-4dL1-28); the original's first frame depends on the heap's leftover.
- **Unit tests only:** a chain of three nodes per kind built and run to
  its end with `HOLD_AT_END` set and not.

## 10. Considered and rejected

- One `NodeCamera` enum per kind (spline or timed spline): rejected, the
  C keeps both handles and the kind independent (a kind without a case
  runs with no spline).
- A shared field reader for the three builders: rejected, each reads
  other fields into other channels; only the chain walk is shared.

## 11. Open questions

- **Q-4dL1-28 (author; a bug of the original).** +0x64 is read by
  `ADVANCE_FIRST` before any write; the block comes from the heap
  unzeroed. Flag 2 is passed by 11 calls of wave 5 (grep of the
  starters' last arguments): the panic would stop those scenes.
  Options: (a) panic per the rule (V5); (b) take 0 (the first frame is
  skipped once, as the flag's use suggests), DEVIATIONS row. Recommendation
  (b).
  **Answered (2026-11-18, P1-25):** (b): the byte is created as 0 (the
  field is a plain `u8`), with the DEVIATIONS row "the first frame is
  skipped once" (§9 V5); no panic.
- **Q-4dL1-29 (author; a bug of the original).** `ncpoducam_8` calls
  L8's crossing test without its frame time: the value is the caller's
  `$a2` at `capod_16` (the root caller in `core2/1EAF950`), passed on
  untouched by the getters between (asm of `func_80110024`, `func_8001B798`
  checked; `func_8008FFE8`'s callees not). Options: (a) the porter traces
  `$a2` from `core2/1EAF950` through `func_8008FFE8`'s callees and, if a
  value is defined there, passes it (no DEVIATIONS); (b) panic V6.
  Recommendation (a), falling back to (b).
  **Answered (2026-11-18, P2-01):** the porter reads the site in
  `oracle_build/us` and ports what the assembly shows: a `$a2` that a
  caller defines becomes an explicit parameter with the caller's value;
  a register no caller defines (the catalog's expectation for this frame
  time) panics per §E (V6).
- **Q-4dL1-30.** `intro_sync` stores `default_mode_flag`'s result (the
  mapping wonders why); kept as the byte. No decision needed beyond O1.
  **Settled (2026-11-18, P3-26):** no decision needed; the stored byte
  stays (O1).
- **Q-4dL1-31 (correction to the group brief and to interface §3.3).**
  The holder of `SplineFollower`/`TimedSpline` in L1 is this node camera,
  not the spline mode (`nc/ba/spline`, unit 3, uses 4b's paths).
  **Answered (2026-11-18, P4-13):** the interface's §3.3 now names this
  node camera as the holder; no signature changes.

## 12. Checks

- [x] C of all 39 functions read in full; each once in the table.
- [x] Contract with stop points and wraps; thresholds with bands.
- [x] Closed sets: `NodeCameraState`, `PodFixedState` (O5), kind (O2).
- [x] O6 exception stated (getters' `Option`).
- [x] Grep: L8's types used, not redeclared; pod's helpers shared.
- [x] No function over 80 lines without helpers (F18b split).
- [x] No bodies, formulas or quoted C.
- [x] Declarations compile (`workers/p4d/l1`).
- Not checked: Q-4dL1-29's register trace; wave 5's flag literals
  beyond grep.
