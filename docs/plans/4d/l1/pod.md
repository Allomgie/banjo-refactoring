# Plan: bt_game::subsystems::camera::pod (from overlays/nc/pod.c, overlays/ca/pod.c, decomp dd255b2)

Group L1, unit 6 of 8. The group's progress note, the group section and
the group-wide questions are in `modes.md`. The pod's sub-cameras are
units 7 (`pod_dialog.md`, `pod::dialog`) and 8 (`pod_node_cam.md`,
`pod::node_cam`, `pod::fixed`); the helpers they share live here.

## 1. Summary

The pod is the scripted camera of controller mode 8: a record the camera
holds while it is in that mode, with one sub-camera (dialog, node or
fixed), a target marker whose actor hears the sub-camera's events, a flag
word (letterbox, player freeze, frame pacing, how to leave), and the pose
and lens the sub-camera hands it each frame. `ca/pod` is a set of 23
facades that do the same on the main player's camera; about 150 actors
of wave 5 call them, and wave 5 calls `nc/pod`'s entry points directly.

Shape: `Pod` (S1) is held by the root's `Camera` as `Option<Box<Pod>>`
(demand on 4b-3, Q-4dL1-20); its sub-camera is one enum (T5) in place of
three handles and a kind byte (D-20). Field-only entry points are `impl
Pod` methods (R-object); everything that touches the world is a free
function `(world, camera)` that looks the pod up again after each call
into the world (§7, I1), because the sub-camera's events can leave the
pod in the middle of its own update.

## 2. Contract (ids C)

