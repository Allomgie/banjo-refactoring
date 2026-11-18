# Plan: bt_game::actors::player::api, the main player (from core2/1E691A0.c, decomp dd255b2)

Progress note and the group's open questions: `party_roster.md`.

## 1. Summary

89 functions that ask or tell the main player something: 81 call one by-slot function of
`1ECE0B0.c` (or of `state_machine`) with `main_player()`; 8 add a literal, a conversion or a
sequence. Under R-facade (Q-4c-2) each is a function of `player::api` with its callee's
signature less the slot: level 3 where the by-slot item is level 1 to 3, level 4 otherwise.
Each with a caller outside the player has a provided `PlayerWorld` method of the same name
(Q-4c1-6), whose body is the function.

## 2. Contract (C1…)

| Id | Originals (callers) | Reads / writes | Calls (in order) | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | the 81 wrappers (§5) | – | `main_player`, the by-slot item | as the by-slot item; `main_player()` may be `NONE` before the first player: no panic, the by-slot item reads the word before the roster as the oracle does (Q-4c1-3, P1-21) | `void` wrappers hand the result through; K&R arguments in registers (D) | none | as the by-slot item | – | – |
| C2 | `func_8008FBC0`, `8008FC50` (vitals) | – | `main_player_change_health(-1)`, `(1)` | as C1 | – | none | – | – | – |
| C3 | `func_8008FBE0` (honey B, Jamjars, honeycomb, timers) | – | `UiWorld::set_health_display(value)` (4b-4), no player | none | the argument as it comes | none | literals | – | – |
| C4 | `func_80090038` (the table `D_8011B680` of `core2/1EAEB40.c`) | the marker's halfword +0x1A | `vec3::short_to_float`, `send_interrupt_at(slot of the marker, 0x58, &position)` | none | the slot: bits 15 to 5 of the halfword (4b's `Marker::player`) | none | through the table's pointer: any marker of the table's users | ShortVec3 pointee | – |
| C5 | `func_80090200` (music) | – | `player_count` | none | – | none | – | – | – |
| C6 | `func_80090298` (chompa) | – | `main_player_control_lock` | none | – | none | – | – | – |
| C7 | `func_80090358` (big fish, `goto`) | – | `main_player_reset_drone_walk`, `main_player_set_drone_on_arrival(p2, p3)`, `main_player_walk_to(p0, p1)` (the third pace) | none | – | none | – | – | – |
| C8 | `func_800903D0` (4: silo, races) | – | `main_player_throw_from` with two literal floats | none | – | none | – | – | the fourth argument of `func_800903F8`'s K&R call (D) |

No O6/O7/O9 exception.

## 3. State (T…)

None.

## 4. Types (T…)

None new.

## 5. Functions (F…)

All [fixed] (R-facade). `main_player_` prefix unless 4c named the method; "–": no caller in
the game (decomp dd255b2); "T": a caller outside the player, so a `PlayerWorld` method.

