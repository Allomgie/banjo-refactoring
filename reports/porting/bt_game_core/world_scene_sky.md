## Findings: bt_game_core::world::scene::sky, plan l7/sky (wave 4d, TU `overlays/gc/skyDll.c`)

Five functions, 1288 bytes, the whole TU: `func_80800000_gcskyDll`, `gcskyDll_entrypoint_0..3`. The TU becomes "ported". The 8-byte jump stubs at 80088058..70 are not part of the unit. Oracle test `world_scene_sky`: green, 2000 cases per entry.

### Functions

| Original | Address | Bytes | Rust | Oracle (cases / traps / mismatches) |
|---|---|---|---|---|
| `func_80800000_gcskyDll` | 80800000 | 0x4C | `SkyTable::row` | 2000 / 0 / 0 |
| `gcskyDll_entrypoint_0` | 8080004C | 0x110 | `free_sky_layers` | 2000 / 0 / 0 |
| `gcskyDll_entrypoint_1` | 8080015C | 0x2EC | `load_sky_layers` (+ private `load_sky_layer`, `grow_extent`) | 2000 / 504 / 0 |
| `gcskyDll_entrypoint_2` | 80800448 | 0x94 | `load_sky_layer_textures` | 2000 / 0 / 0 |
| `gcskyDll_entrypoint_3` | 808004DC | 0x2C | `map_has_sky` | 2000 / 0 / 0 |

No function carries an alias on main and none has a deferred entry. There is no descriptor for these entries, so `fn_addr_eq` is not applicable.

### Design

Modelled on the sibling `world/scene/map_model.rs`: a narrow, leaf-own services trait `SkyServices` (one method per stubbed callee), `SkyWorld: SceneState + SkyServices` with a blanket impl, free functions over it, and the table through `Scene::sky_table`. `SkyTable` (rows of `SkyRow`, two `SkyLayerRow` each) is read once by `SkyTable::from_bytes` (big-endian rows up to and including the first map-0 row). The ROM table itself is the data symbol `D_80800510_gcskyDll` (1552 bytes); no value of it is written anywhere in the port, the spec, the tests or this report. The spec draws its own rows (`RowRec`, count 6).

Root edit: in `world/scene.rs` the provisional `SkyTable {}` stub was removed and `pub use sky::SkyTable;` added after `pub mod sky_layers;`.

The spec uses `overlays = ["gcskyDll"]` (the entries depend on the load address), `callees = "function"`, `traps = "float_to_int"` on `load_sky_layers`, and lets `func_80800000_gcskyDll`, `func_800BFCD0`, `func_800EFD24`, `func_800EEF94`, `mlAbsF` and `sqrtf` run for real on both sides (`allow`). The entry `map_has_sky` takes no argument in the original; the spec gives it an unused pointer input so that the driver runs the populate step (it skips entries without inputs); the adapter ignores it.

### Deviations from the plan

- Narrow `SkyServices` (like map_model) instead of the plan's alias of wide traits.
- Asset ids are `i16` at the service boundary (the original sign-extends the row's halfword); no narrowing cast.
- `grow_extent` keeps the original's float round trip (`mlAbsF` through `f32`, converted back with `truncate_to_i32`) instead of `i32::abs`; this matters for the trap on `i32::MIN`.
- `time = 0.0` is stored before `far` (asm checked), `far = trunc(length(extent)) + 100` with wrapping add.
- Adapter: `run` writes the sky block back also when the call trapped (the original's stores before a trap stay).

### C lookups

Decomp C of all five functions read (`skyDll.c`); the tail of `gcskyDll_entrypoint_1` (order of the `time`/`far` stores, the float conversion) checked in the assembly with `objdump --disassemble=<symbol>` of the oracle ELF. Row layout: 0x24 bytes; map at +0; layer n at +0x10n: model s16 at +4, scale at +8, turn rate at +0xC; the flag word of layer n at +0x10+0x10n.

### Glitch candidates and narrowed domains

- G-L7-14: `map_has_sky` always answers true; it only runs the row lookup (the lookup's panic is kept, see below).
- G-L7-15: `free_sky_layers` frees the layer's model asset by the CURRENT map's row, not by what was loaded; kept.
- Q-4dL7-39: `load_sky_layer_textures` overwrites the old textures handle without freeing it; kept.
- A table without a matching row or terminator: the original reads past the table; the port panics "sky table: no terminator row". The populate step always gives a terminator or a matching row (narrowed domain).
- An asset that the cache does not hold: the port panics "sky: asset {id} is not available" (the original dereferences a null pointer); the spec's stubs return non-null handles.
- Float trap: a vertex bound that does not fit after the float round trip traps in both (`truncate_to_i32` panics "out of range"), compared by the driver.

### Helpers

No helper module without SPEC. The adapter `port_tests/src/world_scene_sky.rs` (SPEC, `SkyWorld`, `candidate`) and the test `tests/world_scene_sky.rs` are the only new runner files; `pub mod world_scene_sky;` is in `integration/lib_rs.txt`.

### Declarations

`integration/mapping.toml` (one `[[tu]]`, status "ported", rust_notes = the TU's text plus one sentence) and `integration/types.toml` (`SkyTable` replaces the provisional entry; new `SkyRow`, `SkyLayerRow`). No deferred entries.

### Unit tests

23 tests in `world/scene/sky/tests.rs`: row lookup (hit, early terminator, missing terminator panic, default table), `from_bytes` (rows, missing terminator), the load call order, far distance, selectors, textures kept / model-less layer, no mesh-group section, terminator-row layers, unavailable asset panic, trap on `i32::MIN`, the free (G-L7-15), the free of an empty sky, the textures step, `map_has_sky` (every map; the row lookup still runs).

### Oracle and gate runs

Oracle runs: 6 (w3-o0001..o0006). The first found three real problems: `sqrtf` missing from `allow`, the missing `traps = "float_to_int"` on `load_sky_layers` (plus the adapter's write-back after a trap), and `map_has_sky` without an input (populate was skipped). Since o0005 and o0006: 2000 cases per entry, 0 mismatches. One full gate run (`gate_full.sh 3 --no-stamp`) follows after the last submit; its result goes into the message to the coordinator.

### Mutation check

125 mutants (`scripts/mutants.toml`, generated once, frozen): constants, comparisons, arithmetic, literals and removed calls of `sky.rs`, hand mutants for orders, delegations and argument routing, and mutants of the adapter's stub routing. Every function has at least one.

- Ticket w3-0001 (15 mutants): 15 caught.
- Ticket w3-0002 (110 mutants): 101 caught, 8 survived, 1 build-error (`sk-h-points-before-groups`, left as is: the mutated text does not compile).
- Of the 8 survivors, 1 was a gap, closed by a unit test (`sk-h-has-sky-row`: `the_sky_check_still_looks_the_row_up`), and 7 are equivalent, marked `expect = "equivalent"` with the exact site: `sk-0061` (`<` vs `<=` in `grow_extent`, equal values store the same), `sk-h-selectors-highest` (the real `func_800BFCD0` raises the highest part to 1), `sk-w-hold-last`, `sk-w-pin-last` (only ever called with true), `sk-w-hold-asset`, `sk-w-pin-asset` (only ever called with false), `sk-w-bounds-swapped` (the extent takes the maximum of both corners, order-free).
- Ticket w3-0003: the 8 survivors again; its result is quoted in the message to the coordinator.
