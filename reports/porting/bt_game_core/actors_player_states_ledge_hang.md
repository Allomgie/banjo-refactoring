## Findings: bt_game_core::actors::player::states::ledge_hang (wave 4d, s1/ledge_hang, TU `overlays/bs/ledge.c`)

The 40 functions (4868 bytes, overlay `bsledge`) of the pair's ledge session: the grab (0xA8), the hang with its random fidgets (0xA6), the shimmy (0xA7), the pull up (0xAA), the Kazooie attack from the ledge (0xA9) and the rest while hanging (0x18F). They become 39 Rust items plus three private helpers; `func_808008D4_bsledge` and `func_80800AC0_bsledge` (identical bodies) are the one `ledge_exit`.

### Functions

| Original | Rust | Cases | Traps | Mismatches |
|---|---|---|---|---|
| `func_80800000` | `wants_ledge_attack` | 2000 | 0 | 0 |
| `func_808003D0` | `wants_pull_up` | 2000 | 0 | 0 |
| `func_80800410` | `still_hanging` | 2000 | 0 | 0 |
| `func_80800450` | `shimmying` | 2000 | 0 | 0 (B-10) |
| `func_80800040` | `shimmy_vector` | 2000 | 0 | 0 |
| `func_80800238` / `func_808001A8` | `enter_ledge_session` / `leave_ledge_session` | 2000 each | 0 | 0 |
| `func_80800324` / `func_80800334` | `reset_fidget_sound` / `play_fidget_sound` | 2000 each | 0 | 0 |
| `func_80800488` / `func_808004A8` / `func_808004D8` | `set_hang_velocity` / `apply_shimmy` / `face_ledge` | 2000 each | 0 | 0 |
| `func_80800AA0` / `func_80800CF4` / `func_80800D24` / `func_80800D78` | `shimmy_animation` / `next_fidget_from` / `next_fidget` / `set_fidget` | 2000 each | 0 | 0 |
| `func_80800504` / `_540` / `_5E0` | `ledge_attack_exit` / `_enter` / `_update` | 2000 each | 0 | 0 |
| `func_8080072C` / `_764` / `_7F4` | `pull_up_exit` / `_enter` / `_update` | 2000 each | 0 | 0 |
| `func_808008D4` = `func_80800AC0` | `ledge_exit` | 2000 each | 0 | 0 |
| `func_808008F4` / `_9C8` | `ledge_grab_enter` / `_update` | 2000 each | 0 | 0 |
| `func_80800AE0` / `_B70` | `shimmy_enter` / `shimmy_update` | 2000 each | 0 | 0 (update: B-10 in the controller time) |
| `func_80800EE0` / `_F0C` / `_F70` | `ledge_hang_exit` / `_enter` / `_update` | 2000 each | 0 | 0 |
| `bsledge_entrypoint_5` / `_6` / `_7` | `ledge_rest_exit` / `_enter` / `_update` | 2000 each | 0 | 0 |
| the six state tables | `ledge_attack_hook`, `pull_up_hook`, `ledge_grab_hook`, `shimmy_hook`, `ledge_hang_hook`, `ledge_rest_hook` | 20 each | 0 | 0 |

### Design

Free functions over `LedgeBounds` (`PlayersState + AttackServices + WalkServices + LedgeServices + LedgeTablesWorld`, blanket impl). The state tables are getters through `kazooie::hook_of`; the interrupt entry is `AttackServices::answer_interrupt` (`func_80099B94`). `ledge_tail` holds the three tests the attack, shimmy and hang states share in the original's order (the Z grip, the pull up, the attack). The scratch words are the shimmy side (word 0), the fidget (word 1) and its position (word 2); the sound's countdown and index are bytes 12 and 13 of the scratch.

### Deviations from the plan

