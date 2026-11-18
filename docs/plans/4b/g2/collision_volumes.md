# Plan: bt_game::subsystems::collision, hit volumes, push-outs and area hits (from the hitbox tests of core2/1E8A670.c, the push-outs of 1E78BF0.c, the area queries of 1EE27C0.c; decomp FORK HEAD)

Group-wide questions: `collision.md` §11.

## 1. Summary

Three groups of queries an actor asks: a sphere against a model's hit
volumes (boxes, cylinders, spheres; in model space, or per bone when the
actor has a skeleton), the place of a hit sphere by its id; the player
pushed out of an actor's box, turned box, cylinder or sphere; and the
area queries over the cubes around a point (every marker within a radius
gets a contact, the nearest marker in a cone, the target point of an
actor nearest a point, the player's line of sight to an actor). Shape:
free functions; the volume tests are pure functions over the parsed
volumes, the matrix stack and the bone matrices, so that the world is not
borrowed while they run.

## 2. Contract (ids C)

| Id | Original | Reads / writes | Calls | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `func_800B0D80` | rw matrix stack | bt_core matrix stack, `BoneMatrixList::matrix` | inside the matrix stack's rotation (bt_core's panic), before the results | – | none | the pivot is always null (one caller, a literal) | `D_80127EA0` derived (O10) | – |
| C2 | `func_800B0ECC`, `func_800B1110`, `func_800B1328` | rw matrix stack; B1328 w `last_hit_sphere` | as C1 | as C1 | the hit id, 0 for none | **the mask bit of id 0 is bit 31** (shift modulo 32) | as C1 | – | – |
| C3 | `func_800B1508`, `func_800B196C`, `func_800B1D3C` | rw matrix stack (**a hit leaves the bone's matrix pushed**, G5); B1D3C w `last_hit_sphere` | as C1 | as C1 | as C2 | as C2 | as C1 | `D_80127EA0` is the model matrix parameter | – |
| C4 | `func_800B1F8C` | rw matrix stack | C2 or C3 in order spheres, boxes, cylinders | as C1 | as C2 | none | five callers, all pass a null pivot | the hit section and the bones from `PosedModel` | – |
| C5 | `func_8009F440`, `func_8009F678` | rw matrix stack (F440); player position | 4c `extent_box`, `next_position`, `move_to`; frame time | as C1 (F440) | – | none | any | – | – |
| C6 | `func_8009F860`, `func_8009FA20` | player position | 4c `extent` / `sphere_extent`, `next_position`, `move_to`; frame time; rng (distance 0) | none | – | none | any | – | – |
| C7 | `func_801098D0` | w marker `struck_part` on a custom hit | the hit test, `marker_bounds` | none | – | none | – | – | – |
| C8 | `func_801099D0`, `func_80109BEC`, `func_80109C20`, `func_80109C4C` | r props, markers, actors, querier; C4C rw the attacker's marker kind | g1 `cubes_around_and_outside`, the filter hook, C7, `accepts_hit`, combat `match_hit`, 4a `dispatch_contact` | none | – | none | attacker `None` only through C20 (no caller) | – | – |
| C9 | `func_80109CC4` | as C8; w actor `area_hit` | as C8 | none | – | none | – | – | – |
| C10 | `func_8010A01C` [D] | r as C8 | g1 cubes (K&R: the position is the origin), cone set-up, 4a `send_message` (0xA2), replies, `model_centre` | none | kind −1: any | none | – | – | – |
| C11 | `func_8010A2FC` | – | `send_message`, replies, `marker_bounds` | none | – | none | – | – | – |
| C12 | `func_8010A6B0` | – | 4c `state_lacks_trait_200000`, `first_hit_sphere`, `model_centre`, `segment_hit` | none | – | none | – | – | – |

**Exceptions.** O6: none; results are returned (C1's position and radius
as a pair, C11's point as an `Option`). O7: the matrix stack's calls keep
their order (F2 to F7 push, transform and pop as the original; the hit's
missing pop is reproduced). O8: C8's `func_80109C4C` replaces the
attacker marker's kind for the duration of the query (the handlers read
it): store, query, restore, as the original.

**G rows.** G5: the bone-space box and cylinder tests return on a hit
without popping the bone's matrix (the miss pops); the stack grows by one
per such hit. Reproduced; the stack's capacity panic (bt_core) is the
console's overflow.

## 3. State (ids T)

| Id | Original | Rust | Rule |
|---|---|---|---|
| T1 | `D_80127EE0` | `Collision::last_hit_sphere: i16` (added to S6) | written by C2/C3, no reader: kept as state (it is history, not derivable) |
| T2 | `D_80127EA0` | none: the model matrix is a parameter of F5 to F7 | O10: rewritten before every read within one call; the adapter derives the word |

## 4. Types (ids T)

```rust
//! `bt_game::subsystems::collision`, hit volumes, push-outs, area hits (plan `collision_volumes.md`).
use bt_core::math::matrix::Mat4;
use bt_core::math::matrix_stack::MatrixStack;
use bt_core::math::vec3::{ShortVec3, Vec3};
use bt_render::model::bone_matrices::BoneMatrixList;

use crate::collision::CollisionEnv;
use crate::standins2::*;

/// T3 [fixed; home `bt_assets::model` (Q-4b2-13, P3-24: §E Q-4b1-10's
/// line); declared here only as the scratch crate's stand-in until the
/// lower-crate fragment lands]. A model's hit volumes (the model's hit
/// section, ROM asset content parsed at load: R-4.8).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ModelHitVolumes {
    pub boxes: Vec<ModelHitBox>,
    pub cylinders: Vec<ModelHitCylinder>,
    pub spheres: Vec<ModelHitSphere>,
}

/// T4 (0x18 bytes).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ModelHitBox {
    pub min: ShortVec3,
    pub max: ShortVec3,
    /// +0x0C: the point the box's scale is taken about.
    pub origin: ShortVec3,
    /// +0x12: half the scale per axis.
    pub half_scale: [u8; 3],
    /// +0x15: the id a hit answers; the mask's bit is id − 1.
    pub id: u8,
    /// +0x16: the bone, −1 for the base matrix.
    pub bone: i8,
    /// +0x17 (O10: padding of the element).
    pub padding: u8,
}

/// T5 (0x10 bytes).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ModelHitCylinder {
    pub radius: i16,
    pub height: i16,
    pub centre: ShortVec3,
    pub half_scale: [u8; 3],
    pub id: u8,
    pub bone: i8,
    pub padding: u8,
}

/// T6 (0x0C bytes).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ModelHitSphere {
    pub radius: i16,
    pub centre: ShortVec3,
    pub id: u8,
    pub bone: i8,
    pub padding: [u8; 2],
}

/// T7 [preferred]. Where the volumes stand (the five arguments the tests share).
#[derive(Clone, Copy, Debug)]
pub struct VolumePose<'a> {
    pub position: &'a Vec3,
    pub rotation: &'a Vec3,
    pub scale: f32,
}

/// T8 [preferred]. The filter of an area hit: the actor and the caller's word; non-zero passes.
pub type AreaFilter<W> = fn(&mut W, ActorIndex, i32) -> i32;
```

`PosedModel` (interface) and `BoneMatrixList` (bt_render) exist; no
other type duplicates (grepped `HitBox`, `HitSphere`: 4a's `HitSphere` is
a different thing, hence the `Model` prefix).

## 5. Functions (ids F)

| Id | Original(s) | Rust item | Kind | Contract | fixed/preferred |
|---|---|---|---|---|---|
| F1 | `func_800B0D80` | `hit_sphere_place` | ported, O6 | C1 | fixed |
| F2 | `func_800B0ECC` | `sphere_hits_boxes` | ported | C2 | fixed |
| F3 | `func_800B1110` | `sphere_hits_cylinders` | ported | C2 | fixed |
| F4 | `func_800B1328` | `sphere_hits_spheres` | ported | C2 | fixed |
| F5 | `func_800B1508` | `sphere_hits_bone_boxes` | ported; helper F9 | C3 | fixed |
| F6 | `func_800B196C` | `sphere_hits_bone_cylinders` | ported | C3 | fixed |
| F7 | `func_800B1D3C` | `sphere_hits_bone_spheres` | ported | C3 | fixed |
| F8 | `func_800B1F8C` | `sphere_hits_model` (`CollisionWorld`) | ported | C4 | fixed |
| F9 | – | `outside_face` | helper: F5's six plane tests (one per pair of corners) | C3 | preferred |
| F10 | – | `masked` | helper: the id's bit in the mask (shift modulo 32) | C2 | preferred |
| F11 | `func_8009F440` | `push_player_out_of_turned_box` | ported | C5 | fixed |
| F12 | `func_8009F678` | `push_player_out_of_box` | ported | C5 | fixed |
| F13 | – | `box_push` | helper: the overlap per axis and the push of F11, F12 (no store) | C5 | preferred |
| F14 | `func_8009F860` | `push_player_out_of_cylinder` | ported | C6 | fixed |
| F15 | `func_8009FA20` | `push_player_out_of_sphere` | ported | C6 | fixed |
| F16 | `func_801098D0` | `marker_within` | ported | C7 | fixed |
| F17 | `func_801099D0`, `func_80109BEC` | `hit_markers_in_radius` | merged (BEC passes its arguments on) | C8 | fixed |
| F18 | `func_80109C20` | `hit_markers_in_radius_unaimed` | ported (no caller in the game) | C8 | fixed |
| F19 | `func_80109C4C` | `hit_markers_in_radius_as` | ported | C8 | fixed |
| F20 | `func_80109CC4` | `area_hit_other_kinds` | ported | C9 | fixed |
| F21 | – | `area_candidate` | helper: F17's and F20's tests of a prop | C8, C9 | preferred |
| F22 | `func_8010A01C` | `nearest_marker_in_cone` | ported | C10 | fixed |
| F23 | `func_8010A2FC` | `nearest_target_point` | ported, O6 | C11 | fixed |
| F24 | `func_8010A6B0` | `player_sees_actor` | ported | C12 | fixed |

Counts: 21 originals; planned 20 (as Rust items), merged 1 (`func_80109BEC`), split 0,
deferred 0, dropped 0.

```rust
/// What this unit needs beyond the core's queries.
pub trait VolumesEnv: CollisionEnv + PlayerBodyCalls + AreaCalls + EngineWorldAdditions {}

/// F1. The world place and radius of the sphere with `id` (model, then the
/// bone's matrix); `None` without such a sphere.
pub fn hit_sphere_place(stack: &mut MatrixStack, volumes: &ModelHitVolumes, id: u8, pose: &VolumePose<'_>, bones: &BoneMatrixList) -> Option<(Vec3, f32)> { todo!() }
/// F2. The sphere against the boxes in model space; the first id hit, 0 for none.
pub fn sphere_hits_boxes(stack: &mut MatrixStack, volumes: &ModelHitVolumes, pose: &VolumePose<'_>, centre: &Vec3, radius: f32, mask: u32) -> i32 { todo!() }
/// F3. As F2 for the cylinders.
pub fn sphere_hits_cylinders(stack: &mut MatrixStack, volumes: &ModelHitVolumes, pose: &VolumePose<'_>, centre: &Vec3, radius: f32, mask: u32) -> i32 { todo!() }
/// F4. As F2 for the spheres; the index of the sphere hit into `last_hit_sphere`.
pub fn sphere_hits_spheres(stack: &mut MatrixStack, last_hit_sphere: &mut i16, volumes: &ModelHitVolumes, pose: &VolumePose<'_>, centre: &Vec3, radius: f32, mask: u32) -> i32 { todo!() }
/// F5. The boxes in their bones' space (the model matrix times the bone's).
pub fn sphere_hits_bone_boxes(stack: &mut MatrixStack, volumes: &ModelHitVolumes, model_matrix: &Mat4, bones: &BoneMatrixList, centre: &Vec3, radius: f32, mask: u32) -> i32 { todo!() }
/// F6. The cylinders in their bones' space.
pub fn sphere_hits_bone_cylinders(stack: &mut MatrixStack, volumes: &ModelHitVolumes, model_matrix: &Mat4, bones: &BoneMatrixList, centre: &Vec3, radius: f32, mask: u32) -> i32 { todo!() }
/// F7. The spheres in their bones' space (the bone's matrix alone).
pub fn sphere_hits_bone_spheres(stack: &mut MatrixStack, last_hit_sphere: &mut i16, volumes: &ModelHitVolumes, pose: &VolumePose<'_>, bones: &BoneMatrixList, centre: &Vec3, radius: f32, mask: u32) -> i32 { todo!() }
/// F8. Spheres, boxes, cylinders (per bone when the model has a skeleton);
/// the up vector into `normal` on a hit.
pub fn sphere_hits_model<W: VolumesEnv>(world: &mut W, model: &PosedModel2<'_>, centre: &Vec3, radius: f32, normal: &mut Vec3, mask: u32) -> i32 { todo!() }
/// F9. Whether the sphere lies beyond the face through `corner` with the
/// normal from `corner` to `other` (both faces of the pair).
fn outside_face(centre: &Vec3, radius: f32, corner: &Vec3, other: &Vec3) -> bool { todo!() }
/// F10.
fn masked(mask: u32, id: u8) -> bool { todo!() }
/// F11. The player out of a box turned by `rotation` about `position`, by
/// at most the frame's share of `speed` along the shallower axis.
pub fn push_player_out_of_turned_box<W: VolumesEnv>(world: &mut W, player: PlayerSlot, position: &Vec3, rotation: &Vec3, min: &Vec3, max: &Vec3, speed: f32) -> bool { todo!() }
/// F12. As F11 for a box in world axes.
pub fn push_player_out_of_box<W: VolumesEnv>(world: &mut W, player: PlayerSlot, min: &Vec3, max: &Vec3, speed: f32) -> bool { todo!() }
/// F13. The push of a player's box out of a box: `None` when they do not overlap.
fn box_push(player_min: &Vec3, player_max: &Vec3, min: &Vec3, max: &Vec3, step: f32) -> Option<Vec3> { todo!() }
/// F14. The player's cylinder out of the cylinder (a random direction at distance 0).
pub fn push_player_out_of_cylinder<W: VolumesEnv>(world: &mut W, player: PlayerSlot, centre: &Vec3, top: f32, bottom: f32, radius: f32, speed: f32) -> bool { todo!() }
/// F15. The player's sphere out of the sphere.
pub fn push_player_out_of_sphere<W: VolumesEnv>(world: &mut W, player: PlayerSlot, centre: &Vec3, lift: f32, radius: f32, speed: f32) -> bool { todo!() }
/// F16. Whether the marker lies within `radius` of the point: its custom
/// hit test (the answer as `struck_part`) or its bounds.
pub fn marker_within<W: VolumesEnv>(world: &mut W, point: &Vec3, radius: f32, marker: MarkerId) -> bool { todo!() }
/// F17. Every marker within the radius that the filter and its handlers
/// accept gets the contact `kind` unless the hit table matches the pair;
/// whether any was found.
pub fn hit_markers_in_radius<W: VolumesEnv>(world: &mut W, point: &Vec3, radius: f32, kind: ContactSlot, filter: Option<AreaFilter<W>>, filter_word: i32, attacker: Option<MarkerId>) -> bool { todo!() }
/// F18. F17 without a filter word and without an attacker. No caller in the game.
pub fn hit_markers_in_radius_unaimed<W: VolumesEnv>(world: &mut W, point: &Vec3, radius: f32, kind: ContactSlot, filter: Option<AreaFilter<W>>) { todo!() }
/// F19. F17 with the attacker's marker kind replaced for the query (O8).
pub fn hit_markers_in_radius_as<W: VolumesEnv>(world: &mut W, point: &Vec3, radius: f32, kind: ContactSlot, filter: Option<AreaFilter<W>>, filter_word: i32, attacker: MarkerId, as_kind: u16) { todo!() }
/// F20. F17 without a filter for markers of another kind than the
/// attacker's; each actor hit gets `area_hit`; contact `STRIKE`.
pub fn area_hit_other_kinds<W: VolumesEnv>(world: &mut W, point: &Vec3, radius: f32, attacker: MarkerId) -> bool { todo!() }
/// F21. The prop's marker and actor if F17/F20 may test it.
fn area_candidate<W: VolumesEnv>(world: &mut W, prop: CubePropRef, attacker: Option<MarkerId>, source: u32) -> Option<(MarkerId, ActorIndex)> { todo!() }
/// F22. The marker of `kind` (−1: any) with a target point nearest the
/// origin inside the cone.
pub fn nearest_marker_in_cone<W: VolumesEnv>(world: &mut W, origin: &Vec3, direction: &Vec3, length: f32, radius: f32, kind: i32) -> Option<MarkerId> { todo!() }
/// F23. The actor's target point nearest `reference`, or its bounds'
/// centre without target points; `None` when no point is nearer than the limit.
pub fn nearest_target_point<W: VolumesEnv>(world: &mut W, actor: ActorIndex, reference: &Vec3) -> Option<Vec3> { todo!() }
/// F24. Whether the player sees the actor's centre (the segment from the
/// player's first hit sphere, skipping `SIGHT_SKIP`).
pub fn player_sees_actor<W: VolumesEnv>(world: &mut W, actor: ActorIndex, player: PlayerSlot) -> bool { todo!() }

/// N7 [preferred]. The surfaces a line of sight passes through (the
/// literal of `func_8010A6B0`; its bits: water, and three that group 1 names).
impl SurfaceFlags {
    pub const SIGHT_SKIP: Self = Self(0x4A_0021);
}

/// The interface's `PosedModel` as this unit reads it (stand-in until the
/// interface's form is in the crate: the model and the marker whose bones count).
pub struct PosedModel2<'a> {
    pub model: AssetRef,
    pub position: &'a Vec3,
    pub rotation: &'a Vec3,
    pub scale: f32,
    pub actor: Option<MarkerId>,
}
```

## 6. The cut

File `subsystems/collision/hit_volumes.rs` (T3 to T7, F1 to F10),
`subsystems/collision/push_out.rs` (F11 to F15), `subsystems/collision/area.rs`
(F16 to F24). `func_800B1508` (75 lines) is six plane tests: F9.
F17 and F20 share F21 (no store). F11 and F12 share F13 (no store; the
order of the reads of the player's box and position is the caller's).

## 7. Idioms

- The id's mask bit is `id − 1` with the shift taken modulo 32: id 0 is
  bit 31 (F10).
- A hit volume with id 0 answers 0, which reads as "no hit": kept, the
  tests return the raw id (Considered: `Option<u8>`).
- The model-space tests reset the stack to the identity per volume and
  never pop; the bone tests push per volume and pop only on a miss (G5).
- `func_800B1D3C` sets the bone's matrix as the current one and compares
  against the query point taken into model space: two spaces, kept.
- F19's kind is the marker's packed kind (ten bits): the handlers of the
  markers hit read the replaced kind.

## 8. Names (ids N)

| Id | Name | Original |
|---|---|---|
| N1 | hit volumes, box, cylinder, sphere, id, bone | the model's hit section |
| N2 | half scale | the three bytes before the id |
| N3 | last hit sphere | `D_80127EE0` |
| N4 | area hit | `func_801099D0` and its three entries |
| N5 | `area_hit` | actor +0x6F bit 1 (`ActorIds` bit 1; demand on 4a, Q-4b2-7) |
| N6 | `targetable` | actor +0x94 bit 17 (`ComponentFlags`; demand on 4a, Q-4b2-7) |
| N7 | target points | message 0xA2's reply (4a names the message) |

## 9. For the specification and the adapter

- Thresholds: F2 (`p + r <= min`, `max <= p − r`: touching is a miss),
  F3 (`z − r >= h/2`, `z + r <= −h/2`, `x² + y² >= (r + R)²`), F4
  (`distance >= r + R`), F5/F9 (`r <= d`), F6 (`r < projection`, `R <
  distance − r`), F7 (`d² <= r² + R² + 2Rr`: equality hits), F11/F12
  (`max.y <= min.y`, `0 <= gap`: touching is a miss), F14/F15 (`reach² <
  d²`: equality pushes; distance exactly 0 draws the direction), F16 (`<`),
  F22 and F23 (`<` against the best; the cone test).
- Random context: F14 and F15 at distance 0 draw two or three numbers;
  the specification fixes the generator's state (a file of its own).
- G5's growth of the matrix stack: a unit test (depth after a bone hit).
- The adapter derives `D_80127EA0` (T2) from the pose.

## 10. Considered and rejected

- `Option<u8>` for the hit id: id 0 is a volume that reads as none.
- A struct for the four area-hit entries: the interface of the kinds
  calls each entry with its own arguments.
- Keeping `D_80127EA0` as a state field: rewritten before each read (O10).

## 11. Open questions

- **Q-4b2-13 (home).** `ModelHitVolumes` is asset content (the model's
  hit section): `bt_assets::model` (parsed at load) or this module.
  Recommended `bt_assets::model`. Assumed this module until decided.
  **Settled (2026-11-18, P3-24):** covered by §E's answer to Q-4b1-10:
  the typed view lives in `bt_assets::model` (T3 to T6 move there; the
  porter writes them as a lower-crate fragment, `APPLY_A.md` §5.2).
- **Q-4b2-14 (against 4c).** 4c's interface lists `func_8009F860` with
  `func_800F4EC8` as `push_out_of_cylinder` (and `func_8009FA20` with
  `func_800F4F34`); the mapping puts the four push-outs here. Recommended:
  this module ports them; 4c's `PlayerWorld` methods (the public player
  API, `core2/1ECE0B0.c`) call them. The radius of `func_800A3200` needs a
  4c name (`sphere_extent` assumed).
  **Answered (2026-11-18, P2-39):** this module ports the four push-outs
  (F11, F12, F14, F15); 4c's `PlayerWorld` methods call them; 4c names
  the radius `sphere_extent` (P).
