# Plan: bt_game::subsystems::camera::modes::{dolly, fixed_position, jiggy_jig, pan, pivot, spiral, string, target, waypoint} (from overlays/nc/ba/dolly.c, fixpos.c, jig.c, pan.c, pivot.c, spiral.c, string.c, target.c, waypoint.c and overlays/ch/camwaypoint.c, decomp dd255b2)

Group L1, unit 2 of 8. Progress note, the shared items (F1 to F4, T1)
and the group questions: `modes.md`. The F and T ids run on from unit 1
through unit 3 (one numbering for `camera::modes`).

## 1. Summary

The dynamic camera's modes that a placed thing drives: the camera
volumes of the map (dolly, fixed position, spiral: node kinds 3, 1, 7,
started by 4b-3's `apply_camera_volume`), the target mode (a point the
root sets), the orbits that keep their yaw (pan, pivot), the string
distance, the unused jig orbit, and the waypoints (a list of up to four
planes the swim, pivot and string modes route their look point through,
filled each frame by the placed `camwaypoint` actors).

Shape (R-leaf, R-hook): each mode is a module of free functions
`(world, camera)`; the hooks have 4b-3's signature `fn(&mut W,
CameraRef)` and the mode table names them; each component is a plain
record, a field of `DynamicCamera` (R-field demand, Q-4dL1-43); the
waypoint actor is a stage F kind with one typed view of its words
(R-4.8).

## 2. Contract (ids C)

| Id | Original (callers) | Reads / writes | Calls | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `ncbadolly_entrypoint_1`, `_3` (mode table row 13) | rw `DollyCamera` | `set_target_mode`, `focus`, `length_xz`, `set_length`, `follow`, `resolve_frame`, F4 | none | – | none | – | – | `alternate_spring` (written, never read) |
| C2 | `ncbadolly_entrypoint_4` (4b-3 `apply_camera_volume`, kind 3) | w `DollyCamera`; the spring | unit 5's node getters (flag 1, target, position, spring, alternate spring, near, far), `set_spring`, `Target::set_extra(…, 150)` | **V12** | – | none | node: the volume's node of the map's camera data, kind 3 (data-driven) | – | – |
| C3 | `ncbafixpos_entrypoint_1`, `func_8080003C`, `_3` (row 6) | rw `FixedPositionCamera` | `set_target_mode`, 4c `floor_height_of` (result unused, kept: O7), `water_byte_1`, `surface_height_of`, `Distance::height`, `follow`, `resolve_frame`, F4 | none | – | none | – | – | – |
| C4 | `ncbafixpos_entrypoint_4` (`apply_camera_volume`, kind 1) | w the component; the spring | node getters (flags 2 and 1, target, position, spring, alternate spring), `set_spring`, `set_extra(…, 100)` | **V12** | – | none | node: as C2, kind 1 | – | the alternate spring (read, dropped) |
| C5 | `ncbajig_entrypoint_1`, `_3` (no row; no caller) | rw `JigCamera` | profile, spring, band, slope, target mode 5; `Distance::clamp`, `set_limits`, `follow_with_collision`, `blocked_long`, `escape_behind`, `report_distance` | none | – | none | – | – | – |
| C6 | `func_80800048_ncbapan`, `ncbapan_entrypoint_1`, `_3` (row 8) | rw `PanCamera` | `yaw_of_xz_vector` (`None`: 0), `avoid_walls`, `Yaw::clamp`, `follow_flat_with_collision`, `blocked_long`, `is_too_far`, `escape_behind`, `report_distance`, F4 | none | – | none | – | – | – |
| C7 | `ncbapivot_entrypoint_1`, `_3` (row 19) | – | `Sway::set_enabled`, `avoid_walls`, C11 `route`, `Distance::clamp`, `Target::extra` yaw offset, `follow_flat_with_collision`, `is_too_far` (twice), `notify_player_record` | none | – | none | – | – | – |
| C8 | `ncbaspiral_entrypoint_1`, `_3` (row 18), `_4` (no caller), `_5` (`apply_camera_volume`, kind 7) | rw `SpiralCamera` | `yaw_towards_point` (`None`: 0), `Yaw::set_limit(±10)`; `_5`: the node's number, 4b `first_prop_with_id(n + 0x1D1, Some(player cube))`, prop position | **V12**, **V13** | – | none | volume: as C2, kind 7 | `_4`: the vector in `$a1` [D] | – |
| C9 | `ncbastring_entrypoint_3` (no caller), `_4` (the root, each frame in mode 17) | rw `StringCamera` | `target_sphere`, `current_range`, C11 `route`, `avoid_walls`, `follow_with_collision`, `blocked_long`, `escape_behind`, `report_distance` | none | – | none | – | – | the component (nothing reads it) |
| C10 | `func_80800008_ncbatarget`, `ncbatarget_entrypoint_1`, `_3` (row 20), `_4`, `_5` (the root's `set_target_words`, from `player_camera` F11) | rw `TargetModeCamera` | profile, spring, target mode 1, band 1, slope 5, `Sway::set_enabled`, `yaw_towards_point`, `Yaw::set_limit`, `follow_flat_with_collision`, `report_distance`, F4 | none | – | none | blend: literals 0 and 0.25 (wave 5 through F11); point: the boss's data | `_5`: the vector in `$a1` [D] | – |
| C11 | `ncbawaypoint_entrypoint_1` (the root after the update, count ≠ 0), `_2` (C12), `_3` (swim, pivot, string) | rw `WaypointList` | `distance`, `dot`, `subtract` | none | – | none | count 0 to 4 (F56 refuses a fifth) | – | – |
| C12 | `chcamwaypoint_entrypoint_0`, `func_8080000C`, `func_8080005C` (the marker registry; the framework) | the actor's words (T13), position, rotation; the main camera's controller mode | `set_direction_from_angles`, `dot`, `main_camera`, `main_player`, `is_point_in_sphere`, C11 `add` | **V14** | behaviour bits 15..7 unsigned | none | – | descriptor by symbol (O14) | – |

**Exceptions.** O6: F56's `bool` (the C's result, the caller ignores
it). D7: none. O7: none (C3's unused 4c read stays in its place).
**Undefined locals (asm checked):** the three `start` functions (C2,
C4, C8) take the node's fields through getters that write a local only
when the node has the field; the locals are not initialised (the
stack slots are read as they come) → V12. No other undefined local in
the unit's assembly.

## 3. State

| Original | Class | Becomes |
|---|---|---|
| components 7, 8, 11, 14, 16, 18, 20, 22, 23 of the dynamic camera | the dynamic camera's | `DollyCamera` (T4), `FixedPositionCamera` (T5), `JigCamera` (T6), `PanCamera` (T7), `ReservedWord` (pivot, T1), `SpiralCamera` (T8), `StringCamera` (T9), `TargetModeCamera` (T10), `WaypointList` (T12): fields of `DynamicCamera` (Q-4dL1-43) |
| the size functions `_0` of the nine | – | dropped (D-20) |
| `D_80800130_chcamwaypoint` | descriptor | F58 |
| the waypoint actor's plane words | the actor's (R-local) | `WaypointPlane` (T13) |

## 4. Types and 5. Functions

```rust
//! `camera::modes::dolly` (`overlays/nc/ba/dolly.c`), row 13: a camera on
//! a horizontal track from a dolly volume (node kind 3). Unit 2
//! (`modes_placed.md`).

