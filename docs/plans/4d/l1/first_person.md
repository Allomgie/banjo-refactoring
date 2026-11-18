# Plan: bt_game::subsystems::camera::modes::{first_person, spline} (from overlays/nc/ba/1p.c, overlays/nc/ba/spline.c, decomp dd255b2)

Group L1, unit 3 of 8. Progress note, the shared items (F1 to F4, T1)
and the group questions: `modes.md`. The F and T ids run on from units 1
and 2.

## 1. Summary

**`first_person`**: the first-person view's camera. It is no row of the
mode table: while the dynamic camera's first-person byte is set, the root
lets it override the frame's pose (F69). It blends from the third-person
pose to the head (entering), holds the head's pose (viewing), and blends
back (leaving), scaling the sway with the blend and telling the player
(interrupts 0x62, 0x63) once when the view reaches or leaves the head.
The head's pose comes from 4c's and 4d's first-person states.

**`spline`**: row 14, a camera on a map path. A camera trigger prop
attaches it (F87, F88): the path at the trigger, the parameter nearest
the camera, then each frame the parameter slides so that the camera stays
500 to 550 from the focus; it blends in from where the camera was, and
lets go at a path end that does not hold.

Shape (R-leaf, R-hook): free functions `(world, camera)`; components
`FirstPersonView` (T15) and `SplineCamera` (T16) as fields of
`DynamicCamera` (Q-4dL1-43); the first person's state a newtype (T14),
the pace an enum (T17).

