# Port report: `actors::player` — plan `g6/first_person` (wave 4c step K0-c)

Worker w2. Status: **ported (6 of 6)**. Functions of this step: 6.

## Functions: cases, traps, mismatches, fix

| Original | Rust item | Cases | Traps (expected panics) | Mismatches | Fix |
|---|---|---|---|---|---|
| `bafpctrl_entrypoint_3` | `FirstPerson::look_scale` | 400 | – | 0 | – |
| `bafpctrl_entrypoint_4` | `FirstPerson::mode` | 400 | – | 0 | – |
| `bafpctrl_entrypoint_5` | `FirstPerson::is_aiming_eggs` | 400 | – | 0 | – |
| `bafpctrl_entrypoint_9` | `FirstPerson::set_follows_body` | 404 | – | 0 | – |
| `bafpctrl_entrypoint_11` | `FirstPerson::set_options` | 428 | – | 0 | – |
| `baeggfire_entrypoint_8` | `EggFire::shot_pending` | 200 | – | 0 | – |

Traps are the stop points of the plan (panics of the port where the original reads beside a block); every trap case is compared with the original's outcome. Undefined results: none.

## Deviations from the plan

- `bafpctrl_entrypoint_3` is K&R without `return`: the value stays in the float result register and the callers use it; the port returns it (`remap_clamped(fov, 10, 40, 0.2, 1)`), the specification reads `$f0`.
- The view byte is the port's `FirstPersonView` (three values): the oracle draws 0 to 2 (narrowed typed domain: the type's whole domain).
- The specification of `baeggfire_entrypoint_8` is separate (`first_person_fire.toml`, `overlays/ba/egg/fire.c`).

## C lookups

`overlays/ba/fpctrl.c`, `overlays/ba/egg/fire.c` (the six functions, to read the block offsets).

## Glitch candidates and narrowed domains

None found.

## Declarations added or missing

None missing.

## Deferred entries closed

None: the plan names no entry of `mapping/deferred.toml` for these functions.

## Gate and oracle runs

- `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` (unit tests of the touched modules green), `python3 -B tools/lint_port.py` (0 findings), `python3 -B tools/check_mapping.py tree` and `coverage` (0 problems), `python3 -B tools/spec_skeleton.py --check` on every specification of this step (0 TODO markers), `cargo doc --no-deps -p bt_game_core` with `RUSTDOCFLAGS=-D warnings` (clean).
- Runner: `cargo fmt`, `cargo clippy --release --all-targets -- -D warnings` (one lint, `unnecessary_lazy_evaluations` in the shoes adapter, fixed), `cargo test --release -p port_tests --test <adapter> -- --nocapture`: pass, 0 mismatches in every row above.
- The whole suite (`gate_full.sh 2 --no-stamp`) and the mutation job run once for all 12 plans of this step (K0-c); their results are in the final answer to the coordinator (mutation round 1: ticket w2-0001, 90 mutants, 90 caught by the oracle, `mut/w2-0001/result.md`).
- No rustc ICE occurred.