use super::ModeWorld;
use crate::g3::camera::CameraRef;
use bt_core::math::vec3::Vec3;

/// T4. Component 7 (0x2C bytes).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct DollyCamera {
    /// +0x00: the track's point (the node's position; its height is the
    /// camera's).
    pub track: Vec3,
    /// +0x0C: the node's target.
    pub target: Vec3,
    /// +0x18, +0x1C: the distance's upper and lower bound.
    pub far: f32,
    pub near: f32,
    /// +0x20: the node's flag 1: resolve the frame's collisions [O1: the
    /// 0/1 of a test, only tested].
    pub resolve: u8,
    /// +0x21: set by the enter, cleared by F32; the update waits for it.
    pub idle: u8,
    /// +0x24, +0x28: the node's alternate spring (stored, never read).
    pub alternate_spring: [f32; 2],
}

/// F30. Idle; target mode 1.
#[doc(alias = "ncbadolly_entrypoint_1")]
pub fn enter<W: ModeWorld>(world: &mut W, camera: CameraRef) { todo!() }

/// F31. Unless idle: the flat distance from the focus clamped to near, then
/// far, then to the track's flat distance; the point at that distance
/// towards the track, at the track's height; the spring's follow; with
/// `resolve` the frame's resolve; look from the focus.
#[doc(alias = "ncbadolly_entrypoint_3")]
pub fn update<W: ModeWorld>(world: &mut W, camera: CameraRef) { todo!() }

