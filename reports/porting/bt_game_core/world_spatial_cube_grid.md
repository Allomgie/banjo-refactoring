## Findings: bt_game_core::world::spatial::{cube_grid, water} (from overlays/gc/cubeDll.c and overlays/gc/water.c; wave 4d, unit l7/cube_grid)

Specifications `verification/specs/bt_game_core/world/spatial_cube_grid.toml` (11 entry lines, 400 cases each, 4,400 cases) and `spatial_water.toml` (1 entry line, 100 cases). The unit ports the cube grid's set-up for a map (`gccubeDll`, 12 originals, 2,628 bytes: the spawn gather, the build and free of the grid, the two readers of the setup file's cube sections, the per-cube passes) and the flag that says the map starts underwater (`gcwater`, 1 original, 156 bytes). Both TUs are ported in full.

### Functions ported and compared

Final oracle run (`w4-o0009`): 12 entry lines, 4,500 cases, 0 mismatches.

| Original | Rust | Cases | Mismatches | Notes |
|---|---|---|---|---|
| `gccubeDll_entrypoint_0` | `spawn_actors_in_cubes` | 400 | 0 | the 500-word table is logged at the spawn; each gather's table and total are in and out parameters |
| `gccubeDll_entrypoint_1` | `build_cube_grid` | 400 | 0 | sizes, strides, count, inverse size, the two arrays (served heap), the cells x outermost, the outside cube, the cell size by map 0xD7, the providers, the trigger kinds, the carry state |
| `gccubeDll_entrypoint_2` | `free_cube_grid_storage` | 400 | 0 | every cube, the outside cube, then both arrays freed and their pointers cleared |
| `gccubeDll_entrypoint_3`, `func_80800868_gccubeDll` | `read_cube_section` | 400 | 0 | the box of cells, one `read_cube` each, the end tag, the trigger kinds (`func_80800868_gccubeDll` is merged: it only calls `func_800CE308`) |
| `gccubeDll_entrypoint_4` | `read_cube_extra_section` | 400 | 0 | the extra props, the end tag, the trigger kinds |
| `gccubeDll_entrypoint_5` | `finish_cubes` | 400 | 0 | the collectibles of every cube |
| `gccubeDll_entrypoint_6` | `collect_zones_in_cubes` | 400 | 0 | two passes with the merge between, then the sort and the close |
| `gccubeDll_entrypoint_7` | `highest_prop_value` | 400 (361 nonzero) | 0 | the node runs are the real functions over a node array of the case |
| `func_808000B8_gccubeDll` | `read_cube_props` | 400 | 0 | node props (0x14 bytes) and actor props (0xC bytes) of a cell, with `skip` |
| `func_80800230_gccubeDll` | `read_extra_props` | 400 | 0 | the same with word counts |
| `func_808003A0_gccubeDll` | `read_cube` | 400 | 0 | one cell's records until the end tag |
| `gcwater_entrypoint_0` | `mark_water_map` | 100 | 0 | translucent layer first, then opaque; the flag 0x6B5 |

The 13 originals are all ported: 13 originals, 12 public functions (`func_80800868_gccubeDll` is merged into the two readers and carries its alias on `read_cube_section`; the alias is on that function only, because the original is called by both: see Notes).

### Helpers

None. The adapter `world_spatial_cube_grid.rs` has a `pub const SPEC: ` (and `SPEC_WATER`, `SPECS`) and `candidate`; its `populate` is the test's, in the same file; it uses `Rng` of `subsystems_collision_volumes`. There is no test-world module (the worlds of the adapter are `Bed` and `WaterBed`, in the adapter).

### Deviations from the plan

