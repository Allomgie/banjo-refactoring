# Plan 4b-3 / `collision`: the dynamic camera's collision (component 10)

Group planner 4b-3, 2026-11-17. Decomp `dd255b2`. The group's shared part
is §0 of [`views.md`](views.md).

## 1. Summary

Component 10 of the dynamic camera (`1EEC780`, 0x80 bytes): four occlusion
probes around the player's target sphere and their blocked streaks; the
escape sweeps (angle lists from ROM) that look for a free line from the
target; the frame's move through the walls (push out, segment, sweep,
slide); the modes' wall avoidance by yaw and pitch requests; and the
placement while the camera updates now. 19 functions, 459 lines of C.

**Tally.** 19 C functions: 18 planned into 18 declarations (0 of them merged into another function, PORTING_GUIDE §6.7), 0 split, 0 deferred, 1 dropped (`func_80112E90`).

## 2. Contract

| C id | Rust (id) | Original callers | Reads / writes | Calls | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|---|
| `func_80112E90` (1EEC780, 4 lines) | dropped (the component's size; the adapter's layout, dynamic T4) | in: `set_profile` | — | — | — | — | — | — | — | — |
| `func_80112E98` (1EEC780, 41 lines) | `escape_sweep` (F1) | in: `search_free_line`, `escape_behind` | ROM sweeps (T2); the position, the spring's vectors; globals D_80124A38, D_80124A40, D_80124A48 | `func_800F0E00`, `func_800EFA20`, `func_800EF934`, `func_800EE780`, `func_800FAB50`, `func_800FB3C0`, `func_800EEAD4`, `set_position`, `clear_vectors` | the calls out (C3) | — | — | kind 0..3 (literal 0; `search_free_line`'s argument from the leaves) | — | — |
| `func_8011309C` (1EEC780, 53 lines) | `search_free_line` (F2) | subsystems::camera::modes::dive 1 | — | `func_800F5B64`, `player`, `position`, `func_800EFB24`, `func_800EF410`, `func_800EE7F8`, `func_800EEF94`, `func_800EFA20`, `func_800EE780`, `func_800EFD24`, `func_800EF934`, `func_800EFA4C`, `func_800C6A7C`, `escape_sweep` | the calls out (C3) | mask bits 23, 18, 17, 5 (Q-4b3-4) | — | — | — | — |
| `func_8011329C` (1EEC780, 15 lines) | `resolve_frame` (F3) | subsystems::camera::modes::dolly 1; subsystems::camera::modes::fixed_position 1; in: `follow_with_collision`, `follow_flat_with_collision` | — | `updating_now`, `owner`, `position`, `func_800EE7F8`, `resolve_move`, `set_position`, `func_800EECE0` | the calls out (C3) | — | — | — | — | — |
| `func_80113320` (1EEC780, 17 lines) | `target_sees` (F4) | none (no caller in the game) | — | `func_800EE7F8`, `func_800F5B64`, `player`, `func_800C6A7C` | the calls out (C3) | — | — | — | D: the copy's source is the second argument passed through | — |
| `func_8011337C` (1EEC780, 14 lines) | `set_up_collision` (F5) | in: `create_dynamic_camera`, `set_frozen`, `copy_components` | — | `position`, `func_800E8714`, `func_800E8870` | the calls out (C3) | — | — | — | — | — |
| `func_80113410` (1EEC780, 15 lines) | `release_collision` (F6) | in: `free_dynamic_camera`, `set_frozen`, `copy_components` | — | `func_800E87E0` | the calls out (C3) | — | — | — | — | — |
| `func_8011347C` (1EEC780, 4 lines) | `remember_position` (F16) | in: `update_dynamic_camera` | — | `position` | — | — | — | — | — | — |
| `func_8011349C` (1EEC780, 11 lines) | `path_is_free` (F7) | in: `turn_by`, `avoid_walls` | — | `func_800EE7F8`, `func_800FAB50` | the calls out (C3) | — | — | — | — | — |
| `func_801134F0` (1EEC780, 19 lines) | `push_out` (F8) | in: `resolve_move` | — | `func_800C6C94`, `func_800EEFD4`, `func_800EF174` | the calls out (C3) | — | — | — | — | — |
| `func_801135D0` (1EEC780, 13 lines) | `slide` (F9) | in: `resolve_move` | — | `func_800EFB24`, `func_800EEAA4`, `func_800EF174` | the calls out (C3) | — | — | — | — | — |
| `func_80113640` (1EEC780, 5 lines) | `place_directly` (F10) | in: `remember_target`, `follow`, `follow_with_collision`, `follow_flat_with_collision` | — | `func_800FAB50` | the calls out (C3) | — | — | — | — | — |
| `func_80113688` (1EEC780, 27 lines) | `resolve_move` (F11) | in: `resolve_frame` | — | `push_out`, `func_800EEB40`, `func_800EE7F8`, `func_800FAB50`, `func_800FB3C0`, `func_800AAD28`, `store_triangle`, `clip_planes_mut`, `owner`, `slide` | the calls out (C3) | — | — | — | D: K&R | Q-4b3-11: the oracle returns early for close points; the decomp C omits the return |
| `func_801137E4` (1EEC780, 21 lines) | `avoidance_angle` (F12) | in: `avoid_walls` | — | `func_800C6A7C`, `func_800EFB24`, `func_800EF2A0`, `func_800EEAA4`, `func_80013A7C` | the calls out (C3) | — | — | — | O6: written only on success → `Option` | — |
| `func_801138A0` (1EEC780, 17 lines) | `blocked_long` (F17) | subsystems::camera::modes::climb 1; subsystems::camera::modes::death 1; subsystems::camera::modes::jiggy_jig 1; subsystems::camera::modes::ledge 1; +8 modules; in: `look_at_focus` | — | — | — | — | — | — | — | — |
| `func_801138F4` (1EEC780, 13 lines) | `escape_behind` (F13) | subsystems::camera::modes::bee 1; subsystems::camera::modes::climb 1; subsystems::camera::modes::death 1; subsystems::camera::modes::fly 1; +12 modules; in: `look_at_focus` | — | `target_sphere`, `position`, `func_800EFB24`, `func_800EF410`, `escape_sweep`, `func_800EEF94` | the calls out (C3) | — | — | — | — | — |
| `func_8011396C` (1EEC780, 4 lines) | `set_disabled` (F18) | in: `set_avoidance_disabled` | — | — | — | — | — | — | — | — |
| `func_80113978` (1EEC780, 103 lines) | `avoid_walls` (F14) | subsystems::camera::modes::climb 1; subsystems::camera::modes::pan 1; subsystems::camera::modes::pivot 1; subsystems::camera::modes::string 1; +4 modules | the yaw component (request, nudge), `turn_side` | `player`, `view`, `owner`, `func_800F711C`, `target_sphere`, `func_800CA7E4`, `avoidance_angle`, `func_800EFB24`, `func_800F1A88`, `func_800EF934`, `func_800EF04C`, `path_is_free`, `request_yaw`, `func_800136E4`, `nudge`, `func_800F0DC0` | the calls out (C3) | — | — | — | — | — |
| `func_80113D30` (1EEC780, 63 lines) | `update_probes` (F15) | in: `update_dynamic_camera` | the probe records, `blocked_count` | `player`, `view`, `owner`, `pane`, `target_sphere`, `func_800CA7E4`, `func_800EFB24`, `func_800EF410`, `func_800EE7F8`, `mlMtxSet`, `func_800CA7A4`, `func_800EFA4C`, `func_80019224`, `func_800EE780`, `func_800E8830`, `func_800E8918`, `func_8001211C` | the occlusion calls | — | — | — | — | — |