| Id | Original (callers) | Reads / writes | Calls | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `ncpod_entrypoint_0` (root `set_mode` into 8) | w every field but +0x3F | root `pane_of_player`; `min_retraces`; `fov`, `zoom` of the pane | none | – | none | player: the camera's slot | the handle from the `Box` (D-20; `_2`'s table) | +0x3F (never written or read) |
| C2 | `ncpod_entrypoint_1` (root `set_mode` out of 8, `free_camera`) | r flags, letterbox, saved lens, saved pacing; frees the sub-camera | `pane_of_player`; C9 (kind 0); C10 if letterbox; `set_fov`, `set_zoom` unless `KEEP_VIEW`; `set_min_retraces`; C4 | none | – | none | – | the box leaves `Camera::pod` | – |
| C3 | `func_80800000`, `func_80800038` (C11, C12) | rw `player_frozen` | `set_control_lock(player, 2 / 0)` when it changes | none | – | none | – | – | – |
| C4 | `func_8080006C`, `func_808000AC` (C13, C12, C2) | r `NO_SKIP`; rw `skip_hooked` | `current_map`, `start_cutscene(map, 0x79)`; `end_cutscene` | none | – | none | – | – | the pod handed to `end_cutscene` (no parameter, [D]) |
| C5 | `_3`, `_4`, `_8` to `_11`, `_13` (C13; wave 5; sub-cameras' `_8`, `_9`, `_11` each frame) | one field each (`_8`: pose, then `pose_set` = 1) | – | none | `_3`: the int stored as `u16`, read back as `s16` by `_18` | none (`as i16` on a literal) | owners: literals 1, 0xB from here; 0x8 to 0x2B from wave 5's `capod_2` | – | `_11`'s result (none; no reader) |
| C6 | `func_808002E8` (+ the copies of units 8) | r the marker's stamp number | – | **the marker read when the marker is none and the number is not -1 (V2)** | the number as `u32` vs. the 15-bit stamp | none | pod: set together by C8, or none/-1 | the marker pointer ↔ `MarkerId` | – |
| C7 | `func_80800314` (C6's dispatcher) | r `owner`; r the node camera's flags | owner 1: `end_cutscene` if `END_CUTSCENE`, C12 (leave, keep false) unless `HOLD_AT_END` (event 11 only); owner 6: L3 `leave_for_mode(event, argument)` | **owner 1 without a node camera (V3)** | – | none | owners 0, 1, 6, 0xB have cases | – | – |
| C8 | `_5` (sub-cameras' events), `_6` (`capod_0`), `_7` (C13, C16) | r target; `_7` w target and number | `_5`: C6; set the reply pointer; `send_to_marker`; C7 unless 4 or 5. `_6`: C6, pointer, send | the marker reads of C6 | the answer as it is (4, 5 end it) | none | events 11, 12, 14 (node camera), 0x58, 0xAC (dialog), 0x57 (L3 via `capod_0`); reply: the dialog's block or none; L3: its marker | the reply pointer from `PodReply` | – |
| C9 | `_12` (C2, C14, C15, C16; node camera's release; `capod_8`) | rw `camera` | the old sub-camera's free, the new one's creation (dialog `_2`, node `_0`, fixed `_0`) | none | the kind stored as its low byte | none | literals 0 to 3 (wave 5's `capod_8`: 0 and 1) | the three handles and +0x41 from the enum | – |
| C10 | `_14` (root `update_camera` in mode 8) | r `camera`, `pose_set`, pose, lens | the sub-camera's update; unless it answered 4 and `pose_set`: `set_camera_pose`, `set_fov`, `set_zoom` | none | – | none | – | – | – |
| C11 | `func_808007D8` (`_19`), `_15` (C2, C11, C12) | `_15` rw `letterbox` | C3; `set_min_retraces(4 / 3)` if pacing bits; `_15`: `start_opening` / `start_closing(pane, 2 or 0)` when the byte changes | none | `letterbox` compared as a number | none | `on` 0/1 (literals) | – | the second word handed to `set_min_retraces` ([D]) |
| C12 | `_17` (`capod_3`; `_27`; C7) | r flags, saved lens, saved pacing; w flags (`KEEP_VIEW`) | C9 (kind 0); unless keep or `KEEP_VIEW`: C11 letterbox off, lens restore; C3 unfreeze if `FREEZE_PLAYER`; C4; `set_min_retraces`; root `set_mode(2)`; root `reset_from_camera` / `reset_from_player`; root `update_camera_now` unless keep | the pod's NULL (V1) | – | none | keep: `capod_3`'s argument (literals 0/1 at its callers), 0 from C7, 0/1 from `capod_14`/`_15` | – | – |
| C13 | `_16`, `_26`, `_33` (`capod_2`, `_13`, `_21`; wave 5) | r the controller mode; w owner, target, flags | root `set_mode(8)`; `_3`, `_7`, `_19`, C4; `_26`/`_33`: C9, the sub-camera's `_3`, `_4`/`_5`, `_2`/`_3`, root `update_camera_now` | the pod's NULL after `set_mode` (none expected) | – | none | flags: literals (§9) | – | – |
| C14 | `_18`, `_19`, `_20`, `_27`, `_32` | as named | `_20`/`_32`: C9, the sub-camera's flags, track, start; `_20`: root `update_camera_now` | V1 | `_18`: the `s16` widened | none | – | – | – |
| C15 | `_21` to `_25`, `_28` to `_31` | the sub-camera's | unit 7's `_9`, `_4` to `_7`; unit 8's `_8` to `_11` | V1; V3 when the pod has another sub-camera | – | none | – | the results of the `int` functions without `return` pass through `$v0`/`$f0` (asm) | – |
| C16 | `capod_entrypoint_0` to `_22` (L3, cheats menu, wave 5) | the main camera's pod | `main_camera`; root `pod_of` where the C tests the pod; the `nc/pod` entry | none (each tests the camera; `_3`, `_4`, `_6`, `_13`, `_14` to `_21` do not test the pod: V1) | `_16`, `_17` hand the float's bits as an int: the same register | none | – | – | – |

**Exceptions.** None to O6 or O7: every function keeps its order of
stores and calls; F29 sets `KEEP_VIEW` after the unhook, as the C.
**Stop points (O9):** none of the C is a conversion; the stops are the
NULL reads V1 to V3, each a panic with its own message (§9).

## 3. State

| Original | Class | Becomes |
|---|---|---|
| the pod's block (0x4C, handle in `Camera` +0x14) | game state | `Pod` (S1) in `Camera::pod` (demand on 4b-3) |
| +0x00, +0x02, +0x04 (handles), +0x41 (kind) | game state | `Pod::camera` (T5) |
| +0x3F | never written or read | nothing (O10) |
| `func_8001B668`/`_8001B798` handle table | mechanism | nothing (D-20) |

No globals; no initialised data.

## 4. Types and 5. Functions

Declarations (compiled in `workers/p4d/l1/src/pod.rs`; T and F ids in the
docs):

```rust
//! Unit 6 (`pod.md`): `bt_game::subsystems::camera::pod`, the scripted
//! camera of controller mode 8 (`overlays/nc/pod.c`) and its facades for
//! the main player's camera (`overlays/ca/pod.c`). The sub-cameras are the
//! submodules (units 7 and 8).

pub mod dialog;
pub mod fixed;
pub mod node_cam;

use crate::g3::camera::{CameraRef, CameraState, CameraWorld};
use crate::g3::iface::types::PlayerSlot;
use crate::g3::standins::PlayerWorld;
use crate::outside::{CutsceneWorld, DialogCameraWorld, LensWorld, PacingWorld, PlayerStateWorld, PropWorld};
use bt_core::math::vec3::Vec3;
use bt_game_core::actors::framework::markers::MarkerId;
use bt_game_core::actors::framework::messages::Message;
use bt_game_core::actors::framework::world::ActorWorld;

// ===================================================================== types

/// T1. The pod's flag word (+0x10), `u32` [O2: the callers' literals; the
/// game passes any combination, so a newtype with named bits]. The
/// sub-cameras keep the low 16 bits as [`SubCameraFlags`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PodFlags(pub u32);

impl PodFlags {
    pub const TRACK_TARGET: Self = Self(0x1);
    pub const ADVANCE_FIRST: Self = Self(0x2);
    pub const NO_LETTERBOX: Self = Self(0x4);
    pub const RELATIVE_TO_TARGET: Self = Self(0x8);
    pub const FREEZE_PLAYER: Self = Self(0x10);
    pub const HOLD_AT_END: Self = Self(0x20);
    pub const LOOK_AT_PLAYER: Self = Self(0x40);
    pub const KEEP_LOOK_AT: Self = Self(0x80);
    pub const END_CUTSCENE: Self = Self(0x100);
    pub const RESET_BEHIND_CAMERA: Self = Self(0x200);
    pub const SMOOTH_LOOK_AT: Self = Self(0x400);
    pub const NO_SKIP: Self = Self(0x800);
    pub const LETTERBOX_IN_AT_ONCE: Self = Self(0x2000);
    pub const LETTERBOX_OUT_AT_ONCE: Self = Self(0x4000);
    pub const KEEP_VIEW: Self = Self(0x8000);
    pub const RESET_BEHIND_PLAYER: Self = Self(0x10000);
    pub const PACE_20_FPS: Self = Self(0x20000);
    pub const PACE_15_FPS: Self = Self(0x40000);
    pub const DEFAULT_VIEW_ON_LEAVE: Self = Self(0x80000);
    /// Whether any bit of `mask` is set.
    pub fn any(self, mask: Self) -> bool { todo!() }
}

/// T2. The flags the node and the fixed camera store (`s16`, the pod's word
/// truncated) [O2]; the same bit names as [`PodFlags`] below 0x10000.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SubCameraFlags(pub i16);

impl SubCameraFlags {
    /// The `s16` store of the pod's word.
    pub fn from_pod(flags: PodFlags) -> Self { todo!() }
    pub fn any(self, mask: PodFlags) -> bool { todo!() }
}

/// T3. Who entered the pod (+0x3C, `s16`) [O2: callers pass literals; 0,
/// 1, 6 and 0xB have cases in the event pass, any other is kept and
/// returned].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PodOwner(pub i16);

impl PodOwner {
    pub const NONE: Self = Self(0);
    pub const NODE_CAMERA: Self = Self(1);
    pub const DIALOG: Self = Self(6);
    pub const FIXED_CAMERA: Self = Self(0xB);
}

/// T4. The kind of the pod's sub-camera (+0x41) [O5: closed set 0 to 3;
/// every caller passes a literal; a value outside panics].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PodCameraKind(pub u8);

impl PodCameraKind {
    pub const NONE: Self = Self(0);
    pub const DIALOG: Self = Self(1);
    pub const NODE: Self = Self(2);
    pub const FIXED: Self = Self(3);
}

/// T5. The pod's sub-camera: the three handles (+0x00, +0x02, +0x04) and
/// the kind byte (+0x41) as one value [D-20; the kind is derived].
#[derive(Debug)]
pub enum PodCamera {
    Dialog(Box<dialog::DialogCamera>),
    Node(Box<node_cam::NodeCamera>),
    Fixed(Box<fixed::PodFixedCamera>),
}

/// T6. The results of the sub-cameras' updates and of the pod's events
/// [O2: an open set of numbers the owners' message hooks also return].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CameraStep(pub i32);

impl CameraStep {
    pub const NOT_HANDLED: Self = Self(-1);
    pub const NO_CAMERA: Self = Self(2);
    pub const RUNNING: Self = Self(3);
    pub const POD_LEFT: Self = Self(4);
    pub const ANSWERED: Self = Self(5);
}

/// T7. A marker with the running number it had when it was stored
/// (pod +0x08/+0x0C, node camera +0x1C/+0x20, fixed camera +0x18/+0x1C).
/// `number` -1 never matches; `None` is a number never written (the node
/// camera's creation leaves it, row V4).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TrackedMarker {
    pub marker: Option<MarkerId>,
    pub number: Option<i32>,
}

impl TrackedMarker {
    /// No marker, number -1 (the pod's and the fixed camera's creation).
    pub fn none() -> Self { todo!() }
}

/// F9. Whether the marker still carries the stored number.
/// [Merged, PORTING_GUIDE §6.7: three byte-identical copies.]
#[doc(alias = "func_808002E8_ncpod")]
#[doc(alias = "func_808001F0_ncpoducam")]
#[doc(alias = "func_80800000_ncpodfixpos")]
pub fn is_still_there<W: ActorWorld>(world: &W, tracked: &TrackedMarker) -> bool { todo!() }

/// F10. Stores a marker and its running number.
/// [Merged: `ncpod_entrypoint_7`'s and the sub-cameras' entry points 3/4
/// call it; their own entries stay in their units.]
pub fn track<W: ActorWorld>(world: &W, tracked: &mut TrackedMarker, marker: MarkerId) { todo!() }

/// T8. The look-at of the node and the fixed camera: the tracked marker,
/// the point and the smoothing byte (node camera +0x1C/+0x20/+0x3C/+0x63,
/// fixed camera +0x18/+0x1C/+0x20/+0x42).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LookAt {
    pub target: TrackedMarker,
    pub point: Vec3,
    /// O1: 0/1, only tested.
    pub smoothing_started: u8,
}

/// F11. Moves the look-at point to the tracked actor's model centre
/// (`TRACK_TARGET`), the player's aim point (`LOOK_AT_PLAYER`), or keeps
/// it (`KEEP_LOOK_AT`), smoothed by `SMOOTH_LOOK_AT`; true when the camera
/// shall look at the point. [Merged, §6.7: `func_8080021C_ncpoducam` is a
/// copy with other offsets.]
#[doc(alias = "func_808001A8_ncpodfixpos")]
#[doc(alias = "func_8080021C_ncpoducam")]
pub fn update_look_at<W: ActorWorld + PlayerWorld + PropWorld + PlayerStateWorld>(
    world: &mut W,
    look: &mut LookAt,
    flags: SubCameraFlags,
) -> bool {
    todo!()
}

/// S1. The pod (0x4C bytes), held by its camera (`Camera::pod`, demand on
/// 4b-3: `Option<Box<Pod>>` in place of `PodRef`).
#[derive(Debug)]
pub struct Pod {
    /// +0x00 to +0x05, +0x41 [O4].
    pub camera: Option<PodCamera>,
    /// +0x08, +0x0C.
    pub target: TrackedMarker,
    /// +0x10.
    pub flags: PodFlags,
    /// +0x14: the frame pacing at the creation.
    pub saved_min_retraces: i32,
    /// +0x18, +0x24: the pose the update applies once `pose_set`.
    pub position: Vec3,
    pub rotation: Vec3,
    /// +0x30, +0x34.
    pub field_of_view: f32,
    pub zoom: f32,
    /// +0x38.
    pub player: PlayerSlot,
    /// +0x3C.
    pub owner: PodOwner,
    /// +0x3E [O1: compared with the callers' `enable` word as a number].
    pub letterbox: u8,
    /// +0x40, +0x42, +0x43 [O1: 0/1, only tested].
    pub pose_set: u8,
    pub player_frozen: u8,
    pub skip_hooked: u8,
    /// +0x44, +0x48: the pane's lens at the creation.
    pub saved_field_of_view: f32,
    pub saved_zoom: f32,
}

/// The world a pod's function needs.
pub trait PodWorld:
    CameraState + CameraWorld + PlayerWorld + ActorWorld + LensWorld + PacingWorld + CutsceneWorld
    + PlayerStateWorld + PropWorld + DialogCameraWorld
{
}
impl<W> PodWorld for W where
    W: CameraState + CameraWorld + PlayerWorld + ActorWorld + LensWorld + PacingWorld + CutsceneWorld
        + PlayerStateWorld + PropWorld + DialogCameraWorld
{
}

// ===================================================================== nc/pod: the record

impl Pod {
    /// F12 `ncpod_entrypoint_3` [O5: the `u16` store of an int; callers pass
    /// literals].
    #[doc(alias = "ncpod_entrypoint_3")]
    pub fn set_owner(&mut self, owner: PodOwner) { todo!() }
    /// F13.
    #[doc(alias = "ncpod_entrypoint_4")]
    pub fn player(&self) -> PlayerSlot { todo!() }
    /// F14. Sets the pose and `pose_set`.
    #[doc(alias = "ncpod_entrypoint_8")]
    pub fn set_pose(&mut self, position: &Vec3, rotation: &Vec3) { todo!() }
    /// F15, F16, F17 [D: entry point 11 declares `int` and returns nothing;
    /// no caller reads it].
    #[doc(alias = "ncpod_entrypoint_9")]
    pub fn set_field_of_view(&mut self, fov: f32) { todo!() }
    #[doc(alias = "ncpod_entrypoint_10")]
    pub fn field_of_view(&self) -> f32 { todo!() }
    #[doc(alias = "ncpod_entrypoint_11")]
    pub fn set_zoom(&mut self, zoom: f32) { todo!() }
    /// F18. The kind byte, derived from `camera`.
    #[doc(alias = "ncpod_entrypoint_13")]
    pub fn camera_kind(&self) -> PodCameraKind { todo!() }
    /// The dialog camera, panicking with the C's case otherwise (row V3).
    pub fn dialog_mut(&mut self) -> &mut dialog::DialogCamera { todo!() }
    pub fn node_camera_mut(&mut self) -> &mut node_cam::NodeCamera { todo!() }
    pub fn fixed_camera_mut(&mut self) -> &mut fixed::PodFixedCamera { todo!() }
}

/// F19. The camera's pod; panics without one (the original dereferences
/// the NULL of `func_80110024`, row V1).
pub fn pod_mut<W: CameraState>(world: &mut W, camera: CameraRef) -> &mut Pod { todo!() }
pub fn pod<W: CameraState>(world: &W, camera: CameraRef) -> &Pod { todo!() }

// ===================================================================== nc/pod: world functions

/// F1, F2 [D: K&R; the callers' `$a0` is the pod, asm checked].
#[doc(alias = "func_80800000_ncpod")]
pub fn freeze_player<W: PodWorld>(world: &mut W, camera: CameraRef) { todo!() }
#[doc(alias = "func_80800038_ncpod")]
pub fn unfreeze_player<W: PodWorld>(world: &mut W, camera: CameraRef) { todo!() }

/// F3, F4 [D: `func_808000AC` declares `int` and returns nothing, and hands
/// the pod to `_glcutDll_entrypoint_17`, which takes no argument].
#[doc(alias = "func_8080006C_ncpod")]
pub fn hook_cutscene_skip<W: PodWorld>(world: &mut W, camera: CameraRef) { todo!() }
#[doc(alias = "func_808000AC_ncpod")]
pub fn unhook_cutscene_skip<W: PodWorld>(world: &mut W, camera: CameraRef) { todo!() }

/// F5. Creates the camera's pod (R-leaf: `CameraWorld::create_pod`).
/// `ncpod_entrypoint_2` (the handle's dereference) is dropped (D-20).
#[doc(alias = "ncpod_entrypoint_0")]
pub fn create_pod<W: PodWorld>(world: &mut W, player: PlayerSlot) -> Box<Pod> { todo!() }

/// F6. Frees the camera's pod (R-leaf: `CameraWorld::free_pod`): the
/// sub-camera, the letterbox, the lens, the pacing, the skip hook; then
/// takes the box out of the camera and drops it (the root's clear of the
/// field finds `None`).
#[doc(alias = "ncpod_entrypoint_1")]
pub fn free_pod<W: PodWorld>(world: &mut W, camera: CameraRef) { todo!() }

/// F20. An event of a sub-camera for its own handling.
#[doc(alias = "func_80800314_ncpod")]
pub fn pass_event_to_camera<W: PodWorld>(world: &mut W, camera: CameraRef, event: Message, argument: i32, reply: PodReply) -> CameraStep { todo!() }

/// F21. A sub-camera's event: to the target first (if it is still there and
/// belongs to an actor), whose answers 4 and 5 end it; then F20.
#[doc(alias = "ncpod_entrypoint_5")]
pub fn send_pod_event<W: PodWorld>(world: &mut W, camera: CameraRef, event: Message, argument: i32, reply: PodReply) -> CameraStep { todo!() }

/// F22. A message to the pod's target; -1 without one.
#[doc(alias = "ncpod_entrypoint_6")]
pub fn message_pod_target<W: PodWorld>(world: &mut W, camera: CameraRef, event: Message, argument: i32, reply: PodReply) -> i32 { todo!() }

/// What a pod event hands the receiver in the message's pointer register
/// (`func_80101074`, stage F `MessageReplies::set_pointer`): the dialog
/// camera sends its own block with event 0xAC, L3's conversation its marker
/// (through `capod_entrypoint_0`, Q-4dL3-10), every other sender NULL
/// (Q-4dL1-26: the `DialogCamera` case is a new `ReplyRef` variant).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PodReply {
    None,
    Marker(MarkerId),
    DialogCamera(CameraRef),
}

/// F23. Sets the pod's target and its running number.
#[doc(alias = "ncpod_entrypoint_7")]
pub fn set_pod_target<W: PodWorld>(world: &mut W, camera: CameraRef, target: MarkerId) { todo!() }

/// F24. Frees the old sub-camera and creates the new one.
#[doc(alias = "ncpod_entrypoint_12")]
pub fn set_pod_camera_kind<W: PodWorld>(world: &mut W, camera: CameraRef, kind: PodCameraKind) { todo!() }

/// F25. The pod's frame (R-leaf: `CameraWorld::update_pod`): the
/// sub-camera's update, then the pose and the lens unless the pod was left.
#[doc(alias = "ncpod_entrypoint_14")]
pub fn update_pod<W: PodWorld>(world: &mut W, camera: CameraRef) { todo!() }

/// F26. Freeze, pacing and letterbox by the flags.
#[doc(alias = "func_808007D8_ncpod")]
pub fn apply_pod_flags<W: PodWorld>(world: &mut W, camera: CameraRef, flags: PodFlags) { todo!() }

/// F27. The letterbox on or off (`at_once` false: speed 2).
#[doc(alias = "ncpod_entrypoint_15")]
pub fn set_pod_letterbox<W: PodWorld>(world: &mut W, camera: CameraRef, on: u8, gradual: bool) { todo!() }

/// F28. Enters the pod; false when the camera is in the pod already.
#[doc(alias = "ncpod_entrypoint_16")]
pub fn enter_pod<W: PodWorld>(world: &mut W, camera: CameraRef, target: Option<MarkerId>, owner: PodOwner, flags: PodFlags) -> bool { todo!() }

/// F29. Leaves the pod back to the dynamic camera; returns 4. [D: the K&R
/// `func_80110024()` gets the caller's `$a0`, the camera.]
#[doc(alias = "ncpod_entrypoint_17")]
pub fn leave_pod<W: PodWorld>(world: &mut W, camera: CameraRef, keep_view: bool) -> CameraStep { todo!() }

/// F30. The owner, -1 without a pod [D: as F29].
#[doc(alias = "ncpod_entrypoint_18")]
pub fn pod_owner<W: PodWorld>(world: &mut W, camera: CameraRef) -> i16 { todo!() }

/// F31. Applies and stores the flags [D: as F1].
#[doc(alias = "ncpod_entrypoint_19")]
pub fn set_pod_flags<W: PodWorld>(world: &mut W, camera: CameraRef, flags: PodFlags) { todo!() }

/// F32, F33. The node camera (kind 2) and the fixed camera (kind 3) on a
/// pod already entered; return 4.
#[doc(alias = "ncpod_entrypoint_20")]
pub fn start_node_camera<W: PodWorld>(world: &mut W, camera: CameraRef, track: Option<MarkerId>, node: i32, flags: PodFlags) -> CameraStep { todo!() }
#[doc(alias = "ncpod_entrypoint_32")]
pub fn start_fixed_camera<W: PodWorld>(world: &mut W, camera: CameraRef, track: Option<MarkerId>, node: i32, flags: PodFlags) -> CameraStep { todo!() }

/// F34, F35. Enter the pod with a node camera (owner 1) or a fixed camera
/// (owner 0xB); false when the camera is in the pod already.
#[doc(alias = "ncpod_entrypoint_26")]
pub fn enter_pod_with_node_camera<W: PodWorld>(world: &mut W, camera: CameraRef, track: Option<MarkerId>, target: Option<MarkerId>, node: i32, flags: PodFlags) -> bool { todo!() }
#[doc(alias = "ncpod_entrypoint_33")]
pub fn enter_pod_with_fixed_camera<W: PodWorld>(world: &mut W, camera: CameraRef, track: Option<MarkerId>, target: Option<MarkerId>, node: i32, flags: PodFlags) -> bool { todo!() }

/// F36. Leaves the pod and sets the dynamic mode again; F29's result.
#[doc(alias = "ncpod_entrypoint_27")]
pub fn release_pod<W: PodWorld>(world: &mut W, camera: CameraRef, keep_view: bool) -> CameraStep { todo!() }

/// F37 to F41: the dialog camera's entries on the camera's pod [D: entry
/// points 22 to 25 declare `int` and return nothing; no caller reads it].
#[doc(alias = "ncpod_entrypoint_21")]
pub fn set_dialog_shot<W: PodWorld>(world: &mut W, camera: CameraRef, shot: i32, variant: i32) { todo!() }
#[doc(alias = "ncpod_entrypoint_22")]
pub fn set_dialog_participant_box<W: PodWorld>(world: &mut W, camera: CameraRef, participant: i32, bounds: &[f32; 4]) { todo!() }
#[doc(alias = "ncpod_entrypoint_23")]
pub fn set_dialog_participant_position<W: PodWorld>(world: &mut W, camera: CameraRef, participant: i32, position: &Vec3) { todo!() }
#[doc(alias = "ncpod_entrypoint_24")]
pub fn set_dialog_participant_rotation<W: PodWorld>(world: &mut W, camera: CameraRef, participant: i32, rotation: &Vec3) { todo!() }
#[doc(alias = "ncpod_entrypoint_25")]
pub fn set_dialog_side<W: PodWorld>(world: &mut W, camera: CameraRef, side: i32) { todo!() }

/// F42 to F45: the node camera's queries on the camera's pod [D: entry
/// points 28 to 31 declare `int` without a return; the node camera's result
/// passes in `$v0`/`$f0`, asm checked, and the facades return it].
#[doc(alias = "ncpod_entrypoint_28")]
pub fn node_camera_crosses_this_frame<W: PodWorld>(world: &mut W, camera: CameraRef, time: f32) -> bool { todo!() }
#[doc(alias = "ncpod_entrypoint_29")]
pub fn node_camera_passed<W: PodWorld>(world: &mut W, camera: CameraRef, mark: f32) -> bool { todo!() }
#[doc(alias = "ncpod_entrypoint_30")]
pub fn node_camera_progress<W: PodWorld>(world: &mut W, camera: CameraRef) -> f32 { todo!() }
#[doc(alias = "ncpod_entrypoint_31")]
pub fn set_node_camera_look_point<W: PodWorld>(world: &mut W, camera: CameraRef, point: &Vec3) { todo!() }

// ===================================================================== ca/pod: the main camera's facades

/// G1 to G21 (23 originals): `capod_entrypoint_N` on the main player's camera
/// (`func_8008FFE8`); nothing (or the stated default) without a camera or,
/// where the C tests it, without a pod.
#[doc(alias = "capod_entrypoint_0")]
pub fn main_message_pod_target<W: PodWorld>(world: &mut W, event: Message, argument: i32, reply: PodReply) -> i32 { todo!() }
#[doc(alias = "capod_entrypoint_1")]
pub fn main_set_pod_pose<W: PodWorld>(world: &mut W, position: &Vec3, rotation: &Vec3) { todo!() }
#[doc(alias = "capod_entrypoint_2")]
pub fn main_enter_pod<W: PodWorld>(world: &mut W, target: Option<MarkerId>, owner: PodOwner, flags: PodFlags) -> bool { todo!() }
#[doc(alias = "capod_entrypoint_3")]
pub fn main_leave_pod<W: PodWorld>(world: &mut W, keep_view: bool) -> i32 { todo!() }
#[doc(alias = "capod_entrypoint_4")]
pub fn main_pod_owner<W: PodWorld>(world: &mut W) -> i32 { todo!() }
#[doc(alias = "capod_entrypoint_5")]
pub fn main_set_pod_flags<W: PodWorld>(world: &mut W, flags: PodFlags) { todo!() }
#[doc(alias = "capod_entrypoint_6")]
pub fn main_start_node_camera<W: PodWorld>(world: &mut W, track: Option<MarkerId>, node: i32, flags: PodFlags) -> i32 { todo!() }
#[doc(alias = "capod_entrypoint_7")]
pub fn main_set_dialog_shot<W: PodWorld>(world: &mut W, shot: i32, variant: i32) { todo!() }
#[doc(alias = "capod_entrypoint_8")]
pub fn main_set_pod_camera_kind<W: PodWorld>(world: &mut W, kind: PodCameraKind) { todo!() }
#[doc(alias = "capod_entrypoint_9")]
pub fn main_set_dialog_participant_box<W: PodWorld>(world: &mut W, participant: i32, bounds: &[f32; 4]) { todo!() }
#[doc(alias = "capod_entrypoint_10")]
pub fn main_set_dialog_participant_position<W: PodWorld>(world: &mut W, participant: i32, position: &Vec3) { todo!() }
#[doc(alias = "capod_entrypoint_11")]
pub fn main_set_dialog_participant_rotation<W: PodWorld>(world: &mut W, participant: i32, rotation: &Vec3) { todo!() }
#[doc(alias = "capod_entrypoint_12")]
pub fn main_set_dialog_side<W: PodWorld>(world: &mut W, side: i32) { todo!() }
#[doc(alias = "capod_entrypoint_13")]
pub fn main_enter_pod_with_node_camera<W: PodWorld>(world: &mut W, track: Option<MarkerId>, target: Option<MarkerId>, node: i32, flags: PodFlags) -> bool { todo!() }
/// [Merged, §6.7: entry points 14 and 22 are the same function.]
#[doc(alias = "capod_entrypoint_14")]
#[doc(alias = "capod_entrypoint_22")]
#[doc(alias = "capod_entrypoint_15")]
pub fn main_release_pod<W: PodWorld>(world: &mut W, keep_view: bool) -> i32 { todo!() }
#[doc(alias = "capod_entrypoint_16")]
pub fn main_node_camera_crosses_this_frame<W: PodWorld>(world: &mut W, time: f32) -> bool { todo!() }
#[doc(alias = "capod_entrypoint_17")]
pub fn main_node_camera_passed<W: PodWorld>(world: &mut W, mark: f32) -> bool { todo!() }
#[doc(alias = "capod_entrypoint_18")]
pub fn main_node_camera_progress<W: PodWorld>(world: &mut W) -> f32 { todo!() }
#[doc(alias = "capod_entrypoint_19")]
pub fn main_set_node_camera_look_point<W: PodWorld>(world: &mut W, point: &Vec3) { todo!() }
#[doc(alias = "capod_entrypoint_20")]
pub fn main_start_fixed_camera<W: PodWorld>(world: &mut W, track: Option<MarkerId>, node: i32, flags: PodFlags) -> i32 { todo!() }
#[doc(alias = "capod_entrypoint_21")]
pub fn main_enter_pod_with_fixed_camera<W: PodWorld>(world: &mut W, track: Option<MarkerId>, target: Option<MarkerId>, node: i32, flags: PodFlags) -> bool { todo!() }
```

| Id | Original(s) | Rust item | Kind | Contract row | fixed/preferred |
|---|---|---|---|---|---|
| F1, F2 | `func_80800000_ncpod`, `func_80800038_ncpod` | `freeze_player`, `unfreeze_player` | ported | C3 | fixed |
| F3, F4 | `func_8080006C_ncpod`, `func_808000AC_ncpod` | `hook_cutscene_skip`, `unhook_cutscene_skip` | ported | C4 | fixed |
| F5 | `ncpod_entrypoint_0` | `create_pod` | ported (R-leaf) | C1 | fixed |
| F6 | `ncpod_entrypoint_1` | `free_pod` | ported (R-leaf) | C2 | fixed |
| – | `ncpod_entrypoint_2` | – | dropped (D-20: the handle's dereference) | – | fixed |
| F12 to F18 | `ncpod_entrypoint_3`, `_4`, `_8`, `_9`, `_10`, `_11`, `_13` | `Pod::set_owner`, `player`, `set_pose`, `set_field_of_view`, `field_of_view`, `set_zoom`, `camera_kind` | ported | C5 | fixed |
| F9 | `func_808002E8_ncpod` (+ `func_808001F0_ncpoducam`, `func_80800000_ncpodfixpos`) | `is_still_there` | merged (§6.7, three copies) | C6 | fixed |
| F10 | – | `track` | helper (the store of `_7` and the sub-cameras' track entries) | C8 | preferred |
| F11 | (`func_8080021C_ncpoducam`, `func_808001A8_ncpodfixpos`, unit 8) | `update_look_at` | merged (§6.7) | unit 8 | fixed |
| F19 | – | `pod_mut`, `pod` | helper (V1) | C14 | preferred |
| F20 | `func_80800314_ncpod` | `pass_event_to_camera` | ported | C7 | fixed |
| F21, F22, F23 | `ncpod_entrypoint_5`, `_6`, `_7` | `send_pod_event`, `message_pod_target`, `set_pod_target` | ported | C8 | fixed |
| F24 | `ncpod_entrypoint_12` | `set_pod_camera_kind` | ported | C9 | fixed |
| F25 | `ncpod_entrypoint_14` | `update_pod` | ported (R-leaf) | C10 | fixed |
| F26, F27 | `func_808007D8_ncpod`, `ncpod_entrypoint_15` | `apply_pod_flags`, `set_pod_letterbox` | ported | C11 | fixed |
| F28 | `ncpod_entrypoint_16` | `enter_pod` | ported | C13 | fixed |
| F29 | `ncpod_entrypoint_17` | `leave_pod` | ported | C12 | fixed |
| F30, F31 | `ncpod_entrypoint_18`, `_19` | `pod_owner`, `set_pod_flags` | ported | C14 | fixed |
| F32, F33 | `ncpod_entrypoint_20`, `_32` | `start_node_camera`, `start_fixed_camera` | ported | C14 | fixed |
| F34, F35 | `ncpod_entrypoint_26`, `_33` | `enter_pod_with_node_camera`, `enter_pod_with_fixed_camera` | ported | C13 | fixed |
| F36 | `ncpod_entrypoint_27` | `release_pod` | ported | C14 | fixed |
| F37 to F41 | `ncpod_entrypoint_21` to `_25` | `set_dialog_shot`, `set_dialog_participant_box`, `_position`, `_rotation`, `set_dialog_side` | ported | C15 | fixed |
| F42 to F45 | `ncpod_entrypoint_28` to `_31` | `node_camera_crosses_this_frame`, `node_camera_passed`, `node_camera_progress`, `set_node_camera_look_point` | ported | C15 | fixed |
| G1 to G14 | `capod_entrypoint_0` to `_13` | `main_message_pod_target` … `main_enter_pod_with_node_camera` (order of the declarations) | ported | C16 | fixed |
| G15 | `capod_entrypoint_14`, `_22`, `_15` | `main_release_pod(keep_view)` | merged: `_14` = `_22` (§6.7, identical), `_15` the same with 1 (one parameter) | C16 | preferred |
| G16 to G21 | `capod_entrypoint_16` to `_21` | `main_node_camera_crosses_this_frame` … `main_enter_pod_with_fixed_camera` | ported | C16 | fixed |

64 functions: 61 ported (two of them merged into one item each), 1
dropped, plus the merged copies of unit 8 counted there. Environment
traits: `PodWorld` (the bound of every world function), the root's
`CameraState`/`CameraWorld`/`PlayerWorld`, stage F's `ActorWorld` (the
markers, `replies.set_pointer`, `send_to_marker`), and the stand-ins of
`workers/p4d/l1/src/outside.rs` (`LensWorld`, `PacingWorld`,
`CutsceneWorld`, `PlayerStateWorld`, `PropWorld`, `DialogCameraWorld`).

**Results the C leaves to a register ([D], PORTING_GUIDE §6.5).** `int`
functions without `return` whose callers read the result: `capod_14`
(read and discarded by `chmasterjiggy`), `capod_16`, `_17`, `_18` through
`ncpod_28`, `_29`, `_30` — the callee's `$v0`/`$f0` passes (asm checked
for `ncpod_28`, `_30`, `capod_14`); the port returns the callee's result.
The others (`capod_1`, `_7`, `_9` to `_11`, `_19`; `ncpod_11`, `_22` to
`_25`, `_31`) have no reader: `()`. K&R calls without arguments
(`func_80110024()` in `_17`, `_18`, `_20`, `_21`, `_30`, `_32`;
`func_808007D8()` in `_19`) get the caller's `$a0`/`$a1`, which is the
camera and the flags (asm checked): the port passes them.

## 6. The cut

One file `pod.rs` (the module root) with the three submodules. The
facades G1 to G21 sit at its end: each is "main camera, else the
default; the `nc/pod` function on it". No function is over 80 lines.

## 7. Idioms

- **I1 (fixed). Look the pod up again after every call into the world.**
  A sub-camera's event can leave the pod (F7 → F29 → root `set_mode(2)`
  → F6) while the pod's update runs; the C reads no pod field after a 4.
  So no `&mut Pod` lives across a world call; F25 returns at once on 4.
- **I2 (fixed).** The sub-camera's kind is the enum's case; F24 frees by
  the old case and creates by the new one, as the C's two switches.

## 8. Names

| Id | Original | Rust |
|---|---|---|
| N1 | the pod (`nc/pod`); "pod" kept (the game's name for the camera of mode 8) | `Pod` |
| N2 | +0x10 flag bits | `PodFlags::*` (T1); 0x100 `END_CUTSCENE` and 0x20 `HOLD_AT_END` from the node camera's use |
| N3 | +0x3C ("kind" in the C) | `owner` (`PodOwner`): who entered the pod |
| N4 | +0x41 sub-camera type | `PodCameraKind` |
| N5 | event results 2, 3, 4, 5, -1 | `CameraStep` |
| N6 | `func_80101074`'s word | `PodReply` |
| N7 | L3's names (`release_pod_camera`, `set_node_camera_value`, `pod_kind`, `set_pod_camera_type`, `set_dialog_camera_words`, `set_dialog_shot_values`/`_position`/`_vector`) | `main_release_pod`, `main_node_camera_passed`, `main_pod_owner`, `main_set_pod_camera_kind`, `main_set_dialog_shot`, `main_set_dialog_participant_box`/`_position`/`_rotation` |
| N8 | 5c-6's `CameraWorldPlus` (`set_pod_pose`, `set_pod_field_of_view`, …, `open_pod`, `close_pod`, …) | `pod_mut(world, camera).set_pose(…)` etc. and the F names above (Q-4dL1-22); by the entry points 5c-6 calls: `open_pod` F28, `close_pod` F29, `pod_shot_set` (ep18) F30 `pod_owner`, `run_pod_shot` (ep20) F32 `start_node_camera`, `frame_pod` (ep21) F37 `set_dialog_shot`, `run_pod_group_shot` (ep32) F33 `start_fixed_camera` (confirmed 2026-11-18) |

## 9. For the specification and the adapter

- **Layout** (0x4C): +0x00/+0x02/+0x04 handles, +0x08 target, +0x0C
  number, +0x10 flags, +0x14 saved pacing, +0x18 position, +0x24
  rotation, +0x30 fov, +0x34 zoom, +0x38 player, +0x3C owner (`s16`),
  +0x3E letterbox, +0x40 `pose_set`, +0x41 kind, +0x42 frozen, +0x43
  hooked, +0x44 saved fov, +0x48 saved zoom. The adapter derives the
  handles and the kind byte from `camera`, the pod pointer from the
  camera whose pod it is (one pod per camera, O8 none).
- **Raw values:** `letterbox` 0, 1 and 2 (compared, not tested); `owner`
  0x8000 and up (stored `u16`, read `s16`); flag words with every bit
  above 0x80000 set.
- **Thresholds:** fov `== 40.0` (39.99998, 40.0, 40.00002) with zoom
  `!= 1.0` (1.0, 0.99999994, 1.0000001) in F25; the controller mode `== 8`
  in F28; marker numbers -1, 0, 0x7FFF, 0x8000 against the stamp in F9.
- **Stubs, in order:** as the Calls column; `send_to_marker` returns the
  receiver's answer (cases -1, 0, 3, 4, 5, 6); the root's `set_mode(2)`
  in F29 frees the pod through F6 (the stub must call the port's F6 or
  the test checks F29 up to that call).
- **Panics (DEVIATIONS rows, unique messages):** V1 "pod: the camera has
  no pod" (the C reads through NULL); V2 "pod: tracked marker is none
  but its number is set"; V3 "pod: the sub-camera is not the one the
  entry expects" (owner 1 or entries 21 to 31 on another kind; the C
  dereferences handle 0); V4 "pod: tracked number never written" (the
  node camera's, unit 8; F9 panics on `None`).
- **Unit tests only:** the event chain F21 → F20 → F29 → root F6 with a
  node camera that ends (one frame, owner 1, without `HOLD_AT_END`).

## 10. Considered and rejected

- The pod as a `PodRef` handle into a pool of the root (4b-3's stand-in):
  rejected, one pod per camera at most, D-20.
- Taking the sub-camera out of the pod during its update: rejected, the
  event pass reads the node camera's flags while it runs (C7).
- Field-only entries as world methods (5c-6's `CameraWorldPlus`):
  rejected, R-object (Q-4dL1-22).

## 11. Open questions

- **Q-4dL1-20 (demand on 4b-3).** `Camera::pod: Option<Box<Pod>>` in
  place of `PodRef`; `PodRef` and `PodStateRef` go; the R-leaf methods
  become `create_pod(player) -> Box<Pod>`, `free_pod(camera)`,
  `update_pod(camera)`, and `pod_state` goes (D-20); `pod_of(camera)`
  stays for the adapter and for wave 5 as
  `has_pod(camera) -> bool`. Options: (a) as written; (b) keep handles.
  Recommendation (a). Assumption: (a).
  **Answered (2026-11-18, P2-44):** (a): `Camera::pod: Option<Box<Pod>>`
  replaces `PodRef` and `PodStateRef`, with `create_pod` and `free_pod`
  (4b-3 applies its part).
- **Q-4dL1-21 (author).** `PodCameraKind` narrowed to 0 to 3 (O5):
  `capod_8`'s 39 callers pass 0 or 1, the pod's own calls 0 to 3; no
  table, no pointer reaches it. A value outside panics. Recommendation:
  as planned.
  **Answered (2026-11-18, P2-125):** accepted: `PodCameraKind` is narrowed
  to 0 to 3 with a panic outside; the callers pass literals and no table or
  pointer reaches it.
- **Q-4dL1-22 (answer to 5c-6's demand, D3).** 5c-6's `CameraWorldPlus`
  pod methods are this unit's F14 to F17, F24, F18, F27 and the start/
  enter functions; `pod_of(Option<CameraRef>) -> PodRef(u32)` becomes
  `pod_mut(world, camera)`; `open_pod`/`close_pod`/`pod_shot_set`/
  `run_pod_shot`/`frame_pod`/`run_pod_group_shot` are F28, F29, F37,
  F32, F22 and F34 by their C (ncpod 16, 17, 18, 20, 21, 32 per 5c-6's
  list; 5c-6 checks its numbering against §8 N8). Recommendation: 5c-6
  adopts these names.
  **Answered (2026-11-18, P2-165):** 5c-6 adopts this unit's names
  (§8 N8); the pod's methods stay `Pod` methods and free functions here.
  **Corrected (2026-11-18, part A's request):** by the entry points the
  question lists, `pod_shot_set`, `frame_pod` and `run_pod_group_shot`
  are F30, F37 and F33 (not F37, F22 and F34); §8 N8 has the mapping.
- **Q-4dL1-26 (demand on stage F).** The dialog camera hands its own
  block as the reply pointer of event 0xAC (`PodReply::DialogCamera`);
  stage F's `ReplyRef` has only `Marker`. Options: (a) a new
  `ReplyRef::DialogCamera(CameraRef)`; (b) the receivers (wave 5) get
  no pointer and the plan records it. Recommendation (a).
  **Settled (2026-11-18, P3-20):** covered by §E (D1's typed `ReplyRef`
  variants, one per reference type): stage F adds
  `ReplyRef::DialogCamera(CameraRef)` in its tail (P4-02).
- **Q-4dL1-27 (demand on L3).** L3's `leave_for_mode` is "no caller in
  the game", but the pod's F20 calls it for owner 6 (with a third word
  it ignores). Recommendation: L3 drops the remark; no signature change.
  **Answered (2026-11-18, P4-14):** applied: L3's `camera.md` drops the
  remark; no signature change.

## 12. Checks

- [x] The C of all 64 functions read in full; each appears once above.
- [x] Contract complete; stop points and wraps filled.
- [x] Thresholds with bands (§9).
- [x] No table pointer (O14 n/a); markers by `MarkerId` (stage F).
- [x] Closed sets and flags: T1 to T6 cite O1, O2, O5.
- [x] No `&mut` output (O6 n/a).
- [x] Grep for existing types: `Message`, `MarkerId`, `MessageReplies`
      (stage F crate), the root's stand-ins, L3's and 5c-6's names.
- [x] No function over 80 lines; no signature over seven parameters
      (F34/F35 have six).
- [x] No values of data; no bodies; no quoted C.
- [x] Declarations compile (`cargo check` in `workers/p4d/l1`).
- Not checked: wave 5's callers beyond the argument patterns collected
  by grep (owner and flag literals).
