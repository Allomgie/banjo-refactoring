# Plan: `actors::npc::piglets`, `actors::npc::ufo_aliens` (from `ch/poolkids.c`, `ch/lagoon/ufoint.c`, decomp `dd255b2`)

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

Group 5c-3, unit 7 of 7. Group conventions, flag views, messages and
demand: `oogle_boogles.md` §0. Both TUs are shared (§6); this plan names
the variables the parts share (N1), the other parts plan against them.

## 1. Summary

**Piglets** (Jolly Roger's Lagoon, kinds 0x3A3 and 0x3A4): two piglets
by the pool talk on approach; their texts follow two pool flags (toxic
water cleaned, cold water warmed). With both set, the line request gives
jiggy 0x22; 0x3A3 frames the two pool cutscenes; in the ending both
splash in the pool. **UFO aliens** (kinds 0x1C3, 0x1C6, 0x1C7): three
aliens inside the UFO talk (the entry changes once the UFO is powered),
play step sounds, and dance once it is powered; the dancer (0x1C7) has
a flashing antenna light. Their draw dims with the controller's power.
25 functions: `piglets` 14, `ufo_aliens` 11.

## 2. Contract (ids C)

A piglet's local block is `PigletLocal` (T1: the return state +0x28,
the morph weight +0x2C, the section +0x30); the timer (+0x58) its
countdown; the kind index (0 for 0x3A3, 1 for 0x3A4) picks its ROM rows.
An alien's `partner` (+0x3C, Q-5-5) is the controller's marker; the
dancer's two antenna lights are +0x79 bits 7..4 (left) and `kind_value`
(right); data block 0 holds its light (T2); +0x5F the hum's handle.

