## Findings: bt_game_core::world::scene::map_layers, plan scene_map (step K0-world: core2/1E97EF0.c)

Three level-0 functions: `func_800BE9B0` as `prepare_map_sections`, `func_800BF3E4` as `MapModel::has_translucent_pass`, `func_800BF774` as `apply_part_selectors`. Oracle test `world_scene_map`: green at the first run (600 cases per function, 0 mismatches). Verification kind `snapshot` confirmed (the functions read one state block and call stubs).

| Original | Rust | Cases | Traps | Mismatches |
|---|---|---|---|---|
| `func_800BE9B0` | `prepare_map_sections` | 600 | 0 | 0 |
| `func_800BF3E4` | `MapModel::has_translucent_pass` | 600 | 0 | 0 |
| `func_800BF774` | `apply_part_selectors` | 600 | 0 | 0 |

Specials: the two model ids and the sections byte 0, 1, 255 (and 0x100 for ids); highest part 0, 1, 2, 58, 59.

### Deviations from the plan

| Plan id | What was done instead | Why | Evidence |
|---|---|---|---|
| C2/F4, F21 | `MapSections` got a field `records: Vec<MapSection>` and a provisional empty `MapSection` (both in `map_layers.rs`) | K0-D left `MapSections` empty, but both functions read the byte +0x77, which the plan defines as `sections.records.len() as u8` | the plan's T9 and the L7 plan's `records` |
| F30 | carries only the alias `func_800BF774`; the selectors check `highest <= 59` with a message | `func_800BFD00` (the sky's twin) belongs to `scene_draw`; reading beyond 59 would read the point buffer | plan note on F30 |
| F35 | a private helper `sections_byte` in place of the accessor | F35 is the plan's rest | – |

### C lookups

`func_800BE9B0`, `func_800BF3E4`, `func_800BF774` (kind: plan unclear on how the sections' byte is read): the C tests byte +0x77 and passes the block's address to the leaf; the plan's F30 bound is `highest > 0`, as ported.

### Findings

- **[E]** the leaf's up-call takes no argument; the adapter logs the block address the original passes.
- **[A]** `PartSelectors::highest` above 59 cannot arise (`set` panics, Q-4b1-6); the port panics ("part selectors: the highest part is beyond the 59 the block has room for"), not compared.
- Glitch candidates: none. Deferred entries closed: none. Changes to code on main: `MapSections` as above.

Runs: 1 oracle run until green.
