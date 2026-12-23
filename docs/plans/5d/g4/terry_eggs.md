# Plan: `world::environments::terrydactyland::terry_eggs` (from `ch/terryegg.c`; decomp `dd255b2`)

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

Group 5d-4; conventions in `jiggywiggy_temple.md` §0. The taxi pack is
4c g6's (`taxi_pack.md` F1–F20); the passengers' form as 5c-2/5c-4
(`passenger_handlers`, `taxi_event`).

> **Plan check 5d-4 (2026-12-23):** tool 27 = plan 27, names in full; the
> callees are main's items (`jiggywiggy_temple.md` §0.5 has the group's map
> and the reach of each); rows C1, C6, C7, C9, C11, C15, C17, C19, C20
> corrected against the C. Record: `PC_5d-4.md`.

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
  is not beaten (0xE5); throws the player off on `DONE_WITH_EGG`.
- **Nest point** (0x3D7): a marker on the nest's props: deleted unless
  its egg's flag is set; scales by the count.

## 2. Contract (ids C)

| Id | Original | Reads / writes | Calls, in order | Stops, raw | Domain | Adapter |
|---|---|---|---|---|---|---|
| C1 | `chterryegg_entrypoint_0` (F1) | – | the passenger table: the drop-off hook F19, then the placing hook F17, then the four egg shot bytes | – | – | R-hook: main's `taxi_pack::PassengerHandlers { pick: F19, place: F17 }` by `passenger_handlers::<W>()` (5c-4's form); the bytes ROM |
| C2 | `chterryegg_entrypoint_1` (F2) | – | – | – | – | hatchling's descriptor: update F6, alternative `follow_path`, draw `draw_with_message_setup` [`func_801018A4`], first update F5, message F7 |
| C3 | `chterryegg_entrypoint_2` (F3) | – | – | – | – | egg's descriptor: update F9, alternative F10, standard draw, handlers `combat::damageable_handlers`, first update F8, message F11 |
| C4 | `chterryegg_entrypoint_3` (F4) | – | – | – | – | nest point's descriptor: update F14, alternative `follow_path`, standard draw, message F15 |
| C5 | `func_80800030_chterryegg` (F5) | position, rotation, scale | flag 0x143 + variant or F26 → `mark_for_deletion`; else `find_path_at_node_prop(0x357, position)`, `sync_marker_rotation`, F16(4.0) | – | – | – |
| C6 | `func_808000A8_chterryegg` (F6, update) | state, timer, local word 4, block 1 | 1, 5: `slot_standing_on(marker)` [`_plsu_entrypoint_3`] → `send_interrupt_from(p, 0x53, marker)`. 3: `drawn_this_frame` and `step_timer(timer)` → `start_palette_fade(0x7BE, 2.5)` [the float's bits, K&R], `play_animation(4)`, timer 2.5. 4: `step_timer(timer)` → `play_animation(5)`, `reset_activity_radius(false)`; alpha := `remap_clamped(timer, 0, 2.5, 0, 255)`. 6: F24; `has_passed(0.3)` → `explode(actor, position, 8)`, `play_animation(7)`. Last `update_palette` | – | states | – |
| C7 | `func_8080023C_chterryegg` (F7, message) | state, timer, local 4, the partner's scale | `Message::DONE_WITH_EGG` (0x18; the player's hatch state sends it): point := position + xz(yaw − 40, 150); `throw_from(main, point, DEFAULT_THROW_SPEED, DEFAULT_THROW_FALL, false)` [`func_800F77E8`]; `set_control_lock_at(main, 2, position)`; `play_animation(6)`; the partner (+0x3C): `play_animation(2)`, `set_scale(F27(partner, true))` directly (not F16). `TALK_QUERY`: t := 0xE5 clear; argument and t → `start_dialog(marker, 0x180B with options 14 when replace_progress_flag(0x39, true) was clear, else 0x180C with 15, None, 0x57)`, `play_animation(2)`; reply t. `DIALOG_ENDED` → `play_animation(1)`. `EXPLODED` (4d L5's, the exploder's report; APPLY_ROUND2 D2): target := the actor of the marker in `MessageReplies::pointer` (the exploder, D2); `set_exploder_speed(600, 800)`, `set_exploder_radius(10)`, `set_exploder_section(1, 2)`. `PRE_DRAW`: `standard_pre_draw`, `set_fade_color((i32) local 4, 255)`, `upload_palette(argument)`. `RESOURCES_ACQUIRED` → `ActorPalette::request_upload`. `ACTIVATED`: cutscene 0x33 → `load_palette(0x7BD)`, `play_animation(3)`, `reset_activity_radius(true)`, timer 3, alpha 255; else 0xE5 → `play_animation(5)`, load 0x7BE, alpha 0; else load 0x7BD, 255; then `target_nearest(0x3D6, 100)` [`_subaddiefind_entrypoint_7`]: the egg becomes the partner | **Stop**: the alpha's conversion | each | – |
| C8 | `func_8080057C_chterryegg` (F8) | scale | F16(F27(false)); `reset_lighting_options(0x10002000, None)` | – | – | – |
| C9 | `func_808005C4_chterryegg` (F9, update) | state, lifecycle 16, behaviour 20, the taxi's `Motion` | push := true (the egg pushes the player out; it is not a shadow). 1: push off, `visible` and behaviour 20 off; 0xE5 → F21. 2: both on, push off; `is_stopped` → `set_control_lock(main, 0)`; F25 = 1 → `start_dialog(0x17FE, 0xF, position, 0)`, `set_progress_counter(0x361, variant − 0x31, 3)`, `play_animation(4)`, collidable; else → set flag 0x143 + variant, `TaxiPack::set_state(slot, 6)`, `play_animation(5)`, `start_dialog(0x17E1, 0x44, position, 0)`, `reset_activity_radius(true)`; path ≠ −1 → pod shot (the egg's shot byte, 0x31), `start_path(path, 200, 1)`. 3: F23. 4, 6, 7: F22. 5: `mark_for_deletion`. 8: push off. 9: push off; F23; `fly(slot)` → `play_animation(11)`, set 0x143 + variant, `send_to_actor_id(0x36F, terry::messages::TALK_REQUEST (0x31, 5b-6's constant), variant − 0x32)`. 10: F22; `drop(slot)` and then `restore(slot)` → `start_fade_in`, `play_animation(12)`; push := `landed(motion)`. 11: target_yaw := `yaw_towards(zero)`; `turn_yaw(0.1, 4, 80)`; F23. 12: `fade_in` → `play_animation(6)`, collidable. Then `store_position(slot)`; push → `push_out_of_sphere(main, position, scale × 20, scale × 20)` | – | states 1..12 | – |
| C10 | `func_808009B4_chterryegg` (F10, alternative update) | – | state 5: `follow_path`; `play_one_shot_at(sound, 0.25)`; path ended → `main_release_pod`, delete | – | – | – |
| C11 | `func_80800A2C_chterryegg` (F11, message) | lifecycle 16, behaviour 20 | `TOUCHED`: `can_pick_up(slot)` → `play_animation(8)`. `DIALOG_ENDED` → F12. `PASSENGER_ID` (0x44) → F20(argument, the slot). `ACTIVATED`: cutscene 0x33 → `reset_activity_radius(true)`; `claim(slot, passenger table, 3)` → F13; F26 → visible and behaviour 20 on, state 6; else not collidable, both off. Not claimed and `overlay_resident` (+0x78 bit 5) → delete | – | – | – |
| C12 | `func_80800BD0_chterryegg` (F12) | state | 0x17FE → `play_animation(6)` | – | – | – |
| C13 | `func_80800C08_chterryegg` (F13) | block 0 | path := `find_path_at_node_prop(0x357, position)` | – | – | – |
| C14 | `func_80800C48_chterryegg` (F14) | – | `push_main_player_out_of_actor_sphere` [`func_8010C964`]; F23 | – | – | – |
| C15 | `func_80800C70_chterryegg` (F15) | scale, animation timer | `ACTIVATED`: F16(F27(false)); the animation's `set_timer(next_unit())` [`func_80101EE4`]; flag 0x143 + variant clear → delete; reply 1; else 0 | – | – | – |
| C16 | `func_80800CF4_chterryegg` (F16) | scale | `set_scale(value)`; 1 | – | – | – |
| C17 | `func_80800D20_chterryegg` (F17) | – | the parameter is the slot (variant − 0x2B), so the flag is slot + 0x16E = 0x143 + variant; clear → the deferred `taxi_pack::spawn_passenger(slot, point, a, b)` [`_chbaddiesetup_entrypoint_6`, `_subaddietaxi_entrypoint_16`; services `queue_spawn_passenger`] | – | – | – |
| C18 | `func_80800D88_chterryegg` (F18) | the `.bss` list (scratch) | `props_with_id(0x3D7, 4)`; the prop whose selector (9-bit field) is slot + 0x2B → its position | – | none found: the output untouched | – |
| C19 | `func_80800E0C_chterryegg` (F19) | – | map 0x113 and `open_territory_group_at(position)` ≠ −1 [`func_800CBD84`] → F18, 2; else `start_dialog_without_choice(0x17E0, 1, …)` [`func_800C05B8`], 1 | – | – | – |
| C20 | `func_80800E88_chterryegg` (F20, taxi event) | state, lifecycle 16, behaviour 20, the `Motion` | `run_first_update(actor)` [`func_80100120`; was `release_dialog_lock`]; F16(F27(false)); `TaxiPack::state(slot)`: 1 → flag or F26 → `play_animation(6)`, collidable; else F13, `play_animation(1)`, not collidable, `visible` off, behaviour 20 := `visible`. 3 → `start_drop(motion, 10)`. 4 → F18, not collidable, `start_flight(point, 9)`. 6 → `play_animation(11)`, not collidable | – | states 1, 3, 4, 6 | – |
| C21 | `func_80800FE0_chterryegg` (F21) | timer | `step_timer(timer)`; ≤ 0 → cry one-shot, timer := `next_float_in(1.5, 2.5)` | – | – | – |
| C22 | `func_80801050_chterryegg` (F22) | – | `play_one_shot_at(rock, 0.81)` | – | – | – |
| C23 | `func_80801080_chterryegg` (F23) | – | `play_one_shot_at_any(wobble, times row)` | – | – | – |
| C24 | `func_808010B0_chterryegg` (F24) | – | `play_one_shot_at(crack, 0)` | – | – | – |
| C25 | `func_808010DC_chterryegg` (F25) | – | 4 − the bits set in `progress_counter(0x175, 4)` | – | – | – |
| C26 | `func_80801138_chterryegg` (F26) | – | c := `progress_counter(0x361, 3)`; 0 → false; c + 0x31 = variant | – | – | – |
| C27 | `func_80801188_chterryegg` (F27) | – | by count: F25 = 1 ? 4.0 : 2.0; else F26 ? 4.0 : 2.0 | – | – | – |

