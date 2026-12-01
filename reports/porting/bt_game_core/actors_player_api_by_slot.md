# Port report: `actors::player` — plan `g1/api_by_slot` (wave 4c step K0-a)

Worker w2. Status: **blocked, nothing ported** (1 function of this step: `func_800F5950` (`extent_bounds_of`, plan F5)).

## Functions: cases, traps, mismatches, fix

None ported: every function is open.

## Deviations from the plan

None: no code written.

## C lookups

`func_800F5950` reads the extent through `func_800A3148` of the player in the slot: it needs `world.player(slot)` (a `Player<W>` with its collision block).

## Glitch candidates and narrowed domains

None.

## Declarations added or missing

**Missing (exact):** A whole `Player<W>` / `Players<W>` cannot be constructed: `Player<W>` has 94 fields and no constructor, 65 of its block types lack `Default`, `FormData` has no `Default`, and `Players<W>` (20 fields) has none. No unit test and no oracle adapter can hold one. INTERFACE's `new_player` ("every block zeroed") is not declared in K0-D.

For this plan: `func_800F5950` reads the extent through `func_800A3148` of the player in the slot: it needs `world.player(slot)` (a `Player<W>` with its collision block). Recommendation: a K0-D follow-up that adds `Default` to the 65 block types and `FormData` (or a `Player::blank(slot)` and `Players::blank()` for tests) plus a runner test world that holds a `Players`; then these functions are small (a lookup and one field).

## Deferred entries closed

None. The functions wait for the constructor.

## Gate and oracle runs

No adapter, no specification, no test for this plan: nothing to run. The step's gate covers the other plans (final answer).

## Wave 4c step K0-E

`extent_bounds_of` (`func_800F5950`) is ported in `actors/player/api/queries.rs` over `LifecycleWorld::extent`, oracle specification `api_by_slot.toml` (500 cases, 0 mismatches, `b10` off: DEVIATIONS §5 row). See `actors_player_k0e_4c.md`.

## Wave 4c step K1a

Ten functions of `core2/1ECE0B0.c`, in `actors/player/api/{queries,state,actions}.rs` (free functions bound by `PlayersState`, level 3 of INTERFACE §5.1). Specifications: `api_by_slot.toml` (the two that meet empty slots) and the new `api_by_slot_blocks.toml` (roster of eight players in use; `overlays = ["bacough"]` for `func_800F6604`). Adapter `actors_player_api_by_slot.rs` (extended), test `actors_player_api_by_slot.rs`.

| Original | Rust item | Cases | Traps | Mismatches |
|---|---|---|---|---|
| `func_800F543C` | `queries::transformation_mask_of` | 504 | 0 | 0 |
| `func_800F5FA8` | `actions::take_talk_button` | 504 | 0 | 0 |
| `func_800F6438` | `queries::is_present` | 504 | 0 | 0 |
| `func_800F6604` | `state::is_coughing` | 504 | 0 | 0 |
| `func_800F6640` | `queries::is_drawn` | 504 | 0 | 0 |
| `func_800F690C` | `state::has_flag_17` | 504 | 0 | 0 |
| `func_800F6C1C` | `state::state_has_interrupt_hook` | 504 | 0 | 0 |
| `func_800F7364` | `queries::clear_model_word_84` | 504 | 0 | 0 |
| `func_800F8004` | `actions::input_frozen` | 504 | 0 | 0 |
| `func_800F8088` | `actions::input_fully_locked` | 504 | 0 | 0 |

Traps: none (no float-to-int conversion). Mismatches found: none; the first run of `func_800F6604` failed in every case because the specification lacked the overlay `bacough` (the original ran into a syscall); fixed by `overlays = ["bacough"]` and `allow = ["bacough:bacough_entrypoint_1"]`.

### Deviations from the plan

