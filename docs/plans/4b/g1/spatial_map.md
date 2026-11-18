# Plan: `bt_game_core::world::spatial`, the map's geometry (from `core2/1E97EF0.c`, `core2/1E72180.c`; decomp `dd255b2`)

Read `manager.md` §0 first. The queries against one collision list are
`spatial_collision_list.md`'s; the state is declared in
`spatial_grid.md`.

## 1. Summary

The unit asks the map as a whole: its sections (4d's leaf), its opaque
layer and its translucent layer, in the order and with the precedence
the original gives them, for the segment, the sweep and the sphere
query. On top of these it probes the height of the ground below a point,
gathers floor triangles and tests a path for the player's collision, and
registers the map as a collision provider. Its second part is the
player's world-bounds check: a block of the player (4b's R-component)
that holds the map's box and sends the player back when it is left.

The shape: free functions over the world. The layers' data is
`world::scene`'s state and is read through three state methods of
`SceneWorld`; the "model of the last hit" is written through a fourth
(Q-4b1-2). The world-bounds check takes the player's block beside the
world and the slot.

## 2. Contract (ids C…)

"Layer query" stands for the layer's lists fetched from `ModelWorld`
(data), the last hit copied out of the state, the query of
`spatial_collision_list.md`, and the last hit stored back (H1).