/// F32. From the volume's node: flag 1, target, position, spring (set),
/// alternate spring, near, far; not idle; the target's extra point (the
/// node's target, 150) [4b-3's `start_dolly`]. A node without one of the
/// read fields reads an undefined local: panic (row V12).
#[doc(alias = "ncbadolly_entrypoint_4")]
pub fn start<W: ModeWorld>(world: &mut W, camera: CameraRef, node: i32) { todo!() }
```

```rust
//! `camera::modes::fixed_position` (`overlays/nc/ba/fixpos.c`), row 6: the
//! camera of a fixed-position volume (node kind 1). Unit 2
//! (`modes_placed.md`).

use super::ModeWorld;
use crate::g3::camera::CameraRef;
use bt_core::math::vec3::Vec3;

/// T5. Component 8 (0x1C bytes).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FixedPositionCamera {
    /// +0x00: the node's position.
    pub position: Vec3,
    /// +0x0C: the node's target.
    pub target: Vec3,
    /// +0x18: node flag 2 (the height is the node's) [O1: 0/1, tested].
    pub fixed_height: u8,
    /// +0x19: node flag 1 (resolve the frame) [O1].
    pub resolve: u8,
    /// +0x1A: set by the enter, cleared by F36.
    pub idle: u8,
}

/// F33. Idle; target mode 1.
#[doc(alias = "ncbafixpos_entrypoint_1")]
pub fn enter<W: ModeWorld>(world: &mut W, camera: CameraRef) { todo!() }

/// F34. The player's floor height read once unused (a 4c call, kept), then
/// the water surface's height when the water byte is set, else the floor's;
/// plus the distance component's height.
#[doc(alias = "func_8080003C_ncbafixpos")]
pub fn player_height<W: ModeWorld>(world: &mut W, camera: CameraRef) -> f32 { todo!() }

/// F35. Unless idle: the node's x and z, its height or F34's; the spring's
/// follow; with `resolve` the frame's resolve; look from the focus.
#[doc(alias = "ncbafixpos_entrypoint_3")]
pub fn update<W: ModeWorld>(world: &mut W, camera: CameraRef) { todo!() }

/// F36. From the volume's node: flags 2 and 1, target, position, spring
/// (set), the alternate spring read and dropped; not idle; the target's
/// extra point (the node's target, 100) [4b-3's `start_fixed_position`].
/// Undefined locals as F32 (row V12).
#[doc(alias = "ncbafixpos_entrypoint_4")]
pub fn start<W: ModeWorld>(world: &mut W, camera: CameraRef, node: i32) { todo!() }
```

```rust
//! `camera::modes::jiggy_jig` (`overlays/nc/ba/jig.c`): an orbit at a fixed
//! distance and pitch. Component 11; the mode table has no row for it.
//! Unit 2 (`modes_placed.md`).

use super::ModeWorld;
use crate::g3::camera::CameraRef;

/// T6. Component 11 (0xC bytes).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct JigCamera {
    pub max_distance: f32,
    pub pitch: f32,
    /// +0x08: nothing reads or writes it.
    pub unused: u32,
}

/// F37. The spring, distance 290 and pitch 12, band 0, slope 5, target
/// mode 5. No caller in the game (decomp `dd255b2`).
#[doc(alias = "ncbajig_entrypoint_1")]
pub fn enter<W: ModeWorld>(world: &mut W, camera: CameraRef) { todo!() }

/// F38. Orbit, the distance at most `max_distance`, the pitch limits at
/// `pitch`; the follow with the collision; when moved, blocked long and
/// escaped: the report. [The two focus forwards: merged.] No caller in the
/// game (decomp `dd255b2`).
#[doc(alias = "ncbajig_entrypoint_3")]
#[doc(alias = "func_80800008_ncbajig")]
#[doc(alias = "func_80800028_ncbajig")]
pub fn update<W: ModeWorld>(world: &mut W, camera: CameraRef) { todo!() }
```

```rust
//! `camera::modes::pan` (`overlays/nc/ba/pan.c`), row 8: an orbit that
//! keeps its yaw. Unit 2 (`modes_placed.md`).

use super::ModeWorld;
use crate::g3::camera::CameraRef;

/// T7. Component 14 (4 bytes): the kept yaw.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PanCamera {
    pub yaw: f32,
}

/// F39. The yaw of the position's flat offset from the focus into the
/// component (0 for a zero offset, as the C's `yaw_of_xz_vector`).
#[doc(alias = "func_80800048_ncbapan")]
pub fn keep_yaw<W: ModeWorld>(world: &mut W, camera: CameraRef) { todo!() }

