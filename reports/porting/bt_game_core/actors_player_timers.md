# Port report: `actors::player` — plan `g3/timers` (wave 4c step K0-a)

Worker w2. Status: **ported (8 of 8)**. Functions of this step: 8.

## Functions: cases, traps, mismatches, fix

| Original | Rust item | Cases | Traps (expected panics) | Mismatches | Fix |
|---|---|---|---|---|---|
| `bastatetimer_get` | `StateTimers::get` | 502 | – | 0 | – |
| `bastatetimer_getPrevious` | `StateTimers::previous` | 502 | – | 0 | – |
| `bastatetimer_isActive` | `StateTimers::is_active` | 502 | – | 0 | – |
| `bastatetimer_isDone` | `StateTimers::is_done` | 502 | – | 0 | – |
| `bastatetimer_set` | `StateTimers::set` | 514 | – | 0 | – |
| `batimer_decrement` | `StepTimers::count_down` | 502 | – | 0 | – |
| `batimer_get` | `StepTimers::get` | 502 | – | 0 | – |
| `batimer_set` | `StepTimers::set` | 512 | – | 0 | – |

Traps are the stop points of the plan (panics of the port where the original reads beside a block); every trap case is compared with the original's outcome. Undefined results: none. Specifications: `verification/specs/bt_game_core/actors/player/timers.toml`, `verification/specs/bt_game_core/actors/player/timers_step.toml`.

## Deviations from the plan

See the module docs below.

### Module docs (provenance and equivalence decisions)

From `state_machine/state_timers.rs`:

> The ten state timers (`StateTimers`, `ba/statetimer`, `core2/bastatetimer.c`).
>
> The block at +0x3C of a player: ten timers that count down by themselves once a frame and keep
> their value of the frame before. This step (4c K0-a) ports the readers and the setter:
> [`StateTimers::get`] (`bastatetimer_get`), [`StateTimers::previous`] (`bastatetimer_getPrevious`),
> [`StateTimers::is_active`] (`bastatetimer_isActive`), [`StateTimers::is_done`]
> (`bastatetimer_isDone`) and [`StateTimers::set`] (`bastatetimer_set`). The size function and
> the empty free are dropped (D-20); the edge test, the clear, the init and the frame's update
> belong to later steps.
>
> Equivalence decisions:
>
> * A timer id beyond the ten panics (Q-4c3-6): the original reads beside the block.
> * The tests compare with `0.0`, so `-0.0` counts as zero, as in the original.

From `state_machine/timers.rs`:

> The fifteen stepped timers (`StepTimers`, `ba/timer`).
>
> The block at +0x13C of a player: fifteen timers that whoever uses one steps, up or down, and
> that keep their value before the last step. This step (4c K0-a) ports [`StepTimers::get`]
> (`batimer_get`), [`StepTimers::set`] (`batimer_set`) and [`StepTimers::count_down`]
> (`batimer_decrement`). The size function is dropped (D-20).
>
> Equivalence decisions:
>
> * The original's `batimer_decrement` asks the frame's delta only when the timer is not zero;
> the port takes the delta as a parameter (Q-4c3-13): the caller reads it first.
> * A timer id beyond the fifteen panics (Q-4c3-6): the original reads beside the block.

## C lookups

`core2/bastatetimer.c`, `overlays/ba/timer.c`.

## Glitch candidates and narrowed domains

None.

## Declarations added or missing

None missing.

## Deferred entries closed

None: the plan names no entry of `mapping/deferred.toml` for these functions.

## Gate and oracle runs

- `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` (1279 crate unit tests), `python3 -B tools/lint_port.py` (0 findings), `python3 -B tools/check_mapping.py tree` and `coverage` (0 problems), `python3 -B tools/spec_skeleton.py --check` (0 markers), `cargo doc --no-deps -p bt_game_core` with `RUSTDOCFLAGS=-D warnings`: all pass.
- Runner: `cargo fmt`, `cargo clippy --release --all-targets -- -D warnings`, `cargo test --release -p port_tests --test actors_player_timers -- --nocapture`: pass, 0 mismatches in every row above (500 cases per row at least).
- The whole suite (`gate_full.sh 2 --no-stamp`) and the mutation job run once for all 19 plans of this step; their results are in the final answer to the coordinator.

## Wave 4c step K1a

One function: `bastatetimer_clear` (`core2/bastatetimer.c`), `StateTimers::clear` in `state_machine/state_timers.rs` (`set` with 0.0). Specification: an entry added to `timers.toml` (`bastatetimer_set` runs for real); adapter `actors_player_timers.rs` (extended).

| Original | Rust item | Cases | Traps | Mismatches |
|---|---|---|---|---|
| `bastatetimer_clear` | `StateTimers::clear` | 502 | 0 | 0 |

### Deviations from the plan

None (F9: `clear(&mut self, timer)` as planned).

### C lookups

None.

### Glitch candidates and narrowed domains

