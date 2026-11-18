# Plan: `bt_game_core::world::spatial`, queries against a collision list (from `core2/1E83B90.c`; decomp `dd255b2`)

Read `manager.md` §0 first. The state `Spatial<W>` and `SpatialState`
are declared in `spatial_grid.md`; the trait the queries are reached
through, `GeometryWorld`, in `spatial_map.md`.

## 1. Summary

A model's collision list is a grid of cells, each a run of triangles
over the model's vertex list. The unit answers three questions against
one list: where a segment first crosses a triangle from its front, how
far a sphere can move along a segment before it touches, and whether a
sphere at rest touches. Each query remembers the triangle it hit (its
vertices and their colours) for the callers that tint and attach. Three
wrappers ask the same for a model that is placed, turned and scaled, and
two further queries serve the player's floor search.

The shape: the list is a typed view of ROM content (`CollisionList`);
the queries are pure functions over the list, the vertex list and the
query's arguments, with the "last hit" as a `&mut LastHit` that the
caller copies out of the state and stores back; the three long functions
of the original (155, 150 and 110 lines) are cut into the helpers of §6.
The scratch structures of the original (the cell list, the chunk list
of candidates, the cache of seen triangles) are locals.

## 2. Contract (ids C…)

`G` is the pair of a collision list and a vertex list; the extent is
`VertexList::draw_radius` (the header's halfword +0x14).

| Id | Original (callers) | Reads / writes | Calls, in order | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `func_800AA2A0` (none) | r the list's header | – | **the truncation of each axis; the axes before it are stored** (X1); the division is guarded (cell size 0 returns zeros) | – | none | cell size 0; coordinates below 0, at the ends | – | – |
| C2 | `func_800AA3B4` (3: C8, C13, C15) | r the triangle's three vertices; w `last_hit` | `short_to_float` (runs) | none | – | none | no hit (nothing is written) | the hit as a triangle of the list | – |
| C3 | `func_800AA4D4`, `func_800AA7FC` (2: C11, C15; 3: C8, C17, C18) | r the header | – | C3a: the truncations of the box's six floats, before any store | – | the cell's index in 32 bits | cell size 0 (one cell); boxes inside, across and outside the list; more than 100 cells (the rest is left out) | the cells as indices for the original's pointers (`D_801277A0` is scratch) | the scratch list's bytes |
| C4 | `func_800AAAE0` (3: framework, the player's movement) | r `last_hit.colours` | – | each float's conversion to unsigned; earlier bytes are stored (Q-4b1-5) | – | the low byte of each converted value | colours 0 to 255 (the one writer's range) | – | – |
| C5 | `func_800AAD28` (5) | r `last_hit.vertices` | `copy` (runs) | none | – | none | – | – | – |
| C6 | `func_800AAD80`, `func_800AADE4` (1: the leaf `water`; none) | r the triangles | – | none | – | none | lists with no, some, only water triangles; either water bit alone | – | – |
| C7 | `func_800AAFEC` (1: C8, twice per accepted hit) | – | `subtract` (runs) | the six truncations (the caller's boxes are locals of C8) | – | the box's `- 1` and `+ 1` | Q-4b1-6: no stopping input as an entry | – | – |
| C8 | `func_800AB0BC` (2: the map's query, C9; the sections' leaf) | r `G`; w `to`, `normal`, `last_hit` | C7, C3b, per triangle the vector helpers of `bt_core` (run), C2 | C7's at the start, before any store; C7 again after each accepted hit (the hit point lies between the two ends: it cannot stop if the first did not) | – | none | segments that miss the extent, graze a triangle's edge (the weights 0 and 1), cross from the back, cross a two-sided triangle from the back, cross two triangles (the nearer wins); skipped flags | the returned triangle: its index for the pointer | the order of triangles at equal distance |
| C9 | `func_800AB868` (3: the collision's cube query, the sections' leaf: 2) | as C8, the matrix stack | the matrix stack's `reset_to_identity`, `apply_inverse_transform`, two `transform_point`; C8; on a hit `reset_to_identity`, `apply_transform`, `transform_point` (the end), three more (the remembered vertices), `reset_to_identity`, `apply_transform` (rotation alone, scale 1), `transform_point` (the normal) | the matrix stack's (a rotation that stops stops before any store here) | – | none | scale 1 and others; a miss leaves `to`, the normal and the last hit as C8 left them | the matrix stack as a state word of `bt_core` | – |
| C10 | `func_800AB980`, `func_800AB9D0`, `func_800ABB34`, `func_800ABC0C` (lifecycle: 2; C11; C12) | the chunk list `D_8012798C` | – | – | – | – | – | – | replaced by a `Vec` (D-20; Q-4b1-16) |
| C11 | `func_800ABC58`, `func_800ABCE0` (1 each: C11, C13) | r `G` | C12a, C3a, the vector helpers | C3a's | – | none | boxes that miss the extent; triangles facing along and against the direction, two-sided ones | the candidates are locals | the chunk list's bytes |
| C12 | `func_800AC100` (2: C13) | r the candidates; w `normal` | – | none | – | none | the plane distance at `radius - 0.5` (not touching at equal); a determinant of 0 (the triangle is passed over); the face, a corner, an edge | – | – |
| C13 | `func_800AC638` (2: the map's sweep, C14; the sections' leaf) | r `G`; w `to`, `normal`, `last_hit` | C11 (with the radius plus a half), C12 at the end, then `steps` times C12 at the midpoint; C2 | C3a's, before any store | – | none | no candidates; free at the end (nothing written); steps 0 (the end becomes the start), 1, 8 | as C8 | – |
| C14 | `func_800AC848`, `func_800AD1AC` (2 each: the collision's cube queries, the sections' leaf) | as C9 | as C9 with C13 / C15; the radius is divided by the scale | the matrix stack's; a scale of 0 gives an infinite radius, no stop | – | none | as C9; C14b writes the centre back only on a hit | – | – |
| C15 | `func_800AC978` (2: the map's sphere query, C14b) | r `G`; w `normal`, `last_hit` | C3a, the vector helpers, C2 | C3a's, before any store | – | none | as C12, without the determinant's guard (H4's flag); a degenerate triangle (a zero normal: passed over) | as C8 | – |
| C16 | – (H2 to H8, parts of C8, C13, C15, C17) | | | | | | | | |
| C17 | `func_800AD2C8` (2: the map's floor gather, the sections' leaf) | r `G`; w `found` (appends) | C3b, `short_to_int`, `subtract_int`, `cross_int`, `normalize` (run) | the six truncations of the box and the three of the origin, before any store | – | the corner's sum with the origin stored as a halfword | water triangles (left out); a triangle in two cells (once); more than 64 distinct triangles (later copies come twice); the limit reached mid-cell; normals with y at 0 and at the minimum | the triangles appended behind the caller's cursor | the cache of seen triangles |
| C18 | `func_800AD894` (2: the map's path test, the sections' leaf) | r `G` | C3b, the integer vector helpers (run) | the six truncations, before any store | – | none | a triangle edge that equals the segment reversed, on each of the three edges; a counting and a not counting triangle | – | – |

**Exception X1 (C1, O6).** `cell_of` writes through `&mut IntVec3`: the
original truncates, divides, clamps and stores axis by axis. Stopping
input (O9): a position whose x is in range and whose y is beyond the
32-bit range.

**O7.** H6 (`sphere_touches_rim`) replaces the same block in
`func_800AC100` and `func_800AC978`: the corners' loop, then the edges'
loop, with the same vector operations in the same order; it stores
nothing but locals, and the callers add the normal and remember the
triangle after it, as each original does after its own `break`. H4
(`plane_weights`) replaces the block that all three queries use; the
segment query and the sphere query divide without a test, the sweep's
sphere test passes a zero determinant over: the flag keeps the
difference.

## 3. State (ids T…)

| Original | Class | Becomes |
|---|---|---|
| `D_80127938` (0x24 bytes), `D_8012795C` (0x30 bytes) | game state | `Spatial::last_hit: LastHit` (T5) |
| `D_801277A0` (100 cell pointers and an end pointer) | scratch (written by every query before it is read; no reader outside the TU) | the `Vec<u16>` a cell query returns, capped at `QUERY_CELL_CAPACITY` |
| `D_8012798C` (a linked list of heap blocks of 15, then 50 candidates, each stamped with the frame it was last used in) | scratch of one sweep, and a mechanism (blocks kept across frames, freed after 40 frames by `func_800ABA9C`, moved by `func_800ABA20`) | a `Vec<SweepCandidate>` per sweep (D-20; 4b §3.2) |
| `D_80127990` (64 triangles of nine halfwords and an end pointer) | scratch (reset at the start of every gather) | a local `Vec`, capped at `SEEN_TRIANGLE_CAPACITY` |
| the collision list's bytes in a model asset | ROM content | `CollisionList` (T4), parsed once per model by whoever implements `ModelWorld::collision_list` |

## 4. and 5. Types and functions (ids T…, F…, H…)

The compiled declarations (`workers/p4b/g1/src/spatial_collision_list.rs`):

```rust
//! `world::spatial`, unit "queries against a collision list" (plan
//! `spatial_collision_list.md`): the typed collision list, the last hit,
//! the segment, sweep and sphere queries of `core2/1E83B90.c` and their
//! wrappers for a placed model. Port files: `world/spatial/collision_list.rs`
//! (T1-T6, F1-F8), `world/spatial/segment_query.rs` (F9-F11),
//! `world/spatial/sphere_query.rs` (T7, F12-F18), `world/spatial/floor_query.rs`
//! (T8, F19, F20).

use bt_assets::model::VertexList;
use bt_core::math::vec3::{IntVec3, ShortVec3, Vec3};

use crate::spatial_grid::SpatialState;
use crate::standins::*;

// ---------------------------------------------------------------- geometry records (4b T11-T13) [fixed]

/// T1 [fixed, 4b T11; the constants: R-bit]. The flags of a triangle, and the mask of flags a query skips.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct SurfaceFlags(pub u32);

impl SurfaceFlags {
    /// Bit 16: the triangle is hit from both sides (the queries turn its normal towards the asker). [fixed: group 1 decides]
    pub const TWO_SIDED: Self = Self(0x1_0000);
    /// Bits 17 and 5: water (either bit counts). [fixed: group 1 decides]
    pub const WATER: Self = Self(0x2_0020);
    /// Bits 12..8, the five material bits together: a mask that skips them all asks the translucent layer only.
    /// [provisional: 4b group 2 names the bits; group 1 needs the mask]
    pub const ALL_MATERIALS: Self = Self(0x1F00);
    /// Bit 15 [P, P2-29: Q-4dL6-13]: a bouncy floor (L6 `bounce.md` F4).
    pub const BOUNCY: Self = Self(0x8000);
    /// Bit 17 [P, P2-29: Q-4b3-4]: WATER's upper bit, which the camera's
    /// water test reads alone (`func_801151C4`).
    pub const WATER_SURFACE: Self = Self(0x2_0000);
    /// Bit 18 [P, P2-29: Q-4b3-4]: a triangle the camera does not keep
    /// (`func_80114CF4`; in the masks of `func_80114184`, `func_8011309C`).
    pub const CAMERA_IGNORED: Self = Self(0x4_0000);
    /// Bit 23 [P, P2-29: Q-4b3-4]: skipped by the camera's probes
    /// (`func_80114184`, `func_8011309C`).
    pub const CAMERA_SKIPPED: Self = Self(0x80_0000);
    /// Bit 27 [P, P2-29: Q-4dL6-13]: a hot floor (L6 `furnace_fire.md` H2).
    /// On a water triangle bits 30..27 are the current's id instead
    /// (`CollisionTriangle::current_id`).
    pub const HOT: Self = Self(0x0800_0000);
    // The other bits have no reader in the plans of waves 4 and 5 (no name).

    pub fn intersects(self, other: SurfaceFlags) -> bool { todo!() }
    pub fn contains(self, other: SurfaceFlags) -> bool { todo!() }
}

/// T2 [fixed, 4b T12]. A triangle of a collision list (0xC bytes).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CollisionTriangle {
    /// +0x00.
    pub vertices: [u16; 3],
    /// +0x06: no reader in group 1's functions (4b: the first reader names it).
    pub unknown_06: i16,
    /// +0x08.
    pub flags: SurfaceFlags,
}

impl CollisionTriangle {
    /// [P2-81: Q-4dL9-21] Bits 30..27 of the flags: the water current's id
    /// (L9 `water_current.md`).
    pub fn current_id(&self) -> u8 { todo!() }
}

/// T3 [fixed, 4b T13; O14]. What a query hit: the triangle and its place in its list.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TriangleHit {
    pub index: u32,
    pub triangle: CollisionTriangle,
}

/// A cell of a collision list (4 bytes): a run of triangles.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CollisionCell {
    pub first: u16,
    pub count: u16,
}

/// T4 [fixed; home: Q-4b1-10]. A model's collision list, parsed from the
/// model's section (ROM content, R-4.8): the header, the cells, the triangles.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CollisionList {
    /// +0x00, +0x06: the lowest and highest cell coordinates.
    pub min: ShortVec3,
    pub max: ShortVec3,
    /// +0x0C, +0x0E: the strides of y and of z, in cells.
    pub strides: [u16; 2],
    /// +0x12: the edge of a cell; 0 for a list of one cell.
    pub cell_size: i16,
    /// +0x18; the header's count is +0x10.
    pub cells: Vec<CollisionCell>,
    /// After the cells; the header's count is +0x14.
    pub triangles: Vec<CollisionTriangle>,
}

/// R-4.11: a query visits at most this many cells; further cells are left out, as the original.
pub const QUERY_CELL_CAPACITY: usize = 100;

impl CollisionList {
    /// The only place with the list's offsets.
    pub fn parse(bytes: &[u8]) -> CollisionList { todo!() }

    /// F1 [fixed; O6 exception X1]. The cell coordinates of a position,
    /// clamped; all 0 for a list of one cell. No caller in the game (decomp `dd255b2`).
    #[doc(alias = "func_800AA2A0")]
    pub fn cell_of(&self, cell: &mut IntVec3, position: &Vec3) { todo!() }

    /// F3 [fixed; O6: the begin and end outputs become the list]. The cells
    /// a box of floats covers: z outermost, x fastest; at most [`QUERY_CELL_CAPACITY`].
    #[doc(alias = "func_800AA4D4")]
    pub fn cells_in_box(&self, low: &Vec3, high: &Vec3) -> Vec<u16> { todo!() }

    /// F4 [fixed]. As F3 for a box of whole units.
    #[doc(alias = "func_800AA7FC")]
    pub fn cells_in_int_box(&self, low: &IntVec3, high: &IntVec3) -> Vec<u16> { todo!() }

    /// H1 [preferred]. The shared end of F3 and F4: clamps both corners'
    /// cell coordinates to the list and lists the cells between them.
    fn cells_between(&self, low: IntVec3, high: IntVec3) -> Vec<u16> { todo!() }

    /// F7 [fixed]. The number of triangles with a water bit.
    #[doc(alias = "func_800AAD80")]
    pub fn water_triangle_count(&self) -> i32 { todo!() }

    /// F8 [fixed]. The number of triangles. No caller in the game (decomp `dd255b2`).
    #[doc(alias = "func_800AADE4")]
    pub fn triangle_count(&self) -> u16 { todo!() }

    /// The triangles of a cell, with their indices in the list.
    pub fn triangles_of(&self, cell: u16) -> impl Iterator<Item = TriangleHit> + '_ { std::iter::empty() }
}

/// T5 [fixed, 4b]. The triangle the last query hit (`D_80127938`, `D_8012795C`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct LastHit {
    /// `D_80127938`.
    pub vertices: [Vec3; 3],
    /// `D_8012795C`: the vertices' colours as floats (0 to 255 from the one writer).
    pub colours: [[f32; 4]; 3],
}

impl LastHit {
    /// F2 [fixed]. Remembers a hit triangle's vertices and colours; nothing for no hit.
    #[doc(alias = "func_800AA3B4")]
    pub fn remember(&mut self, hit: Option<&TriangleHit>, vertices: &VertexList) { todo!() }

    /// F5 [fixed, 4b; Q-4b1-5]. The three colours, each float converted to a byte.
    #[doc(alias = "func_800AAAE0")]
    pub fn colours(&self) -> [[u8; 4]; 3] { todo!() }

    /// F6 [fixed, 4b]. The three vertices.
    #[doc(alias = "func_800AAD28")]
    pub fn vertices(&self) -> [Vec3; 3] { todo!() }
}

/// T6 [fixed]. The data a query runs against.
#[derive(Clone, Copy)]
pub struct ModelGeometry<'a> {
    pub list: &'a CollisionList,
    pub vertices: &'a VertexList,
}

/// T6b [fixed, 4b §4.3]. A model with collision geometry where it stands.
#[derive(Clone, Copy)]
pub struct PlacedModel<'a> {
    pub collision: ModelSectionRef,
    pub vertices: VertexBufferRef,
    pub position: &'a Vec3,
    pub rotation: &'a Vec3,
    pub scale: f32,
}

// ---------------------------------------------------------------- the segment query (F9-F11)

/// The whole-unit box of a segment and its direction.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SegmentBounds { pub low: IntVec3, pub high: IntVec3, pub delta: Vec3 }

/// F9 [fixed; O6: returned]. The box of a segment, one unit wider on each
/// side, and `to - from`. [D]: `int` without a result.
#[doc(alias = "func_800AAFEC")]
pub fn segment_bounds(from: &Vec3, to: &Vec3) -> SegmentBounds { todo!() }

/// F10 [fixed]. The nearest triangle a segment crosses from its front:
/// `to` becomes the hit point, `normal` the unit normal; the hit is
/// remembered in `last_hit` (nothing is remembered on a miss).
#[doc(alias = "func_800AB0BC")]
pub fn segment_hit(last_hit: &mut LastHit, geometry: &ModelGeometry<'_>, from: &Vec3, to: &mut Vec3, normal: &mut Vec3, skip: SurfaceFlags) -> Option<TriangleHit> { todo!() }

/// H2 [preferred]. The three corners of a triangle as floats, or `None`
/// when all three lie on one side of the box on some axis (tested axis by
/// axis, x first, in whole units).
fn corners_in_bounds(vertices: &VertexList, triangle: &CollisionTriangle, bounds: &SegmentBounds) -> Option<[Vec3; 3]> { todo!() }

/// H3 [preferred]. Where the segment crosses a triangle from its front:
/// the point and the (unnormalised) normal turned to the start.
fn segment_crossing(corners: &[Vec3; 3], two_sided: bool, from: &Vec3, to: &Vec3, delta: &Vec3) -> Option<(Vec3, Vec3)> { todo!() }

/// H4 [preferred]. The two barycentric weights of a point of a triangle's
/// plane, worked out in the plane without the normal's largest axis.
/// `None` when the determinant is 0 and `guard_zero` asks for the test.
fn plane_weights(point: &Vec3, corner: &Vec3, edge_ab: &Vec3, edge_ac: &Vec3, normal: &Vec3, guard_zero: bool) -> Option<(f32, f32)> { todo!() }

/// The bound of the three wrappers for a placed model.
pub trait ModelQueryWorld: SpatialState + ModelWorld + EngineWorldAdditions {}

/// F11 [fixed, 4b]. The segment query against a placed model: the segment
/// is moved into the model's space; on a hit the end, the remembered
/// vertices and the normal are moved back.
#[doc(alias = "func_800AB868")]
pub fn model_segment_hit<W: ModelQueryWorld>(world: &mut W, model: &PlacedModel<'_>, from: &Vec3, to: &mut Vec3, normal: &mut Vec3, skip: SurfaceFlags) -> Option<TriangleHit> { todo!() }

/// H5 [preferred]. The end of the three wrappers: moves the remembered
/// vertices back into the world, then turns the normal by the model's rotation.
fn hit_to_world<W: ModelQueryWorld>(world: &mut W, model: &PlacedModel<'_>, normal: &mut Vec3) { todo!() }

// ---------------------------------------------------------------- the sweep and the sphere (T7, F12-F18)

/// T7 [fixed]. A triangle a sweep may touch (the original's 0x4C-byte
/// entry of the chunk list `D_8012798C`, which a `Vec` replaces, D-20).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SweepCandidate {
    pub edge_ab: Vec3,
    pub edge_ac: Vec3,
    pub normal: Vec3,
    pub hit: TriangleHit,
    pub corners: [Vec3; 3],
}

/// F12 [fixed; O6: returned]. The box of a segment grown by a radius. [D]: implicit `int` without a result.
#[doc(alias = "func_800ABC58")]
pub fn swept_bounds(from: &Vec3, to: &Vec3, radius: f32) -> (Vec3, Vec3) { todo!() }

/// F13 [fixed; O6: the flag and the end pointer become the list]. The
/// triangles near a swept sphere that do not face along its direction, in
/// the cells' order. Empty when the box misses the model's extent.
#[doc(alias = "func_800ABCE0")]
pub fn gather_sweep_candidates(geometry: &ModelGeometry<'_>, from: &Vec3, to: &Vec3, direction: &Vec3, radius: f32, skip: SurfaceFlags) -> Vec<SweepCandidate> { todo!() }

/// F14 [fixed]. The last candidate a sphere touches (its index in the
/// list); `normal` is zeroed and then gets the sum of the touched
/// triangles' normals.
#[doc(alias = "func_800AC100")]
pub fn sphere_touches(candidates: &[SweepCandidate], centre: &Vec3, radius: f32, normal: &mut Vec3) -> Option<usize> { todo!() }

/// H6 [preferred; shared by F14 and F17]. Whether a sphere whose centre
/// projects outside a triangle touches one of its corners or edges
/// (corners first, then edges, each in the order 0, 1, 2).
fn sphere_touches_rim(centre: &Vec3, radius_squared: f32, corners: &[Vec3; 3]) -> bool { todo!() }

/// F15 [fixed]. A sphere moved along a segment: `None` unless it touches
/// something at the end; else `to` becomes the last free position found by
/// `steps` bisections (the start if none), `normal` the unit normal of the
/// last touch, and the triangle of that touch is remembered and returned.
#[doc(alias = "func_800AC638")]
pub fn sweep_hit(last_hit: &mut LastHit, geometry: &ModelGeometry<'_>, from: &Vec3, to: &mut Vec3, radius: f32, normal: &mut Vec3, steps: i32, skip: SurfaceFlags) -> Option<TriangleHit> { todo!() }

/// F16 [fixed, 4b]. The sweep against a placed model (the radius divided by the model's scale).
#[doc(alias = "func_800AC848")]
pub fn model_sweep_hit<W: ModelQueryWorld>(world: &mut W, model: &PlacedModel<'_>, from: &Vec3, to: &mut Vec3, radius: f32, normal: &mut Vec3, steps: i32, skip: SurfaceFlags) -> Option<TriangleHit> { todo!() }

/// F17 [fixed]. The last triangle a sphere at rest touches; on a hit
/// `normal` gets the normalised sum of the touched triangles' normals; the
/// hit is remembered.
#[doc(alias = "func_800AC978")]
pub fn sphere_hit(last_hit: &mut LastHit, geometry: &ModelGeometry<'_>, centre: &Vec3, radius: f32, normal: &mut Vec3, skip: SurfaceFlags) -> Option<TriangleHit> { todo!() }

/// H7 [preferred]. One triangle of F17: its unit normal turned to the
/// centre if the sphere touches it (face, then rim), `None` otherwise.
fn sphere_touch_normal(centre: &Vec3, radius: f32, corners: &[Vec3; 3], two_sided: bool) -> Option<Vec3> { todo!() }

/// F18 [fixed, 4b]. The sphere query against a placed model; on a hit the
/// centre is written back (moved into the model's space and out again).
#[doc(alias = "func_800AD1AC")]
pub fn model_sphere_hit<W: ModelQueryWorld>(world: &mut W, model: &PlacedModel<'_>, centre: &mut Vec3, radius: f32, normal: &mut Vec3, skip: SurfaceFlags) -> Option<TriangleHit> { todo!() }

// ---------------------------------------------------------------- floors (T8, F19, F20)

/// T8 [fixed]. A triangle handed to the player's floor search: three corners in whole units (18 bytes).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FloorTriangle(pub [ShortVec3; 3]);

/// R-4.11: the triangles one gather remembers to tell copies apart; when full, further ones are not remembered.
pub const SEEN_TRIANGLE_CAPACITY: usize = 64;

/// F19 [fixed]. Appends to `found` the up-facing triangles (no water)
/// whose box meets the box of the segment, each once, at most `limit` in
/// this call, moved by `origin`; returns how many. `found` is the caller's
/// list over several gathers [O6: not a result; the original moves the caller's cursor].
#[doc(alias = "func_800AD2C8")]
pub fn gather_floor_triangles(geometry: &ModelGeometry<'_>, from: &Vec3, to: &Vec3, origin: &Vec3, found: &mut Vec<FloorTriangle>, limit: i32, min_normal_y: f32) -> i32 { todo!() }

/// H8 [preferred; shared by F19 and F20]. A triangle's corners in whole
/// units and their box.
fn int_corners(vertices: &VertexList, triangle: &CollisionTriangle) -> ([IntVec3; 3], IntVec3, IntVec3) { todo!() }

/// F20 [fixed]. `false` when a triangle that counts (steeper than the
/// limit or facing against the direction) has an edge that runs from the
/// segment's end to its start, corner for corner; `true` otherwise.
#[doc(alias = "func_800AD894")]
pub fn path_is_clear(geometry: &ModelGeometry<'_>, from: &Vec3, to: &Vec3, direction: &Vec3, origin: &Vec3, normal_y_limit: f32) -> bool { todo!() }
```

Catalogue entries: new `SurfaceFlags`, `CollisionTriangle` (aliases
`ABTri`, `LocalTri_800ABCE0`, `LocalTri_800AD2C8`, `TriAD894`),
`TriangleHit`, `CollisionCell` (aliases `ABGeo`, `LocalGeo`,
`LocalGroup`, `GroupAD894`), `CollisionList` (origin: the model's
section +0x1C; aliases `GridAA`, `LocalModel`, `ModelAD894`), `LastHit`
(aliases `BufferAA3B4`, `ColorAAAE0`), `SweepCandidate` (aliases
`LocalEntry`, `LocalTriangle`), `FloorTriangle` (alias `LocalOutput`),
`PlacedModel`, `ModelGeometry`. Used, not declared: `VertexList`,
`N64Vertex` (`bt_assets::model`; the TU's `VertexAA3B4`, `ABVertex`,
`LocalVertex`, `VertexAD894` are views of it).

Every function of the mapping, once: F1 to F20 (20 items); replaced by
`Vec` (no item): `func_800AB980` (`Vec::new`), `func_800AB9D0` (the
drop), `func_800ABB34` (`push`), `func_800ABC0C` (the slice's
iteration). The lifecycle's two calls (`func_800AB980`, `func_800AB9D0`)
have nothing to call in the port: the leaf's planner drops them.
`func_800AADEC` and `func_800AAEF4` of the TU are `bt_core`'s (ported).

`F15`'s contract in full, since the C misleads: the sweep returns the
triangle of the **last touch found** (at the end, or at the last
midpoint that touched), not the first triangle along the way.

## 6. The cut

- `world/spatial/collision_list.rs`: T1 to T6, F1 to F8: the data and
  what is read off it.
- `world/spatial/segment_query.rs`: F9 to F11 with H2 to H5.
- `world/spatial/sphere_query.rs`: T7, F12 to F18 with H6, H7.
- `world/spatial/floor_query.rs`: T8, F19, F20 with H8.

Long functions:

- **`func_800AB0BC` (155 lines) = F10:** the extent test on F9's box;
  the cells (F4); per triangle that is not skipped: H2 (corners, or
  out), H3 (the crossing, or none), then the store of the end and the
  normal and F9 again for the shortened segment; after the loops the
  normal's normalisation on a hit and F2. H3 uses H4.
- **`func_800AC978` (150 lines) = F17:** the box and the extent test;
  the cells (F3); per triangle that is not skipped and whose box meets
  the sphere's: H7 (uses H4 without the guard, then H6); the sum of the
  normals; at the end the sum normalised into `normal` on a hit, and F2.
- **`func_800AD2C8` (110 lines) = F19:** the box and origin in whole
  units; the cells (F4); per triangle that is no water: H8, the box
  test, the seen test, the normal's two tests, the remembering, the
  append.
- **`func_800AC100` (87 lines) = F14:** per candidate: the plane
  distance test, H4 with the guard, H6.
- **`func_800ABCE0` (80 lines) = F13** stays one function (its body is
  one loop of tests in a row); **`func_800AD894`** (74) too, with H8.

## 7. Idioms

- **Cells and triangles are walked in the list's order:** cells z
  outermost and x fastest (F3, F4), the triangles of a cell ascending. A
  triangle that lies in two cells is tested twice by the segment, sweep
  and sphere queries (as the original); only the floor gather tells
  copies apart.
- **F10 keeps the nearest hit by shortening the segment:** after an
  accepted crossing `to` is the hit point and the box and delta are made
  anew, so later triangles are tested against the shorter segment. Do
  not collect all crossings and take the minimum (the tests' inputs
  would differ).
- **F10's tests, in the problem's terms:** both ends on one side of the
  plane (zero counts for both sides): no crossing; a two-sided triangle
  seen from behind gets its normal turned; the segment must run against
  the normal; the crossing must lie strictly between the ends; the
  weights and their sum must lie in 0 to 1, ends included. The normal is
  scaled down once when one of its components is large; the scaled
  normal is the one stored (and normalised at the very end).
- **H4's plane:** the axis of the normal's largest component is dropped
  (x against y with a strict comparison, then z against the winner,
  strict); the other two axes follow in cyclic order.
- **F14 and F17 sum normals:** F14 into the caller's `normal` (zeroed
  first; not normalised: F15 normalises its copy), F17 into a local and
  normalises into `normal` only on a hit.
- **F15:** `to` is the start before the first step, so with `steps` 0
  the sphere is put back to the start. The normal handed out is that of
  the last touch.
- **F13 writes a candidate's corners before the box test** in the
  original (into the slot the next candidate overwrites); in the port a
  candidate is built and pushed only when it passes: the same list.
- **F19:** the limit is tested in the loop's head of each cell, so the
  walk goes on to the next cell and stops there at once; `found` gets
  halfwords (`as i16`).
- **F20's result is inverted in the map's caller's eyes:** `true` is
  "clear".
- **The wrappers (F11, F16, F18)** copy `last_hit` out of
  `world.spatial()`, borrow the two lists from `ModelWorld` (data),
  call, and store `last_hit` back; H5 then moves its vertices back to
  the world through the matrix stack.

## 8. Names (ids N…)

| Original | Name |
|---|---|
| the collision list's records | `CollisionList`, a **cell** (4b N8), a **triangle** (N15) |
| the three questions | **segment**, **sweep**, **sphere** (N16); the mask is **skip** (N17) |
| `D_80127938`, `D_8012795C` | the **last hit** (`LastHit`) |
| `func_800AB0BC`, `AC638`, `AC978` | `segment_hit`, `sweep_hit`, `sphere_hit`; with a placed model `model_…` (4b) |
| `func_800ABCE0`, `AC100` | `gather_sweep_candidates`, `sphere_touches`; an entry is a **candidate** |
| `func_800AD2C8`, `AD894` | `gather_floor_triangles`, `path_is_clear` |
| flag 0x10000; 0x20020; 0x1F00 | `TWO_SIDED`; `WATER`; `ALL_MATERIALS` |
| the vertex list's +0x14 | the **extent** (`VertexList::draw_radius`) |

## 9. For the specification and the adapter

- **Inputs:** the list and the vertex list as struct inputs built by the
  test (a list of one cell and of 2 x 2 x 2 cells; two to six triangles;
  vertices of small whole numbers), not random bytes: random lists stop
  at the first index. `CollisionList::parse` is checked against real
  models in a ROM test (I9): every model with a collision section.
- **C8, C13, C15:** segments and spheres drawn around the triangles;
  specials: an end exactly on a triangle's plane (not a crossing), a
  crossing exactly on an edge and on a corner (accepted), a start
  behind a two-sided triangle; the sphere's plane distance at `radius -
  0.5` exactly and one float step to each side; a corner at exactly the
  radius (not touching). The sweep's radius and the triangles fixed in a
  file of its own so that the bisection meets both branches.
- **C11's heap:** `setup = ["func_800AB980"]` gives the original its
  first block (15 candidates); the cases stay at 15 candidates or fewer.
  **Not expressible today:** a sweep with more candidates makes the
  original allocate a second block, which the harness compares byte by
  byte with the candidate's allocations; the port allocates nothing. A
  harness feature "a served block that is not compared" would lift the
  limit: reported, not designed around. Until then more than 15
  candidates are covered by a unit test of F13 alone.
- **C9, C14:** the matrix stack runs (`allow`); its state words belong
  to the specification.
- **C17:** `found` as a buffer of `limit` triangles behind a cursor; the
  original's cursor word is compared (it advances by 18 bytes per
  triangle); the adapter writes the appended triangles and moves the
  cursor.
- **Stops:** one entry each with `traps = "float_to_int"` for C1 (the
  second axis), C3a, C8 (an end beyond the 32-bit range: nothing is
  written), C17.
- **Unit tests only:** the cap of 100 cells and of 64 seen triangles;
  F13 beyond 15 candidates; the order of hits at equal distance.

## 10. Considered and rejected

- **The queries as methods on `Spatial` with the lists fetched inside:**
  they would borrow the world's assets and write the world's `last_hit`
  at once; pure functions with `&mut LastHit` have no borrow problem and
  no stubs.
- **The last hit returned with the triangle** (`(TriangleHit,
  LastHit)`): it is state three other modules read later through
  getters (4b's `last_hit_vertices`, `last_hit_colours`).
- **`to` and `normal` returned:** 4b fixes them as in-out (the map's
  providers pass them on); inside F10 the end is read again after it is
  written.
- **The chunk list kept as blocks:** D-20; nothing reads the blocks
  between queries.
- **A context struct `CollisionQuery` of globals** (the mapping's note):
  the globals are scratch; only the last hit is state.
- **One function for the sweep's sphere test and the sphere query:**
  they differ in the determinant's guard, in where the normal's sum
  goes and in the half unit added to the sweep's gather radius; the
  shared parts are H4 and H6.
- **A typed `SurfaceKind` in the triangle:** 4b's T11; the material
  bits are group 2's.

## 11. Open questions

Q-4b1-5 (C4), Q-4b1-6 (C7), Q-4b1-10 (the list's home), Q-4b1-16 (the
chunk list's mapping) of `manager.md` §0.3. None of its own.

## 12. Checks

- [x] The C of all 24 functions was read in full; each appears once.
- [x] The contract table is complete (C16 stands for the helpers).
- [x] Thresholds: §9's specials for every comparison of C8, C12, C15.
- [x] Pointers into tables: `TriangleHit` (O14); the cells as indices.
- [x] Flags: `SurfaceFlags` (O2, R-bit).
- [x] `&mut` outputs: `to` and `normal` (4b, O6/D7), `last_hit` (the
      caller's copy of state), `found` (the caller's list), X1 with its
      stopping input.
- [x] No duplicate type: grepped for `Collision`, `Triangle`, `Sweep`;
      `VertexList`, `N64Vertex`, `MatrixStack` used.
- [x] Every function over 80 lines has its helpers; eight parameters at
      most are avoided by `ModelGeometry` and `PlacedModel` (F15 and F16
      have eight with the world or the last hit: one context struct
      more would hide the query's own arguments; kept, preferred).
- [x] Repeated blocks: H4, H6, H8, with O7 checked in §2.
- [x] No value of initialised data (the float literals are the code's).
- [x] The declarations compile.
- [ ] Not checked: whether a zero determinant can reach F10 or F17 in
      the game (the console would stop on the invalid product; the port
      yields a not-a-number and no hit: an assumption [A], to be
      reported if a mismatch shows it); the sections' leaf's use of F19
      and F20.
