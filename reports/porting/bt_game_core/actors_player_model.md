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

## Wave 4c rest

Plan `g5/model` (layer L6): the remaining 55 entries of `appearance/model.rs` (`core2/1E6B900.c` and `func_8009C2A0` of `core2/1E75B90.c`, and the overlay entry `bapreload_entrypoint_1`): the readers and setters of the model's block, the world functions (`update_centre`, `to_world`, `step_pivot`), the point queries, the asset swaps (`set_model`, `set_secondary_model`, the tints, the bone matrices and overrides) and the lifecycle (`reload_model`, `init_model`, `free_model`, `update_model`, `spawn_shadow`, `form_animation`). New specifications in `verification/specs/bt_game_core/actors/player/`: `model_rest.toml` (26 block-only entries), `model_points.toml` (the point queries and `part_point`, with the part table `D_80117F00`), `model_assets.toml` (6 entries), `model_lifecycle.toml` (6 entries; its header names the overlays `bapreload` and `babackpack`), and an entry in `model_preload.toml` (`form_animation`).

### Functions: cases, traps, mismatches

| Original | Rust item | Specification | Cases | Traps | Mismatches |
|---|---|---|---|---|---|
| `bapreload_entrypoint_1` | `form_animation` | `model_preload.toml` | 600 | 0 | 0 |
| `func_8009239C` | `PlayerModel::view_mode` | `model_rest.toml` | 500 | 0 | 0 |
| `func_80092738` | `PlayerModel::draws_backpack` | `model_rest.toml` | 500 | 0 | 0 |
| `func_80092BD0` | `PlayerModel::yaw_override` | `model_rest.toml` | 500 | 0 | 0 |
| `func_80092BDC` | `PlayerModel::scale` | `model_rest.toml` | 500 | 0 | 0 |
| `func_80092BF4` | `PlayerModel::pivot_height` | `model_rest.toml` | 500 | 0 | 0 |
| `func_80092E50` | `PlayerModel::facing` | `model_rest.toml` | 500 | 0 | 0 |
| `func_80092EB0` | `PlayerModel::shown_in_own_view` | `model_rest.toml` | 500 | 0 | 0 |
| `func_800936F4` | `PlayerModel::secondary_shown` | `model_rest.toml` | 500 | 0 | 0 |
| `func_80092744` | `PlayerModel::set_tint_enabled` | `model_rest.toml` | 508 | 0 | 0 |
| `func_80092750` | `PlayerModel::set_tint` | `model_rest.toml` | 4596 | 0 | 0 |
| `func_80092864` | `PlayerModel::set_shadow_scale` | `model_rest.toml` | 510 | 0 | 0 |
| `func_80092880` | `PlayerModel::set_shadow_enabled` | `model_rest.toml` | 508 | 0 | 0 |
| `func_80092EBC` | `PlayerModel::set_alpha` | `model_rest.toml` | 508 | 0 | 0 |
| `func_80093300` | `PlayerModel::set_pivot_height` | `model_rest.toml` | 510 | 0 | 0 |
| `func_8009332C` | `PlayerModel::set_pivot_target_height` | `model_rest.toml` | 510 | 0 | 0 |
| `func_80093360` | `PlayerModel::set_offset_height` | `model_rest.toml` | 510 | 0 | 0 |
| `func_80093370` | `PlayerModel::set_shown` | `model_rest.toml` | 508 | 0 | 0 |
| `func_800936CC` | `PlayerModel::set_draw_mode` | `model_rest.toml` | 508 | 0 | 0 |
| `func_800936D8` | `PlayerModel::set_secondary_scale` | `model_rest.toml` | 510 | 0 | 0 |
| `func_800936E8` | `PlayerModel::set_secondary_shown` | `model_rest.toml` | 508 | 0 | 0 |
| `func_80093700` | `PlayerModel::set_view_mode` | `model_rest.toml` | 508 | 0 | 0 |
| `func_80093230` | `PlayerModel::set_scale` | `model_rest.toml` | 505 | 0 | 0 |
| `func_8009333C` | `PlayerModel::set_offset` | `model_rest.toml` | 509 | 0 | 0 |
| `func_80093388` | `PlayerModel::step_pivot` | `model_rest.toml` | 500 | 0 | 0 |
| `func_80093504` | `PlayerModel::to_world` | `model_rest.toml` | 503 | 0 | 0 |
| `func_800920C8` | `PlayerModel::update_centre` | `model_rest.toml` | 500 | 0 | 0 |
| `func_800921E0` | `model_point` | `model_points.toml` | 428 | 0 | 0 |
| `func_80092C00` | `model_point` | `model_points.toml` | 407 | 0 | 0 |
| `func_80092C24` | `model_point` | `model_points.toml` | 407 | 0 | 0 |
| `func_80092C48` | `model_point` | `model_points.toml` | 407 | 0 | 0 |
| `func_80092C6C` | `model_point` | `model_points.toml` | 407 | 0 | 0 |
| `func_80092D9C` | `model_point` | `model_points.toml` | 407 | 0 | 0 |
| `func_80092DC0` | `model_point` | `model_points.toml` | 407 | 0 | 0 |
| `func_80092DE4` | `model_point` | `model_points.toml` | 407 | 0 | 0 |
| `func_80092E08` | `model_point` | `model_points.toml` | 407 | 0 | 0 |
| `func_80092E2C` | `model_point` | `model_points.toml` | 407 | 0 | 0 |
| `func_80092E5C` | `model_point` | `model_points.toml` | 407 | 0 | 0 |
| `func_8009C2A0` | `part_point` | `model_points.toml` | 428 | 0 | 0 |
| `func_80092C90` | `model_point_by_number` | `model_points.toml` | 428 | 0 | 0 |
| `func_80092CDC` | `bone_position` | `model_points.toml` | 428 | 0 | 0 |
| `func_80092D44` | `model_mid_point` | `model_points.toml` | 407 | 0 | 0 |
| `func_80092E80` | `model_bone_matrices` | `model_assets.toml` | 400 | 0 | 0 |
| `func_8009370C` | `secondary_bone_overrides` | `model_assets.toml` | 400 | 0 | 0 |
| `func_80092AB0` | `reset_model_bone_overrides` | `model_assets.toml` | 400 | 0 | 0 |
| `func_8009312C` | `set_tint_asset` | `model_assets.toml` | 404 | 0 | 0 |
| `func_8009316C` | `set_secondary_tint_asset` | `model_assets.toml` | 404 | 0 | 0 |
| `func_8009359C` | `set_secondary_model` | `model_assets.toml` | 404 | 0 | 0 |
| `func_80092EC8` | `set_model` | `model_lifecycle.toml` | 404 | 0 | 0 |
| `func_80092778` | `reload_model` | `model_lifecycle.toml` | 400 | 0 | 0 |
| `func_80092898` | `init_model` | `model_lifecycle.toml` | 400 | 0 | 0 |
| `func_80092A1C` | `free_model` | `model_lifecycle.toml` | 400 | 0 | 0 |
| `func_80093448` | `update_model` | `model_lifecycle.toml` | 400 | 0 | 0 |
| `func_800927C4` | `spawn_shadow` | `model_lifecycle.toml` | 15709 | 0 | 0 |

