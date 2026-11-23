## Findings: bt_game_core::world::spatial, plan spatial_collision_list (step K0-world: core2/1E83B90.c)

Ported: `func_800AA3B4` (`LastHit::remember`), `func_800AA4D4` (`CollisionList::cells_in_box`), `func_800AA7FC` (`cells_in_int_box`), `func_800AAFEC` (`segment_bounds`), `func_800ABC58` (`swept_bounds`). `CollisionList` and `CollisionCell` (T4) are declared (the two cell queries need them); `parse`, F1, F7, F8 are the plan's rest. `func_800ABB34` and `func_800ABC0C` (cursor steps of the chunk list `D_8012798C`) have no Rust item: the `Vec` replaces the list (D-20, Q-4b1-16); not compared, no spec entry. Oracle test `world_spatial_collision_list`: green at the first run.

| Original | Rust | Cases | Traps | Mismatches |
|---|---|---|---|---|
| `func_800AA3B4` (hit) | `LastHit::remember` | 600 | 0 | 0 |
| `func_800AA3B4` (NULL) | `LastHit::remember` | 600 | 0 | 0 |
| `func_800AA4D4` | `cells_in_box` | 856 | 0 | 0 |
| `func_800AA4D4` (stopping) | `cells_in_box` | 744 | 585 | 0 |
| `func_800AA7FC` | `cells_in_int_box` | 681 | 0 | 0 |
| `func_800AAFEC` | `segment_bounds` | 600 | 0 | 0 |
| `func_800ABC58` | `swept_bounds` | 600 | 0 | 0 |

Traps: the stopping entry draws corners beyond the integers; nothing is stored before the stop, on both sides. The cell queries are compared through the scratch list `D_801277A0` (pointers into the grid object, as references) and the two output pointers; boxes cover 1 to 512 cells (the cap of 100 is reached).

B-10: `segment_bounds` (4 of 600 cases) and `swept_bounds` (5,921 of 52,872) differ with the special values on, only where `to - from` or a corner is subnormal; `b10` is set with the reason, rows in `deviations_sec5.md`. With the values off none differ.

### Deviations from the plan

| Plan id | What was done instead | Why | Evidence |
|---|---|---|---|
| F3, F4 | indices are `u16` as planned; an index beyond 16 bits (a corrupt header) panics ("collision list: a cell index beyond 16 bits") | the original's index is 32 bits; the plan's type cannot hold it | narrowed domain, no list of the game reaches it; the spec keeps indices below 512 |
| F2 | a vertex number beyond the vertex list panics ("last hit: a triangle names a vertex beyond the vertex list") | the original reads behind the list | glitch candidate, row in `deviations.md` |
| T4 | no `parse` | not a function of the original; the rest checks it against the ROM | – |

### C lookups

`func_800AA4D4`, `func_800AA7FC` (plan unclear: the clamp order and the -1 below 0), `func_800AAFEC`, `func_800ABC58` (plan unclear: the equal-ends case), `func_800ABB34`, `func_800ABC0C` (confirm they have no item): the float tests the float (-0.5 is below 0), the clamp tests lowest then highest, equal ends take the second end as the lower.

### Findings

- **[G, latent]** `func_800AA3B4`: vertex number beyond the list reads behind it.
- **[A]** the scratch list's bytes beyond the end are not observable.
- Deferred entries closed: none. Changes to code on main: none (new declarations only).

Runs: 1 oracle run until green.

## Step k1_world (wave 4b): the queries against a collision list

Ported from `g1/spatial_collision_list.md` (core2/1E83B90.c): `func_800AB0BC` (`segment_hit`,
F10), `func_800ABCE0` (`gather_sweep_candidates`, F13), `func_800AC100` (`sphere_touches`, F14),
`func_800AC638` (`sweep_hit`, F15), `func_800AC978` (`sphere_hit`, F17), `func_800AD2C8`
(`gather_floor_triangles`, F19) and `func_800AD894` (`path_is_clear`, F20), with the helpers H2
`corners_in_bounds`, H3 `segment_crossing`, H4 `plane_weights`, H6 `sphere_touches_rim`, H7
`sphere_touch_normal` and H8 `int_corners`, and the records T6 `ModelGeometry` and T7
`SweepCandidate`. The unit's three functions of `scene_map` are not ported
(`world_scene_map.md`). Oracle test `world_spatial_collision_list`: green; the specifications
and the adapter are described below. Verification kind `snapshot` confirmed for all of them
(each reads its inputs and writes the last hit, the end and the normal, or the output cursor).

