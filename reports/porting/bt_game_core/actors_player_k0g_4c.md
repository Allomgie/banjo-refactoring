## Findings: bt_game_core::actors::player (wave 4c, step K0-G: the 12 functions K0-c deferred for want of a whole player)

Step K0-G (worker w3) ports the 12 functions that K0-c deferred, on K0-E's `Player::new`, `Players::new()` and the roster test support: backpack (`overlays/ba/ckpack.c`, 4), face (`core2/1E79FD0.c`, 1), model block and draw (`core2/1E6B900.c`, 5), preload (`overlays/ba/preload.c`, 1) and hold (`overlays/ba/hold.c`, `func_80800088_bahold` merged into `place_carried`, F22). All have an oracle entry with 0 mismatches. The five deferred entries are closed (fragment `integration/deferred.toml`).

## Per-function cases, traps, mismatches

| Original | Port | Specification | Cases | Traps | Mismatches |
|---|---|---|---|---|---|
| `__babackpack_free` | `backpack::free_controller` | `backpack.toml` | 400 | 0 | 0 |
| `func_8080003C_babackpack` | `backpack::create_controller` | `backpack_create.toml` (pool with at least 3 free entries) | 400 | 0 | 0 |
| `babackpack_entrypoint_1` | `backpack::backpack_asset` | `backpack.toml` | 400 | 0 | 0 |
| `func_8080021C_babackpack` | `backpack::vertex_block` | `backpack.toml` | 400 | 0 | 0 |
| `func_800A0714` | `face::apply_part_selectors` | `face_parts.toml` | 625 | 0 | 0 |
| `func_80092AD8` | `model::model_bone_overrides` | `model_world.toml` | 400 | 0 | 0 |
| `func_80093738` | `model::secondary_model_asset` | `model_world.toml` | 400 | 0 | 0 |
| `func_80093528` | `model::reset_model_marks` | `model_world.toml` | 400 | 0 | 0 |
| `func_80800000_bapreload` | `model::multiplayer_form_model` | `model_preload.toml` | 600 | 0 | 0 |
| `func_80092018` | `model_draw::update_model_transform` | `model_draw_world.toml` | 400 | 0 | 0 |
| `func_80093F7C` | `model_draw::detail_model_asset` | `model_draw_world.toml` | 402 | 0 | 0 |
| `func_808000E0_bahold` + `func_80800088_bahold` | `carry::place_carried` | `shoes_carry_place.toml` | 500 | 0 | 0 |

Mismatches the oracle found on the way and their fixes: face: the original left allowed code at `func_800F1214` (added to `allow`); backpack: the `anctrl` functions (the whole function list of `core2/anctrl.c` allowed), stub asset ids beyond the stub's count (count 34 in the create specification; asset model ids narrowed to 0 to 3), a grown pool's old block keeps the entries of the moment of growth (`finish_grown_pool`), which forced the narrowed pool of `backpack_create.toml`; hold: `func_800136E4` is a label inside `func_800136D0` (I13: `allow` names the holder), the marker table has 200 entries so the carried word is narrowed to 1 to 199 (I18).

## Deviations from the plan

