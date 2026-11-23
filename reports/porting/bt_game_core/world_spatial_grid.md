## Findings: bt_game_core::world::spatial::grid, plan spatial_grid, rest part A (`rest_spatial_grid_a`: core2/1E96E60.c)

Ported into `world/spatial/grid.rs` from `g1/spatial_grid.md`: the leaf's steps `func_800BD570`, `func_800BD5DC` (`init_cube_grid`, `free_cube_grid`, F3, F17), `func_800BDC68`, `func_800BDC90` (`read_cubes`, `read_cube_extras`, F18, F19), `func_800BDCB8`, `func_800BDCDC` (`spawn_placed_actors`, `finish_cube_setup`, F20); the draw pass `func_800BD594` (`fill_draw_lists`, F16); the coordinates `func_800BD64C` (`CubeGrid::clamped_coordinates`, F4, with the stores of exception X1), `func_800BD708` (`CubeGrid::cube_range`, F5, and `CubeGrid::cube_range_into`), `func_800BD860` (`CubeGrid::coordinates_of`, F6); the lookups `func_800BD97C` (`cube_id_at`, F8), `func_800BDAD4` (`cube_at_coordinates`, F10), `func_800BDBC4` (`cube_at`, F11), `func_800BDBEC` (`cube_at_point`, F12); the getters `func_800BDC44` (`outside_cube`, F13), `func_800BDC50` (`cube_count`, F14), `func_800BDC5C` (`cube_size`, F15). `func_800BD948` (`CubeRef::id`, F7) and `func_800BDB9C` (`CubeRef::from_id`, F9) were declared with their bodies by K0-D in the module root; they are compared here and the root file is unchanged. The grid accessors `CubeGrid::cube` and `CubeGrid::cube_mut` (plan §5, no original) are added. `func_800BD600` (the defragmentation, C3) is dropped (D-20).

20 functions of the unit's list: 19 ported or compared, 1 dropped (`func_800BD600`). Not in this part: `func_800BDD00` (`register_cube_zones`, the next part), the neighbourhood queries, the shape getters, the layer counts and the nearest-prop search.

