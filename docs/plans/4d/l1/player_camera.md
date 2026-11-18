# Plan: bt_game::subsystems::camera::{player_camera, modes::fixed_pos_rot, start, deflect, wibble} (from overlays/pl/camera.c, overlays/nc/fixposrot.c, overlays/nc/start.c, overlays/nc/ba/deflect.c, overlays/ch/camerawibble.c, decomp dd255b2)

Group L1, unit 4 of 8. Progress note and group questions: `modes.md`.

## 1. Summary

The camera's small leaves around the controller. **`player_camera`**: the
camera calls of a player (4b-3's facades, 4c, L8's warps, wave 5's
bosses): each looks up the player's camera and its dynamic camera and
calls the root (re-seat, place behind, mode, pose, queued requests, the
target point), pushes the camera out of shapes (`deflect`), or turns it
towards a point from a nearby probe prop. **`fixed_pos_rot`**: the view of
controller mode 3, a position and a rotation set from a node, a pose or a
look-at, applied each frame. **`start`**: the start placement of an
entrance from its start prop. **`wibble`**: a placed actor that shakes
pane 0's lens with a sine.

Shape: free functions `(world, player)` or `(world, camera)` (R-leaf);
the fixed view is a record (R-object) the camera holds while in mode 3
(`Camera::fixed`, Q-4dL1-39); the wibble is a stage F actor kind.

## 2. Contract (ids C)

