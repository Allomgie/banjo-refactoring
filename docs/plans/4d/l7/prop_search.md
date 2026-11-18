# Plan: `bt_game_core::world::spatial::prop_search` (from `gc/cubesearch.c` and `gs/propmarker.c`'s search part; decomp `dd255b2`)

Group-wide questions and the progress note: `lifecycle.md`. This unit:
Q-4dL7-51 to Q-4dL7-56, G-L7-17.

## 1. Summary

The search of the map's node props by marker id ("find the marker of
kind X"), used by about 80 actors, camera modes, the paths and the
player's set-up: the first live marker (kind 6, enabled or with the
second enable bit) with an id in a cube; collections of the markers with
an id or an id list over all cubes or the cubes around a position (at
most a caller's room); the first marker in the cubes around a position,
then anywhere; the nearest marker to a position (whole units, squared);
the nearest marker position by a distance function; counts by value;
the first node prop with a value; the root's nearest-prop search over all
cubes; and the walk over every node prop with a value (the path
loader's). Shape: R-leaf of `world::spatial`, free functions over 4b-1's
grid and 4a's prop store, reached through `GridWorld` (4b's F22, the
interface's F12, 4b-1's names, and R-up additions). No state: ep10's
static buffer of 40 is scratch (O8). This withdraws Q-4dL7-7's demand
`Spatial.search` (see §11).

## 2. Contract (ids C)

"Live marker with the id": `kind == MARKER_KIND && (enabled bit ||
(!enabled bit && the second enable bit, +0x12 bit 0)) && id == node id`
(4a's node prop: kind and enabled in the word +0x04, id +0x08).
"Around a cell": the cell ±1 per axis clamped to the grid's box, x outer,
z inner. "Every layer with nodes": y outer (`layer_has_nodes(y − min.y)`),
then x, then z.

| Id | Original | Reads / writes | Calls | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `gspropmarker_entrypoint_0` (C4, C5) | r the cube's node run | `node_count`, the run | none | the first live marker; none | none | a cube; any id | – | the cube's null test (never null: the outside cube) |
| C2 | `gspropmarker_entrypoint_1` (C14, C15) | w `found` (appended) | as C1 | none | the count; 0 for `max` 0 | none | `ids` ends at −1 (a slice here), `max` ≥ 0 | the id list's terminator | as C1 |
| C3 | `gspropmarker_entrypoint_2` (C18) | w `found` (the positions as floats) | as C1 | none | the count | none | as C2 | – | as C1 |
| C4 | `gccubesearch_entrypoint_14` (C6 to C9; 4b-1's `first_prop_with_id`; the manager, the player's spawn, camera modes) | – | `grid_layout`; with `near`: `clamped_cube_coordinates(near as floats)`, around: `cube_at_coordinates`, C1; then every layer with nodes: C1 | none | the marker; none | none | `near` any | – | the layout call's third argument (junk) [D] |
| C5 | `_15` (npcs, the temple boss) | – | `grid_layout`, `clamped_cube_coordinates(position)`, around: C1 with `value == 0 || value == the prop's value` | none | as C4 | none | – | – | – |
| C6 | `_0` (`first_prop_with_id_near_actor`, interface; ~25 callers) | – | the actor's position truncated per axis, C4 (none: C4 anywhere) | `truncate_to_i32` per axis, before C4 | as C4 | none | an actor or none | the `Actor*`'s +0x04 [D] | – |
| C7 | `_1` (`first_prop_with_id_near`) | – | truncation, C4 | as C6 | as C4 | none | a position | – | – |
| C8 | `_2` (`prop_position_by_id`; C9; the paths' find) | – | C4 anywhere | none | the halfwords as `i32`; none | none | – | – | – |
| C9 | `_3` (`prop_position_by_id_float`, 4b-1; the manager, Dippy) | – | C8, `int_to_float` | none | as C8 | none | – | – | – |
| C10 | `_4` (C12, C13) | a local list of `SEARCH_ROOM` | the position truncated, stored as halfwords (O1); C14 or C15 with room 40; per found: C11 of the differences | as C6 | the first with the least squared length; none | C11 wraps | `ids` | – | – |
| C11 | `func_80800160_gccubesearch` (C10) | – | – | none | `dx² + dy² + dz²` | wrapping `i32` | – | – | – |
| C12 | `_5` (`nearest_prop_with_ids`; shoes, the warp to an exit) | – | C10 over all | as C10 | C10's | – | an id list (Q-4dL7-52) | – | – |
| C13 | `_6` (`nearest_prop_with_ids_nearby`; movement, the player camera, the ice cube, Chuffy) | – | C10 around | as C10 | C10's | – | as C12 | – | – |
| C14 | `_7` (C10, C16; kit `util`) | w `found` | `grid_layout`; per cube in index order C2 with the room left | none | the count | none | as C2 | – | – |
| C15 | `_8` (C10) | w `found` | `float_to_int(position)`; `find_cubes_with_nodes_around`; per listed cube C2 | the float-to-int's | the count | none | as C2 | – | – |
| C16 | `_9` (C17; the framework, the magnet, the spark room, the quicksand baddy, …) | – | C14 with `[id]` | none | C14's | none | `found`, `max` from the caller [D] | – | – |
| C17 | `_10` (link grills, the enlarge platform) | a local list of 40 (the static buffer, O8) | C16 | none | the count of the found (last first) whose value < `limit` (unsigned) | none | – | `B_80800EB0` | – |
| C18 | `_11` (C19) | w `found` | `grid_layout`; per cube C3 | none | the count | none | – | – | – |
| C19 | `func_80800590_gccubesearch` (C20, C21) | – | C18 with room 40; per position `distance(reference, position)` | none | the first with the least distance; none for no marker, and for all distances ≥ `f32::MAX` | none | – | – | the caller's out vector zeroed first (Q-4dL7-53) |
| C20 | `_12` (the battery, the jukebox) | – | C19 with `distance_squared` | none | C19's | none | – | – | [D] the decomp's `void` |
| C21 | `_13` (the climb base, the stone dart gun) | – | C19 with `distance_squared_xz` | none | C19's | none | – | – | as C20 |
| C22 | `_16` (combat, prop lights, the floater) | the root's search state | `begin_nearest_prop_search(origin, kind, radius)`; per cube `consider_cube_for_search`; `nearest_prop_found` | none | the root's answer | none | – | – | – |
| C23 | `_17` (the framework, the path loader, the path script) | – | `grid_layout`; every layer with nodes, per cube's node run: the first with `value == key` | none | the prop and its cube; none (the cube out written none) | none | – | – | – |
| C24 | `_18` (the path loader: `all_node_props`) | – | the find-next over (x outer, y, z inner; per cube its nodes); the props with value 0 are passed over | none | per prop: its value; also the middle 11 bits, the enabled bit and the position, which the loader reads from the prop | none | – | the cursor (Q-4dL7-54) | – |

**Exceptions.** None (O6, O7, O9). The out-parameters become results
(C8, C9, C19 to C21, C23) or `&mut Vec` lists with the original's room.

**[D] forms.**

- C6 takes an actor (its callers pass `Actor*`; asm read: it reads the
  floats at +0x04, +0x08, +0x0C, the actor's position). The decomp's
  "pos[1..3]" is that.
- C16 is K&R: it forwards its caller's second and third arguments to
  C14 (asm read); C14, C15, C16, C17, C12, C13 return their callee's or
  their count in `$v0` though the decomp has no `return` (asm read).
- C10's first argument is an id list (its callers pass the address of a
  −1-terminated list, asm read), not an id.
- C1's and C24's null tests of the cube never fire: `cube_at_coordinates`
  returns the outside cube beyond the grid.

**G rows.**

- **G-L7-17.** C10 stores the truncated position as halfwords; a
  position beyond ±32767 wraps (O1, reproduced); beyond the `i32` range
  the truncation stops (X1). Reproduced; no DEVIATIONS row (the
  stop point is the rule's).

## 3. State (ids T)

None. The scratch list of C17 (`B_80800EB0`) is local (O8: written and
read within the call).

## 4. Types (ids T)

`SEARCH_ROOM` (40, R-4.11: the lists the leaf makes), `MARKER_KIND` (6),
`PropDistance = fn(&Vec3, &Vec3) -> f32` (C19's function argument: the
two `bt_core::math` distances). The search results use 4b-1's
`NodePropRef`, `CubeRef`, `FoundProp`, `SearchKind`. No new state type.

## 5. Functions (ids F)

| Id | Original(s) | Rust item | Kind | Contract | fixed/preferred |
|---|---|---|---|---|---|
| F1 | `gspropmarker_entrypoint_0` | `first_marker_in_cube<W>(world: &W, cube: CubeRef, id: i32) -> Option<NodePropRef>` | ported | C1 | fixed |
| F2 | `gspropmarker_entrypoint_1` | `markers_in_cube<W>(world: &W, cube, ids: &[i32], found: &mut Vec<NodePropRef>, max: i32) -> i32` | ported | C2 | fixed |
| F3 | `gspropmarker_entrypoint_2` | `marker_positions_in_cube<W>(world: &W, cube, id, found: &mut Vec<Vec3>, max) -> i32` | ported | C3 | fixed |
| F4 | `gccubesearch_entrypoint_14` | `first_prop_with_id<W>(world, id, near: Option<&IntVec3>) -> Option<NodePropRef>`; `GridWorld::first_prop_with_id` (4b-1) | ported | C4 | fixed |
| F5 | `_15` | `prop_with_id_and_value_nearby<W>(world, id, value: u32, position: &Vec3) -> Option<NodePropRef>`; R-up on `GridWorld` | ported | C5 | fixed |
| F6 | `_0` | `first_prop_with_id_near_actor<W>(world, id, actor: Option<ActorIndex>)`; interface F12 | ported [D] | C6 | fixed |
| F7 | `_1` | `first_prop_with_id_near<W>(world, id, position: &Vec3)`; interface F12 | ported | C7 | fixed |
| F8 | `_2` | `prop_position_by_id<W>(world, id) -> Option<IntVec3>`; interface F12 | ported | C8 | fixed |
| F9 | `_3` | `prop_position_by_id_float<W>(world, id) -> Option<Vec3>`; interface F12, 4b-1 | ported | C9 | fixed |
| F10 | `_4` | `search_nearest_prop_with_ids<W>(world, ids: &[i32], position: &Vec3, nearby: bool) -> Option<NodePropRef>` | ported [D] | C10 | fixed |
| F11 | `func_80800160_gccubesearch` | `squared_length(dx: i32, dy: i32, dz: i32) -> i32` | ported | C11 | fixed |
| F12 | `_5` | `nearest_prop_with_ids<W>(world, ids: &[i32], position)`; interface F12 (Q-4dL7-52, P2-112) | ported | C12 | fixed |
| F13 | `_6` | `nearest_prop_with_ids_nearby<W>(world, ids, position)`; interface F12 (P2-112) | ported | C13 | fixed |
| F14 | `_7` | `props_with_ids<W>(world, ids, found, max) -> i32`; R-up | ported [D] | C14 | fixed |
| F15 | `_8` | `props_with_ids_nearby<W>(world, ids, found, max, position) -> i32` | ported [D] | C15 | fixed |
| F16 | `_9` | `props_with_id<W>(world, id, found, max) -> i32`; R-up | ported [D] | C16 | fixed |
| F17 | `_10` | `count_props_with_id_below<W>(world, id, limit: u32) -> i32`; R-up | ported | C17 | fixed |
| F18 | `_11` | `prop_positions_with_id<W>(world, id, found: &mut Vec<Vec3>, max) -> i32` | ported | C18 | fixed |
| F19 | `func_80800590_gccubesearch` | `nearest_prop_position<W>(world, id, reference: &Vec3, distance: PropDistance) -> Option<Vec3>` | ported | C19 | fixed |
| F20 | `_12` | `nearest_prop_position_by_id<W>(world, id, reference)`; R-up | ported | C20 | fixed |
| F21 | `_13` | `nearest_prop_position_by_id_flat<W>(world, id, reference)`; R-up | ported | C21 | fixed |
| F22 | `_16` | `nearest_prop<W>(world, origin: &IntVec3, kind: SearchKind, radius: u32) -> Option<FoundProp>`; R-up | ported | C22 | fixed |
| F23 | `_17` | `prop_with_value<W>(world, value: u32) -> Option<(NodePropRef, CubeRef)>`; R-up | ported | C23 | fixed |
| F24 | `_18` | `all_node_props<W>(world) -> Vec<(NodePropRef, i32)>`; interface F12 (Q-4dL7-54) | ported (form changed) | C24 | fixed |

`PropSearchWorld` [preferred]: `SpatialState + GridWorld + ActorWorld` +
4a's prop store reads (Q-4dL7-51). `<W>` above is `PropSearchWorld`.
24 functions, all ported (F24 in the interface's collected form).

## 6. The cut

One unit (24 functions, 417 lines). `gs/propmarker.c`'s fourth function
(the prop scale) is `actors::framework::props`' (the mapping), not this
unit's.

## 7. Idioms

- The cube walks are explicit coordinate loops in the original's order
  (C4 around: x, y, z; C4 anywhere and C23: y outer with the layer
  test; C14, C18: the cubes' index order; C24: x outer, z inner).
- The `max` rooms stay `i32` (the original's, `max − count` passed on);
  `found` grows by `push` and its length equals the count.
- C10's best starts at `i32::MAX`, `<` keeps the first of equals; C19's
  at `f32::MAX`, `<` likewise, and "none" when the best stays `f32::MAX`.
- C24 collects what the find-next returns until −1: the props with a
  value ≠ 0 in the walk's order; the cursor is local.

## 8. Names (ids N)

N1 (interface F12): `first_prop_with_id_near`, `_near_actor`,
`prop_position_by_id`, `_float`, `nearest_prop_with_ids`, `_nearby` (P2-112),
`all_node_props`. N2 (4b-1): `first_prop_with_id`. N3 (P): the rest of
§5, `SEARCH_ROOM`, `MARKER_KIND`, `PropDistance`. The reads of the
node props map onto 4a group 2's `NodeProp`, `NodeLinks` and
`CubePropFlags` views (P4-01).

## 9. For the specification and the adapter

- `overlay = "gccubesearch"`, `"gspropmarker"`; the grid as 4b-1's
  adapter has it; node props as 0x14-byte objects; id lists as
  −1-terminated arrays; the actor as an `Actor*` object.
- Stubs: the layer counts, the root's nearest search (logged), the
  distances (real functions of `bt_core::math`).
- Cases: ids at the grid's edges, several equal distances, more than 40
  matches, values 0 in C24, `max` 0.

## 10. Considered and rejected

- **A cursor type for C24 (`next_node_prop(&mut cursor)`):** the
  interface fixes the collected form; the only caller walks all props in
  one loop (the path loader). Kept as Q-4dL7-54.
- **Iterators instead of `&mut Vec` with rooms:** the rooms (40, the
  callers' `max`) decide which props are found; a `Vec` with the room
  says so plainly.

## 11. Open questions

- **Q-4dL7-51 (against 4a group 2: node prop reads).** The node run of a
  cube (`func_800E9D68`, `func_800E9D90`, `func_800E9DC4`,
  `func_800E9BF4`), the second enable bit (+0x12 bit 0) and the value
  (the top 11 bits of +0x10) and its middle 11 bits: accessors on 4a's
  `NodeProp` (P: `second_enable`, `value`, `middle_value`).
  **Answered (2026-11-18, P4-01):** demand accepted; 4a gives `NodeProp`'s reads (the cube's node run and the bits), under the (P) names here until 4a names them.
- **Q-4dL7-52 (against the interface plan, F12: id lists).**
  `nearest_prop_with_id` and `_nearby` take an id list (their callers
  pass −1-terminated lists), not an `i32`. Demand: `ids: &[i32]`.
  **Answered (2026-11-18, P2-112):** `ids: &[i32]` in the interface's F12, named `nearest_prop_with_ids` and `nearest_prop_with_ids_nearby` (F12, F13; the worker F10 becomes `search_nearest_prop_with_ids` (P) to free the name).
- **Q-4dL7-53 (C19's zeroed out vector).** The original clears the
  caller's vector first; C20 and C21 are `void` in the decomp, so some
  callers may read the cleared vector when nothing is found. The port
  returns `Option<Vec3>`; callers that ignore the answer use
  `unwrap_or_default()` (the zero vector); the callers' planners check
  their call.
  **Answered (2026-11-18, P2-138):** accepted: `Option<Vec3>`, and callers that read the cleared vector use `unwrap_or_default()`.
- **Q-4dL7-54 (against the interface plan, F12: `all_node_props`).**
  The collected form is the interface's; the path loader also reads the
  middle bits, the enabled bit and the position, which it gets from the
  prop (`NodePropRef`). Equivalent while nothing changes the props during
  the walk (the loader's loop does not). The interface's form.
  **Answered (2026-11-18, P2-138):** accepted: `all_node_props` in the interface's collected form.
- **Q-4dL7-55 (withdraws part of Q-4dL7-7).** The leaf has no state:
  `Spatial` needs no `search` field for it (4b-1's `search` is the
  root's nearest-prop search, C22's).
  **Settled (2026-11-18, P3-01):** the leaf withdrew the demand itself; it has no state.
- **Q-4dL7-56 (R-up names).** F5, F14, F16, F17, F20 to F23 are called
  from wave 4c/4d/5 modules and need `GridWorld` methods (R-up); the
  names are this plan's (P) until the callers' planners grep them.
  **Answered (2026-11-18, P4-16):** the coordinator collects these R-up names in its one list for the owners; they stay (P) until then.

## 12. Checks

- [x] Every function once (24); C6, C10, C14 to C17 against the asm (the
  arguments and returns).
- [x] O5: the ids, positions and rooms are the callers'; the cubes from
  the grid.
- [x] O8: `B_80800EB0` has no reader outside C17.
- [x] Declarations compile (`src/prop_search.rs`).
- [ ] Not checked: each of the ~80 callers' argument forms beyond the
  ones read for C6, C10 and C16.