Oracle test `world_spatial_grid`: green after the B-10 switch (see below); verification kind `snapshot` confirmed (every function reads the grid's block and writes a caller's array, returns a value or an address, or calls a stub). Five specifications, 800 cases per entry (100 for the leaf's steps):

| Original | Rust | Entries (cases each) | Traps | Mismatches |
|---|---|---|---|---|
| `func_800BD64C` | `CubeGrid::clamped_coordinates` | 1 normal + 3 stopping entries (stop on the first, second, third axis) in each of `spatial_grid.toml` and `_small`; 1 in `_free`; 1 wide in `_stop` | 716, 634, 447 (per stopping entry); 373 in `_stop` | 0 |
| `func_800BD708` | `CubeGrid::cube_range` | 1 per file (`spatial_grid`, `_small`, `_free`) | 0 | 0 |
| `func_800BD708` | `CubeGrid::cube_range_into` | 7 stopping entries per shape file (`from`/`to` each near or far, per axis) | 489 to 786 each | 0 |
| `func_800BD97C` | `CubeGrid::cube_id_at` | 1 per shape file, 2 in `_free` (any shape, any position), 1 in `_stop` (inverse cube size 0.5 to 1.0) | 19 (`_stop`) | 0 |
| `func_800BDAD4` | `CubeGrid::cube_at_coordinates` | 1 per shape file | 0 | 0 |
| `func_800BDBC4` | `CubeGrid::cube_at` | 1 per shape file | 0 | 0 |
| `func_800BDBEC` | `CubeGrid::cube_at_point` | 3 per shape file (normal, stop on the first axis, stop on the third) | 800, 768 | 0 |
| `func_800BD860` | `CubeGrid::coordinates_of` | 1 per file of the three | 0 | 0 |
| `func_800BDB9C` | `CubeRef::from_id` | 1 (`_free`) | 0 | 0 |
| `func_800BD948` | `CubeRef::id` | 1 (`_free`): a cube of the array or the outside cube | 0 | 0 |
| `func_800BDC44` | `CubeGrid::outside_cube` | 1 | 0 | 0 |
| `func_800BDC50`, `func_800BDC5C` | `CubeGrid::cube_count`, `CubeGrid::cube_size` | 1 each | 0 | 0 |
| `func_800BD570`, `func_800BD5DC`, `func_800BDCB8`, `func_800BDCDC` | `init_cube_grid`, `free_cube_grid`, `spawn_placed_actors`, `finish_cube_setup` | 1 each (100 cases) | 0 | 0 |
| `func_800BDC68`, `func_800BDC90` | `read_cubes`, `read_cube_extras` | 1 each (105 cases) | 0 | 0 |
| `func_800BD594` | `fill_draw_lists` | 1 (103 cases) | 0 | 0 |

### How the specification is built

`D_80128410` is one block of 0x48 bytes (the cube array's pointer, the lowest and highest cube coordinates, the strides, the count, the dimensions, the outside cube at +0x34, the cube size at +0x3C, the inverse cube size at +0x40 and the plain-node pointer at +0x44); the cube array is an object of the case (27 cubes), and the original's cube pointers point into it (or at `D_80128444`, +0x34 of the block). A cube is a pointer for the original and an id for the port; the adapter turns one into the other (the array's address plus 8 times the id).

Four shapes of the block, one file each (a function that returns a cube as an address needs a grid that is consistent: the address must lie inside the array's object):

- `spatial_grid.toml`: 3 x 3 x 3 cubes, the lowest cube (-1, -2, 0), strides 3 and 9 (the axes differ, so a swapped axis shows);
- `spatial_grid_small.toml`: 2 x 2 x 2 cubes, the lowest cube (0, -1, 1), strides 2 and 4 (the plan's checked order has such grids);
- `spatial_grid_free.toml`: the shape drawn field by field (the lowest cube -8 to 0, the highest 0 to 8, strides, count and dimensions any word), for the functions whose result is a number or whose cube is an id (the sums and products of the id wrap in 32 bits);
- `spatial_grid_stop.toml`: the inverse cube size 0.5 to 1.0 (a cube edge of 1 or 2 units, which no map has) so that a position of the integer functions reaches 2^31;
- `spatial_grid_leaf.toml`: the leaf's steps and the draw pass.

The inverse cube size is 0.001 to 0.002 with both ends as specials (the plan's one over 500 and 1,000). Positions are drawn in -2200 to 2200 with the specials exactly on a cube's edge and one unit below (on both sides of 0 and of each end of the grid, for both cube edges). The stopping entries give the positions as structs with an independent range per axis (`PointStop1` to `PointStop3`, `PointNear`), so that the stop is on the first, second or third axis (for `cube_range_into`, at the low or at the high corner of an axis); the array a function writes holds random values before the call and is compared after it, also at a stop, as the original's earlier stores.

The two functions that take a cube as a pointer (`func_800BD860`, `func_800BD948`) run through a test that decodes each case, draws the specials and points the `cube` input at a cube of the array (the first and the last in a quarter of the cases each) and, for `func_800BD948`, at the outside cube in an eighth; everything else runs through the harness' own cases.

The leaf's steps are stubs of `_gccubeDll_entrypoint_0` to `_5` given the address of the block (the port's up-calls have no argument; the test world logs it); the two set-up readers also log the case's word (`arg | 0`, the port's reader carries nothing of it in the comparison). The draw pass stubs `func_800EA068` (the map's option 0x200, a drawn answer), `func_8010A874` and `func_800D3104` (with the grid's address). The test world's four service traits are generated from the world_manager adapter's (`world_spatial_grid/traits.rs`, helper of the adapter, no `pub mod` line).

Unit tests (12 in `grid.rs`): the clamp on both sides, the step down below zero (and that -0.0 is not below zero), a stop leaving the earlier axes stored (`clamped_coordinates`, `cube_range_into`), the range clamped from one side only, the coordinates of a cube of the array and the refusal of the outside cube, the cube of a position at its edges (-499 and -500), the cube of coordinates, the truncated point, the getters and the two accessors for the outside cube.

### Deviations from the plan

- **F5, `cube_range`** (fixed, 4b: the pair): kept as the plan has it. Added the public `CubeGrid::cube_range_into(&self, from, to, margin, low, high)`, which stores per axis the low and then the high corner into the caller's vectors, so that a stopping conversion leaves the earlier corners stored (X1 and Q-4b1-5 recommend exactly this, "(a) out-parameters for `cube_range`", while 4b assumed the pair); `cube_range` is `cube_range_into` on two locals. Evidence: the oracle compares the caller's arrays at a stop (VERIFICATION §3), and the pair cannot carry the stores. Added item, not a changed one; the oracle compares both (`rust` = `CubeGrid::cube_range` for the normal ranges, `CubeGrid::cube_range_into` for the stopping entries).
- **F16, `fill_draw_lists`**: the plan's bounds (`ManagerWorld + FrameworkWorld + SceneWorld`) and call (`fill_draw_lists_with_actors(list)`) as given; the method `FrameworkWorld::fill_draw_lists_with_actors` did not exist on main (D-4b-5): declared below (the name and signature are `g1/manager.md`'s F22 list).
- Otherwise none.

### Missing declarations (D-4b-5)

One method added to a service trait: `FrameworkWorld::fill_draw_lists_with_actors(&mut self, list: &mut DisplayList)` (`func_8010A874`, 4a group 3's `collect_actors_for_draw`; used by F16). In `actors/framework/world.rs` (below `reset_world_objects`, a required method). Test worlds that implement `FrameworkWorld` got an unreached body: `subsystems/progress.rs` (the unit-test `LogWorld`) in the port, and in the runner's `port_tests`: `world_mesh_fx/world.rs`, `subsystems_effects_world.rs`, `subsystems_progress.rs`, `subsystems_collision_volumes/area.rs` (two worlds), `subsystems_ui_world.rs`, `world_manager/traits.rs`. There is no `k0d_*` macro for `FrameworkWorld`, so no macro changed. The searches of the plan's other methods (`build_cube_grid`, `read_cube_section`, ... `map_has`, `collect_visible_cubes`) found them on main.

### C lookups

- `func_800BD64C`, `func_800BD708`, `func_800BD860`, `func_800BD97C`, `func_800BDAD4` (plan unclear: the order of the stores and the exact terms; read once to write the bodies, and the machine code of `func_800BD708` to see the order of the corners' stores): the plan's rows give the stop points but not the per-statement order. The C showed that every axis is converted, clamped and stored before the next (`func_800BD64C`), that `func_800BD708` stores the low corner of an axis (clamped) before it converts the high corner of the same axis, and that `func_800BD97C` converts all three axes into locals before it tests the bounds; the assembly of `func_800BD708` shows IDO compiles the test `coordinate - radius >= 0` as `radius <= coordinate` (the same except where the difference is subnormal, the B-10 rows). Nothing differs from the plan.
- `func_800BD594`, `func_800BDC68`, `func_800BDC90` (plan unclear: the draw pass and the readers' arguments): the argument of the draw pass is the list handed to both callees; the readers copy their argument through `arg | 0` and pass it on with the grid's address. The oracle logs these arguments in the stubs.

### Findings

- **[G, unknown]** `func_800BD64C`, `func_800BD708`, `func_800BD97C`: a negative coordinate is one cube lower by adding -1.0 to the product before the truncation, so a coordinate that lies exactly on a negative cube edge (-500 with an edge of 500) is in the cube below (-2) where a floor gives -1. Reproduced; `deviations.md` (reproduced).
- **[G, latent]** `func_800BD860` (no caller in the game): called with the outside cube the original computes with the outside cube's address; called with a stride of 0 or the minimum divided by -1 it stops at its checked division. The port panics for the outside cube ("coordinates_of: the outside cube has no coordinates", a narrowed domain with its unit test) and for a stride of 0 with Rust's own division panic (the oracle keeps both away: the original's `break` is not a float trap, and the outside cube has no defined result).
- **[D]** `func_800BDBC4` is a K&R definition without parameters that passes `$a0` on; `func_800BD594`, `func_800BDC68`, `func_800BDC90` are declared `int` and return nothing a caller reads; `func_800BDC68` and `func_800BDC90` copy their argument through `arg | 0` (a no-op for the match). `decomp_notes.md`.
- **[E]** a cube is its id: the original's pointer is the array's address plus 8 times the id in 32-bit arithmetic, the port's id is the same sum in 32 bits; they differ only for an id beyond 2^29.
- **[E]** `cube_at` maps a negative id to the outside cube through `CubeRef::from_id`, as `func_800BDB9C` does; `cube_at_coordinates` returns `CubeRef(id)` of the sum, without that map, as the original's pointer (a grid of the game has no negative sum).
- **[E]** `cube_range` is `cube_range_into` on locals (above); `outside_cube` is the grid's method (F13) and `CubeRef::OUTSIDE` stays the constant of the root.
- **[A]** the divisions of `coordinates_of` by a stride of 0 and a minimum divided by -1 are Rust's panics; not compared (the original ends in a `break`, not in the float trap the harness knows).
- **[A]** the cube array's contents are never read by these functions (a cube is its id); `CubeGrid::cube` and `CubeGrid::cube_mut` (accessors, no original) are covered by unit tests only.
- **[A]** `func_800BDBC4`, `func_800BDBEC` and `func_800BDAD4` return the address of a cube; the oracle checks them for consistent grids only (the address must lie inside the array), the id arithmetic of a free grid is checked through `func_800BD97C` and `func_800BD860`.
- **[Q]** none of its own. Q-4b1-5 (the pair for `cube_range`: the stores at a stop are carried by `cube_range_into`) and Q-4b1-6 (strides of 0) are answered as above.
- **B-10.** With the special values on, `clamped_coordinates` differs in 211 of 3,200 cases (four files), `cube_range` in 42 of 2,400 and `cube_range_into` in 112 of 11,200: a coordinate or a corner just above the smallest normal float makes the product with the inverse cube size subnormal; the console flushes it to zero and converts 0, the port's `truncate_to_i32` panics on the subnormal. The entries that have such float inputs set `b10` (with the reason); with the values off none differ. Rows in `deviations_sec5.md`. `cube_at_point` shows none (a subnormal coordinate is itself a stop on both sides).
- Narrowed domains: `coordinates_of` for the outside cube (panic above). No other narrowing; the stride of 0 is Rust's `/`.
- Glitch candidates: none (no access beside a block, no read of an unwritten local).
- Deferred entries closed: none (none of this part's functions has an entry; the entry of `func_801013A8` still waits for the whole of `world::spatial`).
- Changes to code on main: `actors/framework/world.rs` (one required method, above), the unreached bodies in `subsystems/progress.rs`'s unit-test world and in the seven runner test worlds listed above; the module doc of `grid.rs` (K0-D's skeleton text) replaced by this part's; `GridLayout` moved nowhere (unchanged). `world/spatial.rs` is unchanged.
- Types catalogue entries added: none (`CubeRef`, `Cube`, `CubeGrid`, `GridLayout` were K0-D's).
- Helper modules of the adapter: `world_spatial_grid/traits.rs` (generated test-world traits; no `pub mod` line of its own, it is a submodule of the adapter).
- Gate and oracle runs: the oracle test ran 9 times until green (two for the B-10 switch, the rest while building the entries), the port's gate twice (the first stopped at `cargo doc` on an unescaped `[D]`), the runner's fmt and clippy once, `gate_full.sh 5 --no-stamp` once at the end.

### Mutation check

119 mutants (`scripts/mutants.toml` of the worker), one job (w5-0001): 107 caught, 8 survived, 4 caught-unit, 0 build-error, 0 not-applied. Survivors, all equivalent: the six boundary mutants at equality (a clamp or a pick of two equal floats at `<` against `<=`: the same value is stored), `cube_at` without `from_id` (the id is -1 or a sum that is never negative in a grid of the game, and `CubeRef(-1)` is the outside cube) and `from_id` with `id < -1` (`CubeRef(-1)` again). caught-unit: the refusal of the outside cube by `coordinates_of` (a narrowed domain the oracle keeps away), the two accessors `cube`/`cube_mut` (no original), and `CubeRef::OUTSIDE = -2` (the adapter maps the constant itself to the outside cube's address, so only the unit test pins its value). The survivors were re-run in a second job with `expect = "equivalent"`; the ticket is in the final answer.