| Plan id | What was done instead | Why | Evidence |
|---|---|---|---|
| C-class: `LEDGE_CLASS` constant | `StateClass::LEDGE_HANG`, already on main; the tests `previous_is` / `next_is` are `LedgeServices` methods | the class tests of the neighbouring state are services, the adapter answers them from stubs | grep of `StateClass`, adapter |
| T10 methods of `PlayerStatesWorld` for the split test, the effect, the random voice, the stick angle, the transformation | `LedgeServices` methods of their own (`is_split_up`, `play_effect`, `play_voice_random`, `stick_angle_in_view`, `transformation`) | `PlayerStatesWorld`'s methods are not implemented by the verification world; the same callees, one method each | adapter |
| rest family through `PlayerStatesWorld` (trait seam, announced to the coordinator) | `LedgeServices::leave_rest`, `enter_rest_with(face_target)`, `update_rest_with(face_target) -> bool` | the original passes the dynamic target pointer or null; the port passes whether the player faces it | disassembly of the three rest entries |
| ROM tables as a value getter | `LedgeTablesWorld::ledge_tables() -> &LedgeTables` (`fidget_sounds`, `pair_fidgets`, `banjo_fidgets`) | the verification world fills the tables from the case's ROM entries | adapter |
| camera of the pull up | `dynamic_camera` is an `Option`; none panics ("ledge: pull-up without a dynamic camera") | the original dereferences the null return of `func_800A4CA8`; the state exists only while the ledge session holds the camera | unreachable (session enter sets it); spec: always non-null |

### C lookups

`ledge.c` is asm-only in the decomp. Orders of calls and arguments were read from the disassembly of the build (`mips-linux-gnu-objdump -d -j .bsledge`) and checked by the oracle's first-difference lines: the shimmy vector's side and lerp (40..200), the hit sphere sizes (32/30 and 28/30), the stub argument types of `func_801124D0` (`u32`, `i32`) and `func_8009DEC0` (pointer and five `i32`), `bakey_pressed`'s three calls per decision. The three ROM tables (`D_80801340` 3 × s16, `D_80801388` 8 × u8, `D_80801390` 5 × u8) are read by symbol at run time; no value is written in code, specs, tests or this report.

### Glitch candidates and narrowed domains

- Sound index above 2 and fidget position beyond the table: the original reads beside its tables; the port panics ("ledge: the fidget sound {index} lies outside its table", "ledge: the fidget position lies outside its table"). Written only by the session enter and the fidget itself (index 0 to 2, positions below the lengths 8 and 5): unreachable in play; the spec's domains are the in-range values.
- `func_800A4CA8` returning null (no dynamic camera): see the deviations; spec domain non-null.
- The state before / after (`previous_is`, `next_is`) and the probe's answer are drawn from their enums' values 0..5.
- B-10 (subnormal results): `shimmying` (the squares in the length of the velocity; 35 of 2000 cases before the reason was added) and the controller time inside `shimmy_update` / the marks: row in `integration/deviations_sec5.md`; unreachable in play.

### Helpers

None beyond the adapter's own (`pub const SPEC`, `SPECS`, `candidate`).

### Declarations

`integration/mapping.toml`: `overlays/bs/ledge.c` set to ported (all 40 functions), old `rust_notes` kept plus one sentence. `integration/types.toml`: `LedgeFidget`, `LedgeTables`. `integration/lib_rs.txt`: `pub mod actors_player_states_ledge_hang;`. `integration/deviations_sec5.md`: one B-10 row. Specs: `ledge_hang_{conditions,session,attack,pull_up,grab_shimmy,hang,rest,hooks}.toml`.

### Deferred (what other units replace)

`LedgeServices`' methods that repeat a callee of another family (`is_split_up`, `play_effect`, `play_voice_random`, `stick_angle_in_view`, `transformation`, the rest methods) fold into the owners' traits when those are written; the six hooks' states are entered through `StateScript` rows by the player-state table's owner.

### Unit tests