The timer id is drawn 0 to 9 (the block's ten timers; a larger id panics in the port, Q-4c3-6).

### Declarations added or missing

None.

## Wave 4c rest

Ports the rest of `g3/timers`: 11 functions, 1208 bytes, in `state_machine/state_timers.rs` (`core2/bastatetimer.c`) and `state_machine/timers.rs` (`overlays/ba/timer.c`). Dropped by the plan (D-20): `bastatetimerList_getSize`, `bastatetimerlist_free`, `batimer_get_size`.

### Functions (11 of 11 oracle-green, 0 mismatches)

Specifications `verification/specs/bt_game_core/actors/player/timers.toml` and `timers_step.toml`: the earlier entries by hand, the rest generated by `scripts/mkspec_timers.py` (after the marker line in each file). Adapter `actors_player_timers.rs` extended (`TimersWorld` for the frame's update).

| Original | Rust item | Cases | Traps | Mismatches |
|---|---|---|---|---|
| `bastatetimer_isAt` | `StateTimers::is_at` | 524 | 0 | 0 |
| `bastatetimerlist_init` | `StateTimers::reset` | 500 | 0 | 0 |
| `bastatetimerlist_update` | `update_state_timers` (+ `StateTimers::count_down`) | 500 | 0 | 0 |
| `batimer_incrementBy` | `StepTimers::count_up` | 2018 | 0 | 0 |
| `batimer_increment` | `StepTimers::count_up` | 2002 | 0 | 0 |
| `batimer_isAt_falling` | `StepTimers::fell_through` | 2024 | 0 | 0 |
| `batimer_isAt_rising` | `StepTimers::rose_through` | 2024 | 0 | 0 |
| `batimer_isLessThan` | `StepTimers::is_below` | 2024 | 0 | 0 |
| `batimer_isGreaterThan` | `StepTimers::is_above` | 2024 | 0 | 0 |
| `batimer_isNonzero` | `StepTimers::is_running` | 2002 | 0 | 0 |
| `batimer_isZero` | `StepTimers::is_zero` | 2002 | 0 | 0 |

The frame's delta is the state word `frame_delta` (`D_8012C760`, read for real by `func_800D8FF8`); the update's timers are drawn from 0 to 0.12 with specials at the delta's values and one ulp either side (the "equal to the delta" and clamp cases); the stub `func_800F424C` answers random booleans. The edge tests have their own block layout with few values (0, 0.5, 1, 1.5), so that `time` meets `now` and `previous` (the first round's oracle missed two boundary mutants with the wider draw).

### Deviations from the plan

- **C6 / F11 (the world function).** The plan puts `is_noticeable` on `LifecycleWorld`; on main it is `api::PlayerWorld::is_noticeable` (a trait of about 200 methods). `update_state_timers` is bounded by `PlayersState + EngineWorld + Noticeability`, a new narrow trait declared in `state_timers.rs` (one method, `is_noticeable`) with a blanket impl for every `api::PlayerWorld`, so the concrete world needs no extra impl and the test world only the one method (coordinator note 12).
- No other: signatures, names and the cut are the plan's (F10 `reset`, F11 `update_state_timers` with `count_down(delta, hidden)`, F13 `count_up(id, delta)`, F17 to F22).

### C lookups

One: `core2/bastatetimer.c` `bastatetimerlist_update` and `bastatetimerlist_init` (kind: unverifiable name: the local `controllable` is `!func_800F424C`, i.e. "not noticeable"; the plan's row is right), and `overlays/ba/timer.c` for the direction of `batimer_isLessThan` and `_isGreaterThan` (kind: plan unclear: "strict comparisons" without a direction: `now < time` and `now > time`). Nothing else differed from the plan.

### Glitch candidates and narrowed domains

None. A timer id beyond the block panics as before (Q-4c3-6). The hold flag byte is modelled as a bool; the specification draws it 0 or 1 (assumption \[A\]: nothing in the game stores another value; the original only tests it for non-zero).

### Declarations added or missing

`Noticeability` (a trait, see the deviation). No type of `types.toml` (no fragment). TU entries `core2/bastatetimer.c` and `overlays/ba/timer.c` to `ported` (mapping.toml fragment); decomp note on the misleading local name (decomp_notes.md). No `lib_rs.txt` line (the module is registered).

### Deferred entries closed

None.

### Helpers

None.

### Unit tests

6 new (`is_at`, `reset`, `count_down` holds/clamps/skips zero, `count_up`, the edge tests, the comparisons).

### Gate and oracle runs

Final gate `gate_full.sh 2 --no-stamp`: GREEN in 413 s on 24 cores (fmt, clippy, tests, doc, check_mapping tree/coverage/deferred, lint_port, spec_skeleton, types_classify, gen_tu_map, runner clippy, runner suite 517 of 517). Oracle test runs for this unit: 9 (two were setup failures: a spec file I truncated by a script bug and restored, and the missing timer id of the init/update entries).

### Mutation

Round 1 (`w2-0001`, 50 mutants, `scripts/mutants.toml` from `scripts/gen_mutants.py`): 47 caught, 2 caught-unit, 1 expected-equivalent (m023: the clamp `now < 0.0` against `<= 0.0` writes the 0.0 already there). The two caught-unit mutants, m033 (`fell_through`: previous boundary) and m038 (`rose_through`: now boundary), were an oracle gap: `time` rarely met `previous` or `now`. Closed with the layout `StepTimerEdge` (values 0, 0.5, 1, 1.5) for the two edge tests and 2000 cases for the step specification. Round 2: `--only m023,m033,m038` on the final tree; its result is in the report message.