Exceptions: O9 at C7; none of O6, O7.

## 3. State

| Original | Class | Becomes |
|---|---|---|
| hatchling local word 4 (alpha), timer | game state | T1 `HatchlingLocal` |
| egg data block 0 (the path) | game state | T2 `EggPath` |
| the taxi's flight and drop state in the egg's local block | game state | `Motion` (core, R-motion; `impl KindState for Motion`, D-W5-60, -78) |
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
`DONE_WITH_EGG` (global, on main; D-W5-103), 0x90 4d L5's
`EXPLODED` (APPLY_ROUND2 D2), 0xA0 `TALK_QUERY` (global).

## 9. For the specification and the adapter

The taxi calls in order (C9, C20); the palette fade's argument as bits.

## 10. Considered and rejected

- The `.bss` prop list as content state: it is filled before each read.

## 11. Open questions

None of its own (Q-5d4-4, Q-5d4-9 apply).

- **PC-5d4-2** (plan check 5d-4): 0x18 as `Message::DONE_WITH_EGG`
  instead of `HATCH_STEP` (C7): see `PC_5d-4.md` §6.
  **Answered (provisional, D-W5-103, 2026-12-23):** `Message::DONE_WITH_EGG`; the module
  constant `HATCH_STEP` goes (D-W5-26). For the author: changes P1-03.

## 12. Checks

`cargo check` clean.
