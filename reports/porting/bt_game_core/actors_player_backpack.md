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

## Wave 4c step K1a

Three of the four functions are ported: `Players::pack_passenger` (`bapackctrl_entrypoint_1`), `Player::set_backpack_pose` (`bapackctrl_entrypoint_5`) and `attach_model` (`func_8080011C_babackpack`), all in `appearance/backpack.rs`. Specifications (new): `backpack_pose.toml`, `backpack_attach.toml`; adapter `actors_player_backpack.rs` extended (`SPEC_POSE`, `pose_call`, `SPEC_ATTACH`, `attach`). `babackpack_entrypoint_3` (`draw_backpack`) is NOT ported (see below).

| Original | Rust item | Cases | Traps | Mismatches |
|---|---|---|---|---|
| `bapackctrl_entrypoint_1` | `Players::pack_passenger` | 400 | 0 | 0 |
| `bapackctrl_entrypoint_5` | `Player::set_backpack_pose` | 410 | 0 | 0 |
| `func_8080011C_babackpack` | `attach_model` | 530 | 0 | 0 |
| `babackpack_entrypoint_3` | (left: `draw_backpack`) | - | - | - |

### Deviations from the plan

- `babackpack_entrypoint_3` (`draw_backpack`) is left for a follow-up porter: it needs an oracle world with the render pipeline (point buffer, vertex block, packed vertices, the controller's evaluation, the part selectors, `draw_model`) as stubs.
- `attach_model` is `pub` (the plan keeps it private) so that the oracle can call it; the original is called from `babackpack_entrypoint_5`'s sibling (the switch on the pack mode) in K1b.
- `set_backpack_pose` takes the original's whole word: the switch uses the word, the stored mode is its low byte.

### C lookups

The bodies of the three ported functions; `babackpack_entrypoint_3` read for planning only.

### Glitch candidates and narrowed domains

- `attach_model` panics ("attach_model: the backpack's model is not in the cache") for a model id of 0 or an asset the cache does not give (the original reads the section of a NULL asset); the specification draws the argument 1 to 3 (the cache stub's ids, I18).
- The light query's flag is narrowed to 0 and 1 (the original hands the byte to the instance call, the port a bool), the has-variant byte too.

### Declarations added or missing

None.

## Wave 4c step K1b

Plan `g5/backpack`: 3 functions (`set_backpack_state`, `free_backpack`, `init_backpack`).

### Functions: cases, traps, mismatches

| Original | Rust item | Cases | Traps | Undefined | Mismatches |
|---|---|---|---|---|---|
| `babackpack_set_state` | `set_backpack_state` | 1210 | 0 | 0 | 0 |
| `babackpack_entrypoint_8` | `free_backpack` | 1200 | 0 | 0 | 0 |
| `babackpack_entrypoint_9` | `init_backpack` | 1200 | 0 | 0 | 0 |

### Deviations from the plan

None.

### C lookups

None.

### Glitch candidates and narrowed domains

A NULL backpack controller is a glitch candidate (the original reads through it).

### Declarations added or missing

None.
