# Plan: `world::environments::terrydactyland::terry_eggs` (from `ch/terryegg.c`; decomp `dd255b2`)

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

Group 5d-4; conventions in `jiggywiggy_temple.md` §0. The taxi pack is
4c g6's (`taxi_pack.md` F1–F20); the passengers' form as 5c-2/5c-4
(`passenger_handlers`, `taxi_event`).

## 1. Summary

Terry's four eggs in Terrydactyland (egg n = variant 0x32..0x35).

- **Egg** (0x3D6): a taxi-pack passenger (slot variant − 0x2B). Picked
  up (`TOUCHED`), flown in the pack, dropped at a drop-off zone of map
  0x113 near its nest point, or brought back; delivered at Terry's nest
  it says one of two lines (the last egg or not), counts itself into the
  4-bit counter 0x361 or sets its flag 0x143 + variant and the taxi
  state, starts a pod shot along its path; makes rock and cry sounds.
- **Hatchling** (0x3AA): the egg at the nest that hatches when its egg
  is the next (counter 0x361) or in cutscene 0x33: palette fade, crack,
  burst (the exploder), then the baby; talks (0x180B/0x180C) while Terry
  is not beaten (0xE5); hands the player a throw on `HATCH_STEP`.
- **Nest point** (0x3D7): a marker on the nest's props: deleted unless
  its egg's flag is set; scales by the count.

## 2. Contract (ids C)