| Originals | Rust item (by-slot item called) |
|---|---|
| `func_8008F8B0` T, `8008F8D8` T, `8008F904` T, `8008F938` T, `8008F964` T | `main_player_reset_drone_walk`, `_set_drone_byte_04` (P), `_set_drone_on_arrival`, `_set_drone_byte_05` (P), `_retarget_walk` |
| `func_8008F990` T + `8008F9C4` T + `8008F9F8` T | `main_player_walk_to(&target, pace)` (merged: 4c-3's `walk_to`, three aliases) |
| `func_8008FA2C` T, `8008FA60` T | `main_player_can_talk`, `_can_talk_on_button` |
| `func_8008FA94` T, `8008FAC8` T, `8008FB10` T, `8008FB58` T | `main_player_push_out_of_box`, `_push_out_of_centred_box`, `_push_out_of_cylinder`, `push_main_player_out_of_sphere` |
| `func_8008FB94`, `8008FBC0`, `8008FC50` T | `main_player_change_health(delta)`, `main_player_lose_health`, `main_player_gain_health` |
| `func_8008FBE0` T | `show_health_display(value)` (C3) |
| `func_8008FC00` T, `8008FC28` T, `8008FC70` T | `main_player_health`, `_max_health`, `set_main_player_health` |
| `func_8008FC9C` T, `8008FCC8` T, `8008FCF4` T, `8008FD20` T | `main_player_rest_and_lock`, `_attack_on`, `_touch_attack`, `_animation` (P) |
| `func_8008FD48` T, `8008FD70` T, `8008FD98` –, `8008FDC4` T | `main_player_transformation`, `_transformation_mask`, `_state_timer`, `_floor_flags` |
| `func_8008FDEC` T, `8008FE14` T, `8008FE3C` T, `8008FE68` T, `8008FE94` T | `held_item_marker`, `held_item`, `main_player_hit_sphere`, `player_position`, `main_player_anchor` |
| `func_8008FEC8` –, `8008FEF0` T, `8008FF18` T, `8008FF40` T | `main_player_walk_step` (P), `_pitch`, `_control_lock`, `_rotation` |
| `func_8008FF6C` T, `8008FF94` T, `8008FFBC` T, `8008FFE8` T | `main_player_movement_class`, `_medium_class`, `_velocity`, `main_player_camera` |
| `func_80090010` T, `80090080` T, `800900A8` –, `800900D0` T, `800900FC` – | `main_player_yaw`, `_take_talk_button`, `_lock_jump_button`, `_use_held_item` (P2-74), `_item_count` (4c-6's `item_count`) |
| `func_80090128` T, `80090150` T, `80090178` T, `800901A4` –, `800901CC` T | `main_player_present`, `main_player_noticeable`, `main_player_has_transformation_in`, `_false_query` (P), `_faces_away_from` |
| `func_80090220` –, `80090248` T, `80090270` T, `800902BC` – | `main_player_has_interrupt_hook`, `_stable`, `_busy`, `_not_fully_invulnerable` |
| `func_800902E4` T, `8009032C` T | `offers_item`, `main_player_learn_ability(ability)` |
| `func_8009039C` –, `800903F8` | `main_player_push(kind, from)`, `main_player_throw_from(&point, speed, fall)` (K&R: the fourth argument, D) |
| `func_80090434` T + `80090460` T + `80090494` T | `main_player_hit(kind, from)` (merged: 4c-3's `hit`, three aliases) |
| `func_800904C8` T, `800904F4` T, `80090528` –, `8009055C` T, `80090590` T, `800905C4` | `main_player_send_interrupt`, `_send_interrupt_from`, `_send_interrupt_with_value`, `_send_interrupt_with_word`, `_send_interrupt_at`, `_interrupt_48` |
| `func_800905F8` –, `80090624` –, `80090658` T, `80090684` T | `main_player_become_transformation`, `_set_state_timer`, `set_input_frozen`, `main_player_set_held` |
| `func_800906B0` T, `800906DC` T, `80090708` T, `80090734` T, `80090768` T | `main_player_place`, `_set_rotation`, `set_main_player_control_lock`, `main_player_set_control_lock_at`, `hand_over_to` |
| `func_80090794` T, `800907C0` T, `800907EC` T, `80090818` T, `80090840` T, `8009086C` T | `main_player_next_position`, `_move_to`, `_transform`, `held_item_ready`, `_set_lock_target`, `_set_model_banjo_alone` (4c-5's `set_banjo_alone`, P2-72) |
| `func_80090038` T, `80090200` T, `80090298` T, `80090358` T, `800903D0` T | `interrupt_58_at(&ShortVec3, marker)`, `player_count` (`PartyWorld`), `main_player_locked`, `drone_walk_sequence(&target, pace, hook, argument)`, `main_player_throw_default` (P) |

Declared (compiled), in `workers/p4c/g1/src/decl.rs`:
- **`mod main_player`:** all 85 items under the full names of the table, each with its
  `#[doc(alias)]` (89 originals; `main_player_walk_to` and `main_player_hit` carry three each).
  Level 3 items are bound by `PlayersState`. Level 4 items use `GroupBounds`, which the porter
  narrows.
- **`PlayerWorld`:** a method for every "T" function, without an alias (planner brief §5.3).
  These are 4c's methods plus the group's additions.
- **Signatures:** each one is the callee's signature less the slot.
  `main_player_use_held_item(item)` calls 4c-6's `use_held_item` (`func_8008F7B4`, P2-74; the
  item passed through the K&R call, D).
  `main_player_throw_from(&point, speed, fall)` leaves the fourth argument to the porter (C8).
- **Rename:** `func_800903D0`'s method was misnamed `main_player_throw_from` in the first pass.
  It is now `main_player_throw_default`.

## 6. The cut

One file `api/main_player.rs`; every function is one line of logic. No helper.

## 7. Idioms

C1: `let player = world.main_player();` then the by-slot item; nothing between (the stub log
of the original has the main-player look-up first).

## 8. Names (N…)

`main_player_<by-slot name less "_of">`; 4c's names where it fixed them.

## 9. For the specification and the adapter

- One spec for the module: the by-slot items as stubs, `main_player` as a stub returning
  `random` slots in 0..8 and -1 (Q-4c1-3, P1-21: the -1 slot is in the specification; the
  by-slot item reads the word before the roster, an empty slot, `party_roster.md` C8).
- C4: the halfword's bits 15..5 across 0..7 and beyond 7 (the beside-the-array case).

## 10. Considered and rejected

- One method `with_main_player(f)`: a closure across the trait boundary, and the stub logs
  of the callers change (Q-4c1-6).
- `main_player_release_item(item, second_way)`: replaced by `main_player_use_held_item(item)`
  (P2-74). `main_player_set_model_byte_17`, `main_player_item_step_f828` (P): replaced by
  the owners' names (P2-72, 4c-6's F15).
- The -1 cases of the non-testing callees as panic cases: overturned by P1-21.

## 11. Open questions

Q-4c1-3, -4, -6, -9, -10 (`party_roster.md`).

## 12. Checks

- [x] All 89 functions read and listed once. [x] Stop points, wraps ("none" checked).
- [x] Declarations compile: all 85 items with their 89 aliases, and every "T" method. [ ] Not checked: the fourth argument
  of `func_800903F8`'s call at each call site (the porter reads it from the assembly).
