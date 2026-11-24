# Port report: `actors::player` — plan `g2/handover` (wave 4c step K0-a)

Worker w2. Status: **ported (21 of 21)**. Functions of this step: 21.

## Functions: cases, traps, mismatches, fix

| Original | Rust item | Cases | Traps (expected panics) | Mismatches | Fix |
|---|---|---|---|---|---|
| `func_8009E958` | `PlayerHandover::transformation` | 500 | – | 0 | – |
| `func_8009E964` | `PlayerHandover::egg` | 500 | – | 0 | – |
| `func_8009E970` | `PlayerHandover::egg_time` | 500 | – | 0 | – |
| `func_8009E97C` | `PlayerHandover::boots_time` | 500 | – | 0 | – |
| `func_8009E988` | `PlayerHandover::trainers_time` | 500 | – | 0 | – |
| `func_8009E994` | `PlayerHandover::first_person_mark` | 500 | – | 0 | – |
| `func_8009EA20` | `PlayerHandover::mumbo_casting` | 500 | – | 0 | – |
| `func_8009EA4C` | `PlayerHandover::arrival` | 500 | – | 0 | – |
| `func_8009EA58` | `PlayerHandover::backpack_occupied` | 500 | – | 0 | – |
| `func_8009EA64` | `PlayerHandover::ride_actor` | 500 | – | 0 | – |
| `func_8009EA70` | `PlayerHandover::shoes_mode` | 500 | – | 0 | – |
| `func_8009EA88` | `PlayerHandover::torpedo_time` | 500 | – | 0 | – |
| `func_8009E9D8` | `PlayerHandover::set_transformation` | 503 | – | 0 | – |
| `func_8009E9E4` | `PlayerHandover::set_egg` | 506 | – | 0 | – |
| `func_8009E9F0` | `PlayerHandover::set_egg_time` | 509 | – | 0 | – |
| `func_8009EA08` | `PlayerHandover::set_torpedo_time` | 509 | – | 0 | – |
| `func_8009EAD0` | `PlayerHandover::set_arrival` | 504 | – | 0 | – |
| `func_8009EADC` | `PlayerHandover::set_backpack_occupied` | 506 | – | 0 | – |
| `func_8009EAE8` | `PlayerHandover::set_ride_actor` | 506 | – | 0 | – |
| `func_8009EB0C` | `PlayerHandover::set_trainers_time` | 509 | – | 0 | – |
| `func_8009EB18` | `PlayerHandover::set_first_person_mark` | 506 | – | 0 | – |

Traps are the stop points of the plan (panics of the port where the original reads beside a block); every trap case is compared with the original's outcome. Undefined results: none. Specifications: `verification/specs/bt_game_core/actors/player/handover.toml`.

## Deviations from the plan

- Of the plan's 28 accessors of F1 this step ports the 21 of its list; `set_boots_time`, `set_mumbo_casting`, `set_shoes_mode`, `clockwork_value`, `set_clockwork_value`, `statue_value`, `set_statue_value` and the world functions (`reset_for_free`, `clear_shoe_times`, the session resets) are other steps'.
- `set_backpack_occupied` (`func_8009EADC`) is category D (`int` without `return`): the port returns nothing.
- Typed ids narrow the oracle domain (`TransformationId`, `Arrival` are bytes): the specification draws the byte's whole domain.

### Module docs (provenance and equivalence decisions)

From `lifecycle/handover.rs`:

> What a player hands over to the next map.
>
> Provenance: `core2/1E78170.c` (the hand-over record `D_80127040` to `D_80127083`), plan
> `4c/g2/handover.md` F1. This step (4c K0-a) ports the record's 21 accessors of the plan's 28
> (the rest are the other steps' or are the reset/free functions, which need world traits).
>
> Equivalence decisions:
> - The record is one field per global; the byte setters store the low byte of the `int`/`u32`
> they get (`as u8`), `func_8009EAE8` stores the low half of its argument (`as i16`), and the
> getter of the ride sign-extends the `s16` (C1).
> - Typed ids narrow the oracle domain (`TransformationId`, `Arrival` are bytes): the spec draws
> the byte's whole domain.
> - `func_8009EADC` is declared `int` without a `return` (the plan's D): the port returns
> nothing; no caller reads the value.

## C lookups

`core2/1E78170.c`: the globals' declared types (`u8` bytes, `s16` ride, `s32` backpack).

## Glitch candidates and narrowed domains

None. Every global of the record is a state word of its own type, drawn whole.

## Declarations added or missing

None missing.

## Deferred entries closed

None: the plan names no entry of `mapping/deferred.toml` for these functions.

## Gate and oracle runs

- `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` (1279 crate unit tests), `python3 -B tools/lint_port.py` (0 findings), `python3 -B tools/check_mapping.py tree` and `coverage` (0 problems), `python3 -B tools/spec_skeleton.py --check` (0 markers), `cargo doc --no-deps -p bt_game_core` with `RUSTDOCFLAGS=-D warnings`: all pass.
- Runner: `cargo fmt`, `cargo clippy --release --all-targets -- -D warnings`, `cargo test --release -p port_tests --test actors_player_handover -- --nocapture`: pass, 0 mismatches in every row above (500 cases per row at least).
- The whole suite (`gate_full.sh 2 --no-stamp`) and the mutation job run once for all 19 plans of this step; their results are in the final answer to the coordinator.