## 3. State

`CameraCollision` (T1) is `DynamicCamera::collision`. The escape sweeps
are ROM content in `Cameras::escape_sweeps` (T2, R-1.10). The occlusion
probes are handles of `bt_render::occlusion` (through `OcclusionWorld`).

## 4. Types

- T1 `CameraCollision` (every byte named; +0x28 to +0x33 `unknown_28`,
  Q-4b3-10).
- T2 `EscapeSweeps` (three angle lists).
- T3 `SweepKind(i32)` [O2 newtype: 0 to 3; any other value takes the
  straight list as the original's `default`].
- `PROBE_COUNT` = 4.

## 5. Functions

F1 to F18. The collision calls are 4b-2's `CollisionWorld` (F25 of the
interface plan: `segment_hit`, `sphere_hit`, `segment_hit_with_margin`,
`short_sweep_hit`); the masks are composed from named `SurfaceFlags` bits
(Q-4b3-4, a demand on 4b-2 for the names).

**O6/O7 exceptions of the unit.**
- O6: `avoidance_angle` (F12) returns `Option<f32>` (the original writes
  the out-pointer only when it returns 1). `resolve_move` (F11) keeps
  `start` and `end` as `&mut` (in-out vectors, not results). No exception.
- O7: none. `resolve_move` stores the hit triangle into the camera's clip
  planes (`ClipPlanes::store_triangle`) at the original's point, between
  the two segment tests.

