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

## Wave 4c rest

Plan `g5/model_draw` (C6 to C10) and `g5/backpack` (C6, F8): 15 functions, ported in `appearance/model_draw.rs` (14) and `appearance/backpack.rs` (`draw_backpack`, `babackpack_entrypoint_3`); the backpack's deferred entry is closed.

### Functions: cases, traps, mismatches

| Original | Rust item | Cases | Traps | Undefined | Mismatches |
|---|---|---|---|---|---|
| `func_800920F0` | `Player::update_drawn_yaw` | 500 | 0 | 0 | 0 |
| `func_8009216C` | `Player::model_placement` | 564 | 0 | 0 | 0 |
| `func_80093ECC` | `Player::model_draw_frame` | 1012 | 0 | 0 | 0 |
| `func_80092224` | `mark_drawn` | 500 | 0 | 0 | 0 |
| `func_80092234` | `mark_drawn_with_points` | 500 | 0 | 0 | 0 |
| `func_80092258` | `model_alpha` | 500 | 0 | 0 | 0 |
| `func_800942D0` | `detail_fits` | 502 | 0 | 0 | 0 |
| `func_80094070` | `update_detail_model` | 507 | 0 | 0 | 0 |
| `func_80094070` | `update_detail_model` (distance fixed at 0) | 501 | 0 | 0 | 0 |
| `func_800923A8` | `set_draw_colour` | 402 | 0 | 0 | 0 |
| `func_8009375C` | `pose_slot` | 402 | 0 | 0 | 0 |
| `func_80093864` | `draw_slot` | 402 | 0 | 0 | 0 |
| `func_80093AB8` | `draw_split` | 400 | 0 | 0 | 0 |
| `func_80093E18` | `draw_first_person_arms` | 400 | 0 | 0 | 0 |
| `func_80092444` | `draw_model` | 400 | 0 | 0 | 0 |
| `babackpack_entrypoint_3` | `draw_backpack` | 604 | 0 | 0 | 0 |

