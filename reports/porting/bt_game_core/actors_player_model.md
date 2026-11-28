# Port report: `actors::player` — plan `g5/model` (wave 4c step K0-c)

Worker w2. Status: **ported (15 of 19)**. Functions of this step: 19.

## Functions: cases, traps, mismatches, fix

| Original | Rust item | Cases | Traps (expected panics) | Mismatches | Fix |
|---|---|---|---|---|---|
| `func_8009224C` | `PlayerModel::drawn` | 500 | – | 0 | – |
| `func_8009272C` | `PlayerModel::set_draws_backpack` | 508 | – | 0 | – |
| `func_80092AA4` | `PlayerModel::forget_shadow` | 500 | – | 0 | – |
| `func_80092B80` | `PlayerModel::model_id` | 500 | – | 0 | – |
| `func_80092B8C` | `PlayerModel::aim_offset` | 500 | – | 0 | – |
| `func_80092BC4` | `PlayerModel::yaw_override_on` | 500 | – | 0 | – |
| `func_80092BE8` | `PlayerModel::drawn_yaw` | 500 | – | 0 | – |
| `func_80092D18` | `PlayerModel::offset` | 500 | – | 0 | – |
| `func_80092EA4` | `PlayerModel::shown` | 500 | – | 0 | – |
| `func_8009328C` | `PlayerModel::set_drawn_yaw` | 506 | – | 0 | – |
| `func_800932BC` | `PlayerModel::set_yaw_override` | 509 | – | 0 | – |
| `func_800932CC` | `PlayerModel::set_yaw_override_on` | 509 | – | 0 | – |
| `func_8009337C` | `PlayerModel::set_shown_in_own_view` | 508 | – | 0 | – |
| `func_80093584` | `PlayerModel::clear_skin_matrices` | 500 | – | 0 | – |
| `func_80093DF4` | `PlayerModel::draw_mode_is` | 505 | – | 0 | – |

Traps are the stop points of the plan (panics of the port where the original reads beside a block); every trap case is compared with the original's outcome. Undefined results: none.

### Deferred

| Original | Planned Rust item | Waits for |
|---|---|---|
| `func_80092AD8` | `model_bone_overrides` | a whole `Player<W>` (K0-E) |
| `func_80093738` | `secondary_bone_overrides` | a whole `Player<W>` (K0-E) |
| `func_80093528` | `reset_model_marks` (calls the model points' clear through the handle) | a whole `Player<W>` (K0-E) |
| `func_80800000_bapreload` | `multiplayer_form_model` (ROM tables and the player's slot) | a whole `Player<W>` (K0-E) |

Each row has an entry in `integration/deferred.toml` (`waits_for_step`).

## Deviations from the plan

- `PlayerModel::aim_offset` returns the centre and the radius together as `(Vec3, f32)`; the adapter writes both out.
- `set_yaw_override_on` compares the whole `int` argument with the stored byte first (as the original), then stores the low byte.
- `set_drawn_yaw` normalises through `normalize_degrees`; the subnormal note (B-10) is in the specification's `b10` field.

## C lookups

None needed.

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

## Wave 4c step K0-G

Ported: `model_bone_overrides` (`func_80092AD8`), `secondary_model_asset` (`func_80093738`: the second model's ASSET, not the overrides as plan F9 says), `reset_model_marks` (`func_80093528`; new trait `ModelPointsWorld::clear_model_points`, D-4b-5) and `multiplayer_form_model` (`func_80800000_bapreload`; tables Banjo-Kazooie, Kazooie, Bee, Submarine = forms 1, 11, 6, 12). 400, 400, 400 and 600 cases, 0 traps, 0 mismatches (`model_world.toml`, `model_preload.toml`). Glitch candidates: a model without a point buffer, a pane beside the four rows. Finding: `BoneMatricesId` is declared twice (`model` and `framework::components`). Details: `actors_player_k0g_4c.md`.

## Wave 4c step K1a

Three functions of `appearance/model.rs`: `model_asset` (`func_80092B04`), `Player::set_model_facing` (`func_800931AC`) and `form_model` (`bapreload_entrypoint_0`). Specifications: entries added to `model_world.toml` (its `ModelBlock` gained `model_id` +0x0C and `detail_model` +0x10C), `model.toml` (`PlayerState` gained the yaw block word +0xF8 and a `YawBlock`, the facing byte +0x15) and `model_preload.toml` (two new state words at the end: the level `D_8012762C`, the form table `D_808002A0_bapreload`); adapter `actors_player_model.rs` extended (`facing`, `FormWorld`, `form`). `scripts/gen_worlds.py` now qualifies a `crate::` path of a trait signature (new macros `k1a_manager_world_preload`, `k1a_lifecycle_world_preload`, `k1a_session_world_preload`).

| Original | Rust item | Cases | Traps | Mismatches |
|---|---|---|---|---|
| `func_80092B04` | `model_asset` | 404 | 0 | 0 |
| `func_800931AC` | `Player::set_model_facing` | 508 | 0 | 0 |
| `bapreload_entrypoint_0` | `form_model` | 600 | 0 | 0 |

### Deviations from the plan

- `form_model` returns the pair (model, tint) as the plan says; the original writes two halfwords through pointers (the tint is always 0).
- `form_model` is bounded by `PlayersState + ManagerWorld + CameraState + SessionWorld + LifecycleWorld` (`in_multiplayer`, `is_dragon_kazooie`, the level through `current_level`); `D_8012762C` is read as the level.
- `model_asset`'s `keep_in_use` is a `bool`: the original's `int` means "0 ends the use", any other value keeps it (the specification draws 0, 1, 2 and -1).

### C lookups

The three bodies and `func_80093F7C` (the detail model's asset).

### Glitch candidates and narrowed domains

- `form_model` panics ("form_model: the form ... is beside the table") for a form beyond the 20 rows; the specification draws 0 to 19.
- `model_asset`'s model id is narrowed to the asset ids the cache's stub knows (0 to 3, I18) and 0x607.
- The yaw's normalisation (`func_800136E4`, held by `func_800136D0`) has the B-10 effect of `movement_pose_yaw.toml`; no case of this specification draws such an angle.

### Declarations added or missing

None (three functions; the traits are K0's).
