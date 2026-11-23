## Findings: bt_game_core::subsystems::collision, plan collision (step K0-world: core2/1EA0210.c, 1EA5130.c, 1EC3810.c)

Ported: `func_800C6A7C`, `func_800C6B78`, `func_800C6C94` (`segment_hit`, `sweep_hit`, `sphere_hit`), `func_800C69FC` (`hit_owner`), `func_800CB854` (`querier`), `func_800EA600`, `func_800EA614` (`set_marker_hit_hook`, `clear_marker_hit_hook`), all in `subsystems/collision/cube_props.rs`. Oracle test `subsystems_collision` (own populate: registries of 0 to 8 whole entries, vectors in one object): green at the first run after two adapter fixes (an end pointer missing in `hit_owner`; two hook functions merged by the compiler: bodies now differ).

| Original | Rust | Cases | Mismatches |
|---|---|---|---|
| `func_800C6A7C` | `segment_hit` | 600 | 0 |
| `func_800C6B78` | `sweep_hit` | 600 | 0 |
| `func_800C6C94` | `sphere_hit` | 600 | 0 |
| `func_800C69FC` | `hit_owner` | 600 | 0 |
| `func_800CB854` (no out / out) | `querier` | 600 + 600 | 0 |
| `func_800EA600` | `set_marker_hit_hook` | 600 | 0 |
| `func_800EA614` | `clear_marker_hit_hook` | 600 | 0 |

### Deviations from the plan

| Plan id | What was done instead | Why | Evidence |
|---|---|---|---|
| F1-F14, F35 file | the functions stand in `collision/cube_props.rs`, not the root `collision.rs` | step rules forbid editing a root file | plan section 6 vs the brief; the coordinator may move them |
| F16-F18 (cube props provider) | the `CubeProps` arm calls the up-calls of a new trait `CubePropsQueries`, and `CollisionEnv` is `CollisionState + GeometryWorld + CubePropsQueries` | F16-F18 are the plan's rest, not on main | the rest replaces the trait by direct calls |
| F35 | none (`Option` hook as planned); a NULL hook keeps no argument | NULL with an argument has no form | module doc |

Missing declaration: none beyond the above. Narrowed domain: the querier's pair is mapped only for (0,0), (1, slot), (3..7, actor); other pairs are not generated. The provider tests write nothing to `to`/`normal` (stub limit, INTERFACE section 9).

### C lookups

`func_800C6A7C` and its twins (plan clear), `func_800CB854`, `func_800EA600/614` (confirm the word layout of `D_80132DD0`): hook word then argument; no surprises.

### Findings

- Glitch candidates: none in this step. Deferred entries closed: none. Changes to code on main: none.

Runs: 3 oracle runs until green.


## Findings: bt_game_core::subsystems::collision (the query core; wave 4b, step rest_collision_core, plan g2/collision.md; core2/1EA0210.c, 1EA5130.c, 1EA6B20.c and the collision part of 1EC3810.c)

Ported: the plan's 20 remaining functions. Module root `subsystems/collision.rs`: `func_800C6920` (`floor_height_or_default`), `func_800C696C` (`floor_height_between`), `func_800C6A28` and `func_800C6A08` (`register_provider`, one Rust function: the variant carries the owner getter), `func_800C6A60` (`init_collision`), `func_800C6A68` (`reset_providers`), `func_800CB840` (`set_querier`), `func_800CB870` (`clear_querier`). `subsystems/collision/cube_props.rs`: `func_800CD230` (`set_query_margin`), `func_800CD23C`, `func_800CD3A8`, `func_800CD544` (`cube_props_segment_hit`, `cube_props_sweep_hit`, `cube_props_sphere_hit`), `func_800EA628`, `func_800EAA2C`, `func_800EADFC` (`cube_segment_hit`, `cube_sweep_hit`, `cube_sphere_hit`), `func_800EB350` (`misses_bounds`), `func_800CD6B4` (`sphere_path_hits_marker`), `func_800CD820` (`first_marker_on_sweep`), `func_800CDBA8` (`markers_hit_by_spheres`), `func_800CDFA8` (`marker_hit`). The plan's helpers F19, F21, F22, F25, F29 to F31 and F33 are private functions of `cube_props.rs`; F14 (`source_bit`) is a private function of the root.