Specifications: `model_draw_rest.toml` (six small functions), `model_draw_update.toml` (the detail pair), `model_draw_draw.toml` (the draw functions), `backpack_draw.toml` (the backpack's draw, overlay `babackpack` with `bainvisible` beside it). In the draw specs the animation's functions, the controllers of `core2/anctrl.c`, the vertex block and the asset of the backpack run for real; the stubs are the services of `ModelDrawServices`. The vectors of the backpack's draw are objects (`PositionBlock*`), not array inputs: the original passes the pointers on, and an array input lies at a raw address in the arena that no port can reproduce.

### Deviations from the plan

- `ModelDrawServices` has two methods more than the plan names: `bone_matrices_handle` (`func_800AE080`) and `set_bone_matrices_handle` (`func_800DF72C`). The original looks the second model's handle up before it tests the asset, and the call sequence is compared, so `ModelRenderWorld::set_bone_matrices` (both in one) cannot be used.
- `draw_backpack` takes the pivot as `Option<&Vec3>` and calls `draw_model_with_pivot`; the plan had `draw_model`.
- `set_draw_colour`, `pose_slot`, `draw_slot` and `draw_split` are `pub` (the plan had them private) because the oracle compares them one by one.

### C lookups

`~/decomp_Tooie/banjo-tooie/asm/nonmatchings/core2/1E6B900/<function>.s` for the 14 functions of the TU (argument registers of the draw calls, the order of `func_800AE080` and the asset test in `func_80093864`, the pane `-1` of `func_80093E18`). The overlay `babackpack` has no asm in the decomp: its draw was read from the C and checked by the oracle.

### Glitch candidates and narrowed domains

Panics where the original reads garbage or NULL (each has a row in `DEVIATIONS` §1 and, for `pane_draw` and `model_alpha`, a unit test): `pane_draw` with a draw mode or view mode outside the handled ones (local unset); `update_detail_model` with a row of -1 or a distance below the first row; `draw_first_person_arms` without a pane drawn (pane -1); `draw_model` and `draw_backpack` without a vertex instance; `pose_slot` and `draw_slot` for a model without bone matrices, not in the cache or without a skeleton; the secondary controller NULL; `draw_backpack` in state 7 without its controller. `model_alpha` stops (`truncate_to_u32`) for a scaled alpha of 2^31 or more (unit test `an_alpha_of_two_to_the_31_stops`); not reachable in the game (the invisibility's alpha is kept in 0 to 1). The oracle domains leave these out (instance at least 1, controllers present, frame delta 0 to 0.05, draw mode 1 to 3 for the split). `draw_backpack`'s panics have no unit test: its world needs about 500 lines of unreachable trait stubs (`ModelRenderWorld`, `ModelWorld`, `EngineWorld`); they are `expect` calls with the message of the deviation row.

### Declarations added or missing

- New trait `ModelDrawServices` (`model_draw.rs`): 17 methods, one per original callee (`current_pane`, `bind_view`, `prepare_player_light`, `sphere_visible`, `set_draw_distance_scale`, `set_extra_rotation`, `set_lod_level`, `draw_model_with_pivot`, `step_stream`, `cancel_stream`, `largest_free_block`, `bone_matrices_handle`, `set_bone_matrices_handle`, `set_shadow_scale`, `set_shadow_enabled`, `first_person_pose`, `first_person_arms`); also `DrawBounds` (the bounds of the unit) and the private `ModelPlacement`, `PaneDraw`, `ModelSlot`.
- Findings: (1) `ModelRenderWorld::draw_model` has an `offset` of two floats where the original's `func_800DE448` takes a pivot of three; the port uses `draw_model_with_pivot` instead. (2) `GfxWorld::bind_pane_view` gives the old view up, the original's `func_800A88C4` gives it back: `bind_view` returns it. (3) The bone matrices' handle must be looked up before the asset test (see above). (4) `pub` visibility of `set_draw_colour`, `pose_slot`, `draw_slot`, `draw_split` for the oracle.
- Mapping: `core2/1E6B900.c` stays `in_progress` (other functions of the TU are not on main yet); `overlays/ba/ckpack.c` has one sentence more in `rust_notes`. `deferred.toml` drops the entry of `babackpack_entrypoint_3`.

### Helpers

- `actors_player_model_draw_rest` (`port_tests/src/`): the worlds of the oracle (`MdWorld`), `run_simple` for the six small functions, `run_detail` for the pair of the detail model, `run_draw` for the draw functions and the backpack (player, pool, controllers and views are read from the case's objects and stored back).
- `actors_player_model_draw_impls` (`port_tests/src/`): the trait impls of `MdWorld` that turn every service into a stub call (`PlayersState`, `PoseBuffers`, `AnimationEvaluator`, `PosedModelDrawing`, `ControllerTiming`, `EngineWorld`, `CameraState`, `ModelWorld`, `ModelRenderWorld`, `GfxWorld`, `ViewWorld`, `MapZoneWorld`, `LifecycleWorld`, `ModelDrawServices`); generated by `scripts/gen/mkworld.py` from `overrides.py`.

### Gate and oracle runs

- About 35 filtered oracle runs while the specifications and the adapter grew, and two runs of every entry of the adapter together (all rows above, 0 mismatches, 0 traps). Unit tests in `model_draw.rs`: 9 tests (`pane_number`, `model_alpha` with and without tint and invisibility, the alpha stop, `pane_draw` for each mode and both glitch panics, the two pre-draw hooks).
- `cargo fmt --check`, `cargo clippy --all-targets` and `cargo doc --no-deps -p bt_game_core` on the crate: clean. `python3 -B tools/spec_skeleton.py --check` on the four specifications: 0 TODO markers.
- The whole suite (`gate_full.sh 3 --no-stamp`, once, after the last edit) and the mutation job (188 mutants of the 15 functions, `scripts/gen_mutants.py`) are in the answer to the coordinator.