/// F40. The default profile, the spring, target mode 1, band 1, slope 5;
/// F39.
#[doc(alias = "ncbapan_entrypoint_1")]
pub fn enter<W: ModeWorld>(world: &mut W, camera: CameraRef) { todo!() }

/// F41. Orbit with the avoidance; the clamped yaw replaces the kept one
/// only when the clamp changed it; the kept yaw is used; the flat follow;
/// when moved: (blocked long or too far) and escaped, the report; F39;
/// look from the focus. [The two focus forwards: merged.]
#[doc(alias = "ncbapan_entrypoint_3")]
#[doc(alias = "func_80800008_ncbapan")]
#[doc(alias = "func_80800028_ncbapan")]
pub fn update<W: ModeWorld>(world: &mut W, camera: CameraRef) { todo!() }
```

```rust
//! `camera::modes::pivot` (`overlays/nc/ba/pivot.c`), row 19: an orbit with
//! the target's yaw offset, routed through the waypoints. Component 16 is a
//! `ReservedWord`. Unit 2 (`modes_placed.md`).

use super::ModeWorld;
use crate::g3::camera::CameraRef;

/// F42. The default profile, the spring, target mode 1, band 1, slope 5.
#[doc(alias = "ncbapivot_entrypoint_1")]
pub fn enter<W: ModeWorld>(world: &mut W, camera: CameraRef) { todo!() }

/// F43. The sway on; the avoidance; the look point is the focus routed
/// through the waypoints; orbit from it, the distance clamped with the
/// waypoints' length added and taken off again; the yaw plus the target's
/// offset; the flat follow; when moved: blocked long, then escape and
/// report; else too far from the look point or from the focus, then escape
/// and report; look from the focus; with waypoints, the player record's
/// note. [The focus forward: merged.]
#[doc(alias = "ncbapivot_entrypoint_3")]
#[doc(alias = "func_80800008_ncbapivot")]
pub fn update<W: ModeWorld>(world: &mut W, camera: CameraRef) { todo!() }
```

```rust
//! `camera::modes::spiral` (`overlays/nc/ba/spiral.c`), row 18: an orbit
//! whose yaw stays within 10 of the direction from a centre prop (spiral
//! volumes, node kind 7). Unit 2 (`modes_placed.md`).

use super::ModeWorld;
use crate::g3::camera::CameraRef;
use bt_core::math::vec3::Vec3;

/// T8. Component 18 (0x10 bytes).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SpiralCamera {
    /// +0x00: the volume whose centre is held; -1 for none [O4: the C's -1
    /// is compared with the volume ids].
    pub volume: i32,
    /// +0x04: the centre prop's position.
    pub centre: Vec3,
}

/// F44. The spring, target mode 1, band 1, slope 5; no centre.
#[doc(alias = "ncbaspiral_entrypoint_1")]
pub fn enter<W: ModeWorld>(world: &mut W, camera: CameraRef) { todo!() }

/// F45. Orbit, the yaw within 10 of the yaw from the centre to the focus
/// (0 for the same x and z); the follow with the collision; the escape and
/// the report as the ledge. [The two focus forwards: merged.]
#[doc(alias = "ncbaspiral_entrypoint_3")]
#[doc(alias = "func_80800008_ncbaspiral")]
#[doc(alias = "func_80800028_ncbaspiral")]
pub fn update<W: ModeWorld>(world: &mut W, camera: CameraRef) { todo!() }

/// F46. The centre from `centre`, no volume [D: K&R, the vector passes
/// through in the second register]. No caller in the game (decomp
/// `dd255b2`).
#[doc(alias = "ncbaspiral_entrypoint_4")]
pub fn set_centre<W: ModeWorld>(world: &mut W, camera: CameraRef, centre: &Vec3) { todo!() }

/// F47. For a new volume: its node's number `n`, the prop with id
/// `n + 0x1D1` nearest the player first (4b `first_prop_with_id(id, Some(cube))`), its
/// position as the centre; the volume kept [4b-3's `start_spiral`]. No
/// prop: the C reads through NULL, panic (row V13); a node without the
/// number reads an undefined local (row V12).
#[doc(alias = "ncbaspiral_entrypoint_5")]
pub fn start<W: ModeWorld>(world: &mut W, camera: CameraRef, volume: i32) { todo!() }
```

```rust
//! `camera::modes::string` (`overlays/nc/ba/string.c`), mode 17: the
//! distance held as on a string. The mode table's row 17 has no hooks; the
//! root runs F49 each frame in mode 17. Its enter is the ledge's (F21).
//! Unit 2 (`modes_placed.md`).

