## Findings: bt_game_core::world::scene::lens_flare, plan l7/lens_flare (wave 4d, TU `overlays/ch/lensflare.c`)

Five functions, 1668 bytes, the whole TU: `chlensflare_entrypoint_0/1` and `func_80800084`, `func_808000FC`, `func_80800634` of the overlay `chlensflare`. The TU becomes "ported". The 8-byte jump stubs at 80087508/10 are not part of the unit. Oracle test `world_scene_lens_flare` (two tests: the functions and the descriptor getter), specifications `scene_lens_flare.toml` and `scene_lens_flare_descriptor.toml`.

### Functions

| Original | Address | Bytes | Rust | Oracle (cases / traps / mismatches) |
|---|---|---|---|---|
| `chlensflare_entrypoint_0` | 80800000 | 0x84 | `map_has_lens_flare` (+ `FlareTable::index_of`) | 2000 / 0 / 0 |
| `chlensflare_entrypoint_1` | 80800678 | 0xC | `lens_flare_info` (the descriptor getter) | 20 / 0 / 0 |
| `func_80800084_chlensflare` | 80800084 | 0x78 | `flare_first_update` | 2000 / 0 / 0 |
| `func_808000FC_chlensflare` | 808000FC | 0x538 | `flare_draw` (+ private `flare_fade`, `draw_flare_elements`, `faded_alpha`) | 2000 / 0 / 0 |
| `func_80800634_chlensflare` | 80800634 | 0x44 | `flare_on_message` | 2000 / 0 / 0 |

No function carries an alias on main and none has a deferred entry. The descriptor's three hooks (draw, first update, message) are checked with `fn_addr_eq` in the unit tests and by the adapter's assertion on the getter.

### Design

Modelled on the sibling kinds (chuffy, the zone kind): a narrow, leaf-own services trait `FlareServices` (one method per stubbed callee), `FlareWorld: ActorWorld + SceneState + FlareServices` with a blanket impl, free functions over the world, and `lens_flare_info` returning `ActorInfo { draw, first_update, on_message, ..default }`. The kind's own block of the actor (index at +0x24, fade at +0x34) is `FlareLocal::of/store` over the actor's local bytes; the probe handle is the high byte of the word at +0x50 (`probe_of`/`set_probe`), and the latch is bit 20 of the lifecycle word.

The ROM table is `FlareTable { maps: Vec<FlareMap> }` built by `FlareTable::from_rows` (rows of a map and the address of an element list, the first row with the map -1 ends it and is dropped); an element list is read by `FlareElement::list_from_bytes` up to and including its first glare row (kind 0). No ROM values are written in the port, the tests or this report: the tests use their own two-map table.

Root edit: in `world/scene.rs` the provisional `pub struct FlareTable {}` was removed and `pub use lens_flare::FlareTable;` added before `pub use sky::SkyTable;`; the doc of the seam `SceneWorld::map_has_lens_flare` now names `lens_flare::map_has_lens_flare`. There is no signature change.

The spec has no `overlay` key and uses `callees = "function"`; the table's rows hold list addresses, so the entries run at the link address. Real callees (`allow`): mlAbsF, func_800EFA88, func_800EFB24, func_800EFA4C, func_800EE7F8, func_800EF174, func_800EEFD4, func_800EFA98, func_800EE780, func_800EFA20, sqrtf; `traps = "float_to_int"` on the draw.

### Deviations from the plan

- The plan's wide world traits are replaced by the narrow `FlareServices`, as in the sibling kinds.
- The plan's `OcclusionWorld::probe_visibility` (func_800E8918) is not what the original calls: it calls func_800E88AC, which also gives the sample's screen position; hence the own service `probe_screen -> (i32, [f32; 2])`.
- The query asks the current map first and the sky second (as the C does), through the service `sky_present` (the stub of `_gcskyDll_entrypoint_3`).
- `unproject` returns only the first of func_800E40DC's two outputs; the second is overwritten by the flare before it is read.

### C lookups

Read in the decomp C for `overlays/ch/lensflare.c`: the table row layout and its terminator, the element layout (colour and alpha bytes, scale at +4, offset at +8, kind at +0xC), the descriptor's three set words, the fade rules and the element loop. The tables' values were seen and are not copied.

### Glitch candidates and narrowed domains

- A draw whose row index is outside the table (the original reads the list behind the terminator) panics in the port ("lens flare: the row {n} is not in the table"); the populate step keeps the index inside the table.
- A table without a terminator row, or an element list without a glare row, panics at the load.
- Denormal float draws: the console flushes them, the port keeps them. The stubs' out-parameters in the oracle are flushed to zero in the populate step (the flare's inputs are screen and world positions).

### Helpers

None beyond the adapter: the adapter's world (`FlareStubWorld`) lives in `port_tests/src/world_scene_lens_flare.rs` itself, which exposes `SPEC`, `SPEC_DESCRIPTOR`, `SPECS`, `candidate`. No helper module without a SPEC.

### Declarations

`FlareTable` (replaced, now in `lens_flare`), `FlareMap`, `FlareElement`, `FlareLocal`; fragments in `integration/types.toml`.

### Unit tests

37 tests in `lens_flare/tests.rs`: the loaders and their panics, `index_of`, the query's call order, the first update, the message, every fade branch (up, down, hidden, exactly one), the latch, the glare tint, the element kinds, the alpha anti-repeat, the far pull-in, the row panics, the three hooks by `fn_addr_eq`, and the block and probe-byte views.

### Oracle and gate runs

Oracle runs of `world_scene_lens_flare`: 4 (the first three failed on the specification's input syntax, a missing real callee `func_800EFA20`, and denormals; the fourth passed with 0 mismatches). Gate runs: see the final report.

### Mutation check

Job file: `w3/scripts/mutants.toml` (the worker's, outside the repository); 125 mutants, the first 124 frozen from round 1, `lf124` appended in round 2 (it replaces `lf081`, which did not build).

- Round 1 (`w3-0001`, 124 mutants over `lens_flare.rs` and the adapter's stub routing): 113 caught by the oracle, 2 by unit tests, 2 build errors (`lf081` replaced by `lf124`; `lf112` duplicates the draw-hook removal that another mutant covers), 7 survivors.
- Round 2 (`w3-0002`, 10 mutants): `lf061` (fade of exactly 1.0 after the raise) closed by the unit test `a_raised_fade_of_exactly_one_still_draws`; `lf124` caught; six marked `expect = "equivalent"` with exact reasons in the job file (`lf007`, `lf052`, `lf054`, `lf057`, `lf059`, `lf079`).
- Rounds 3 to 5 (`w3-0003`, `w3-0004`, `w3-0005`; `lf007`, `lf061`, `lf124`) only repeat the three mutants after doc-only edits (private intra-doc links) and the move of the job file, so that the result's source hash is the final tree's. Last round: `w3-0005`.

Caveat on `lf079` (the far boundary `<=`): equivalent because at a length squared of exactly `FAR_SQUARED` the vector already has length `FAR`, so the pull-in is the identity; this rests on whole-number axes (the oracle's and the unit tests' values), not on a proof for fractional values.
