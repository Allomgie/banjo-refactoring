## Findings: bt_game_core::world::spatial::{map_query, world_bounds}, plan spatial_map, rest part (`rest_spatial_map`: core2/1E97EF0.c and core2/1E72180.c)

Ported from `g1/spatial_map.md` (18 functions): into `world/spatial/map_query.rs` the thirteen functions of the map's queries, into `world/spatial/world_bounds.rs` the player's world-bounds check.

| Original | Rust |
|---|---|
| `func_800BE600` | `probe_ground_height` (F2) |
| `func_800BEA64` | `ground_height_below_ignoring_water` (F3) |
| `func_800BEB4C`, `func_800BEB58` | `map_hit_model`, `set_map_hit_model` (F4, F5) |
| `func_800BED50` | `ground_height_below` (F6) |
| `func_800BED70`, `func_800BEE40` | `gather_map_floor_triangles`, `map_path_is_clear` (F7, F8) |
| `func_800BEF00`, `func_800BF0E0`, `func_800BF228`, `func_800BF340` | `map_segment_hit`, `map_sweep_hit`, `map_sphere_hit`, `map_ray_hit` (F9 to F12, helpers H1, H2 and the private `layer_query`, `with_layer_geometry`) |
| `func_800BF444` | `register_map_collision` (F13) |
| `func_800BFA1C` | `in_map_bounds` (F14) |
| `func_80098898` | `init_world_bounds` (F16), with `WorldBoundsMargins::for_map` (H3) |
| `func_800989E4` | `check_world_bounds` (F17), with `leave_world` (H4) |
| `func_80098B4C`, `func_80098B5C` | `WorldBoundsCheck::set_enabled`, `::corners` (F18, F19) |
| `func_80098890` | dropped (F15, the block's size; D-20) |

Oracle test `world_spatial_map`: five specifications, all green.

### How the specifications are built

* `spatial_map.toml` (3000 cases per entry): the map's block `D_801285B0` (the two layers' records, the sections' byte, the opaque box, the hit model) and the last hit; the layers' queries run for real (`allow`), the sections' queries, the leaf's set-up and the provider list are stubs; the vectors are objects of the case so the stubs' arguments log where they lie (the ray's end is a local: `STACK`). Each layer is a list of one cell and two triangles over four vertices of a big quad whose heights are drawn from -100 to 100, so that the layers hit in a good share of the cases (segment: about 560 hits of the opaque, 1350 of the translucent layer, 1460 of the sections of 6000; the sphere and the sweep fewer). Which source made a hit is told by the halfword at +6 of the triangle (0, 1, and the adapter's tag 2 for a sections' hit), which the original never reads. The sections' stubs hit or miss per call (I23).
* `spatial_map_sweep.toml`: the sweep alone, because it needs the sweep's chunk list as state (`D_8012798C`, `D_80127990`), which the floor gather uses as its cache.
* `spatial_map_path.toml`: the path test on a flat quad, one entry per directed edge (the layer blocks only for an edge equal to the segment reversed).
* `spatial_map_probe.toml`: the probes over a fixed map (one triangle whose vertex heights are drawn from -32768 to 300) and the seed as state; the seed counts the draws, which shows the number of casts.
* `spatial_map_bounds.toml`: the player is an object (the block pointer at +0xBC, the index at +0x184), the margins table `D_80117EC0` is ROM (21 halfwords), every callee is a stub; one entry per row of the table and for another map (init), and one per sections' answer (0, 1, 2) and transformation (clockwork Kazooie, Kazooie in party mode 3, Kazooie in another mode, another transformation) for the check (12 entries).

### Results per function

| Original | Rust | Cases | Traps | Mismatches |
|---|---|---|---|---|
| `func_800BE600` | `probe_ground_height` | 3056 | 0 | 0 |
| `func_800BEA64` | `ground_height_below_ignoring_water` | 3008 | 0 | 0 |
| `func_800BED50` | `ground_height_below` | 3008 | 0 | 0 |
| `func_800BEB4C` | `map_hit_model` | 3000 | 0 | 0 |
| `func_800BEB58` | `set_map_hit_model` | 3004 | 0 | 0 |
| `func_800BED70` | `gather_map_floor_triangles` | 3030 | 0 | 0 |
| `func_800BEE40` | `map_path_is_clear` | 3005 + 12 x 405 (flat quad) | 0 | 0 |
| `func_800BEF00` | `map_segment_hit` | 3010 + 3006 (mask holds all five materials) | 0 | 0 |
| `func_800BF0E0` | `map_sweep_hit` | 3200 | 0 | 0 |
| `func_800BF228` | `map_sphere_hit` | 3040 | 0 | 0 |
| `func_800BF340` | `map_ray_hit` | 3040 | 0 | 0 |
| `func_800BF444` | `register_map_collision` | 3000 | 0 | 0 |
| `func_800BFA1C` | `in_map_bounds` | 3020 | 0 | 0 |
| `func_80098898` | `init_world_bounds` | 4 x 300 | 0 | 0 |
| `func_800989E4` | `check_world_bounds` | 12 x 300 | 0 | 0 |
| `func_80098B4C` | `WorldBoundsCheck::set_enabled` | 306 | 0 | 0 |
| `func_80098B5C` | `WorldBoundsCheck::corners` | 336 | 0 | 0 |