| Original (entry) | Rust | Cases | Traps | Mismatches |
|---|---|---|---|---|
| `func_800AB0BC` (random lists, vertices within 100) | `segment_hit` | 3000 | 0 | 0 |
| `func_800AB0BC` (extent between 0 and 300) | `segment_hit` | 3000 | 0 | 0 |
| `func_800AB0BC` (lattice (whole numbers within 3)) | `segment_hit` | 3000 | 0 | 0 |
| `func_800AB0BC` (large triangles (normal beyond 100000)) | `segment_hit` | 3000 | 0 | 0 |
| `func_800AB0BC` (stopping (end beyond the integers)) | `segment_hit` | 3000 | 2923 | 0 |
| `func_800AC978` (random lists) | `sphere_hit` | 6780 | 0 | 0 |
| `func_800AC978` (extent between 0 and 300) | `sphere_hit` | 3912 | 0 | 0 |
| `func_800AC978` (triangles larger than the sphere) | `sphere_hit` | 4152 | 0 | 0 |
| `func_800AC978` (lattice) | `sphere_hit` | 5700 | 0 | 0 |
| `func_800ABCE0` (random lists (the count of candidates)) | `gather_sweep_candidates` | 11000 | 0 | 0 |
| `func_800ABCE0` (extent between 0 and 300) | `gather_sweep_candidates` | 5028 | 0 | 0 |
| `func_800ABCE0` (lattice) | `gather_sweep_candidates` | 9075 | 0 | 0 |
| `func_800AC638` (random lists) | `sweep_hit` | 3000 | 0 | 0 |
| `func_800AC638` (extent between 0 and 300) | `sweep_hit` | 3000 | 0 | 0 |
| `func_800AC638` (lattice) | `sweep_hit` | 3000 | 0 | 0 |
| `func_800AC100` (1 candidate) | `sphere_touches` | 3000 | 0 | 0 |
| `func_800AC100` (2 candidates) | `sphere_touches` | 3000 | 0 | 0 |
| `func_800AC100` (4 candidates) | `sphere_touches` | 3000 | 0 | 0 |
| `func_800AC100` (6 candidates) | `sphere_touches` | 3000 | 0 | 0 |
| `func_800AC100` (8 candidates) | `sphere_touches` | 3000 | 0 | 0 |
| `func_800AC100` (14 candidates) | `sphere_touches` | 3000 | 0 | 0 |
| `func_800AD2C8` (random lists) | `gather_floor_triangles` | 12600 | 0 | 0 |
| `func_800AD2C8` (lattice) | `gather_floor_triangles` | 15150 | 0 | 0 |
| `func_800AD2C8` (smallest lattice) | `gather_floor_triangles` | 5250 | 0 | 0 |
| `func_800AD2C8` (water-free lists, limit 1 to 3) | `gather_floor_triangles` | 3000 | 0 | 0 |
| `func_800AD2C8` (origin near 32760 (halfword wrap)) | `gather_floor_triangles` | 3768 | 0 | 0 |
| `func_800AD2C8` (stopping (a coordinate or the origin beyond the integers)) | `gather_floor_triangles` | 3288 | 3210 | 0 |
| `func_800AD894` (random lists) | `path_is_clear` | 7800 | 0 | 0 |
| `func_800AD894` (lattice) | `path_is_clear` | 7860 | 0 | 0 |
| `func_800AD894` (smallest lattice) | `path_is_clear` | 4125 | 0 | 0 |
| `func_800AD894` (stopping) | `path_is_clear` | 3000 | 2945 | 0 |

The B-10 special values are off (`b10`, with the reason in the entry) for every entry of
`func_800AB0BC`, `func_800ABCE0`, `func_800AC638`, `func_800AD2C8` and `func_800AD894`:
with them on, 39 of 28,776 cases (`func_800AB0BC`), 15,419 of 177,383 (`func_800ABCE0`), 858 of
490,584 (`func_800AC638`), 32,103 of 319,896 (`func_800AD2C8`) and 66,213 of 616,485
(`func_800AD894`) differ, all in a subnormal difference or product that the console flushes to
zero (the port's `truncate_to_i32` panics on a subnormal; a product that is exactly 0 on the
console is a tiny positive one on the host and the comparison with 0 flips); with them off,
none. `func_800AC978` (20,544 cases in its four entries) and `func_800AC100` (18,000) show none with them on and
keep them on. Rows in `deviations_sec5.md`.

### How the specifications are built

