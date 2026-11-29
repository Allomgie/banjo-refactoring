# Port report: `actors::player` — plan `g3/drone` (wave 4c step K0-a)

Worker w2. Status: **ported (6 of 6, plus the NULL variant)**. Functions of this step: 7.

## Functions: cases, traps, mismatches, fix

| Original | Rust item | Cases | Traps (expected panics) | Mismatches | Fix |
|---|---|---|---|---|---|
| `badrone_entrypoint_1` | `Drone::mode_property` | 500 | – | 0 | – |
| `badrone_entrypoint_3` | `Drone::mode` | 500 | – | 0 | – |
| `badrone_entrypoint_5` | `Drone::reset_walk` | 500 | – | 0 | – |
| `badrone_entrypoint_10` | `Drone::set_pass_through` | 504 | – | 0 | – |
| `badrone_entrypoint_11` | `Drone::set_on_arrival` | 506 | – | 0 | – |
| `badrone_entrypoint_33` | `Drone::set_look_point` | 509 | – | 0 | – |
| `badrone_entrypoint_11` | `Drone::set_on_arrival` | 500 | – | 0 | – |

Traps are the stop points of the plan (panics of the port where the original reads beside a block); every trap case is compared with the original's outcome. Undefined results: none. Specifications: `verification/specs/bt_game_core/actors/player/drone.toml`, `verification/specs/bt_game_core/actors/player/drone_null.toml`.

## Deviations from the plan

See the module docs below. The hook words of the block are function pointers: the adapter maps two distinct hooks with `fn_ref` and compares them with `fn_addr_eq`; the form data of the unit tests is built by hand (`FormData` has no `Default`).

### Module docs (provenance and equivalence decisions)

From `state_machine/drone.rs`:

> The drone state's request (`Drone`, `ba/drone`, `overlays/ba/drone.c`) and its functions.
>
> The block at +0x54 of a player holds what the game asks of a player it drives: the mode that
> runs, the mode that waits, and what a walk needs. This step (4c K0-a) ports the accessors and
> setters of the block: [`Drone::mode_property`] (`badrone_entrypoint_1`), [`Drone::mode`]
> (`_3`), [`Drone::reset_walk`] (`_5`), [`Drone::set_pass_through`] (`_10`),
> [`Drone::set_on_arrival`] (`_11`) and [`Drone::set_look_point`] (`_33`). The requests and the
> other accessors belong to later steps.
>
> Equivalence decisions:
>
> * A mode beyond the sixteen rows of the mode table panics (Q-4c3-6): the original reads beside
> the table.
> * The pass-through flag keeps the byte as it comes (O1): the original stores the low byte of
> its argument.
> * A `None` hook keeps the argument's bytes (Q-4c3-9 (a)).
> * The look point is taken by reference where the original takes it in a register (\[D\]).

## C lookups

`overlays/ba/drone.c` (overlay `badrone`).

## Glitch candidates and narrowed domains

The NULL look point has its own specification (`drone_null.toml`).

## Declarations added or missing

`FormData` has no `Default` (a 36-element array in it): `blank_form_data` in `port_tests/src/actors_player_support.rs` and a hand-built value in the unit tests.

## Deferred entries closed

None: the plan names no entry of `mapping/deferred.toml` for these functions.

## Gate and oracle runs

- `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` (1279 crate unit tests), `python3 -B tools/lint_port.py` (0 findings), `python3 -B tools/check_mapping.py tree` and `coverage` (0 problems), `python3 -B tools/spec_skeleton.py --check` (0 markers), `cargo doc --no-deps -p bt_game_core` with `RUSTDOCFLAGS=-D warnings`: all pass.
- Runner: `cargo fmt`, `cargo clippy --release --all-targets -- -D warnings`, `cargo test --release -p port_tests --test actors_player_drone -- --nocapture`: pass, 0 mismatches in every row above (500 cases per row at least).
- The whole suite (`gate_full.sh 2 --no-stamp`) and the mutation job run once for all 19 plans of this step; their results are in the final answer to the coordinator.

## Wave 4c step K1b

Plan `g3/drone`: `request_drone` with `DroneRequest` (the 13 entry points and `func_80800348_badrone` are one Rust function).

### Functions: cases, traps, mismatches