| Id | Original (callers) | Reads / writes | Calls | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `plcamera_entrypoint_0` (4b-3 `reset_main_camera`; 4c `ba/fpctrl`), `_8` (wave 5: ten bosses and `su/baddie/multi`) | the dynamic camera through the root | `camera_of`; root `reset_from_camera` (`_0`) or `reset_from_player` (`_8`); `update_camera_now` | **V10** (no camera) | – | none | player: the main player or a player's slot | the player in `$a0` [D] | – |
| C2 | `_1` (unit 3, the first-person mode) | – | 4c `in_use` + `first_person_by_interrupt` (twice: in the test and after it), `in_first_person_class`, `map_has(8)`, `apply_first_person_camera` | none (an unused slot: `false`) | – | none | – | the slot's player for 4c-6 | – |
| C3 | `_2` to `_5` (4b-3 facades F30; `ch/silo` `_3` with 1 and 0) | the dynamic camera's mode, active byte, position, rotation | root `switch_mode`, `set_active`, `set_position`, `set_rotation` | V10 | – | `_3`: the word stored as a byte (the root's) | literals; mode and position: no caller passes data | – | `int` without `return` (nothing read) |
| C4 | `_6`, `_7` (4b-3 deflect facades, from L9 `physics::deflect`) | – | C16 with speed 1000 | none (no camera, no dynamic camera: nothing) | – | none | centre, sizes: the deflecting actor's data (any `f32`) | – | – |
| C5 | `_9` (wave 5: `klungo`, `evilmumbo` reads the result, `weldarboss`, `boiler/boss`, `digger/boss`) | – | root `set_target_words` | V10 | – | none | blend: literals 0 and 0.25 | the result in `$v0` [D] | – |
| C6 | `_10` (wave 5: `klungo`, `boiler/boss`, compared with 20) | – | root `mode` | V10 | the mode as stored | none | – | player in `$a0`, result in `$v0` [D] | – |
| C7 | `func_80800300` (C8) | – | L7 `nearest_prop_with_ids_nearby` (T1), 4a prop position, `distance_squared` | none | – | none | – | the C writes the prop's position into the caller's vector also when it is too far (C8 ignores it then) | that write |
| C8 | `_11` (L8 `gc/goto`, twice) | w the active byte (0, always) | `player_position_of`, root `position`, `subtract` ×2, `dot`, `set_active`, C7, `look_rotation`, `set_camera_pose` | V10 | – | none | point: a marker's or the camera's position | – | – |
| C9 | `_12`, `_13` (4c `1ED2190` party records; 4c `ba/setup` with a yaw) | the camera's request | root `queue_place`, `queue_turn` | V10 | – | none | – | – | `int` without `return` |
| C10 | `_14` (4c `1ED2190`; unit 7 `read_camera_pose`) | – | root `pose` | V10 | – | none | – | out-pointers [O6] | – |
| C11 | `ncfixposrot_entrypoint_0`, `_2` to `_5`, `_12`, `_13` (root `set_mode`; 4b-3 `set_main_fixed_camera_place` checks for the view first; the rest: no caller) | the view's fields | `look_rotation` (inline in the C), `normalize_degrees`, `vec3::copy` | none | – | none | target: the caller's point | `_4`, `_5`: the source in `$a1` [D]; `_12`, `_13`: out-pointers [O6] | – |
| C12 | `_6` (root `update_camera`, mode 3) | r the view | root `set_camera_pose` | V11 | – | none | – | – | – |
| C13 | `_7`, `_8` (4b-3 `fix_main_camera`: minigames, cutscene; wave 5 `su/baddie/multi`) | w position, rotation (each if the kind has it) | root `set_mode(3)`, `select`; `node_position`, `node_rotation` | the root's V4 (a node beyond the table) | – | none | node: the callers' literals and data, any `i32` | – | – |
| C14 | `_9` (4b-3 facade `func_800A5524`) | rw `letterbox` | `start_closing(0, 0)`; root `set_mode(2)` | **V11** (no fixed view) | – | none | – | the camera in `$a0` [D] | – |
| C15 | `_10`, `_11`, `_14` (no caller) | w the view | `set_mode(3)`; C11; `start_opening(0, 0)` | none | – | none | – | – | – |
| C16 | `ncbadeflect_entrypoint_0`, `_1` (C4) | r the next position; w the velocity | root `next_position`, `set_velocity_towards`; `delta`; `min_f32`; `next_unit` (2 or 3 draws); `set_length`, `add_assign`, `subtract`, `set` | none (the root is of a non-negative sum) | – | none | speed: the literal 1000 | – | – |
| C17 | `ncstart_entrypoint_0` (root `start_camera`) | w `Cameras::start_position`, `start_rotation` | `in_special_sequence`; 4b `first_prop_with_id(id, None)`; prop position, yaw; `normalize_degrees`, `set` | none | – | none | entrance: any `i32` (the warp's) | D7: the root's globals | the start fields without a prop (unchanged) |
| C18 | `chcamerawibble_entrypoint_0`, `func_8080000C`, `_4C`, `_6C` (the marker registry `ge/markersDll`; the framework) | the actor's words (T3) | `sin_degrees`, `add_shake(0, …)`, `delta` | none | behaviour bits 15..7 unsigned | none | – | the descriptor's words by symbol (O14) | – |

**Exceptions.** O6: C7 (returns the position), C10, C11's getters, F12's
pass-through result; D7 in C17. O7: none (C2 calls the interrupt test a
second time when the first branch fails; kept).

## 3. State

| Original | Class | Becomes |
|---|---|---|
| `D_80800510_plcamera` | initialised data | `CameraProbeIds` (T1) in `LeafTables` (R-field demand) |
| the fixed view (`heap_alloc(0x1C)`) | the camera's, mode 3 | `FixedView` (T2) in `Camera::fixed` (Q-4dL1-39) |
| `D_808000E0_chcamerawibble` | descriptor | F36 |
| the wibble's words | the actor's (R-local) | `Wibble` (T3) |

## 4. Types and 5. Functions

```rust
//! Unit 4 (`player_camera.md`): `camera::player_camera` (`overlays/pl/camera.c`),
//! the camera calls of a player: each finds the player's camera
//! (`PlayerWorld::camera_of`) and its dynamic camera, and calls the root.

use crate::demands::LeafState;
use crate::g3::camera::{CameraRef, CameraState, CameraWorld};
use crate::g3::dynamic::DynamicMode;
use crate::g3::standins::{ClockWorld, PlayerSlot, PlayerWorld, SceneWorld, SpatialWorld, UnderwaterWorld, ViewWorld};
use crate::outside::{CutsceneWorld, PlayerStateWorld, PropWorld};
use bt_core::math::vec3::Vec3;
use bt_game_core::actors::framework::world::EngineWorld;

/// T1. ROM content (R-1.10): the prop ids the look-at's probe searches
/// for (`D_80800510_plcamera`; the C's list ends at -1, the port's slice
/// ends before it), in `LeafTables::probe_ids`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CameraProbeIds(pub Vec<i32>);

/// The world of the player's camera calls.
pub trait PlayerCameraWorld:
    CameraState + CameraWorld + LeafState + PlayerWorld + ViewWorld + SceneWorld + SpatialWorld
    + UnderwaterWorld + ClockWorld + EngineWorld + PlayerStateWorld + CutsceneWorld + PropWorld
{
}
impl<W> PlayerCameraWorld for W where
    W: CameraState + CameraWorld + LeafState + PlayerWorld + ViewWorld + SceneWorld + SpatialWorld
        + UnderwaterWorld + ClockWorld + EngineWorld + PlayerStateWorld + CutsceneWorld + PropWorld
{
}

/// F1 (helper). The player's camera; a player without one panics with
/// `site` in the message (row V10: the C reads through NULL).
fn camera_of_player<W: PlayerCameraWorld>(world: &mut W, player: PlayerSlot, site: &'static str) -> CameraRef { todo!() }

/// F2. Re-seats the player's dynamic camera from its view
/// (`dynamic::reset_from_camera`), then updates the camera at once
/// [D: K&R, the player passes through].
#[doc(alias = "plcamera_entrypoint_0")]
pub fn reset_player_camera<W: PlayerCameraWorld>(world: &mut W, player: PlayerSlot) { todo!() }

/// F3. Whether the player is in first person by an interrupt; with the
/// first-person class and the map's option 8 the first-person camera is
/// applied first (4c-6). `false` for a slot without a player.
#[doc(alias = "plcamera_entrypoint_1")]
pub fn check_first_person_interrupt<W: PlayerCameraWorld>(world: &mut W, player: PlayerSlot) -> bool { todo!() }

/// F4 to F7. The dynamic camera's mode, active byte, position, rotation.
#[doc(alias = "plcamera_entrypoint_2")]
pub fn set_player_dynamic_mode<W: PlayerCameraWorld>(world: &mut W, player: PlayerSlot, mode: DynamicMode) { todo!() }
#[doc(alias = "plcamera_entrypoint_3")]
pub fn set_player_dynamic_active<W: PlayerCameraWorld>(world: &mut W, player: PlayerSlot, active: u8) { todo!() }
#[doc(alias = "plcamera_entrypoint_4")]
pub fn set_player_dynamic_position<W: PlayerCameraWorld>(world: &mut W, player: PlayerSlot, position: &Vec3) { todo!() }
#[doc(alias = "plcamera_entrypoint_5")]
pub fn set_player_dynamic_rotation<W: PlayerCameraWorld>(world: &mut W, player: PlayerSlot, rotation: &Vec3) { todo!() }

/// F8, F9. Push the dynamic camera out of a cylinder (`top`, `bottom`
/// above the centre) or a sphere (`height` above the centre), speed 1000;
/// nothing without a camera or a dynamic camera.
#[doc(alias = "plcamera_entrypoint_6")]
pub fn deflect_player_camera<W: PlayerCameraWorld>(world: &mut W, player: PlayerSlot, centre: &Vec3, top: f32, bottom: f32, radius: f32) { todo!() }
#[doc(alias = "plcamera_entrypoint_7")]
pub fn deflect_player_camera_from_sphere<W: PlayerCameraWorld>(world: &mut W, player: PlayerSlot, centre: &Vec3, height: f32, radius: f32) { todo!() }

/// F10. Places the dynamic camera behind the player
/// (`dynamic::reset_from_player`), then updates the camera at once
/// [D: K&R, the player passes through].
#[doc(alias = "plcamera_entrypoint_8")]
pub fn place_player_camera_behind<W: PlayerCameraWorld>(world: &mut W, player: PlayerSlot) { todo!() }

/// F11. The target mode's point and blend (`dynamic::set_target_words`);
/// `false` outside mode 20 [D: the result passes through].
#[doc(alias = "plcamera_entrypoint_9")]
pub fn set_player_camera_target<W: PlayerCameraWorld>(world: &mut W, player: PlayerSlot, target: &Vec3, blend: f32) -> bool { todo!() }

/// F12. The dynamic camera's mode [D: K&R, the player passes through; the
/// result passes through].
#[doc(alias = "plcamera_entrypoint_10")]
pub fn player_dynamic_mode<W: PlayerCameraWorld>(world: &mut W, player: PlayerSlot) -> DynamicMode { todo!() }

/// F13. The position of the nearest probe prop around `origin` when it
/// lies within 2000 of it [O6: the C writes it through its second
/// argument and returns the test].
#[doc(alias = "func_80800300_plcamera")]
pub fn nearby_probe_prop<W: PlayerCameraWorld>(world: &mut W, ids: &CameraProbeIds, origin: &Vec3) -> Option<Vec3> { todo!() }

/// F14. Clears the active byte; when `point` lies on the camera's side of
/// the player and a probe prop is near the player, sets the camera's pose:
/// the prop's position, and `look_rotation` from `point` to it with the
/// pitch 10 larger.
#[doc(alias = "plcamera_entrypoint_11")]
pub fn look_from_player_at<W: PlayerCameraWorld>(world: &mut W, player: PlayerSlot, point: &Vec3) { todo!() }

/// F15, F16. Queue a placement or a turn on the player's camera.
#[doc(alias = "plcamera_entrypoint_12")]
pub fn queue_camera_placement<W: PlayerCameraWorld>(world: &mut W, player: PlayerSlot, position: &Vec3, rotation: &Vec3) { todo!() }
#[doc(alias = "plcamera_entrypoint_13")]
pub fn queue_player_camera_turn<W: PlayerCameraWorld>(world: &mut W, player: PlayerSlot, yaw: f32) { todo!() }

/// F17. The dynamic camera's position and rotation [O6: out-pointers].
#[doc(alias = "plcamera_entrypoint_14")]
pub fn player_camera_pose<W: PlayerCameraWorld>(world: &mut W, player: PlayerSlot) -> (Vec3, Vec3) { todo!() }
```

```rust
//! Unit 4 (`player_camera.md`): `camera::modes::fixed_pos_rot`
//! (`overlays/nc/fixposrot.c`), the view of controller mode 3: a position
//! and a rotation set from outside and applied each frame.

use crate::demands::LeafState;
use crate::g3::camera::{CameraRef, CameraState, CameraWorld};
use crate::g3::standins::{PlayerWorld, ViewWorld};
use crate::outside::LensWorld;
use bt_core::math::vec3::Vec3;

/// T2. The fixed view (`heap_alloc(0x1C)`), held by the camera while its
/// mode is 3 (`Camera::fixed`, R-field demand, Q-4dL1-39).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FixedView {
    /// +0x00.
    pub position: Vec3,
    /// +0x0C: pitch, yaw, roll.
    pub rotation: Vec3,
    /// +0x18 (`s16`): the letterbox was started here [O1: only 0 and 1 are
    /// stored, only tested].
    pub letterbox: bool,
}

impl FixedView {
    /// F18. Zeroed [D-20: the block is the box].
    #[doc(alias = "ncfixposrot_entrypoint_0")]
    pub fn new() -> Self { todo!() }

    /// F19. The rotation of a look from `target` to the position
    /// (`bt_core::math::spatial::look_rotation`, inline in the C).
    #[doc(alias = "ncfixposrot_entrypoint_2")]
    pub fn look_at(&mut self, target: &Vec3) { todo!() }

    /// F20. The roll, normalised. No caller in the game (decomp `dd255b2`).
    #[doc(alias = "ncfixposrot_entrypoint_3")]
    pub fn set_roll(&mut self, roll: f32) { todo!() }

    /// F21, F22. Copies in [D: K&R, the source passes through in the
    /// second register]. No caller in the game (decomp `dd255b2`).
    #[doc(alias = "ncfixposrot_entrypoint_4")]
    pub fn set_rotation(&mut self, rotation: &Vec3) { todo!() }
    #[doc(alias = "ncfixposrot_entrypoint_5")]
    pub fn set_position(&mut self, position: &Vec3) { todo!() }

    /// F23, F24. Copies out [O6: out-pointers]. No caller in the game
    /// (decomp `dd255b2`).
    #[doc(alias = "ncfixposrot_entrypoint_12")]
    pub fn position(&self) -> Vec3 { todo!() }
    #[doc(alias = "ncfixposrot_entrypoint_13")]
    pub fn rotation(&self) -> Vec3 { todo!() }
}

/// The camera's fixed view; `site` names the original in the panic of a
/// camera without one (row V11: the C reads through NULL).
fn fixed_view_mut<'w, W: LeafState>(world: &'w mut W, camera: CameraRef, site: &'static str) -> &'w mut FixedView { todo!() }

/// F25. The frame's update: the view's pose (`controller::set_camera_pose`).
#[doc(alias = "ncfixposrot_entrypoint_6")]
pub fn apply_fixed_view<W: LeafState + ViewWorld>(world: &mut W, camera: CameraRef) { todo!() }

/// F26. Selects `node` and copies its position and rotation (each only if
/// the node's kind has it).
#[doc(alias = "ncfixposrot_entrypoint_7")]
pub fn fixed_view_from_node<W: LeafState>(world: &mut W, camera: CameraRef, node: i32) { todo!() }

/// F27. Mode 3, then F26.
#[doc(alias = "ncfixposrot_entrypoint_8")]
pub fn fix_camera_at_node<W: LeafState + CameraWorld + PlayerWorld>(world: &mut W, camera: CameraRef, node: i32) { todo!() }

/// F28. Leaves mode 3: the letterbox's bars out at once if they were put in
/// here, then mode 2 [D: K&R, the camera passes through].
#[doc(alias = "ncfixposrot_entrypoint_9")]
pub fn release_fixed_camera<W: LeafState + CameraWorld + PlayerWorld + LensWorld>(world: &mut W, camera: CameraRef) { todo!() }

/// F29, F30. Mode 3 with a pose, or with a position and a look at `target`.
/// No caller in the game (decomp `dd255b2`).
#[doc(alias = "ncfixposrot_entrypoint_10")]
pub fn fix_camera<W: LeafState + CameraWorld + PlayerWorld>(world: &mut W, camera: CameraRef, position: &Vec3, rotation: &Vec3) { todo!() }
#[doc(alias = "ncfixposrot_entrypoint_11")]
pub fn fix_camera_looking_at<W: LeafState + CameraWorld + PlayerWorld>(world: &mut W, camera: CameraRef, position: &Vec3, target: &Vec3) { todo!() }

/// F31. The letterbox's bars in at once, remembered for F28. No caller in
/// the game (decomp `dd255b2`).
#[doc(alias = "ncfixposrot_entrypoint_14")]
pub fn start_fixed_letterbox<W: LeafState + LensWorld>(world: &mut W, camera: CameraRef) { todo!() }

// `ncfixposrot_entrypoint_1` (the free) is the drop of the box (D-20).
```

```rust
//! Unit 4 (`player_camera.md`): `camera::start` (`overlays/nc/start.c`), the
//! camera's start placement of an entrance.

use crate::g3::camera::CameraState;
use crate::g3::standins::SpatialWorld;
use crate::outside::{CutsceneWorld, PropWorld};

/// F32 (helper). The start prop's id of an entrance: in a special sequence
/// entrances 1 to 8 have their own, else entrances 1 to 40; any other the
/// default [O5: `entrance` is any `i32`, from the map's warp data].
pub fn start_prop_id(entrance: i32, special_sequence: bool) -> i32 { todo!() }

/// F33. Finds the start prop of `entrance` (anywhere in the map) and writes
/// `Cameras::start_position` (the prop's position) and `start_rotation`
/// (pitch 0, the prop's yaw minus 180 normalised, roll 0); `false` and no
/// write without one [O6 exception D7: the C's out-pointers are the root's
/// two globals].
#[doc(alias = "ncstart_entrypoint_0")]
pub fn find_camera_start<W: CameraState + SpatialWorld + CutsceneWorld + PropWorld>(world: &mut W, entrance: i32) -> bool { todo!() }
```

```rust
//! Unit 4 (`player_camera.md`): `camera::deflect` (`overlays/nc/ba/deflect.c`),
//! pushes of the dynamic camera's next position out of a shape.

use crate::g3::camera::{CameraRef, CameraState};
use crate::g3::standins::ClockWorld;
use bt_core::math::vec3::Vec3;
use bt_game_core::actors::framework::world::EngineWorld;

/// F34. When the next position lies in the vertical band of the cylinder
/// (`bottom` to `top` above the centre, widened by 40) and within
/// `radius + 80` of its axis: moves it outwards by `delta * speed`, at most
/// to that reach (at the axis in a random direction of positive x and z),
/// as the dynamic camera's velocity.
#[doc(alias = "ncbadeflect_entrypoint_0")]
pub fn push_out_of_cylinder<W: CameraState + ClockWorld + EngineWorld>(world: &mut W, camera: CameraRef, centre: &Vec3, top: f32, bottom: f32, radius: f32, speed: f32) { todo!() }

/// F35. The same for the sphere around the point `height` above the
/// centre (at the centre a random direction of positive x, y, z).
#[doc(alias = "ncbadeflect_entrypoint_1")]
pub fn push_out_of_sphere<W: CameraState + ClockWorld + EngineWorld>(world: &mut W, camera: CameraRef, centre: &Vec3, height: f32, radius: f32, speed: f32) { todo!() }
```

```rust
//! Unit 4 (`player_camera.md`): `camera::wibble` (`overlays/ch/camerawibble.c`),
//! a placed actor that rolls pane 0's lens back and forth.

use crate::g3::standins::ClockWorld;
use crate::outside::LensWorld;
use bt_game_core::actors::framework::array::{Actor, ActorIndex};
use bt_game_core::actors::framework::kind::ActorInfo;
use bt_game_core::actors::framework::world::ActorWorld;

/// T3. The wibble's words in its actor, one view (R-4.8): `speed` in the
/// kind's local block (+0x24), `amplitude` in 4a g1's `target_yaw`
/// (+0x54), `phase` in +0x58 (L9's `timer`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Wibble {
    pub speed: f32,
    pub amplitude: f32,
    pub phase: f32,
}

impl Wibble {
    pub fn read(actor: &Actor) -> Self { todo!() }
    pub fn write(&self, actor: &mut Actor) { todo!() }
}

/// The wibble's world.
pub trait WibbleWorld: ActorWorld + LensWorld + ClockWorld {}
impl<W: ActorWorld + LensWorld + ClockWorld> WibbleWorld for W {}

/// F36. The kind (`D_808000E0_chcamerawibble`): update F38, first update
/// F37; the framework's standard hooks by symbol (O14).
#[doc(alias = "chcamerawibble_entrypoint_0")]
pub fn wibble_kind<W: WibbleWorld>() -> ActorInfo<W> { todo!() }

/// F37. The speed from the instance number (behaviour bits 15..7) times
/// 10, the amplitude from the scale.
#[doc(alias = "func_8080000C_chcamerawibble")]
pub fn wibble_first_update<W: WibbleWorld>(world: &mut W, actor: ActorIndex) { todo!() }

/// F38. The shake `sin(phase) * amplitude` on pane 0 (positive, then
/// negated), then the phase advances by `delta * speed`
/// [`func_8080004C` forwards to `func_8080006C`: D, K&R, the actor passes
/// through; one function].
#[doc(alias = "func_8080004C_chcamerawibble")]
#[doc(alias = "func_8080006C_chcamerawibble")]
pub fn wibble_update<W: WibbleWorld>(world: &mut W, actor: ActorIndex) { todo!() }
```

| Id | Original(s) | Rust item | Kind | Contract row | fixed/preferred |
|---|---|---|---|---|---|
| F1 | – | `camera_of_player` | helper | C1 | preferred |
| F2, F10 | `plcamera_entrypoint_0`, `_8` | `reset_player_camera`, `place_player_camera_behind` | ported | C1 | fixed |
| F3 | `_1` | `check_first_person_interrupt` | ported | C2 | fixed |
| F4 to F7 | `_2` to `_5` | `set_player_dynamic_mode` … `_rotation` | ported | C3 | fixed |
| F8, F9 | `_6`, `_7` | `deflect_player_camera`, `deflect_player_camera_from_sphere` | ported | C4 | fixed |
| F11, F12 | `_9`, `_10` | `set_player_camera_target`, `player_dynamic_mode` | ported | C5, C6 | fixed |
| F13, F14 | `func_80800300_plcamera`, `_11` | `nearby_probe_prop`, `look_from_player_at` | ported | C7, C8 | fixed |
| F15 to F17 | `_12` to `_14` | `queue_camera_placement`, `queue_player_camera_turn`, `player_camera_pose` | ported | C9, C10 | fixed |
| F18 to F24 | `ncfixposrot_entrypoint_0`, `_2` to `_5`, `_12`, `_13` | `FixedView::new`, `look_at`, `set_roll`, `set_rotation`, `set_position`, `position`, `rotation` | ported | C11 | fixed |
| – | `ncfixposrot_entrypoint_1` | the drop of `Camera::fixed` | dropped (D-20) | – | fixed |
| F25 to F31 | `_6` to `_11`, `_14` | `apply_fixed_view` … `start_fixed_letterbox` | ported | C12 to C15 | fixed |
| F32, F33 | `ncstart_entrypoint_0` | `start_prop_id` (helper of the id rule), `find_camera_start` | ported | C17 | fixed |
| F34, F35 | `ncbadeflect_entrypoint_0`, `_1` | `push_out_of_cylinder`, `push_out_of_sphere` | ported | C16 | fixed |
| F36, F37 | `chcamerawibble_entrypoint_0`, `func_8080000C` | `wibble_kind`, `wibble_first_update` | ported | C18 | fixed |
| F38 | `func_8080004C`, `func_8080006C` | `wibble_update` | merged (a forward and its callee) | C18 | fixed |

38 functions: 36 ported, 1 merged (F38), 1 dropped (`ncfixposrot_entrypoint_1`).
No caller in the game: F20 to F24, F29 to F31 (their docs say so).

## 6. The cut

Five files: `player_camera.rs`, `modes/fixed_pos_rot.rs`, `start.rs`,
`deflect.rs`, `wibble.rs`. The deflect pushes stay their own module (the
mapping's): the player camera's F8/F9 are their only callers.

## 7. Idioms

- **I1 (fixed). The panic sites.** F1 and the fixed view's lookup take the
  original's name for the message, so each site's panic is unique (V10,
  V11); F8/F9 test both pointers as the C and do nothing.
- **I2 (fixed). F14's order.** Player position, camera position, the two
  offsets, the dot, then the active byte cleared whatever follows; then
  the dot `> 0` strictly and C7 (only when the dot passes); the prop's
  position is the pose's position.
- **I3 (fixed). The pushes.** Return early outside the band (each bound
  with the 40 margin, strict `<` as the C) and beyond the reach (`reach²
  < dist²`: equal pushes); at distance 0 the random direction's draws in
  x, (y,) z order, all in 0 to 1 (the C's; reproduced).
- **I4 (preferred). The wibble's words** are one view (T3) over the
  actor's local block and two fields other kinds name differently
  (`target_yaw`, +0x58); the view reads and writes them, nothing else.

## 8. Names

| Id | Original | Rust |
|---|---|---|
| N1 | `_0` (interface F3 `reset_player_camera_from_view()`) | `reset_player_camera(player)`: the re-seat from the view; "behind" is `_8` (Q-4dL1-38) |
| N2 | `_13` (F3 `queue_camera_look_at(player, &Vec3)`) | `queue_player_camera_turn(player, yaw)` |
| N3 | `_14` (F3 `set_player_camera_words`) | `player_camera_pose(player)` |
| N4 | `_7` (4b-3 `deflect_player_camera_briefly`) | `deflect_player_camera_from_sphere` |
| N5 | `_9`'s words (4b-3 `set_target_words(first, second)`) | the target mode's point and blend (Q-4dL1-40) |
| N6 | the fixed camera's block (4b-3 `FixedCameraRef`, `create_`/`free_`/`set_fixed_camera_place`/`update_fixed_camera`) | `FixedView`, `new`/drop/`look_at`/`apply_fixed_view` |
| N7 | `ch/camerawibble` | `wibble`: speed, amplitude, phase |

## 9. For the specification and the adapter

- **Thresholds:** C7 `distance² < 4,000,000` (equal, one ulp below); C8
  dot `> 0` (0, ±tiny); C16 the band's two bounds and the reach (equal
  and one ulp each side); C17 entrance 0, 1, 8, 9, 40, 41, with and without
  the special sequence.
- **Stubs, in order:** C2's 4c calls (both branches); C8's world calls;
  C16's `next_unit` draws; C17's search and the prop calls.
- **Panics (DEVIATIONS rows):** V10 "player camera: no camera
  (`<original>`)", one message per entry (`_0`, `_2` to `_5`, `_8` to
  `_14`): every player gets a camera at its creation (4c), so no path
  reaches it in play as read (glitch candidate only for a slot without a
  player). V11 "fixed view: none (`<original>`)" for `_6`, `_7`, `_9`:
  `_9` from the facade outside mode 3 reaches it (the facade's callers,
  minigames and the cutscene, leave mode 3 they entered; glitch candidate).
- **Wibble:** many frames from phase 0 (the phase grows without bound, as
  the C).

## 10. Considered and rejected

- `FixedCameraRef` (4b-3's handle) kept: rejected, the view is owned
  (D-20) and only the camera holds it.
- Narrowing F11's blend or F8's sizes: no evidence (actor data).
- Splitting F3's double interrupt test into one read: rejected (O7, a
  4c call each).

## 11. Open questions

- **Q-4dL1-38 (against the interface plan F3 and 4b-3's R-leaf list).**
  The player camera's methods as declared here: `_0` takes the player (it
  passes through, both callers pass one) and re-seats rather than places
  behind; `_13` takes a yaw (the caller passes a float); `_14` returns
  the pose (no words are set); `_12`, `_6`, `_7` typed; `_2`'s mode a
  `DynamicMode`, `_3`'s value a `u8`. Recommendation: as declared.
  **Answered (2026-11-18, P2-105):** L1's forms are accepted as declared;
  the interface's F3 rows and 4b-3's R-leaf list follow.
- **Q-4dL1-39 (demand on 4b-3).** `Camera::fixed: Option<Box<FixedView>>`;
  `set_mode` creates (`FixedView::new`) and drops it; the R-leaf methods
  become `FixedView::look_at(&Vec3)` (4b-3's `set_main_fixed_camera_place`
  passes a point), `apply_fixed_view(camera)`, `release_fixed_camera
  (camera: CameraRef)` (the facade's `None` camera is the facade's stop:
  the C reads through NULL in the root's `fixed`). Recommendation: as
  written.
  **Answered (2026-11-18, P4-06):** as written; 4b-3's plan takes
  `Camera::fixed: Option<Box<FixedView>>` and the three R-leaf forms
  (applied by the 4b-3 plan's editor).
- **Q-4dL1-40 (demand on 4b-3).** `set_target_words(first: i32, second:
  i32)` and the R-leaf `set_target_mode_words` carry a point and a blend
  (`&Vec3`, `f32`): the target mode copies a vector and stores a float
  (`modes_placed.md`). Recommendation: typed.
  **Answered (2026-11-18, P4-06):** typed (`&Vec3`, `f32`) in 4b-3's plan
  (applied by the 4b-3 plan's editor).
- **Q-4dL1-41 (joins Q-4dL8-17, against L7).** The cube search's
  `_6` takes an id list; the probe passes its ROM list (T1).
  **Answered (2026-11-18, P2-112):** the cube searches take id lists,
  `&[i32]`, in the interface's F12 (`nearest_prop_with_ids`,
  `nearest_prop_with_ids_nearby`); F13 passes `&ids.0`.

## 12. Checks

- [x] C of all 38 functions read in full; each once in the table.
- [x] Assembly checked for the K&R and pass-through cases: `plcamera`
      `_0`, `_1`, `_8`, `_9`, `_10`; `ncfixposrot` `_4`, `_5`, `_9`;
      `func_8080000C`/`_4C`/`_6C` (the wibble's offsets). No undefined
      locals.
- [x] Contract complete; stop points V10, V11, the root's V4.
- [x] Thresholds with bands (§9).
- [x] O6 and D exceptions stated.
- [x] No values of `D_80800510`, of the descriptor or of literals beyond
      the C's thresholds.
- [x] Declarations compile.
- Not checked: wave 5's callers beyond their argument kinds.