| Plan id | What was done instead | Why | Evidence |
|---|---|---|---|
| §5 `CubeGridWorld` (a list of supertraits) | one narrow trait `CubeGridWorld: SpatialState` with a method per original callee (19 methods), a trait `SetupStream` for the setup file's reader (7 methods, implemented for `bt_assets::level::stream::Reader`) and a trait `WaterWorld` (4 methods, associated `Model` and `Collision` as opaque handles) | the callees are other units' functions on a world that has no one trait for them, and an adapter cannot implement eight wide supertraits; one method per callee keeps the oracle's stubs one to one (as in l8/map_exits) | the adapter's `Bed`, `Stream`, `WaterBed` |
| F9 to F11 `reader: &mut Reader` | the free functions are generic over `S: SetupStream` | the original's reader is the stub of `_gsmaker_entrypoint_*` (the overlays share the address range, so the reader cannot run for real) | the spec's `_gsmaker_entrypoint_*` stubs; unit test `the_real_reader_answers_each_method_as_its_own_function` |
| §5 F8 `highest_prop_value` over `NodePropRef` runs | the world gives the node props of a cube (`cube_node_props`), the function takes the maximum of `links.placement()` | the original reads `*(prop + 0x10) >> 21` of the node run from `func_800E9D68` to `func_800E9D90`; the node array is 4a's | the oracle (361 of 400 cases nonzero) |
| F12 `func_80800868_gccubeDll` as a function | merged into `read_cube_section` and `read_cube_extra_section` | it only calls `func_800CE308` (its two arguments are unread) | the oracle |

### C lookups

