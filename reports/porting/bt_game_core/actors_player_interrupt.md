# Port report: `actors::player` — plan `g3/interrupt` (wave 4c step K0-a)

Worker w2. Status: **ported (10 of 10)**. Functions of this step: 10.

## Functions: cases, traps, mismatches, fix

| Original | Rust item | Cases | Traps (expected panics) | Mismatches | Fix |
|---|---|---|---|---|---|
| `func_8009989C` | `Interrupt::queue` | 504 | – | 0 | – |
| `func_80099A34` | `Interrupt::value` | 500 | – | 0 | – |
| `func_80099A40` | `Interrupt::value` | 500 | – | 0 | – |
| `func_80099A4C` | `Interrupt::marker` | 500 | – | 0 | – |
| `func_80099A58` | `Interrupt::word` | 500 | – | 0 | – |
| `func_80099A64` | `Interrupt::word` | 500 | – | 0 | – |
| `func_80099A70` | `Interrupt::word` | 500 | – | 0 | – |
| `func_80099A7C` | `Interrupt::position` | 500 | – | 0 | – |
| `func_8009AD14` | `Interrupt::set_marker` | 503 | – | 0 | – |
| `func_8009AD20` | `Interrupt::set_word` | 503 | – | 0 | – |

Traps are the stop points of the plan (panics of the port where the original reads beside a block); every trap case is compared with the original's outcome. Undefined results: none. Specifications: `verification/specs/bt_game_core/actors/player/interrupt.toml`.

## Deviations from the plan

See the module doc below. Of the three `set_word` originals only `func_8009AD20` is in this step's list; `AD2C`, `AD38` are merged into the same method and are the K1 porter's to map. The marker word is narrowed to 0..256 and mapped to `MarkerId(word - 1)`.

### Module docs (provenance and equivalence decisions)

From `state_machine/interrupt.rs`:

> The interrupt's arguments and its deferred queue (`Interrupt`, `core2/1E72EA0.c`).
>
> The block at +0xC0 of a player: the arguments a sender fills in for the running state's hook
> and the queue of five interrupts a state could not take. This step (4c K0-a) ports the getters
> [`Interrupt::value`] (`func_80099A34`, `func_80099A40`), [`Interrupt::marker`]
> (`func_80099A4C`), [`Interrupt::word`] (`func_80099A58`, `func_80099A64`, `func_80099A70`) and
> [`Interrupt::position`] (`func_80099A7C`), the setters [`Interrupt::set_marker`]
> (`func_8009AD14`) and [`Interrupt::set_word`] (`func_8009AD20`, and the two words that follow
> it, `func_8009AD2C` and `func_8009AD38`, merged into the one item), and
> [`Interrupt::queue`] (`func_8009989C`). The setters of the floats and the position, the reset
> and the replay belong to later steps.
>
> Equivalence decisions:
>
> * A float or word index beyond the block's two floats or three words panics (Q-4c3-6): the
> original's getters are one function per field and the merged items take the index.
> * The queue is a fixed array: a freed entry keeps its arguments, and a queued interrupt leaves
> the entry's second and third words as they were (O3, O10).

## C lookups

`core2/1E72EA0.c`.

## Glitch candidates and narrowed domains

The marker word's narrowing is a typed-id narrowing (the original stores any word); the specification draws the typed domain.

## Declarations added or missing

None missing.

## Deferred entries closed

None: the plan names no entry of `mapping/deferred.toml` for these functions.

## Gate and oracle runs

- `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` (1279 crate unit tests), `python3 -B tools/lint_port.py` (0 findings), `python3 -B tools/check_mapping.py tree` and `coverage` (0 problems), `python3 -B tools/spec_skeleton.py --check` (0 markers), `cargo doc --no-deps -p bt_game_core` with `RUSTDOCFLAGS=-D warnings`: all pass.
- Runner: `cargo fmt`, `cargo clippy --release --all-targets -- -D warnings`, `cargo test --release -p port_tests --test actors_player_interrupt -- --nocapture`: pass, 0 mismatches in every row above (500 cases per row at least).
- The whole suite (`gate_full.sh 2 --no-stamp`) and the mutation job run once for all 19 plans of this step; their results are in the final answer to the coordinator.
