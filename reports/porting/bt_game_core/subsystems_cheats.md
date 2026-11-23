## Findings: bt_game_core::subsystems::cheats (step `rest_cheats`, wave 4b; from core2/1EAD6C0.c)

Plan `g4/cheats.md`. All 15 functions of the TU are ported, in
`crates/bt-game-core/src/subsystems/cheats.rs`, as free functions over
`ProgressWorld`, `CollectiblesWorld`, `PlayerWorld` and the ROM tables
(`CheatTablesQuery`). Oracle: `verification/specs/bt_game_core/subsystems/cheats.toml`,
adapter `port_tests/src/subsystems_cheats.rs`, test `port_tests/tests/subsystems_cheats.rs`
(0 mismatches, 504 to 552 cases per function). The unit has no state: the only data are the
two ROM tables (13 rows of four halfwords, 7 pairs of halfwords), which the spec reads word by
word by symbol; every callee outside the TU is a logging stub.

### Per function

| Original | Rust | Cases | Traps and specials | Mismatches |
|---|---|---|---|---|
| `func_800D3DD0` | `cheat_unlocked` | cheats 0 to 12 (all rows, with and without an unlock flag), flag answer drawn | none | 0 |
| `func_800D3E14`, `func_800D3E40` | `cheat_disabled`, `cheat_active` | same; K&R without return: the flag's answer is the result | the oracle compares `$v0` | 0 |
| `func_800D3E6C` | `cheat_enterable` | same; the two flag queries (disabled, then unlock) draw their answers separately (`per_call`) | the unlock-0 row answers true here and false in `cheat_unlocked` | 0 |
| `func_800D3EC8` | `cheat_not_disabled` | same | declared without a parameter (cheat passes through `$a0`) | 0 |
| `func_800D3EF4`, `func_800D3F2C` | `unlock_cheat`, `disable_cheat` | same; the log shows which flag is set (none for a row without unlock flag) | none | 0 |
| `func_800D3F58` | `set_cheat_active` | index 0 to 12 x `on` in 0, 1, 2, -1 and random | `on` stored raw; health call only for index 9 and `on` non-zero; `$a1` reaches `func_800DA3B8` (checked in the assembly) | 0 |
| `func_800D3FC0` | `cheat_text` | all rows | none | 0 |
| `func_800D3FD4` | `apply_cheat_capacities` | `enable` in 0, 1, 2, -1 and random; the three cheat answers and the ability answers drawn per call, so all eight cheat combinations occur; the base capacity is any 32-bit value | the order of the 7 + 7 setter calls is compared through the stub log | 0 |
| `func_800D41D8` | `gating_ability` | the table's items, 0x3C, 0x45, 0, -1, random | 0x3C is `None` | 0 |
| `func_800D4298`, `func_800D42E8`, `func_800D433C`, `func_800D4398` | `set_gated_infinite`, `set_gated_unlimited`, `set_gated_base_capacity`, `set_gated_double_capacity` | item (gated and not) x `value`, ability learned or not | capacity -2; doubling wraps in 32 bits (random base capacities cover it) | 0 |

### Deviations from the plan

- **F168 (`PlayerHealth` trait):** the plan declares a separate trait with `set_player_health`.
  I did not: the plan of 4c (`4c/INTERFACE.md`, row `func_800F4924`) names the callee
  `PlayerWorld::change_health(slot, delta)`, and the callee adds to the health (the cheat gives
  999). D-4b-5 says to use the owner's name. Evidence: 4c's INTERFACE; the original's call
  passes the player and 0x3E7.
- **Item type:** the plan's stand-in `ItemId` is not on main; `CollectiblesWorld` on main takes
  items as `i32`, so the cheat functions and the three new methods do too (`EGG_ITEMS`,
  `RED_FEATHERS`, `GOLD_FEATHERS` are `i32`).
- **`cheat_text`, `gating_ability`** take `&CheatTables` as the plan says; `gating_ability` takes the item
  as `i32`.