- The four backpack functions are `pub` (the plan says private): no caller exists yet and a private function would warn as dead code. The step that ports the backpack's callers can make them private.
- `AppearanceData` gets `pub pane_parts: face::PaneParts` (the two u8 tables `D_80119250` and `D_80119254`, four panes each; the original's ROM data). The plan had no place for them. `PaneParts` is a Rust-side grouping, not a decomp struct: no `types.toml` entry.
- `place_carried` lives in `abilities/carry.rs` and merges `func_808000E0_bahold` and its tail `func_80800088_bahold` (F22); `func_808000E0_bahold` was not in `deferred.toml`, only the tail.
- `func_80093738` is the second model's ASSET (`secondary_model_asset`), not the overrides: plan F9 and the deferred reason name the positional items wrongly (assembly).
- `func_80092AD8` and `func_80093738` have no return statement of their own in the original (the callee's result stays in `v0`); the port returns it.
- The multiplayer tables are in the order Banjo-Kazooie, Kazooie, Bee, Submarine (the addresses `D_808002F0`, `D_80800300`, `D_80800310`, `D_80800320`: forms 1, 11, 6, 12).
- The model block's bone matrices id exists twice: `model::BoneMatricesId` (K0-D) and `framework::components::BoneMatricesId`, both with a public `NonZeroU16`; the port converts (`FrameworkBoneMatricesId(id.0)`). Finding: one declaration should go.

## C lookups

C is absent for the GLOBAL_ASM functions; I read the assembly and logged it: `func_80092018`, `func_80092AD8`, `func_80093528`, `func_80093738`, `func_80093F7C`, `func_80800000_bapreload` and its `entrypoint_0`, `func_80800088_bahold`, `func_808000E0_bahold`, `func_80800008`-neighbour `entrypoint_6` (reason: the plans are thin on call order and on which positional items are meant). C read: `overlays/ba/ckpack.c` lines 16 to 80 (call order of the backpack), `core2/1E79FD0.c` (the face selectors; the draft in `BackupModules` for the types of `D_80119250/54`), `core2/anctrl.c` (function list for `allow`), `core2/baanim.c` `baanim_getTimer`, `core2/1ECA640.c` `func_800F1214` (face allow).

## Glitch candidates and narrowed domains

Six glitch candidates (the port panics with the message in the DEVIATIONS row; fragment `deviations.md`):
- `free_controller`: "free_controller: the backpack has no controller".
- `create_controller`: "create_controller: the player has no animation controller".
- `apply_part_selectors`: "apply_part_selectors: the pane {pane} is beside the {name} table (first or second)".
- `reset_model_marks`: "reset_model_marks: the model has no point buffer".
- `multiplayer_form_model`: "multiplayer_form_model: the pane {row} is beside the table".
- `place_carried`: "place_carried: the player carries nothing" (marker 0; a marker beyond the 200 of the table panics in the marker table).

Narrowed domains (typed ids, whole domain drawn): asset ids 0 to 3 (stub count, I18; `u16` cast), `keep_in_use` 0 or 1, the backpack create pool with at least 3 free entries, panes and slots 0 to 3, the carried word 1 to 199, forms 0 to 20 plus specials.

## Limitation: plain functions are no stubs

`main_player_rotation` (`func_8008FF40`) and `Actors::of_marker` (`func_80106790`) are plain port functions; the oracle's stub log cannot intercept them. The hold adapter therefore asks the three stubs itself, in the original's order (rotation, middle of the model points, actor), and hands the answers to the port's world (the main player's angles, the cached middle point, an actor array whose marker points at the stub's actor). The comparison of the stub log and the outputs still holds; the order of the port's own calls is not compared.

## Deferred entries closed

`overlays/ba/ckpack.c` (4 functions), `core2/1E79FD0.c` (`func_800A0714`), `core2/1E6B900.c` (5), `overlays/ba/preload.c` (1), `overlays/ba/hold.c` (1): the five `remove` rows of `integration/deferred.toml` carry exactly these sets. `check_mapping.py deferred` is red in the worker tree until the coordinator applies the fragment (expected).

## D-4b-5 declarations and every declaration added

- `trait ModelPointsWorld { fn clear_model_points(&mut self, points: ModelPointsHandle); }` in `model.rs` (the original's `func_800DBEB0`; a new trait, no shared trait changed; main has no implementation: the world's owner implements it).
- `AppearanceData::pane_parts` and `struct PaneParts { first, second }` (`face.rs`).
- Functions: `free_controller`, `create_controller`, `backpack_asset`, `vertex_block`, `apply_part_selectors`, `model_bone_overrides`, `secondary_model_asset`, `reset_model_marks`, `multiplayer_form_model`, `update_model_transform`, `detail_model_asset`, `place_carried`.
- Test support (runner): helper module `actors_player_k0g_world` (`K0gWorld`: roster, matrix stack, cameras, framework, stubs for the up-calls; no specification), adapter module `actors_player_backpack` (`SPEC`, `SPEC_CREATE`, `candidate`), new arms in `actors_player_{face,model,model_draw,shoes}.rs`, new stub macros in `actors_framework_presentation_draw_stubs.rs` (`draw_model_render_rest_but_selectors`, `..._but_selectors_and_buffer`, `draw_model_render_rest_but_k0g`, `draw_model_world_rest_but_end_asset_use`), `read_mat4`/`write_mat4` of `matrix_stack.rs` made `pub`. No change to `actors_player_support.rs`, `world.rs`, K0-F's files or any block type's declaration.

## Gate and oracle runs

- Oracle test runs (inner loop, `scripts/oracle.sh`): about 30 (not counted exactly): face 4, backpack about 8, model 2, model_draw 3, shoes 4, with the compile-error rounds.
- Full gates (`gate_full.sh 3 --no-stamp`): the first was red on `clippy` (items after the test module in `face.rs`; one useless conversion and two needless returns in the runner's adapters, fixed) and on `check_mapping.py deferred` (expected: the coordinator applies `integration/deferred.toml`); the runner suite was green (513 tests). The final gate after the last edit is in the final message.
- Mutation: `scripts/mutants.toml` (50 mutants over the 12 bodies, 5 oracle targets and the player unit tests), one job and `--only` rounds for survivors; ticket and counts are in the final message (`workers/w3/mut/<ticket>/result.md`). First job w3-0001: 48 caught, 2 survived. `face-609` (the model 0x609's eyelid): the specification's special values lacked 0x609, so the arm was reached by chance only; 0x609 added, killed in the `--only` round. `bp-timer` (`create_controller` sets the timer 0.0 instead of the player's): an equivalent mutant: `start()` sets the start position over the timer in the original and the port alike (`set_start_position`), so the call before it has no effect; the port keeps it in the original's order and still reads the player's controller (the panic of the glitch candidate stays).

## Unit tests

The new functions need a world (`Players`, the model and render services); the oracle adapters are their tests. No unit tests were added beyond K0-D/K0-c's (`reset_model_marks` and friends have no cheap pure core).
