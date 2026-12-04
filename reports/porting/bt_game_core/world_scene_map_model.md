## Findings: bt_game_core::world::scene::map_model (wave 4d, l7/map_model, TU `overlays/gc/mapDll.c`)

Twelve functions (3360 bytes) of `overlays/gc/mapDll.c`, all in `world/scene/map_model.rs`. Oracle test `world_scene_map_model`: 11 spec entries of 1000 cases each (`func_8080045C` is covered through `func_808005A8`, which calls it), 0 mismatches, 0 undefined. The three ROM tables (`D_80800F10_gcmapDll`, 229 rows of 14 bytes; `D_80801BE8_gcmapDll`, 26 rows of 4 bytes; `D_80801B98_gcmapDll`, 20 pairs of 4 bytes) are state blocks of the cases; no value of them is in a source, test or note.

| Original | Rust | Cases | Traps | Mismatches |
|---|---|---|---|---|
| `func_80800000_gcmapDll` (76 B) | `MapModelTables::row` | 1000 | 0 | 0 |
| `gcmapDll_entrypoint_0` (76 B) | `MapModelTables::has_row` | 1000 | 0 | 0 |
| `gcmapDll_entrypoint_5` (104 B) | `MapModelTables::cube_size` | 1000 | 0 | 0 |
| `func_8080045C_gcmapDll` (332 B) | `layer_bounds` (entry of `func_808005A8`) | 1000 | 0 | 0 |
| `func_808005A8_gcmapDll` (192 B) | `compute_bounds` | 1000 | 0 | 0 |
| `func_80800668_gcmapDll` (88 B) | `apply_part_pairs` | 1000 | 0 | 0 |
| `gcmapDll_entrypoint_2` (436 B) | `apply_map_part_pairs` | 1000 | 0 | 0 |
| `gcmapDll_entrypoint_1` (964 B) | `set_up_map_layers` | 1000 | 0 | 0 |
| `gcmapDll_entrypoint_3` (544 B) | `init_map_model` | 1000 | 0 | 0 |
| `func_80800A94_gcmapDll` (168 B) | `free_layer` | 1000 | 0 | 0 |
| `gcmapDll_entrypoint_4` (224 B) | `free_map_model_data` | 1000 | 0 | 0 |
| `gcmapDll_entrypoint_6` (156 B) | `load_map_textures` | 1000 | 0 | 0 |

The TU is set to "ported" in the mapping fragment: every function carries an alias.

### Deviations from the plan

| Plan id | What was done instead | Why | Evidence |
|---|---|---|---|
| C3 (`layer_bounds`) | tests the layer's first vertex set (record +0x10) and takes the bounds from `vertex_bounds` (`func_800B2198`) | the plan said the collision section | assembly (`lw 16(layer)`), oracle |
| wide world alias | a narrow trait `MapModelServices` (every external call) and the blanket bound `MapModelWorld: SceneState + MapModelServices` | brief rule (12) | – |
| tables | reached through the accessor `map_tables()` of `MapModelServices` | `Scene` has no field for them and is a root | – |
| ep4 (`free_map_model_data`) | `free_model_points` takes the block's points word as it is, as an `Option` (NULL included) | the original passes it on unchecked | oracle run 3 |
| mesh effects | the host is the literal `MeshEffectHost(1)` (private const `MAP_HOST`) | the original passes 1 | oracle |
| `cached_asset` None | panic "map model: asset {id} of map {map} is not available" | the original reads through a NULL result | not compared |

### C lookups

`func_8080045C_gcmapDll` (kind: plan wrong about which pointer is tested: the assembly, `B/oracle_build/us`, reads the layer's first vertex set). `gcmapDll_entrypoint_1`, `_3` (the order of the up-calls and the pane tests, read from the C at `decomp-2f2f9ae/src/overlays/gc/mapDll.c`, agreeing with the plan).

### Glitch candidates

- **G-L7-5**: a current map without a row: panic "map model: map {map} has no row" (the original reads past the table).
- **G-L7-6**: a translucent layer whose first vertex set has no bounds: panic "map model: no bounds for layer 1 of map {map}" (the original reads a NULL). The adapter maps it to `undefined`; the populate step keeps the `compute_bounds` cases out of it.
- **G-L7-7**: the second layer's vertex effects are attached through the stale `vertex_effect_section` of the first, as the original does; reproduced, not fixed.

Rows are in `integration/deviations.md`.

### Helpers

- `port_tests/src/world_scene_map_model/populate.rs` (the case drawing: tables, map, pane count, block pointers; no `SPEC`, no candidate).

### Findings

- **[A]** The section getters and the asset stubs hand the same object to both layers (a pointer-keyed object is impossible in the spec), so per-layer asymmetries are covered by the unit tests with the recording world `Rec` (36 tests), not by the oracle.
- **[A]** The mutation tool treats a baseline entry with undefined cases as baseline-red (ticket w5-0001), so the populate step draws no G-L7-6 case for the entry that reaches it.
- Deferred entries closed: none. Changes to code on main: none.

### Mutation check

153 generated mutants (comparisons, constants, conditions, removed calls, `= Default::default()`) over all twelve functions, targets per original function, unit filter `world::scene::map_model`. First valid round (w5-0002): 137 caught by the oracle, 2 caught by unit tests, 1 build-error (`tint = [0x100; 3]`, out of range for `u8`; rewritten to 0xFE), 13 survivors. All 13 are equivalent:

| Mutant | Reason |
|---|---|
| m044 `if new <= *grown` | for new == grown the branch assigns the value it has |
| m047 `if *grown <= new` | for grown == new the branch assigns the value it has |
| m092 `record.model = Default::default()` (id 0 branch) | `None` is the default: same value |
| m093 `record.collision = Default::default()` | same |
| m094 `record.vertex_sets[0] = Default::default()` | same |
| m095 `record.zone_section = Default::default()` | same |
| m110 `map.zones = Default::default()` | same |
| m113 `map.layers[1].vertex_set = Default::default()` | 0 is the default: same value |
| m115 `map.layers[0].vertex_set = Default::default()` | same |
| m116 `map.layers[1].vertex_sets[1] = Default::default()` | same |
| m117 `map.layers[0].vertex_sets[1] = Default::default()` | same |
| m119 `last_hit_model = Default::default()` | same |
| m141 `layer_mut(layer).model = Default::default()` | same |

The second round (`--only` the 13 and m108) is on the final tree; its ticket is in the final answer.

### Mutation round for `has_row` and `apply_part_pairs` (coordinator's request)

The generator had no mutant for the two functions (`.is_some()` and `0..` are outside its variants). Four mutants were appended to `scripts/make_mutants.py` (list `EXTRA`, ids continue as m153 to m156): m153 `has_row` `is_some()` -> `is_none()`; m154 `apply_part_pairs` loop start `0..` -> `1..`; m155 loop end `pair_count()` -> `pair_count() - 1`; m156 part and value swapped in the `set` call. They run as one `--only m153,m154,m155,m156` round on the final tree; any survivor would get a unit test, none is declared equivalent. Ticket and counts: in the final message.

Runs: 10 oracle runs (1, 2 spec parse errors; 3 mismatches in ep3/ep4/ep6; 4 to 8 spec/populate corrections; 9 green with no undefined case; 10 green after the spec moved from `overlay` to `overlays`). The first gate was red in the relocation sweep (`i20_further_overlays`, `gcmapDll_entrypoint_5`: every entry reads the overlay's tables, so none can run relocated); the spec lists the overlay under `overlays` now, as brief lesson (iii) says.
