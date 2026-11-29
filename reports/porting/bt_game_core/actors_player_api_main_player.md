# Port report: `actors::player` — plan `g1/api_main_player` (wave 4c step K0-a)

Worker w2. Status: **blocked, nothing ported** (4 functions of this step: `func_8008FD48`, `func_8008FE68`, `func_8008FF40`, `func_80090010`).

## Functions: cases, traps, mismatches, fix

None ported: every function is open.

## Deviations from the plan

None: no code written.

## C lookups

Each is the by-slot item with `main_player()`; the by-slot items read the player in the slot (transformation, position, rotation, yaw) through `world.player(slot)`.

## Glitch candidates and narrowed domains

None.

## Declarations added or missing

**Missing (exact):** A whole `Player<W>` / `Players<W>` cannot be constructed: `Player<W>` has 94 fields and no constructor, 65 of its block types lack `Default`, `FormData` has no `Default`, and `Players<W>` (20 fields) has none. No unit test and no oracle adapter can hold one. INTERFACE's `new_player` ("every block zeroed") is not declared in K0-D.

For this plan: Each is the by-slot item with `main_player()`; the by-slot items read the player in the slot (transformation, position, rotation, yaw) through `world.player(slot)`. Recommendation: a K0-D follow-up that adds `Default` to the 65 block types and `FormData` (or a `Player::blank(slot)` and `Players::blank()` for tests) plus a runner test world that holds a `Players`; then these functions are small (a lookup and one field).

## Deferred entries closed

None. The functions wait for the constructor.

## Gate and oracle runs

No adapter, no specification, no test for this plan: nothing to run. The step's gate covers the other plans (final answer).

## Wave 4c step K0-E

