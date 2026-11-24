# Port report: `actors::player` — plan `g5/backpack` (wave 4c step K0-c)

Worker w2. Status: **deferred (0 of 4)**. Functions of this step: 4.

## Functions: cases, traps, mismatches, fix

No function of this plan is ported in this step.

### Deferred

| Original | Planned Rust item | Waits for |
|---|---|---|
| `__babackpack_free` | `free_controller` | a whole `Player<W>` (K0-E) |
| `babackpack_entrypoint_1` | `create_controller` | a whole `Player<W>` (K0-E) |
| `func_8080003C_babackpack` | `backpack_asset` | a whole `Player<W>` (K0-E) |
| `func_8080021C_babackpack` | `vertex_block` | a whole `Player<W>` (K0-E) |

Each row has an entry in `integration/deferred.toml` (`waits_for_step`).

## Deviations from the plan

None: nothing is ported. The four functions take the world and the player and work on the player's backpack block (the controller and the asset and vertex handles); the block is only reachable through a whole `Player<W>`, which no test or adapter can build yet.

## C lookups

None needed: the plan's rows are enough to classify (each takes `(world, player)`).

## Glitch candidates and narrowed domains

None.

## Declarations added or missing

None missing for what the plan asks; the whole-player step (K0-E) is the open point.

## Deferred entries closed

None: the plan names no entry of `mapping/deferred.toml` for these functions.

## Gate and oracle runs

- `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` (unit tests of the touched modules green), `python3 -B tools/lint_port.py` (0 findings), `python3 -B tools/check_mapping.py tree` and `coverage` (0 problems), `python3 -B tools/spec_skeleton.py --check` on every specification of this step (0 TODO markers), `cargo doc --no-deps -p bt_game_core` with `RUSTDOCFLAGS=-D warnings` (clean).
- Runner: `cargo fmt`, `cargo clippy --release --all-targets -- -D warnings` (one lint, `unnecessary_lazy_evaluations` in the shoes adapter, fixed), `cargo test --release -p port_tests --test <adapter> -- --nocapture`: pass, 0 mismatches in every row above.
- The whole suite (`gate_full.sh 2 --no-stamp`) and the mutation job run once for all 12 plans of this step (K0-c); their results are in the final answer to the coordinator (mutation round 1: ticket w2-0001, 90 mutants, 90 caught by the oracle, `mut/w2-0001/result.md`).
- No rustc ICE occurred.

## Wave 4c step K0-G

The four deferred functions are ported in `appearance/backpack.rs`: `free_controller` (`__babackpack_free`), `create_controller` (`func_8080003C_babackpack`), `backpack_asset` (`babackpack_entrypoint_1`) and `vertex_block` (`func_8080021C_babackpack`), each 400 cases, 0 traps, 0 mismatches (`backpack.toml`, `backpack_create.toml` with a pool of at least 3 free entries: a grown pool's old block keeps the entries of the moment of growth). They are `pub` (no callers yet; a deviation from the plan's private). Glitch candidates: a backpack without a controller, a player without an animation controller (the port panics). Asset ids narrowed to 0 to 3 (I18). Details: `actors_player_k0g_4c.md`.