`func_80093070` (`replace_tinted_instance`) has no entry of its own: it is private and runs for real through `set_tint_asset` and `set_secondary_tint_asset` (`allow`); the two entries compare its stub calls. `func_8009C2A0` is `part_point`, compared through the point entries of `model_points.toml`.

### Deviations from the plan

- `func_8009C2A0` is the new public `part_point` (the plan had it inside `model_point`); the ten wrappers of `func_800921E0` are checked through it.
- `replace_tinted_instance` (`func_80093070`) stays private; its alias is on it and the oracle reaches it through the two tint setters.
- The service traits are `ModelShadowServices` (one method per original callee: `func_80108474` with the marker, `func_800A70D0`, `func_800A70B0`) and `ModelBounds` (the bound of the lifecycle: `PlayersState + EngineWorld + ModelWorld + ModelRenderWorld + ManagerWorld + CameraState + SessionWorld + LifecycleWorld`); `spawn_shadow` also needs `ModelDrawServices::set_shadow_scale` (`func_800A7108`).
- `update_model` pushes the shadow's spawn on the deferred queue (`_chbaddiesetup_entrypoint_5` with `func_800927C4`, the actor 0x215, the position and the slot); `spawn_shadow` takes the five words of that call as a slice.
- `form_animation` returns the pair (animation, dragon flag) where the original writes the flag through the pointer.
- The shadow's marker is a `MarkerId` (a byte); the original keeps a word, so the specification draws 0 to 255.