| Id | Original | Reads / writes | Calls, in order | Stops, raw | Domain | Adapter |
|---|---|---|---|---|---|---|
| C1 | `chterryegg_entrypoint_0` (F1) | – | the passenger table: place hook F17, drop-off hook F19, the four egg shot bytes | – | – | R-hook: `passenger_handlers` (5c-4's form); the bytes ROM |
| C2–C4 | `_1`, `_2`, `_3` (F2–F4) | – | – | – | – | descriptors (§0 above) |
| C5 | `80800030` (F5) | position, rotation, scale | flag 0x143 + variant or F26 → `mark_for_deletion`; else `find_path_at_node_prop(0x357, position)`, `sync_marker_rotation`, F16(4.0) | – | – | – |
| C6 | `808000A8` (F6, update) | state, timer, local word 4, block 1 | 1, 5: `player_holding(marker)` → `send_interrupt_from(p, 0x53, marker)`. 3: `frame_flag` and `step_timer_or_expire(timer)` → `start_palette_fade(0x7BE, 2.5)` [the float's bits, K&R], `play_animation(4)`, timer 2.5. 4: `step_timer_or_expire` → `play_animation(5)`, `set_kit_paused(false)`; alpha := `remap_clamped(timer, 0, 2.5, 0, 255)`. 6: F24; `has_passed(0.3)` → `explode(actor, position, 8)`, `play_animation(7)`. Last `update_palette` | – | states | – |
| C7 | `8080023C` (F7, message) | state, timer, local 4 | `HATCH_STEP`: point := position + xz(yaw − 40, 150); `throw_from(main, point)`; `set_control_lock_at(main, 2, position)`; `play_animation(6)`; partner → `play_animation(2)`, F16(F27(partner, true)). `TALK_QUERY`: t := 0xE5 clear; argument and t → `say(marker, 0x180B or 0x180C by replace_progress_flag(0x39, true), 14/15, None, 0x57)`, `play_animation(2)`; reply t. `DIALOG_ENDED` → `play_animation(1)`. `EXPLODED` (4d L5's, the exploder's report; APPLY_ROUND2 D2): target := the actor of the marker the reply register names (the exploder, D2); exploder speed 600..800, radius 10, section 1 := 2. `PRE_DRAW`: `standard_pre_draw`, `set_model_alpha((i32) local 4, 255)`, `apply_palette(argument)`. `RESOURCES_ACQUIRED` → `reload_palette`. `ACTIVATED`: cutscene 0x33 → load 0x7BD, `play_animation(3)`, `set_kit_paused(true)`, timer 3, alpha 255; 0xE5 → `play_animation(5)`, load 0x7BE, alpha 0; else load 0x7BD, 255; then `find_nearest(0x3D6, 100)` [`_subaddiefind_entrypoint_7`] | **Stop**: the alpha's conversion | each | – |
| C8 | `8080057C` (F8) | scale | F16(F27(false)); `reset_lighting_options(0x10002000, None)` | – | – | – |
| C9 | `808005C4` (F9, update) | state, lifecycle 16, behaviour 20 | shadow := true; 1: no shadow, `visible` and behaviour 20 off; 0xE5 → F21. 2: on; stopped → `set_control_lock(main, 0)`; F25 = 1 → `say(0x17FE, 0xF, position, 0)`, `set_progress_counter(0x361, egg − 0x31, 3)`, `play_animation(4)`, collidable; else → set flag 0x143 + egg, `set_taxi_state(slot, 6)`, `play_animation(5)`, `say(0x17E1, 0x44, …)`, `set_kit_paused(true)`; path ≠ −1 → pod shot (the egg's shot byte, 0x31), `start_path(path, 200, 1)`. 3: F23. 4, 6, 7: F22. 5: delete. 8: no shadow. 9: F23; `fly(slot)` → `play_animation(11)`, set 0x143 + egg, `send_to_actor_id(0x36F, 0x31, egg − 0x32)`. 10: F22; `drop` and `restore` → `start_fade_in`, `play_animation(12)`; shadow := `landed`. 11: target_yaw := `yaw_towards(zero)`; `turn_yaw(0.1, 4, 80)`; F23. 12: `fade_in` → `play_animation(6)`, collidable. Then `store_position(slot)`; shadow → `push_out_of_sphere(main, position, scale × 20, scale × 20)` | – | states 1..12 | – |
| C10 | `808009B4` (F10, alternative update) | – | state 5: `follow_path`; `play_quick_at_time(sound, 0.25)`; path ended → `main_release_pod`, delete | – | – | – |
| C11 | `80800A2C` (F11, message) | lifecycle 16, behaviour 20 | `TOUCHED`: `can_pick_up(slot)` → `play_animation(8)`. `DIALOG_ENDED` → F12. `TAXI_EVENT` → F20. `ACTIVATED`: cutscene 0x33 → `set_kit_paused(true)`; `claim(slot, passenger table, 3)` → F13; F26 → visible and behaviour 20 on, state 6; else not collidable, both off. Not claimed and +0x78 bit 5 → delete | – | – | – |
| C12 | `80800BD0` (F12) | state | 0x17FE → `play_animation(6)` | – | – | – |
| C13 | `80800C08` (F13) | block 0 | path := `find_path_at_node_prop(0x357, position)` | – | – | – |
| C14 | `80800C48` (F14) | – | `push_main_player_out_of_actor_sphere` [`func_8010C964`]; F23 | – | – | – |
| C15 | `80800C70` (F15) | scale, timer | `ACTIVATED`: F16(F27(false)); `set_timer(random())`; flag 0x143 + variant clear → delete; reply 1; else 0 | – | – | – |
| C16 | `80800CF4` (F16) | scale | `set_scale(value)`; 1 | – | – | – |
| C17 | `80800D20` (F17) | – | flag egg + 0x16E clear → `defer(taxi::spawn_passenger, [egg, point words, a, b])` [`_chbaddiesetup_entrypoint_6`] | – | – | – |
| C18 | `80800D88` (F18) | the `.bss` list (scratch) | `props_with_id(0x3D7, 4)`; the prop whose 9-bit field is egg + 0x2B → its position | – | none found: the output untouched | – |
| C19 | `80800E0C` (F19) | – | map 0x113 and `zone_group_at(position)` ≠ −1 → F18, 2; else `start_dialog(0x17E0, 1, …)` [`func_800C05B8`], 1 | – | – | – |
| C20 | `80800E88` (F20, taxi event) | state, lifecycle 16, behaviour 20 | `release_dialog_lock` [`func_80100120`]; F16(F27(false)); `taxi_state(slot)`: 1 → flag or F26 → `play_animation(6)`, collidable; else F13, `play_animation(1)`, not collidable, `visible` off, behaviour 20 := `visible`. 3 → `start_drop(10)`. 4 → F18, not collidable, `start_flight(point, 9)`. 6 → `play_animation(11)`, not collidable | – | states 1, 3, 4, 6 | – |
| C21 | `80800FE0` (F21) | timer | `step_timer(timer)`; ≤ 0 → cry one-shot, timer := `random_in(1.5, 2.5)` | – | – | – |
| C22–C24 | `80801050`, `80801080`, `808010B0` (F22–F24) | – | `play_quick_at_time(rock, 0.81)`; `play_quick_at_times(wobble, times row)`; `play_quick_at_time(crack, 0)` | – | – | – |
| C25 | `808010DC` (F25) | – | 4 − the bits set in `progress_counter(0x175, 4)` | – | – | – |
| C26 | `80801138` (F26) | – | c := `progress_counter(0x361, 3)`; 0 → false; c + 0x31 = variant | – | – | – |
| C27 | `80801188` (F27) | – | by count: F25 = 1 ? 4.0 : 2.0; else F26 ? 4.0 : 2.0 | – | – | – |

Exceptions: O9 at C7; none of O6, O7.

## 3. State

| Original | Class | Becomes |
|---|---|---|
| hatchling local word 4 (alpha), timer | game state | T1 `HatchlingLocal` |
| egg data block 0 (the path) | game state | T2 `EggPath` |
| data block 1 (both kinds): the palette | game state | T3 `EggPalette` (4a g1 `ActorPalette`) |
| lifecycle 16, behaviour 20 (+0x74 bit 20), +0x78 bit 5 | game state | `visible`, neutral views (Q-5d4-4) |
| `B_80801460` (4 prop pointers) | not game state (scratch, filled before each read) | a local `Vec` (F18) |
| the passenger table, egg shots, sounds, times | ROM | `TerryEggsData` |

## 4. Types (ids T)

`terrydactyland.rs`: T1–T3; `egg_state::{IN_NEST 1 … FADING_IN 12}`.

## 5. Functions (ids F)

F1 `passenger_handlers`; F2–F4 `hatchling_info`, `egg_info`,
`nest_point_info`; F5–F27 as the declarations (`hatchling_first_update`
… `scale_for`). 27, all ported.

## 6. The cut

One module, three kinds and the passenger table.

## 7. Idioms

K5; F9 re-reads the actor after `say` and the pod; F17 defers.

## 8. Names (ids N)

Flags 0x143 + variant (`EGG_DELIVERED`), 0x16E + egg, 0x361 (3-bit
counter), 0x175 (4 bits), 0xE5 (`TERRY_DEFEATED`, p), 0x39; texts 0x17E0,
0x17E1, 0x17FE, 0x180B, 0x180C; actors 0x36F, 0x3AA, 0x3D6, 0x3D7; node
prop 0x357; map 0x113; palettes 0x7BD, 0x7BE; messages 0x18
`messages::HATCH_STEP` (this module's constant, P1-03), 0x90 4d L5's
`EXPLODED` (APPLY_ROUND2 D2), 0xA0 `TALK_QUERY` (global).

## 9. For the specification and the adapter

The taxi calls in order (C9, C20); the palette fade's argument as bits.

## 10. Considered and rejected

- The `.bss` prop list as content state: it is filled before each read.

## 11. Open questions

None of its own (Q-5d4-4, Q-5d4-9 apply).

## 12. Checks

`cargo check` clean.