- **Own-module calls:** `apply_cheat_capacities` calls `cheat_active` directly (R-reach), so its
  bound is `ProgressWorld + CollectiblesWorld + CheatTablesQuery` (the plan also lists
  `CheatWorld`, which it does not need).
- The plan's `CheatRow`/`CheatTables`/`CheatTablesQuery`/`GatingAbility` are declared in
  `cheats.rs` itself (K0-D did not declare them).

### C lookups

None. The assembly of `func_800D3E6C`, `func_800D3EC8` and `func_800D3F58` was read to confirm the
plan's translation notes (parameter pass-through; `on` reaches `func_800DA3B8` in `$a1`); all three
hold. The decompiled C of the TU was read once in full to write the spec's stubs (names and argument
lists).

### Glitch candidates and narrowed domains

- A cheat number outside the table (13 and up, negative): the original reads the words after the
  table. The port panics with `cheats: cheat {n} is past the cheat table` (unit test; the spec's
  domain is 0 to 12). DEVIATIONS row added (fragment `deviations.md`), glitch candidate, latent.

### Findings

- `func_800D3DD0` answers false and `func_800D3E6C` true for a row without an unlock flag (as the plan says).
- `func_800D3F58` addresses the row as the previous row's +4 and tests the row address against the
  tenth row: the port indexes the table (O14). Not observable otherwise.
- No fault found in a core function (the plan has none on main).

### Declarations added (D-4b-5)

- `PlayerWorld::change_health(slot, delta)` (`func_800F4924`; owner 4c) in `actors/framework/world.rs`;
  stub macro `unreached_player_change_health` (new, included in `unreached_player_health`; the
  old body is `unreached_player_health_but_change_health`) in `test_stubs.rs` and the runner's
  `framework_stubs.rs`; the five runner adapters that implement `PlayerWorld` without
  `unreached_player_health` got the new macro.
- `CollectiblesWorld::set_infinite(item, on)` (`func_800D192C`), `set_capacity(item, capacity, on)`
  (`func_800D1960`), `base_capacity(item)` (`func_800D1ACC`; owner `bt_game::collectibles`), with a body in
  the three test worlds that implement the trait (population unit test, runner `spawn_respawn`,
  `talk_control_item_joy`).
- Searched before declaring: no `change_health`, `set_infinite`, `set_capacity`, `base_capacity`
  or `PlayerHealth` under `crates/` or the runner's `port_tests/` on my copy of main.

### Changes to code on main

Only the additions above (trait methods and their stubs); no existing declaration changed.

### Mutation check notes

67 mutants (`scripts/mutants.toml`) over every function: columns, inverted tests, the three
`on`/`enable` tests, the health amount and guard, the main-player call, the gate and its order against the
base-capacity query, the shift, the item lists, each flag of `apply_cheat_capacities`, the table's row
index. Unit tests of the module run for oracle survivors. First job w9-0001: 64 caught, 2 caught-unit, 1 build-error (m19 referred to `PlayerSlot`
without its path; rewritten with the full path and re-run). Notes on the two caught-unit mutants
(m23 "none value" 0x3C -> 0x3D, m24 "0x3C not filtered"): **assumption \[A\]**, not verified by the
oracle. The ROM gating table has no pair whose ability is 0x3C (the "no ability" value only comes out of
`func_800D41D8` for an item the table does not list), so the filter on 0x3C in `gating_ability` is
never taken from the table itself in the oracle; it is a port decision (the plan's `None`, O4), checked by
the unit test `gating_table_has_no_ability_for_unknown_items_and_0x3c`. The behaviour is equivalent
to the original for the table in the ROM. The last job is the follow-up of m19, m23 and m24 (`--only`); its ticket and counts
are in the final answer, its result in `workers/w9/mut/<ticket>/result.md`.

### Deferred entries closed

None (the plan has none).

### Runs

Oracle runs until green: 2 (the first failed on a spec error: `per_call = 1` is not allowed). Gate
runs: see the final answer.