## 6. The cut

One TU part, its own unit for its size (about 460 lines) and its own
world (`CollisionWorld`, `OcclusionWorld`, `SpatialWorld`).
`func_80112E90` (the component's size) is dropped.

## 7. Idioms

- `avoid_walls` (F14, 103 lines) gets helpers (C10): the side decision
  from the blocked probes, the yaw request at a probe's point, the pitch
  with the other two probes.
- `escape_sweep` walks the kind's list in order and stops at the first
  free line, as the original's loop.

## 8. Names

`CameraCollision`, `EscapeSweeps::{straight, narrow, wide}`, `SweepKind`;
`escape_sweep`, `search_free_line`, `resolve_frame`, `resolve_move`,
`target_sees`, `path_is_free`, `push_out`, `slide`, `place_directly`,
`avoidance_angle`, `escape_behind`, `avoid_walls`, `update_probes`.

## 9. For the specification and the adapter

- Q-4b3-11: `resolve_move` follows the oracle build (the early return when
  the two points are close); the decomp's C lacks the return. The
  specification is the oracle's.
- The adapter maps the probe handles (+0x34) to the occlusion's handles.
- Snapshot kind: `snapshot`.

## 10. Considered and rejected

- `SweepKind` as an enum: rejected, the argument comes through
  `search_free_line` from its callers (4d's leaves) and any value is legal
  (the straight list).
- Returning the moved vector from `resolve_move`: rejected, both `start`
  and `end` change.

## 11. Open questions

Of §0.7: Q-4b3-4 (mask bits), Q-4b3-10 (+0x28 to +0x33), Q-4b3-11 (the
early return).

## 12. Checks

- The declarations compile (`cargo check`, 2026-11-17).
- Oracle build: `func_80113688` (the early return, Q-4b3-11).
- Not checked: 4b-2's final `CollisionWorld` names.

## Declarations (`src/collision.rs`)

```rust
//! `subsystems::camera`, unit `collision` (plan `collision.md`): the dynamic
//! camera's collision (component 10, `core2/1EEC780.c`): the four occlusion
//! probes around the target, the search for a free line of sight, the
//! escape sweeps, the push out of walls, the slide along a hit, and the
//! avoidance turn of the modes. Port file: `subsystems/camera/collision.rs`.
//!
//! `func_80112E90` (the component's size) is dropped (the adapter's layout).

use crate::camera::{CameraRef, CameraState};
use crate::standins::*;
use bt_core::math::vec3::Vec3;

/// The occlusion probes around the target (up, right, down, left of the
/// view, in the original's order).
pub const PROBE_COUNT: usize = 4;

/// T1 [fixed]. Component 10, the collision (0x80 bytes) [L1: the bytes this
/// unit touches are named; +0x28 to +0x33 are not touched (`unknown_28`)].
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CameraCollision {
    /// +0x00: the position at the frame's start (`remember_position`).
    pub position: Vec3,
    /// +0x0C: the probes blocked for four frames or more this frame.
    pub blocked_count: i16,
    /// +0x0E: the frames with four or more blocked.
    pub blocked_frames: i16,
    /// +0x10: the side the search tries next (0 to 4) [O2: the raw `s32`].
    pub search_step: i32,
    /// +0x14: the avoidance is off [O1: stored as the caller's word by
    /// `set_disabled` (`func_80110D80`'s callers), tested; kept as the byte].
    pub disabled: u8,
    /// +0x18: per probe, the frame it became blocked (0 when free).
    pub blocked_since: [i32; PROBE_COUNT],
    /// +0x28 to +0x33: not touched by the core (4d's leaves may; Q-4b3-10).
    pub unknown_28: [u8; 12],
    /// +0x34: per probe, the occlusion handle (0 none).
    pub probe: [u8; PROBE_COUNT],
    /// +0x38: per probe, the visibility of the frame.
    pub visibility: [i8; PROBE_COUNT],
    /// +0x3C: per probe, the frames blocked in a row.
    pub streak: [i32; PROBE_COUNT],
    /// +0x4C: per probe, the point the occlusion test returns.
    pub probe_point: [Vec3; PROBE_COUNT],
    /// +0x7C: the side of the last avoidance turn (-1, 0, 1).
    pub turn_side: i32,
}

/// T2 [fixed]. ROM content (`D_80124A38`, `D_80124A40`, `D_80124A48` and the
/// angle lists they point to): the escape sweeps' angles; loaded by `bt_game`
/// (R-1.10).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct EscapeSweeps {
    /// Kind 0 and any kind but 1 to 3: the straight sweep.
    pub straight: Vec<f32>,
    /// Kind 1.
    pub narrow: Vec<f32>,
    /// Kinds 2 and 3 (3 with the angles negated).
    pub wide: Vec<f32>,
}

/// T3 [fixed]. The sweep kind of `escape_sweep` [O2: 0 to 3; callers pass
/// literals (0 from `escape_behind`) and `search_free_line`'s argument].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SweepKind(pub i32);

// =================================================================== world functions

/// F1 [fixed]. Tries the sweep's angles in order: the camera at `distance`
/// behind the target along `direction`, turned by the angle (negated for
/// kind 3), checked with the segment and the short sweep; the first point
/// further than the minimum is the camera's position (and the spring's
/// vectors are cleared); `false` if none. The minimum is 150 for the
/// straight sweep, else the larger of 150 and the distance less 100.
#[doc(alias = "func_80112E98")]
pub fn escape_sweep<W: CameraState + CollisionWorld>(world: &mut W, camera: CameraRef, target: &Vec3, direction: &Vec3, distance: f32, kind: SweepKind, skip: SurfaceFlags) -> bool { todo!() }

/// F2 [fixed]. One step of the search for a free line: the ray from the
/// camera to the target (at most 1500 away) shifted to the side of the step;
/// on a hit the next step, and after the fifth the escape sweep; else the
/// search restarts. Returns the sweep's result or 0.
#[doc(alias = "func_8011309C")]
pub fn search_free_line<W: CameraState + CollisionWorld + PlayerWorld>(world: &mut W, camera: CameraRef, kind: SweepKind) -> i32 { todo!() }

/// F3 [fixed]. The move of a frame through the walls (`resolve_move` from
/// the remembered position); `true` when it changed the position; nothing
/// while the camera updates now.
#[doc(alias = "func_8011329C")]
pub fn resolve_frame<W: CameraState + CollisionWorld + SpatialWorld>(world: &mut W, camera: CameraRef) -> bool { todo!() }

/// F4 [fixed]. Whether the line from the player's target point to `point` is
/// free. No caller in the game (decomp `dd255b2`). [D: the copy's source is
/// the function's second argument passed through.]
#[doc(alias = "func_80113320")]
pub fn target_sees<W: CameraState + CollisionWorld + PlayerWorld>(world: &mut W, camera: CameraRef, point: &Vec3) -> bool { todo!() }

/// F5 [fixed]. The set-up: the position, the search's step, enabled, four
/// occlusion probes registered (mode 1, tolerance 10).
#[doc(alias = "func_8011337C")]
pub fn set_up_collision<W: CameraState + OcclusionWorld>(world: &mut W, camera: CameraRef) { todo!() }

/// F6 [fixed]. The release: each registered probe unregistered and cleared.
#[doc(alias = "func_80113410")]
pub fn release_collision<W: CameraState + OcclusionWorld>(world: &mut W, camera: CameraRef) { todo!() }

/// F7 [fixed]. Whether the segment `from`-`to` (margin 50, wall mask) is free.
#[doc(alias = "func_8011349C")]
pub fn path_is_free<W: CollisionWorld>(world: &mut W, from: &Vec3, to: &Vec3) -> bool { todo!() }

/// F8 [fixed]. Pushes `position` out of the walls once (1.5 times the push,
/// unless the push is shorter than a threshold).
#[doc(alias = "func_801134F0")]
pub fn push_out<W: CollisionWorld>(world: &mut W, position: &mut Vec3, radius: f32) { todo!() }

/// F9 [fixed]. The slide: removes from `end` the normal's part of the change
/// between the old and the new move.
#[doc(alias = "func_801135D0")]
pub fn slide(old_start: &Vec3, old_end: &Vec3, start: &Vec3, end: &mut Vec3, normal: &Vec3) { todo!() }

/// F10 [fixed]. The placement while the camera updates now: `to` stopped at
/// the walls (margin 45) [the camera is not read].
#[doc(alias = "func_80113640")]
pub fn place_directly<W: CollisionWorld>(world: &mut W, from: &Vec3, to: &mut Vec3) { todo!() }

/// F11 [fixed]. The move from `start` to `end` through the walls: `start`
/// pushed out; nothing more when the two are closer than a threshold (the
/// oracle build returns there; the decomp's C omits the return, Q-4b3-11);
/// the segment, or the sweep (3 steps) when it hits nothing; on a hit the
/// triangle into the clip planes (`ClipPlanes::store_triangle` with the
/// last hit's vertices), the slide, and the segment again.
#[doc(alias = "func_80113688")]
pub fn resolve_move<W: CameraState + CollisionWorld + SpatialWorld>(world: &mut W, camera: CameraRef, start: &mut Vec3, end: &mut Vec3) { todo!() }

/// F12 [fixed]. The avoidance angle at a probe's point: on a hit between the
/// target and `point`, 95 minus the angle between the view's direction and
/// the hit's normal, `None` when it faces away [O6: the out-pointer is
/// written only with 1].
#[doc(alias = "func_801137E4")]
pub fn avoidance_angle<W: CollisionWorld>(world: &mut W, target: &Vec3, position: &Vec3, point: &Vec3) -> Option<f32> { todo!() }

/// F13 [fixed]. The escape behind: the sweep of kind 0 from the target
/// sphere with the mask of walls and water; whether it found a free line
/// (the modes read it; P4-06: Q-4dL1-45).
#[doc(alias = "func_801138F4")]
pub fn escape_behind<W: CameraState + CollisionWorld + PlayerWorld>(world: &mut W, camera: CameraRef) -> bool { todo!() }

/// F14 [fixed]. The modes' avoidance (103 lines; helpers C10): nothing when
/// the player cannot be avoided or the component is disabled; the yaw: the
/// blocked sides decide a side, the angle at its probe's point, a turn
/// request when the turned point is free, else the nudge back; the pitch:
/// the same with the other two probes, returned clamped to 10.
#[doc(alias = "func_80113978")]
pub fn avoid_walls<W: CameraState + CollisionWorld + PlayerWorld + ViewWorld>(world: &mut W, camera: CameraRef, yaw: bool, pitch: bool) -> f32 { todo!() }

/// F15 [fixed]. The probes of a frame: per probe the point at the sphere's
/// radius in the view's direction (the view's camera-to-world matrix), the
/// occlusion's visibility for the pane, the blocked frame and the streak;
/// then the count of streaks of four or more.
#[doc(alias = "func_80113D30")]
pub fn update_probes<W: CameraState + PlayerWorld + ViewWorld + OcclusionWorld + ClockWorld>(world: &mut W, camera: CameraRef) { todo!() }

// =================================================================== state methods

impl CameraCollision {
    /// F16 [fixed]. The frame's start position.
    #[doc(alias = "func_8011347C")]
    pub fn remember_position(&mut self, position: &Vec3) { todo!() }
    /// F17 [fixed]. Counts the frames with four or more blocked probes;
    /// `true` from the fifth; `false` (no count) while disabled.
    #[doc(alias = "func_801138A0")]
    pub fn blocked_long(&mut self) -> bool { todo!() }
    /// F18 [fixed]. Stores the flag as the caller's byte.
    #[doc(alias = "func_8011396C")]
    pub fn set_disabled(&mut self, value: i32) { todo!() }
}
```
