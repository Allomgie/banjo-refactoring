# Plan: bt_game::actors::player::api, by slot (from core2/1ECE0B0.c (177 functions), decomp dd255b2)

Progress note and the group's open questions: `party_roster.md`.

## 1. Summary

What the rest of the game asks of a player by its slot: about 200 small functions of
`1ECE0B0.c` that look the player up and call one function of a block or another module of the
player, and 78 that add a test, a literal or a computation. Under R-facade (4c §5.1, Q-4c-2)
the 99 pure wrappers merge with their callees (the callee's item carries the wrapper's
`doc(alias)`; no body of group 1). The 78 others are group 1's: level 3 where they read the
player only, level 4 otherwise, each reached from outside the player through `PlayerWorld`.

## 2. Contract (C1…)

Rows by family; every function of the family has the row's columns.

| Id | Originals (callers) | Reads / writes | Calls (in order) | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | the 99 pure wrappers (§5.1) | the slot | the callee with the player | the slot outside -1..8 (beside the array); `NONE` (-1) reads the word before the roster as the oracle does, an empty slot (P1-21, `party_roster.md` C8) | further arguments in registers (K&R) passed on; results of `void` wrappers handed through (D, Q-4c1-9) | none | slots in use and `NONE` from `main_player()` (Q-4c1-3, P1-21) | – | – |
| C2 | `func_800F48BC` (4: hag1, conveyor, …) | – | `next_position`, frame time (`EngineWorld`), `vec3::scale_into`, `add_assign`, `move_to` | none | – | float ops, order as the original | velocity any float | – | – |
| C3 | `func_800F4B4C`, `4BE4`, `64DC`, `67EC`, `6E00`, `711C`, `68B8`, `6EAC`, `7180`, `6590`, `6C88`, `6DA0`, `6E40`, `7018`, `70BC`, `66F0`, `6AA4`, `6C1C`, `6720` | r state, state table | `StateMachine::current_has`, `current_is`, `current`, `class`, drone mode, interrupt hook | none | 64DC, 67EC, 6E00, 70BC: `void` in the C, the callee's result handed through (D) | none | slots in use | the state table (ROM content) | – |
| C4 | `func_800F4C24`, `6774`, `682C`, `6CC8`, `6D50`, `6F00`, `651C`, `6A38`, `6968`, `69E8`, `6B40`, `6B94`, `72DC` | r several blocks, party | the tests in the C's order, each ending the evaluation (short-circuit as the original) | none | 4C24, 6774, 682C, 6B40: `is_locked` / `has_flag_17` called without the slot (K&R, D: the porter passes the slot the register holds, the caller's) | none | slots in use; 6968, 69E8: through `chbanjoctrl`'s condition pointer (main player) | – | – |
| C5 | `func_800F4D18`, `4D74`, `4E5C`, `4EC8`, `4F34` (many) | – | box or point built (`vec3::set`), `size_factor`, the push of `subsystems::collision` | none | – | `size × 1000.0` float | any floats | – | – |
| C6 | `func_800F5268` | first person | `FirstPerson::mode` | none | – | none | – | – | the constant test, reproduced with a DEVIATIONS G row (Q-4c1-2, P1-23) |
| C7 | `func_800F543C`, `64A4`, `549C`, `5704`, `5754`, `57C0`, `581C`, `5950`, `5AD0`, `5B64`, `5BF0`, `5C44`, `5DC8`, `5E7C`, `6604`, `6634`, `690C`, `70EC`, `7150`, `7058` | blocks | as named in §5.2 | 549C: none (tests NULL); 5704: the held actor through `Actors::of_marker` | 543C: the shift wraps (`1 << (t - 1)` as `u32`, id 0 gives bit 31); 5704, 5754: the bit fields as the original's shifts | 543C: **shift by a wrapped count** (`wrapping_shl`) | ids as stored | – | 5E7C: `Position::y` called without the player (D) |
| C8 | `func_800F5A58` (no caller in the game) | – | `player_position_of` | **three float→int conversions with a store after each** | – | `truncate_to_i32` | positions any float | out-parameter array | – |
| C9 | `func_800F5FA8`, `5FE0`, `6018`, `7F98`, `8004`, `8088`, `80E4` | buttons, stick, egg selection | `Buttons::set_lock` (button, lock), the stick's freeze, `bakey`'s and `bastick`'s tests, `EggSelection` mask | none | 7F98: the argument only tested (O1) | none | literals | – | 5FA8, 5FE0 return 1 |
| C10 | `func_800F6438`, `6640`, `7364` | slot, model | `Players::present`; `model_shown`, control mask; 7364: the word +0x84 cleared | none (NULL tested) | – | none | **6438, 7364 test the slot's pointer**: empty slots are in the domain | – | – |
| C11 | `func_800F6DE0`, `739C`, `7E64`, `7E9C`, `8358`, `8444`, `7200`, `7270` | – | `_bsbabykaz_entrypoint_14` (no arguments in the C; the position passed through the register, P2-01); `learn_ability_announced(ability, 1)`; `set_transformation`, `reload_model`; `enter_spline_mode` if nonzero; `set_duo_state(3)`; `Pitch`/`Yaw`/`Roll::set_ideal`; `within`, `hand_item`; `at_height_of`, then 7200 | none | 739C: `param \| 0` (the argument as it comes) | none | literals and the callers' values | – | 6DE0: no player (D) |