| Id | Original (callers) | Reads / writes | Calls, in order | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `func_800BE600` (2: C2, C5) | the random numbers | C8; then up to 25 times: four draws (`next_float_in`), C8 | C8's | – | none | a hit at the first cast, at a later one, never (0.0; 100 draws) | the seed is state | – |
| C2 | `func_800BEA64` (none), `func_800BED50` (1: physics) | – | C1 with the water mask / the mask of all materials | C1's | [D] the callee's float is the result | none | – | – | – |
| C3 | `func_800BEB4C` (the map provider's owner query), `func_800BEB58` (4: the sections' leaf) | r/w the scene's last hit model (`SceneWorld`, state) | – | none | – | none | – | the model's handle for the stored address | – |
| C4 | `func_800BED70` (1: the player's collision) | the scene's layer 0 and sections byte (state) | with collision on: `gather_floor_triangles` on the opaque layer (origin zero); if that found none and with sections: `gather_section_floor_triangles` | the gather's | – | none | collision off; found some (the sections are not asked); sections off | – | – |
| C5 | `func_800BEE40` (1: the player's collision) | as C4 | with collision on: `path_is_clear` on the opaque layer; `true` if clear; else with sections `sections_path_is_clear` with the same three vectors [D] | the test's | [D] the sections' answer is passed on | none | as C4 | – | – |
| C6 | – (H1, H2) | | | | | | | | |
| C7 | – | | | | | | | | |
| C8 | `func_800BEF00` (about 40: framework, kit, physics, collision, camera, particles, wave 5) | the scene's two layers and sections byte (state); w the scene's last hit model; w `to`, `normal`, the last hit | `set_last_hit_model(None)`; then §7's order of `sections_segment_hit` and the two layer queries | the layer query's | – | none | every combination of: sections on, opaque collision on, translucent collision on, the mask holding all five material bits; each query hitting or missing | each stub's hit as a triangle of an object of the case; the stubs write `to` and `normal` (out-parameters, I16) | – |
| C9 | `func_800BF0E0` (3: physics, a kind, the map provider's sweep) | as C8 | `set_last_hit_model(None)`; with sections `sections_sweep_hit`; if that missed and with opaque collision on the opaque layer's sweep; the model of the opaque layer stored on a hit; if the translucent collision is off the result so far; else the translucent layer's sweep, whose hit wins (its model stored) | the sweep's | – | none | as C8 without the material rule | as C8 | – |
| C10 | `func_800BF228` (1: the map provider's sphere query) | as C8 | as C9 with `sections_sphere_hit` and the layers' sphere queries | the sphere query's | the radius' bits pass through | none | as C9 | as C8 | – |
| C11 | `func_800BF340` (5: physics, kinds, the dialog's camera) | – | the vector helpers (run), C8 | C8's | [D] the length is used as a float | none | a miss leaves `towards` untouched; lengths 0 and positive | – | – |
| C12 | `func_800BF444` (lifecycle) | – | `init_map_model`, `register_provider(CollisionProvider::Map)` | none | – | none | – | the provider: the four functions' addresses as the stub's arguments | – |
| C13 | `func_800BFA1C` (4: wave 5) | the scene's opaque box (state) | – | none (integers to floats) | – | the corner less 100 and plus 100 in 32 bits | each axis just inside and just outside both sides | – | – |
| C14 | `func_80098890` (1: the player's lifecycle) | – | – | – | – | – | – | – | dropped: the block's size (the block is a field of the player, ARCHITECTURE §4.1) |
| C15 | `func_80098898` (1: the player's lifecycle) | r the margins' table; w the block (all of it) | `current_map()`, `play_bounds()` | none (integers and halfwords to floats) | – | none | a map with a row and one without (the last row) | the block from the player object's pointer +0xBC | – |
| C16 | `func_800989E4` (1: the player's lifecycle, every frame) | r/w `check.outside`; r `check.disabled`, the box | `is_controlled(player)`; `section_check()`; `player_own_position(player)`; when outside for the first time: `in_multiplayer()`, then `in_replay_mode()` only if that was `false`; `return_to_replay_menu()` or `transformation_of(player)` and by it `send_interrupt` (two interrupts), with `party_mode()` asked for one transformation, or `return_to_map(player)`; when outside again: `set_physics_mode(player, …)` | none | – | none | not controlled; disabled; `Covered`, `Lost`, `NoSections`; inside and outside the box; `outside` 0 and 1; the two modes; the three ways by transformation | the player's slot for the player object; the block as C15 | – |
| C17 | `func_80098B4C` (1: a drone state), `func_80098B5C` (1: the player's `api`) | w `check.disabled`; r the two corners | `copy` (runs) | none | the negation of the argument, 0 or 1 | none | enabled 0, 1, 2 | – | – |

Exceptions to O6 and O7: none (the queries' `to` and `normal` are 4b's
in-out arguments).

## 3. State (ids T…)

| Original | Class | Becomes |
|---|---|---|
| `D_801285B0`'s layers, +0x77, +0x180, +0x1B0 | `world::scene`'s state | read through `SceneWorld::map_layer_geometry`, `map_sections_enabled`, `map_opaque_bounds`; +0x1B0 through `last_hit_model` / `set_last_hit_model` (Q-4b1-2) |
| the player's block at +0xBC (0x1C bytes) | game state of the player that this module owns (4b §3.3) | `WorldBoundsCheck` (T1), a field of 4c's `Player` |
| `D_80117EC0` (rows of seven halfwords, the last with map 0) | initialised data | `WorldBoundsMargins` (T3), a field `Spatial::bounds_margins`, loaded at start-up by `bt_game` |
| the four functions `func_800BF444` registers | a closed set of registrations | `CollisionProvider::Map` (4b T22); group 2's `match` calls `GeometryWorld::map_segment_hit`, `map_sweep_hit`, `map_sphere_hit`, `map_hit_model` |

## 4. and 5. Types and functions (ids T…, F…, H…)

The compiled declarations (`workers/p4b/g1/src/spatial_map.rs`):

```rust
//! `world::spatial`, unit "the map's geometry" (plan `spatial_map.md`):
//! `GeometryWorld`, the map's queries across its layers and sections
//! (`core2/1E97EF0.c`, 13 functions) and the player's world-bounds check
//! (`core2/1E72180.c`, 5 functions). Port files: `world/spatial/map_query.rs`
//! (F1-F14), `world/spatial/world_bounds.rs` (T1-T3, F15-F19); the trait in
//! `world/spatial.rs`.

use bt_core::math::vec3::Vec3;

use crate::iface::traits::CollisionWorld;
use crate::manager::ManagerWorld;
use crate::scene_map::{MapLayer, SceneWorld};
use crate::spatial_collision_list::{FloorTriangle, PlacedModel, SurfaceFlags, TriangleHit};
use crate::spatial_grid::SpatialState;
use crate::standins::*;
use crate::transit::TransitWorld;

/// F1 [fixed: the first twelve are 4b's F22, the geometry's part (Q-4b-4),
/// `section_water_level_at` is 4d's; the rest added by R-up]. What the rest
/// of the core asks of the map's and a model's geometry.
pub trait GeometryWorld {
    // 4b F22
    /// `func_800BEF00`.
    fn map_segment_hit(&mut self, from: &Vec3, to: &mut Vec3, normal: &mut Vec3, skip: SurfaceFlags) -> Option<TriangleHit>;
    /// `func_800BF0E0`.
    fn map_sweep_hit(&mut self, from: &Vec3, to: &mut Vec3, radius: f32, normal: &mut Vec3, steps: i32, skip: SurfaceFlags) -> Option<TriangleHit>;
    /// `func_800BF340`.
    fn map_ray_hit(&mut self, from: &Vec3, towards: &mut Vec3, normal: &mut Vec3, skip: SurfaceFlags, length: f32) -> Option<TriangleHit>;
    /// `func_800BED50`.
    fn ground_height_below(&mut self, position: &Vec3) -> f32;
    /// `func_800AAD28`, `func_800AAAE0`.
    fn last_hit_vertices(&mut self) -> [Vec3; 3];
    fn last_hit_colours(&mut self) -> [[u8; 4]; 3];
    /// `func_800AB868`, `func_800AC848`, `func_800AD1AC`.
    fn model_segment_hit(&mut self, model: &PlacedModel<'_>, from: &Vec3, to: &mut Vec3, normal: &mut Vec3, skip: SurfaceFlags) -> Option<TriangleHit>;
    fn model_sweep_hit(&mut self, model: &PlacedModel<'_>, from: &Vec3, to: &mut Vec3, radius: f32, normal: &mut Vec3, steps: i32, skip: SurfaceFlags) -> Option<TriangleHit>;
    fn model_sphere_hit(&mut self, model: &PlacedModel<'_>, centre: &mut Vec3, radius: f32, normal: &mut Vec3, skip: SurfaceFlags) -> Option<TriangleHit>;
    /// `_gcmapsects_entrypoint_5`, `_4`.
    /// Whether the section holds this frame's point (renamed from
    /// `section_loaded`: P2-34, Q-4dL7-36).
    fn section_holds_point(&mut self, section: i32) -> bool;
    fn section_at(&mut self, position: &Vec3) -> i32;
    /// `func_800BF704` and `_gcmapsects_entrypoint_25`.
    fn section_segment_hit(&mut self, section: i32, from: &Vec3, to: &mut Vec3, normal: &mut Vec3, skip: SurfaceFlags) -> Option<TriangleHit>;
    // 4d F13
    /// `_gcmapsects_entrypoint_6`.
    /// The highest water level of the holding sections; `None` for none
    /// (P2-113: Q-4dL7-32; was `section_value_at_point -> (i32, f32)`).
    fn section_water_level_at(&mut self, point: &Vec3) -> Option<f32>;
    // the root's functions that other modules call (R-up)
    /// `func_800BF228` (the map provider's sphere query).
    fn map_sphere_hit(&mut self, centre: &mut Vec3, radius: f32, normal: &mut Vec3, skip: SurfaceFlags) -> Option<TriangleHit>;
    /// `func_800BEB4C`, `func_800BEB58`.
    fn map_hit_model(&mut self) -> Option<AssetRef>;
    fn set_map_hit_model(&mut self, model: Option<AssetRef>);
    /// `func_800BED70`, `func_800BEE40`.
    fn gather_map_floor_triangles(&mut self, from: &Vec3, to: &Vec3, found: &mut Vec<FloorTriangle>, limit: i32, min_normal_y: f32) -> i32;
    fn map_path_is_clear(&mut self, from: &Vec3, to: &Vec3, direction: &Vec3, normal_y_limit: f32) -> bool;
    /// `func_800BF444`.
    fn register_map_collision(&mut self);
    /// `func_800BFA1C`.
    fn in_map_bounds(&mut self, position: &Vec3) -> bool;
    /// `func_80098898`, `func_800989E4` (R-component: the player's block beside the world).
    fn init_world_bounds(&mut self, check: &mut WorldBoundsCheck);
    fn check_world_bounds(&mut self, player: PlayerSlot, check: &mut WorldBoundsCheck);
    // the leaf `map_sections`' functions the root calls (R-leaf; named here by R-up)
    /// `_gcmapsects_entrypoint_22`, `_23`, `_26`.
    fn sections_segment_hit(&mut self, from: &Vec3, to: &mut Vec3, normal: &mut Vec3, skip: SurfaceFlags) -> Option<TriangleHit>;
    fn sections_sweep_hit(&mut self, from: &Vec3, to: &mut Vec3, radius: f32, normal: &mut Vec3, steps: i32, skip: SurfaceFlags) -> Option<TriangleHit>;
    fn sections_sphere_hit(&mut self, centre: &mut Vec3, radius: f32, normal: &mut Vec3, skip: SurfaceFlags) -> Option<TriangleHit>;
    /// `_gcmapsects_entrypoint_20`, `_21`.
    /// NEW [P4-04: Q-4dL7-8; R-leaf]: L7 `cube_grid::mark_water_map` (`gc/water.c`).
    fn mark_water_map(&mut self);
    fn gather_section_floor_triangles(&mut self, from: &Vec3, to: &Vec3, found: &mut Vec<FloorTriangle>, limit: i32, min_normal_y: f32) -> i32;
    fn sections_path_is_clear(&mut self, from: &Vec3, to: &Vec3, direction: &Vec3, normal_y_limit: f32) -> bool;
}

/// What the map's queries reach.
pub trait MapQueryWorld: SpatialState + SceneWorld + GeometryWorld + ModelWorld + EngineWorldAdditions {}

// ---------------------------------------------------------------- the map's queries (F2-F14)

/// F2 [fixed]. The height of the ground below a position: a cast from 200
/// above to 2,000 below; then up to 25 casts from ever higher to ever
/// lower with both ends shifted by random amounts (four draws per cast:
/// start x, start z, end x, end z); the hit point's y; 0 without a hit.
#[doc(alias = "func_800BE600")]
pub fn probe_ground_height<W: MapQueryWorld>(world: &mut W, position: &Vec3, skip: SurfaceFlags) -> f32 { todo!() }

/// F3 [fixed]. The probe that skips water. [D]: declared without a
/// result; the probe's float stays in the result register. No caller in
/// the game (decomp `dd255b2`).
#[doc(alias = "func_800BEA64")]
pub fn ground_height_below_ignoring_water<W: MapQueryWorld>(world: &mut W, position: &Vec3) -> f32 { todo!() }

/// F4 [fixed]. The model of the layer the last map query hit (the map provider's owner query).
#[doc(alias = "func_800BEB4C")]
pub fn map_hit_model<W: SceneWorld>(world: &W) -> Option<AssetRef> { todo!() }

/// F5 [fixed]. Stores that model (the sections' queries do). [D]: `int` without a result.
#[doc(alias = "func_800BEB58")]
pub fn set_map_hit_model<W: SceneWorld>(world: &mut W, model: Option<AssetRef>) { todo!() }

/// F6 [fixed, 4b]. The probe that skips all five materials. [D]: declared without a result.
#[doc(alias = "func_800BED50")]
pub fn ground_height_below<W: MapQueryWorld>(world: &mut W, position: &Vec3) -> f32 { todo!() }

/// F7 [fixed]. The floor triangles of the opaque layer (if its collision
/// is on); only when that finds none, the sections'.
#[doc(alias = "func_800BED70")]
pub fn gather_map_floor_triangles<W: MapQueryWorld>(world: &mut W, from: &Vec3, to: &Vec3, found: &mut Vec<FloorTriangle>, limit: i32, min_normal_y: f32) -> i32 { todo!() }

/// F8 [fixed]. `true` if the opaque layer (collision on) says the path is
/// clear; else what the sections say; `false` without sections. [D]: the
/// sections get the caller's three vectors (read from the stack in the decompilation).
#[doc(alias = "func_800BEE40")]
pub fn map_path_is_clear<W: MapQueryWorld>(world: &mut W, from: &Vec3, to: &Vec3, direction: &Vec3, normal_y_limit: f32) -> bool { todo!() }

/// F9 [fixed, 4b]. The segment against the map: the contract of 4b §5.4,
/// with the order of the queries of §7.
#[doc(alias = "func_800BEF00")]
pub fn map_segment_hit<W: MapQueryWorld>(world: &mut W, from: &Vec3, to: &mut Vec3, normal: &mut Vec3, skip: SurfaceFlags) -> Option<TriangleHit> { todo!() }

/// H1 [preferred]. The segment against one layer's collision list (the
/// last hit copied out of the state, the query, the last hit stored back).
fn layer_segment_hit<W: MapQueryWorld>(world: &mut W, layer: MapLayer, from: &Vec3, to: &mut Vec3, normal: &mut Vec3, skip: SurfaceFlags) -> Option<TriangleHit> { todo!() }

/// H2 [preferred]. The sections' segment query if the map has sections, then the opaque layer's if that missed and its collision is on.
fn sections_then_opaque_segment_hit<W: MapQueryWorld>(world: &mut W, from: &Vec3, to: &mut Vec3, normal: &mut Vec3, skip: SurfaceFlags) -> Option<TriangleHit> { todo!() }

/// F10 [fixed, 4b]. The sweep against the sections, then the opaque
/// layer, then the translucent layer (whose hit wins).
#[doc(alias = "func_800BF0E0")]
pub fn map_sweep_hit<W: MapQueryWorld>(world: &mut W, from: &Vec3, to: &mut Vec3, radius: f32, normal: &mut Vec3, steps: i32, skip: SurfaceFlags) -> Option<TriangleHit> { todo!() }

/// F11 [fixed]. The sphere at rest against the sections, then the opaque
/// layer, then the translucent layer (whose hit wins).
#[doc(alias = "func_800BF228")]
pub fn map_sphere_hit<W: MapQueryWorld>(world: &mut W, centre: &mut Vec3, radius: f32, normal: &mut Vec3, skip: SurfaceFlags) -> Option<TriangleHit> { todo!() }

/// F12 [fixed, 4b]. The segment query with the end moved outwards by
/// `length`; on a hit the point moved back by it is written to `towards`.
/// [D]: the length is declared an integer and used as a float.
#[doc(alias = "func_800BF340")]
pub fn map_ray_hit<W: MapQueryWorld>(world: &mut W, from: &Vec3, towards: &mut Vec3, normal: &mut Vec3, skip: SurfaceFlags, length: f32) -> Option<TriangleHit> { todo!() }

/// F13 [fixed]. Sets the map model's record up (the leaf's step), then
/// registers the map as a collision provider.
#[doc(alias = "func_800BF444")]
pub fn register_map_collision<W: SceneWorld + CollisionWorld>(world: &mut W) { todo!() }

/// F14 [fixed]. Whether a position lies inside the opaque layer's box
/// grown by 100 (the margin is taken off the whole-unit corner before the comparison).
#[doc(alias = "func_800BFA1C")]
pub fn in_map_bounds<W: SceneWorld>(world: &W, position: &Vec3) -> bool { todo!() }

// ---------------------------------------------------------------- the world-bounds check (T1-T3, F15-F19)

/// T1 [fixed, 4b §3.3]. The player's block at +0xBC (0x1C bytes).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct WorldBoundsCheck {
    /// +0x00.
    pub high: Vec3,
    /// +0x0C.
    pub low: Vec3,
    /// +0x18 [O1 form: the writers store 0 and 1]: the player was found outside.
    pub outside: u8,
    /// +0x19 [O1 form: the setter stores the negation of its argument].
    pub disabled: u8,
}

/// T2 [fixed]. A row of the table `D_80117EC0` (ROM content): how far a
/// map's check reaches beyond the map's box.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct WorldBoundsMargin {
    pub map: i16,
    /// Taken off the low corner.
    pub below: [i16; 3],
    /// Added to the high corner.
    pub above: [i16; 3],
}

/// T3 [fixed]. The table: rows by map, then the row every other map gets
/// (its map is 0). Loaded at start-up by `bt_game`; a field of `Spatial` in the port.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct WorldBoundsMargins(pub Vec<WorldBoundsMargin>);

impl WorldBoundsMargins {
    /// H3 [preferred]. The row of a map: the first with the map, or the last row.
    pub fn for_map(&self, map: i32) -> &WorldBoundsMargin { todo!() }
}

impl WorldBoundsCheck {
    /// F18 [fixed]. Switches the check on or off (the argument is only tested). [D]: `int` without a result.
    #[doc(alias = "func_80098B4C")]
    pub fn set_enabled(&mut self, enabled: bool) { todo!() }

    /// F19 [fixed; O6: returned]. The low and the high corner. [D]: `int` without a result.
    #[doc(alias = "func_80098B5C")]
    pub fn corners(&self) -> (Vec3, Vec3) { todo!() }
}

/// F16 [fixed]. Sets the block up for the current map: the map's play
/// bounds as floats, widened by the map's margins; not outside, not disabled.
#[doc(alias = "func_80098898")]
pub fn init_world_bounds<W: ManagerWorld + SceneWorld + WorldBoundsTable>(world: &mut W, check: &mut WorldBoundsCheck) { todo!() }

/// The table's accessor (stands for `world.spatial().bounds_margins`).
pub trait WorldBoundsTable {
    fn world_bounds_margins(&self) -> &WorldBoundsMargins;
}

/// What the check reaches.
pub trait BoundsCheckWorld: SceneWorld + PartyWorld + MovementWorld + SessionWorld + PlayerWorld + StateMachineWorld + TransitWorld {}

/// F17 [fixed]. A frame of the check for a controlled player: nothing
/// while the sections hold the player; outside the box (or lost by the
/// sections) the first time: the way out of §7; every later frame: the
/// player's physics mode for falling out.
#[doc(alias = "func_800989E4")]
pub fn check_world_bounds<W: BoundsCheckWorld>(world: &mut W, player: PlayerSlot, check: &mut WorldBoundsCheck) { todo!() }

/// H4 [preferred]. The way out of the world, by game mode and transformation.
fn leave_world<W: BoundsCheckWorld>(world: &mut W, player: PlayerSlot) { todo!() }
```

Catalogue entries: new `WorldBoundsCheck` (alias `LocalBounds`),
`WorldBoundsMargin` (alias `struct Unknown` of `core2/1E72180.c`),
`WorldBoundsMargins`.

Every function of the mapping, once: F2 to F14 (13 items), F16 to F19
(4 items); dropped: `func_80098890` (F15; the size of the block for the
player's allocator, D-20).

Demand on 4c (constants of its types, by its R-bit): the transformation
ids and the party mode `check_world_bounds` compares with, the two
interrupts it sends, the physics mode it sets. The porter uses 4c's
constants; a missing one is added to 4c's type with the name 4c's plan
gives its value.

## 6. The cut

- `world/spatial/map_query.rs`: F2 to F14 with H1, H2: the map as one
  body of geometry.
- `world/spatial/world_bounds.rs`: T1 to T3, F16 to F19 with H3, H4: the
  one consumer of the map's box that is a block of the player.

No function has more than 80 lines; `func_800BEF00` (65) is cut into F9,
H1 and H2 because its two branches repeat the same pair of queries.

## 7. Idioms

- **F9's order and precedence** (the stub log is compared, so the order
  is part of the contract). The model of the last hit is cleared first.
  - Translucent collision on: unless the mask holds all five material
    bits, H2 (the sections if the map has them; the opaque layer only if
    that missed and its collision is on). Then the translucent layer's
    query: a hit wins and stores that layer's model. Else the sections
    are asked **again** (if the map has them): a hit is returned, no
    model stored. Else H2's hit, if any, with the opaque layer's model
    stored.
  - Translucent collision off: H2; a hit stores the opaque layer's model
    (also when the sections made it).
  Every later query starts from the `to` the earlier ones left: `to` is
  shortened by each hit.
- **F2:** the first cast's ends are literal offsets above and below the
  position; each further cast draws four numbers in the order start x,
  start z, end x, end z, also when it then hits; the heights step by the
  loop's two counters. The result is the y of the **end** the hit moved.
- **F8:** the opaque layer's "clear" ends the test; the sections are
  asked only when the layer says "blocked" or its collision is off.
- **F12:** the end is first moved outwards along the segment by the
  length, the query runs on the longer segment, and on a hit the end is
  moved back by the same vector before it is written to `towards`;
  `towards` is read at the start and written only on a hit.
- **F17 is three early returns and one decision:** not controlled or
  disabled; covered by the sections; inside the box (unless the sections
  lost the player). The two session tests short-circuit in the
  original's order. The interrupt goes to the player's own slot.
- **H3:** "the first row with the map, or the terminator row": the row
  after the last named map applies to every other map.
- **F16:** the map's play bounds come as (low, high); the block stores
  the high corner first.

## 8. Names (ids N…)

| Original | Name |
|---|---|
| `func_800BEF00`, `BF0E0`, `BF228`, `BF340` | `map_segment_hit`, `map_sweep_hit`, `map_sphere_hit`, `map_ray_hit` (4b) |
| `func_800BE600`, `BED50`, `BEA64` | `probe_ground_height`, `ground_height_below` (4b), `ground_height_below_ignoring_water` |
| `func_800BED70`, `BEE40` | `gather_map_floor_triangles`, `map_path_is_clear` |
| `func_800BEB4C`, `BEB58` | `map_hit_model`, `set_map_hit_model` |
| the player's block +0xBC | the **world-bounds check**: `high`, `low`, `outside`, `disabled` |
| `D_80117EC0` | the **margins** of the check, per map |

## 9. For the specification and the adapter

- **C8 to C10:** the layer queries run for real (`allow`: they are the
  module's own, another TU); the sections' three queries are stubs that
  return a triangle object or NULL and write `to` and `normal` (I16);
  the scene's block is state of the specification (the two records'
  collision bytes, handles to small lists, the sections byte, +0x1B0).
  The cases are built from the eight combinations of the three switches
  and the mask with and without all material bits.
- **C1:** the seed as state; the first cast hitting, the third, none:
  the map's lists fixed (one floor triangle at a chosen height) in a
  file of its own.
- **C13:** corners at 0 and at large values; the position on both sides
  of each face by one float step.
- **C15:** the table as `rom` (`D_80117EC0`); maps drawn from the
  table's own and one other.
- **C16:** every callee a stub; `section_check` draws 0, 1, 2;
  `transformation_of` draws the two tested ids and another;
  `party_mode` the tested value and another; the block's two bytes 0
  and 1.
- **Unit tests only:** H3 on an empty table (it panics: the game's
  table has the terminator row).

## 10. Considered and rejected

- **The map's queries as functions of `world::scene`:** the mapping
  gives them to `world::spatial` (4b §3.2).
- **Reading the scene's block directly** (one planner plans both): 4b's
  rule holds also inside a group; three state methods.
- **A `MapProvider` object with four function values:** 4b's enum
  (R-hook's third row).
- **`ground_height_below -> Option<f32>`:** the original answers 0.0 for
  "none", and 4b fixes `f32`.
- **`bool` for `outside` and `disabled`:** kept as bytes (4b's stand-in);
  the block is the player's and its bytes are compared.
- **The check as a method of `Player`:** 4b's R-component: the owner
  module's function takes the block.
- **The margins hard-coded per map:** initialised data (R-1.10).

- **`section_loaded`** for `_gcmapsects_entrypoint_5`: it answers whether
  the section holds this frame's point; `section_holds_point` (P2-34).
- **`centre: &Vec3`** for `map_sphere_hit`, `sections_sphere_hit` and the
  interface's `sphere_hit`: the callee moves the centre and the next
  provider sees it; `&mut Vec3` (P2-25).

## 11. Open questions

Q-4b1-2, Q-4b1-6 of `manager.md` §0.3. None of its own.

## 12. Checks

- [x] The C of all 18 functions was read in full; each appears once.
- [x] The contract table is complete (C6, C7 are not used).
- [x] Thresholds: C13's box, C16's box (through `is_point_in_box`, which
      runs), specials in §9.
- [x] Pointers into tables: hits (O14), the margins' row by search.
- [x] Sets: `SectionCheck`, `CollisionProvider`, 4c's ids.
- [x] `&mut` outputs: 4b's in-out arguments; the player's block (4b
      §3.3); `found` (the caller's list).
- [x] No duplicate type (grepped `WorldBounds`, `Bounds`).
- [x] No function over 80 lines; F10 and F7 have seven parameters with
      the world.
- [x] Repeated blocks: H1, H2.
- [x] No value of initialised data: the margins are a ROM table.
- [x] The declarations compile.
- [ ] Not checked: the assembly for C5's three stack words and C11's
      length ([D]); the callers of C13 in wave 5; 4c's constants.