59 under `states::ledge_hang::tests` (probe `AttackProbe` plus the services' answers): the conditions, the shimmy vector's boundaries (10, 90, 170 degrees, both sides, the speed lerp), the session enter and exit logs, the sound's countdown with wrap and panic, `next_fidget` with both tables, `set_fidget`, the decision order of every state's enter and update (attack, pull up, grab, shimmy, hang, rest), the squawk cues, and `fn_addr_eq` for all six tables (exit, enter, update, interrupt of each).

### Oracle and gate runs

4 oracle tickets (`w3-o0001` to `w3-o0004`). `o0004` ran all 8 tests after the grab/shimmy spec got the sound table's ROM entries: 40 entries, 0 mismatches. `o0001`: hooks and rest, passed. `o0002`: 6 tests, 5 passed, `shimmying` had 35 mismatches (subnormal squares of the velocity) — a `b10` reason was added. `o0003`: the conditions test passed (2000 cases, 0 mismatches). Gate: `gate_full.sh 3 --no-stamp`, first run red only on `cargo fmt --check` of the oracle test's import order (fixed with `cargo fmt`); everything else passed (886 of 886 tests); the run after the last edit (the only edit was `cargo fmt`) was GREEN, 886 of 886.

### Mutation check

`scratch/gen_ledge_mutants.py` generated 462 mutants once for `ledge_hang.rs` and the adapter (comparisons, logic, negations, arithmetic, float and integer literals, state ids, buttons, enum constants, boolean literals, wrapping direction, removed statements and scratch stores, early returns, hook-pointer swaps, the adapter's stub callees, getter symbols and dispatch). `scratch/gen_ledge_test_mutants.py` appended 42 sampled mutants of `ledge_hang/tests.rs`; 34 constant mutants with all targets (`k001`-`k034`), 14 hand-written ones (`h001`-`h014`: the four hook swaps whose generated versions did not compile, the hang velocity, the shimmy vector, the ideal yaw, the session's modes, the order of the tail) and 6 retargeted adapter mutants (`b001`-`b006`) were appended with new ids; nothing was removed or rewritten (only `expect`/`reason` added). Every aliased function has at least one mutant.

Rounds: `w3-0001` baseline red (the grab/shimmy spec lacked the sound table's ROM entries; added, oracle `w3-o0004` green, 8 tests, 40 entries); `w3-0003` 65: 58 caught, 2 caught-unit, 3 build errors, 2 survivors; `w3-0004` 150: 130 caught, 8 caught-unit, 9 build errors, 3 survivors; `w3-0005` 221: 217 caught, 4 build errors (the generated hook swaps named functions that do not exist); `w3-0007` 56 (hand-written and test-file mutants): 13 caught, 1 build error, 42 stale-build: the mutants of `tests.rs` are `#[cfg(test)]` code, which no oracle build contains, so the tool cannot see them rebuilt and gives no verdict; `w3-0008` adapter mutants 52: 40 caught, 6 build errors (the build waited more than 600 s in a busy queue), 6 survivors (`a026`-`a031`: aimed at the hooks' interrupt symbol but not given the `hooks` target; retargeted as `b001`-`b006`); `w3-0009` the six timed-out builds and `b001`-`b006`: 12 caught. The `caught-unit` ones (the module's constants `0xA6`, `0x0D`, `0x1E`, ... in `m009`-`m034`) ran with the one target `hang` only; their copies `k009`-`k034` with all targets are caught by the oracle (`w3-0005`).

Survivors, all equivalent, each with `expect = "equivalent"` and a reason in the job file:
- `m051` (`folded > 90.0` to `90.1`) and `m050` (`>` to `>=`): the fold only chooses the near or the far side of the angle; the next test (below 10 degrees) is true only near 0 or 180, so any threshold between 10 and 170 gives the same result.
- `m057` (`difference < 0.0` to `<=`) and `m058` (`0.0` to `1.0`): a difference in [0, 1) has a folded angle below 10 degrees and returns the zero vector first.
- `m066` (the start `Vec3::ZERO` of the velocity): `set_xz_direction_keep_y` writes x and z, y stays 0.0 in both.

Last rounds: `w3-0012` (145 mutants spread over all functions, built from the final tree): 141 caught, 3 caught-unit (`m009`, `m021`, `m024`, constants whose all-targets copies `k009`, `k021`, `k024` the oracle catches), 1 expected-equivalent (`m058`). `w3-0013` (the last round, `--only m050,m051,m057,m066`): the four equivalents above, which carry `expect = "equivalent"` but had not run since they were flagged.

Not needed, with reasons:
- `a026`-`a031` (the hooks' interrupt symbol `func_80099B94` renamed): generated without the `hooks` target, so `w3-0008` could not see them. `b001`-`b006` have the identical file, old, new and nth with `targets = ["hooks"]` and were all caught in `w3-0009`; the hooks test compares all four slots of every table.
- `k001`-`k008`: copies of `m001`-`m008`, whose `+` is a trait-bound plus, so they are build errors with no arithmetic site.
- The 42 `t` mutants (`tests.rs`): `#[cfg(test)]` code, which no oracle build contains (`stale-build` in every round); decided by the coordinator on 2026-12-12.
- Build errors `m001`-`m008`, `m046`, `m119`, `m129`, `m132`, `h010` and the generated hook swaps `m257`, `m259`, `m298`, `m300` (the last four replaced by `h001`-`h004`).

Gate after the last code edit (`cargo fmt` of the oracle test): `gate_full.sh 3 --no-stamp` GREEN in 690 s, 886 of 886 tests passed.