- F12 `is_present` (the plan: `bool`): it returns the player's `active` word as an `i32`, as the original does (O1: the specification draws values beyond 0 and 1; a `bool` differs from the original's word for 2 or -1). The `PlayerWorld` method can map it with `!= 0`.
- F16 `has_flag_17` (the plan: `bool`): it returns the flag byte as the original does (the C function has no `return`; the callee's result stays in the register; the flag block's bytes are drawn beyond 0 and 1, O1).
- `func_800F543C` is `transformation_mask_of` (reads the slot's common block); K0-D's `TransformationId::mask` (id to mask) also carries this alias, since it is the same computation.
- `Players::get_mut` (no alias) was added in `party/roster.rs` beside `Players::get` for the two functions that test the slot's pointer.

### C lookups

`func_800F8088`, `func_800F690C`, `func_800F5FA8`, `func_800F6C1C` (plan unclear: the plan names the items, not the exact tests): bodies read; `func_800F8088` is `bakey_getBitfield && bastick_func_8009F1A4` (the plan row had no formula), `func_800F8004` ors the clockwork holds into each side.

### Glitch candidates and narrowed domains

None new. `func_800F5FA8`, `6604`, `6640`, `690C`, `6C1C`, `543C`, `8004`, `8088` read the roster's pointer without a test: the specification gives them a roster of players in use (the callers loop over the slots in use, plan C1); the port panics on an empty slot (`PlayersState::player`).

### Declarations added or missing

`Players::get_mut`. Nothing missing.

## Wave 4c step K1b

Plan `g1/api_by_slot`: 2 functions (`has_transformation_in`, `in_first_person_family`).

### Functions: cases, traps, mismatches

| Original | Rust item | Cases | Traps | Undefined | Mismatches |
|---|---|---|---|---|---|
| `func_800F64A4` | `has_transformation_in` | 520 | 0 | 0 | 0 |
| `func_800F6720` | `in_first_person_family` | 504 | 0 | 0 | 0 |

### Deviations from the plan

None.

### C lookups

None beyond the plan.

### Glitch candidates and narrowed domains

None.

### Declarations added or missing

None.

## Wave 4c rest

Worker w3 (session W4_P03). Plan `g1/api_by_slot` §2 rows C1–C11, §5.2 F1–F21: **65** functions of `core2/1ECE0B0.c` (the rest list is 65, not the 64 first counted), all ported: the tests of the state (`api/state.rs`), the queries (`api/queries.rs`), the actions (`api/actions.rs`) and the new narrow trait `api/services.rs`. Every item carries `#[doc(alias = "func_800F....")]`. Specs: `api_by_slot_rest_{state,queries,null,actions,focus,wrappers}.toml` (generated by a script, 6 files; `focus` holds `func_800F4C24` and `func_800F6F00` with narrowed draws, added after the first mutation round); adapter: `port_tests/src/actors_player_api_by_slot_rest.rs`, reached through `actors_player_api_by_slot::candidate`.

### Functions: cases, traps, mismatches

Oracle run w3-o0005 (the three-slot enumerated duplicates 6B40 ×3, 6B94 ×4 and 5C44 ×2 appear once with the cases of their last entry):

| Original | Rust item | Cases | Traps | Undefined | Mismatches |
|---|---|---|---|---|---|
| `func_800F48BC` | `advance_by_velocity` | 504 | 0 | 0 | 0 |
| `func_800F4B4C` | `state_lacks_trait_200000` | 504 | 0 | 0 | 0 |
| `func_800F4BE4` | `state_lacks_trait_20000` | 504 | 0 | 0 | 0 |
| `func_800F4C24` | `can_use_current` | 504 | 0 | 0 | 0 |
| `func_800F4D18` | `push_out_of_box` | 504 | 0 | 0 | 0 |
| `func_800F4D74` | `push_out_of_centred_box` | 4500 | 0 | 0 | 0 |
| `func_800F4E5C` | `push_out_of_turned_box` | 504 | 0 | 0 | 0 |
| `func_800F4EC8` | `push_out_of_cylinder` | 4500 | 0 | 0 | 0 |
| `func_800F4F34` | `push_out_of_sphere` | 900 | 0 | 0 | 0 |
| `func_800F5268` | `first_person_view` | 504 | 0 | 0 | 0 |
| `func_800F549C` | `state_timer_of` | 316 | 0 | 0 | 0 |
| `func_800F5704` | `held_item_id_of` | 504 | 0 | 0 | 0 |
| `func_800F5754` | `held_kind` | 504 | 0 | 0 | 0 |
| `func_800F57C0` | `hit_sphere_count` | 504 | 53 | 0 | 0 |
| `func_800F581C` | `floor_contact` | 504 | 0 | 0 | 0 |
| `func_800F5A58` | `whole_position_of` | 500 | 56 | 0 | 0 |
| `func_800F5AD0` | `sphere_reach_factor` | 504 | 0 | 0 | 0 |
| `func_800F5B64` | `collision_point` | 524 | 0 | 0 | 0 |
| `func_800F5BF0` | `add_aim_offset` | 524 | 0 | 0 | 0 |
| `func_800F5C44` | `snowball_size_of` | 504 | 0 | 0 | 0 |
| `func_800F5DC8` | `ideal_rotation_of` | 524 | 0 | 0 | 0 |
| `func_800F5E7C` | `surface_height_of` | 504 | 0 | 0 | 0 |
| `func_800F5FE0` | `cancel_talk` | 504 | 0 | 0 | 0 |
| `func_800F6018` | `lock_jump_button` | 504 | 0 | 0 | 0 |
| `func_800F64DC` | `in_state_traits_400000` | 504 | 0 | 0 | 0 |
| `func_800F651C` | `stands_still` | 504 | 0 | 0 | 0 |
| `func_800F6590` | `in_class_a` | 504 | 0 | 0 | 0 |
| `func_800F6634` | `false_query` | 504 | 0 | 0 | 0 |
| `func_800F66F0` | `in_state_6f` | 504 | 0 | 0 | 0 |
| `func_800F6774` | `can_interact` | 504 | 0 | 0 | 0 |
| `func_800F67EC` | `in_state_traits_200` | 504 | 0 | 0 | 0 |
| `func_800F682C` | `can_be_interrupted` | 504 | 0 | 0 | 0 |
| `func_800F68B8` | `is_walking_as_drone` | 504 | 0 | 0 | 0 |
| `func_800F6968` | `high_above_water` | 504 | 0 | 0 | 0 |
| `func_800F69E8` | `stable_on_water_floor` | 504 | 0 | 0 | 0 |
| `func_800F6A38` | `swimming_at_surface` | 504 | 0 | 0 | 0 |
| `func_800F6AA4` | `in_climb_state` | 504 | 0 | 0 | 0 |
| `func_800F6B40` | `looks_in_first_person` | 504 | 0 | 0 | 0 |
| `func_800F6B94` | `strong_snowball` | 504 | 0 | 0 | 0 |
| `func_800F6C88` | `in_class_2` | 504 | 0 | 0 | 0 |
| `func_800F6CC8` | `is_busy` | 504 | 0 | 0 | 0 |
| `func_800F6D50` | `locked_and_shrugging` | 504 | 0 | 0 | 0 |
| `func_800F6DA0` | `in_class_12` | 504 | 0 | 0 | 0 |
| `func_800F6DE0` | `clockwork_fits_at` | 500 | 0 | 0 | 0 |
| `func_800F6E00` | `in_state_traits_100000` | 504 | 0 | 0 | 0 |
| `func_800F6E40` | `in_class_13` | 504 | 0 | 0 | 0 |
| `func_800F6EAC` | `drone_mode_is_9` | 504 | 0 | 0 | 0 |
| `func_800F6F00` | `resting_for_sub_game` | 504 | 0 | 0 | 0 |
| `func_800F7018` | `in_class_8` | 504 | 0 | 0 | 0 |
| `func_800F7058` | `shoes_worn` | 504 | 0 | 0 | 0 |
| `func_800F70BC` | `in_class_e` | 504 | 0 | 0 | 0 |
| `func_800F70EC` | `not_fully_invulnerable` | 504 | 0 | 0 | 0 |
| `func_800F711C` | `is_not_drone` | 504 | 0 | 0 | 0 |
| `func_800F7150` | `has_egg_kind_7` | 504 | 0 | 0 | 0 |
| `func_800F7180` | `drone_mode_is_e` | 504 | 0 | 0 | 0 |
| `func_800F7200` | `offers_item_of` | 1028 | 0 | 0 | 0 |
| `func_800F7270` | `offers_item_at_height` | 5780 | 0 | 0 | 0 |
| `func_800F72DC` | `on_floor_or_flag_26` | 504 | 0 | 0 | 0 |
| `func_800F739C` | `learn_ability` | 516 | 0 | 0 | 0 |
| `func_800F7E64` | `become_transformation` | 520 | 0 | 0 | 0 |
| `func_800F7E9C` | `enter_spline_camera` | 516 | 0 | 0 | 0 |
| `func_800F7F98` | `set_input_frozen_of` | 516 | 0 | 0 | 0 |
| `func_800F80E4` | `set_egg_block` | 516 | 0 | 0 | 0 |
| `func_800F8358` | `let_duo_rejoin` | 516 | 0 | 0 | 0 |
| `func_800F8444` | `set_ideal_rotation` | 504 | 0 | 0 | 0 |

The three main-player wrappers of PL-25 (`func_8008FE14` `held_item` 500 cases, `func_800902E4` `offers_item` 632, `func_8009032C` `main_player_learn_ability` 504) run the by-slot originals for real in `api_by_slot_rest_wrappers.toml`: 0 traps, 0 undefined, 0 mismatches.

### Deviations from the plan

- **`BySlotServices` instead of per-unit traits.** Every call the by-slot items make into another unit is one method of `api::services::BySlotServices` (the push-outs, the form check `_badata_entrypoint_14`, the size factor `func_800A3048`, the health, the first-person camera, the snowball scale, the warp request, the noticeable test, the marker's actor ids and packed words, the hand-over of an item, the learning announcement, the transformation, the model reload, the spline mode, the duo state). The oracle stubs each method and compares callee, arguments and order.
- **`clockwork_fits_at` (`func_800F6DE0`)** calls `_bsbabykaz_entrypoint_14`, an overlay of wave 4d: a method of the narrow trait (`clockwork_fits`), no deferred entry.
- **`first_person_view`** is 0 or 2 (the test of the other getter is on its address, always true; `DEVIATIONS` row).
- **`whole_position_of` (`func_800F5A58`)**: a conversion that cannot be made stops the game; the stores before it (x, then y) stay in `out`.
- **Void originals** (`func_800F5BF0`, `func_800F5E7C` and the others declared `int` without `return`) are `()`; the adapter compares the callee's result the original leaves.
- **`func_800F5BF0`**: the callee overwrites the caller's point with the model centre, then the position is added.
- **`learn_ability` (`func_800F739C`)** and **`clockwork_fits_at` (`func_800F6DE0`)** are called K&R without a slot: the port has no slot parameter.
- **PL-25**: see below.

### C lookups

`func_800A3048` (size factor), the push family `func_8009F440/F860/FA20/F678` (stack arguments of the stubs: typed `ptr`, `f32[3]`, `f32`), `func_8009640C` (**returns garbage when `was_on_ground` is nonzero**: the adapter's undefined-result risk; the by-slot item does not call it for that case), `func_800EFC7C` (**returns garbage when dx and dz are both 0**: the point inputs use the disjoint `PointBlock` special values), `func_800136D0` (holder of the label `func_800136E4`: the allow list names the holder, as `bt_core/math/angle.toml`), `func_800EE7F8` (needed by `func_8008DDEC`, allowed in `offers_item_of`/`offers_item_at_height` and in the wrappers).

### Glitch candidates and narrowed domains

- `func_800F5268`: dead branch (above).
- `func_800F57C0`: the three radii are converted one by one; a non-finite or out-of-range radius stops the game after the stores before it (53 traps, 0 mismatches).
- `func_800F5A58`: 56 traps, same pattern.
- Slots 0–7 (the roster holds eight players; `func_800F549C` also an empty slot: its own spec `api_by_slot_rest_null.toml`).

### Declarations added or missing

Added: the trait `BySlotServices` (`api/services.rs`, 19 methods; the new narrow trait). Missing: nothing.

### Helpers

No helper module without `pub const SPEC:`; the new adapter module has `SPEC`, `SPECS` and `candidate`. The macro `party_world_of!` of `actors_player_api_main_player_world.rs` now implements `PartyWorld` for its own `MainWorld` and for the rest adapter's `RestWorld` (the wrappers of PL-25).

### PL-25

`BySlotWorld::held_item_of`, `offers_item_of` and `learn_ability_of` are removed from the trait (`api/main_player.rs`), from the impls (`MainWorld`, the spawn adapters: `spawn_world_by_slot!`) and from the stubs. `held_item`, `offers_item` and `main_player_learn_ability` call `queries::held_item_id_of`, `actions::offers_item_of` and `actions::learn_ability` directly (bounds `PartyWorld + PlayersState + BySlotServices`). The three wrapper entries moved from `api_main_player_world.toml` to `api_by_slot_rest_wrappers.toml` (the by-slot originals run for real, the main player's slot is the stub `func_800F54E4` = 0, enumerated for slot 0 only). `api_main_player` (85 lines) and `actors_player_spawn` (25 lines) still pass.

### Gate and oracle runs

Oracle runs of `actors_player_api_by_slot` (+ `actors_player_api_main_player`, `actors_player_spawn` in run 4): **6** (w3-o0001 build failure by the PL-25 edit of the trait before the adapters followed; w3-o0002 4 functions mismatched: adapter inits of out-arrays/marker radii and two allow lists; w3-o0003 passed, 84 lines; w3-o0004 main_player and spawn passed, by_slot stopped by a TOML typo; w3-o0005 passed, 87 lines, 0 mismatches; w3-o0006 passed after the focus spec, 87 lines, 0 mismatches). Gate `gate_full.sh 3 --no-stamp`: run 1 red only by `cargo fmt --check` of the runner crate (fixed), everything else green (535 tests); runs: 3 (run 1 red by fmt; run 2 green 562 s; final run 3 after the focus spec: GREEN in 586 s, 535 tests passed).

### Mutation

Job file `scripts/mutants.toml` (73 mutants over `api/state.rs`, `api/actions.rs`, `api/queries.rs`; target `actors_player_api_by_slot`; no unit tests).

- **w3-0001**: 70 caught, 3 survived (m36 `can_use_current` state 0x157→0x158, m45 `resting_for_sub_game` floor flag 0x8000→0x8001, m46 its range end `(-1.0..0.0)`→`..=0.0`). Gaps in the draws: the later branches were rarely reached. Closed by the spec `api_by_slot_rest_focus.toml` (the two functions with narrowed layouts: no displacement, vertical velocities around −1 and 0, floor flags 0x8000/0x8001, the states 0xED/0x157/0x156/0x158); oracle run w3-o0006: 0 mismatches. Note of the tool: the trimmed port_tests lib did not build (`RestWorld: PartyWorld` is not satisfied in the trimmed set: the adapter's `party_world_of!` lives in the main-player adapter), the job fell back to the whole lib.
- **w3-0002** (`--only m36,m45,m46`): m36 and m45 caught. **m46 survives and is equivalent**: `player_isStable` is true only while the vertical velocity is below 0, so the branch that tests the velocity against the range is reached only with a velocity below 0 and the upper bound of the range cannot matter. Last line of the result: `source hash of the result = source hash of the final tree: yes`.


## Wave 4c follow-up: aliases of the by-slot wrappers

Worker w3 (session W4_P03), main 45fd1a7. The plan's section 5.1 (`docs/plans/4c/g1/api_by_slot.md`) lists the pure wrappers of `core2/1ECE0B0.c` that R-facade merges into their callees; the callees' owners did not add the wrappers' aliases. This unit adds one `#[doc(alias = "func_800F....")]` line per wrapper to the callee's item, next to its other aliases, and nothing else (no code, signature or doc text). No oracle run and no mutation round: the change is doc attributes only.

Counts: 99 wrappers in §5.1 (the ids F854 and F828 in the table are callee names, not wrappers); 98 aliased (99 alias lines: `func_800F5378` is on both `controller` and `controller_mut`, which both carry `baanim_getAnimCtrlPtr`); 1 not aliased. None carried its alias before. How the item was found: the wrapper's C body is one call; the item is the one on main that carries that callee's alias (certain by the alias). Where §5.1 names another item than the one that carries the callee's alias, the alias follows the callee: `func_800F8150` is on `PlayerModel::set_shown` (`func_80093370`, the model byte +0x17; §5.1 said `set_banjo_alone`), `func_800F8200` on `set_in_transition` (`func_800F4524`; §5.1 said `Player::set_held`), `func_800F5654` on `floor_owner` (`func_80096670`; §5.1 grouped it with `water_flags`), `func_800F8268` on `set_push_switches`, `func_800F49A8` and `func_800F4A00` on `set_pass_through` and `set_rest_on_arrival`, `func_800F4A58`, `func_800F4A8C` and `func_800F4AC0` on the three aliases of `walk_to`.

### Not aliased

- `func_800F58A0` (`_bswalk_entrypoint_0`, §5.1 row "4a, 4b, 4d"): the callee is an entry of the walk state's overlay (wave 4d) and has no item on main. Deferred entry in `integration/deferred.toml` (waits for `_bswalk_entrypoint_0`, wave 4). Because of it `core2/1ECE0B0.c` keeps its status (the fragment sets only `rust_notes`).

### Aliases added

| Wrapper | Callee (original) | Item on main | File |
|---|---|---|---|
| `func_800F4924` | `func_800A17A8` | `change_health` | `actors/player/vitals.rs` |
| `func_800F4950` | `_baattach_entrypoint_2` | `PlayerAttach::attach` | `actors/player/lifecycle/attach.rs` |
| `func_800F4F98` | `_baattach_entrypoint_5` | `PlayerAttach::detach` | `actors/player/lifecycle/attach.rs` |
| `func_800F4B8C` | `func_800F3930` | `can_talk` | `actors/player/lifecycle/queries.rs` |
| `func_800F4BB8` | `func_800F3A78` | `can_talk_on_button` | `actors/player/lifecycle/queries.rs` |
| `func_800F5410` | `func_800A3274` | `CommonState::transformation` | `actors/player/lifecycle/common.rs` |
| `func_800F54F0` | `bakey_getControllerIndex` | `Buttons::controller` | `actors/player/input/buttons.rs` |
| `func_800F551C` | `func_800A3148` | `extent` | `actors/player/lifecycle/common.rs` |
| `func_800F5578` | `func_800A1718` | `health` | `actors/player/vitals.rs` |
| `func_800F55A4` | `func_800A1760` | `max_health` | `actors/player/vitals.rs` |
| `func_800F58F8` | `func_800A3354` | `CommonState::pushable` | `actors/player/lifecycle/common.rs` |
| `func_800F5924` | `func_800A3360` | `CommonState::pushes_others` | `actors/player/lifecycle/common.rs` |
| `func_800F5A00` | `func_800F3BB0` | `Player::active` | `actors/player/lifecycle/queries.rs` |
| `func_800F5A2C` | `func_800F3BD0` | `anchor_position` | `actors/player/lifecycle/queries.rs` |
| `func_800F5B38` | `func_800F3E84` | `Player::position` | `actors/player/lifecycle/queries.rs` |
| `func_800F5C94` | `func_800F3ED0` | `movement_class` | `actors/player/lifecycle/queries.rs` |
| `func_800F5D18` | `func_800F40EC` | `medium_class` | `actors/player/lifecycle/queries.rs` |
| `func_800F5D44` | `func_800A33CC` | `CommonState::talk_target` | `actors/player/lifecycle/common.rs` |
| `func_800F5D9C` | `func_800F4200` | `Player::rotation` | `actors/player/lifecycle/queries.rs` |
| `func_800F5CC0` | `bastick_getAngle` | `Stick::angle` | `actors/player/input/stick.rs` |
| `func_800F5CEC` | `bastick_distance` | `Stick::distance` | `actors/player/input/stick.rs` |
| `func_800F6478` | `func_800F424C` | `is_noticeable` | `actors/player/lifecycle/queries.rs` |
| `func_800F66BC` | `func_8008DAE8` | `faces_away_from` | `actors/player/input/conditions.rs` |
| `func_800F6C5C` | `player_isStable` | `Player::is_stable` | `actors/player/input/conditions.rs` |
| `func_800F6D24` | `func_8008E124` | `Player::is_locked` | `actors/player/input/conditions.rs` |
| `func_800F6E80` | `func_800A336C` | `CommonState::casts_shadow` | `actors/player/lifecycle/common.rs` |
| `func_800F7620` | `_bamotor_entrypoint_1` | `rumble` | `actors/player/input/rumble.rs` |
| `func_800F71D4` | `func_8008E37C` | `Player::water_byte_1` | `actors/player/input/conditions.rs` |
| `func_800F81A8` | `func_800A1870` | `set_health` | `actors/player/vitals.rs` |
| `func_800F8200` | `func_800F4524` | `Player::set_in_transition` | `actors/player/lifecycle.rs` |
| `func_800F8268` | `func_800A38F0` | `CommonState::reset_slip` | `actors/player/lifecycle/common.rs` |
| `func_800F8294` | `func_800F452C` | `place` | `actors/player/lifecycle.rs` |
| `func_800F82D4` | `func_800F457C` | `Player::set_control_lock` | `actors/player/lifecycle.rs` |
| `func_800F8300` | `func_800F45B0` | `Player::set_control_lock_at` | `actors/player/lifecycle.rs` |
| `func_800F832C` | `func_800F45E0` | `Player::set_rotation` | `actors/player/lifecycle.rs` |
| `func_800F83B8` | `func_800A3514` | `CommonState::set_hit_kind` | `actors/player/lifecycle/common.rs` |
| `func_800F8418` | `func_800F4648` | `Player::move_to` | `actors/player/lifecycle.rs` |
| `func_800F497C` | `_badrone_entrypoint_5` | `Drone::reset_walk` | `actors/player/state_machine/drone.rs` |
| `func_800F49A8` | `_badrone_entrypoint_10` | `Drone::set_pass_through` | `actors/player/state_machine/drone.rs` |
| `func_800F4A00` | `_badrone_entrypoint_12` | `Drone::set_rest_on_arrival` | `actors/player/state_machine/drone.rs` |
| `func_800F49D4` | `_badrone_entrypoint_11` | `Drone::set_on_arrival` | `actors/player/state_machine/drone.rs` |
| `func_800F4A2C` | `_badrone_entrypoint_13` | `Player::retarget_walk` | `actors/player/state_machine/drone.rs` |
| `func_800F4A58` | `_badrone_entrypoint_14` | `walk_to` | `actors/player/state_machine/drone.rs` |
| `func_800F4A8C` | `_badrone_entrypoint_15` | `walk_to` | `actors/player/state_machine/drone.rs` |
| `func_800F4AC0` | `_badrone_entrypoint_16` | `walk_to` | `actors/player/state_machine/drone.rs` |
| `func_800F5B0C` | `func_8009CC68` | `ControlLocks::top` | `actors/player/state_machine/control_locks.rs` |
| `func_800F5F50` | `yaw_getIdeal` | `Yaw::ideal` | `actors/player/movement/yaw.rs` |
| `func_800F693C` | `func_8008DD70` | `Player::in_first_person_class` | `actors/player/input/conditions.rs` |
| `func_800F7ECC` | `bastatetimer_set` | `StateTimers::set` | `actors/player/state_machine/state_timers.rs` |
| `func_800F8804` | `func_8009CD70` | `ControlLocks::set_target` | `actors/player/state_machine/control_locks.rs` |
| `func_800F4CC0` | `func_80091E6C` | `ControlMaskStack::pop` | `actors/player/state_machine/control_mask.rs` |
| `func_800F4CEC` | `func_80091E48` | `ControlMaskStack::push` | `actors/player/state_machine/control_mask.rs` |
| `func_800F53A4` | `func_8008E938` | `PlayerMarker::marker` | `actors/player/collision/marker.rs` |
| `func_800F5470` | `func_80098590` | `ClimbTarget::bottom` | `actors/player/movement/climb_target.rs` |
| `func_800F55D0` | `func_800965D4` | `PlayerCollision::standing_on` | `actors/player/collision/queries.rs` |
| `func_800F55FC` | `func_80096628` | `PlayerCollision::floor_has` | `actors/player/collision/queries.rs` |
| `func_800F5628` | `func_80096364` | `PlayerCollision::floor_height` | `actors/player/collision/queries.rs` |
| `func_800F5654` | `func_80096670` | `PlayerCollision::floor_reserved` | `actors/player/collision/queries.rs` |
| `func_800F5E24` | `func_800966BC` | `PlayerCollision::floor_flags` | `actors/player/collision/queries.rs` |
| `func_800F5680` | `func_800963C0` | `PlayerCollision::floor_normal` | `actors/player/collision/queries.rs` |
| `func_800F56AC` | `func_80096694` | `Player::height_above_floor_or_water` | `actors/player/collision/queries.rs` |
| `func_800F5794` | `func_800F3B3C` | `hit_sphere` | `actors/player/lifecycle/queries.rs` |
| `func_800F57F0` | `func_800F3B90` | `hit_sphere` | `actors/player/lifecycle/queries.rs` |
| `func_800F58CC` | `func_80096394` | `PlayerCollision::displacement` | `actors/player/collision/queries.rs` |
| `func_800F5AE0` | `func_8009BFCC` | `Pitch::get` | `actors/player/movement/pitch.rs` |
| `func_800F5D70` | `func_8009BB24` | `Physics::velocity` | `actors/player/movement/physics.rs` |
| `func_800F5E50` | `func_800966E0` | `PlayerCollision::floor_owner` | `actors/player/collision/queries.rs` |
| `func_800F5F24` | `yaw_get` | `Yaw::get` | `actors/player/movement/yaw.rs` |
| `func_800F5F7C` | `func_8009C150` | `Position::y` | `actors/player/movement/position.rs` |
| `func_800F7F00` | `func_80098778` | `ClimbTarget::offer_with` | `actors/player/movement/climb_target.rs` |
| `func_800F7F50` | `func_80098730` | `ClimbTarget::offer` | `actors/player/movement/climb_target.rs` |
| `func_800F83E4` | `baphysics_set_vertical_velocity` | `Physics::set_vertical_velocity` | `actors/player/movement/physics.rs` |
| `func_800F849C` | `func_8009BD18` | `Physics::set_scale` | `actors/player/movement/physics.rs` |
| `func_800F84D0` | `func_8009659C` | `PlayerCollision::floor_has` | `actors/player/collision/queries.rs` |
| `func_800F51F0` | `func_80093504` | `PlayerModel::to_world` | `actors/player/appearance/model.rs` |
| `func_800F554C` | `func_80092BDC` | `PlayerModel::scale` | `actors/player/appearance/model.rs` |
| `func_800F56D8` | `_bahold_entrypoint_5` | `Carry::held` | `actors/player/abilities/carry.rs` |
| `func_800F59D4` | `_bapackctrl_entrypoint_1` | `Players::pack_passenger` | `actors/player/appearance/backpack.rs` |
| `func_800F5BC4` | `func_80092B8C` | `PlayerModel::aim_offset` | `actors/player/appearance/model.rs` |
| `func_800F6690` | `func_80092EB0` | `PlayerModel::shown_in_own_view` | `actors/player/appearance/model.rs` |
| `func_800F8150` | `func_80093370` | `PlayerModel::set_offset_height` | `actors/player/appearance/model.rs` |
| `func_800F817C` | `func_8009337C` | `PlayerModel::set_shown_in_own_view` | `actors/player/appearance/model.rs` |
| `func_800F822C` | `_bahold_entrypoint_7` | `Carry::set_offsets` | `actors/player/abilities/carry.rs` |
| `func_800F8874` | `func_8009224C` | `PlayerModel::drawn` | `actors/player/appearance/model.rs` |
| `func_800F52B8` | `func_8008EF3C` | `attack_on` | `actors/player/abilities.rs` |
| `func_800F52E4` | `func_8008F4F0` | `touch_attack` | `actors/player/abilities.rs` |
| `func_800F6388` | `func_8008F788` | `item_word` | `actors/player/abilities.rs` |
| `func_800F63E0` | `func_8008F854` | `item_count` | `actors/player/abilities.rs` |
| `func_800F640C` | `func_8008F828` | `item_count` | `actors/player/abilities.rs` |
| `func_800F63B4` | `func_8008F7B4` | `use_held_item` | `actors/player/abilities.rs` |
| `func_800F81D4` | `_bafpctrl_entrypoint_12` | `FirstPerson::set_fixed_angles` | `actors/player/abilities/first_person.rs` |
| `func_800F838C` | `func_8008F748` | `move_to_prop` | `actors/player/abilities.rs` |
| `func_800F5378` | `baanim_getAnimCtrlPtr` | `PlayerAnimation::controller` | `actors/player/appearance/animation.rs` |
| `func_800F5378` | `baanim_getAnimCtrlPtr` | `PlayerAnimation::controller_mut` | `actors/player/appearance/animation.rs` |
| `func_800F586C` | `func_80098B5C` | `WorldBoundsCheck::corners` | `world/spatial/world_bounds.rs` |
| `func_800F4AF4` | `func_800A4DA4` | `force_camera` | `subsystems/camera/player_control.rs` |
| `func_800F4B20` | `func_800A4E30` | `clear_forced_camera` | `subsystems/camera/player_control.rs` |
| `func_800F5ECC` | `func_800A4C68` | `player_pane` | `subsystems/camera/player_control.rs` |
| `func_800F5EF8` | `func_800A4C88` | `player_camera` | `subsystems/camera/player_control.rs` |

### Fragments

`integration/mapping.toml` (`core2/1ECE0B0.c`: `rust_notes` extended, no status), `integration/deferred.toml` (one entry). No `lib_rs.txt`, no `types.toml`, no `deviations.md`.

### Gate

`gate_full.sh 3 --no-stamp` after the last edit: see the final report to the coordinator.
