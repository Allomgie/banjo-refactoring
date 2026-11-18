# Plan: bt_game::subsystems::camera::modes::{bee, climb, death, dive, fly, ledge, submarine, suck, swim, talon_torpedo} and the shared items of camera::modes (from overlays/nc/ba/bee.c, climb.c, die.c, dive.c, fly.c, glide.c, ledge.c, sub.c, suck.c, swim.c, kaztorp.c, decomp dd255b2)

Group L1, unit 1 of 8. This file also holds the group's progress note
and, after §12, the group section (§G: the cut, the shared types, the
demands, the questions against the interface plan).

> **Progress note (group L1, kept current).**
> All eight units planned; the group section §G below is written; the
> scratch crate `workers/p4d/l1` compiles (`cargo check`, no error) with
> every unit's declarations and `src/demands.rs`.
> Plans: (1) `modes.md` (this file), (2) `modes_placed.md`, (3)
> `first_person.md`, (4) `player_camera.md`, (5) `node_db.md`, (6)
> `pod.md`, (7) `pod_dialog.md`, (8) `pod_node_cam.md`.
> Done: briefs; §3 documents (STAGE_F_RECORD, 4d INTERFACE §1 to §12 as
> needed, QUESTIONS_W4_W5, ARCHITECTURE §4.4/§4.15 and the decision log,
> PORTING_GUIDE §3, §6 to §8 and the cited RULES, VERIFICATION §3 to §4,
> REVIEW_CRITERIA §4 to §5); 4b-3's plans controller, views, dynamic; the
> mapping entries of all 36 TU parts; the C of every TU in full.
> Open: nothing of the scope; the questions of §11 of each plan and §G.
> Answers applied (2026-11-18): every L1 id of `QUESTIONS_W4_OPUS.md`
> has its `Answered` or `Settled` line; body changes: Q-4dL1-46 (the
> volume starts through `CameraWorld`, P2-45, against the planner),
> Q-4dL1-47 and Q-4dL1-32 (glitch-candidate rows with the case checks'
> domains), Q-4dL1-28 (+0x64 created as 0, a DEVIATIONS row without a
> panic, P1-25; the crate's field is a `u8`), Q-4dL1-29 (P2-01's rule),
> Q-4dL1-37 (bytes kept). Demands on 4b-3, 4b-2 and stage F are applied
> by their plans' editors; L3's renames (Q-4dL1-27, Q-4dL1-34) in L3's
> plans. Open: none.
> Round 2 (2026-11-18, the other editors' requests): 4b-2's path names on
> `PathId` (`first_person.md` C10, this plan's demand list, `outside.rs`),
> 4a's node prop reads for the ends and the selector, 4b-3's names for
> the forwarding `CameraWorld` methods (`first_person.md` N4, N5,
> `modes_placed.md` N3), the pod's 5c-6 mapping by entry point
> (`pod.md` N8, Q-4dL1-22). Open: none.

## 1. Summary

The ability modes of the dynamic camera: the orbits and chase cameras
the root switches to while the player flies (fly, glide), dives, swims
(swim, submarine, Talon Torpedo), climbs, hangs at a ledge, sucks, plays
the bee, or dies. Each is a row of the root's mode table (4b-3 T2) with
an enter, an update and an exit hook; the update positions the camera
with the root's components (distance, pitch, yaw, spring, target) and
ends by looking from a point. Two modes keep data (death: a height; dive:
a direction and a time); climb, fly and swim own a component word that
nothing touches.

This unit also holds the shared items of `camera::modes`: the world
bound `ModeWorld`, the empty hook every table row without a body names
(F1), the helpers (F2 to F4) and `ReservedWord` (T1).

Shape (R-leaf, R-hook): one module per mode; free functions `(world,
camera)` with 4b-3's hook signature `fn(&mut W, CameraRef)`; components
are fields of `DynamicCamera` (R-field, Q-4dL1-43); glide has no module
(its three functions equal fly's or the empty hook).

## 2. Contract (ids C)

| Id | Original (callers) | Reads / writes | Calls | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `ncbabee_entrypoint_0`, `_2` (+ `func_80800070`) (row 22) | – | profile, `set_spring`, band, slope, `set_target_mode`; `player_back_yaw`, 4c `pitch_of`, `Pitch::set_limits`, `current_range`, `follow_flat_with_collision`, `escape_behind`, `target_sphere`, F4 | none | – | none | – | – | – |
| C2 | `ncbaclimb_entrypoint_1`, `_3` (+ two focus forwards) (row 12) | – | 4c `climb_kind`, `avoid_walls`, `Distance::clamp`, `clamp_pitch`, `Yaw::clamp`, `Pitch::set_limits(-60, 60)`, `Yaw::set_limit`, `follow_with_collision`, `blocked_long`, `is_too_far`, `escape_behind`, `report_distance`, F4 | none | – | none | – | – | – |
| C3 | `func_80800008_ncbadie`, `_1`, `_4` (+ `func_80800048`) (row 10), `_3` (4c states `ba/sudie`, `bs/beemain`, `bs/bfly`, `bs/chokedie`, `bs/crashout`, `bs/kaz/die`, `bs/kaz/fly`, `bs/timeout`, `bs/wim`) | rw `DeathCamera` | `set_spring`, band, slope, target mode 4; `Distance::clamp` (220), `arcsin_degrees`, `Pitch::set_limits`, `follow_with_collision`, `blocked_long`, `escape_behind`, `report_distance`, F4 | bt_core's `arcsin_degrees` beyond its table (heights outside -100 to 340) | – | none | height: the states' literals and `ba/sudie`'s values (a float, no narrowing) | – | – |
| C4 | `ncbadive_entrypoint_1` to `_3` (+ `func_80800080`) (row 4), `_4` (`bs/bfly`, `bs/kaz/fly`: the flight block's vector) | rw `DiveCamera` | profile; `remap_cosine_eased_twice`, `delta`, `set_length_into`, the flat follow, `search_free_line(…, 0)`, F4; `_4`: `normalize_into` | none | – | none | – | `_4`: the vector passes through in `$a1` [D] | – |
| C5 | `ncbafly_entrypoint_1`, `_3` (row 3), `ncbaglide_entrypoint_0`, `_2` (row 23) (+ two target-sphere forwards); `ncbafly_entrypoint_4` (`ba/fly`, `bs/beefly`, F17), `_5` (`bs/bfly`, `bs/kaz/fly`, F17) | – | `Spring::set_limits`, `set_spring`, band, slope, target mode 1; the bee's calls with `remap_clamped` for a pitch below 0 and `follow_with_collision`; F17 calls F19, F20 | none | – | none | F19: three floats (literals; F17 passes them as word literals of the same bits); F20: 0 and 1 | – | F19, F20 have no body |
| C6 | `ncbaledge_entrypoint_0`, `_2` (+ two focus forwards) (row 21); `ncbastring_entrypoint_1` (no caller) | – | `set_spring`, target mode 1, band 1, slope 5; the orbit calls, `player_back_yaw`, `Yaw::set_limit(±45)`, `follow_with_collision`, `blocked_long`, `is_too_far`, `escape_behind`, `report_distance`, F4 | none | – | none | – | – | – |
| C7 | `ncbasub_entrypoint_2` (row 24) | – | 4c `thrust_speed`, `surface_height_of`, `height_of`, `pitch_of`, `player_own_yaw`; `avoid_walls`, `normalize_degrees_signed`, `signed_angle_difference`, the component setters, `follow_with_collision`, `blocked_long`, `is_too_far`, `escape_behind`, `Pitch::set_band_mode`, F4 | none | – | none | – | – | – |
| C8 | `ncbasuck_entrypoint_0`, `_2` (+ two focus forwards, `func_80800094`, `func_808000C4`) (row 25) | – | 4c `yaw_override_on`, `yaw_override`; `avoid_walls`, `Pitch::set_limits(-60, 60)`, `Yaw::set_limit(±45)`, `follow_with_collision`, `blocked_long`, `is_too_far`, `escape_behind`, `report_distance`, F4 | none | – | none | – | `func_80800094`, `func_808000C4`: the camera passes through, the results in `$v0`, `$f0` [D] | – |
| C9 | `ncbaswim_entrypoint_2` (row 2; `ncbasub_entrypoint_1`, row 24), `_3` (row 2) | – | `waypoint::route` (unit 2), `avoid_walls` (its pitch nudge added), 4c `swim_speed`, `pitch_of`, `player_own_yaw`, the tilt calls of C7, `follow_with_collision`, `blocked_long`, `is_too_far`, `far_limit`, `escape_behind`, `report_distance`, F4 | none | – | none | – | – | – |
| C10 | `ncbakaztorp_entrypoint_1`, `_2` (row 26) | – | as C7 without the surface and the band; `follow_flat_with_collision` | none | – | none | – | – | – |
| C11 | the ten empty hooks of F1 in this unit (rows 2, 3, 10, 12, 21 to 26) | – | – | none | – | none | – | – | – |

**Exceptions.** O6: none (no result is moved out of a pointer here).
D7: none. O7: none.
**Undefined locals (asm checked for the out-pointer calls):** the yaw and
pitch locals written by `yaw_towards_point`, `yaw_of_xz_vector` and
`pitch_and_yaw_of_vector` are written on every path (the callee stores
0 when it fails); no undefined local in the unit.
**O5:** no domain is narrowed in this unit.

## 3. State

| Original | Class | Becomes |
|---|---|---|
| component 4 (die, 4 bytes) | the dynamic camera's | `DeathCamera` (T2), field `die` |
| component 6 (dive, 0x10) | the dynamic camera's | `DiveCamera` (T3), field `dive` |
| components 3, 9, 21 (climb, fly, swim: 4 bytes each, untouched) | the dynamic camera's | `ReservedWord` (T1), fields `climb`, `fly`, `swim` |
| `ncbaclimb_`, `ncbadie_`, `ncbadive_`, `ncbafly_`, `ncbaswim_entrypoint_0` | size functions | dropped (D-20) |

## 4. Types and 5. Functions

```rust
//! `camera::modes` (units 1 to 3; the shared items here belong to unit 1,
//! `modes.md`): the dynamic camera's modes. Each mode is a module with the
//! hooks of its row of the mode table (`enter`, `update`, `exit`, the
//! signature `fn(&mut W, CameraRef)` of 4b-3's R-hook) and, where the size
//! table gives it one, its component of the dynamic camera (R-field demand).

pub mod fixed_pos_rot;

pub mod bee;
pub mod climb;
pub mod death;
pub mod dive;
pub mod fly;
pub mod ledge;
pub mod submarine;
pub mod suck;
pub mod swim;
pub mod talon_torpedo;

pub mod dolly;
pub mod fixed_position;
pub mod jiggy_jig;
pub mod pan;
pub mod pivot;
pub mod spiral;
pub mod string;
pub mod target;
pub mod waypoint;

pub mod first_person;
pub mod spline;

use crate::demands::LeafState;
use crate::g3::camera::{CameraRef, CameraState, CameraWorld};
use crate::g3::dynamic::DynamicCamera;
use crate::g3::standins::{ClockWorld, CollisionWorld, PlayerWorld, SpatialWorld, ViewWorld};
use crate::outside::ModePlayerWorld;
use bt_core::math::vec3::Vec3;

/// The world of the modes.
pub trait ModeWorld:
    CameraState + CameraWorld + LeafState + PlayerWorld + ViewWorld + ClockWorld + CollisionWorld + SpatialWorld
    + ModePlayerWorld
{
}
impl<W> ModeWorld for W where
    W: CameraState + CameraWorld + LeafState + PlayerWorld + ViewWorld + ClockWorld + CollisionWorld
        + SpatialWorld + ModePlayerWorld
{
}

/// T1. A component word nothing reads or writes (climb, fly, swim, pivot:
/// their size function's four bytes) [kept for the adapter's layout].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ReservedWord(pub u32);

/// F1. The empty hooks [merged, PORTING_GUIDE §6.7: eighteen functions
/// with no body; the rows of the mode table name this one].
#[doc(alias = "ncbabee_entrypoint_1")]
#[doc(alias = "ncbaclimb_entrypoint_2")]
#[doc(alias = "ncbadie_entrypoint_2")]
#[doc(alias = "ncbafly_entrypoint_2")]
#[doc(alias = "ncbaglide_entrypoint_1")]
#[doc(alias = "ncbaledge_entrypoint_1")]
#[doc(alias = "ncbasub_entrypoint_0")]
#[doc(alias = "ncbasuck_entrypoint_1")]
#[doc(alias = "ncbaswim_entrypoint_1")]
#[doc(alias = "ncbakaztorp_entrypoint_0")]
#[doc(alias = "ncbadolly_entrypoint_2")]
#[doc(alias = "ncbafixpos_entrypoint_2")]
#[doc(alias = "ncbajig_entrypoint_2")]
#[doc(alias = "ncbapan_entrypoint_2")]
#[doc(alias = "ncbapivot_entrypoint_2")]
#[doc(alias = "ncbaspiral_entrypoint_2")]
#[doc(alias = "ncbastring_entrypoint_2")]
#[doc(alias = "ncbatarget_entrypoint_2")]
pub fn empty_hook<W>(world: &mut W, camera: CameraRef) {}

/// F2 (helper). The dynamic camera of `camera` (the modes run only from
/// its update and its mode changes, so it exists: 4b-3 C4).
pub fn dynamic_mut<W: CameraState>(world: &mut W, camera: CameraRef) -> &mut DynamicCamera { todo!() }

/// F3 (helper). From the position to `focus`: the offset (position minus
/// focus), its length, and its pitch and yaw (`pitch_and_yaw_of_vector`).
pub fn orbit<W: ModeWorld>(world: &mut W, camera: CameraRef, focus: &Vec3) -> (Vec3, f32, Vec3) { todo!() }

/// F4 (helper). The common tail: the rotation from `point` to the position
/// (`DynamicCamera::rotation_from`), stored as the rotation.
pub fn look_from<W: ModeWorld>(world: &mut W, camera: CameraRef, point: &Vec3) { todo!() }
```

```rust
//! `camera::modes::bee` (`overlays/nc/ba/bee.c`), row 22: the bee chase
//! camera. No component. Unit 1 (`modes.md`).

use super::ModeWorld;
use crate::g3::camera::CameraRef;

/// F5. The profile, the spring, the pitch band 0 and slope 0, target mode 1.
#[doc(alias = "ncbabee_entrypoint_0")]
pub fn enter<W: ModeWorld>(world: &mut W, camera: CameraRef) { todo!() }

/// F6. Behind the player (its back yaw plus 180), the pitch limits at the
/// player's pitch, the distance range's first value; the flat follow with
/// the collision, then the escape behind when it moved; look from the
/// target sphere's centre. [`func_80800070` forwards to `target_sphere`:
/// merged.]
#[doc(alias = "ncbabee_entrypoint_2")]
#[doc(alias = "func_80800070_ncbabee")]
pub fn update<W: ModeWorld>(world: &mut W, camera: CameraRef) { todo!() }
```

```rust
//! `camera::modes::climb` (`overlays/nc/ba/climb.c`), row 12: the orbit
//! while climbing. Component 3 is a `ReservedWord` (its size function is
//! dropped, D-20). Unit 1 (`modes.md`).

use super::ModeWorld;
use crate::g3::camera::CameraRef;

/// F7. The spring, target mode 2, pitch band 0, slope 0.
#[doc(alias = "ncbaclimb_entrypoint_1")]
pub fn enter<W: ModeWorld>(world: &mut W, camera: CameraRef) { todo!() }

/// F8. Orbit: the wall avoidance unless the climb kind is 2; distance,
/// pitch, yaw clamped; pitch limits -60 to 60, clamped again; climb kind 2:
/// the yaw limited to 45 either side of the back yaw; the follow with the
/// collision; when moved and (blocked long or too far): the escape, and
/// when it escaped the report. [The two focus forwards: merged.]
#[doc(alias = "ncbaclimb_entrypoint_3")]
#[doc(alias = "func_80800008_ncbaclimb")]
#[doc(alias = "func_80800028_ncbaclimb")]
pub fn update<W: ModeWorld>(world: &mut W, camera: CameraRef) { todo!() }
```

```rust
//! `camera::modes::death` (`overlays/nc/ba/die.c`), row 10: the orbit of
//! the dying player, its pitch from a stored height. Unit 1 (`modes.md`).

use super::ModeWorld;
use crate::g3::camera::CameraRef;
use bt_core::math::vec3::Vec3;

/// T2. Component 4 (4 bytes): the height the pitch derives from.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct DeathCamera {
    pub height: f32,
}

/// F9. The focus raised by the height (the look point of F12).
#[doc(alias = "func_80800008_ncbadie")]
pub fn raised_focus<W: ModeWorld>(world: &mut W, camera: CameraRef) -> Vec3 { todo!() }

/// F10. Height 30, the spring, band 0, slope 5, target mode 4.
#[doc(alias = "ncbadie_entrypoint_1")]
pub fn enter<W: ModeWorld>(world: &mut W, camera: CameraRef) { todo!() }

/// F11. Stores the height (4c's states; interface F3
/// `set_death_camera_height`).
#[doc(alias = "ncbadie_entrypoint_3")]
pub fn set_height<W: ModeWorld>(world: &mut W, camera: CameraRef, height: f32) { todo!() }

/// F12. Orbit at most 220 away, the pitch fixed at the arcsine of
/// `(120 - height) / 220` (bt_core stops beyond its table: heights outside
/// -100 to 340); the follow with the collision; when moved, blocked long and
/// escaped: the report; look from the raised focus. [`func_80800048`
/// forwards to `focus`: merged.]
#[doc(alias = "ncbadie_entrypoint_4")]
#[doc(alias = "func_80800048_ncbadie")]
pub fn update<W: ModeWorld>(world: &mut W, camera: CameraRef) { todo!() }
```

```rust
//! `camera::modes::dive` (`overlays/nc/ba/dive.c`), row 4: the camera of
//! a dive, pulled back along a stored direction. Unit 1 (`modes.md`).

use super::ModeWorld;
use crate::g3::camera::CameraRef;
use bt_core::math::vec3::Vec3;

/// T3. Component 6 (0x10 bytes).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct DiveCamera {
    /// +0x00: the direction (normalised by F16).
    pub direction: Vec3,
    /// +0x0C: the time since the enter.
    pub time: f32,
}

/// F13. Clears the component; the long profile.
#[doc(alias = "ncbadive_entrypoint_1")]
pub fn enter<W: ModeWorld>(world: &mut W, camera: CameraRef) { todo!() }

/// F14. The default profile.
#[doc(alias = "ncbadive_entrypoint_2")]
pub fn exit<W: ModeWorld>(world: &mut W, camera: CameraRef) { todo!() }

/// F15. The distance eased from the current one to 300 over the time 0.2
/// to 0.5; the time advances by the frame's delta; the flat follow to the
/// focus minus the direction times that distance; when moved, the free-line
/// search (kind 0); look from the focus. [`func_80800080` forwards to
/// `focus`: merged.]
#[doc(alias = "ncbadive_entrypoint_3")]
#[doc(alias = "func_80800080_ncbadive")]
pub fn update<W: ModeWorld>(world: &mut W, camera: CameraRef) { todo!() }

/// F16. Stores `direction` normalised [D: K&R, the vector passes through
/// in the second register; Q-4dL1-42].
#[doc(alias = "ncbadive_entrypoint_4")]
pub fn set_direction<W: ModeWorld>(world: &mut W, camera: CameraRef, direction: &Vec3) { todo!() }
```

```rust
//! `camera::modes::fly` (`overlays/nc/ba/fly.c`) and its copy
//! `camera::modes::glide` (`overlays/nc/ba/glide.c`), rows 3 and 23: the
//! flight chase camera. Component 9 is a `ReservedWord`. Unit 1
//! (`modes.md`).

use super::ModeWorld;
use crate::g3::camera::CameraRef;

/// F17. The spring's limits, the spring, band 0, slope 0, target mode 1
/// [merged: glide's enter is the same computation; fly's also calls F19
/// and F20, which have no body].
#[doc(alias = "ncbafly_entrypoint_1")]
#[doc(alias = "ncbaglide_entrypoint_0")]
pub fn enter<W: ModeWorld>(world: &mut W, camera: CameraRef) { todo!() }

/// F18. As the bee (F6), but a pitch below 0 remapped from -30..-60 to
/// 0..84, and the follow with the collision (not the flat one) [merged:
/// glide's update is the same; the two target-sphere forwards].
#[doc(alias = "ncbafly_entrypoint_3")]
#[doc(alias = "ncbaglide_entrypoint_2")]
#[doc(alias = "func_808000A4_ncbafly")]
#[doc(alias = "func_8080007C_ncbaglide")]
pub fn update<W: ModeWorld>(world: &mut W, camera: CameraRef) { todo!() }

/// F19, F20. Empty in this build; 4c's flight states call them with three
/// numbers and with a flag (interface F3 `fly_camera_hook_4`, `_5`).
#[doc(alias = "ncbafly_entrypoint_4")]
pub fn hook_4<W: ModeWorld>(world: &mut W, camera: CameraRef, first: f32, second: f32, third: f32) {}
#[doc(alias = "ncbafly_entrypoint_5")]
pub fn hook_5<W: ModeWorld>(world: &mut W, camera: CameraRef, flag: i32) {}
```

```rust
//! `camera::modes::ledge` (`overlays/nc/ba/ledge.c`), row 21: the orbit at
//! a ledge. No component. Unit 1 (`modes.md`).

use super::ModeWorld;
use crate::g3::camera::CameraRef;

/// F21. The spring, target mode 1, band 1, slope 5 [merged: the string
/// mode's enter is the same computation].
#[doc(alias = "ncbaledge_entrypoint_0")]
#[doc(alias = "ncbastring_entrypoint_1")]
pub fn enter<W: ModeWorld>(world: &mut W, camera: CameraRef) { todo!() }

/// F22. Orbit with the yaw limited to 45 either side of the back yaw; the
/// follow with the collision; when moved and (blocked long or too far) and
/// escaped: the report. [The two focus forwards: merged.]
#[doc(alias = "ncbaledge_entrypoint_2")]
#[doc(alias = "func_80800000_ncbaledge")]
#[doc(alias = "func_80800020_ncbaledge")]
pub fn update<W: ModeWorld>(world: &mut W, camera: CameraRef) { todo!() }
```

```rust
//! `camera::modes::submarine` (`overlays/nc/ba/sub.c`), row 24: the
//! submarine's camera. Its enter is the swim mode's (F26). Unit 1
//! (`modes.md`).

use super::ModeWorld;
use crate::g3::camera::CameraRef;

/// F23. Orbit with the wall avoidance; pitch and yaw tilted by the thrust
/// (`thrust / 90 * 0.3`) against the camera's difference to the player's
/// pitch and yaw (each folded into -90..90); no pitch tilt within 200 below
/// the surface; the follow with the collision and, when moved and (blocked
/// long or too far), the escape; look from the focus; band 1 near the
/// surface, else 2.
#[doc(alias = "ncbasub_entrypoint_2")]
pub fn update<W: ModeWorld>(world: &mut W, camera: CameraRef) { todo!() }
```

```rust
//! `camera::modes::suck` (`overlays/nc/ba/suck.c`), row 25: the orbit while
//! the player sucks. No component. Unit 1 (`modes.md`).

use super::ModeWorld;
use crate::g3::camera::CameraRef;

/// F24. The spring, target mode 1, band 0, slope 0.
#[doc(alias = "ncbasuck_entrypoint_0")]
pub fn enter<W: ModeWorld>(world: &mut W, camera: CameraRef) { todo!() }

/// F25. With the player's yaw override off: the wall avoidance; orbit,
/// pitch limits -60 to 60; with it on: the yaw limited to 45 either side
/// of the override's angle; the follow with the collision; the escape and
/// the report as the ledge. [Merged into the calls: the two focus forwards
/// and the two 4c forwards `func_80800094`, `func_808000C4` (D: K&R, the
/// camera passes through, the result through `$v0` and `$f0`).]
#[doc(alias = "ncbasuck_entrypoint_2")]
#[doc(alias = "func_80800000_ncbasuck")]
#[doc(alias = "func_80800020_ncbasuck")]
#[doc(alias = "func_80800094_ncbasuck")]
#[doc(alias = "func_808000C4_ncbasuck")]
pub fn update<W: ModeWorld>(world: &mut W, camera: CameraRef) { todo!() }
```

```rust
//! `camera::modes::swim` (`overlays/nc/ba/swim.c`), row 2: the swimming
//! camera. Component 21 is a `ReservedWord`. Unit 1 (`modes.md`).

use super::ModeWorld;
use crate::g3::camera::CameraRef;

/// F26. Target mode 1, band 2, slope 0 [merged: the submarine's enter is
/// the same computation].
#[doc(alias = "ncbaswim_entrypoint_2")]
#[doc(alias = "ncbasub_entrypoint_1")]
pub fn enter<W: ModeWorld>(world: &mut W, camera: CameraRef) { todo!() }

/// F27. With waypoints: the focus routed through them (their added
/// distance); orbit; the avoidance's pitch nudge added to the pitch; tilted
/// by the swim speed (`speed / 900 * 0.2`) as the submarine; the follow with
/// the collision; when moved: blocked long, then escape and report; else too
/// far and the far limit below the total distance, then escape; look from
/// the focus.
#[doc(alias = "ncbaswim_entrypoint_3")]
pub fn update<W: ModeWorld>(world: &mut W, camera: CameraRef) { todo!() }
```

```rust
//! `camera::modes::talon_torpedo` (`overlays/nc/ba/kaztorp.c`), row 26:
//! the Talon Torpedo's camera. No component. Unit 1 (`modes.md`).

use super::ModeWorld;
use crate::g3::camera::CameraRef;

/// F28. The default profile, the spring, target mode 1, band 2, slope 0.
#[doc(alias = "ncbakaztorp_entrypoint_1")]
pub fn enter<W: ModeWorld>(world: &mut W, camera: CameraRef) { todo!() }

/// F29. As the submarine (F23) with the thrust tilt `thrust / 225 * 0.4`,
/// the pitch tilt always, the flat follow and the escape when it moved; no
/// band change.
#[doc(alias = "ncbakaztorp_entrypoint_2")]
pub fn update<W: ModeWorld>(world: &mut W, camera: CameraRef) { todo!() }
```

| Id | Original(s) | Rust item | Kind | Contract row | fixed/preferred |
|---|---|---|---|---|---|
| – | `ncbaclimb_`, `ncbadie_`, `ncbadive_`, `ncbafly_`, `ncbaswim_entrypoint_0` | the components' sizes | dropped (D-20) | – | fixed |
| F1 | `ncbabee_entrypoint_1`, `ncbaclimb_entrypoint_2`, `ncbadie_entrypoint_2`, `ncbafly_entrypoint_2`, `ncbaglide_entrypoint_1`, `ncbaledge_entrypoint_1`, `ncbasub_entrypoint_0`, `ncbasuck_entrypoint_1`, `ncbaswim_entrypoint_1`, `ncbakaztorp_entrypoint_0` (and eight of unit 2) | `modes::empty_hook` | merged (§6.7: functions without a body) | C11 | fixed |
| F2 to F4 | – | `dynamic_mut`, `orbit`, `look_from` | helpers (the C's repeated sequences) | – | preferred |
| F5, F6 | `ncbabee_entrypoint_0`, `_2` (+ `func_80800070`) | `bee::enter`, `update` | ported; the forward merged | C1 | fixed |
| F7, F8 | `ncbaclimb_entrypoint_1`, `_3` (+ `func_80800008`, `func_80800028`) | `climb::enter`, `update` | ported; forwards merged | C2 | fixed |
| F9 to F12 | `func_80800008_ncbadie`, `_1`, `_3`, `_4` (+ `func_80800048`) | `death::raised_focus`, `enter`, `set_height`, `update` | ported; forward merged | C3 | fixed |
| F13 to F16 | `ncbadive_entrypoint_1` to `_4` (+ `func_80800080`) | `dive::enter`, `exit`, `update`, `set_direction` | ported; forward merged | C4 | fixed |
| F17 | `ncbafly_entrypoint_1`, `ncbaglide_entrypoint_0` | `fly::enter` | ported; glide's merged (a duplicate, §6.7) | C5 | fixed |
| F18 | `ncbafly_entrypoint_3`, `ncbaglide_entrypoint_2` (+ `func_808000A4_ncbafly`, `func_8080007C_ncbaglide`) | `fly::update` | ported; glide's and the forwards merged | C5 | fixed |
| F19, F20 | `ncbafly_entrypoint_4`, `_5` | `fly::hook_4`, `hook_5` | ported (empty bodies with their arguments: the callers keep their calls) | C5 | fixed |
| F21, F22 | `ncbaledge_entrypoint_0` (+ `ncbastring_entrypoint_1`), `_2` (+ `func_80800000`, `func_80800020`) | `ledge::enter`, `update` | ported; the string's enter merged (duplicate), forwards merged | C6 | fixed |
| F23 | `ncbasub_entrypoint_2` | `submarine::update` | ported | C7 | fixed |
| F24, F25 | `ncbasuck_entrypoint_0`, `_2` (+ four forwards) | `suck::enter`, `update` | ported; forwards merged | C8 | fixed |
| F26, F27 | `ncbaswim_entrypoint_2` (+ `ncbasub_entrypoint_1`), `_3` | `swim::enter`, `update` | ported; the submarine's enter merged (duplicate) | C9 | fixed |
| F28, F29 | `ncbakaztorp_entrypoint_1`, `_2` | `talon_torpedo::enter`, `update` | ported | C10 | fixed |

56 functions: 25 ported (F5 to F29), 5 dropped (the sizes), 13 forwards
merged into the calls of their callers (bee 1, climb 2, die 1, dive 1,
fly 1, glide 1, ledge 2, suck 4: each calls one root or 4c function and
passes its result through; merge by the planner brief §5.3), 10 empty
hooks merged into F1, 3 duplicates merged (glide's enter and update into
F17, F18; the submarine's enter into F26). Glide therefore has no file.
No caller in the game: none in this unit (the string's enter, merged into
F21, has none). No function of the unit is without C.

## 6. The cut

One file per mode, the mapping's modules, under `camera/modes/`:
`bee.rs`, `climb.rs`, `death.rs`, `dive.rs`, `fly.rs` (with glide's
merged functions; `camera::modes::glide` is no module: its row names
fly's functions), `ledge.rs`, `submarine.rs`, `suck.rs`, `swim.rs`,
`talon_torpedo.rs`; and `modes.rs` with F1 to F4, T1 and `ModeWorld`.

## 7. Idioms

- **I1 (fixed). The component access** as unit 2's I1 (through F2, no
  borrow held across a world call).
- **I2 (fixed). The orbit.** F3 computes the offset from the focus, its
  length and its pitch and yaw once at the top, as the C; each mode then
  clamps and limits in the C's order (O7) and stores through the root's
  setters.
- **I3 (fixed). The tilts** (C7, C9, C10) fold each angle difference into
  -90..90 with `normalize_degrees_signed` before the tilt, as the C; the
  three modes keep their own factors (no shared function: the factors
  and conditions differ).
- **I4 (fixed). The escape's result** is read only where the C reads it;
  the conditions keep the C's evaluation order (C's `&&` short circuits
  are calls with effects: `blocked_long`, `is_too_far` are not hoisted).
- **I5 (preferred). Empty hooks.** One `empty_hook` (F1) for every row
  without a body; the empty F19 and F20 stay separate functions because
  4c's states call them by name with arguments.

## 8. Names

| Id | Original | Rust |
|---|---|---|
| N1 | `die` | `death` (the mapping's module) |
| N2 | `sub`, `kaztorp` | `submarine`, `talon_torpedo` |
| N3 | interface F3 `set_death_camera_height` | `death::set_height` |
| N4 | interface F3 `clear_dive_camera_point(camera)` | `dive::set_direction(camera, &Vec3)` (Q-4dL1-42) |
| N5 | interface F3 `fly_camera_hook_4(i32, i32, i32)`, `fly_camera_hook_5()` | `fly::hook_4(f32, f32, f32)`, `fly::hook_5(i32)` (Q-4dL1-44) |

## 9. For the specification and the adapter

- **Thresholds:** C2, C6, C8 the ±45 windows (equal); C3 the 220 cap,
  heights at -100 and 340 (bt_core's table ends); C4 the time at 0.2 and
  0.5; C5 the pitch at 0 and in -30..-60; C7 200 below the surface
  (equal); C9 the far limit against the total distance (equal).
- **Stubs, in order:** each update's root and 4c calls as in C1 to C10;
  the `&&` chains with their short circuits (I4).
- **Adapter:** T2, T3 at the components' offsets; F16 reads the vector
  from `$a1` [D]; F19, F20 take their arguments as the callers pass them
  (nothing is read).
- **Panics:** none of this unit's own (C3's stop is bt_core's
  `arcsin_degrees`, with its own DEVIATIONS row there).

## 10. Considered and rejected

- **A glide module that re-exports fly's functions:** the mapping lists
  `camera::modes::glide`, but its three functions are copies of fly's and
  the empty hook; a module with nothing of its own would only alias.
  Rejected; F17 and F18 carry glide's aliases.
- **Dropping F19 and F20** (no body): 4c's states call them; PORTING_GUIDE
  §6.6 keeps functions with callers. Kept, empty.
- **Each mode as a trait object** (`dyn CameraMode`): the table is 4b-3's
  `match` over plain functions (R-hook); a trait would add state the C
  does not have. Rejected.

## 11. Open questions

- **Q-4dL1-42 (against the interface plan F3).** `clear_dive_camera_point
  (camera)` is `ncbadive_entrypoint_4`, which takes a vector (the callers
  pass their flight block's vector in `$a1`) and stores it normalised:
  `set_dive_camera_direction(camera, &Vec3)`. Recommendation: as
  declared.
  **Answered (2026-11-18, P2-105):** L1's form is accepted:
  `dive::set_direction(camera, &Vec3)`; the interface's F3 row is
  corrected.
- **Q-4dL1-43 (demand on 4b-3, R-field).** The sixteen leaf components of
  `DynamicCamera` get the types of `src/demands.rs` `LeafComponents`
  (T1 to T16 of units 1 to 3) in place of the placeholder
  `LeafComponent`; the size functions are dropped (D-20); the field
  names stay 4b-3's. Recommendation: as written.
  **Answered (2026-11-18, P4-06):** as written; 4b-3's plan takes the
  sixteen component types (applied by the 4b-3 plan's editor).
- **Q-4dL1-44 (against the interface plan F3).** `fly_camera_hook_4`
  takes three floats (the callers' prototypes and literals), and
  `fly_camera_hook_5` takes a flag (the callers pass 1, fly's enter 0).
  Recommendation: typed as declared.
  **Answered (2026-11-18, P2-105):** L1's form is accepted:
  `fly::hook_4(f32, f32, f32)` and `fly::hook_5(i32)`; the interface's F3
  rows are corrected.
- **Q-4dL1-45 (demand on 4b-3).** `escape_behind` returns `bool` (the
  modes read it) and `avoid_walls` returns its pitch nudge (`f32`, the
  swim mode adds it). Recommendation: as written.
  **Answered (2026-11-18, P4-06):** as written; 4b-3's plan takes
  `escape_behind -> bool` and `avoid_walls -> f32` (applied by the 4b-3
  plan's editor).

## 12. Checks

- Declarations: `modes.rs` and the ten mode files compile in
  `workers/p4d/l1` (`cargo check`, no error).
- Tally: 56 of the mapping's 56 functions accounted for (§5).
- Callers: a search of the decompilation's sources for each entry point;
  the rows from 4b-3's `dynamic.md` (T2).
- Not checked: the oracle (no gate).

## G. The group (L1)

### G1. The cut

| Unit | Plan | Modules | TUs | Functions | Lines |
|---|---|---|---|---|---|
| 1 | `modes.md` | `camera::modes` (shared), `bee`, `climb`, `death`, `dive`, `fly` (+ glide), `ledge`, `submarine`, `suck`, `swim`, `talon_torpedo` | `nc/ba/bee`, `climb`, `die`, `dive`, `fly`, `glide`, `ledge`, `sub`, `suck`, `swim`, `kaztorp` | 56 | 924 |
| 2 | `modes_placed.md` | `dolly`, `fixed_position`, `jiggy_jig`, `pan`, `pivot`, `spiral`, `string`, `target`, `waypoint` | `nc/ba/dolly`, `fixpos`, `jig`, `pan`, `pivot`, `spiral`, `string`, `target`, `waypoint`; `ch/camwaypoint` | 59 | 963 |
| 3 | `first_person.md` | `first_person`, `spline` | `nc/ba/1p`, `spline` | 33 | 619 |
| 4 | `player_camera.md` | `player_camera`, `modes::fixed_pos_rot`, `start`, `deflect`, `wibble` | `pl/camera`, `nc/fixposrot`, `nc/start`, `nc/ba/deflect`, `ch/camerawibble` | 38 | 509 |
| 5 | `node_db.md` | `node_db` | `ca/dbfunc`, `dbio`, `dbmgrDll` | 63 | 1,070 |
| 6 | `pod.md` | `pod` | `ca/pod`, `nc/pod` | 64 | 951 |
| 7 | `pod_dialog.md` | `pod::dialog` | `nc/pod/dialog` | 40 | 1,188 |
| 8 | `pod_node_cam.md` | `pod::node_cam`, `pod::fixed` | `nc/pod/ucam`, `nc/pod/fixpos` | 39 | 942 |
| | | | 36 TU parts | 392 | 7,166 |

Lines are the mapping's per TU part. The units follow the callers: the
modes by who drives them (abilities, placed volumes and targets, the
first-person view and the spline triggers), the player's camera calls
with the small leaves they use, the node database, and the pod's three
parts.

### G2. Shared types

| Type | Plan | Used by |
|---|---|---|
| `ModeWorld`, `ReservedWord` (T1), `empty_hook`, F2 to F4 | `modes.md` | units 1 to 3 |
| `LeafComponents` (`src/demands.rs`) | `modes.md` Q-4dL1-43 | units 1 to 3; 4b-3's `DynamicCamera` |
| `LeafTables` and `LeafState` (`src/demands.rs`): `dialog_framing` (unit 7 T5), `node_defaults` (unit 5 T4), `probe_ids` (unit 4 T1); `Camera::fixed` | `modes.md` §G3 | units 4, 5, 7; 4b-3's `Cameras` and `Camera` |
| `FixedView` | `player_camera.md` | 4b-3 (`Camera::fixed`), unit 4 |
| `Pod` and its sub-camera enum | `pod.md` | units 6 to 8, 4b-3 (`Camera::pod`), wave 5 (5c-6) |
| `WaypointList` | `modes_placed.md` | swim (unit 1), pivot, string, the waypoint actor |
| `FirstPersonView`, `FirstPersonState` | `first_person.md` | the root, 4c, S5 |
| 4b-3's `CameraRef`, `DynamicCamera`, `NodeDatabase` and components | 4b-3 | all units |

### G3. Demands on the roots

On 4b-3 (the camera root):
- R-field: `Cameras::leaf_tables: LeafTables` (Q-4dL1-33, the ROM tables
  of units 4, 5, 7); `Camera::pod: Option<Box<Pod>>` (Q-4dL1-20);
  `Camera::fixed: Option<Box<FixedView>>` (Q-4dL1-39); the leaf
  components' types (Q-4dL1-43); the node database's counts and slot
  count (Q-4dL1-35).
- R-leaf, the root's calls into the leaves by their plan names: the pod
  (Q-4dL1-20), the node database's typed getters and `create_database`
  (Q-4dL1-36), the fixed view (Q-4dL1-39), the player camera's
  signatures (Q-4dL1-38), the target mode's point and blend
  (Q-4dL1-40), the volume starts, string distance and waypoint clear
  (Q-4dL1-46: through `CameraWorld` methods, P2-45), the first person
  and spline (Q-4dL1-48).
- Root signatures: `escape_behind -> bool`, `avoid_walls -> f32`
  (Q-4dL1-45); the mode table's rows name `modes::empty_hook` for the
  eighteen empty hooks and the merged functions for the duplicates
  (glide's row: `fly::enter`, `fly::update`, `empty_hook`; the
  submarine's enter: `swim::enter`) (Q-4dL1-51).
- Answers: Q-4b3-8 (Q-4dL1-35), Q-4b3-12 (Q-4dL1-49).

On 4b-1, 4b-2 (Q-4dL1-50): the camera path of a trigger selector and the
path's node id (4b-1 `func_800D5424`, `func_800D542C`); a path by id with
its position, nearest parameter, arc length, advance and visible
parameter (4b-2's `path_position`, `path_parameter`, `path_arc_length`,
`advance_path_parameter`, `visible_path_parameter`, each on a `PathId`;
part A's request); `first_prop_with_id(id, Option<&cube>)` (4b, the cube
search) used by units 3, 4 and 2.

On 4a: a node prop's position and yaw (exist), the prop's ends byte
(`_gspropctrl_entrypoint_13`: 4a group 2's `NodeParameter::low()`) and its
selector halfword (4a's `NodeProp::id`, +0x08), both read through
`CubeProps::node`, for the spline (Q-4dL1-50; P4-05).

On 4c (`outside.rs` `ModePlayerWorld`, `PlayerStateWorld`): the player
getters under 4c's names (exist), and NEW: `thrust_speed`
(`_bamovethrust_entrypoint_6`), `swim_speed` (`_baswim_entrypoint_14`)
(4c-4); `first_person_by_interrupt` (unit 4's check).

On stage F: `ReplyRef::DialogCamera(CameraRef)` (Q-4dL1-26).

### G4. Demands on other 4d groups

- L3: drop the "no caller" remark of `leave_for_mode` (Q-4dL1-27).
- L7: the cube search with an id list (Q-4dL1-41, joins Q-4dL8-17).
- L8: `find_path_at_point` (`_glsplinefind_entrypoint_3`) as used by the
  spline (unit 3); the node camera's use of `SplineFollower`,
  `TimedSpline` and `crosses_this_frame(time, frame_time)` (unit 8,
  Q-4dL1-29, Q-4dL1-31).
- S5: the calls of `first_person.md` §1 ("What S5 may call").
- 5c-6 (wave 5, answer to its demand D3): the pod's method names
  (Q-4dL1-22).

### G5. Questions against the interface plan

Q-4dL1-31 (the holder of the spline followers), Q-4dL1-34 (the pod's
dialog entries), Q-4dL1-38 (the player camera's methods), Q-4dL1-42
(the dive's direction), Q-4dL1-44 (the fly hooks' types), Q-4dL1-48 (the
first person's names and types).

### G6. Group questions

- **Q-4dL1-51 (demand on 4b-3, R-hook).** The mode table names
  `modes::empty_hook` for every hook without a body (eighteen), and the
  merged functions for glide's row and the submarine's enter, so that
  4b-3's `run_camera_mode` `match` has one arm target per Rust function.
  Options: (a) as written; (b) one empty function per mode. Recommendation
  (a).
  **Answered (2026-11-18, P2-46):** (a): the mode table names
  `modes::empty_hook` for the eighteen empty hooks and the merged
  functions for the rows that share them.
- Question ids Q-4dL1-1 to 19 and 23 to 25 are not assigned.
  **Settled (2026-11-18, P3-01):** Q-4dL1-1 is no question; this line only
  notes the unassigned ids.