| Original | Rust item | Cases | Traps | Undefined | Mismatches |
|---|---|---|---|---|---|
| `badrone_entrypoint_17` | `request_drone` | 100 | 0 | 0 | 0 |
| `badrone_entrypoint_17` | `request_drone` | 100 | 0 | 0 | 0 |
| `badrone_entrypoint_17` | `request_drone` | 100 | 0 | 0 | 0 |
| `badrone_entrypoint_17` | `request_drone` | 100 | 0 | 0 | 0 |
| `badrone_entrypoint_18` | `request_drone` | 103 | 0 | 0 | 0 |
| `badrone_entrypoint_18` | `request_drone` | 103 | 0 | 0 | 0 |
| `badrone_entrypoint_18` | `request_drone` | 103 | 0 | 0 | 0 |
| `badrone_entrypoint_18` | `request_drone` | 103 | 0 | 0 | 0 |
| `badrone_entrypoint_19` | `request_drone` | 100 | 0 | 0 | 0 |
| `badrone_entrypoint_19` | `request_drone` | 100 | 0 | 0 | 0 |
| `badrone_entrypoint_19` | `request_drone` | 100 | 0 | 0 | 0 |
| `badrone_entrypoint_19` | `request_drone` | 100 | 0 | 0 | 0 |
| `badrone_entrypoint_20` | `request_drone` | 132 | 0 | 0 | 0 |
| `badrone_entrypoint_20` | `request_drone` | 132 | 0 | 0 | 0 |
| `badrone_entrypoint_20` | `request_drone` | 132 | 0 | 0 | 0 |
| `badrone_entrypoint_20` | `request_drone` | 132 | 0 | 0 | 0 |
| `badrone_entrypoint_21` | `request_drone` | 100 | 0 | 0 | 0 |
| `badrone_entrypoint_21` | `request_drone` | 100 | 0 | 0 | 0 |
| `badrone_entrypoint_21` | `request_drone` | 100 | 0 | 0 | 0 |
| `badrone_entrypoint_21` | `request_drone` | 100 | 0 | 0 | 0 |
| `badrone_entrypoint_22` | `request_drone` | 108 | 0 | 0 | 0 |
| `badrone_entrypoint_22` | `request_drone` | 108 | 0 | 0 | 0 |
| `badrone_entrypoint_22` | `request_drone` | 108 | 0 | 0 | 0 |
| `badrone_entrypoint_22` | `request_drone` | 108 | 0 | 0 | 0 |
| `badrone_entrypoint_24` | `request_drone` | 100 | 0 | 0 | 0 |
| `badrone_entrypoint_24` | `request_drone` | 100 | 0 | 0 | 0 |
| `badrone_entrypoint_24` | `request_drone` | 100 | 0 | 0 | 0 |
| `badrone_entrypoint_24` | `request_drone` | 100 | 0 | 0 | 0 |
| `badrone_entrypoint_25` | `request_drone` | 100 | 0 | 0 | 0 |
| `badrone_entrypoint_25` | `request_drone` | 100 | 0 | 0 | 0 |
| `badrone_entrypoint_25` | `request_drone` | 100 | 0 | 0 | 0 |
| `badrone_entrypoint_25` | `request_drone` | 100 | 0 | 0 | 0 |
| `badrone_entrypoint_26` | `request_drone` | 100 | 0 | 0 | 0 |
| `badrone_entrypoint_26` | `request_drone` | 100 | 0 | 0 | 0 |
| `badrone_entrypoint_26` | `request_drone` | 100 | 0 | 0 | 0 |
| `badrone_entrypoint_26` | `request_drone` | 100 | 0 | 0 | 0 |
| `badrone_entrypoint_27` | `request_drone` | 100 | 0 | 0 | 0 |
| `badrone_entrypoint_27` | `request_drone` | 100 | 0 | 0 | 0 |
| `badrone_entrypoint_27` | `request_drone` | 100 | 0 | 0 | 0 |
| `badrone_entrypoint_27` | `request_drone` | 100 | 0 | 0 | 0 |
| `badrone_entrypoint_28` | `request_drone` | 100 | 0 | 0 | 0 |
| `badrone_entrypoint_28` | `request_drone` | 100 | 0 | 0 | 0 |
| `badrone_entrypoint_28` | `request_drone` | 100 | 0 | 0 | 0 |
| `badrone_entrypoint_28` | `request_drone` | 100 | 0 | 0 | 0 |
| `func_80800348_badrone` | `request_drone` | 101 | 0 | 0 | 0 |
| `func_80800348_badrone` | `request_drone` | 101 | 0 | 0 | 0 |
| `func_80800348_badrone` | `request_drone` | 101 | 0 | 0 | 0 |
| `func_80800348_badrone` | `request_drone` | 101 | 0 | 0 | 0 |
| `func_80800348_badrone` | `request_drone` | 101 | 0 | 0 | 0 |
| `func_80800348_badrone` | `request_drone` | 101 | 0 | 0 | 0 |
| `func_80800348_badrone` | `request_drone` | 101 | 0 | 0 | 0 |
| `func_80800348_badrone` | `request_drone` | 101 | 0 | 0 | 0 |
| `func_80800348_badrone` | `request_drone` | 101 | 0 | 0 | 0 |
| `func_80800348_badrone` | `request_drone` | 101 | 0 | 0 | 0 |
| `func_80800348_badrone` | `request_drone` | 101 | 0 | 0 | 0 |
| `func_80800348_badrone` | `request_drone` | 101 | 0 | 0 | 0 |
| `func_80800348_badrone` | `request_drone` | 101 | 0 | 0 | 0 |
| `func_80800348_badrone` | `request_drone` | 101 | 0 | 0 | 0 |
| `func_80800348_badrone` | `request_drone` | 101 | 0 | 0 | 0 |
| `func_80800348_badrone` | `request_drone` | 101 | 0 | 0 | 0 |
| `func_80800348_badrone` | `request_drone` | 101 | 0 | 0 | 0 |
| `func_80800348_badrone` | `request_drone` | 101 | 0 | 0 | 0 |
| `func_80800348_badrone` | `request_drone` | 101 | 0 | 0 | 0 |
| `func_80800348_badrone` | `request_drone` | 101 | 0 | 0 | 0 |

### Deviations from the plan

`_23` and `_29` are not in the plan but are variants of `request_drone`: covered too. The captor is a `MarkerId(u8)` where the original keeps a word: drawn 0..255, written back only for `_18`.

### C lookups

None.

### Glitch candidates and narrowed domains

None.

### Declarations added or missing

`DroneBounds`, `DroneRequest`.

### After the review (coordinator's addendum)

`drone_k1b.toml` loads its overlays by `overlays = ["badrone", "badata"]` instead of a primary `overlay`: its 15 entries do not return when the runner's i20 sweep relocates the overlay without the player's state, which pulled the sweep under its threshold (87.6 %). The drone oracle stays at 0 mismatches.