- **Q-4b2-15 (against the interface, F25).** `sphere_hits_model`'s
  `PosedModel` has no pivot; the five callers pass none: the port drops
  the argument. Recommended: keep the interface's form.
  **Answered (2026-11-18, P2-27):** the interface's form holds; the pivot
  argument is dropped (the five callers pass none).

## 12. Checks

- [x] The C of all 21 functions read in full; each appears once in §5.
- [x] Contract complete; stop points only inside bt_core's matrix calls;
      wraps: the shift (C2).
- [x] Thresholds with specials; the random context named.
- [x] Pointers into tables: none (the volumes are parsed).
- [x] Closed sets: kind −1 (O2, the open set of marker kinds), the
      contact slot (4a's `ContactSlot`).
- [x] `&mut` outputs: none but the matrix stack and `last_hit_sphere`
      (state passed in).
- [x] No duplicate type (grepped, see §4).
- [x] One representation per concept.
- [x] `func_800B1508` has F9; signatures at most seven parameters but the
      bone tests (eight: the stack, the state word and six of the original).
- [x] Repeated blocks: F9, F10, F13, F21.
- [x] No placeholder name; two names asked of 4a (N5, N6).
- [x] No initialised data.
- [x] No body, formula or quoted C.
- [x] Ids, fixed/preferred, rejected forms.
- [x] Questions have options and a recommendation.
- [x] Declarations compile (scratch crate).