* **Five specification files, one adapter** (`SPECS` in `port_tests/src/world_spatial_collision_list.rs`;
  the test runs all of them; `SPATIAL_CL_ONLY` and `SPATIAL_CL_SPEC` restrict a run): the K0-world
  file, `spatial_collision_list_queries.toml` (F10, F17), `_sweep.toml` (F13, F15),
  `_sweep_candidates.toml` (F14) and `_floor.toml` (F19, F20). The state words of a file hold
  for all its functions, and the chunk list `D_8012798C` and the floor gather's cache
  `D_80127990` share a memory area, so the files could not be one. The runner's format has one
  `cases` per file, not per function. The fuzz registry (`MODULES`) takes one `SPEC` per adapter:
  the four new files are not in it; the coordinator may add an entry per file with the adapter's
  `candidate` (it handles every function of every file).
* **The collision list and the vertex list are struct inputs** (`Collision`: 27 cells of
  3 x 3 x 3 for the queries and the floor gather, 8 cells of 2 x 2 x 2 for the sweep; six
  triangles over eight vertices; the strides, the cell count and the triangle count are fixed
  and consistent so that no query reads beside the object). Four vertex layouts: coordinates
  within 100 (the draw extent 2000), an extent between 0 and 300, whole numbers within 3 (the
  lattice: ends and crossings on planes, edges and corners; planned specials of section 9),
  for F10 within 3000 (the normal's rescale at 100000 needs them), and for F17 within 40 (the face test decides). The floor gather has a further entry with water-free lists and a limit of 1 to 3 (the limit must decide). The flags are 18 random
  bits with specials; the skip mask is 0 in most cases.
* **The returned triangle** is a pointer into the case's list: the adapter turns the port's
  index into `object_ref(list, 0x18 + 4 * cells + 12 * index)` (INTERFACE section 9).
* **The chunk list is not state** (plan section 9 had `setup = ["func_800AB980"]`; see the
  deviation below): `D_8012798C` is a `u32` word fixed to the address of `D_80127990` (an area of
  0x510 bytes of the build), whose first 0x10 bytes are the block's header (`ChunkHead`,
  declared state: capacity 15). The original writes its candidates behind the header, where
  no declared object lies, and leaves junk in the slot after the last one (the triangle
  that was tested and left out): not observable (plan C10/C11). `func_800ABCE0` is compared by
  its return value and its end pointer (a `u32` that starts at the first slot's address, which
  is also what an empty list stores, so a miss of the extent and no candidates look alike; the
  callers cannot tell them apart), and `func_800AC638` end to end (its end, normal, last hit
  and result depend on every candidate). `func_800AC100` has its own file: there the block is a
  declared state block with the candidates (edges, unit normal, corners as floats, drawn
  independently), the end pointer is an input fixed per entry (1, 2, 4, 6, 8 and 14
  candidates) and nothing is written. The cells of the sweep's lists name at most one triangle
  each, so a sweep has at most 8 candidates: the fifteenth would make `func_800ABB34` allocate the
  next block, which leaves the allowed code (see the finding on `func_800ABB34`).
* **`func_800AD2C8`'s output** is a cursor object (`FloorCursor`, a pointer to the array
  behind it) and the array (`FloorOut`, twelve triangles); the adapter writes the appended
  triangles and moves the cursor (`object_ref(array, 18 * n)`), as the original does. The
  seen-triangle cache and the cell scratch list `D_801277A0` are not state (the plan: not
  observable). The limit is at most 12 (the array's size).
* **Stopping entries** (`traps = "float_to_int"`): `func_800AB0BC` (an end beyond the integers:
  nothing stored), `func_800AD2C8` and `func_800AD894` (a coordinate or the origin beyond the
  integers: nothing stored). `func_800ABCE0`, `func_800AC638` and `func_800AC978` have none:
  their box is compared with the model's extent (at most 65535) before it is converted, so no
  value of the stopping kind reaches the conversion (the entries with a far box show the early
  return, see the lattice and extent entries).
* **Library callees run for real** (`allow`): the vector helpers of `bt_core::math::vec3`, `mlAbsF`
  and `sqrtf`, `func_800B2190` (the vertex array of a vertex list), and the cell queries and the
  last hit's remembering of the K0-world step; `func_800ABB34` and `func_800ABC0C` (no Rust item)
  run for real in the sweep's entries.

### Findings

* **[A]** The three face tests divide by the plane's determinant: `func_800AB0BC` and
  `func_800AC978` without a test, `func_800AC100` after one. A zero determinant in the first two
  would give a not-a-number weight, which the console's compare stops on and the port's does
  not; the zero determinant means a zero normal, which the plane tests (`func_800AB0BC`: both ends
  on one side) and the degenerate-triangle test (`func_800AC978`) pass over before the division.
  Degenerate triangles (equal corners, collinear ones) are in the lattice entries; no case
  differed, so the assumption holds for the cases generated.
* **[A]** `func_800ABCE0`: the junk in the slot behind the last candidate is not observable; the
  port keeps only the candidates (the module doc of `sphere_query`).
* **[G, latent]** `func_800AB0BC`, `func_800ABCE0`, `func_800AC978`, `func_800AD2C8`,
  `func_800AD894`: a triangle's vertex number past the vertex list reads behind the list (the port
  panics: "collision query: a triangle names a vertex beyond the vertex list"); and a cell
  that names a cell index beyond the list's cells or triangles beyond its triangles (the port panics: "collision
  list: a cell index lies beyond the list's cells", "...names triangles beyond the list's
  triangles"). Glitch candidates, rows in `deviations.md`; unit tests, not compared (the spec's
  indices are in range).
