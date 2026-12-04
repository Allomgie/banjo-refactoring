## Findings: bt_game_core::world::manager::{map_table, map_load} (wave 4d, l7/map_table, TU `overlays/gc/sectionDll.c`)

Seven functions (528 bytes) of `overlays/gc/sectionDll.c`: the five lookups in `world/manager/map_table.rs` and the two hooks in `world/manager/map_load.rs`. Oracle test `world_manager_map_table`: 7 spec entries of 1000 cases each, 0 mismatches, 0 undefined. The map table (`D_80800210_gcsectionDll`, rows of 6 bytes) is ROM content: it is the case's state block `rows` (declared with 430 rows, the id range of the maps; the original's own count is not asserted), drawn per case by the populate step, and never written down. The TU is set to "ported" in the mapping fragment: every function carries an alias.

| Original | Rust | Cases | Traps | Mismatches |
|---|---|---|---|---|
| `func_808000F0_gcsectionDll` (84 B) | `MapTable::find` | 1000 | 0 | 0 |
| `gcsectionDll_entrypoint_2` (56 B) | `MapTable::record` | 1000 | 0 | 0 |
| `gcsectionDll_entrypoint_3` (56 B) | `MapTable::record_has` | 1000 | 0 | 0 |
| `gcsectionDll_entrypoint_4` (36 B) | `MapTable::level_of` | 1000 | 0 | 0 |
| `gcsectionDll_entrypoint_5` (56 B) | `MapTable::knows` | 1000 | 0 | 0 |
| `gcsectionDll_entrypoint_0` (144 B) | `prepare_map` | 1000 | 0 | 0 |
| `gcsectionDll_entrypoint_1` (96 B) | `release_map` | 1000 | 0 | 0 |

### Deviations from the plan

| Plan id | What was done instead | Why | Evidence |
|---|---|---|---|
| `MapLoadWorld` \[preferred\] | a narrow trait `MapLoadServices` with every call of the two hooks (the level of a map, the player count, the buffers' allocation and free, the party, the health display, the saved game, the settings, the pads, the pause layer) and the table accessor `map_table()`; `MapLoadWorld: ManagerState + MapLoadServices` with a blanket impl | the plan's bound alias of seven wide traits makes every implementor carry hundreds of methods; brief rule (12). `WorldManager` has no field for the table (a root, not edited), so the world hands it out | – |
| Q-4dL7-15 | the service `allocate_map_buffers(players)` takes the count only; the owner of the arena supplies the game's mode | as answered in the plan | – |
| T6 \[preferred\] | `SPLIT_SCREEN_LEVELS` (0xF to 0x1F) and the levels `release_map` frees buffers for (1 to 0x1F) are private consts of `map_load.rs` | no other module uses them | – |
| F6 | the call of `_gclevel_entrypoint_2` is `MapLoadServices::set_map_level(map)`, not `ManagerWorld::set_level_from_map` | one service trait for the hooks; no name clash with `ManagerWorld` on the concrete world | – |
| F3 | a record index beyond the table panics "map table: record {index} is beyond the table" | a record is the index of a row of the table; the original reads on | unit test |

### C lookups

None. The plan's rows and the oracle agreed; the C (`overlays/gc/sectionDll.c`) was read once for the call order of the two hooks, which the plan states.

### Glitch candidates and narrowed domains

- **G-L7-2** (`MapTable::record_has`): the record of an unknown map is the original's garbage index (`MapTable::record` returns `None` for it); the options test of `None` panics "map table: no record" (the original reads beside the table). Reachable through `prepare_map` on a split-screen level for a map without a row. Row in `integration/deviations.md`.
- **G-L7-3** (`MapTable::level_of`): the level of an unknown map panics "map table: map {map} has no level" (the original reads address 4). Row in `integration/deviations.md`.
- The oracle does not draw those cases (the original answers `BadAddress`, the port panics); the populate step gives the functions a map the table knows, and the panics are unit-tested. `MapTable::record` for an unknown map is compared: the adapter maps `None` to the original's garbage word (the null pointer minus the table's address in the build, divided by six).

### Helpers

- `port_tests/src/world_manager_map_table/populate.rs` (the case drawing: the table with the row of map 0 that ends the search, the maps, the levels; no `SPEC`, no candidate).

### Findings

- **[A]** The stub of `_gclevel_entrypoint_2` logs the map in its register: the original calls it without an argument, the register still holds the map; the port passes the map.
- **[A]** The table's block is declared with 430 rows. Rows behind the first row of map 0 are drawn too (some of the asked map), so a search that does not stop at the end is seen.
- The spec has `overlays = ["gcsectionDll"]`, not `overlay`: the record lookup's garbage word depends on the table's address, so the entries do not run in the relocation sweep.
- Deferred entries closed: none. Changes to code on main: none.

### Mutation check

36 generated mutants (comparisons, constants, ranges, conditions, `is_some`, `skip`, removed calls) over the five lookups, the two hooks and their range constants; targets per original function; unit filter `world::manager::map_`. First round (w2-0001): 35 caught, 1 survived: m004 changed the digits of a panic message ("16 bits" to "17 bits"), which is message text, not behaviour. The generator now leaves out variants inside string literals (35 mutants); the final round is `--only` on the final tree (ticket and counts in the final message). No mutant is declared equivalent.

Runs: 5 oracle runs (1: the level word of the state is a `u8`, the populate step set an `i32`; 2: the garbage word needs the table's address in the build (`Call::address_of`), and a case that needs a row got none; 3: a debug run of one function; 4 green; 5 green after clippy's `if_same_then_else` made the populate step merge two branches, same draws). The first full gate was red on that clippy finding only (runner repo); the second run is in the final message.