use super::ModeWorld;
use crate::g3::camera::CameraRef;

/// T9. Component 20 (0xC bytes): written by F49; nothing in the game reads
/// it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct StringCamera {
    pub near: f32,
    pub far: f32,
    /// +0x08: one bound came from the distance range [O1: 0/1].
    pub adjusted: u8,
}

/// F48. With waypoints: the focus routed through them; orbit (the avoidance
/// without waypoints); the follow with the collision; when moved and not
/// blocked long: when 1.5 times the range's far value lies below both the
/// total distance and the new distance and it escaped, the report; when
/// blocked long and escaped, the report. [The focus and the target-sphere
/// forwards: merged.] No caller in the game (decomp `dd255b2`).
#[doc(alias = "ncbastring_entrypoint_3")]
#[doc(alias = "func_80800008_ncbastring")]
#[doc(alias = "func_8080007C_ncbastring")]
pub fn update<W: ModeWorld>(world: &mut W, camera: CameraRef) { todo!() }

/// F49. The distance from the target sphere's centre as both bounds; a
/// bound outside the distance range is replaced by the range's (near below
/// the range: far := the range's far; else far above it: near := the
/// range's near), with `adjusted` [4b-3's `update_string_distance`].
#[doc(alias = "ncbastring_entrypoint_4")]
pub fn update_distance<W: ModeWorld>(world: &mut W, camera: CameraRef) { todo!() }
```

```rust
//! `camera::modes::target` (`overlays/nc/ba/target.c`), row 20: frames the
//! player with a point, the yaw locked on the point's direction. Unit 2
//! (`modes_placed.md`).

use super::ModeWorld;
use crate::g3::camera::CameraRef;
use bt_core::math::vec3::Vec3;

/// T10. Component 22 (0x10 bytes).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TargetModeCamera {
    pub point: Vec3,
    /// +0x0C: how far the look point moves from the focus to the point.
    pub blend: f32,
}

/// F50. The look point: the focus moved towards the point by `blend`.
#[doc(alias = "func_80800008_ncbatarget")]
pub fn look_point<W: ModeWorld>(world: &mut W, camera: CameraRef) -> Vec3 { todo!() }

/// F51. The default profile, the spring, target mode 1, band 1, slope 5;
/// the point zeroed, blend 0.5; the sway on.
#[doc(alias = "ncbatarget_entrypoint_1")]
pub fn enter<W: ModeWorld>(world: &mut W, camera: CameraRef) { todo!() }

/// F52. The sway on; orbit from the focus; the yaw locked to the yaw from
/// the point to the focus (0 for the same x and z); the flat follow; when
/// moved, blocked long and escaped: the report; look from the look point.
/// [`func_80800058` forwards to `focus`: merged.]
#[doc(alias = "ncbatarget_entrypoint_3")]
#[doc(alias = "func_80800058_ncbatarget")]
pub fn update<W: ModeWorld>(world: &mut W, camera: CameraRef) { todo!() }

/// F53, F54. The blend; the point [D: K&R, the vector passes through in
/// the second register] (4b-3's `set_target_words`, Q-4dL1-40).
#[doc(alias = "ncbatarget_entrypoint_4")]
pub fn set_blend<W: ModeWorld>(world: &mut W, camera: CameraRef, blend: f32) { todo!() }
#[doc(alias = "ncbatarget_entrypoint_5")]
pub fn set_point<W: ModeWorld>(world: &mut W, camera: CameraRef, point: &Vec3) { todo!() }
```

```rust
//! `camera::modes::waypoint` (`overlays/nc/ba/waypoint.c`,
//! `overlays/ch/camwaypoint.c`): up to four waypoints (a point and a plane)
//! the swim, pivot and string modes route their look point through; the
//! placed actor that adds one each frame. Unit 2 (`modes_placed.md`).

use super::ModeWorld;
use crate::g3::camera::CameraRef;
use bt_core::math::vec3::Vec3;
use bt_game_core::actors::framework::array::{Actor, ActorIndex};
use bt_game_core::actors::framework::kind::ActorInfo;
use bt_game_core::actors::framework::world::ActorWorld;

/// T11. A waypoint (0x20 bytes).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Waypoint {
    pub point: Vec3,
    pub normal: Vec3,
    /// The plane's offset along the normal.
    pub offset: f32,
    /// +0x1C: the distance to the look point of the last routing (F57's
    /// sort key; the add leaves it).
    pub key: f32,
}

