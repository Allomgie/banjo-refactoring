# Port report: `actors::player::states::drone` dispatcher and small modes (look, fired, suck under, wait for the clockwork Kazooie, fall to death, jump)

## Wave 4d unit s1/drone — the drone's mode dispatcher and six modes (`bs/drone.c`, `bs/drone/{look,fired,suckunder,waitbabykaz,falldie,jump}.c`)

Worker w4, session W4_P04. Status: **33 of 33 functions ported and verified** (dispatcher 5, look 5, fired 4, suck under 5, wait for
the clockwork Kazooie 4, fall to death 5, jump 5; the thin hooks among them are the family's `drone_answer_interrupt`,
`drone_answer_interrupt_later`, `drone_do_nothing` and `drone_release_position` in `states/drone.rs`). Port in
`crates/bt-game-core/src/actors/player/states/drone.rs` and `drone/{look,fired,suck_under,wait_clockwork_kazooie,fall_die,jump}.rs`; the test worlds
`drone/mode_probe.rs` and `drone/other_probe.rs` (`#[cfg(test)]`). Every function carries its `#[doc(alias)]`; none has an alias on main, none is deferred.

### Findings and function table

| Original | Rust |
|---|---|
| `func_80800000_bsdrone` | `DroneModeEntry::of` (mode byte to the row of the 16-row table `D_80800180_bsdrone`; unlisted modes to row 0) |
| `bsdrone_entrypoint_0` to `_3` | `drone_enter` (takes the pending request first), `drone_update`, `drone_exit`, `drone_interrupt` (through `drone_mode_hook`, which builds a row's `StateHook` with `hook_of`) |
| `bsdronelook_entrypoint_0` to `_3` | `look::drone_look_exit`, `drone_look_enter`, `clamp_look_pitch`, `drone_look_update` |
| `bsdronelook_entrypoint_4`, `bsdronebubbled_entrypoint_6` | `drone_answer_interrupt` |
| `bsdronefired_entrypoint_0`, `_1`, `_3` | `fired::drone_fired_exit`, `drone_fired_enter`, `drone_fired_update` |
| `bsdronefired_entrypoint_2`, `bsdronejump_entrypoint_3`, `bsdronebitten_entrypoint_2`, `_8` | `drone_answer_interrupt_later` |
| `func_80800000_bsdronesuckunder` | `suck_under::pull_under` |
| `bsdronesuckunder_entrypoint_0`, `bsdronejump_entrypoint_1` | `drone_release_position` |
| `bsdronesuckunder_entrypoint_1` to `_3` | `suck_under::drone_suck_under_enter`, `drone_suck_under_interrupt`, `drone_suck_under_update` |
| `bsdronewaitbabykaz_entrypoint_0` (and `bsdronebubbled_entrypoint_4`, `_7`) | `drone_do_nothing` |
| `bsdronewaitbabykaz_entrypoint_1` to `_3` | `wait_clockwork_kazooie::drone_wait_clockwork_enter`, `drone_wait_clockwork_interrupt`, `drone_wait_clockwork_update` |
| `func_80800000_bsdronefalldie` | `fall_die::set_fall_stage` (`FallStage`) |
| `bsdronefalldie_entrypoint_0` to `_3` | `fall_die::drone_fall_die_exit`, `_enter`, `_interrupt`, `_update` |
| `bsdronejump_entrypoint_0` | `jump::drone_jump_arc` (the goto movement's step hook, passed as a function) |
| `bsdronejump_entrypoint_2`, `_4` | `jump::drone_jump_enter`, `drone_jump_update` |

Design: narrow trait `DroneModeServices: PlayersState` with one method per callee of the six modes (the adapter answers each by a stub at the
callee's symbol); `DroneModeBounds`, and `DroneModesBounds` = `DroneWalkBounds + DroneTransformBounds + DroneVanishBounds + DroneModeBounds` for the
dispatcher (the follow-up the walks report announced). The dispatcher's enter/update/exit/interrupt are `StateHook`s of the row; the row of the mode 5
has NULL hooks in the original: enter, update and exit fault (the port panics with a message), the interrupt is skipped.

Seven oracle tests in one file (`actors_player_states_drone_modes`, one per specification; the whole file runs in about 20 s): 33 entries, 0 mismatches
in the last run (w4-o0003); cases per entry 800 (look, fired, wait), 1000 (suck under 1200; fall, jump 1000), 1500 (dispatcher).
Mismatches the oracle found, all fixed in the specifications or the adapter (none in the port's logic): the library helpers the modes call
(`func_800EFA4C`, `func_800F1DF4`) belong in `allow`; the dispatcher runs the small modes' overlays for real in the original, so `allow` names the
overlays (`bsdronelook:*`, ...); with the data overlay `badata` loaded (fall to death, dispatcher) its stubs are named without the loader's underscore
and the real `badata_entrypoint_16` (the death track) runs; the pitch clamp is not given NaN or infinity (the original traps on the float).

### Deviations from the plan

- **`DroneModeServices`** (the plan's per-mode trait set) is one trait for the six small modes; its names deliberately overlap `DroneWalkServices` (a mode is bounded
  only by `DroneModeBounds`, so no call is ambiguous); the dispatcher's bound unites all.
- **Yaw, animation-controller, clockwork-slot and timer operations are services** (one stub each) so that the adapter needs the record, the drone block, the step timers
  and the twelve scratch bytes only.
- **Row 5** (see above).

### C lookups

- `bsdronewaitbabykaz_entrypoint_1`: the duration is passed with `lw a2` (the raw word, no conversion).
- `bsdronefalldie` enter fetches the animation controller before reading the profile (`_badata_entrypoint_6`); the adapter keeps this order. The range plays once when start equals end (`setStart`, playback type 1), else loops (type 4).
- The jump enter hands the movement the address of the drone block's destination; the adapter does the same through the by-address pointee.

### Glitch candidates and narrowed domains

None found. Narrowed domains of the oracle: **the dispatcher's world serves the six small modes only** (mode and request bytes are drawn from 2, 3, 10, 11, 14, 15; the other nine rows' services are the walking, transform and vanish modes', verified in their own units; their hook rows are covered by the unit tests `dispatch_tests`, which compare the hooks with `fn_addr_eq`); the mode 5 fault is a unit test; the pitch has no NaN/infinity; the vectors stubs hand out have no values just above the smallest normal float (B-10, with the reasons in the specifications).

### Declarations added or missing

`DroneModeEntry` and `FallStage` in `integration/types.toml` (no `} Name;` origin: the table row is a data array). Trait `DroneModeServices` is not catalogued (no trait kind). Missing: none.

### Deferred entries closed

None.

### Oracle, unit tests, gates

- Specifications `verification/specs/bt_game_core/actors/player/states/drone_{dispatch,look,fired,suck_under,wait_clockwork,fall_die,jump}.toml` (generated by `scratch/gen_specs.py`, not in the repository).
- Oracle runs until green: 3 (w4-o0001 to w4-o0003; the first two found the mismatch classes above).
- Unit tests: 138 in the filter `states::drone` (about 50 of them new: the six modes and the dispatcher's rows, hook identity, mode 5), with logging test worlds.
- Gate runs: 2 (the first RED on `lint_port` data-literal in test code, fixed; suite 983 passed).
- Lints: clippy `-D warnings`, `cargo doc`, `cargo fmt --check` clean in both repositories before the first gate.

### Mutation check

`scripts/mutants.toml` was generated once by `scratch/gen_mutants.py` (194 mutants: every constant of the six modes, every table arm, branch inversions, dropped and swapped calls, the dispatcher's rows, discriminants and hook pointers swapped, and hooks of the nine other rows). One target `modes` (the whole oracle test file) and one unit `drone-unit` (`states::drone`). Every aliased function and every hook row has at least one mutant; each thin hook is covered through the rows that hold it and the unit test `each_thin_hook_asks_its_own_answer_once`; each hook pointer through `fn_addr_eq` unit tests.

| Ticket | Mutants | Result |
|---|---|---|
| w4-0001 | m000 to m097 | 96 caught, 1 survived (`m035`), 1 build-error (`m058`) |
| w4-0002 | m058 (rewritten) and m098 to m193 | 79 caught, 14 caught-unit, 1 survived (`m123`), 3 build-error (`m161` to `m163`, discriminant literals) |
| w4-0003 | `m035`, `m123` (both `expect = "equivalent"`), `m161` to `m163` (rewritten) | 2 expected-equivalent, 1 caught-unit (`m161`), 2 caught; then stale: the gate's lint_port flagged two long literal lists in a test of `wait_clockwork_kazooie.rs`, split |
| w4-0006 (final) | the same five, after the lint fix | see `mut/w4-0006/result.md` (hash line quoted in the final message) |

Classification of what is not `caught`:

- **caught-unit (14):** the nine hook rows outside the oracle's domain (goto, transform, vanish, bitten, dragged, slide, bubbled, bubbled again), the rows `m155`, `m160`, `m192`, `m193`, and `m176` (the mode 5 row with hooks): the dispatcher oracle's domain is the six small modes, the rest is seen by `dispatch_tests`.
- **Equivalent (2, each carries `expect = "equivalent"` and an exact-site reason):** `m035` (the pitch clamp's lower bound `<=`: at exactly -65 both branches give -65); `m123` (the fall's enter stores the start stage and then the falling stage, nothing reads the stage between).
- **build-error `m058`, `m161` to `m163`:** rewritten (a missing import; discriminant literals that duplicated another row's) and run again in the final round.

### Helpers (new `port_tests/src` modules without `pub const SPEC`)

None: `actors_player_states_drone_modes` exposes `SPEC` (the dispatcher's) and `SPEC_*` per mode and `candidate`.

### Files and fragments

Port: `drone.rs`, `drone/{look,fired,suck_under,wait_clockwork_kazooie,fall_die,jump}.rs`, `drone/mode_probe.rs`, `drone/other_probe.rs`. Specifications: the seven files above.
Adapter and test: `port_tests/src/actors_player_states_drone_modes.rs`, `port_tests/tests/actors_player_states_drone_modes.rs`, one line in `port_tests/src/lib.rs`. Fragments (`integration/`): `mapping.toml` (the seven TUs `ported`), `types.toml`, `lib_rs.txt`.
