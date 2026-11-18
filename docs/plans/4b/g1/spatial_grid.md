# Plan: `bt_game_core::world::spatial`, the cube grid (from `core2/1E96E60.c`, `core2/1EAC200.c`, `core2/1EC4CC0.c`; decomp `dd255b2`)

Read `manager.md` §0 first. The module's other units are
`spatial_collision_list.md`, `spatial_map.md` and `spatial_zones.md`.

## 1. Summary

The unit holds the state of `world::spatial` and its state trait, and
ports the cube grid: the conversion of a position to a cube, the lookup
of a cube by coordinates and by id (with the outside cube for everything
beyond the grid), the lists of cubes around a position, the grid's shape
for its leaves and for the scene's culling, and the thin steps into the
leaf `cube_grid`. It also ports the node counts per grid layer (which let
the prop search skip empty layers) and the nearest-prop search, a small
state machine that the leaf `prop_search` starts, feeds cube by cube and
reads.

The shape: the grid's functions are methods on `CubeGrid`; a cube is a
`CubeRef` (its id), never a pointer; the neighbourhood queries return
lists, except the one whose static list the trigger walk reads while
handlers run (state, Q-4b1-8). The search's state is generic over the
world, since it holds a filter function of the game (4b §3.4), which
makes `Spatial<W>` generic.

## 2. Contract (ids C…)

`inv` is `inverse_cube_size`. "getter" rows have no calls, stops or wraps.