/// T12. Component 23 (0x84 bytes).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct WaypointList {
    /// +0x00 [O1: the C's `s32`, 0 to 4].
    pub count: i32,
    pub entries: [Waypoint; 4],
}

/// F55. Empties the list (the root, each frame after the update, when the
/// count is not 0).
#[doc(alias = "ncbawaypoint_entrypoint_1")]
pub fn clear<W: ModeWorld>(world: &mut W, camera: CameraRef) { todo!() }

/// F56. Adds a waypoint; `false` when four are held (the caller ignores it).
#[doc(alias = "ncbawaypoint_entrypoint_2")]
pub fn add<W: ModeWorld>(world: &mut W, camera: CameraRef, point: &Vec3, normal: &Vec3, offset: f32) -> bool { todo!() }

/// F57. Keys every waypoint by its distance to `look`, sorts by key
/// (insertion, stable), then for each in order whose plane separates `look`
/// and `position` strictly: adds the distance from `look` to its point and
/// moves `look` there. The added distance.
#[doc(alias = "ncbawaypoint_entrypoint_3")]
pub fn route<W: ModeWorld>(world: &mut W, camera: CameraRef, look: &mut Vec3, position: &Vec3) -> f32 { todo!() }

/// T13. The waypoint actor's words in its local block (R-4.8, one view):
/// the plane's normal (+0x18) and offset (+0x24).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct WaypointPlane {
    pub normal: Vec3,
    pub offset: f32,
}

impl WaypointPlane {
    pub fn read(actor: &Actor) -> Self { todo!() }
    pub fn write(&self, actor: &mut Actor) { todo!() }
}

/// F58. The kind (`D_80800130_chcamwaypoint`): update F60, first update
/// F59; the framework's standard hooks by symbol (O14).
#[doc(alias = "chcamwaypoint_entrypoint_0")]
pub fn waypoint_kind<W: ModeWorld + ActorWorld>() -> ActorInfo<W> { todo!() }

/// F59. The normal from the actor's rotation (length 1), the offset its
/// position along it.
#[doc(alias = "func_8080000C_chcamwaypoint")]
pub fn waypoint_first_update<W: ModeWorld + ActorWorld>(world: &mut W, actor: ActorIndex) { todo!() }