**Moved first (the coordinator's exception).** K0-world's `segment_hit`, `sweep_hit`, `sphere_hit` (with their loop `ask_providers` and `provider_owner`), `hit_owner`, `querier`, `set_marker_hit_hook` and `clear_marker_hit_hook`, with their docs, tests and the module doc's table, went from `cube_props.rs` to the root `collision.rs`, which the plan's section 6 names. So did `CollisionEnv` (the registry's bound). Three imports in `collision/{area,queries,mover}.rs` changed from `super::cube_props::` to `super::`; the adapter's imports changed with them. The `CubePropsQueries` stand-in stays (D1 below).

Files: the Rust above; `collision.toml` (module now the root: the K0-world entries stand, new entries for F1, F2, F8 (two), F9, F10, F11, F13, F15 and F34) and the new `collision_cube_props.toml` (F16 to F18, F20, F23, F24, F26 to F28, F32, with boundary entries; overlay `gsproplookup` further, no primary overlay); the adapter `port_tests/src/subsystems_collision.rs` (extended: `Rng`, `SPECS`, the registry's new arms) and its new private submodule `subsystems_collision/props.rs` (the scene and the world of the cube props' queries); the oracle test `subsystems_collision.rs` loops over both specifications.

### Per function

All entries run 600 cases, 0 mismatches. "Traps" are cases where the original stops on a float trap and the port panics (declared `traps = "float_to_int"`).

| Original | Rust | Cases | Traps | Traps and notes |
|---|---|---|---|---|
| `func_800C6920` | `floor_height_or_default` | 600 | 0 | B-10 (the offset sums). The stubs write the segment's end (in and out): the height is the end's y after the last provider |
| `func_800C696C` | `floor_height_between` | 600 | 0 | as above; the height is stored through the out pointer on a hit only |
| `func_800C6A28`, `func_800C6A08` | `register_provider` | 600 + 600 | 0 | a registry of 0 to 7 entries; the map's four words or the cube props' three and a 0; the end pointer and the entry's words compared |
| `func_800C6A60` | `init_collision` | 600 | 0 | an empty function |
| `func_800C6A68` | `reset_providers` | 600 | 0 | registries of 0 to 8 entries: the end pointer and the owner only |
| `func_800CB840`, `func_800CB870` | `set_querier`, `clear_querier` | 600 + 600 | 0 | the pairs (0, 0), (1, slot below 4), (3 to 7, index below 8) |
| `func_800CD230` | `set_query_margin` | 600 | 0 | the float word |
| `func_800CDFA8` | `marker_hit` | 600 | 0 | the list drawn at random (pointers to objects or NULL); the sphere's byte stored as a word |
| `func_800CD23C` | `cube_props_segment_hit` | 600 | 0 | the cube range, the cubes at coordinates (z, y, x) and the outside cube are stubs; the per-cube functions run for real |
| `func_800CD3A8` | `cube_props_sweep_hit` | 600 | 0 | x, y, z outermost first; B-10 as F16 |
| `func_800CD544` | `cube_props_sphere_hit` | 600 | 0 | the point passed twice to the cube range |
| `func_800EA628` | `cube_segment_hit` | 600 | 0 | model props (touch, load in the player's mode, the bounds test, the solid bit, the model query, the end of use) and marker props (custom hook or the actor's model, the hook, the model's set-up and the carry in the player's mode) |
| `func_800EAA2C` | `cube_sweep_hit` | 600 + 600 | 0 | with a hit hook, model props' heads are slot-plus-one words (G2); a boundary entry puts every actor at the origin: reach 10 equals 15 minus the radius 5 |
| `func_800EADFC` | `cube_sphere_hit` | 600 + 600 | 0 | as the sweep, boundary entry as the sweep's |
| `func_800EB350` | `misses_bounds` | 600 | 0 | the actor's model is measured first (a stub) |
| `func_800CD6B4` | `sphere_path_hits_marker` | 3 x 600 | 0 | random and boolean hit-test answers, and the bounds' boundary (squared distance 25 against reach squared 25: a miss) |
| `func_800CD820` | `first_marker_on_sweep` | 3 x 600 | 76 | the stopping inputs: radius 0 or a quotient out of range; a boundary entry with the segment (-5, 0, 0) to (5, 0, 0), radius 5 and targets whose bounds meet the middle exactly |
| `func_800CDBA8` | `markers_hit_by_spheres` | 5 x 600 | 0 | one to four spheres; boundary entries for the per-sphere test and for the set's test |

### Deviations from the plan

| Plan id | What was done instead | Why | Evidence |
|---|---|---|---|
| D1: F3 to F5 call F16 to F18 directly (section 5, R-reach) | `CubePropsQueries` stays as the registry's up-call for the `CubeProps` arm; the concrete world forwards each method to the function of the same name in `cube_props.rs` (one line each). The coordinator's note says the trait goes | six specifications and adapters of the other units of this module (`collision_resolve*.toml`, `collision_volumes_target.toml` and their adapters) run the registry's functions for real with `func_800CD23C`, `func_800CD3A8` and `func_800CD544` as stubs; a direct call would make each of them run the per-cube queries and need the whole scene of this unit; the registry is the one place that chooses the arm | the adapters of `subsystems_collision_resolve.rs` and `subsystems_collision_volumes/area.rs` implement the trait. **Decision for the coordinator**: drop the trait (and rewrite those specifications) or keep it |
| F6 `CollisionEnv` of the plan names eight bounds | `CollisionEnv` (the root) is the registry's bound (state, map queries, `CubePropsQueries`); `CubePropsEnv` (`cube_props.rs`) is the per-cube functions' bound: `CollisionState + ActorWorld + HandlerWorld + FrameworkWorld + ModelWorld + GridWorld + GeometryWorld + PhysicsWorld` | the plan's stand-in traits are the real ones of K0-D | compiles |
| F26 private | `misses_bounds` is `pub` | it is a ported function with an oracle entry | the adapter calls it |
| F8 `register_provider<W: CollisionEnv>` | bound `CollisionState` | it needs the state only | compiles |

### Declarations added (D-4b-5)

`FrameworkWorld` (4a's F40) got four required methods, each with the original's name in its doc: `measure_model` (`func_80103328`), `acquire_resources` (`func_80103508`), `model_of` (`func_801039E4`) and `custom_hit_bounds` (`_subaddiecustomhits_entrypoint_5`). The grep of the trait names and the methods under `crates/` and `port_tests/` found no other declaration. `FrameworkWorld` has no generated stub macro; the eight implementors (`progress.rs`'s `LogWorld` and seven adapters' worlds) got an unreached body each. No other trait changed; `carry_contact` (`PhysicsWorld`), `model_section`, `asset_if_cached`, `cached_asset`, `end_asset_use`, `model_vertices`, `vertex_radii`, `custom_hits`, `cached_model_of`, `vertices_for`, `marker_bounds`, `cube_range`, `cube_at_coordinates`, `outside_cube` and `model_*_hit` were on main.

### Glitch candidates and narrowed domains

* G1: the 33rd marker hit of `markers_hit_by_spheres` panics ("collision: more than 32 marker hits"); unit test. DEVIATIONS row.
* G2: the sweep hands the hook a model prop's head read as a marker; the port reads it as `CubeProp::marker` does (slot plus one) and panics for a word beyond the pool ("a marker's prop holds its marker's slot plus one"). The oracle draws such heads only while a hook is registered. DEVIATIONS row, glitch candidate.
* G3: a segment hit in querier mode 1 with an asker that is no player panics ("collision: the querier of mode 1 asks as no player"); unit tests. DEVIATIONS row.
* `marker_hit` with an index of 32 or more panics ("collision: the marker hit list has 32 places"); `register_provider` for a ninth provider panics ("collision: more than eight providers"); `markers_hit_by_spheres` with no sphere or with radii of another count panics (an assert, unique message). Narrowed domains, DEVIATIONS rows for the first two.

### Assumptions \[A\]

* The model table of the overlay gsproplookup is drawn in the ids 0 to 11 (an asset object per id); the port passes the id as the low 16 bits of the table's signed halfword, the original as a sign-extended word: the two agree for the ids the ROM table holds (non-negative).
* The asset cache's three wrappers `func_800BFC34`, `func_800BFC54` and `func_800BFC74` run for real and the callees `func_800D674C`, `func_800D6B0C` and `func_800D62E4` are the stubs, so the log has one name for the end of a use (the model's and the actor's alike).
* A model prop's collision section and vertex list (`func_800B2720`, `func_800B2840`) and the list's radii (`func_800B2354`) run for real: the adapter answers from the model object's bytes, a pointer into the object.
* `func_800CD23C` and the other provider tests of the cube props are called through the registry only in this unit's specification of the registry (`CubePropsQueries`, D1).
* The carry contact (`func_800EA400`) is reached in about 1 case of 100 (it needs the player's mode, a hit on a marker with a surface attachment): the mutation check says whether the entries see it.

### C lookups

The plan has no bodies, so the C was read for every function (the plan is silent on orders, stop points and the bit fields; kind "plan unclear" for all of them). What the C showed that the plan did not say: the two marker searches both shift by `mode + 31` (the plan's section 7 says `mode - 1` for one); the segment query checks the custom hook before `pending_delete`, the sweep and the sphere after it; the static prop's segment query alone loads an asset (querier mode 1) and sets the `solid` bit; the sphere query alone does not end the asset's use; the sweep's hook gets the prop's head (G2); `func_800CD820` places its first sphere at the asker's centre plus the start plus the centring offset; `func_800CDBA8` asks the marker's custom table once per candidate, after the handlers. All are in the code's docs.

### Findings

* Core functions on main (K0-world): no fault found. Its spec's remark that a stubbed provider cannot change `to` is out of date: an `inout` out-parameter (I16) writes it (used here by the new entries for F1 and F2, and by the model queries).
* Deferred entries closed: none. Changes to code on main: the moves above; `CubePropsQueries` and `CollisionEnv` as in D1.
* Runs: about 30 oracle runs until green (registry arms first, then one function at a time), 3 gate runs (the first red on `cargo fmt --check` only).

### Mutation check

First job (w8-0001, 199 mutants over all functions): 182 caught, 7 caught-unit, 10 survived. Judged:

* Equivalent or limits of the harness (now flagged `expect = "equivalent"`): the three "last hit wins" mutants of F16 to F18 (every cube the stub hands out is the same object, so every visit answers alike; the harness gives a stub the same value in each call); F26's segment reversed (the bounding test is symmetric in the ends); F28's factor (both factors of `D_801259A0` are 1.1f); and three mutants that were no-ops (`CubeRef(cube.0 + 0)` in F20, F23, F24; a statement added to `custom_hits_of`), dropped from the file.
* A gap in the specification, closed: F28's distance from the first sphere (every candidate shared the stub's one bounds centre; the stub now draws a centre per call, `per_call = 6`). F8, F10 and F13: the adapter wrote only the new entry, the end pointer and the asker of the call (m007, m008 and the weaker m012); it now writes the whole registry list and the end pointer from the port's list, and the F13 mutant asks slot 1.
* Only a unit test can see them (the original corrupts memory there): the ninth provider (F8), the 33rd marker hit (G1), the 33rd place of `marker_hit`, and `spheres_bound`'s factor (the oracle's set bound is checked through the boundary entry; the unit test pins which factor).

The last job re-ran these ids only (`--only`); its ticket and result are in the final answer.

### Integration

`integration/`: `mapping.toml` (the four TUs), `deviations.md` (5 rows), `deviations_sec5.md` (4 rows), `decomp_notes.md` (4 rows). No `types.toml` (no new catalogue entry: `MarkerHits`, `BoundFactors` and the querier are K0-D's), no `deferred.toml`, no `cargo_deps.txt`, no `lib_rs.txt` (the adapter module is on main; its helper `props` is a private submodule).
