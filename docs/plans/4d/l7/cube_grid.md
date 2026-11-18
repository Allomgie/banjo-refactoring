# Plan: `bt_game_core::world::spatial::cube_grid` and `::water` (from `gc/cubeDll.c`, `gc/water.c`; decomp `dd255b2`)

Group-wide questions and the progress note: `lifecycle.md`. This unit:
Q-4dL7-47 to Q-4dL7-50.

## 1. Summary

The cube grid's set-up for a map: its size from the map's bounds and the
map's cube size, its cubes (each cube's two prop runs made empty), the
collision's cell size and providers, the trigger kinds; reading the cube
section of the map's set-up file (per cube: records until the end tag,
the node and actor props handed to 4a's prop store) and the extra props'
section; the per-cube passes after the load (actor spawns, collectibles,
zone volumes); the free; and the highest prop value (the path loader's).
`water` sets the "map has water" flag from the map layers' collision.
Shape: R-leaf of `world::spatial`; the grid is 4b-1's `CubeGrid`
(`Spatial::grid`); free functions generic over the world, reached
through `GridWorld`'s leaf methods (4b-1's names), the interface's F12
(`highest_prop_value`) and `GeometryWorld::mark_water_map` (lifecycle's
init list; demand Q-4dL7-8). No state of its own.

## 2. Contract (ids C)