The four queries are ported in `actors/player/api/main_player.rs` over `PlayersState`; `main_player_rotation` reads the three angle blocks itself because `Player::rotation` (`func_800F3E84`) is not on main (deviation 1 of the step's report). Oracle specification `api_main_player.toml` (1612 cases, 0 mismatches). See `actors_player_k0e_4c.md`.

## Wave 4c rest

The rest of `core2/1E691A0.c` is ported in `actors/player/api/main_player.rs`: 88 of 88 functions are in the oracle (the 4 K0-E queries, 19 level-3 functions on `PlayersState` whose chain runs for real, 65 level-4 functions on `PartyWorld` plus the trait of the by-slot item; `PartyWorld::main_player()` is the stub of `func_800F54E4`). `func_800903F8` is in the TU but not in the plan's list; it is ported (`main_player_throw_from`) and `func_800903D0` calls it with `THROW_SPEED`/`THROW_FALL`. Specifications: `api_main_player_blocks.toml`, `_null.toml` (nullable roster), `_hold.toml` (overlay `bahold`), `_lock_target.toml`, `_world.toml` (65 rows, generated). Five unit tests in the module.

### Functions: cases, traps, mismatches

Last oracle run: 0 mismatches, 0 traps in all 88 rows.

| original | port | cases | traps | mismatches |
|---|---|---|---|---|
| `func_8008FD48` | `main_player_transformation` | 400 | 0 | 0 |
| `func_8008FE68` | `player_position` | 406 | 0 | 0 |
| `func_8008FF40` | `main_player_rotation` | 406 | 0 | 0 |
| `func_80090010` | `main_player_yaw` | 400 | 0 | 0 |
| `func_8008FD70` | `main_player_transformation_mask` | 500 | 0 | 0 |
| `func_8008FDC4` | `main_player_floor_flags` | 500 | 0 | 0 |
| `func_8008FEF0` | `main_player_pitch` | 500 | 0 | 0 |
| `func_8008FF18` | `main_player_control_lock` | 500 | 0 | 0 |
| `func_8008FFBC` | `main_player_velocity` | 510 | 0 | 0 |
| `func_80090080` | `main_player_take_talk_button` | 500 | 0 | 0 |
| `func_80090178` | `main_player_has_transformation_in` | 505 | 0 | 0 |
| `func_800901A4` | `main_player_false_query` | 500 | 0 | 0 |
| `func_80090220` | `main_player_has_interrupt_hook` | 500 | 0 | 0 |
| `func_80090248` | `main_player_stable` | 500 | 0 | 0 |
| `func_80090298` | `main_player_locked` | 500 | 0 | 0 |
| `func_800902BC` | `main_player_not_fully_invulnerable` | 500 | 0 | 0 |
| `func_80090624` | `main_player_set_state_timer` | 514 | 0 | 0 |
| `func_80090794` | `main_player_next_position` | 510 | 0 | 0 |
| `func_80090768` | `hand_over_to` | 510 | 0 | 0 |
| `func_8008FD98` | `main_player_state_timer` | 502 | 0 | 0 |
| `func_80090128` | `main_player_present` | 500 | 0 | 0 |
| `func_8008FDEC` | `held_item_marker` | 500 | 0 | 0 |
| `func_80090840` | `main_player_set_lock_target` | 510 | 0 | 0 |
| `func_8008F8B0` | `main_player_reset_drone_walk` | 500 | 0 | 0 |
| `func_8008F8D8` | `main_player_set_drone_byte_04` | 504 | 0 | 0 |
| `func_8008F904` | `main_player_set_drone_on_arrival` | 500 | 0 | 0 |
| `func_8008F938` | `main_player_set_drone_byte_05` | 504 | 0 | 0 |
| `func_8008F964` | `main_player_retarget_walk` | 500 | 0 | 0 |
| `func_8008F990` | `main_player_walk_to` | 510 | 0 | 0 |
| `func_8008F9C4` | `main_player_walk_to` | 510 | 0 | 0 |
| `func_8008F9F8` | `main_player_walk_to` | 510 | 0 | 0 |
| `func_8008FA2C` | `main_player_can_talk` | 516 | 0 | 0 |
| `func_8008FA60` | `main_player_can_talk_on_button` | 516 | 0 | 0 |
| `func_8008FA94` | `main_player_push_out_of_box` | 500 | 0 | 0 |
| `func_8008FAC8` | `main_player_push_out_of_centred_box` | 1500 | 0 | 0 |
| `func_8008FB10` | `main_player_push_out_of_cylinder` | 1500 | 0 | 0 |
| `func_8008FB94` | `main_player_change_health` | 504 | 0 | 0 |
| `func_8008FBC0` | `main_player_lose_health` | 500 | 0 | 0 |
| `func_8008FC50` | `main_player_gain_health` | 500 | 0 | 0 |
| `func_8008FBE0` | `show_health_display` | 504 | 0 | 0 |
| `func_8008FC00` | `main_player_health` | 500 | 0 | 0 |
| `func_8008FC28` | `main_player_max_health` | 500 | 0 | 0 |
| `func_8008FC70` | `set_main_player_health` | 504 | 0 | 0 |
| `func_8008FC9C` | `main_player_rest_and_lock` | 504 | 0 | 0 |
| `func_8008FCC8` | `main_player_attack_on` | 503 | 0 | 0 |
| `func_8008FCF4` | `main_player_touch_attack` | 500 | 0 | 0 |
| `func_8008FD20` | `main_player_animation` | 500 | 0 | 0 |
| `func_8008FE14` | `held_item` | 500 | 0 | 0 |
| `func_8008FEC8` | `main_player_walk_step` | 500 | 0 | 0 |
| `func_8008FF6C` | `main_player_movement_class` | 500 | 0 | 0 |
| `func_8008FF94` | `main_player_medium_class` | 500 | 0 | 0 |
| `func_8008FFE8` | `main_player_camera` | 500 | 0 | 0 |
| `func_800900A8` | `main_player_lock_jump_button` | 500 | 0 | 0 |
| `func_800900D0` | `main_player_use_held_item` | 504 | 0 | 0 |
| `func_800900FC` | `main_player_item_word` | 504 | 0 | 0 |
| `func_80090150` | `main_player_noticeable` | 500 | 0 | 0 |
| `func_800901CC` | `main_player_faces_away_from` | 510 | 0 | 0 |
| `func_80090200` | `player_count` | 500 | 0 | 0 |
| `func_80090270` | `main_player_busy` | 500 | 0 | 0 |
| `func_800902E4` | `offers_item` | 620 | 0 | 0 |
| `func_8009032C` | `main_player_learn_ability` | 504 | 0 | 0 |
| `func_80090358` | `main_player_drone_walk_sequence` | 500 | 0 | 0 |
| `func_8009039C` | `main_player_push` | 504 | 0 | 0 |
| `func_800903D0` | `main_player_throw_default` | 500 | 0 | 0 |
| `func_800903F8` | `main_player_throw_from` | 600 | 0 | 0 |
| `func_80090434` | `main_player_hit` | 504 | 0 | 0 |
| `func_80090460` | `main_player_hit` | 512 | 0 | 0 |
| `func_80090494` | `main_player_hit` | 504 | 0 | 0 |
| `func_800904C8` | `main_player_send_interrupt` | 504 | 0 | 0 |
| `func_800904F4` | `main_player_send_interrupt_from` | 512 | 0 | 0 |
| `func_80090528` | `main_player_send_interrupt_with_value` | 540 | 0 | 0 |
| `func_8009055C` | `main_player_send_interrupt_with_word` | 516 | 0 | 0 |
| `func_80090590` | `main_player_send_interrupt_at` | 504 | 0 | 0 |
| `func_800905C4` | `main_player_interrupt_48` | 512 | 0 | 0 |
| `func_800905F8` | `main_player_become_transformation` | 504 | 0 | 0 |
| `func_80090658` | `set_input_frozen` | 500 | 0 | 0 |
| `func_80090684` | `main_player_set_held` | 504 | 0 | 0 |
| `func_800906B0` | `main_player_place` | 500 | 0 | 0 |
| `func_800906DC` | `main_player_set_rotation` | 500 | 0 | 0 |
| `func_80090708` | `set_main_player_control_lock` | 504 | 0 | 0 |
| `func_80090734` | `main_player_set_control_lock_at` | 504 | 0 | 0 |
| `func_800907C0` | `main_player_move_to` | 500 | 0 | 0 |
| `func_800907EC` | `main_player_transform` | 504 | 0 | 0 |
| `func_80090818` | `main_player_held_item_ready` | 500 | 0 | 0 |
| `func_8009086C` | `main_player_set_model_banjo_alone` | 504 | 0 | 0 |
| `func_8008FB58` | `push_main_player_out_of_sphere` | 600 | 0 | 0 |
| `func_8008FE3C` | `main_player_hit_sphere` | 500 | 0 | 0 |
| `func_8008FE94` | `main_player_anchor` | 504 | 0 | 0 |

### Deviations from the plan

- `main_player_item_word` instead of the plan's `item_count` (the original returns the item word of the slot, not a count).
- `main_player_throw_default` returns `bool` (the trait's answer); the original is `void`.
- `main_player_hit` (three originals, one alias set): the original of `func_80090434` hits from nowhere with side 1 only; `HitSource::Unlocated { side }` with side other than 1 panics ("the original hits from nowhere with the side 1 only, not {side}").
- `BySlotWorld` has six methods (see below): the plan names three.
- `func_8008FB58` (`push_main_player_out_of_sphere`): the assembly passes the three argument words on unchanged (K&R), not a float read from `pos[0]`.
- `func_800905F8`: `AppearanceWorld::reload_model` is silent in the stub log; `set_transformation` logs `func_800905F8`'s by-slot callee.
- `func_80090840`: see narrowed domains (empty lock stack).

### C lookups

`func_800903F8`, `func_800F4F34`, `func_800F5704`, `func_800F7E64`, `func_800F7844`, `func_800F7200`, `func_800F739C`, `func_800F64A4`, `func_800F6634`, `func_800F6CC8`, `func_800F5310`, assembly of `func_8008FB58` (log: `out/lookups.log`).

### Glitch candidates and narrowed domains

- `func_80090840` (`main_player_set_lock_target`): with an empty control lock stack the original writes before the block; the port panics (`ControlLocks::set_target`: "control lock count 0 has no top request"); DEVIATIONS row added; the spec `_lock_target.toml` has a stack count of 1 or more and a non-NULL target.
- `main_player_set_control_lock_at`: non-NULL target only.
- Arrival hook word 0 or 1; camera and animation stub answers 0 or 1; marker words 0..255; `set_input_frozen` word 0 or 1.
- `main_player_hit`: side other than 1 (see above).

### Declarations added or missing

Added: `BySlotWorld` (in `main_player.rs`): `reset_drone_walk_of` (`func_800F497C`, owner 4c-3), `walk_step_of` (`func_800F58A0`, 4c-3), `set_held_of` (`func_800F8200`/`func_800F4524`, lifecycle, 4c-2), `held_item_of` (`func_800F5704`), `offers_item_of` (`func_800F7200`), `learn_ability_of` (`func_800F739C`): the last three belong to the rest of `g1/api_by_slot` (layer L8). Missing: none.

### Deferred entries closed

None (no deferred entry was needed).

### Gate and oracle runs

Gate: 1 full run (red: fmt of a unit test and a placeholder name in a panic message, both fixed) and the final one after the last edit. Oracle: 12 runs including the final verbose one.

### Helpers

`actors_player_api_main_player_blocks` (hand-written adapter of the level-3 functions) and `actors_player_api_main_player_world` (generated adapter of the level-4 functions): modules of the runner crate without SPEC/candidate of their own; the adapter `actors_player_api_main_player` routes to them.

### Mutation

Result: see the final report.
