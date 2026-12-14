## Findings: bt_game_core::world::spatial::map_sections (from overlays/gc/mapsects.c; wave 4d, unit l7/spatial_map_sections)

Specification `verification/specs/bt_game_core/world/spatial_map_sections.toml` (12 entry lines for 10 originals, 400 cases each, 4,800 cases). The unit ports the spatial half of the map-sections TU (`gcmapsects`, 10 originals): which section holds a point, whether a section holds it, the water level at a point, the current section, and the six collision queries over the section models (floor triangles, path, segment, sweep, one section's segment, sphere). The sections' state is `world.scene().map.sections` (`MapSections` of the scene half, unit l7/scene_map_sections); this unit has no state of its own. With this unit every function of the TU has a `#[doc(alias)]`.

### Functions ported and compared

Final oracle run (`w4-o0004`): 12 entry lines, 4,800 cases, 0 mismatches.

| Original | Rust | Cases | Mismatches | Notes |
|---|---|---|---|---|
| `gcmapsects_entrypoint_4` | `section_at` | 400 (239 nonzero) | 0 | the first section whose box holds the point, else -1 |
| `gcmapsects_entrypoint_5` | `section_holds_point` | 400 (288 nonzero) | 0 | -1 or no sections: 1; else the section's HOLDS_POINT bit |
| `gcmapsects_entrypoint_6` | `section_water_level_at` | 400 (104 nonzero) | 0 | highest level; the current section alone when its box holds the point; the band of 2000 around the level is no level |
| `gcmapsects_entrypoint_7` | `section_at_cached` | 400 (280 nonzero) | 0 | the current section first, then the sphere-and-box search |
| `gcmapsects_entrypoint_20` | `gather_section_floor_triangles` | 400 (235 nonzero) | 0 | first holding section only |
| `gcmapsects_entrypoint_21` | `sections_path_is_clear` | 400 (116 nonzero) | 0 | first holding section only |
| `gcmapsects_entrypoint_22` | `sections_segment_hit` | 2 x 400 (170 and 136 nonzero) | 0 | plain and `[missing]` (uncached models) |
| `gcmapsects_entrypoint_23` | `sections_sweep_hit` | 400 (137 nonzero) | 0 | opaque models only |
| `gcmapsects_entrypoint_25` | `section_segment_hit` | 2 x 400 (242 and 121 nonzero) | 0 | one section; plain and `[missing]` |
| `gcmapsects_entrypoint_26` | `sections_sphere_hit` | 400 (142 nonzero) | 0 | opaque models only |

All 10 originals are ported (each carries `gcmapsects_entrypoint_N` and `_gcmapsects_entrypoint_N` as aliases). Together with the 32 functions of l7/scene_map_sections every function of the TU `overlays/gc/mapsects.c` is ported (checked by an alias grep over `crates`; the three `_gcmapsects_lagoon*_entrypoint_0` belong to their own TUs).

### Helpers

None. The adapter `world_spatial_map_sections.rs` has a `pub const SPEC: ` and `candidate`; its `populate` is in the same file. It reuses `SimWorld` and `read_sections` of `world_scene_map_sections` and `Rng` of `subsystems_collision_volumes`.

### Deviations from the plan

| Plan id | What was done instead | Why | Evidence |
|---|---|---|---|
| §5 `SpatialSectionsWorld` (the leaf queries called with `ModelGeometry` values) | one narrow trait `SectionQueryServices` with a method per original callee (10 methods: cache get and release, collision section, vertices, hit-model setter, and the five placed-model queries), and `SectionQueryWorld: SceneState + SectionQueryServices` | the callees are other units' functions; the adapter cannot implement the plan's world, and the floor and path queries take the placed model as the original passes it (collision, vertices, origin, no rotation, scale 1) | the oracle (all 12 entry lines, 0 mismatches) |
| plan: no traps in the oracle | G-L7-11/12 are unit tests only | the harness's `traps` supports `float_to_int` only; the memory-bounds reads cannot be an oracle entry | unit tests (see Glitch candidates) |

### C lookups

| Function | Kind | What the C showed that the plan did not say |
|---|---|---|
| `gcmapsects_entrypoint_22` | order | count 0 returns none before the hit model is cleared; per holding section the opaque model is tested against the cache (uncached: skipped), its use ended, the opaque test skipped when the skip mask holds all of 0x1F00; the translucent model's cache answer is not tested; its use ended; a translucent hit does not end the loop (G-L7-13) |
| `gcmapsects_entrypoint_20`, `_21` | order | collision section, then vertices, then the query; the opaque model is not tested against the cache and not released |
| `gcmapsects_entrypoint_25` | order | the translucent collision section is asked twice (a test, then the argument); the hit model is not written for a translucent hit |
| `gcmapsects_entrypoint_6` | field | `best` starts at -1.0 and -1.0 is also "no level"; the band test is strict on both sides; when the current section's box holds the point only that section counts |
| `gcmapsects_entrypoint_4`..`7` | type | the box test is strict (`is_point_in_box`); the sphere test `is_point_in_sphere` of `bt_core::math::geometry` |

### Glitch candidates

- **G-L7-11** (panic): the opaque model of a section is not tested against the cache or for a collision section by `_20`, `_21`, and the translucent model's cache answer is not tested by `_22`, `_25`: the original uses address 0. Panic messages `map sections: model {id} of section {index} not in the cache` and `... has no collision section`. DEVIATIONS row added.
- **G-L7-12** (panic): `_5` and `_25` do not test the section index against the count (`map sections: section {n} of {count}`); `_6` and `_7` do not test the current section (`map sections: current section {c} of {count}`). DEVIATIONS row added.
- **G-L7-13** (reproduced): `_22` keeps a translucent hit and goes on; a later opaque section overwrites it; the hit model is not set for a translucent hit. DEVIATIONS row added.

### Declarations

No type is declared. The trait `SectionQueryServices`, the blanket trait `SectionQueryWorld`, `WATER_BAND` and the private constants are the module's.

### Deferred entries

None added, none closed.

### Unit tests

`world/spatial/map_sections/tests.rs` (18 tests, a recording world with a scripted cache): section_at; holds_point with the exact panic message (index equal to the count included); the water level (highest, -1.0 as no level at any height, the band's edges, the current section alone, the current beyond the count); `section_at_cached`; floor and path (first holding section only; panics and their messages for an uncached or bare opaque model); the segment query (no sections, a hit sets the hit model, translucent hit kept, all-material skip, uncached opaque skipped, uncached translucent panics, bare translucent not queried); sweep and sphere; the single-section query (double translucent collision, uncached opaque, index beyond the count, skip).

### Runs

Oracle runs: 4 (`w4-o0001` a compile error of the adapter, `w4-o0002` and `w4-o0003` mismatches: pointer arguments of the collision and vertex stubs typed as words, and the original's calls to `func_800EFB24`, `func_800EEFD4` and `sqrtf` missing from the allow list, `w4-o0004` 0 mismatches). Gate runs: 2 (the first red only on `cargo fmt --check` of the runner adapter; the final `gate_full.sh 4 --no-stamp` green).

### Findings

- The harness hands out `keyed` stub objects per first use and decides null-ness per object slot, so a NULL cache answer cannot be steered per model role: the `[missing]` variants have no translucent models and only the opaque models can be missing.
- The spec's `callees = "function"` needs the original's vector helpers in `allow` (`func_800EFB24`, `func_800EEFD4`, `sqrtf` for the sphere test) for entries 6 and 7.

### Decisions

- The narrow trait (see Deviations) instead of the plan's world; no seam edit in the root: the `GeometryWorld` leaf methods and the music environment bind to these free functions in a later wave.
- G-L7-11/12 panic with a message naming the section and the model (the original reads address 0 or the bytes beside the block).

### Open questions

None.

### Notes

- Spec: layouts `SectionRecords`, `Handle`, `MapBlock` are copied from `scene_map_sections.toml`; the state is the block `D_801285B0`.
- The adapter's world stubs route every argument: the placed model's collision, vertices, the record's address, the rotation flag and the scale, then each query's own arguments; it asserts that the model is placed at the record's origin.

### Mutation testing

153 mutants (`scripts/mutants.toml`, one target for the whole oracle test and one unit command `world::spatial::map_sections`): 128 in `map_sections.rs` (operators, literals, deleted statements, hand-written order, argument and model-role mutants), 25 in the adapter (argument routing of the world stubs). Every ported function has mutants.

| Ticket | Mutants | Result |
|---|---|---|
| `w4-0001` | m001 to m080 | 7 build errors, 67 caught, 2 caught by a unit test, 4 survived |
| `w4-0002` | m081 to m153 and the four survivors again | 3 build errors, 68 caught, 2 caught by a unit test, 1 expected-equivalent, 3 survived (m006, m140, m141) |
| `w4-0003` | m006, m020, m140, m141 | the last round, submitted after the report was final |

First-round survivors and what happened:

- Gaps closed by unit tests, not equivalences: m027 (the `best == -1.0` early return: -1.0 as "no level" at a height outside the band), m040 (the model id in the panic message), m006 (`index < count`: the message of an index equal to the count).
- Equivalent (marked `expect = "equivalent"`): m020 (`*best < level` against `<=`: with equal values the assignment writes the value best already holds); m140 and m141 (the adapter routes `rotation != ZERO` and the scale of the placed model: the port builds every placed model with no rotation and scale 1.0, so the routed values are the constants the mutants write; the port's own mutants of `NO_ROTATION` and `scale` are caught through the same routing).