### C lookups

`~/decomp_Tooie/banjo-tooie/asm/nonmatchings/core2/1E6B900/<function>.s` for the stores of each setter (the byte of each flag, which setter sets 1 and which keeps the byte), the order of the calls of `func_80093070` (the two asset lookups before the light query), the tail of `func_80092898` (`func_80092864(player, 1.0)` marks the scale changed), `func_800927C4` (the roster `D_80135490`) and `func_80093448`; `core2/1E75B90/func_8009C2A0.s`; the overlay `bapreload` for `bapreload_entrypoint_1` (the table `D_808002A2`).

### Glitch candidates and narrowed domains

Panics where the original reads through NULL or beside a table (each has a row in `DEVIATIONS` §1): `model_point` and `part_point` beside the part table or without a point buffer; `form_animation` beside the form table; `spawn_shadow` for fewer than five words or where the actor was not made; `set_model` and `set_secondary_model` for a model that is not in the cache or has no skeleton or matrices; `free_model` without matrices or points; `reset_model_bone_overrides` without overrides; `init_model` when no matrices are made; `replace_tinted_instance` for a missing model or tint asset. Narrowed domains: the asset ids 0 to 3 (the cache's stub, I18), a non-zero handle where matrices are freed, the level fixed to 13, the form chain without multiplayer and without the forms 11 and 17, the backpack state 0 to 6, the marker word 0 to 255.

### Declarations added or missing

- New traits `ModelShadowServices` and `ModelBounds` and the new type `BodyPart` (`appearance/model.rs`); the adapters' `K0gWorld` implements them and gains `SessionWorld` (`in_multiplayer`) and `DeferredWorld`.
- Findings: (1) the setters of flags store a byte, and the case's random byte is replaced only where the original writes it: the adapters write a flag back only where the port changed it or where the setter sets 1. (2) Two stub entries of the same callee do not share their objects; the asset cache's stub is one entry. (3) A player layout of a case holds only the fields its function reads; the adapter reads no other word of it.
- Mapping: `core2/1E6B900.c` stays `in_progress` (the egg half is not on main); `core2/1E75B90.c` and `overlays/ba/preload.c` get one sentence more in `rust_notes` and stay `in_progress`.

### Helpers

- `actors_player_model_rest` (`port_tests/src/`): reads and writes the model's block for the block-only entries (`read_block`, `write_back`) and runs `model_rest.toml`.
- `actors_player_model_points` (`port_tests/src/`): the point buffer and the part table of a case; runs `model_points.toml`.
- `actors_player_model_world` (`port_tests/src/`): the asset functions, the lifecycle (matrix stack, level, form rows and roster as state words) and `spawn_shadow`.

### Gate and oracle runs

- Oracle: about 8 filtered runs on the stages A and B before the reset, then 9 runs with the shared tool (`oracle.sh`; one of them only to print where `spawn_shadow` panicked), the last of them over all 76 entries of the adapter: 0 mismatches, 0 traps. Unit tests in `model.rs`: 8 new tests (setters keeping the low byte, the shadow scale, the pivot height and steps, the scale of the radii, the offset, the centre, the readers); `cargo test -p bt_game_core model`: 41 passed.
- `cargo clippy --all-targets -D warnings` on `bt_game_core` and on `port_tests`: clean.
- The whole suite (`gate_full.sh 3 --no-stamp`, once, after the last edit) and the mutation job are in the answer to the coordinator.