Traps: none of the cases traps (ends and stub results stay within 200 units; the box test's specials at 1e10 only compare). Verification kind `snapshot` confirmed for both TUs (every function reads the block or the lists and writes them or calls stubs).

Mismatches found while writing the specifications (all in the specification or adapter, none in the port): the sweep and the floor gather share `D_80127990` (the chunk list is state only in the sweep's own file); the ray needs `func_800EF334` and `func_800AB0BC` allowed; the vertex list's count word is twice the number of vertices; a list of random cells gave almost no layer hits, so the lists became one cell and two triangles.

### Methods added to service traits (D-4b-5)

* `PartyWorld::is_controlled(&mut self, player: PlayerSlot) -> bool` (`func_8008DAA8`, 4c's `is_controlled`; `actors/player/party.rs`).
* `SessionWorld::return_to_replay_menu(&mut self)` (`_gcfrontend_entrypoint_12`; `session.rs`).
* `MovementWorld::set_physics_mode(&mut self, player: PlayerSlot, mode: i32)` (`baphysics_set_type`, 4c's `set_physics_mode`; `actors/player/movement.rs`; the mode is the word, 4c's `PlayerPhysicsMode` is not on main).

No `k0d_*` macro covers these traits, so no stub macro changed; each test world that implements one of the traits got an unreached body: in the crate `world/transit.rs`, `subsystems/dialog.rs` and `actors/framework/population.rs` (`SessionWorld`), in the runner 17 impls (listed by `grep` for `PartyWorld for`, `MovementWorld for`, `SessionWorld for` in `port_tests/src`). The other methods the check calls exist on main (`PlayerWorld::player_own_position`, `interrupt_player`, `party_mode`, `player_transformation`, `SessionWorld::in_multiplayer`, `in_replay_mode`, `TransitWorld::return_to_map`, `SceneWorld::section_check`, `play_bounds`, `init_map_model`, `CollisionWorld::register_provider`); stage F's `PlayerWorld` stands in for 4c's `StateMachineWorld`/`PlayerWorld`, so `BoundsCheckWorld` is `SceneWorld + PartyWorld + MovementWorld + SessionWorld + PlayerWorld + TransitWorld`.

### Deviations from the plan

1. **Bounds of the worlds (§5 declarations):** `MapQueryWorld` is `ModelQueryWorld + SceneWorld + GeometryWorld` (the plan's `SpatialState + SceneWorld + GeometryWorld + ModelWorld + EngineWorldAdditions`): the lists come from `ModelQueryWorld::collision_list`/`vertex_list` on main (coordinator's note 13), the random numbers from `EngineWorld::rng_mut`. Evidence: the declarations on main. `BoundsCheckWorld` as above (no `StateMachineWorld` on main). `init_world_bounds` takes `SpatialState` instead of the plan's `WorldBoundsTable` stand-in ("stands for `world.spatial().bounds_margins`").
2. **F7, F8 read the layer's lists through `with_layer_geometry`** (a private helper beside H1, H2) and H1/H2 are as planned; sweep and sphere share the helper `layer_query`. Allowed (private helpers).
3. **Constants of 4c** (`KAZOOIE`, `CLOCKWORK_KAZOOIE`, the two interrupts, `FALLING_OUT`, the party mode 3) are `pub const` in `world_bounds.rs`, with 4c's values; 4c's types are not on main.

### C lookups

* `func_800BEF00`, `func_800BF0E0`, `func_800BF228`, `func_800BF340`, `func_800BED70`, `func_800BEE40`, `func_800BFA1C`, `func_800BE600` (unverifiable: none; read for the spec): the sections' stub argument orders, the model each query stores (`record[1].model` at +0x38, `record[0].model` at +0xC), and which argument is the normal. The plan was right in every row.
* `func_800989E4`, `func_80098898`: argument order of the stubs (the player is passed to `func_8008DAA8`, `func_800A3274`, `func_8009C128`, `func_800A05DC`, `baphysics_set_type`), the table walk. Plan right.
* Survivor lookups: see the mutation check.

### Findings

* **[G, latent]** a layer with its collision byte on but no collision list or vertex set makes the original read through NULL; the port panics ("the map's layer has collision on but no collision list or vertex set"). Glitch candidate; `deviations.md`; not compared, not unit-tested (a unit test would need a full world of five traits).
* **[G, latent]** the margins table's walk has no bound; `WorldBoundsMargins::for_map` panics ("the world-bounds table has no row for the map and no row with map 0"). Glitch candidate; `deviations.md`; unit test.
* **[D]** `func_800BEA64`, `func_800BED50` (no result, the float stays in `$f0`), `func_800BF340`'s length and `func_800BF228`'s radius (integers used as floats), `func_800BEE40`'s three words from the frame (its first three arguments; the stub log confirms), `func_800989E4`'s argument-less callees, `func_80098B4C`/`5C` (`int` without a result). `decomp_notes.md`.
* **[E]** `func_800BEF00`'s two branches become F9 with H1 and H2; the model of the last hit is `SceneWorld` state (`last_hit_model`), written at the same places as the original (also when the sections made the hit, and not when the sections answer the second time).
* **[A]** the last hit is copied out of the state before each layer's query and stored back after it, as the placed-model wrappers do; the oracle compares it after every call. The `unknown_06` tag the adapter uses to tell the source of a hit is not read by the ported queries (checked by the oracle's pass on all five specifications).
* **[A]** the loop of the probe to 51000 below cannot hit beyond 32768 (halfword vertices): the later casts are compared by the seed only.
* Narrowed domains: the vertex-set byte is 0 or 1 (`scene_map`'s decision; `map_layer_geometry` has chosen the set). No other narrowing.
* Deferred entries closed: none (none named). Changes to code on main: the three trait methods above and the explicit bodies in test worlds; `world_bounds.rs` module doc and `map_query.rs` (skeletons) replaced by the ports; `mapping/types.toml`: three entries completed (`types.toml` fragment).
* Helper modules of the adapter: `world_spatial_map/query_world.rs` and `world_spatial_map/bounds_world.rs` are submodules of `world_spatial_map.rs` (generated `unreachable!` bodies of the traits' other methods): no separate `pub mod` line. `lib_rs.txt` holds `pub mod world_spatial_map;`.

### Mutation check

Mutants: 173, written in `scripts/mutants.toml` (every constant of the probe, the order and the tests of F9 to F11, the models stored, the ray's vector steps, the box test, the margins, the checks' conditions and constants), one target (the whole oracle test, 5 specifications) and the crate's `world::spatial` unit tests.

**Round 1 (ticket w5-0001, 173 mutants):** 155 caught, 1 timeout (the probe's loop that never steps: a hang, caught), 11 survived, 6 build-error (five `build over 600 s`: the machine's memory guard held the builds up, the constants of the probe's first cast and steps; one mutant of mine that did not compile).

Survivors of round 1:

| Mutant | Verdict | Why |
|---|---|---|
| `path: layer gets no limit` (46) | gap, closed | the layer's path test blocks only for an edge equal to the segment reversed, which random lists never made; new specification `spatial_map_path.toml` (flat quad, one entry per directed edge of both triangles, limits 0 to 1) |
| `check: covered counts as lost`, `lost never`, `lost inverted`, `lost not considered`, `box corners swapped` (145 to 148, 150) | gap, closed | the box (high and low drawn independently) never held the position, so every frame was outside; the blocks' corners are now drawn high 100 to 1000 and low -1000 to -100 |
| `ray: towards written before the move back` (100) | equivalent | the same value is written again after the move back |
| `init: low x takes the above margin`, `high x takes the below margin`, and the same for z (126, 127, 134, 135) | equivalent | in every row of the ROM table `D_80117EC0` the below and above margins of x and of z are equal; the oracle reads the real table (y differs, and its mutants are caught) |

Round 2 re-runs the survivors, the equivalent claims (with `expect = "equivalent"`), the five infrastructure build errors and the repaired mutant with `--only`; its ticket and verdicts are in the final answer and in the job's `result.md` (the report is part of the hashed tree, so it cannot quote the last job).

Runs until green: the oracle test needed 7 runs (3 for the specifications and the adapter's world, 4 for the lists' shape and coverage), the gate 1 full run plus the final one.