| Id | Original | Reads / writes | Calls, in order | Raw values | Domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|
| C1 | `chpoolkids_entrypoint_0`, `_1` | – | – | descriptors: 0x3A3 (update C3, alternative update the framework's `func_80105834`, draw `draw_with_message_setup`, first update C2, spawn, message C5); 0x3A4 the same with update C4 and the standard draw | – | registry rows | – |
| C2 | `80800024` (first update) | local section | `section_of()` (called without the actor [D]) → section; `probe_section_floor(own, section, true)` | `int` without `return` [D] | – | – | – |
| C3 | `80800058` (0x3A3 update) | morph, +0x77 bits 3..0, return state, timer | `animation_of` some: `animation_id` = 0x2B9 → t := `timer`; morph := `sin_degrees(remap_clamped(t, 0.75, 0.99, 0, 180))`; bits := 2 for 0.33 < t < 0.52, else 1; other animation → bits 1, morph 0. `push_out_of_sphere(main, position, 60, 60)` (`func_8008FB58`). **1** return := 1; `approach_by_form(own, position, rules[0], waiting texts)` (5 rows, result unread); C12. **2** C12. **3** C12; `step_timer_or_expire(timer)` → `end_cutscene`. **4**, **5** return := state; approach with the clean-only / warm-only texts (4 rows); C12. **6** C10; C11(0.55) | – | – | – | – |
| C4 | `80800290` (0x3A4 update) | return state | push as C3. **1**, **4**, **5** as C3 with row 1 and C13; **2** C13; **6** C9, C10, C11(0.9). No state 3 arm | – | – | – | – |
| C5 | `808003DC` (message) | – | `DIALOG_ENDED` → C8(low half). `LINE_REQUEST` (0x0C) → cleaned and warmed → `say(own, 0x1022, 6, position, 0xA0)`; cleaned only → 0x1021; else 0x1020; → 3. `PRE_DRAW` → `apply_morph(model's target, vertices_with(own, model), count, 1, [morph, morph])` (`_dbmorph_entrypoint_3`, `func_800B2768`, `func_80103CB8`, `func_800B2840`); `standard_pre_draw`. `MAP_LOADED`: not 0x3A3 → 0; cleaning cutscene runs → `start_node_camera(own, None, 0x1F, 0x2830)`; warming → `(own, None, 0x2A, 0x2830)`; neither → 0. `ACTIVATED` → C7. `DIALOG_CAMERA` → `set_shot_scaled(framing[kind], scale)`. Others 0; handled 1 | the argument's two halves (`PK2`) | – | – | 0x3A4's `PRE_DRAW` arm: its standard draw sends none |
| C6 | `80800618` (credits) | state, position | `play_animation(6)`; position := `credits_point[kind]` (`vec3::copy`); 0x3A4: `set_smooth_transition(false)`, `set_looping(false)`. Not ending → `offset_along_yaw(position, random_f32_in(0, 359), random_f32_in(0, 200))` (**two draws**, §9); `sync_marker` | K&R | – | – | – |
| C7 | `808006F8` (activated) | flags | ending → C6. Else cleaning or warming cutscene runs → clear `POOL_CUE_A`, `POOL_CUE_B`. Else cleaned only → `play_animation(4)`; warmed only → 5; both → C6 | K&R | – | – | – |
| C8 | `808007F0` (dialog ended) | timer, state | 0x1020, 0x1021 → `release_pod_camera`, `end_cutscene`. 0x1022 → `collect_jiggy(0x22, 1, 0)`, timer := 4.5, `play_animation(3)`. Others → `play_animation(return state)` | K&R; the third parameter unread | – | – | – |
| C9 | `80800884` (face the player) | target yaw | not ending (the call passes the actor, unread [D]) → p := `player_or_camera_position`; target yaw := `yaw_towards(own, p)`; `turn_yaw(0.15, 4, 120)` | – | – | – | – |
| C10 | `808008DC` (ripples) | timer | `step_timer(timer)`; ≤ 0 → `ripple(3, position)`, timer := `random_f32_in(0.6, 1.2)` (**one draw**) | K&R | – | – | – |
| C11 | `80800944` (splash) | – | `has_passed(time)` → p := position; `play_one_shot(p, splash)`; `ripple(3, p)`; `splash25d(p)`; e := `splash(p, 35)`; `set_velocity_range(e, …)`, `release_emitter(e, 6)` twice (two ranges); p.y −= 30; e := `air_bubbles(p, 20, position y, 1)`; one range; `release_emitter(e, 4)` | the ranges are code literals | – | – | – |
| C12 | `80800AA0` (0x3A3's cues) | – | four `play_one_shot_at(own, position, cue_sounds[i], time)` (`_subaddieaudioquick_entrypoint_3`) | the times passed as float bits through `int` [D: bits]; `int` without `return` [D] | – | – | – |
| C13 | `80800B38` (0x3A4's call) | – | `play_one_shot_at_any(own, position, call_sound, call_marks)` | `int` without `return` [D] | – | – | – |
| C14 | `chlagoonufoint_entrypoint_1`, `_2`, `_3` | – | – | three descriptors alike: update C20, alternative update the standard `func_80102EC0`, draw C21, first update C17, spawn, message C22. `_3` returns the table without `&` (the same address) [D] | – | registry rows | – |
| C15 | `80800744` (talk) | – | `UFO_POWERED` → entry 1, else entry 0; `talk_on_approach(own, position, entry)` (`_subaddiedialog_entrypoint_7`, Q-5a4-13) | the actor as a word | – | – | – |
| C16 | `8080078C` (controller's marker) | – | `first_of_id(CONTROLLER, 0)`; its marker | **no controller: a read through null** | – | panic (§9) | – |
| C17 | `808007B4` (first update) | partner, state, animation timer | partner := C16; ending → `play_animation(3)`; 0x1C7 → `set_animation_timer(random_f32())` (**one draw**) | the kind read through the ids word | – | – | – |
| C18 | `80800820` (hum) | +0x5F | handle 0 → handle := `play_source(None, point, hum)` (`func_800C4350`; the result stored in a byte); `play_source(handle, point, None)` | the `s32` handle truncated to `u8` | – | – | – |
| C19 | `80800878` (step sound) | – | `play_sound_at(sound, 1.0, 0x55F0, position, 500, 1000)` (`func_800C4104`) | – | – | – | – |
| C20 | `808008C8` (update) | state, lights, animation timer | `keep_out_of_cylinder(position, 240, 0, 100)` (`func_8008FB10`). **1** C15, then as 2. **2** by kind: `first_passed(step times[k])` → C19(0x5C1 / 0x5BF / 0x5C0 for 0x1C6 / 0x1C7 / others); `UFO_POWERED` → `play_animation(3)`; 0x1C7 → `set_animation_timer(random_f32())` (**one draw**); return. **3** 0x1C7: t := `timer`; left, right := 0; 0.05 < t < 0.12 → left; 0.23 < t < 0.3 → right; in (0.39, 0.45), (0.48, 0.54) or (0.58, 0.64) → both. Light none → `new_light`, `set_light_color`, `set_light_radii`, `set_light_flags(1)`. a, b := `bone_point(4)`, `bone_point(5)`; point := both → `vec3::lerp(b, a, 0.5)`, left → b, else a; `set_light_position(point)`; `set_light_lit(left or right)`; either → C18(point). Then C15 (all kinds) | the step times and the light's radii as float bits in byte tables [D: bits]; the colour as three words | – | – | – |
| C21 | `80800CD4` (draw) | – | `clear_part_selectors`; 0x1C6 → parts 3, 4 := 1; 0x1C7 → parts 6, 7 := 1, part 8 := left, part 9 := right (`set_model_part`); others → part 5 := 1. Partner some → b := `truncate_to_i32((controller_power(partner) × 0.8 + 0.2) × 255)` (§6.1 stop point); `set_env_colour(b, b, b, 0xFF)`; `set_standard_draw` | the controller's local word 3 (+0x24) through `actor_of_marker` | – | – | – |
| C22 | `80800E00` (message) | state | `DIALOG_ENDED` → `play_animation(1)`. `DIALOG_CAMERA` → `set_shot_scaled(framing, scale)` (the scale passed as a pointer: the same register, o32 [D]). Others 0; handled 1 | – | – | – | – |

Exceptions: none to O6/O7. **O9**: none. Random: C6 (two), C10 (one),
C17 (one), C20 (one per powered frame of 0x1C7 in states 1 and 2).

## 3. State (ids T)

None in `Content`: the piglets and the aliens keep everything in their
local blocks; the ROM tables are read-only (`PigletData`,
`UfoAlienData` in `Content::npc`).

## 4. Types (ids T)

Declared in `workers/p5/g5c3/src/npc/piglets.rs` and `ufo_aliens.rs`:
T1 `piglets::PigletLocal`, `PigletTexts`, T3 `PigletData`,
`piglets::states` (WAITING 1, TALKING 2, REWARDED 3, CLEAN_ONLY 4,
WARM_ONLY 5, SPLASHING 6), `piglets::shared` (N1), `LINE_REQUEST`;
`ufo_aliens::UfoAlienData`, T2 `DancerLight`, `TalkEntryRef`,
`SoundRowRef`, `ufo_aliens::states` (WAITING 1, LISTENING 2, DANCING
3), `ufo_aliens::shared` (N1).

## 5. Functions (ids F)

| Id | Original | Rust item | Kind | Row | |
|---|---|---|---|---|---|
| F1 | `chpoolkids_entrypoint_0` | `piglets::piglet_a_info` | ported | C1 | fixed |
| F2 | `chpoolkids_entrypoint_1` | `piglets::piglet_b_info` | ported | C1 | fixed |
| F3 | `80800024` | `piglets::first_update` | ported | C2 | fixed |
| F4 | `80800058` | `piglets::update_a` | ported | C3 | fixed |
| F5 | `80800290` | `piglets::update_b` | ported | C4 | fixed |
| F6 | `808003DC` | `piglets::on_message` | ported | C5 | fixed |
| F7 | `80800618` | `piglets::place_for_credits` | ported | C6 | fixed |
| F8 | `808006F8` | `piglets::on_activated` | ported | C7 | fixed |
| F9 | `808007F0` | `piglets::dialog_ended(dialog)` | ported | C8 | fixed |
| F10 | `80800884` | `piglets::face_player` | ported | C9 | fixed |
| F11 | `808008DC` | `piglets::ripples` | ported | C10 | fixed |
| F12 | `80800944` | `piglets::splash_at(time)` | ported | C11 | fixed |
| F13 | `80800AA0` | `piglets::cue_sounds` | ported | C12 | fixed |
| F14 | `80800B38` | `piglets::call_sound` | ported | C13 | fixed |
| F15 | `chlagoonufoint_entrypoint_1` | `ufo_aliens::alien_info_1` | ported | C14 | fixed |
| F16 | `chlagoonufoint_entrypoint_2` | `ufo_aliens::alien_info_2` | ported | C14 | fixed |
| F17 | `chlagoonufoint_entrypoint_3` | `ufo_aliens::alien_info_3` | ported | C14 | fixed |
| F18 | `80800744` | `ufo_aliens::talk` | ported | C15 | fixed |
| F19 | `8080078C` | `ufo_aliens::controller_marker` (pub: 5a-4 calls it) | ported | C16 | fixed |
| F20 | `808007B4` | `ufo_aliens::first_update` | ported | C17 | fixed |
| F21 | `80800820` | `ufo_aliens::hum_at(point)` | ported | C18 | fixed |
| F22 | `80800878` | `ufo_aliens::step_sound(sound)` | ported | C19 | fixed |
| F23 | `808008C8` | `ufo_aliens::update` | ported | C20 | fixed |
| F24 | `80800CD4` | `ufo_aliens::draw` | ported | C21 | fixed |
| F25 | `80800E00` | `ufo_aliens::on_message` | ported | C22 | fixed |

25 originals, 25 entries.

## 6. The cut

Two files, the mapping's two targets: `piglets.rs` (14) and
`ufo_aliens.rs` (11); `PigletData`, `UfoAlienData` in `Content::npc`.
The other parts: `poolkids.c`'s pool (6) is 5d-3's
`jolly_rogers_lagoon::piglets_pool`; `ufoint.c`'s controller (7) is
5d-3's `jolly_rogers_lagoon::ufo_interior`, its generators (8) 5a-4's
`interactables::ufo_power_generator`. About 560 lines of C here.

## 7. Idioms

- The aliens read the controller's power through one accessor
  (`UfoPowerView::controller_power`, 5d-3's), not its local block.
- The piglets' kind index (0x3A3 → 0, 0x3A4 → 1) picks the rows; the
  two updates stay two hooks (their arms differ).

## 8. Names (ids N)

N1, shared by the parts of the two TUs (5d-3 and 5a-4 plan against
these, Q-5c3-6): `piglets::shared::POOL_CLEANED` 0x166,
`POOL_WARMED` 0x167, `POOL_CUE_A` 0x168, `POOL_CUE_B` 0x1CE (cleared
here, set elsewhere; kept, the author may rename: P2-22), `CLEANING_CUTSCENE` 0x2A,
`WARMING_CUTSCENE` 0x29 (the pool fades its toxic / cold layer in
them); `ufo_aliens::shared::CONTROLLER` 0x1C5, `UFO_POWERED` 0x9F0,
`ALIEN_A` 0x1C3, `ALIEN_B` 0x1C6, `DANCER` 0x1C7;
`ufo_aliens::controller_marker`; the controller's power as its local
word 3 (`UfoPowerView`; P2-23). N2 states (§4). N3
`piglets::messages::LINE_REQUEST` 0x0C (a module constant of the
receiver, the sender being outside the group: P1-01; 5a-2's
`DEFER_QUERY` is its own). N4 the piglet kinds as `PIGLET_A` 0x3A3 /
`PIGLET_B` 0x3A4 (kept, P2-22); jiggy 0x22; 0x3A3's
animation 0x2B9 (its dive, the morph's window).

## 9. For the specification and the adapter

- C6: the two draws are two calls in one argument list; the porter takes
  the angle's draw first only after reading their order in the oracle
  build's assembly (`oracle_build/us`), not from the C.
- C16: the controller is part of the UFO's map; without it the C reads
  through null. `controller_marker` panics (`expect`) as 5a-4's C28
  does for the same call.
- C21's brightness is a float-to-int stop point (the power stays in
  0..1: the controller's ramp clamps at its target).
- C3's `+0x77` bits 3..0: 4a's neutral accessor by position
  (`bits_3_0_at_77`), the piglet's draw mode its private view (P1-17,
  Q-5c3-8).

## 10. Considered and rejected

- One `update` for both piglets with the kind tested inside: the arms
  differ (state 3, the face-the-player call, the sounds); two hooks.
- Reading the controller's local block directly from `ufo_aliens`: the
  block is 5d-3's type; one read view instead.
- Putting `controller_marker` into 5d-3's module (Q-5a4-15 asks 5d-3):
  the mapping gives `func_8080078C` to `ufo_aliens`; it stays here,
  `pub` (Q-5c3-6).

## 11. Open questions

- **Q-5c3-6** (ownership in `ufoint.c`, with 5a-4 and 5d-3): 5a-4's
  Q-5a4-15 asks 5d-3 to make `func_8080078C` `pub`; the mapping gives it
  to `ufo_aliens` (C16). (a) It stays here as
  `ufo_aliens::controller_marker`, `pub`, and `UfoInteriorWorld`'s
  `controller_marker` calls it; `func_808004D8` stays 5d-3's
  (recommended). The controller's power (its local word 3) is read by
  the aliens' draw and by 5a-4's mesh visitor `_entrypoint_5` (the
  controller's update passes its own marker): 5d-3 gives one read view
  (`UfoPowerView::controller_power`, recommended) rather than each
  reader casting its block. (b) Move `func_8080078C` to 5d-3.
  **Settled (2026-12-12, P3-07):** answered by Q-5d3-2 (P2-23): (a) as
  planned, `controller_marker` stays here (`pub`), `generator_powered`
  is 5d-3's, the power read through `controller_power` and `power_level`.
- Q-5c3-7: 0x0C `LINE_REQUEST` per receiver.
  **Answered (2026-12-12, P1-01):** `piglets::messages::LINE_REQUEST`, a
  module constant (`skivvy.md` §11).
- Q-5c3-8: the `+0x77` bits 3..0 view (C3).
  **Answered (2026-12-12, P1-17):** 4a's neutral accessor by position,
  the piglet's private view (§9).
- Q-5c3-2: the piglet and alien kind names, the pool flags.
  **Answered (2026-12-12, P2-22):** the provisional names are kept; the
  author renames at will.
- Provisional names (§0.6): `func_800C4104` (`play_sound_at`),
  `func_8008FB58` (`push_out_of_sphere`), `_dbmorph_entrypoint_3`
  (`apply_morph`), `func_800B2768`, `func_800B2840`.

## 12. Checks

- [x] 25 functions, 25 entries
- [x] random draws named (C6, C10, C17, C20)
- [x] no values of initialised data quoted (the ROM tables by name only)
- [x] the shared variables of both TUs named (N1)
- [x] declarations in the scratch crate (`src/npc/piglets.rs`, `src/npc/ufo_aliens.rs`); `cargo check` passes
