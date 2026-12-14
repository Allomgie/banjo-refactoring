## Findings: bt_game_core::world::manager::level (from overlays/gc/level.c; wave 4d, unit l7/level)

Specification `verification/specs/bt_game_core/world/manager_level.toml` (8 entry lines, 400 cases each, 3,200 cases; the spec lists the overlay under `overlays`, plural, because the rule lookup returns the address of a row). The unit ports the level of the current map (`gclevel`, 8 functions, about 960 bytes): setting it from the map table when a map is entered, the work of entering a level (the per-map store, the health display, the timers, the air, a progress block, the player's handover, the return point, the zone music) and of leaving one, the rule table that sets a level's "entered" flag (for some levels only from a given map and exit) and answers whether a level is open, and the table of feature bits per level. The state is `Levels`, a field of `WorldManager`; the current level is the root's `WorldManager::level`. With this unit every function of the TU `overlays/gc/level.c` has a `#[doc(alias)]`.

### Functions ported and compared

Final oracle run (`w4-o0001`): 8 entry lines, 3,200 cases, 0 mismatches.

| Original | Rust | Cases | Mismatches | Notes |
|---|---|---|---|---|
| `func_80800314_gclevel` | `Levels::rule` | 400 (267 nonzero) | 0 | the first rule of a level: a reference into the rules' state block, or NULL |
| `func_80800270_gclevel` | `note_level_entry` | 400 (341 nonzero) | 0 | no rule: counts; a rule without a map or with the map and an exit: sets the flag and counts; else the flag's value |
| `func_8080016C_gclevel` | `update_return_point` | 400 | 0 | the level change's reset (not for the hub, not for the away level from the hub, the village for 0x1A), then the count's reset (about-to-bob replaced); the exit cut to a halfword |
| `gclevel_entrypoint_2` | `set_level_from_map` | 400 (362 nonzero) | 0 | stores the level as a byte and returns it |
| `gclevel_entrypoint_0` | `enter_level` | 400 | 0 | the callees' order, the kept level, the last entered level (low byte) |
| `gclevel_entrypoint_1` | `leave_level` | 400 | 0 | unless the level is kept, five calls in the original's order |
| `gclevel_entrypoint_3` | `level_is_open` | 400 (259 nonzero) | 0 | true without a rule, else the rule's flag |
| `gclevel_entrypoint_4` | `level_feature` | 400 (153 nonzero) | 0 | the feature byte of the levels 0xD to 0x1B, masked; 0 outside |

All 8 originals are ported (each carries its name as an alias; the five entry points also `_gclevel_entrypoint_N`).

### Helpers

None. The adapter `world_manager_level.rs` has a `pub const SPEC: ` and `candidate`; its `populate` is in the same file. It uses `Rng` of `subsystems_collision_volumes` and the stub helpers of `subsystems_effects_ambient_driver`.

### Deviations from the plan

| Plan id | What was done instead | Why | Evidence |
|---|---|---|---|
| §5 `LevelWorld` (a bound alias of eleven wide traits) | one narrow trait `LevelServices` (21 methods, one per original callee) and a blanket `LevelWorld: ManagerState + LevelServices`; `update_return_point` takes `W: LevelServices` only | the callees are other units' functions; a world with the plan's alias would carry hundreds of methods, and the adapter cannot implement them | the oracle (8 entry lines, 0 mismatches) |
| F4 `set_level_from_map<W: ManagerState + ManagerWorld>` | `W: LevelWorld`; the map table's level is the service `level_of_map` (`_gcsectionDll_entrypoint_4`) | the same; no use of `ManagerWorld::map_level` | the oracle |
| C1 `push_return_point` | `reset_to_return_point` (`Transit::reset_to_return_point`, whose alias is `func_8009EB8C`) | on main the function forgets every return point and holds the one it is given; the plan called it a push | `Transit`'s alias on main; the oracle's stub log |
| C8 `level_feature` reads `level` | `level_feature(&Levels, level, mask)` takes the level as an argument (the plan's own signature) | the adapter passes the state word `level` | the oracle |
| §9 (`[[rom]]` tables) | the tables are `[[state]]` blocks drawn by the test's populate step | so that rules with a map and exits are tested with many shapes of table, without ROM values in a repository | the spec's header |

### C lookups

| Function | Kind | What the C showed that the plan did not say |
|---|---|---|
| `func_800D395C` | name | the callee `in_story_mode` of the plan is `in_replay_mode` on main (`func_800D395C`, whether the game runs a replay); it is called only when `func_8009E958() == 1` is false |
| `gclevel_entrypoint_3` | none | none; the plan's row was complete |

### Glitch candidates

None found. (`level_of_map` of an unknown map is G-L7-3 of the map table; this unit inherits it through the service.)

### Declarations

`Levels`, `LevelRule` (T7, T8; `LevelRule1322` is the origin of the row), the traits `LevelServices` and `LevelWorld`, the constants `RULE_COUNT`, `RULE_SIZE`, `HUB`, `RETURNS_ONLY_FROM_AWAY`, `RETURNS_TO_JINJO_VILLAGE`, `LAST_FEATURE_LEVEL` and `Levels::from_tables` (the world builds the state from the overlay's two tables' bytes).

Root edit (the only one): `world/manager.rs` gets the field `WorldManager::levels: Levels` and `pub use level::{LevelRule, Levels};`, like `map_states` and `MapStateStore`; every struct literal of `WorldManager` in the repositories ends with `..WorldManager::default()`. The `ManagerWorld` methods `enter_level`, `leave_level`, `level_is_open`, `level_feature` and `set_level_from_map` already exist; the concrete world binds them to the free functions of this file.

### Deferred entries

None added, none closed.

### Unit tests

`world/manager/level/tests.rs` (21 tests, a recording world with scripted answers; the rules in them are made up, not the overlay's): the tables read as big-endian rows with -1 as "any map" and at most ten rows; the first rule of a level; the level of a map becoming the current level; the rule's flag for a rule without a map, for the map and either exit, and not for another map or exit (the flag read instead); a level without a rule; the open flag; the feature mask for the levels 0xD to 0x1B only; the order of the entry's calls; the kept level; the last entered level kept only when the rule counts and as the low byte; the order of the leave's calls; the return point's resets (unchanged level, the replay asked only when the transformation is not the first, the hub, the away level, the village, about-to-bob, the exit cut to a halfword); the named constants.

### Runs

Oracle runs: 1 (`w4-o0001`, 0 mismatches). Gate runs: 1 (the final `gate_full.sh 4 --no-stamp`).

### Findings

- The oracle's `[[state]]` blocks let the test draw the tables, so the unit needs no ROM values anywhere; the populate step takes the levels, maps and exits from the drawn rows (a miss on the level, the map or the exit in a quarter of the cases).
- The original casts the map and the exit of a return point to halfwords before the call (`func_8009EB8C`): the adapter's stub passes the map as the halfword it is and the exit as the port's halfword, and the oracle agrees on exits beyond 16 bits (the populate step draws 0x10005).

### Decisions

- The narrow trait (see Deviations) instead of the plan's alias.
- `Levels::from_tables` reads the overlay's bytes, so that the table's contents stay in the ROM image and out of the code.

### Open questions

None.

### Notes

- The spec's entry for `enter_level` lets the four functions of the TU that it calls run for real (`allow`); every other callee is a stub, also the per-map store's two entry points (the port's `MapStateStore` methods are bound by the world).
- The levels 0xD, 0x19 and 0x1A are named by behaviour (Q-4dL7-16).

### Mutation testing

119 mutants (`scripts/mutants.toml`, one target for the whole oracle test and one unit command `world::manager::level`): 113 in `level.rs` (operators, literals, deleted statements, hand-written order, argument, constant and match-arm mutants of every function) and 6 in the adapter (the argument routing of the stubs of the map lookup, the flags and the return point). Every ported function has mutants.

| Ticket | Mutants | Result |
|---|---|---|
| `w4-0001` | all 119 | 2 build errors, 94 caught, 22 caught by a unit test, 1 survived |
| `w4-0002` | m057 again | the last round, submitted after the report was final |

- Build errors: m001 and m002 (a literal in the type `[i8; 2]`) are not a behaviour change and cannot compile.
- Caught by a unit test (22): m003 to m017, m058 and m066 to m071, the readers of the overlay's bytes (`Levels::from_tables`), which the oracle does not run (the adapter builds `Levels` from the case's blocks); each is a unit-tested seam.
- Survivor closed by a test, not an equivalence: m057 (`RULE_COUNT` 9 instead of 10: the test compared the row count with the constant itself; it now compares with 10).
- No equivalent mutant.