* **[D]** `func_800ABB34` allocates the next block (50 more entries) when the fifteenth candidate
  of the first block is stored, not when a sixteenth follows (the test runs after the cursor
  has advanced); the plan's "15 candidates or fewer" is "14 or fewer" for the oracle. `func_800AC638`
  returns the hit triangle's address (the entry's `tri`), not the entry. `func_800AD2C8`'s `model`
  is the vertex list. Rows in `decomp_notes.md`.
* **[Q]** `func_800AD2C8` does not order the ends of its segment (the box is `start - origin`
  to `end - origin`): a segment whose start lies above its end on y has an empty box on y
  and finds nothing, where `func_800AD894` orders them. Reproduced. The callers (the player's
  floor search, 4c, through `GeometryWorld::gather_map_floor_triangles`) must pass the lower end first;
  they are not checked here.
* **[E]** A candidate list is a `Vec` returned by the gather (the original's end pointer);
  the cell lists of the queries are the `Vec`s of the K0-world cell functions; the last hit is
  the caller's `&mut LastHit` (state the wrappers copy in and out).
* No port mismatch was found. The oracle's mismatches while the specifications were built
  were specification errors, each fixed: missing `allow` entries (`mlAbsF`, `sqrtf`,
  `func_800EFA20`, `func_800EFA4C`: the original left the allowed code), a layout whose
  lowest and highest cell could make 27 cells where 8 were declared, and a `cases` key per function.

### Deviations from the plan

| Plan id | What was done instead | Why | Evidence |
|---|---|---|---|
| section 9, "C11's heap" (`setup = ["func_800AB980"]`, at most 15 candidates) | `D_8012798C` is a state word fixed to the address of `D_80127990`, whose first 16 bytes are a declared header; at most 8 candidates (14 would be the limit); `func_800ABCE0` compared by its count, `func_800AC638` end to end, `func_800AC100` with the block as state in its own file | a set-up function runs before the heap is served, so `func_800AB980`'s `heap_alloc` leaves the allowed code (`LeftAllowedCode`); the case's objects cannot hold the candidates without the junk of the slot behind the last one being compared | `runner/src/harness/original.rs` (`run_configured`: `run_setup` before `configure_heap`; `run_setup` allows the TU only) |
| section 9, one specification per plan | five files (the K0-world one and four new) | the state words are per file and two of them share a memory area; one `cases` per file | `VERIFICATION.md` section 4 |
| H4 in `segment_query.rs`, shared | `plane_weights` is `pub(super)` there and used by `sphere_query` | the plan puts H4 in `segment_query` and uses it from F14 and F17 | the plan's section 6 and the contract's O7 |
| T1's methods `intersects`, `contains` | an `impl SurfaceFlags` block in `collision_list.rs` | K0-D declared the type and its constants in the root file without the methods; the root file may not be changed here; the plan's section 6 puts T1 in `collision_list.rs` | K0-D's report; section 6 of the plan |
| `CollisionList::triangles_of` (declared with an empty body) | implemented; panics for a cell or a run beyond the list | glitch candidates, see the findings | the plan's declaration |
| helpers | `vertex_of`, `axes` (shared, `pub(super)` in `collision_list.rs`), `float_corners`, `boxes_meet`, `negated` (`sphere_query`), `relative_corner`, `boxes_apart` (`floor_query`) | private helpers below the planned items (the brief allows them) | – |

### C lookups

The plan's contract names what each function does and in which order but not its arithmetic;
the C of all seven functions was read for the expressions (kind: plan silent on the order of the
float operations, the comparisons and their strictness). What the C showed that the plan did not
say: `func_800AB0BC` compares the box with the extent as `int` against float (`high <= -extent`,
`extent <= low`), rescales a normal with a component above 100000 by 1e-5 before the plane
tests, divides without a test, and tests the weights `u` first and `v` only for a valid `u`;
`func_800ABCE0` normalises the normal before the two-sided flip and writes the corners before the
box test; `func_800AC100` computes the plane distance from the first corner, passes a zero
determinant over, tests the face with both ends included and then the corners before the edges;
`func_800AC638` makes `dir = end - start` before the gather (with the radius plus a half) and
copies the first normal before the bisection; `func_800AC978` tests the degenerate normal after
the normalisation and flips a two-sided normal before the plane distance; `func_800AD2C8` tests
the limit at the head of each triangle, remembers a triangle before the normal tests and stores
the corner plus the origin as a halfword; `func_800AD894` orders the ends, looks at no flags and
tests the three edges in order. `func_800AB980`, `func_800ABB34` and `func_800ABC0C` (confirm they
have no item): the block of 15 entries is 0x484 bytes, the next 50 entries 0xEE8, and the next
block is allocated when the fifteenth entry is stored. Each lookup is also a row of the
deviations only where the code differs from the plan: none does.

### Glitch candidates and narrowed domains

Two, both panics with unique messages and rows in `deviations.md`: a vertex number beyond the
vertex list ("collision query: a triangle names a vertex beyond the vertex list") and a cell or a
run beyond the list ("collision list: a cell index lies beyond the list's cells", "collision
list: a cell names triangles beyond the list's triangles"). No narrowed domain of its own (the
domains of the specifications stay inside the lists).

### Changes to code on main, declarations missing, deferred entries

Changes to code on main: the `impl SurfaceFlags` block, `ModelGeometry`, `triangles_of`,
`vertex_of` and `axes` in `collision_list.rs` (additions below K0-D's declarations; no K0-D
declaration changed); the adapter's `candidate` and the test file of `world_spatial_collision_list`
extended (the test now loops over `SPECS`). Declarations missing: none for this plan's seven
functions; the three functions of `scene_map` wait for six methods and a decision
(`world_scene_map.md`). Deferred entries closed: none (one added, in `world_scene_map.md`).

### Mutation check

Tickets w5-0001 (283 mutants) and w5-0002 (survivors only); the mutants that no case of the oracle can tell apart are marked `expect = "equivalent"` with their reason in `scripts/mutants.toml` (box rejections that only skip triangles the crossing test rejects, the plane-end boundaries, the face boundaries that the corner and edge tests repeat, the rescale threshold at exactly 100000, an equal value in a running minimum). The boundary mutants that only a unit test sees (an end exactly on a plane at the fraction, an extent exactly at a box edge, the limit exactly reached, the cache capacity of 64, the corner exactly at the radius) are `caught-unit`: they need an exact float or a list of 65 triangles that the random lists do not produce; the unit tests close them.

### Runs

Oracle runs until green: 9 (a `cases` key per function, missing `allow` entries, the layout,
the B-10 measurement, the B-10 switch, one filtered rerun, and the final one; no port
change was needed after the first run). Unit tests (`world::spatial`): 5 runs; 37 new tests (52 in `world::spatial` in all).

## Step rest_spatial_collision_list (wave 4b): the rest of the plan's file

Ported: `func_800AA2A0` (`CollisionList::cell_of`, F1), `func_800AAAE0` (`LastHit::colours`, F5), `func_800AAD28` (`LastHit::vertices`, F6), `func_800AAD80` (`CollisionList::water_triangle_count`, F7), `func_800AADE4` (`CollisionList::triangle_count`, F8), `func_800AB868` (`segment_query::model_segment_hit`, F11), `func_800AC848` (`sphere_query::model_sweep_hit`, F16) and `func_800AD1AC` (`sphere_query::model_sphere_hit`, F18), with the placed-model helpers `enter_model_space` and `leave_model_space` (H5, in `segment_query`), the wrappers' bound `ModelQueryWorld` and `CollisionList::parse` (T4's byte layout, no original function). `func_800AB980` and `func_800AB9D0` have no Rust item: the chunk list of the sweep is a `Vec` (D-20, Q-4b1-16; the table in the module doc of `sphere_query`); they have no oracle entry (their only observable effect is the heap block, which the sweep's specification fixes by hand, see the k1_world section above).

| Original | Rust | Specification | Cases | Traps | Mismatches |
|---|---|---|---|---|---|
| `func_800AA2A0` | `cell_of` | `spatial_collision_list.toml` | 600 | 0 | 0 |
| `func_800AA2A0` (stopping) | `cell_of` | same | 600 | 438 | 0 |
| `func_800AAAE0` | `LastHit::colours` (the writer's range 0 to 255) | same | 600 | 0 | 0 |
| `func_800AAAE0` (wide) | `LastHit::colours` (0 to 1000, the wrap of the low byte) | `spatial_collision_list_colours.toml` | 600 | 0 | 0 |
| `func_800AAD28` | `LastHit::vertices` | `spatial_collision_list.toml` | 600 | 0 | 0 |
| `func_800AAD80` (no cells, three cells) | `water_triangle_count` | `spatial_collision_list_counts.toml` | 2 x 600 | 0 | 0 |
| `func_800AADE4` (no cells, three cells) | `triangle_count` | same | 2 x 600 | 0 | 0 |
| `func_800AB868` (random, lattice, far or tiny models) | `model_segment_hit` | `spatial_collision_list_placed.toml` | 3 x 3000 | 0 | 0 |
| `func_800AB868` (stopping: ends beyond the integers) | same | same | 3000 | 1444 | 0 |
| `func_800AB868` (scale 0) | same | same | 3000 | 3000 | 0 |
| `func_800AD1AC` (random, lattice) | `model_sphere_hit` | same | 2 x 3000 | 0 | 0 |
| `func_800AD1AC` (scale 0) | same | same | 3000 | 3000 | 0 |
| `func_800AC848` (random, lattice) | `model_sweep_hit` | `spatial_collision_list_placed_sweep.toml` | 2 x 3000 | 0 | 0 |
| `func_800AC848` (scale 0) | same | same | 3000 | 3000 | 0 |

### How the specifications are built (this step)

* `cell_of` uses the `Grid` header of the K0-world specification and two arrays (the cell output, which the original stores axis by axis, and the position). The stopping entry draws positions up to 4e9 with the 32-bit edges among the special values; the adapter writes the output array back before it passes the stop on, so the axes stored before the stop are compared (X1). The two arrays of an entry are compared after the call also when both sides stop.
* The last hit's two getters read the state block `D_80127938` (`LastHit` layout) and write a `u8[12]` and an `f32[9]` output. The colours are drawn non-integral so that the truncation shows; the extra entry `spatial_collision_list_colours.toml` draws 0 to 1000 with the multiples of 256 around the wrap (the low byte of the converted float, plan C4). Floats below 0 are not drawn: the plan puts the domain at 0 to 255 (the one writer stores bytes) and the port's conversion is `bt_core`'s.
* The two counts read the header words (cell count at +0x10, triangle count at +0x14) and the triangles behind the cells, so the list is a struct input with the cell count fixed (0 or 3: two layouts, because the triangles follow the cells) and a triangle count of 0 to 5 over five triangles in the object, which makes the loop's bound the header's count and not the object's size. The flags are any word with the two water bits alone, together and cleared among the special values.
* The three wrappers run the query and the matrix stack for real (`callees = "function"`, `allow` lists the query's callees and the stack's: `func_80019CD4`, `func_8001980C`, `func_80019750`, `func_80019224`, `func_800193C4`, the translate, scale and rotate functions and the sine reads). The matrix stack (`D_8007B4F0`, `s_mtx_stack`; layout of `matrix_stack.toml`) and the last hit are state words; all 31 matrices and the pointer are compared after each call. The adapter's `PlacedWorld` implements `SpatialState`, `EngineWorld` (only `matrix_stack_mut` is live) and `ModelQueryWorld` over the case's two lists; it loads the stack, runs the port, and writes the stack, the last hit and the outputs back also after a stop. The test file installs the sine table (`trig::install_tables`, D-18) before the cases run. The collision lists and vertex lists are those of the k1_world specifications (3 x 3 x 3 cells for the segment and the sphere, 2 x 2 x 2 with the fixed chunk-list state for the sweep). The model is placed by a position within 50 (or within 1000 for the far-model entry), a rotation of 0 to 360 degrees (the right angles among the special values) and a scale of 0.25 to 4 (1, 0.5, 2, -1 and -0.5 among the special values: a negative scale is a legal mirror; 0.01 to 20 for the tiny-and-large entry); the lattice entries fix scale 1, position 0 or whole and rotation 0 or 90 so that ends and crossings lie on planes, edges and corners of the lattice.
* B-10: the wrappers' entries set `b10` (the subnormal special values are off), as the matrix stack's own specification and the queries' do. With the values on, the harness also enumerates the products of the special values of the eleven float inputs (60,755 cases for the lattice entry of `func_800AB868` instead of 3,000) and the lattice entry shows 2 mismatches in them (an angle or a coordinate just above 1.2e-38 flushed on the console and kept on the host; the other entries were not run to the end with the values on: the run takes more than twenty minutes). Rows for the three functions in `deviations_sec5.md`.

### Findings

* **A scale of exactly 0 stops the original in the inverse placement.** The plan's C14 says "a scale of 0 gives an infinite radius, no stop". The oracle shows otherwise: all three wrappers build the inverse of the model's placement first (`func_8001980C`), which divides 1 by the scale and raises the divide-by-zero exception; the stack is at the identity (the reset has run), no end has been moved, the radius division is never reached. The port's `MatrixStack::apply_inverse_transform` (bt_core, on main, not this unit's) computes `1.0 / scale` without a stop and carries the infinity into the matrix (the stack then holds NaN). The guard is in the wrappers' shared helper (`enter_model_space`, `segment_query.rs`): a scale of 0 stops with the console's float trap ("floating-point exception: division of 1 by a model scale of 0 (the inverse placement)") after the reset, which is what the oracle compares (three entries, 3 x 3000 cases, all stopping). The bt_core function itself is for the coordinator: either `apply_inverse_transform` stops for a scale of 0 (its own specification does not draw 0), or it stays and the wrappers' guard is the only place. Row in `deviations.md` (glitch candidate: the original stops, the port panics at the same place).
* The wrappers' two transform functions differ in name only: `func_800AB868` moves points with `func_800193C4` and the other two with `func_80019224`; both are `MatrixStack::transform_point` (same computation, the second copies its input first, `matrix_stack.toml`). Row in `decomp_notes.md`.
* The original's `func_800AA2A0` converts and clamps axis by axis and stores each axis before it converts the next (X1); the port does the same through `&mut IntVec3`.
* `func_800AAAE0` stores each converted float as a byte (the low byte of the unsigned conversion); a colour of 256 stores 0.
* The wrappers' hit path (the oracle compares it): a hit moves the end (or the centre), the three remembered vertices and the normal back; the normal is turned by the rotation alone (scale 1, no position). A miss leaves the end, the normal and the last hit as the query left them and the stack at the model's inverse placement.

### Deviations from the plan

| Plan id | What was done instead | Why | Evidence |
|---|---|---|---|
| `ModelQueryWorld` (`SpatialState + ModelWorld + EngineWorldAdditions`, no methods) | `SpatialState + EngineWorld` with two required methods, `collision_list(&self, ModelSectionRef) -> &CollisionList` and `vertex_list(&self, VertexBufferRef) -> &VertexList` (D-4b-5, declared on the wrappers' own bound) | `EngineWorldAdditions` is not on main (`EngineWorld::matrix_stack_mut` is); `ModelWorld` has no `collision_list` or `vertex_list` (the manager plan lists them as additions to `ModelWorld`; they are not on main, in none of the checkouts); a required method on `ModelWorld` would change every `ModelWorld` implementor (about 45 test worlds and the `unreached_model_*` macros of stage F's `test_stubs.rs` and the runner's copies), which the brief puts out of reach of this unit | `grep -rn "fn collision_list\|fn vertex_list"` on main and in this tree: no trait method; `EngineWorldAdditions`: no item |
| H5 `hit_to_world` (the vertices, then the normal) | `leave_model_space` (and `leave_with` over a stack, for the unit test): the end (or centre), the vertices and the normal; `enter_model_space` for the first half | all three wrappers also move the end back, in the same sequence of stack operations, between the reset and the vertices; one helper holds the whole second half | the C of the three wrappers (C lookups) |
| C14: "a scale of 0 gives an infinite radius, no stop" | a scale of exactly 0 stops with the float trap, in `enter_model_space` | see the first finding | oracle: the original stops in `func_8001980C`, the port's matrix stack does not |
| T4 `CollisionList::parse` (not in this unit's list of functions) | ported (the offsets of the section; a section shorter than its header's counts panics, "collision list: the section is shorter than its header says"); a unit test builds a section by hand; **not checked against real models (I9)** | the K0-world step left it ("the rest checks it"); it is the only place with the list's offsets and the world that implements `ModelQueryWorld::collision_list` needs it | unit tests `a_section_is_parsed_big_endian_with_the_triangles_behind_the_cells`, `a_section_cut_short_panics` |
| `ModelQueryWorld`'s two methods are not on `ModelWorld` | see the first row | | |

### C lookups

| Function | Kind | What the C showed that the plan did not say |
|---|---|---|
| `func_800AB868`, `func_800AC848`, `func_800AD1AC` | plan unclear (the order of the stack operations) | Each begins with `func_80019CD4` (reset) and `func_8001980C(pos, rot, scale, 0)` (the inverse placement) and moves the ends with `func_80019224` or `func_800193C4`; on a hit it resets again, builds `func_80019750(pos, rot, scale, 0)`, moves the end (or centre), then the three remembered vertices in place, resets again, builds `func_80019750(0, rot, 1.0, 0)` and turns the normal in place. The sweep and the sphere divide the radius by the scale; the segment has none. A miss returns before the second reset. |
| `func_800AA2A0` | plan unclear (X1 and the clamp) | The cell edge is tested first (0: all three axes 0 and the position is not read); then per axis: the float is compared with 0 (not the integer: -0.5 is below), the truncated value divided by the edge, one less below 0, clamped to the header's lowest then highest (the extra copy of the pointer is a matching device, no meaning). The clamped value is stored, not counted from the lowest cell (unlike the box queries). |
| `func_800AAAE0`, `func_800AAD28` | plan unclear (what is stored) | The colours go through a `u32` cast and are stored as bytes (the low byte); the vertices are copied with `func_800EE7F8`, three vectors from `D_80127938`. |
| `func_800AAD80`, `func_800AADE4` | confirm | The count tests `flags & 0x20020` over the triangles from `+0x18 + 4 * cells` to `+ 12 * count`; the triangle count is the header's halfword at +0x14. |

### Glitch candidates and narrowed domains

One: a model scale of exactly 0 in the three wrappers (panic "floating-point exception: division of 1 by a model scale of 0 (the inverse placement)", row in `deviations.md`). `CollisionList::parse` panics on a section shorter than its header says (message above); `cell_of` and `colours` stop with the float trap where the original does (a coordinate or colour that does not convert). No narrowed domain.

### Changes to code on main, declarations missing, deferred entries

Changes to code on main: additions only, below K0-D's and the earlier steps' declarations: `CollisionList::{parse, cell_of, water_triangle_count, triangle_count}` and `LastHit::{colours, vertices}` in `collision_list.rs`; `ModelQueryWorld`, `model_segment_hit`, `enter_model_space`, `leave_model_space`, `leave_with` in `segment_query.rs`; `model_sweep_hit`, `model_sphere_hit` in `sphere_query.rs`; module docs of the three files; unit tests in all three. No existing declaration changed. The specification `spatial_collision_list.toml` has three new entries and a header note; four new specification files (`_colours`, `_counts`, `_placed`, `_placed_sweep`); the adapter `world_spatial_collision_list.rs` has the `PlacedWorld` and the new arms, the test file installs the sine table; no new adapter module (nothing for `lib_rs.txt`). Declarations missing: `ModelWorld::collision_list` and `ModelWorld::vertex_list` (declared instead on `ModelQueryWorld`, see the deviations); `EngineWorldAdditions` (the plan's name; `EngineWorld` serves). Methods added to traits: `ModelQueryWorld::collision_list`, `ModelQueryWorld::vertex_list` (no stubs: no other world implements the new trait; the adapter's `PlacedWorld` does). Deferred entries closed: none; none added (`func_800AB980` and `func_800AB9D0` stay replaced by `Vec`, as in `core.toml`).

### Mutation check

Ticket w5-0001: 94 mutants over the eight functions and the shared helpers (`cell_of` 21, the last hit's getters 11, the two counts 8, the shared placed-model helpers 22 (stack reset, each argument of the inverse and of the placement, each vertex, the normal's steps, the stored vertices), the three wrappers 10, 12 and 10: the start and end moved from each other, the query reading the world's ends, the radius divided, multiplied or not, one step more, the skip mask dropped, the spare last hit, the last hit not stored, moved back on a miss, on every call, never): 89 caught, 5 survived, none build-error or not-applied. Survivors:

* id 4 (`cell_of`: the one-cell test `<= 0` for `== 0`) and ids 9, 10 (the clamps `<=` and `>=` at equality, which assign the value the axis already has): equivalent (4 on the domain: the cell edge is a halfword of the header, never negative in a list of the game; 9 and 10 on the code).
* id 24 (`colours`: `truncate_to_i32` for `truncate_to_u32`): equivalent on the domain (the conversions differ only for a negative float; the last hit holds bytes, 0 to 255).
* id 41 (`enter_model_space`: the scale test `<= 0.0` for `== 0.0`): a gap of the first specification (no negative scale was drawn). Closed by adding -1.0 and -0.5 to the special values of the scale in the three wrappers' general entries; the rerun is ticket w5-0002 (`--only 4,9,10,24,41`, the first four carry `expect = "equivalent"` with their reason in `scripts/mutants.toml`), whose result is in the final answer (a report written before it cannot hold it without going stale).

The mutants of `parse` are not in the job: no oracle entry reaches it; its unit tests (a section built byte by byte, a cut-short section) are its check.

### Runs

Oracle runs until green: 5 (the first run of the five simple functions was green; the wrappers needed the sine table in the test file and the scale-0 guard, then the B-10 field was dropped). Unit tests (`world::spatial`): 4 runs; 10 new tests (one for the wrapper helpers, the section parser twice, the cell function three times, the last hit's getters, the counts). Gate runs: see the final answer.
