# Port report: `actors::player` — plan `g3/helpers` (wave 4c step K0-a)

Worker w2. Status: **ported (1 of 1)**. Functions of this step: 1.

## Functions: cases, traps, mismatches, fix

| Original | Rust item | Cases | Traps (expected panics) | Mismatches | Fix |
|---|---|---|---|---|---|
| `func_8009F3BC` | `fall_time` | 500 | – | 0 | – |

Traps are the stop points of the plan (panics of the port where the original reads beside a block); every trap case is compared with the original's outcome. Undefined results: none. Specifications: `verification/specs/bt_game_core/actors/player/helpers.toml`.

## Deviations from the plan

See the module doc below.

### Module docs (provenance and equivalence decisions)

From `state_machine/helpers.rs`:

> The helpers of the states (`StateHelpers`): decisions, modes, turning, music.
>
> This step (4c K0-a) ports [`fall_time`] (`func_8009F3BC`), the knockback's flight time; the
> other helpers belong to later steps.
>
> Equivalence decisions:
>
> * [`fall_time`] steps with the original's sixtieth of a second and the three updates in its
> order (R-4.5a): no closed formula, so every rounding of the `f32` steps is the original's.
> * It does not end for an acceleration that never brings the height down (not negative); the
> original does not either.

## C lookups

`core2/1E78BF0.c`.

## Glitch candidates and narrowed domains

The player pointer of `func_8009F3BC` is NULL in every case (it is not read); the acceleration is drawn over [-100, -1].

## Declarations added or missing

None missing.

## Deferred entries closed

None: the plan names no entry of `mapping/deferred.toml` for these functions.

## Gate and oracle runs

- `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` (1279 crate unit tests), `python3 -B tools/lint_port.py` (0 findings), `python3 -B tools/check_mapping.py tree` and `coverage` (0 problems), `python3 -B tools/spec_skeleton.py --check` (0 markers), `cargo doc --no-deps -p bt_game_core` with `RUSTDOCFLAGS=-D warnings`: all pass.
- Runner: `cargo fmt`, `cargo clippy --release --all-targets -- -D warnings`, `cargo test --release -p port_tests --test actors_player_helpers -- --nocapture`: pass, 0 mismatches in every row above (500 cases per row at least).
- The whole suite (`gate_full.sh 2 --no-stamp`) and the mutation job run once for all 19 plans of this step; their results are in the final answer to the coordinator.

## Wave 4c step K1b

Plan `g3/helpers`: 1 function (`fall_state`).

### Functions: cases, traps, mismatches

| Original | Rust item | Cases | Traps | Undefined | Mismatches |
|---|---|---|---|---|---|
| `func_8009F354` | `fall_state` | 300 | 0 | 0 | 0 |
| `func_8009F354` | `fall_state` | 300 | 0 | 0 | 0 |
| `func_8009F354` | `fall_state` | 300 | 0 | 0 | 0 |
| `func_8009F354` | `fall_state` | 300 | 0 | 0 | 0 |

### Deviations from the plan

None.

### C lookups

None.

### Glitch candidates and narrowed domains

None.

### Declarations added or missing

`PlayerFlagId::FALL_HANDLED` (0x0F).