| Id | Original (callers) | Reads / writes | Calls, in order | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `func_800BD570`, `func_800BD5DC` (lifecycle) | – | `build_cube_grid`; `free_cube_grid_storage` | none | – | none | – | the grid's address is the stub's argument | – |
| C2 | `func_800BD594` (1: the draw pass) | – | `map_has(DRAWS_ALL_ACTORS)`; then `fill_draw_lists_with_actors(list)` or `collect_visible_cubes()` | none | – | none | both answers | – | – |
| C3 | `func_800BD600` (the tidy) | – | – | – | – | – | – | – | dropped (defragmentation) |
| C4 | `func_800BD64C` (3: the culling, the prop search twice) | r `inv`, `min`, `max` | – | **the conversion of each axis; the axes before it are stored** (X1) | – | none | coordinates below 0 (one less), at and beyond the grid's ends; a product beyond the 32-bit range | – | – |
| C5 | `func_800BD708` (3: the cube queries of the collision) | r `inv`, `min`, `max` | – | the conversion of each corner of each axis; earlier corners are stored (Q-4b1-5) | – | none | points in either order per axis; margin 0 and large; negative bounds | – | – |
| C6 | `func_800BD860` (none) | r `min`, `strides` | – | the divisions by the two strides (Q-4b1-6: not 0) | – | 32-bit products and sums | ids of the array | the cube's address for the id | – |
| C7 | `func_800BD948`, `func_800BDB9C`, `func_800BDC44` (stage F: 1, 3, 5 and the collision) | – | – | none | every negative id is the outside cube | none | ids -1, -2, 0, the last | address for id; +0x34 of the grid for the outside cube | – |
| C8 | `func_800BD97C` (2: stage F, C10) | r `inv`, `min`, `max`, `strides` | `subtract_int` (runs) | the three conversions, before any result | – | the id's sum of products in 32 bits | as C4, and outside the grid on each side (-1) | – | – |
| C9 | `func_800BDAD4` (7: the collision, the prop search) | r `min`, `max`, `strides` | – | none | – | the id's sum in 32 bits | each axis below, inside, above | – | – |
| C10 | `func_800BDBC4` (4: stage F, the props), `func_800BDBEC` (none) | as C8 | C8, C7b | C8's; `func_800BDBEC`'s three truncations before it | [D] K&R: the position passes through | none | as C8 | – | – |
| C11 | `func_800BDC50`, `func_800BDC5C` (none; 4) | r `cube_count`, `cube_size` | getter | none | the halfword sign-extended | none | – | – | – |
| C12 | `func_800BDC68`, `func_800BDC90` (lifecycle's set-up reader) | – | `read_cube_section(setup)`; `read_cube_extra_section(setup)` | none | – | none | – | the reader as a reference | – |
| C13 | `func_800BDCB8`, `func_800BDCDC`, `func_800BDD00` (the framework's set-up) | – | `spawn_actors_in_cubes`; `finish_cubes`; `collect_zones_in_cubes` | none | – | none | – | – | – |
| C14 | `func_800BDD24` (2: the triggers, the prop search) | r the grid, the cubes' node ranges; w `nearby_node_cubes` | – (`node_count` runs) | the three conversions of H2, before any store | – | the cube ids' sums in 32 bits | the centre inside the grid (the fast order), on a face, an edge, a corner, outside (the checked order) | the list and its terminator into `D_80128458` | – |
| C15 | `func_800BE09C` (2: C16) | r the grid, the cubes' prop ranges | – (`prop_count` runs) | as C14 | – | as C14 | as C14 | the caller's list | – |
| C16 | `func_800BE3F8` (9: framework, kit, physics), `func_800BE444` (7: collision, camera, kit) | as C15, `outside` | `float_to_int` (runs), C15 | `float_to_int`'s three conversions, then C15's, before any store | – | none | as C14; the outside cube with and without props | the list and its terminator into `D_801284C8` / `D_80128538` (scratch of the port: the adapter writes them) | – |
| C17 | `func_800BE4C4` (3: the props) | – | – | – | – | – | – | – | dropped (4b §5.4: an index needs no re-pointing; 4a group 2's X10) |
| C18 | `func_800BE52C`, `func_800BE554`, `func_800BE58C` (6; 4; 1) | r the grid's shape | – | none | – | none | – | – | – |
| C19 | `func_800BE5C4` (5: the props) | r/w `plain_nodes`, `outside_plain_nodes` | – | none | – | none | the outside cube and cubes of the array | the byte's address | – |
| C20 | `func_800D2CD0` (lifecycle) | r the grid, the node ranges; w `layer_node_counts`, `layer_count` | – (the props' two readers run) | none | – | each layer's sum is a halfword | grids of one and several layers; a layer without nodes | the counts as a heap block (I11) | – |
| C21 | `func_800D2E4C`, `func_800D2E90` (lifecycle; 2: the prop search) | r/w the counts | – | none | – | none | layer -1, 0, the last, one beyond | the freed block | – |
| C22 | `func_800D2EE4` (the tidy) | – | – | – | – | – | – | – | dropped (defragmentation) |
| C23 | `func_800EB860`, `func_800EB874` (3 TUs: combat, two of wave 5) | w `search.filter`, `filter_argument` | – | none | the two words as they come | none | a filter and none | the filter as a callback (I19) | – |
| C24 | `func_800EB880` (1: the prop search) | w `search` (the origin, the squared radius, the kind, nothing found) | – | none | the kind as it comes | `radius * radius` in 32 bits, unsigned | radius 0, 1, 46,340, 46,341 (the square turns negative as a signed word), 65,536 (the square is 0) | – | – |
| C25 | `func_800EB8C0` (1: the prop search, per cube) | r `search`, the cube's two ranges, the props, the nodes; w `search.best_distance_squared`, `best` | per nearer node of a node search: the filter (if set) | none | a kind other than 1, 2, 3 finds nothing | the differences, squares and sums in 32 bits | each kind; props at the best distance (not taken) and one unit nearer; markers' props (passed over); filter absent, refusing, accepting | the found prop: the cube's and the prop's address, the kind's number | – |
| C26 | `func_800EBB30` (1: the prop search) | r `search.best` | – | none | – | none | nothing found and each kind | the three words | – |

**Exception X1 (C4, O6).** `clamped_coordinates` writes its result
through `&mut IntVec3`: the original converts, clamps and stores axis by
axis into the caller's array, and the conversion of the next axis can
stop. Stopping input (O9): a position whose x is in range and whose y
times `inv` lies beyond the 32-bit range (the x of the caller's array is
then written, y and z are not). 4b fixes C5's form as a returned pair;
Q-4b1-5 asks for the same exception there.

## 3. State (ids T…)

| Original | Class | Becomes |
|---|---|---|
| `D_80128410` (0x48 bytes, five views), `D_80128454` | game state | `Spatial::grid: CubeGrid` (4b T10) |
| `D_80128458` (28 words) | state (Q-4b1-8; 4b says scratch) | `Spatial::nearby_node_cubes: Vec<CubeRef>` (at most 27; the terminator is the list's end) |
| `D_801284C8`, `D_80128538` (28 and 29 words) | scratch (4b; [A]: the callers of `cubes_around` and `cubes_around_and_outside` are other groups', which check that no query runs inside their walks) | the returned `Vec` |
| `D_8012B360` (a pointer and a count) | game state | `Spatial::layer_node_counts`, `layer_count` |
| `D_80132EA0` (0x28 bytes) | game state with a function stored at run time | `Spatial::search: NearestPropSearch<W>` (T9); R-hook's second row |
| the grid's heap blocks | owned `Vec`s (D-20); `func_800BD600`, `func_800D2EE4` dropped | – |

`Spatial<W>` also holds `zones` (`spatial_zones.md`) and `last_hit`
(`spatial_collision_list.md`); the port adds `bounds_margins`
(`spatial_map.md` T3) as a field.

## 4. and 5. Types and functions (ids T…, F…, H…)

The compiled declarations (`workers/p4b/g1/src/spatial_grid.rs`):

```rust
//! `world::spatial`, unit "the cube grid" (plan `spatial_grid.md`): the
//! module's state and state trait, `GridWorld`, the grid's 30 functions of
//! `core2/1E96E60.c`, the node counts per grid layer (`core2/1EAC200.c`),
//! the nearest-prop search (`core2/1EC4CC0.c`). Port files:
//! `world/spatial.rs` (S3, F1, F2, T1), `world/spatial/grid.rs` (T2-T5,
//! F3-F30), `world/spatial/layer_counts.rs` (F31-F33),
//! `world/spatial/nearest_prop.rs` (T6-T9, F34-F38).

use bt_core::collections::RunHandle;
use bt_core::math::vec3::{IntVec3, Vec3};
use bt_render::gfx::display_list::DisplayList;

use crate::manager::ManagerWorld;
use crate::scene_map::SceneWorld;
use crate::spatial_collision_list::LastHit;
use crate::spatial_zones::ZoneBounds;
use crate::standins::*;

// ---------------------------------------------------------------- ids and records (4b T8-T10) [fixed]

/// T1 [fixed, 4b T8]. A cube of the grid by its id. [O4]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct CubeRef(pub i32);

impl CubeRef {
    /// The cube for what lies outside the grid (id -1).
    pub const OUTSIDE: Self = Self(-1);

    /// F9 [fixed, 4b]. The cube of an id; every negative id is the outside cube.
    #[doc(alias = "func_800BDB9C")]
    pub fn from_id(id: i32) -> Self { todo!() }

    /// F7 [fixed, 4b]. The id: -1 for the outside cube.
    #[doc(alias = "func_800BD948")]
    pub fn id(self) -> i32 { todo!() }
}

/// T2 [fixed, 4b T9]. A cube (8 bytes).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Cube {
    /// +0x00.
    pub nodes: RunHandle,
    /// +0x04.
    pub props: RunHandle,
}

/// T3 [fixed, 4b T10]. The cube grid (`D_80128410`, 0x48 bytes, and its two arrays).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CubeGrid {
    /// +0x00: x fastest, then y, then z.
    pub cubes: Option<Vec<Cube>>,
    /// +0x04, +0x10: the lowest and highest cube coordinates.
    pub min: IntVec3,
    pub max: IntVec3,
    /// +0x1C: the strides of y and of z, in cubes.
    pub strides: [i32; 2],
    /// +0x24.
    pub cube_count: i32,
    /// +0x28.
    pub dimensions: IntVec3,
    /// +0x34.
    pub outside: Cube,
    /// +0x3C.
    pub cube_size: i16,
    /// +0x3E.
    pub outside_plain_nodes: u8,
    /// +0x40.
    pub inverse_cube_size: f32,
    /// +0x44 (`D_80128454`).
    pub plain_nodes: Vec<u8>,
}

/// T4 [fixed]. The grid's shape, as the culling and the leaves read it (copies; state, not a call).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GridLayout {
    pub min: IntVec3,
    pub max: IntVec3,
    pub dimensions: IntVec3,
    pub strides: [i32; 2],
    pub cube_count: i32,
}

/// T5 [P4-04: Q-4dL7-6]: the reader of a map's set-up file is
/// `bt_assets::level::stream::Reader` (`&mut Reader`; `MapSetupRef` dropped).
pub use bt_assets::level::stream::Reader;

// ---------------------------------------------------------------- state

/// S3 [fixed, 4b; generic by the search's filter, 4b §3.4]. The state of `world::spatial`.
pub struct Spatial<W> {
    /// `D_80128410`, `D_80128454`.
    pub grid: CubeGrid,
    /// `D_80128458`: the cubes the last node-neighbourhood query found
    /// (at most 27). State, not scratch: the trigger walk reads it while a
    /// handler may ask again [O8; Q-4b1-8].
    pub nearby_node_cubes: Vec<CubeRef>,
    /// `D_8012B360`: per grid layer (y), the number of node props; `None` outside a map.
    pub layer_node_counts: Option<Vec<i16>>,
    /// `D_8012B364`: the number of layers the counts were made for (kept apart from the vector: the free clears both, the test reads this).
    pub layer_count: i32,
    /// `D_80132EA0`.
    pub search: NearestPropSearch<W>,
    /// `D_8012AE80`, `D_8012AF60`.
    pub zones: ZoneBounds,
    /// `D_80127938`, `D_8012795C`.
    pub last_hit: LastHit,
}

impl<W> Default for Spatial<W> {
    fn default() -> Self { todo!() }
}

/// F1 [fixed, 4b; `Sized` since the state holds a hook of the world].
pub trait SpatialState: Sized {
    fn spatial(&self) -> &Spatial<Self>;
    fn spatial_mut(&mut self) -> &mut Spatial<Self>;
}

/// F2 [fixed: 4b's F22, the grid's part (Q-4b-4), and 4d's F12; the rest
/// added by R-up]. What the rest of the core asks of the cube grid, the
/// prop search and their leaves.
pub trait GridWorld: Sized {
    // NEW [P4-04: Q-4dL7-8, Q-4dL7-56; R-up, names (P) until P4-16's list]:
    // L7 `prop_search`'s functions that 4c, 4d and wave 5 call.
    /// `_gccubesearch_entrypoint_15` (L7 F5).
    fn prop_with_id_and_value_nearby(&mut self, id: i32, value: u32, position: &Vec3) -> Option<NodePropRef>;
    /// `_gccubesearch_entrypoint_7`, `_9` (L7 F14, F16).
    fn props_with_ids(&mut self, ids: &[i32], found: &mut Vec<NodePropRef>, max: i32) -> i32;
    fn props_with_id(&mut self, id: i32, found: &mut Vec<NodePropRef>, max: i32) -> i32;
    /// `_gccubesearch_entrypoint_10` (L7 F17).
    fn count_props_with_id_below(&mut self, id: i32, limit: u32) -> i32;
    /// `_gccubesearch_entrypoint_12`, `_13` (L7 F20, F21).
    fn nearest_prop_position_by_id(&mut self, id: i32, reference: &Vec3) -> Option<Vec3>;
    fn nearest_prop_position_by_id_flat(&mut self, id: i32, reference: &Vec3) -> Option<Vec3>;
    /// `_gccubesearch_entrypoint_16`, `_17` (L7 F22, F23).
    fn nearest_prop(&mut self, origin: &IntVec3, kind: SearchKind, radius: u32) -> Option<FoundProp>;
    fn prop_with_value(&mut self, value: u32) -> Option<(NodePropRef, CubeRef)>;
    /// NEW [P2-36: Q-4dT1-7, Q-4dT3-6; R-up]: `func_801013A8` (deferred by
    /// stage F to `world::spatial`): sends a message to the props near a
    /// point; T3's name and signature, used by T1, S5 and the clockwork.
    fn send_message_around(&mut self, position: &Vec3, message: Message, argument: i32) -> i32;
    // 4b F22, the cube grid
    /// `func_800BD948` (committed).
    fn cube_id(&mut self, cube: CubeRef) -> i32;
    /// `func_800BDB9C` (committed).
    fn cube_by_id(&mut self, id: i32) -> CubeRef;
    /// `func_800BDBC4` (committed).
    fn cube_at(&mut self, position: &IntVec3) -> CubeRef;
    /// `func_800BD97C` (committed).
    fn cube_id_at(&mut self, position: &IntVec3) -> i32;
    /// `func_800BDC44` (committed).
    fn outside_cube(&mut self) -> CubeRef;
    /// `func_800BDC5C`.
    fn cube_size(&mut self) -> i32;
    /// `func_800BDAD4`.
    fn cube_at_coordinates(&mut self, coordinates: &IntVec3) -> CubeRef;
    /// `func_800BD708` (Q-4b1-5).
    fn cube_range(&mut self, from: &Vec3, to: &Vec3, margin: f32) -> (IntVec3, IntVec3);
    /// `func_800BE3F8`.
    fn cubes_around(&mut self, position: &Vec3) -> Vec<CubeRef>;
    /// `func_800BE444`.
    fn cubes_around_and_outside(&mut self, position: &Vec3) -> Vec<CubeRef>;
    /// The cube's halfwords: state, not a call.
    fn node_range(&self, cube: CubeRef) -> RunHandle;
    fn node_range_mut(&mut self, cube: CubeRef) -> &mut RunHandle;
    fn prop_range(&self, cube: CubeRef) -> RunHandle;
    fn prop_range_mut(&mut self, cube: CubeRef) -> &mut RunHandle;
    /// `func_800BE5C4`.
    fn plain_node_count_mut(&mut self, cube: CubeRef) -> &mut u8;
    /// `func_800BDD00`, `func_800BDCB8`, `func_800BDCDC`.
    fn register_cube_zones(&mut self);
    fn spawn_placed_actors(&mut self);
    fn finish_cube_setup(&mut self);
    // 4b F22 and 4d F12, the prop search (the leaf `prop_search`): the methods group 1 calls
    /// `_gccubesearch_entrypoint_14`.
    fn first_prop_with_id(&mut self, id: i32, near: Option<&IntVec3>) -> Option<NodePropRef>;
    /// `_gccubesearch_entrypoint_3`.
    fn prop_position_by_id_float(&mut self, id: i32) -> Option<Vec3>;
    // the root's functions that other modules call (R-up)
    /// `func_800BD570`, `func_800BD5DC`.
    fn init_cube_grid(&mut self);
    fn free_cube_grid(&mut self);
    /// `func_800BD594`.
    fn fill_draw_lists(&mut self, list: &mut DisplayList);
    /// `func_800BDC68`, `func_800BDC90`.
    fn read_cubes(&mut self, setup: &mut Reader);
    fn read_cube_extras(&mut self, setup: &mut Reader);
    /// `func_800BD64C`.
    fn clamped_cube_coordinates(&mut self, coordinates: &mut IntVec3, position: &Vec3);
    /// `func_800BDD24`: fills the state's list; the number of cubes found.
    fn find_cubes_with_nodes_around(&mut self, position: &IntVec3) -> usize;
    /// `func_800BE52C`, `func_800BE554`, `func_800BE58C`: state, not calls.
    fn grid_layout(&self) -> GridLayout;
    /// `D_80128458`: state, not a call.
    fn nearby_node_cube(&self, index: usize) -> Option<CubeRef>;
    /// `func_800D2CD0`, `func_800D2E4C`, `func_800D2E90`.
    fn count_layer_nodes(&mut self);
    fn free_layer_counts(&mut self);
    fn layer_has_nodes(&mut self, layer: i32) -> bool;
    /// `func_800EB860`, `func_800EB874`.
    fn set_prop_filter(&mut self, filter: Option<PropFilter<Self>>, argument: i32);
    fn clear_prop_filter(&mut self);
    /// `func_800EB880`, `func_800EB8C0`, `func_800EBB30`.
    fn begin_nearest_prop_search(&mut self, origin: &IntVec3, kind: SearchKind, radius: u32);
    fn consider_cube_for_search(&mut self, cube: CubeRef);
    fn nearest_prop_found(&mut self) -> Option<FoundProp>;
    // the leaf `cube_grid`'s functions the root calls (R-leaf; named here by R-up; Q-4b1-9)
    /// `_gccubeDll_entrypoint_1`, `_2`.
    fn build_cube_grid(&mut self);
    fn free_cube_grid_storage(&mut self);
    /// `_gccubeDll_entrypoint_3`, `_4`.
    fn read_cube_section(&mut self, setup: &mut Reader);
    fn read_cube_extra_section(&mut self, setup: &mut Reader);
    /// `_gccubeDll_entrypoint_0`, `_5`, `_6`.
    fn spawn_actors_in_cubes(&mut self);
    fn finish_cubes(&mut self);
    fn collect_zones_in_cubes(&mut self);
}

// ---------------------------------------------------------------- the grid (F3-F30)

impl CubeGrid {
    /// A cube's two ranges (4b's pattern, case 4).
    pub fn cube(&self, cube: CubeRef) -> &Cube { todo!() }
    pub fn cube_mut(&mut self, cube: CubeRef) -> &mut Cube { todo!() }

    /// F4 [fixed; O6 exception X1]. The cube coordinates of a position,
    /// clamped to the grid; one less than the quotient for a negative
    /// coordinate. Each axis is stored before the next is converted.
    #[doc(alias = "func_800BD64C")]
    pub fn clamped_coordinates(&self, coordinates: &mut IntVec3, position: &Vec3) { todo!() }

    /// F5 [fixed, 4b; Q-4b1-5]. The lowest and highest cube coordinates of
    /// the box around both points grown by the margin; the low corner
    /// clamped from below, the high corner from above only, as the original.
    #[doc(alias = "func_800BD708")]
    pub fn cube_range(&self, from: &Vec3, to: &Vec3, margin: f32) -> (IntVec3, IntVec3) { todo!() }

    /// F6 [fixed]. The cube coordinates of a cube of the array (not the
    /// outside cube). No caller in the game (decomp `dd255b2`).
    #[doc(alias = "func_800BD860")]
    pub fn coordinates_of(&self, cube: CubeRef) -> IntVec3 { todo!() }

    /// F8 [fixed, 4b]. The id of the cube a whole-unit position lies in; -1 outside the grid.
    #[doc(alias = "func_800BD97C")]
    pub fn cube_id_at(&self, position: &IntVec3) -> i32 { todo!() }

    /// F10 [fixed, 4b]. The cube of cube coordinates; the outside cube beyond the grid.
    #[doc(alias = "func_800BDAD4")]
    pub fn cube_at_coordinates(&self, coordinates: &IntVec3) -> CubeRef { todo!() }

    /// F11 [fixed, 4b]. The cube of a whole-unit position. [D]: K&R, the position passes through.
    #[doc(alias = "func_800BDBC4")]
    pub fn cube_at(&self, position: &IntVec3) -> CubeRef { todo!() }

    /// F12 [fixed]. The cube of a position, each coordinate truncated. No caller in the game (decomp `dd255b2`).
    #[doc(alias = "func_800BDBEC")]
    pub fn cube_at_point(&self, position: &Vec3) -> CubeRef { todo!() }

    /// F13 [fixed, 4b]. The outside cube.
    #[doc(alias = "func_800BDC44")]
    pub fn outside_cube(&self) -> CubeRef { todo!() }

    /// F14 [fixed]. The number of cubes. No caller in the game (decomp `dd255b2`).
    #[doc(alias = "func_800BDC50")]
    pub fn cube_count(&self) -> i32 { todo!() }

    /// F15 [fixed, 4b]. The cube's edge in units.
    #[doc(alias = "func_800BDC5C")]
    pub fn cube_size(&self) -> i32 { todo!() }

    /// F22 [fixed]. The cubes with props among the 27 around a whole-unit
    /// position, in the order of §7 (it differs between the grid's inside
    /// and its edge). The original fills the caller's list and returns the count.
    #[doc(alias = "func_800BE09C")]
    pub fn cubes_with_props_around(&self, position: &IntVec3) -> Vec<CubeRef> { todo!() }

    /// F23 [fixed, 4b]. As F22 for a position of floats (converted first: it can stop).
    #[doc(alias = "func_800BE3F8")]
    pub fn cubes_around(&self, position: &Vec3) -> Vec<CubeRef> { todo!() }

    /// F24 [fixed, 4b]. As F23, then the outside cube if it has props.
    #[doc(alias = "func_800BE444")]
    pub fn cubes_around_and_outside(&self, position: &Vec3) -> Vec<CubeRef> { todo!() }

    /// F26 [fixed]. Every cube of the array, by ascending id (the
    /// original hands out the array's start and end).
    #[doc(alias = "func_800BE52C")]
    pub fn all_cubes(&self) -> impl Iterator<Item = CubeRef> + use<> { (0..0).map(CubeRef) }

    /// F27 [fixed]. The lowest and the highest cube coordinates. K&R: the prop search passes a third argument it does not take.
    #[doc(alias = "func_800BE554")]
    pub fn coordinate_bounds(&self) -> (IntVec3, IntVec3) { todo!() }

    /// F28 [fixed]. The dimensions and the two strides.
    #[doc(alias = "func_800BE58C")]
    pub fn dimensions_and_strides(&self) -> (IntVec3, [i32; 2]) { todo!() }

    /// F29 [fixed, 4b]. A cube's count of plain node props.
    #[doc(alias = "func_800BE5C4")]
    pub fn plain_node_count_mut(&mut self, cube: CubeRef) -> &mut u8 { todo!() }

    /// H1 [preferred]. The cubes of the 27 around a centre (grid-relative
    /// cube coordinates) for which `wanted` holds, in the original's order.
    fn neighbours(&self, centre: &IntVec3, wanted: impl Fn(&Cube) -> bool) -> Vec<CubeRef> { todo!() }

    /// H2 [preferred]. The centre of a neighbourhood query: per axis the
    /// position times the inverse cube size, truncated, less the grid's
    /// lowest coordinate (no step down for negative coordinates, unlike F8).
    fn neighbourhood_centre(&self, position: &IntVec3) -> IntVec3 { todo!() }
}

impl<W> Spatial<W> {
    /// F21 [fixed; O8]. Finds the cubes with node props among the 27
    /// around a whole-unit position, stores them in `nearby_node_cubes`
    /// (replacing the last query's) and returns their number.
    #[doc(alias = "func_800BDD24")]
    pub fn find_cubes_with_nodes_around(&mut self, position: &IntVec3) -> usize { todo!() }
}

/// F3 [fixed]. Builds the grid for the map (the leaf's step).
#[doc(alias = "func_800BD570")]
pub fn init_cube_grid<W: GridWorld>(world: &mut W) { todo!() }

/// F16 [fixed]. Fills the frame's draw lists: on a map that draws all
/// actors through the framework's fill, else through the scene's walk
/// over the visible cubes. [D]: `int` without a result.
#[doc(alias = "func_800BD594")]
pub fn fill_draw_lists<W: ManagerWorld + FrameworkWorld + SceneWorld>(world: &mut W, list: &mut DisplayList) { todo!() }

/// F17 [fixed]. Frees the grid (the leaf's step).
#[doc(alias = "func_800BD5DC")]
pub fn free_cube_grid<W: GridWorld>(world: &mut W) { todo!() }

/// F18 [fixed]. Reads the cubes' section of the set-up file (the leaf's step).
#[doc(alias = "func_800BDC68")]
pub fn read_cubes<W: GridWorld>(world: &mut W, setup: &mut Reader) { todo!() }

/// F19 [fixed]. Reads the cubes' second section (the leaf's step). [D]: `int` without a result.
#[doc(alias = "func_800BDC90")]
pub fn read_cube_extras<W: GridWorld>(world: &mut W, setup: &mut Reader) { todo!() }

/// F20 [fixed, 4b]. The leaf's three steps over the grid.
#[doc(alias = "func_800BDCB8")]
pub fn spawn_placed_actors<W: GridWorld>(world: &mut W) { todo!() }
#[doc(alias = "func_800BDCDC")]
pub fn finish_cube_setup<W: GridWorld>(world: &mut W) { todo!() }
#[doc(alias = "func_800BDD00")]
pub fn register_cube_zones<W: GridWorld>(world: &mut W) { todo!() }

// ---------------------------------------------------------------- node counts per layer (F31-F33)

/// F31 [fixed]. Counts the node props of every grid layer (y): a zeroed
/// count per layer, then every cube in the order y, x, z.
#[doc(alias = "func_800D2CD0")]
pub fn count_layer_nodes<W: SpatialState + PropsAccess>(world: &mut W) { todo!() }

impl<W> Spatial<W> {
    /// F32 [fixed]. Frees the counts; the layer count becomes 0. [D]: `int` without a result.
    #[doc(alias = "func_800D2E4C")]
    pub fn free_layer_counts(&mut self) { todo!() }

    /// F33 [fixed]. Whether a layer has node props; `false` outside 0..layer_count.
    #[doc(alias = "func_800D2E90")]
    pub fn layer_has_nodes(&self, layer: i32) -> bool { todo!() }
}

// ---------------------------------------------------------------- the nearest-prop search (T6-T9, F34-F38)

/// T6 [fixed]. What a nearest-prop search looks for (`D_80132EA0` +0x10):
/// the starter stores what it gets, the cube step compares. [O2]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct SearchKind(pub i32);

impl SearchKind {
    /// A cube prop that is neither a marker's nor a model: a sprite.
    pub const SPRITE: Self = Self(1);
    /// A cube prop that is a model.
    pub const MODEL: Self = Self(2);
    /// A node prop, which the filter may refuse.
    pub const NODE: Self = Self(3);
}

/// T7 [fixed, R-hook]. The filter of a node search: the node and the argument the setter got.
pub type PropFilter<W> = fn(&mut W, NodePropRef, i32) -> bool;

/// T8 [fixed; O14]. The nearest prop so far (`D_80132EA0` +0x14, +0x18,
/// +0x1C: the cube, the prop and its kind are written together and
/// cleared together).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FoundProp {
    Sprite { cube: CubeRef, prop: CubePropRef },
    Model { cube: CubeRef, prop: CubePropRef },
    Node { cube: CubeRef, node: NodePropRef },
}

/// T9 [fixed]. The nearest-prop search (`D_80132EA0`, 0x28 bytes).
pub struct NearestPropSearch<W> {
    /// +0x00.
    pub origin: IntVec3,
    /// +0x0C: starts as the radius squared (wrapped to 32 bits); compared as a signed word.
    pub best_distance_squared: i32,
    /// +0x10.
    pub kind: SearchKind,
    /// +0x14..+0x1F.
    pub best: Option<FoundProp>,
    /// +0x20.
    pub filter: Option<PropFilter<W>>,
    /// +0x24: stays when the filter is cleared [O3].
    pub filter_argument: i32,
}

impl<W> Default for NearestPropSearch<W> {
    fn default() -> Self { todo!() }
}

impl<W> NearestPropSearch<W> {
    /// F34 [fixed]. Stores the filter and its argument, as they come.
    #[doc(alias = "func_800EB860")]
    pub fn set_filter(&mut self, filter: Option<PropFilter<W>>, argument: i32) { todo!() }

    /// F35 [fixed]. Clears the filter; the argument stays.
    #[doc(alias = "func_800EB874")]
    pub fn clear_filter(&mut self) { todo!() }

    /// F36 [fixed]. Starts a search: the origin, the squared radius, the kind; nothing found. [D]: `int` without a result.
    #[doc(alias = "func_800EB880")]
    pub fn begin(&mut self, origin: &IntVec3, kind: SearchKind, radius: u32) { todo!() }

    /// F38 [fixed; O6: one value for the original's result and two outputs]. The nearest prop found.
    #[doc(alias = "func_800EBB30")]
    pub fn found(&self) -> Option<FoundProp> { todo!() }
}

/// F37 [fixed]. Lets a cube's props take part in the search: for the
/// sprite and model kinds the cube's props that are no markers and of the
/// kind; for the node kind its node props, each nearer one offered to the
/// filter. A prop is taken when it is strictly nearer than the best so far.
#[doc(alias = "func_800EB8C0")]
pub fn consider_cube_for_search<W: SpatialState + PropsAccess>(world: &mut W, cube: CubeRef) { todo!() }

/// H3 [preferred]. The squared distance of a prop's position to the
/// search's origin, in wrapping 32-bit arithmetic.
fn distance_squared_to(origin: &IntVec3, position: &bt_core::math::vec3::ShortVec3) -> i32 { todo!() }
```

**The split of 4b's `SpatialWorld` (Q-4b-4), fixed:** `GridWorld` gets
the 24 methods of F22's first two bullets (the cube grid, 18; the prop
search, 6), `GeometryWorld` the 12 of the third (`spatial_map.md`),
`ZoneWorld` the 13 of the fourth (`spatial_zones.md`). Stage F's
committed `SpatialWorld` (five methods) becomes `GridWorld`. The trait as
compiled above leaves out the prop search's methods that group 1 neither
calls nor ports (4b's `node_by_placement`, `node_and_cube_by_placement`,
`props_with_id`, `props_with_ids`, `nearest_prop`; 4d's six further
searches and `highest_prop_value`): they are `GridWorld`'s with the
signatures of 4b §5.2.1 and 4d §5.2.1, but for `nearest_prop`'s result
(Q-4b1-15).
Since 2026-11-18 the trait declares the eight that 4c, 4d and wave 5
call, with L7 `prop_search`'s signatures, (P) until P4-16's list
(P4-04: Q-4dL7-8); `nearest_prop` is the one settled in 4a §15
(P2-141). `send_message_around` (`func_801013A8`, P2-36) is T3's name
and signature, used by T1, S5 and the clockwork; the 4d plans write it
`SpatialWorld::send_message_around`, which is this trait after the split
(Q-4b-4): the method is `GridWorld`'s, in `world::spatial` (part D's
request, 2026-11-18).

Catalogue entries: new `CubeRef`, `Cube` (aliases `GridCell`, `CellBE`,
`CellD31`), `CubeGrid` (origin `D_80128410`; aliases `StructBD708`,
`GridState`, `GridBE`, `GridD31`), `GridLayout`, `Spatial`,
`NearestPropSearch` (origin `D_80132EA0`, alias `SearchEB8C0`),
`SearchKind`, `FoundProp` (`MapSetupRef` dropped: P4-04).

Every function of the mapping, once: the 36 items F3 to F38 (F20 is
three functions, F30 is not used); dropped: `func_800BD600`,
`func_800D2EE4` (defragmentation), `func_800BE4C4` (4b §5.4; if 4a group
2's X10 fails, it is ported as `repoint_all_markers`, a walk of C18's
cubes and the outside cube through 4a's `repoint_markers`).

## 6. The cut

- `world/spatial.rs`: `Spatial`, `SpatialState`, the three service
  traits (`GridWorld` here, `GeometryWorld` and `ZoneWorld` in their
  units' plans), `CubeRef`.
- `world/spatial/grid.rs`: T2 to T5, F3 to F29, F31 to F33 (the layer
  counts are four short functions over the grid; no file of their own).
- `world/spatial/nearest_prop.rs`: T6 to T9, F34 to F38.

`func_800BDD24` and `func_800BE09C` (58 lines each, copies that differ in
the test and in where the result goes) share H1 and H2. No function has
more than 80 lines.

## 7. Idioms

- **The neighbourhood's order (H1), which decides every caller's walk.**
  With the centre strictly inside the grid on all three axes (at least
  one cube from each face) the 27 cubes come with z outermost, then y,
  then x. Otherwise each axis is checked against the grid, and the cubes
  come with **x outermost, then y, then z**. Both orders are the
  original's; one loop with one order is wrong at the edge or inside.
- **H2 differs from F8:** the neighbourhood's centre truncates the
  product without the step down for negative coordinates, and takes the
  grid's lowest coordinate off afterwards.
- **F4, F5:** "one less for a negative value" is applied to the float
  before the conversion (the original adds -1.0 to the product); F5
  clamps the low corner only from below and the high corner only from
  above.
- **F26** replaces the pair "start and end of the array"; every caller
  walks ids 0 to `cube_count - 1`. The count is the grid's field, not
  the `Vec`'s length.
- **F31:** the loops run y outermost, then x, then z; the test "the cube
  has a node range" before the add is kept only if `node_count` can be
  non-zero for a range without a first element (the porter checks
  `RunPool::first_element`; else the add alone is the same).
- **F37:** for the sprite and model kinds the cube's prop count is asked
  before the kind is tested (both are state reads). A node is offered to
  the filter only when it is nearer than the best; the filter is copied
  out of the state before the call and the state is read again after it
  (4b §5.3 step 5). The distance of a taken node is computed a second
  time in the original: the same value.
- **F36:** the squared radius is an unsigned product stored into a word
  that F37 compares as signed.

## 8. Names (ids N…)

| Original | Name |
|---|---|
| `D_80128410` | the **grid**; a cell a **cube**; +0x34 the **outside cube** (4b N7) |
| `func_800BD64C`, `BD708`, `BD860`, `BD97C`, `BDAD4` | `clamped_coordinates`, `cube_range`, `coordinates_of`, `cube_id_at`, `cube_at_coordinates` |
| `func_800BDD24`, `BE09C`, `BE3F8`, `BE444` | `find_cubes_with_nodes_around`, `cubes_with_props_around`, `cubes_around`, `cubes_around_and_outside` |
| `D_8012B360` | the **layer node counts** (a layer is a y level of the grid) |
| `D_80132EA0` | the **nearest-prop search**; its `origin`, `kind`, `best`, `filter` |
| kinds 1, 2, 3 | `SearchKind::{SPRITE, MODEL, NODE}` |
| `gc/cubeDll` entry points 0 to 6 | `spawn_actors_in_cubes`, `build_cube_grid`, `free_cube_grid_storage`, `read_cube_section`, `read_cube_extra_section`, `finish_cubes`, `collect_zones_in_cubes` |

## 9. For the specification and the adapter

- **State:** `D_80128410` as a block of T3's fields with the cube array
  as an object of three to 27 cubes (8 bytes each: two halfword pairs)
  and the plain counts as a byte array; the grid's shape consistent
  (dimensions, strides and count from one draw) in the main entries, and
  free in entries of C7 and C11.
- **C4, C5, C8:** `inv` fixed to one over 500 and 1,000; coordinates on
  both sides of 0 and of each end of the grid; specials: exactly on a
  cube's edge, one unit below. The stopping inputs in entries of their
  own (`traps = "float_to_int"`); for C4 the stop on the second and on
  the third axis.
- **C14 to C16:** a grid of 3 x 3 x 3 with the centre cube as the
  query's cube (the fast order) and a grid of 2 x 2 x 2 (the checked
  order); the ranges' counts 0 and 1 per cube, drawn. The props' readers
  (`func_800E9DC4`, `func_800E9DCC`) run (`allow`).
- **`grid_layout`, `prop_range`, `node_range`** are state for the units
  that call them: the getters they stand for (`func_800BE52C`,
  `func_800BE554`, `func_800BE58C`) run under `allow` in those units'
  specifications.
- **C24, C25:** the radius specials of the table; the kind 0, 1, 2, 3,
  4; a cube with one prop of each sort and one node; the filter a
  callback stub (`"search.filter"`, I19, `nullable`) with `random_bool`.
- **C25's result** is three words: the adapter writes the cube's
  address, the prop's or node's address and the kind for `Some`, three
  zeros for `None`.
- **Unit tests only:** the neighbourhood's two orders against each other
  on the same cubes; `CubeGrid::cube` for the outside cube.

## 10. Considered and rejected

- **`Spatial` without a type parameter, the filter as an enum of one
  registration** (the three callers pass the same function): 4b §3.4
  fixes the filter as a `fn` value in generic state; content may add
  filters (R-8.4).
- **`Option<(PropFilter<W>, i32)>`:** the clear leaves the argument in
  place (O3).
- **`best` as three fields:** they are written together and cleared
  together; one `Option<FoundProp>` (O3's second sentence), the adapter
  derives the three words.
- **`nearby_node_cubes` as a returned `Vec`:** Q-4b1-8.
- **A pointer or `&Cube` handed out:** 4b (O14).
- **`cube_range` with out-parameters:** 4b fixes the pair (Q-4b1-5).
- **One neighbourhood order:** the two differ (R-4.10).
- **`Option<CubeRef>` for "outside":** the outside cube is a cube with
  props (4b T8).
- **The layer counts as a `Vec` alone:** the count word is read by the
  test and cleared apart from the block.

- **`MapSetupRef`, a provisional handle of the set-up file:** L7's reader
  `&mut bt_assets::level::stream::Reader` (P4-04, Q-4dL7-6).

## 11. Open questions

Q-4b1-5, Q-4b1-6, Q-4b1-8, Q-4b1-9, Q-4b1-14, Q-4b1-15 of `manager.md`
§0.3. None of its own.

## 12. Checks

- [x] The C of all 39 functions was read in full; each appears once.
- [x] The contract table is complete.
- [x] Thresholds: the grid's ends (C4, C5, C8, C9), the neighbourhood's
      inside test (C14), "strictly nearer" (C25): specials in §9.
- [x] Pointers into tables: cubes (`CubeRef`), props and nodes (O14).
- [x] Sets and sentinels: `SearchKind` (O2), `CubeRef` (O4), the found
      prop (O3).
- [x] `&mut` outputs: X1 with its stopping input; `plain_node_count_mut`
      (4b: the caller's store).
- [x] No duplicate type: grepped for `Cube`, `Grid`, `Search`; used
      `RunHandle`, `IntVec3`, `float_to_int`, `subtract_int`.
- [x] No function over 80 lines; no signature over seven parameters.
- [x] Repeated blocks: the two neighbourhood walks (H1, H2).
- [x] No value of initialised data.
- [x] The declarations compile.
- [ ] Not checked: whether a caller of `cubes_around` or
      `cubes_around_and_outside` (other groups, wave 5) re-enters the
      query inside its walk; the leaf's meaning of entry points 4 and 5
      (Q-4b1-9); `func_80108EF4` (assembly only: the filter's body).