/// F60. With the main camera in controller mode 2: when the main player or
/// else the camera lies within the instance number times 10 of the actor,
/// F56 with the actor's position and plane. No main camera: the C reads
/// through NULL, panic (row V14).
#[doc(alias = "func_8080005C_chcamwaypoint")]
pub fn waypoint_update<W: ModeWorld + ActorWorld>(world: &mut W, actor: ActorIndex) { todo!() }
```

| Id | Original(s) | Rust item | Kind | Contract row | fixed/preferred |
|---|---|---|---|---|---|
| – | `ncbadolly_entrypoint_0`, `ncbafixpos_`, `ncbajig_`, `ncbapan_`, `ncbapivot_`, `ncbaspiral_`, `ncbastring_`, `ncbatarget_`, `ncbawaypoint_entrypoint_0` | the component types' sizes | dropped (D-20) | – | fixed |
| F1 | `ncbadolly_`, `ncbafixpos_`, `ncbajig_`, `ncbapan_`, `ncbapivot_`, `ncbaspiral_`, `ncbastring_`, `ncbatarget_entrypoint_2` | `empty_hook` (unit 1) | merged (§6.7) | – | fixed |
| F30 to F32 | `ncbadolly_entrypoint_1`, `_3`, `_4` | `dolly::enter`, `update`, `start` | ported | C1, C2 | fixed |
| F33 to F36 | `ncbafixpos_entrypoint_1`, `func_8080003C`, `_3`, `_4` | `fixed_position::enter`, `player_height`, `update`, `start` | ported | C3, C4 | fixed |
| F37, F38 | `ncbajig_entrypoint_1`, `_3` (+ `func_80800008`, `func_80800028`) | `jiggy_jig::enter`, `update` | ported; the forwards merged | C5 | fixed |
| F39 to F41 | `func_80800048_ncbapan`, `_1`, `_3` (+ `func_80800008`, `func_80800028`) | `pan::keep_yaw`, `enter`, `update` | ported; forwards merged | C6 | fixed |
| F42, F43 | `ncbapivot_entrypoint_1`, `_3` (+ `func_80800008`) | `pivot::enter`, `update` | ported; forward merged | C7 | fixed |
| F44 to F47 | `ncbaspiral_entrypoint_1`, `_3` (+ `func_80800008`, `func_80800028`), `_4`, `_5` | `spiral::enter`, `update`, `set_centre`, `start` | ported; forwards merged | C8 | fixed |
| F21 | `ncbastring_entrypoint_1` | `ledge::enter` (unit 1) | merged (a duplicate, §6.7) | – | fixed |
| F48, F49 | `ncbastring_entrypoint_3` (+ `func_80800008`, `func_8080007C`), `_4` | `string::update`, `update_distance` | ported; forwards merged | C9 | fixed |
| F50 to F54 | `func_80800008_ncbatarget`, `_1`, `_3` (+ `func_80800058`), `_4`, `_5` | `target::look_point`, `enter`, `update`, `set_blend`, `set_point` | ported; forward merged | C10 | fixed |
| F55 to F57 | `ncbawaypoint_entrypoint_1` to `_3` | `waypoint::clear`, `add`, `route` | ported | C11 | fixed |
| F58 to F60 | `chcamwaypoint_entrypoint_0`, `func_8080000C`, `func_8080005C` | `waypoint_kind`, `waypoint_first_update`, `waypoint_update` | ported | C12 | fixed |

59 functions: 31 ported (F30 to F60), 9 dropped (the sizes), 10 forwards
merged into their callers' calls (jig 2, pan 2, pivot 1, spiral 2,
string 2, target 1: each forward calls one root function and passes its
result through, PORTING_GUIDE §6.7 by the merge rule of the planner
brief §5.3), 8 empty hooks merged into F1, 1 duplicate merged into F21.
No caller in the game: F37, F38, F46, F48 (their docs say so).
No function of the unit is without C.

## 6. The cut

One file per mode (the mapping's modules): `dolly.rs`,
`fixed_position.rs`, `jiggy_jig.rs`, `pan.rs`, `pivot.rs`, `spiral.rs`,
`string.rs`, `target.rs`, `waypoint.rs` (both TUs: the list and the
actor that fills it are one module, as the mapping has it). The volume
`start` functions stay in their modes; 4b-3 calls them by kind through
its `CameraWorld` methods, which the World forwards here (Q-4dL1-46).

## 7. Idioms

- **I1 (fixed). The component access.** Each function takes the
  component through `dynamic_mut(world, camera).<field>` (F2) for the
  span of its own reads and writes, and drops the borrow before a root
  call that takes the world; the C's reads and writes keep their order
  around each call (O7).
- **I2 (fixed). The common tails.** Each update ends with F4 (look from
  the point) where the C does; F3's orbit is the C's distance, pitch
  and yaw of the offset, computed once at the top as the C does.
- **I3 (fixed). The escape and the report.** The C's conditions are
  kept as written per mode: `escape_behind`'s result is only read where
  the C reads it (demand Q-4dL1-45); the order "blocked long" before
  "too far" is the C's.
- **I4 (fixed). The waypoint sort** (F57) is the C's insertion sort with
  strict `<` (stable for equal keys); the side test is strict on both
  sides (a look point on a plane does not route).
- **I5 (preferred). The waypoint actor's words** are one view (T13) read
  at the update and written at the first update; nothing else touches
  them.

## 8. Names

| Id | Original | Rust |
|---|---|---|
| N1 | 4b-3 `start_dolly`, `start_fixed_position`, `start_spiral` (R-leaf: `CameraWorld` methods, Q-4dL1-46 (b)) | `dolly::start(node)`, `fixed_position::start(node)`, `spiral::start(volume)`, which the World's `CameraWorld` methods forward to |
| N2 | 4b-3 `update_string_distance` (a `CameraWorld` method) | `string::update_distance` |
| N3 | 4b-3 `set_target_mode_words(i32, i32)` | `target::set_point(&Vec3)`, `target::set_blend(f32)` (Q-4dL1-40); the forwarding `CameraWorld` method keeps 4b-3's name, `set_target_mode_words(camera, &Vec3, f32)` (part A's request) |
| N4 | 4b-3 `update_waypoint` (`_ncbawaypoint_entrypoint_1`) | `waypoint::clear` (it empties the list) |
| N5 | `jig` | `jiggy_jig` (the mapping's module; the camera of the Jiggy dance, which no table row names) |
| N6 | the dolly's +0x24/+0x28 | `alternate_spring` (the node's second spring pair) |

## 9. For the specification and the adapter

- **Thresholds:** C1 near/far/track clamps (equal and one ulp each
  side); C6 the clamp's change test (equal yaw: the kept one stays);
  C8 the ±10 window (equal); C9 the range test (near below the range,
  far above, both inside); C10 the same x and z (yaw 0); C11 the fifth
  add (refused), the plane side test at 0 and ±tiny, equal keys (order
  kept); C12 the instance radius `n * 10` (equal: the C's sphere test).
- **Stubs, in order:** the root calls of each update as listed in C1 to
  C10; C3's 4c reads (the unused first one included).
- **Adapter:** the components as the dynamic camera's bytes at their
  offsets (T4 to T12 docs); C8 `_4` and C10 `_5` take the vector from
  `$a1` [D].
- **Panics (DEVIATIONS rows):**
  - V12 "dolly start: node without <field>", "fixed position start:
    node without <field>", "spiral start: node without its number"
    (one message per field read; the getters' `Option` taken with
    `expect`, Q-4dL1-47 (b)): the C reads an uninitialised local. Marked
    as a glitch candidate (P1-22). The row states the traced domain:
    unreachable by code, independent of the map data: 4b-3's volume
    dispatch calls each start only for a node of the matching kind (3, 1,
    7), and the getters each start calls name fields that kind has
    (case check Q-4dL1-47, `CASE_CHECKS_W4.md`).
  - V13 "spiral start: no centre prop": the C reads the prop's position
    through NULL (a crash on the console too). Reached when a spiral
    volume's map has no prop with the id near the player; whether a map
    does is not known: glitch candidate.
  - V14 "camera waypoint: no main camera": the C reads the main
    camera's controller mode through NULL. The actor lives only in maps
    with a main camera; glitch candidate (the window between the
    camera's free and the actor's removal at a map change is not
    known).

## 10. Considered and rejected

- **One generic orbit function for the orbit modes** (pan, pivot,
  spiral, jig, ledge, climb): the conditions and call orders differ in
  each; a shared function would need flags per mode and hide the C's
  order. Rejected; the shared parts are the helpers F2 to F4.
- **The target mode's words as two `i32`** (4b-3's proposal): the C
  copies a vector and stores a float. Rejected (Q-4dL1-40).
- **Dropping the dolly's alternate spring** (never read): the start
  writes it from the node; kept as a field so the adapter's layout and
  the spec's store order hold (O7).
- **Splitting `waypoint` into two modules** (list and actor): the
  mapping makes them one; the actor only calls F56.
- **4b-3 calling the volume starts, the string distance and the waypoint
  clear by their module paths** (the planner's (a)): rejected by P2-45
  (Q-4dL1-46): the root calls a leaf through `CameraWorld` (R-leaf).

## 11. Open questions

- **Q-4dL1-46 (demand on 4b-3, R-leaf).** The volume starts and the
  string distance by their module paths (N1, N2), and `update_waypoint`
  as `waypoint::clear` (N4); `apply_camera_volume` calls them with the
  node (`i32`) it holds. Options: (a) the module paths; (b) world
  methods. Recommendation (a).
  **Answered (2026-11-18, P2-45):** (b), against the planner: 4b-3's
  `apply_camera_volume` reaches the volume starts, the string distance
  and the waypoint clear through `CameraWorld` methods (R-leaf: the root
  calls a leaf through its service trait; 4b-3 is ported before L1), and
  the concrete World forwards them to this unit's functions, which keep
  the names of N1, N2 and N4. The method names are 4b-3's (applied by the
  4b-3 plan's editor).
- **Q-4dL1-47 (author).** V12's three starts: 4b-3 dispatches by kind
  and the kinds' records carry the fields, so the panic is not reached
  as read. Options: (a) panic per the rule (as planned); (b) take the
  getter's result as `Option` and `expect` (the same panic, one message
  per field). Recommendation (b), which is (a) written with the
  getters' `Option`.
  **Answered (2026-11-18, P1-22):** (b): the getters' `Option` with
  `expect`, one unique message per field, and a DEVIATIONS row marked as
  a glitch candidate that states the traced domain (unreachable by code:
  the dispatch and the getters test the same kind; §9 V12).

## 12. Checks

- Declarations: the nine files above compile in `workers/p4d/l1`
  (`cargo check`, no error; the warnings for `todo!()` bodies allowed).
- Tally: 59 of the mapping's 59 functions accounted for (§5).
- Callers: by a search of the decompilation's sources for each entry
  point (the mode table's rows from 4b-3's `dynamic.md`).
- Not checked: the oracle (no gate); 4b-3's `apply_camera_volume` beyond
  its plan; whether any map lacks the spiral centre prop (V13).
