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

## Wave 4c rest

Plan `g5/backpack`, rest of `overlays/ba/ckpack.c` and `overlays/ba/packctrl.c` (worker w3): 9 functions (22 originals in the plan: 20 ported, 2 dropped, F21: `babackpack_get_size` and `bapackctrl_entrypoint_0`, sizes, D-20). With these, every function of both TUs is on main or dropped, so both are `ported`. The main-side `_babackpack_*` and `_bapackctrl_*` symbols are 8-byte jump stubs; the functions are the overlay symbols (the aliases carry both forms).

### Functions: cases, traps, mismatches

Generic test `actors_player_backpack_rest` (specs `backpack_rest_points.toml`, `backpack_rest_ctrl.toml`, `backpack_rest_prepare.toml`), 0 traps, 0 undefined in every entry.

| Original | Rust item | Cases | Traps | Undefined | Mismatches |
|---|---|---|---|---|---|
| `babackpack_entrypoint_2` | `prepare_backpack_pose` (C5) | 600 | 0 | 0 | 0 |
| `babackpack_entrypoint_5` | `backpack_point` (C7) | 442 | 0 | 0 | 0 |
| `babackpack_entrypoint_6` | `backpack_anchor` (C7) | 421 | 0 | 0 | 0 |
| `babackpack_get_state` | `Backpack::state` (C8) | 400 | 0 | 0 | 0 |
| `babackpack_get_scale` | `Backpack::scale` (C8) | 400 | 0 | 0 | 0 |
| `bapackctrl_entrypoint_2` | `Player::free_backpack_pose` (C11) | 400 | 0 | 0 | 0 |
| `bapackctrl_entrypoint_3` | `BackpackPose::reset` and `init_backpack_pose` (C11) | 400 | 0 | 0 | 0 |
| `bapackctrl_entrypoint_4` | `set_pack_passenger` (C13) | 406 | 0 | 0 | 0 |
| `func_80800008_bapackctrl` | `Player::refresh_pack_scale` (C12) | 400 | 0 | 0 | 0 |

### Deviations from the plan

- `Player::refresh_pack_scale` is `pub` (the plan says private): the oracle adapter calls it. It takes the passenger word as the argument, since the word is the roster's (`Players::handover`), not the player's; the callers (`init_backpack_pose`, `set_pack_passenger`) hold it.
- `bapackctrl_entrypoint_3` stores the mode 0 and then calls the pose with the mode 1, which stores the mode 1: the port stores the final mode once (`BackpackPose::reset` sets the angles' head and clears the offset; `set_backpack_pose(1)` stores the mode).
- `BackpackPose::reset` copies the fourth angle to the first three, as the original does (+0x0C to +0x00, +0x04, +0x08); it does not zero them.
- The pose of state 7 (the controller follows the player's timer, is evaluated, gives the pose, then the part selectors) is shared between `prepare_backpack_pose` and `draw_backpack` as the private `follow_controller`; the panic message keeps the caller's name (`draw_backpack: ...` unchanged).
- `backpack_point` takes the point number as `i16`, as the plan has it (the original's cast to 16 bits is the caller's `as i16`); the oracle covers the words `0x10000 + k`.

### C lookups

`ckpack.c`: `babackpack_entrypoint_2`, `_5`, `_6`, `babackpack_get_state`, `babackpack_get_scale`. `packctrl.c`: `bapackctrl_entrypoint_2`, `_3`, `_4`, `func_80800008_bapackctrl` (the `_3` copy `+0x0C` to `+0x08`, `+0x04`, `+0x00`; the `_4` call order: the setter, then the scale).

### Glitch candidates and narrowed domains

Unique panics: `prepare_backpack_pose: the backpack has no controller in state 7`, `backpack_point: the backpack has no point buffer` (also `backpack_anchor`), and `ModelPoints::get` for a number beside the buffer. DEVIATIONS rows are in the fragment. Narrowed domains: the point numbers are 0 to 22 (and the 16-bit wraps), the prepare spec has the controllers (as `backpack_draw.toml`).

### Declarations added or missing

None added, none missing; no deferred entries. The oracle's world for the pose is the draw adapter's (`MdWorld`), extended by the entry `babackpack_entrypoint_2`.

### Helpers

None: the new port_tests module `actors_player_backpack_rest` exposes `SPEC`, `SPECS` and `candidate`; `tests/actors_player_backpack_rest.rs` is the generic test. `actors_player_model_draw` and `actors_player_model_draw_rest` have one more entry name each.

### Gate and oracle runs

Oracle jobs: 4 (`w3-o0001` the first run: points entries needed `func_800EE7F8` in their allow lists; `w3-o0002` full, 0 mismatches; `w3-o0003` `actors_player_model_draw` after the shared pose function and the adapter edits: 0 mismatches; `w3-o0004` full again after `BackpackPose::reset` stopped storing the mode, 0 mismatches). Mutation check: 19 mutants (`scripts/mutants.toml`); gate counts and mutation results are in the final report to the coordinator.

### Stub wiring

`prepare_backpack_pose`: the stubs of `backpack_draw.toml` (`func_800DF41C`, `func_800DF818`, `func_800A2540`, ...); the points: `func_800DBEFC` and `func_800EE7F8` run for real; the control: `func_8009EA58`, `func_8009EADC` and the bone overrides' setters run for real.
