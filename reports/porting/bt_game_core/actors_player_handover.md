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

---

# Wave 4c rest: `g2/handover` (step rest_g2_handover)

Worker w5. Status: **ported (14 of 14 of the rest; 35 of 35 of the plan)**. Functions of this step: 14 (424 bytes, `core2/1E78170.c`).

The rest list: the plan's F1 to F7 (35 functions) minus the 21 of K0-a. The coordinator's machine list (from §2's Original column) had 7 of the 14; it missed `func_8009E9FC`, `func_8009EA14`, `func_8009EA7C`, `func_8009EA94`, `func_8009EAA0`, `func_8009EAF4` and `func_8009EB00`, which §5's F1 row names as pairs (`9EA14`/`9EA94` is the clockwork value, `9EA7C`/`9EB00` the statue value).

## Functions: cases, traps, mismatches, fix

| Original | Bytes | Rust item | Cases | Traps | Mismatches | Fix |
|---|---|---|---|---|---|---|
| `func_8009E880` | 0x34 | `PlayerHandover::reset_for_free` | 500 | – | 0 | – |
| `func_8009E8B4` | 0x20 | `reset_for_session` | 500 | – | 0 | – |
| `func_8009E8D4` | 0x84 | `reset_for_game` | 500 | – | 0 | – |
| `func_8009E9A0` | 0x08 | `level_entered` | 500 | – | 0 | – |
| `func_8009E9A8` | 0x30 | `PlayerHandover::clear_shoe_times` | 500 | – | 0 | – |
| `func_8009E9FC` | 0x0c | `PlayerHandover::set_boots_time` | 509 | – | 0 | – |
| `func_8009EA14` | 0x0c | `PlayerHandover::clockwork_value` | 500 | – | 0 | – |
| `func_8009EA2C` | 0x20 | `is_dragon_kazooie` | 500 | – | 0 | – |
| `func_8009EA7C` | 0x0c | `PlayerHandover::statue_value` | 500 | – | 0 | – |
| `func_8009EA94` | 0x0c | `PlayerHandover::set_clockwork_value` | 509 | – | 0 | – |
| `func_8009EAA0` | 0x0c | `PlayerHandover::set_mumbo_casting` | 506 | – | 0 | – |
| `func_8009EAAC` | 0x24 | `set_dragon_kazooie` | 504 | – | 0 | – |
| `func_8009EAF4` | 0x0c | `PlayerHandover::set_shoes_mode` | 506 | – | 0 | – |
| `func_8009EB00` | 0x0c | `PlayerHandover::set_statue_value` | 509 | – | 0 | – |

Specification: `verification/specs/bt_game_core/actors/player/handover.toml` (extended: the two state words `statue_value` (`D_80127068`) and `clockwork_value` (`D_8012706C`) and the 14 entries; K0-a's 21 entries are unchanged). Adapter and test: `port_tests/src/actors_player_handover.rs`, `port_tests/tests/actors_player_handover.rs` (extended). Undefined results: none.

How the oracle sees each function:
- The seven accessors and the free, the shoes' reset: the record's state words before and after, drawn whole (bytes over 0..=0xFF, times with the special values). The byte setters get 0x100 and -1, the shoes' setter 0x1FF and 0xFFFFFFFF.
- `reset_for_free` runs for real in both; `clear_shoe_times` runs the two setters for real (`allow` of `func_8009E9FC`, `func_8009EB0C`).
- `reset_for_session`: one stub, the abilities' hook `func_800C6E58`.
- `reset_for_game`: stubs `func_800C6E60`, `func_800D3B60` (a random byte) and `func_800DA524` (argument 0x3EC); the ride's setter `func_8009EAE8` runs for real. The stub log fixes the order of the calls (the flag's call after the stores, O7: the record is compared with the flag's call in between only through the log, and the ride's final store is compared as state).
- `is_dragon_kazooie` / `set_dragon_kazooie`: the stubs `func_800DA298` (random 0/1) and `func_800DA3B8` (0x3EC, the raw value).
- `level_entered`: no stub, no input; the record must stay as it is.

## Deviations from the plan

- **F5 `level_entered(world)`** (fixed): kept with its world argument, which the empty function does not use (`level_entered<W>(_world: &mut W)`, no bound). The plan's signature is kept for `gc/level`'s call; no deviation.
- **F7 `set_dragon_kazooie(world, on)`**: the plan names the argument `on`; the port takes the raw `i32` (`value`) and hands it to `store_progress_flag` unchanged, as the original does (`value | 0`; the progress world's raw store takes the word, O1). A `bool` would narrow the domain: callers (`ch/humba`) are not read here. Not a change of the item; named here so a reviewer sees it.
- **A declaration the plan did not name:** the trait `HandoverWorld` (`func_800C6E60`, `func_800D3B60`), see below.
- The plan's §3 note "`D_80127050`, `D_80127060` (the return points): `world::transit`'s" is respected: the record has no field for them.
- Nothing else differs from the plan.

## C lookups

| Function | Kind | What the C showed that the plan did not say |
|---|---|---|
| `func_8009E8D4` | plan unclear | The plan says "the stores in the original's order"; the C gives it: `func_800C6E60`, then `func_800D3B60` into the transformation byte, then the three times, then the backpack word (`D_80127080`, as `D_80127068 + 0x18`), arrival, mark, shoes' mode, Mumbo's flag, the egg kind 1, then statue, clockwork and torpedo floats, then `func_800DA524(0x3EC)` and `func_8009EAE8(0)`. The egg kind is **1**, not 0 (the only field a new game does not zero). |
| `func_8009E880` | plan unclear | The order of the six stores (arrival, mark, transformation, then the three times); the arrival is 1 and the transformation 1. |
| `func_800D3B60` | plan unclear | Returns the byte `D_8012B3F3` of `core2/1EAD060.c` (the session's); nothing on main carries it. |
| the setters of `func_8009E9FC` to `func_8009EB00` | plan unclear | Which of `9EA14`/`9EA7C` is which float: `9EA14`/`9EA94` is `D_8012706C` (clockwork), `9EA7C`/`9EB00` is `D_80127068` (statue); `func_8009EAA0` takes an `int`, `func_8009EAF4` an `unsigned int` (the Rust signatures take `i32` and `u32`). |

## Glitch candidates and narrowed domains

None. No panic, no narrowed domain: every parameter and every state word is drawn over its whole type.

## Declarations added or missing

- **Added: trait `HandoverWorld`** (`actors/player/lifecycle/handover.rs`), a narrow trait with two required methods, as D-4b-5 and K1a: `grant_starting_abilities` (`func_800C6E60`, 4b-4's `Progress::grant_starting_abilities`, which no world trait carried) and `session_start_transformation` (`func_800D3B60`, `core2/1EAD060.c`, session state not on main). It is implemented by the oracle adapter's world; the concrete world forwards to the owners when they exist. No test world of the crate reaches it (the resets are called by `gc/game` and `gc/level`, not yet ported), so no `test_stubs.rs` entry is needed.
- A private constant `DRAGON_KAZOOIE` = `GameFlag(0x3EC)`; the progress module has no name for the flag.
- Nothing missing: `Players::handover`, `ProgressWorld::{progress_flag, clear_progress_flag, store_progress_flag, abilities_hook}` exist.
- The trait methods `LifecycleWorld::{is_dragon_kazooie, reset_handover_for_game, reset_handover_for_session, clear_shoe_times}` stay as K0-d declared them: the concrete world forwards each to the free function or method of this module. The test worlds that stub them are untouched.

## Equivalence decisions (module docs, `lifecycle/handover.rs`)

See the module doc: the byte setters truncate (`as u8`, `as i16`), the typed ids' domain is the byte's, `func_8009EADC` and `func_8009EAAC` return nothing (category D), the resets reach other subsystems through the world, `func_8009E9A0` is kept (an empty function, `jr ra`, not a jump stub), the padding bytes have no field.

## Deferred entries closed

None: the plan names no entry of `mapping/deferred.toml` for these functions, and none waits for them.

## Fragments

`integration/mapping.toml` (the TU's `rust_notes`); `integration/lib_rs.txt` is empty (the adapter's `pub mod` line is on main). No `types.toml` (no struct or union added: the record is K0-a's), no `deferred.toml`, no deviations or decomp notes (no G or D finding for the rest beyond the category-D returns the plan names).

## Helpers

None: no new `port_tests/src` module.

## Mutation check

76 mutants over the 14 functions in one job (`scripts/mutants.toml`): wrong fields, truncations, dropped and doubled stores and calls, wrong constants (the flag id, egg kind 1, arrival, transformation), and the order of calls in `reset_for_game` (the flag's call against the ride's setter and the stores, the abilities against the transformation call). The ticket, the count per verdict, each survivor and the line "source hash of the result = source hash of the final tree" are in the final answer to the coordinator and in the ticket's `result.md`.

## Gate and oracle runs

- Port repo: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` (1393 crate unit tests, 7 of them in `lifecycle::handover`), `check_mapping.py tree` and `coverage` (0 problems), `lint_port.py` (0 findings), `spec_skeleton.py --check` (0 markers), `cargo doc --no-deps -p bt_game_core` with warnings as errors: all pass.
- Runner: `cargo fmt`, `cargo clippy --release --all-targets -- -D warnings` (two borrow lints in my adapter fixed at the first run), `cargo test --release -p port_tests --test actors_player_handover -- --nocapture`: 35 of 35 entries, 0 mismatches. Oracle runs: 3 (green at the first; the others after the lint fix).
- The whole suite: `gate_full.sh 5 --no-stamp` once, at the end.
