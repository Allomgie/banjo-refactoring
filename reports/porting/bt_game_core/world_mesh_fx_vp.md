## Findings: bt_game_core::world::mesh_fx::vp (from overlays/vp/{module,light,flicker,glow,scroll,wibble}.c; wave 4d, step l6/vp)

Specifications in `verification/specs/bt_game_core/world/`: `mesh_fx_vp.toml` (module, TU `module.c`), `mesh_fx_vp_{light,flicker,glow,scroll,wibble}.toml`. Adapter `port_tests/src/world_mesh_fx_vp.rs` (+ `world_mesh_fx_vp_bytes.rs`, the codecs; it has no `SPEC` constant), oracle test `port_tests/tests/world_mesh_fx_vp.rs`. Unit tests: 18 in `vp.rs` (`world::mesh_fx::vp`).

### Functions ported and compared

Final oracle run: `w6-o0026`, all six specs green (28 entries, 11 100 cases, 0 mismatches, 0 undefined). `traps` are the cases the original stops in a float trap.

| Original | Rust | Cases | Traps | Mismatches | Cases, traps and notes |
|---|---|---|---|---|---|
| `func_80800000_vpmodule` | `kind_of_id` | 500 | 0 | 0 | ids inside and outside the five ranges and at their limits |
| `vpmodule_entrypoint_0` | `new_vertex_effects` | 500 | 0 | 0 | sections of 0..n records of every kind; the block and each kind's state allocated in the original's order |
| `vpmodule_entrypoint_1` | `free_vertex_effects` | 500 | 0 | 0 | every payload freed, then the block |
| `vpmodule_entrypoint_2` | `update_vertex_effects` | 500 | 0 | 0 | enabled and disabled entries (the test is on the byte's low bit) |
| `vpmodule_entrypoint_3` | `apply_vertex_effects` | 500 | 0 | 0 | dirty groups, the stub `func_800E3DC0` per dirty group, scatter of the work copy |
| `vpmodule_entrypoint_4` | `set_vertex_effect_enabled` | 500 | 0 | 0 | record present (1) and absent (0) |
| `vpflicker_entrypoint_0..3` | `new_flicker`, `release_vertex_effect`, `update_flicker`, `scale_colors_in_place` | 4 x 400 | 0 | 0 | the secondary random stream seeded per case |
| `vpglow_entrypoint_0..3` | `new_glow`, `release_vertex_effect`, `update_glow`, `scale_colors_in_place` | 4 x 400 | 0 | 0 | ids across 500..599, both speed signs, the limits |
| `vpscroll_entrypoint_0..3` | `new_scroll`, `release_vertex_effect`, `update_scroll`, `scroll_in_place` | 4 x 400 | 0 | 0 | the offset wrap at 8192 |
| `vplight_entrypoint_0`, `_1`, `_2`, `_3`, `_4` | `new_light`, `release_vertex_effect`, `update_light`, `apply_light`, `bake_light` | 5 x 500 | 0 | 0 | light lists with 0..n lights, free and full group slots |
| `func_80800134_vplight` | `cell_range` | 500 | 0 | 0 | `b10` (subnormal operands, see DEVIATIONS §5) |
| `vpwibble_entrypoint_0..3` | `new_wibble`, `release_vertex_effect`, `update_wibble`, `apply_wibble` | 4 x 500 | 0 | 0 | the presets table through `WibbleTables`; shade byte >= 1 (0/0 is a unit test) |

Runs until green (oracle tickets, `w6-o0001`..`w6-o0026`, many partial or diagnostic): flicker 2nd, glow and scroll green after the record-alignment fix, light 4th (`o0010`), wibble 3rd (`o0013`), module `o0024`/`o0025`, full run `o0026`, then `o0027` (after the `kind_of_id` specials 599 and 600 were added) and `o0029` (after the gate fixes: float casts through `truncate_to_i16`/`truncate_to_u8`, `free_vertex_effects` by value; `o0028` was a build error in the adapter). Gate: see the final report (`gate_full.sh 6 --no-stamp` after the last edit).

### Helpers

`vp::kind_of_id`, `load_group`, `runs`, `bake`, `scatter`, `module_layout` (the original's block arithmetic), the kinds' `scale_colors_in_place` pair, `WibbleTables` (trait) and the adapter's `Slots`, `ModuleWorld`, `EffectsBlock` codecs (`world_mesh_fx_vp_bytes`).

### Deviations from the plan

| Plan id | What was done instead | Why | Evidence |
|---|---|---|---|
| `l6/vp.md` (`LightListWorld`) | the functions take `&LightList` | the list is read only; no world trait is needed | `light.rs` |
| `l6/vp.md` (weights) | `FixedRadii::additive_weight` is reused | same arithmetic as the existing helper | oracle `vplight_*` |
| `l6/vp.md` (section/layer) | the section and layer are explicit arguments | the original gets them as pointers in the entrypoints | the module spec |
| `l6/vp.md` Q-4dL6-9 | the section types live in the game crate (`VertexEffectSection`, ...) | the types are not render types | `types.toml` fragment |
| `l6/vp.md` (hook table `D_808008C0_vpmodule`) | a `match` over `VertexEffectData` | no function pointers in Rust; hence no `fn_addr_eq` tests | `vp.rs` |
| `l6/vp.md` (wibble presets) | `WibbleTables` trait and a `deferred.toml` entry for `func_80800000_vpwibble`, `func_808003F0_vpwibble` | the table is ROM data of `idwibble` ports that wait on 4d | `deferred.toml` |

### C lookups

| Function | Kind | What the C showed that the plan did not say |
|---|---|---|
| `func_808005C4_vpmodule` | [D] site | the group copy runs through `aligned8_memcpy`, whose loop tests after the first step: a count of 0 runs on |
| `vpmodule_entrypoint_3` | plan unclear | the stub `func_800E3DC0(&low, &high)` is called once per dirty group before the hooks |
| `vpwibble_entrypoint_0` | [D] site | shade 0 over amplitude 0 divides 0 by 0 after part of the block is written |

### Findings

- **[G, latent]** Zero-vertex group: `GROUP_EMPTY` ("vertex effects: a group without vertices ..."), DEVIATIONS §1 row.
- **[G, latent]** Record id outside the ranges, group outside the base or work copy, run beyond the work copy, key area ending inside a run, scatter tag beyond the layer (panic constants `RECORD_ID_OUTSIDE`, `GROUP_OUTSIDE_BASE`, `GROUP_OUTSIDE_WORK`, `SCATTER_OUTSIDE`, ...), DEVIATIONS §1 rows.
- **[G, unknown]** Wibble 0/0 leaves a partial block in the original (unit test `wibble_0_over_0_traps`); narrowed oracle domain (shade >= 1).
- **[G, latent]** Light cell beyond the table; far vertex positions (sine table), narrowed domain (positions within 300).
- **[B-10]** `cell_range` with subnormal operands: spec `b10` reason, DEVIATIONS §5 row.
- **[A]** Unwritten base slots keep heap garbage in the original; the oracle's populate writes every slot a group names.
- **[A]** Module entries with n = 1 are not exercised by ep1..ep3 (the harness's layout needs n >= 2); the port's `module_layout` is covered by the unit tests.
- **[Q]** The provisional `VertexEffects` entry in `mapping.toml`/`types.toml` has module `bt_game::world::scene::map_layers`; the coordinator re-points it to `bt_game::world::mesh_fx::vp` (not in this unit's `types.toml`).

### Declarations

Added: none outside the unit. Missing: `func_80800324_idwibble`, `func_80800000_idwibble` (the wibble's table owner, `deferred.toml`).

### Deferred entries

None closed; one added (`wibble`: `func_80800000_vpwibble`, `func_808003F0_vpwibble` wait on `idwibble`).

### Notes

ICE: none in the final runs (an earlier stale build produced false mismatches for glow/scroll, fixed by a rebuild). Mutation set: `scripts/mutants.toml`, 298 mutants, generated once by `scripts/make_mutants.py` and frozen.

### Mutation testing

Round 1 (`w6-0001`, 298 mutants): 235 caught, 6 caught-unit, 7 survived, 50 build-error. The 50 build-error mutants (constant array sizes, enum kind swaps in an exhaustive `match`, constant indices the compiler rejects) stay in the frozen `scripts/mutants.toml` unchanged (they never compiled; later rounds are `--only` rounds that leave them out). Follow-up: `vp-34` (glow range's upper bound) was closed by the specials 599 and 600 in `mesh_fx_vp.toml`; the 7 survivors are marked `expect = "equivalent"` with the exact site:

- `vp-41`: the scroll range's upper bound is shadowed by the flicker test that precedes it in `kind_of_id`.
- `vp-89`, `vp-90`: the explicit release/drop of an entry's state; Rust drops the value at the end of the scope anyway.
- `vp-flicker-112`, `vp-flicker-114`: the factor equal to a limit is replaced by the limit, the same value.
- `vp-light-153`, `vp-light-155`: `cell_range`'s initial cell values are overwritten at every axis before use.

Remaining caught-unit: the five `vp-wibble-26x` mutants of the 0/0 test: the oracle's domain excludes shade 0 (the original leaves a partial block there), only the unit test `a_wibble_without_shade_and_amplitude_stops` sees them. Closing `--only` round over the 7 survivors and `vp-34`: 1 caught (`vp-34`), 7 expected-equivalent, 0 survived, 0 build-error, 0 not-applied. Together with round 1 the 298 mutants end as: 236 caught, 5 caught-unit (the wibble 0/0 above), 7 expected-equivalent, 50 build-error (never compiled, kept unchanged).

The gate fixes rewrote the lines of 13 mutants (`vp-103`, `vp-wibble-247`, `-248`, `-249`, `-256`, `-257`, `-258`, `-283`, `-284`, `-286`, `-287`, `-296`, `-297`: `truncate_to_i32(..) as i16` became `truncate_to_i16(..)`, `as u8` became `truncate_to_u8(..)`), so their old text no longer applies (`not-applied`, kept unchanged in the frozen file). The same mutations are appended under new ids with the suffix `-r2` and run in the closing `--only` round (each rewritten mutant's id with `-r2`).
