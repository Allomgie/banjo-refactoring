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