| Function | Kind | What the C showed that the plan did not say |
|---|---|---|
| `gccubeDll_entrypoint_1` | order | the cell loops are x outermost, z innermost, and the cell's cube is `rel[0] + rel[1] * stride1 + rel[2] * stride2`; the outside cube is reset after the loop with a null cell; the collision's cell size is called before the providers |
| `gccubeDll_entrypoint_1` | field | the cube size is a halfword (the map's int is truncated), the inverse size is `1.0f / (f32) cube_size` |
| `gccubeDll_entrypoint_3` | order | the answer of `expect_u32s(1, low, 3)` is not tested; the box's high corner is `read_u32s`; after the cells, `next_tag_is(0)` is called and its answer dropped |
| `gccubeDll_entrypoint_4` | order | the answer of `next_tag_is(1)` is dropped |
| `func_808003A0_gccubeDll` | frame | the decomp's scratch is one word but the reader writes three; the port's scratch is three words |
| `gccubeDll_entrypoint_0` | table | the table is 499 words plus a pad word; the loop zeroes 500 (`SPAWN_TABLE_CAPACITY`) |
| `gcwater_entrypoint_0` | type | the decomp declares `int` and returns nothing |

### Glitch candidates

None found. (A count of props with the sign bit set is a negative allocation size in the original; the port panics: `extra_count`.)

### Declarations

No type is declared. The traits `CubeGridWorld`, `SetupStream` and `WaterWorld` and the constants `SPAWN_TABLE_CAPACITY`, `LARGE_CELL_MAP`, `LARGE_COLLISION_CELLS`, `COLLISION_CELLS` are the module's.

### Deferred entries

None added, none closed.

### Unit tests

`world/spatial/cube_grid/tests.rs` (16 tests, a recording world and a scripted reader): the spawn's order and table size and its empty case; the grid's sizes, strides, cube count, order of the reset calls and the outside cube; the large map's cell size; the cube size as a halfword; the free's order and the cleared arrays; the section's box of cells and the order of the kinds; the extra section; the props in whole records, skipped props read but not added, zero props; a cell's records until the end tag and the second kind that is not a props record; the collectibles; the zones' two passes; the highest value; the real reader's methods against its own functions; the refusal of a count with the sign bit. `world/spatial/water.rs` (4 tests): the order of the layers, the opaque layer asked when the translucent one has no water, a layer without a model or a section, any nonzero count.

### Runs

Oracle runs: 9 (`w4-o0001` a borrow error of the adapter, `w4-o0002` the served heap's scratch blocks and the unallowed vector helper, `w4-o0003` the collision hooks named as fn symbols, `w4-o0004` and `w4-o0005` layouts of the spec, `w4-o0006` zero-byte scratch blocks and the missing return type of the highest value, `w4-o0007` investigating the return, `w4-o0008` 0 mismatches, `w4-o0009` 0 mismatches after the spec's wider counts and the adapter's maps). Gate runs: 4 (`gate_full.sh 4 --no-stamp`): the first red (an unused import and a needless `mut` in the adapter, and formatting), the second red (an unresolved doc link in `cube_grid.rs`), the third green, and a last one after the final edit.

### Findings

- The oracle's served heap does not log or compare a zero-byte scratch block (the pointer is not a scratch pointer): the counts of the reader's props are drawn from 1; zero props are covered by a unit test.
- Pointer returns of a stub per call (`per_call`) are not turned into addresses by the runner (only the first call's value is): the node runs of entry point 7 are the real `func_800E9D68` and `func_800E9D90` over a node array of the case, as the zone bounds' spec does.
- The collision's providers are passed as the addresses of their functions (named `func_800CD23C` and so on), which are logged raw; the adapter passes the same constants.

### Decisions

- The narrow traits (see Deviations) instead of the plan's list of supertraits.
- `SetupStream` instead of `&mut Reader` in the three readers' signatures.

### Open questions

None.

### Notes

- The spec's `allow` lists the vector subtraction (`func_800EFB58`, entry point 1) and the node run functions with the pool functions they call (entry point 7).
- The cross-overlay entrypoints (`_gsmaker_entrypoint_8`, `_12`, `_16`, `_17`, `_18`, `_21`, `_22`, `_gspropsDll_entrypoint_0` to `_4`, `_gccollectDll_entrypoint_8`, `_gcmapDll_entrypoint_5`) are stubs: overlays share the address range 0x80800000.
- The reader's tag tests are random answers per call; `populate` makes the last answer of the end-of-cell test yes so that a cell's loop ends, and steers the cube size and the map of the build (0xD7, 0x1D7, 0xFFD7 and others).
- The prop buffers are scratch blocks of the served heap (`skip_scratch`): the adapter checks the size and the place of every prop handed to the prop store (the stub receives the stack token).
- The doc alias `func_80800868_gccubeDll` is on `read_cube_section`; `read_cube_extra_section` calls the same function in the original and is documented in its text.

### Mutation testing

227 mutants (`scripts/mutants.toml`, one target for the whole oracle test and two unit commands): 169 in `cube_grid.rs` (operators, literals, deleted statements, hand-written order, offset and argument mutants of every function), 14 in `water.rs`, 44 in the adapter (argument routing, offsets, write-backs). Every ported function has mutants.

| Ticket | Mutants | Result |
|---|---|---|
| `w4-0001` | c001 to c090 | 90 caught |
| `w4-0002` | the other 137 | 116 caught, 1 timeout, 12 caught by a unit test, 8 survived |
| `w4-0003` | 8: the survivors | the last round, submitted after the report was final |

First-round survivors and what happened:

- Gaps closed, not equivalences: c154 (`extra_count` unsigned: a unit test of the sign-bit refusal), a016 (the map as a halfword: the adapter's maps now include 0x1D7 and 0xFFD7), a028 (the u8 count masked: the counts of the reader are drawn up to 6).
- Equivalent (marked `expect = "equivalent"` on the original entries): a024 (the node run's `start != 0` test: a start of 0 with a count above 0 makes the original read address 0), a030 (the length argument 3 equals the slice's length in every call), a038 and a039 (the bounds stub already writes the minimum and maximum into the block on both sides; the write-back is the port's view and the port mutants c102 and c103 are caught by it), a044 (the flag 0x6B5 is `START_UNDERWATER`).
- Timeout: c131 (the corner words clamped: a box of billions of cells loops; caught as a loop).
- Caught by a unit test (12): c159 to c169 (the real reader's methods, which the oracle does not run: its reader is stubbed) and w014 (a negative water count): each is a unit-tested seam, see Unit tests.