| Id | Original | Reads / writes | Calls | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `gccubeDll_entrypoint_0` (`spawn_actors_in_cubes`, 4b-1 `func_800BDCB8`) | a local table of `SPAWN_TABLE_CAPACITY` ids (zeroed), a total | per cube in index order `gather_spawn_props(cube, table, total)` (4a `gspropsDll_entrypoint_0`); then `spawn_gathered(table, total)` (`_1`) | none | – | none | – | `D_80128410` (4b-1's `CubeGrid`) | the table's 500th entry lies in the decomp's pad (a matching artefact) |
| C2 | `_1` (`build_cube_grid`, 4b-1 `func_800BD570`) | w `cube_size` (the low halfword of mapDll ep5), `inverse_cube_size` (1 / the stored size), `min`, `max` (4b-1's `grid_bounds`), `dimensions`, `strides`, `cube_count`, `cubes` (count), `plain_nodes` (count bytes) | `map_cube_size` (`map_model.md` C11); `grid_bounds(min, max, size)`; per cell x, then y, then z (z innermost): `init_cube_runs(cube at (cell − min), cell)` (4a `func_800E9E4C`); `init_outside_runs` (the same with none); `current_map`; `register_collision_providers(LARGE_COLLISION_CELLS` for `MapId` 0xD7, else `COLLISION_CELLS)` (4b-2's one call for `func_800CD230` and `func_800C6A08` with the three collision callbacks, Q-4dL7-48, P4-05); `init_trigger_kinds`; 4a's `func_800E9708` | none | – | the products in `i32` | – | as C1; D-20: the arrays | – |
| C3 | `_2` (`free_cube_grid_storage`, `func_800BD5DC`) | w `cubes` none, `plain_nodes` empty (after the runs) | per cube in order `free_cube_runs` (4a `func_800E9C44`); `free_outside_runs` | none | – | none | – | as C2 | the heap |
| C4 | `_3` (`read_cube_section`, `func_800BDC68`) | – (through 4a's prop store) | `expect_u32s(1, min, 3)` (answer not tested); `read_u32s(max, 3)`; per cell of the file's box (x, y, z): C11(skip false); `next_tag_is(0)` (answer not tested); `collect_trigger_kinds` (C12 merged) | none | – | none | the map's set-up file | `Reader` (Q-4dL7-6) | the arguments of the trigger kinds [D] |
| C5 | `_4` (`read_cube_extra_section`, `func_800BDC90`) | as C4 | C10(skip false); `next_tag_is(1)` (not tested); `collect_trigger_kinds` | none | – | none | as C4 | as C4 | as C4 |
| C6 | `_5` (`finish_cubes`, `func_800BDCDC`) | – | per cube `set_up_cube_collectibles(cube)` (`collectibles::map_setup`, `gccollectDll_entrypoint_8`) | none | – | none | – | – | – |
| C7 | `_6` (`collect_zones_in_cubes`, `func_800BDD00`) | – | per cube `register_cube_zones(cube, 0)` (`gspropsDll_entrypoint_2`, `zone_bounds.md`, called directly through `ZoneBoundsWorld`: Q-4dL7-63); `merge_zone_groups`; per cube `register_cube_zones(cube, 1)`; `sort_zone_volumes`; `finish_zone_bounds` | none | – | none | – | – | – |
| C8 | `_7` (`highest_prop_value`, interface F12; the path loader) | r every node prop's word +0x10 | `grid_layout`; per cube the node run (4a `func_800E9D68`, `func_800E9D90`) | none | the highest top-11-bit value; 0 | none | – | – | – |
| C9 | `func_808000B8_gccubeDll` (C11) | – | `expect_u8(0xA, count)`: `expect_bytes(0xB, count·0x14)`, per node prop (while not `skip`) `add_node_prop` (`gspropsDll_entrypoint_3`); `expect_u8(8, count)`: `expect_bytes(9, count·0xC)`, per actor prop `add_actor_prop` (`_4`) | none | – | none | the stream | D-20: the buffers | – |
| C10 | `func_80800230_gccubeDll` (C5) | – | as C9 with `expect_u32(0xA, count)`, `read_bytes`, `expect_u32(8, count)`, `read_bytes` | none | – | none | as C9 | as C9 | – |
| C11 | `func_808003A0_gccubeDll` (C4) | – | until `next_tag_is(1)`: `expect_u32s(0, scratch, 3)` → `read_u32s(scratch, 3)`; else `expect_u32s(2, scratch, 3)` false and `next_tag_is(3)` → C9 | none | – | none | as C9 | – | the scratch words (not read) |
| C12 | `func_80800868_gccubeDll` (C4, C5) | – | `collect_trigger_kinds` | none | – | none | – | – | its two arguments (the trigger kinds take none) |
| C13 | `gcwater_entrypoint_0` (lifecycle init list, `GeometryWorld::mark_water_map`) | w progress flag `GameFlag::START_UNDERWATER` (P) (1 when a layer has water triangles, else 0) | `map_layer_model(Translucent)`, its collision section, `water_triangle_count`; if none found: the same for `Opaque`; `store_progress_flag` | none | – | none | – | – | the return (none; the decomp's `int`) |

**Exceptions.** None (O6, O7, O9).

**[D] forms.**

- C4, C5 hand the grid's array pointer to C12 and C12 to the trigger
  kinds, which take no argument (asm and C of `func_800CE308`).
- C11 reads three words into a one-word local and its pad (a matching
  layout); the port reads into a `[u32; 3]` scratch, read by nothing.
- C1's table is 499 words plus a pad in the decomp; the loop zeroes 500
  (the port: `SPAWN_TABLE_CAPACITY`).
- C13's decomp returns `int` without a value; the caller ignores it.

**G rows.** None: the reads are bounded by the grid and the stream
(4a's `Reader` panics on a short file, its rule).

## 3. State (ids T)

None of its own: 4b-1's `CubeGrid` (`Spatial::grid`), 4a's prop store
(the cubes' runs), the progress flags.

## 4. Types (ids T)

Constants [fixed] (code literals): `SPAWN_TABLE_CAPACITY` (500; R-4.11:
4a's gather panics when full), `LARGE_COLLISION_CELLS`,
`COLLISION_CELLS`; the water flag is 4b-4's `GameFlag::START_UNDERWATER`
(P) (0x6B5; Q-4dL7-49, P1-08). The map with the large cells is the `MapId` header value 0xD7.
No new type.

## 5. Functions (ids F)

| Id | Original(s) | Rust item | Kind | Contract | fixed/preferred |
|---|---|---|---|---|---|
| F1 | `gccubeDll_entrypoint_0` | `spawn_actors_in_cubes<W: CubeGridWorld>(world)`; `GridWorld::spawn_actors_in_cubes` (4b-1) | ported | C1 | fixed |
| F2 | `_1` | `build_cube_grid<W>(world)`; `GridWorld::build_cube_grid` | ported | C2 | fixed |
| F3 | `_2` | `free_cube_grid_storage<W>(world)`; `GridWorld::free_cube_grid_storage` | ported | C3 | fixed |
| F4 | `_3` | `read_cube_section<W>(world, reader: &mut Reader)`; `GridWorld::read_cube_section` (Q-4dL7-6) | ported | C4 | fixed |
| F5 | `_4` | `read_cube_extra_section<W>(world, reader)`; `GridWorld::read_cube_extra_section` | ported | C5 | fixed |
| F6 | `_5` | `finish_cubes<W>(world)`; `GridWorld::finish_cubes` | ported | C6 | fixed |
| F7 | `_6` | `collect_zones_in_cubes<W>(world)`; `GridWorld::collect_zones_in_cubes` | ported | C7 | fixed |
| F8 | `_7` | `highest_prop_value<W>(world) -> u32`; the interface's F12 method | ported | C8 | fixed |
| F9 | `func_808000B8_gccubeDll` | `fn read_cube_props<W>(world, reader, skip: bool)` | ported | C9 | fixed |
| F10 | `func_80800230_gccubeDll` | `fn read_extra_props<W>(world, reader, skip: bool)` | ported | C10 | fixed |
| F11 | `func_808003A0_gccubeDll` | `fn read_cube<W>(world, reader, skip: bool)` | ported | C11 | fixed |
| F12 | `func_80800868_gccubeDll` | merged into F4, F5 (a call of `TriggerWorld::collect_trigger_kinds`; alias on F4) | merged | C12 | fixed |
| F13 | `gcwater_entrypoint_0` | `mark_water_map<W>(world)`; `GeometryWorld::mark_water_map` (demand, Q-4dL7-8) | ported | C13 | fixed |

`CubeGridWorld` [preferred]: `SpatialState + GridWorld + SceneWorld +
ManagerWorld + TriggerWorld + ZoneWorld + ProgressWorld +
ZoneBoundsWorld` (Q-4dL7-63) + 4a's props and 4b-2's collision names
(Q-4dL7-47, Q-4dL7-48). `skip` is always false in
the game (C4, C5 pass 0): kept as the parameter (the original's).
13 functions: 12 ported, 1 merged.

## 6. The cut

One unit: `cube_grid` (12 functions, 227 lines) with `water` (1, 27):
water is a step of the same map set-up and reads the same layers.

## 7. Idioms

- C2's cell loops keep the nesting (x outer, z inner) and compute the
  cube's index from the cell (4b-1's `CubeGrid` layout); the cubes'
  `Vec` is made with `cube_count` default cubes before the inits.
- C4's untested answers are kept as calls whose result is dropped
  (`let _ =`), in the original's order.
- C9, C10 read into a local `Vec<u8>` (D-20) and hand 0x14- or 0xC-byte
  slices to 4a's prop store.

## 8. Names (ids N)

N1 (4b-1's): F1 to F7's names. N2 (interface F12): `highest_prop_value`.
N3 (lifecycle's demand): `mark_water_map`. N4 (P): `read_cube_props`,
`read_extra_props`, `read_cube`, the constants.

## 9. For the specification and the adapter

- `overlay = "gccubeDll"`, `"gcwater"`; the grid `D_80128410` as 4b-1's
  adapter has it; the stream as a stub reader with a script of tags.
- Stubs: 4a's prop store (logged adds and inits), the collision calls,
  the trigger kinds, the collectibles and zone calls, the layers'
  models and collision sections with and without water triangles.

## 10. Considered and rejected

- **Dropping `skip`:** it is always false in the game, but the
  parameter is the original's and costs nothing.
- **Parsing the props into typed records here** (the mapping's rust
  note): the prop store is 4a's; the bytes go there as the original
  hands them.

## 11. Open questions

- **Q-4dL7-47 (against 4a: the prop store and the framework).** The
  cube runs' init and free (`func_800E9E4C`, `func_800E9C44`), the node
  runs (`func_800E9D68`, `func_800E9D90`), `func_800E9708`, and
  `gspropsDll_entrypoint_0`, `_1`, `_3`, `_4` (the spawn gather, the
  spawn, the node and actor prop adds) are `actors::framework`'s;
  names as the stand-in (P), the owner's names win.
  **Answered (2026-11-18, P4-16):** the coordinator collects these R-up names in one list for the owners.
- **Q-4dL7-48 (the collision's cell size and providers).**
  `func_800CD230` and `func_800C6A08` (`subsystems::collision`, 4c)
  with the three callbacks (`func_800CD23C`, `func_800CD3A8`,
  `func_800CD544`): an R-hook set the collision owns; the planner's form
  was one call `register_collision_providers()` that installs its own
  three.
  **Answered (2026-11-18, P4-05):** 4b-2's `register_collision_providers` takes the cell size (C2), applied to 4b-2's plan by part A.
- **Q-4dL7-49 (the water flag's type).** 0x6B5 is a runtime flag of the
  progress store (`store_progress_flag`); 4b-1's `GameFlag`.
  **Answered (2026-11-18, P1-08):** 4b-4, the owner of the progress flags, names it once `GameFlag::START_UNDERWATER` (P); L7 uses that name.
- **Q-4dL7-50 (`map_cube_size`'s argument).** mapDll ep5 reads the
  current map itself; Q-4dL7-8's demand is `SceneWorld::map_cube_size()`
  without an argument (correcting the group question's form).
  **Answered (2026-11-18, P4-04):** `SceneWorld::map_cube_size()` without an argument, applied to 4b-1's plan by part A.

## 12. Checks

- [x] Every function once (13: 12 ported, 1 merged).
- [x] O5: the reader from the lifecycle's set-up load; the cubes from
  the grid.
- [x] Declarations compile (`src/cube_grid.rs`).
- [ ] Not checked: the asm of C2's loop order against the C (the C is
  matching).
