# Port report: `actors::player` — plan `g5/sounds` (wave 4c step K0-c)

Worker w2. Status: **ported (3 of 3)**. Functions of this step: 3.

## Functions: cases, traps, mismatches, fix

| Original | Rust item | Cases | Traps (expected panics) | Mismatches | Fix |
|---|---|---|---|---|---|
| `func_8009DAAC` | `split_sound_flags` | 680 | – | 0 | – |
| `func_8009E0AC` | `PlayerSounds::set_positional` | 508 | – | 0 | – |
| `bacough_entrypoint_1` | `Cough::state` | 100 | – | 0 | – |

Traps are the stop points of the plan (panics of the port where the original reads beside a block); every trap case is compared with the original's outcome. Undefined results: none.

## Deviations from the plan

- `split_sound_flags` is bound by `W: LifecycleWorld` (the method `is_dragon_kazooie`); the plan names `SoundsBounds`, which no declaration provides. Returns `(id, pitch)`.
- The flag test is `flags == 0x4000` on the whole flag part (not a bit test), as the original compares.
- `Cough` is a separate specification (`sounds_cough.toml`, overlay `bacough`): one `tu` per specification.
- The oracle's test world gets the dragon answer from the stub (`random_bool`).

## C lookups

None needed.

## Glitch candidates and narrowed domains

None found.

## Declarations added or missing

None missing. Runner: macro `k0d_lifecycle_world_stubs_but_is_dragon_kazooie` added to `framework_stubs.rs` (see model_draw).

## Deferred entries closed

None: the plan names no entry of `mapping/deferred.toml` for these functions.

## Gate and oracle runs

- `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` (unit tests of the touched modules green), `python3 -B tools/lint_port.py` (0 findings), `python3 -B tools/check_mapping.py tree` and `coverage` (0 problems), `python3 -B tools/spec_skeleton.py --check` on every specification of this step (0 TODO markers), `cargo doc --no-deps -p bt_game_core` with `RUSTDOCFLAGS=-D warnings` (clean).
- Runner: `cargo fmt`, `cargo clippy --release --all-targets -- -D warnings` (one lint, `unnecessary_lazy_evaluations` in the shoes adapter, fixed), `cargo test --release -p port_tests --test <adapter> -- --nocapture`: pass, 0 mismatches in every row above.
- The whole suite (`gate_full.sh 2 --no-stamp`) and the mutation job run once for all 12 plans of this step (K0-c); their results are in the final answer to the coordinator (mutation round 1: ticket w2-0001, 90 mutants, 90 caught by the oracle, `mut/w2-0001/result.md`).
- No rustc ICE occurred.
