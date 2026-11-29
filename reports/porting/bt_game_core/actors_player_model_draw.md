# Port report: `actors::player` — plan `g5/model_draw` (wave 4c step K0-c)

Worker w2. Status: **ported (1 of 3)**. Functions of this step: 3.

## Functions: cases, traps, mismatches, fix

| Original | Rust item | Cases | Traps (expected panics) | Mismatches | Fix |
|---|---|---|---|---|---|
| `func_80093F30` | `detail_model_of` | 302 | – | 0 | – |

Traps are the stop points of the plan (panics of the port where the original reads beside a block); every trap case is compared with the original's outcome. Undefined results: none.

### Deferred

| Original | Planned Rust item | Waits for |
|---|---|---|
| `func_80092018` | `update_model_transform` | a whole `Player<W>` (K0-E) |
| `func_80093F7C` | `detail_model_asset` | a whole `Player<W>` (K0-E) |

Each row has an entry in `integration/deferred.toml` (`waits_for_step`).

## Deviations from the plan

- `detail_model_of<W: LifecycleWorld>(world, row: &DetailModelRow) -> i32` takes the row; the group crate's earlier declaration took the row as an `i32` index and the plan is silent on the type. The bound is `LifecycleWorld` (it holds `is_dragon_kazooie`).
- The ROM rows (`D_80117DD0`, two rows) are a state block of the specification.
- The runner has the helper module `actors_player_k0c_support` (the world with the dragon answer; not an adapter, no fuzz-registry entry).

## C lookups

None needed.

## Glitch candidates and narrowed domains

None found.

## Declarations added or missing

None missing. The runner's `framework_stubs.rs` gained the macro `k0d_lifecycle_world_stubs_but_is_dragon_kazooie`; the old `k0d_lifecycle_world_stubs` calls it and adds the dragon method as before (same behaviour for existing users).

## Deferred entries closed

None: the plan names no entry of `mapping/deferred.toml` for these functions.

## Gate and oracle runs

- `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` (unit tests of the touched modules green), `python3 -B tools/lint_port.py` (0 findings), `python3 -B tools/check_mapping.py tree` and `coverage` (0 problems), `python3 -B tools/spec_skeleton.py --check` on every specification of this step (0 TODO markers), `cargo doc --no-deps -p bt_game_core` with `RUSTDOCFLAGS=-D warnings` (clean).
- Runner: `cargo fmt`, `cargo clippy --release --all-targets -- -D warnings` (one lint, `unnecessary_lazy_evaluations` in the shoes adapter, fixed), `cargo test --release -p port_tests --test <adapter> -- --nocapture`: pass, 0 mismatches in every row above.
- The whole suite (`gate_full.sh 2 --no-stamp`) and the mutation job run once for all 12 plans of this step (K0-c); their results are in the final answer to the coordinator (mutation round 1: ticket w2-0001, 90 mutants, 90 caught by the oracle, `mut/w2-0001/result.md`).
- No rustc ICE occurred.

## Wave 4c step K0-G

Ported: `update_model_transform` (`func_80092018`, 400 cases, B-10 and `float_to_int` traps declared in `model_draw_world.toml`) and `detail_model_asset` (`func_80093F7C`, 402 cases), 0 mismatches. The transform runs on the matrix stack with core1's helpers for real (`install_tables`). Asset ids 0 to 3 (I18); `keep_in_use` 0 or 1. Details: `actors_player_k0g_4c.md`.

## Wave 4c step K1a

One function: `set_detail_model` (`func_800941C8`, `appearance/model_draw.rs`). Specification (new): `model_draw_detail.toml`; adapter `actors_player_model_draw.rs` extended (`detail_set`). The shared K0-G world (`actors_player_k0g_world.rs`) now answers `add_model_points`, `free_asset`, `hold_asset`, `model_section` (the section at +0x28 only), `create_vertex_instance` and `release_vertex_instance` with stub calls (the attachment of the backpack uses them as well).

| Original | Rust item | Cases | Traps | Mismatches |
|---|---|---|---|---|
| `func_800941C8` | `set_detail_model` | 504 | 0 | 0 |

### Deviations from the plan

None. The original's light-query flag (`func_800A25D0`, a byte) goes to the instance call as it is; the port passes `bool`; the specification draws the flag 0 and 1.

### C lookups

The body.

### Glitch candidates and narrowed domains

An asset the cache does not give (the original passes NULL to the section test): the port panics ("set_detail_model: the detail model is not in the cache"); the specification's cache stub always gives one (ids 0 to 3: I18). The light flag is narrowed to 0 and 1.

### Declarations added or missing

None.

## Wave 4c step K1b

Plan `g5/model_draw`: 1 function (`choose_detail_model`).

### Functions: cases, traps, mismatches

| Original | Rust item | Cases | Traps | Undefined | Mismatches |
|---|---|---|---|---|---|
| `func_80093FD4` | `choose_detail_model` | 506 | 0 | 0 | 0 |
| `func_80093FD4` | `choose_detail_model` | 506 | 0 | 0 | 0 |
| `func_80093FD4` | `choose_detail_model` | 506 | 0 | 0 | 0 |
| `func_80093FD4` | `choose_detail_model` | 506 | 0 | 0 | 0 |
| `func_80093FD4` | `choose_detail_model` | 506 | 0 | 0 | 0 |

### Deviations from the plan

None.

### C lookups

None.

### Glitch candidates and narrowed domains

`choose_detail_model` panics where the original reads a missing model.

### Declarations added or missing

None.

### After the review (coordinator's addendum)

`model_draw_detail.toml` draws the map field with the special -1, so a -1 row can sit in the middle of the table; this catches the mutant of the table's sentinel (func_80093FD4-1, 2 mismatches under it).