**What S5 may call (group brief).** S5 (`states::first_person::camera`,
the `bs/firstp` part) calls, through interface F3's `CameraWorld` methods
with the player's `Option<CameraRef>`: F68 `begin_view`, F70
`set_smooth`, F72 `set_head_position`, F73 `set_head_angles`, F76
`state`; nothing else (these are the five entry points `bs/firstp.c`
calls, by a search of its sources). F74, F77, F78 are 4c's (`ba/fpctrl`, `ba/egg/aim`);
F67, F69, F71, F79 are the root's; F72 and F73 are also called by the
rest state (`bs/rest`) and 4c's `ba/fpctrl`. S5 must not write the
component directly (it is the dynamic camera's, R-field).

## 2. Contract (ids C)

| Id | Original (callers) | Reads / writes | Calls | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `ncba1p_entrypoint_1` (the root: four sites, creation, reset and copy of the dynamic camera) | w the view (all but the head when the check holds) | `player_camera` F3 `check_first_person_interrupt`, `Spring::set_limits` | none | – | none | – | – | – |
| C2 | `_3` (the root, each frame with the first-person byte set) | rw the view; the pose in and out | `Sway::set_enabled(0)`, F64 to F66 | none | the state as stored | none | – | the pose: the dynamic camera's +0x74, +0x80 in `$a1`, `$a2` | – |
| C3 | `func_80800008`, `func_8080004C`, `func_808000A0`, `func_80800230`, `func_808003DC` (C2, C4) | rw timer, state, `message_sent`, the poses | `step_timer`, `Sway::set_scale`, `remap_cosine_eased_twice`, `signed_angle_difference`, `normalize_degrees`, the vector lerp, `distance`, `Spring::approach_linearly(…, 120)`, 4c `send_interrupt`, F71 | none | – | none | – | – | the reply of the interrupt (unread) |
| C4 | `_5` (the root: `func_80110BF0` with 1, `func_80110C2C` with 3; F64, F65, F68 with 2 and 4) | rw state, timer, `message_sent`, the start and current pose | F63, `DynamicCamera::set_first_person`, `position`, `rotation`, `Sway::set_scale` | none | – | none | state: literals 1 to 4 (no data, no pointer: the five call sites read) | – | – |
| C5 | `_2` (`bs/firstp`), `_4` (`bs/firstp`, `ba/spin`) | w state, smooth | F71, F69 with a scratch pose | **V15** | – | `_4`: the word stored as its low byte | smooth: literals 0 and 1 (O5: the three call sites read; no table, no pointer reaches `_4`) | the camera in `$a0` | F68's scratch pose |
| C6 | `_6`, `_7`, `_8` (`bs/firstp`, `bs/rest`, `ba/fpctrl`, `ba/egg/aim` (`_7`, `_8`), the root `func_80110BF0` (`_6`, `_7`)) | rw the head's pose | `normalize_degrees` ×3, `vec3::copy` | V15 | – | none | the states' vectors | `_6`: the vector passes through in `$a1` [D]; `_8`: out-pointer [O6] | – |
| C7 | `_9` (no caller), `_10` (`bs/firstp`, `ba/fpctrl`, `core2/1E66990`, `core2/1ECE0B0`, the root `func_80110C2C` without an argument: `$a0` is its dynamic camera, asm read, Q-4b3-12), `_11`, `_12` (`ba/fpctrl`), `_13` (the root) | r the view; `_12` w timer | – | V15 | – | none | – | `_13`: out-pointers [O6] | – |
| C8 | `func_8080002C_ncbaspline`, `ncbaspline_entrypoint_1` (the root, two sites), `_3` (row 14 exit) | w the component | – | none | – | none | – | `_1`, `_3`: the camera passes through to `func_8080002C` [D] | – |
| C9 | `_2`, `_4` (row 14) | rw the component | `set_target_mode`, `set_spring`, `position`, F84, the path's position, `remap_clamped`, `delta`, the vector lerp, `set_position`, `focus`, `rotation_from`, `set_rotation` | none | – | none | – | – | – |
| C10 | `func_80800008`, `func_80800130`, `func_8080017C`, `func_80800318` (C9, C11) | rw speed, t | 4b-2 the path of an id, `Target::mode`, `set_target_mode`, `focus`, `path_parameter` (4b-2's name on a `PathId`), `path_position`, `path_arc_length(…, 15)`, `closest_point_on_line`, `advance_path_parameter`, `distance`, `remap_clamped`, `delta` | none | – | none | – | `func_80800008`: the result passes through in `$v0` [D] | – |
| C11 | `_5`, `_6` (4b-3's `1E7EE40` trigger facades), `_7` (F87), `_8` (4b-3 `apply_camera_volume`) | rw trigger, the component | 4c `movement_class`, 4b-1 `camera_path_of_selector`, `camera_path_node_id`, `player_position`, 4b `first_prop_with_id(id, Some(cube))`, 4a prop position and ends, `DynamicCamera::mode`, L8 `find_path_at_point`, 4b-2 `visible_path_parameter(…, 0x20020)`, F84, `switch_mode(14)`, 4c `enter_spline_camera(player, 1)` | none (no prop: nothing) | – | none | the trigger prop: map data; `_5`'s two further words unread | `_6`: the prop's halfword +8 | `_5`'s unread words |

**Exceptions.** O6: F74, F79 return what the C writes through
out-pointers; F84 returns the C's 0/1/2 as T17. D7: none. O7: F71's
message before the state's store; F88's mode read before the start
position's copy (both kept).
**Undefined locals (asm checked):** none in either TU (the spline's
`pos` is written by the prop read before any use; the first person's
scratch pose in F68 is written by F69 before it is read).

## 3. State

| Original | Class | Becomes |
|---|---|---|
| component 0 (0x54) | the dynamic camera's | `FirstPersonView` (T15), field `first_person_view` (Q-4dL1-43) |
| component 17 (0x30) | the dynamic camera's | `SplineCamera` (T16), field `spline` |
| `ncba1p_entrypoint_0`, `ncbaspline_entrypoint_0` | size functions | dropped (D-20) |

## 4. Types and 5. Functions

```rust
//! `camera::modes::first_person` (`overlays/nc/ba/1p.c`): the first-person
//! view's camera, an override of the dynamic camera's pose that blends in
//! from the third-person pose to the head and back out. No mode-table row:
//! the root runs F69 in its update while the first-person byte is set.
//! Unit 3 (`first_person.md`).

use super::ModeWorld;
use crate::g3::camera::CameraRef;
use crate::player_camera::PlayerCameraWorld;
use crate::outside::PacingWorld;
use bt_core::math::vec3::Vec3;

/// T14. The view's state (+0x4C, `s32`) [O2: a newtype; the root passes 1
/// and 3, 4c's states compare with 2 and 3; F71 stores any value].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FirstPersonState(pub i32);

impl FirstPersonState {
    pub const OFF: Self = Self(0);
    pub const ENTERING: Self = Self(1);
    pub const VIEWING: Self = Self(2);
    pub const LEAVING: Self = Self(3);
    pub const LEFT: Self = Self(4);
}

/// T15. Component 0 (0x54 bytes).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FirstPersonView {
    /// +0x00, +0x0C: the pose this override produces.
    pub position: Vec3,
    pub rotation: Vec3,
    /// +0x18, +0x24: the head's pose (set by 4c's and S5's states).
    pub head_position: Vec3,
    pub head_angles: Vec3,
    /// +0x30, +0x3C: the pose the blend starts from.
    pub start_position: Vec3,
    pub start_rotation: Vec3,
    /// +0x48: the blend's time, 1 down to 0.
    pub timer: f32,
    /// +0x4C.
    pub state: FirstPersonState,
    /// +0x50: the viewing state turns towards the head (1) or copies it [O1:
    /// stored as the caller's byte].
    pub smooth: u8,
    /// +0x51: the blend's message was sent [O1: 0/1].
    pub message_sent: u8,
}

/// The world of the first-person camera.
pub trait FirstPersonWorld: ModeWorld + PlayerCameraWorld + PacingWorld {}
impl<W: ModeWorld + PlayerCameraWorld + PacingWorld> FirstPersonWorld for W {}

/// F61 (helper). The camera of a world method's `Option` (interface F3:
/// 4c's callers pass `dynamic_camera_of(player)`); `None` panics with
/// `site` (row V15: the C writes through NULL).
pub fn require(camera: Option<CameraRef>, site: &'static str) -> CameraRef { todo!() }

/// F62. Whether two points lie closer than 40.
#[doc(alias = "func_80800008_ncba1p")]
pub fn is_near(a: &Vec3, b: &Vec3) -> bool { todo!() }

/// F63. Sends the interrupt `message` to the player once per blend.
#[doc(alias = "func_8080004C_ncba1p")]
pub fn send_once<W: FirstPersonWorld>(world: &mut W, camera: CameraRef, message: i32) { todo!() }

/// F64. Entering: the timer steps down; the sway scaled by it; the position
/// eased from the start to the head, each angle from the start by the eased
/// signed difference; at timer 0 the state `VIEWING`; within 40 of the head
/// the message 0x62 once; the pose out.
#[doc(alias = "func_808000A0_ncba1p")]
pub fn step_entering<W: FirstPersonWorld>(world: &mut W, camera: CameraRef, position: &mut Vec3, rotation: &mut Vec3) { todo!() }

/// F65. Leaving: as F64 from the head towards the incoming pose, the sway
/// scaled by `1 - timer`; at timer 0 the state `LEFT`; farther than 40 from
/// the head the message 0x63 once; the pose out.
#[doc(alias = "func_80800230_ncba1p")]
pub fn step_leaving<W: FirstPersonWorld>(world: &mut W, camera: CameraRef, position: &mut Vec3, rotation: &mut Vec3) { todo!() }

/// F66. Viewing: the sway scaled by 0; the head's position; the rotation
/// turned towards the head's angles at 120 (the spring's linear approach)
/// or copied; the pose out.
#[doc(alias = "func_808003DC_ncba1p")]
pub fn step_viewing<W: FirstPersonWorld>(world: &mut W, camera: CameraRef, position: &mut Vec3, rotation: &mut Vec3) { todo!() }

/// F67. The set-up (the root's creation, reset and copy): unless the
/// player camera's first-person check (`player_camera` F3) holds, the
/// component cleared, `OFF`, smooth, no message; then the spring's limits.
#[doc(alias = "ncba1p_entrypoint_1")]
pub fn set_up<W: FirstPersonWorld>(world: &mut W, camera: CameraRef) { todo!() }

/// F68. `VIEWING` with no smoothing, then one F69 with a scratch pose
/// (discarded) [interface F3 `begin_first_person_view`].
#[doc(alias = "ncba1p_entrypoint_2")]
pub fn begin_view<W: FirstPersonWorld>(world: &mut W, camera: CameraRef) { todo!() }

/// F69. The override of the frame's pose: in a state other than `OFF` and
/// `LEFT` the sway off first; then F64, F66 or F65 by the state.
#[doc(alias = "ncba1p_entrypoint_3")]
pub fn apply<W: FirstPersonWorld>(world: &mut W, camera: CameraRef, position: &mut Vec3, rotation: &mut Vec3) { todo!() }

/// F70. The smoothing byte (the value's low byte) [interface F3
/// `set_first_person_byte_50`; O5: the callers pass 0 and 1].
#[doc(alias = "ncba1p_entrypoint_4")]
pub fn set_smooth<W: FirstPersonWorld>(world: &mut W, camera: CameraRef, smooth: u8) { todo!() }

/// F71. A state change: leaving `ENTERING` or `LEAVING` for another state
/// sends its message once; `ENTERING`: first person on, the start (and the
/// current) pose from the current pose after `LEAVING`, else from the
/// dynamic camera's; timer 1, no message; `LEAVING`: timer 1, no message;
/// `LEFT`: the sway scaled by 1, first person off; then the store.
#[doc(alias = "ncba1p_entrypoint_5")]
pub fn set_state<W: FirstPersonWorld>(world: &mut W, camera: CameraRef, state: FirstPersonState) { todo!() }

/// F72, F73, F74. The head's position [D: K&R, the source passes through
/// in the second register]; its angles, each normalised; the angles
/// [interface F3 `set_first_person_position`, `_angles`,
/// `first_person_angles`].
#[doc(alias = "ncba1p_entrypoint_6")]
pub fn set_head_position<W: FirstPersonWorld>(world: &mut W, camera: CameraRef, position: &Vec3) { todo!() }
#[doc(alias = "ncba1p_entrypoint_7")]
pub fn set_head_angles<W: FirstPersonWorld>(world: &mut W, camera: CameraRef, angles: &Vec3) { todo!() }
#[doc(alias = "ncba1p_entrypoint_8")]
pub fn head_angles<W: FirstPersonWorld>(world: &mut W, camera: CameraRef) -> Vec3 { todo!() }

/// F75. The produced rotation's yaw. No caller in the game (decomp
/// `dd255b2`).
#[doc(alias = "ncba1p_entrypoint_9")]
pub fn yaw<W: FirstPersonWorld>(world: &mut W, camera: CameraRef) -> f32 { todo!() }

/// F76. The state [interface F3 `first_person_state`].
#[doc(alias = "ncba1p_entrypoint_10")]
pub fn state<W: FirstPersonWorld>(world: &mut W, camera: CameraRef) -> FirstPersonState { todo!() }

/// F77, F78. The blend's timer [interface F3 `first_person_float_48` and
/// its setter].
#[doc(alias = "ncba1p_entrypoint_11")]
pub fn timer<W: FirstPersonWorld>(world: &mut W, camera: CameraRef) -> f32 { todo!() }
#[doc(alias = "ncba1p_entrypoint_12")]
pub fn set_timer<W: FirstPersonWorld>(world: &mut W, camera: CameraRef, timer: f32) { todo!() }

/// F79. The produced pose [O6: out-pointers].
#[doc(alias = "ncba1p_entrypoint_13")]
pub fn pose<W: FirstPersonWorld>(world: &mut W, camera: CameraRef) -> (Vec3, Vec3) { todo!() }
```

```rust
//! `camera::modes::spline` (`overlays/nc/ba/spline.c`), row 14: a camera on
//! a map path (4b-2's paths), attached by a camera trigger, sliding along
//! the path to stay 500 to 550 from the player. Unit 3 (`first_person.md`).

use super::ModeWorld;
use crate::g3::camera::CameraRef;
use crate::g3::iface::types::NodePropRef;
use crate::outside::CameraPathWorld;
use bt_core::math::vec3::Vec3;

/// T16. Component 17 (0x30 bytes).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SplineCamera {
    /// +0x00: the path's id; -1 for none [O4: the C's -1].
    pub path: i32,
    /// +0x04: the speed along the path.
    pub speed: f32,
    /// +0x08: the parameter on the path, 0 to 1.
    pub t: f32,
    /// +0x0C: the camera's position at the attach.
    pub start_position: Vec3,
    /// +0x18: the blend from the start position to the path, 0 to 1.
    pub blend: f32,
    /// +0x1C: the path's point at the attach.
    pub rail_position: Vec3,
    /// +0x28: the trigger's node id; 0 none, -1 left [O4].
    pub trigger: i32,
    /// +0x2C: 1 at the attach, 2 from the first update [O1].
    pub phase: u8,
    /// +0x2D: the dynamic mode at the attach (stored, never read).
    pub previous_mode: u8,
    /// +0x2E, +0x2F: the path's start and end hold the camera (the trigger
    /// prop's ends 1 to 3) [O1].
    pub keep_at_start: u8,
    pub keep_at_end: u8,
}

/// T17. F84's result [O2: the C's 0, 1, 2].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SplinePace {
    /// 0: an end that does not hold was reached.
    Release,
    /// 1: moving, or the two probes are within 3 of each other.
    Moving,
    /// 2: in the band, no speed.
    Still,
}

/// The world of the spline mode.
pub trait SplineWorld: ModeWorld + CameraPathWorld {}
impl<W: ModeWorld + CameraPathWorld> SplineWorld for W {}

/// F80. Clears the component (no path, no trigger) [merged: the set-up
/// `_1` and the exit `_3` forward to it, D: K&R, the camera passes
/// through].
#[doc(alias = "func_8080002C_ncbaspline")]
#[doc(alias = "ncbaspline_entrypoint_1")]
#[doc(alias = "ncbaspline_entrypoint_3")]
pub fn reset<W: SplineWorld>(world: &mut W, camera: CameraRef) { todo!() }

/// F81. Target mode 1; the spring.
#[doc(alias = "ncbaspline_entrypoint_2")]
pub fn enter<W: SplineWorld>(world: &mut W, camera: CameraRef) { todo!() }

/// F82. The focus as target mode 1 gives it, the target mode restored.
#[doc(alias = "func_80800130_ncbaspline")]
pub fn focus_in_mode_1<W: SplineWorld>(world: &mut W, camera: CameraRef) -> Vec3 { todo!() }

/// F83. How far the camera is along the path from the focus: at a path
/// end (the focus's nearest parameter exactly 0 or 1), the distance from
/// `position` to the focus's projection on the end's tangent line (400
/// long); else the arc length between the nearest and the current
/// parameter (15 steps). [`func_80800008` (the path of the id, D: the
/// result passes through) is merged into the path calls.]
#[doc(alias = "func_8080017C_ncbaspline")]
#[doc(alias = "func_80800008_ncbaspline")]
pub fn distance_along<W: SplineWorld>(world: &mut W, camera: CameraRef, focus: &Vec3, position: &Vec3) -> f32 { todo!() }

/// F84. The pace: probes 1000 ahead and behind; when their distances to
/// the focus differ by more than 3: the speed towards the nearer one,
/// remapped above 550 (550..650 to 0..1500) or below 500 (400..500 to
/// 1500..0); the speed eased by 0.08 when it grows, else set; the parameter
/// advanced; at an end that does not hold, `Release`.
#[doc(alias = "func_80800318_ncbaspline")]
pub fn pace<W: SplineWorld>(world: &mut W, camera: CameraRef, position: &Vec3) -> SplinePace { todo!() }

/// F85. With a path: phase 1 becomes 2; when the trigger left (-1) or the
/// pace releases, the trigger cleared and nothing more; else the path's
/// point, blended in from the start position while the blend is below 1
/// (`blend += 30 * delta * ease`), the position, look from the focus.
#[doc(alias = "ncbaspline_entrypoint_4")]
pub fn update<W: SplineWorld>(world: &mut W, camera: CameraRef) { todo!() }

/// F86. A trigger left: the trigger -1 when set [4b-3's
/// `leave_spline_path`; the C's two further arguments are not read].
#[doc(alias = "ncbaspline_entrypoint_5")]
pub fn leave_path<W: SplineWorld>(world: &mut W, camera: CameraRef) { todo!() }

/// F87. A trigger entered: F88 with the trigger prop's camera path
/// [4b-3's `enter_spline_path`].
#[doc(alias = "ncbaspline_entrypoint_6")]
pub fn enter_path<W: SplineWorld>(world: &mut W, camera: CameraRef, prop: NodePropRef) { todo!() }

/// F88. Unless the player's movement class is 4: for a trigger node other
/// than the held one, while the held one is not -1: the trigger's prop near
/// the player (4b `first_prop_with_id`), its ends, the mode, the start
/// position, the path at the prop, the nearest visible parameter, phase 1,
/// the rail point; when the pace moves: mode 14 and 4c's spline camera on;
/// else the trigger cleared. Nothing without a prop.
#[doc(alias = "ncbaspline_entrypoint_7")]
pub fn attach<W: SplineWorld>(world: &mut W, camera: CameraRef, path: i32) { todo!() }

/// F89. Whether no trigger is held (below 1) [4b-3's `spline_finished`].
#[doc(alias = "ncbaspline_entrypoint_8")]
pub fn finished<W: SplineWorld>(world: &mut W, camera: CameraRef) -> bool { todo!() }
```

| Id | Original(s) | Rust item | Kind | Contract row | fixed/preferred |
|---|---|---|---|---|---|
| – | `ncba1p_entrypoint_0`, `ncbaspline_entrypoint_0` | the components' sizes | dropped (D-20) | – | fixed |
| F61 | – | `first_person::require` | helper (V15) | C5 to C7 | preferred |
| F62 to F66 | `func_80800008_ncba1p`, `func_8080004C`, `func_808000A0`, `func_80800230`, `func_808003DC` | `is_near`, `send_once`, `step_entering`, `step_leaving`, `step_viewing` | ported | C3 | fixed |
| F67 to F79 | `ncba1p_entrypoint_1` to `_13` | `set_up`, `begin_view`, `apply`, `set_smooth`, `set_state`, `set_head_position`, `set_head_angles`, `head_angles`, `yaw`, `state`, `timer`, `set_timer`, `pose` | ported | C1, C2, C4 to C7 | fixed |
| F80 | `func_8080002C_ncbaspline` (+ `ncbaspline_entrypoint_1`, `_3`) | `spline::reset` | ported; `_1` and `_3` merged (each forwards its camera to it, K&R; §6.7) | C8 | fixed |
| F81 | `_2` | `enter` | ported | C9 | fixed |
| F82 to F84 | `func_80800130`, `func_8080017C` (+ `func_80800008`), `func_80800318` | `focus_in_mode_1`, `distance_along`, `pace` | ported; `func_80800008` (the path of the held id) merged into the path calls | C10 | fixed |
| F85 to F89 | `_4` to `_8` | `update`, `leave_path`, `enter_path`, `attach`, `finished` | ported | C9, C11 | fixed |

33 functions: 28 ported (F62 to F89), 2 dropped (the sizes), 3 merged
(`ncbaspline_entrypoint_1`, `_3` into F80; `func_80800008_ncbaspline`
into the path calls of F83, F84, F85, F88). F61 is a helper without an
original. No caller in the game: F75. No function of the unit is without
C.

## 6. The cut

Two files (the mapping's modules): `modes/first_person.rs`,
`modes/spline.rs`. The first person stays a mode module although no
table row names it: it is the dynamic camera's component and the
mapping's `camera::modes::first_person`. The spline's path helpers stay
private to it; L8's `SplineFollower`/`TimedSpline` are not used here
(Q-4dL1-31).

## 7. Idioms

- **I1 (fixed). The pose in and out.** F69 takes the pose as `&mut Vec3`
  pairs (the C's in-out pointers into the dynamic camera); F64 to F66
  write it only where the C does; F68 passes locals it drops.
- **I2 (fixed). The state machine.** `set_state` (F71) is the only
  writer of the state besides F67's clear; its order (leaving message,
  entry work, store) is the C's (O7). `FirstPersonState` keeps the C's
  integer; values outside 0 to 4 are stored and fall through every test
  as in the C.
- **I3 (fixed). The messages.** F63 sends once per blend
  (`message_sent`), reset by F71 when a blend starts.
- **I4 (fixed). The spline's pace.** F84's comparisons are strict as the
  C's (difference above 3; distance above 550, below 500); the speed
  eases only when its magnitude grows; the release tests compare `t`
  with exactly 0 and 1 (what `advance_path_parameter` clamps to).
- **I5 (fixed). The path id.** The component holds the path's id
  (`i32`, -1 none), not a reference; each use asks 4b-2 for the path
  (the C's `func_80800008`), so no borrow outlives a call.
- **I6 (preferred). The world methods with `Option<CameraRef>`** (4c's
  and 4d's callers) call F61 then the module function; the root calls
  the module functions with its `CameraRef`.

## 8. Names

| Id | Original | Rust |
|---|---|---|
| N1 | interface F3 `set_first_person_byte_50(i32)`, `first_person_float_48`, `set_first_person_float_48` | `set_smooth(u8)`, `timer`, `set_timer` |
| N2 | interface F3 `set_first_person_position`, `set_first_person_angles`, `first_person_angles` | `set_head_position`, `set_head_angles`, `head_angles` (the head's pose; the produced pose is `pose`) |
| N3 | interface F3 `first_person_state -> i32` | `state -> FirstPersonState` |
| N4 | 4b-3 `set_up_first_person`, `first_person_pose(&mut, &mut)`, `set_first_person_mode(i32)`, `store_first_person_pose(&, &)` | `set_up`, `apply`, `set_state(FirstPersonState)`, `pose() -> (Vec3, Vec3)` (the C writes the root's vectors: an output). These and N1 to N3 are L1's free functions; the `CameraWorld` methods that forward to them keep 4b-3's names (`set_up_first_person`, `apply_first_person`, `set_first_person_state`, `first_person_pose`, `set_first_person_position`, `set_first_person_angles`, `first_person_state`), each naming its free function in its doc (part A's request, 2026-11-18) |
| N5 | 4b-3 `set_up_spline`, `enter_spline_path(camera, node)`, `leave_spline_path(camera, node)`, `spline_finished` | `reset`, `enter_path(camera, prop)`, `leave_path(camera)` (the prop is unread), `finished`; the forwarding `CameraWorld` methods keep 4b-3's `set_up_spline`, `enter_spline_path`, `leave_spline_path`, `spline_finished` |
| N6 | `unk_2D`, `unk_2E`, `unk_2F` | `previous_mode`, `keep_at_start`, `keep_at_end` |

## 9. For the specification and the adapter

- **Thresholds:** F62 distance 40 (equal: not near); F64/F65 timer 0
  exactly; F84 the difference 3, the distances 400, 500, 550, 650 (equal
  and one ulp each side), `t` at 0 and 1 with each sign of the speed and
  each hold flag; F85 blend 1 (equal), the blend's second test; F88
  movement class 4, trigger equal to the held id, held id -1, the ends
  0 to 4.
- **Stubs, in order:** C3's interrupt (once per blend); C4's dynamic
  camera calls; C11's lookups (the cube search before the prop calls),
  then the pace and the mode switch.
- **Adapter:** the components at their offsets (T15, T16 docs); `_6`'s
  vector from `$a1` [D]; `_13` and `_8` through out-pointers.
- **Panics (DEVIATIONS rows):** V15 "first person: no camera
  (`<original>`)", one message per world method (`_2`, `_4`, `_6` to
  `_8`, `_10` to `_12`): 4c's callers pass `camera_of(player)`, which the
  C uses unchecked (a null read: a crash on the console too). Every
  player has a camera while in the first-person states (4c), so play
  does not reach it as read; glitch candidate only for a state run
  without a camera, which is not known to happen.

## 10. Considered and rejected

- **The first person's state as an enum:** F71 stores any value and the
  callers compare with literals; an enum would narrow the domain
  without evidence that no value outside 0 to 4 arrives (O5). A newtype
  with constants keeps it.
- **Using L8's spline followers for the spline mode:** the C calls 4b-2's
  path functions directly, with its own pace; a follower would change the
  call order. Rejected (Q-4dL1-31).
- **Folding F64 and F65 into one blend function:** their message
  conditions, sway scale and end states differ; two functions keep the
  C's order readable.

## 11. Open questions

- **Q-4dL1-48 (against the interface plan F3 and 4b-3's R-leaf list).**
  The first person's and the spline's names and types as N1 to N5: the
  smoothing a `u8` (the C stores the low byte; the callers pass 0 and
  1), the state a `FirstPersonState`, the root's pose call an output, the
  spline's leave without the unread prop. Options: (a) as declared; (b)
  the interface names kept, the types changed. Recommendation (a).
  **Answered (2026-11-18, P2-105):** (a): L1's names and types (N1 to N5)
  are accepted; the interface's F3 rows and 4b-3's R-leaf list follow.
- **Q-4dL1-49 (answer to Q-4b3-12).** The root's call of `_10` without an
  argument passes its dynamic camera (`$a0` is the root function's own
  argument at the call; asm read). 4b-3's plan (the camera passes
  through) is right; the port passes the camera.
  **Settled (2026-11-18, P3-08):** settled by this unit: the root passes
  its dynamic camera, 4b-3's planned form.
- **Q-4dL1-50 (demand on 4b-2, 4b-1, 4a, 4c; see `modes.md` §G).** The
  spline's calls of `CameraPathWorld` (paths by id, the camera trigger
  lookups, the prop's ends and selector) and 4c's `movement_class`,
  `enter_spline_camera`. Recommendation: the owners adopt the
  signatures of `outside.rs` or name theirs.
  **Answered (2026-11-18, P4-05):** the owners apply them (4b-2 the
  paths by id; 4b-1, 4a and 4c their parts, `modes.md` §G3) under the
  signatures of `outside.rs` or their own names; applied by the owners'
  plan editors.

## 12. Checks

- Declarations: both files compile in `workers/p4d/l1` (`cargo check`, no
  error).
- Tally: 33 of the mapping's 33 functions accounted for (§5).
- Callers: a search of the decompilation's sources for each entry point;
  the root's `_10` call by its assembly.
- S5's calls: the five entry points `bs/firstp.c` calls (search).
- Not checked: the oracle (no gate); 4b-2's path functions beyond their
  plan names; whether a first-person state can run without a camera
  (V15).