Exceptions: **C8 is the unit's O6 exception** (D9): a conversion that can stop lies between the
three stores, so the Rust item writes `out: &mut [i32; 3]` element by element. O9 case: a
position whose `y` is NaN (or ≥ 2³¹) stops after `out[0]` is stored. No O7 exception.

## 3. State (T…)

No state of its own: every function reads or writes blocks of a player (their owners' types)
or the roster. The state table and the egg lists are ROM content (4c-3, 4c-6).

## 4. Types (T…)

None new. `TransformationMask` (4c T3) for C7's 543C; `ControllerButton` for C9's literals
(the button numbers 8 and 9 map to 4c-2's names).

## 5. Functions (F…)

### 5.1 The pure wrappers (R-facade: merged with the callee; the callee's owner adds the alias)

| Owner of the item | Wrapper → callee item (the original wrapper is the alias) |
|---|---|
| 4c-2 input, vitals, lifecycle | `4924`→`change_health`; `4950`→`_baattach_entrypoint_2` (no C: assembly); `4F98`→`_baattach_entrypoint_5` (no C); `4B8C`→`can_talk`; `4BB8`→`can_talk_on_button`; `5410`→`CommonState::transformation`; `54F0`→`controller_of`; `551C`→`extent`; `5578`→`health`; `55A4`→`max_health`; `58F8`, `5924`→the common bytes +0x54, +0x55; `5A00`→`player_position_of`; `5A2C`→`anchor_position`; `5B38`→`Player::rotation`; `5C94`→`movement_class`; `5D18`→`medium_class`; `5D44`→the common vector +0x18; `5D9C`→`Player::next_position`; `5CC0`, `5CEC`→`Stick::angle`, `distance`; `6478`→`is_noticeable`; `66BC`→`faces_away_from`; `6C5C`→`Player::is_stable`; `6D24`→`Player::is_locked`; `6E80`→the common byte +0x3C; `7620`→`rumble`; `71D4`→`Player::water_byte_1`; `81A8`→`set_health`; `8200`→`Player::set_held`; `8268`→`CommonState::set_bytes_54`; `8294`→`place`; `82D4`→`set_control_lock`; `8300`→`set_control_lock_at`; `832C`→`set_rotation`; `83B8`→`hand_over_to`; `8418`→`move_to` |
| 4c-3 state machine | `497C`→`Drone::reset_walk`; `49A8`, `4A00`→`Drone::set_byte_04`, `set_byte_05`; `49D4`→the arrival hook's setter; `4A2C`→`retarget_walk`; `4A58`, `4A8C`, `4AC0`→`walk_to`; `5B0C`→`ControlLocks::top`; `5F50`→`Yaw::ideal`; `693C`→`Player::in_first_person_class`; `7ECC`→`StateTimers::set`; `8804`→`ControlLocks::set_target`; `4CC0`, `4CEC`→`ControlMaskStack::pop`, `push` |
| 4c-4 movement, collision | `53A4`→`player_marker`; `5470`→`ClimbTarget::bottom`; `55D0`→`standing_on`; `55FC`→`floor_flags`; `5628`→`floor_height`; `5654`, `5E24`→`water_flags` (no caller in the game); `5680`→`floor_normal`; `56AC`→`surface_kind`; `5794`→`hit_sphere`; `57F0`→`first_hit_sphere`; `58CC`→`displacement`; `5AE0`→`Pitch::get`; `5D70`→`Physics::velocity`; `5E50`→`PlayerCollision::water_triangle` (the facade `water_triangle_of(slot) -> CollisionTriangle`, P2-81: it returns the triangle, not a height); `5F24`→`yaw_get`; `5F7C`→`Position::y`; `7F00`, `7F50`→`ClimbTarget::offer` forms; `83E4`→`set_vertical_velocity`; `849C`→`Physics::set_scale`; `84D0`→`floor_has` (no caller in the game) |
| 4c-5 appearance, effects | `51F0`→`func_80093504`'s item; `554C`→`PlayerModel::scale`; `56D8`→`Carry::held`; `59D4`→`_bapackctrl_entrypoint_1` (no C); `5BC4`→`PlayerModel::aim_offset`; `6690`→`PlayerModel::shown_in_own_view`; `8150`, `817C`→`PlayerModel::set_banjo_alone`, `set_shown_in_own_view` (the bytes +0x17, +0x18); `822C`→`Carry::set_offsets`; `8874`→`PlayerModel::drawn` (4c-5's names, P2-72) |
| 4c-6 abilities | `52B8`→`attack_on`; `52E4`→`touch_attack`; `6388`, `63E0`, `640C`→`item_word`, `show_item`, `item_count` (`func_8008F788`, `F854`, `F828`; no player: the item id only); `63B4`→`use_held_item` (`func_8008F7B4`; P2-74); `81D4`→`FirstPerson::set_fixed_angles` (P2-76); `838C`→`move_to_prop` (`func_8008F748`) |
| 4a, 4b, 4d | `5378`→`baanim_getAnimCtrlPtr` (4a-1's controller); `586C`→the world-bounds block's two points (4b); `4AF4`, `4B20`, `5ECC`, `5EF8`→`force_camera`, `clear_forced_camera`, `player_pane`, `player_camera` (4b-3); `58A0`→`_bswalk_entrypoint_0` (4d) |

(The rows list 99 wrappers: the 124 by-slot rows of 4c's facade table without the 25 of
Q-4c1-1.) The `PlayerWorld` methods that stand for these merges where
a caller sits outside the player: 4c's 63, plus `detach_player`, `reset_drone_walk`,
`push_control_mask`, `pop_control_mask`, `floor_flags_of`, `floor_height_of`, `rotation_of`,
`velocity_of`, `next_position_of`, `height_of`, `set_state_timer`, `set_vertical_velocity`,
`set_physics_scale`, `set_lock_target`, and, named after their owners' items (2026-11-18):
`model_scale_of`, `set_model_banjo_alone`, `set_model_shown_in_own_view` (4c-5, P2-72),
`set_fixed_angles_of` (4c-6, P2-76), `item_word`, `show_item`, `item_count`, `move_to_prop`
(4c-6's F14, F16, F15, F13), `water_triangle_of` (P2-81) and `use_held_item` (P2-74). By the
same rule, with names (P) until the owner fixes them (Q-4c1-4, accepted as (P), P2-78):
`set_drone_byte_04`, `set_drone_byte_05`, `set_drone_on_arrival`, `animation_of`,
`bounds_points_of`, `common_vector_of`, `common_byte_3c_of`, `in_first_person_class_of`,
`water_byte_of`, `offer_climb`, `offer_climb_at` and `set_carry_offsets`. All of them are declared in
`src/decl.rs` (`PlayerWorld`) with the callee's signature plus the slot. Trait methods carry no
`doc(alias)` (planner brief §5.3); the wrapper's alias belongs on the callee's item.
`AnimControllerRef` is a stand-in for 4a-1's controller handle.

### 5.2 Group 1's items (78)

| Id | Original(s) | Rust item (`PlayerWorld` method; the world function has the same name) | Lvl | Row | |
|---|---|---|---|---|---|
| F1 | `func_800F48BC` | `advance_by_velocity(player, &velocity)` | 4 | C2 | fixed |
| F2 | `4B4C`, `4BE4` | `state_lacks_trait_200000`, `state_lacks_trait_20000` | 3 | C3 | fixed |
| F3 | `4C24` | `can_use_current` (P) | 4 | C4 | preferred |
| F4 | `4D18`, `4D74`, `4E5C`, `4EC8`, `4F34` | `push_out_of_box(&min, &max)`, `push_out_of_centred_box`, `push_out_of_turned_box(&position, &rotation, &min, &max)` (P2-47: the forms of 4d `l9/deflect.md`; it calls 4b's `push_player_out_of_turned_box`), `push_out_of_cylinder`, `push_out_of_sphere`; the pushes of `subsystems::collision` are 4b-2's items, these methods call them (P2-39) | 4 | C5 | fixed |
| F5 | `5268` | `first_person_view -> i32` | 3 | C6 | fixed |
| F6 | `543C`, `64A4` | `transformation_mask_of`; `has_transformation_in` | 3 | C7 | fixed |
| F7 | `549C`, `5704`, `5754`, `57C0`, `581C`, `5950` | `state_timer_of` (empty slot: 0.0), `held_item_id_of`, `held_kind`, `hit_sphere_count`, `floor_contact`, `extent_bounds_of -> (top, bottom, radius)` (O6: returned) | 3/4 | C7 | fixed |
| F8 | `5A58` | `whole_position_of(player, out: &mut [i32; 3])` (O6 exception D9, O9 case §2) | 4 | C8 | fixed |
| F9 | `5AD0`, `6634` | `sphere_reach_factor -> f32` (4.0), `false_query -> bool` (both (P), no caller in the game) | 3 | C7 | preferred |
| F10 | `5B64`, `5BF0`, `5C44`, `5DC8`, `5E7C` | `collision_point`, `add_aim_offset` (O6: the point is the caller's in-out, 4c fixed), `snowball_size_of`, `ideal_rotation_of`, `surface_height_of` | 3/4 | C7 | fixed |
| F11 | `5FA8`, `5FE0`, `6018` | `take_talk_button`, `cancel_talk`, `lock_jump_button` (P: button 8) | 3 | C9 | fixed |
| F12 | `6438`, `6640`, `7364` | `is_present`; `is_drawn`; `clear_model_word_84` (P) | 3 | C10 | fixed |
| F13 | `64DC`, `67EC`, `6E00`, `70BC` | `in_state_traits_400000`, `in_state_traits_200`, `in_state_traits_100000`, `in_class_e` (each returns the test, D) | 3 | C3 | fixed |
| F14 | `651C`, `6A38`, `6968`, `69E8`, `6F00` | `stands_still`, `swimming_at_surface`, `high_above_water`, `stable_on_water_floor`, `resting_for_sub_game` (P) | 3/4 | C4 | preferred |
| F15 | `6590`, `6C88`, `6DA0`, `6E40`, `7018` | `in_class_a`, `in_class_2`, `in_class_12`, `in_class_13`, `in_class_8` (P: 4c-3 names the classes) | 3 | C3 | preferred |
| F16 | `6604`, `66F0`, `6AA4`, `690C`, `70EC`, `7150`, `7058` | `is_coughing`, `in_state_6f`, `in_climb_state`, `has_flag_17`, `not_fully_invulnerable`, `has_egg_kind_7`, `shoes_worn -> i32` | 3 | C3, C7 | preferred |
| F17 | `6720`, `6C1C`, `68B8`, `6EAC`, `7180`, `711C` | `in_first_person_family`, `state_has_interrupt_hook`, `is_walking_as_drone`, `drone_mode_is_9`, `drone_mode_is_e`, `is_not_drone` | 3 | C3 | fixed |
| F18 | `6774`, `682C`, `6CC8`, `6D50`, `6B40`, `6B94`, `72DC` | `can_interact`, `can_be_interrupted`, `is_busy`, `locked_and_shrugging`, `looks_in_first_person`, `strong_snowball`, `on_floor_or_flag_26` | 3/4 | C4 | fixed |
| F19 | `6DE0`, `739C`, `7E64`, `7E9C`, `8358`, `8444` | `clockwork_fits_at(&position) -> bool` (4d's `clockwork_fits_at`; the position the K&R call leaves in the register is a parameter, P2-01; the name for 4c-6's eggs, P4-09), `learn_ability(ability)`, `become_transformation`, `enter_spline_camera`, `let_duo_rejoin` (`PartyWorld`), `set_ideal_rotation` | 4 | C11 | fixed |
| F20 | `7200`, `7270` | `offers_item_of(player, …)` (4c's `offers_item` is its main-player form), `offers_item_at_height` | 4 | C11 | fixed |
| F21 | `7F98`, `8004`, `8088`, `80E4` | `set_input_frozen_of(player, bool)`, `input_frozen`, `input_fully_locked` (P), `set_egg_block` | 3 | C9 | fixed |

Level 3 items are `impl<W> Player<W>` or free functions bound by `PlayersState` (taking
`&W` when they only read); the `PlayerWorld` method of each delegates. Level 4 items are world
functions bound by the traits of their "Calls". Declarations: `workers/p4c/g1/src/decl.rs`. The
78 items are in `mod by_slot`, each with its `#[doc(alias)]`. Level 3 items are free functions
`fn f<W: PlayersState>(world: &W, player, …)`, or `&mut W` for the setters. Level 4 items use
the bundle `GroupBounds`, which the porter narrows to the row's traits. The `PlayerWorld` method
of each item that has an outside caller is declared without an alias. Two methods were added in
this pass: `state_has_interrupt_hook` and `set_input_frozen_of`. F13's four methods now return
`bool`, as the row says.

## 6. The cut

- **Files:** `api.rs` (root, `PlayerWorld`'s doc), `api/state.rs` (C3, F2, F13, F15–F17),
  `api/queries.rs` (C4, C7, C10: the composite tests), `api/actions.rs` (C2, C5, C9, C11).
- No function over 30 lines; no helper beyond the push family's shared "size factor × 1000"
  (one line each: inline, O7 trivially kept).

## 7. Idioms

- C4: the chains of tests keep the original's order and short-circuit; each is one boolean
  expression, not nested `if`s.
- C7 543C: the mask is a wrapping shift (id 0 gives bit 31), not `checked_shl`.

## 8. Names (N…)

The method names of §5.2; (P) where they carry a number of a class, trait, flag, drone mode or
button (Q-4c1-4). By-slot = "of" suffix (`yaw_of`); main player = `main_player_` prefix
(`api_main_player.md`).

## 9. For the specification and the adapter

- State: `D_80135490` (players as objects, I17), the party bytes for 6CC8.
- O1/O2 specials: `FirstPerson::mode` 1..4 (C6); drone modes 0..0x10 (C3); classes and
  states around the tested values (0x6E, 0x6F, 0x70; the climb states and their neighbours).
- C8: positions with NaN, ±2³¹ in each element (the stop case).
- C11 7200: radius negative, 0, positive; the `within` band.
- C1: one spec per owner group with the wrappers' aliases (the callees as stubs).

## 10. Considered and rejected

- One `PlayerWorld` method for all main-player forms (a `main()` slot argument): changes the
  stub logs (Q-4c1-6).
- Returning the three integers of C8: a stop point between the stores (O6, D9).
- Merging `func_800F6604` with `Cough::state` as 4c's facade list says: it compares (Q-4c1-1).
- `push_out_of_box_from(centre, three floats)` (P) for `func_800F4E5C`: replaced by
  `push_out_of_turned_box` with four references (P2-47, Q-4dL9-20).
- `clockwork_kazooie_step()` without a parameter for `func_800F6DE0`: replaced by
  `clockwork_fits_at(&position)` (P4-09, P2-01).

## 11. Open questions and demands

Q-4c1-1, -2, -3, -4, -6, -9, -10 (`party_roster.md`; all answered 2026-11-18).

**Names for 4c-6 (2026-11-18, P4-09, P4-08):** Q-4c6-21: `func_800F6DE0` is
`clockwork_fits_at` (F19), `func_800F8088` is `input_fully_locked` (P) (F21). Q-4c6-20:
`func_800F551C` is merged into `extent` (§5.1), `func_800F6CC8` is `is_busy` (F18),
`func_800F693C` is `in_first_person_class_of` (P) (§5.1), `func_800F690C` is `has_flag_17` (P)
(F16). Q-4c6-23 (`api_main_player.md`): `func_8008FCC8` is `main_player_attack_on`,
`func_800905C4` is `main_player_interrupt_48`, `func_80090010` is `main_player_yaw`.

**Demands on this round's groups:**
- **4c-2:** carry the aliases of §5.1's 4c-2 row; name the common state's bytes +0x3C, +0x54,
  +0x55 and the vector +0x18 (proposed: `byte_3c` (P), `pushable`, `pushes_others`,
  `spawn_point`?); the two functions without C of `ba/attach` (`detach_player` proposed for
  `_2`). Signatures as the wrappers: `(player) -> value`.
- **4c-4:** aliases of its row; `ClimbTarget::offer`'s two forms' names.
- **4c-5:** aliases; names of `func_80093528`, `func_80093584` (used by `prepare_player_models`,
  `finish_player_models`), `func_80092AA4` (word +0x84), `func_80093370`, `func_8009337C`
  (bytes +0x17, +0x18) and the sort `_bainvisible_entrypoint_9` as
  `sort_by_distance(slots: &mut [PlayerSlot], from: …)` for `draw_players_last`.
- **4c-6:** aliases; names of `func_8008F748`, `F788`, `F828`, `F854`, `func_800947EC`.

## 12. Checks

- [x] All 177 functions read and listed once (99 in §5.1, 78 in §5.2). [x] Stop points: C1,
  C8. [x] Wraps: C2, C5, C7, C8. [x] O6 exception with its O9 case. [x] Declarations compile:
  all 78 items with aliases and all `PlayerWorld` methods of §5.1 and §5.2.
- [ ] Not checked: the other groups' final item names (written at the same time).
