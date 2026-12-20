# Plan: `world::environments::glitter_gulch_mine::crushing_shed` (from `ch/crusher.c`, `ch/crusherboulder.c`; decomp `dd255b2`)

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

Group 5d-4; conventions in `jiggywiggy_temple.md` §0.

## 1. Summary

Glitter Gulch Mine's crushing shed.

- **Crushers** (0x17A, three by variant 0x32..0x34): wait for the switch
  flag 0x4FB, then crush in a cycle of pauses (a ROM table per crusher);
  at the hit dust, a one-shot, a shake at the crusher and a rumble; a
  player under the plate is crushed (interrupt 0x59); the player is kept
  out of the frame's box.
- **Rotating part** (0x17C) spins by its target yaw while the switch is
  on; variant 0x32 also keeps the player out of a fixed box and plays a
  loop. Touched in its spinning state it knocks the player (interrupt 6).
- **Conveyor** (0x17B) pushes the player along −x (slow or fast by its
  state) with its animation's speed.
- **Switch** (0x17D): a timed switch on flag 0x4FB (5a-2's `update_timed`,
  `bind_timed`). **Marker** (0x386): a descriptor without hooks (spawned
  by the crusher's cutscene step).
- **Boulder** (0x17E, `crusherboulder.c`): outside the shed it waits for
  the Mumbo spell (0x9DE), wobbles under the Mumbo effect and gives the
  glowbo reward; inside (map 0xCB) it drops into the crusher, is crushed
  in steps, rolls out along −x with dust and rumbles, with pod shots and
  cutscenes at each step and progress flags 0x4FF, 0x4FD, 0x9DF.

## 2. Contract (ids C)

| Id | Original | Reads / writes | Calls, in order | Stops, raw | Domain | Adapter |
|---|---|---|---|---|---|---|
| C1 | `chcrusher_entrypoint_0`..`_4` (F1, F11, F15, F19, F21) | – | – | – | – | five descriptors (crusher: update F4, draw F3, on remove F9, first F10, message F2; part: update F13, handlers `func_80108ED0`, first F14, message F12; conveyor: update F16, first F17, on remove F18; switch: update `switch::update_timed`, handlers `switch::toggle_handlers`, first F20; marker: none) |
| C2 | `80800000` (F2) | – | `MAP_LOADED` (0x49, P1-02) → `spawn_at_point(0x386, (x, 0, z), −90)` | – | – | – |
| C3 | `80800068` (F3, draw) | local 0..2, 4..6 | `standard_draw`; `frame_flag` → model point 6 → plate, point 4 → dust | – | – | – |
| C4 | `808000D4` (F4, update) | state, timer, latch, local | WAITING 1: 0x4FB clear → PAUSED. CRUSHING 2: `has_passed(0.75)` and `frame_flag` → F5, dust_time 0.3; `has_passed(0.9)` → one-shot, `start_shake_at(2, 80, 0.85, position)`, `rumble`; `has_passed(0.48)` → WAITING or PAUSED (flag), timer 0. PAUSED 3: latch off, timer += dt; pauses[kind_value][pause_index as i32] ≤ timer → pause_index := (i + 1) mod 4 as a float; WAITING or CRUSHING. Then `frame_flag`, latch clear, CRUSHING → F6; `frame_flag` → F7; dust_time > 0 → `update_loop_sound`, −= dt | **Stop**: the float index's conversion | states; flag; `kind_value` 0..2 | – |
| C5 | `80800394` (F5) | – | `particles_at(dust, None, …, dust script)` | – | – | – |
| C6 | `808003E4` (F6) | latch | the player in the box from `plate` → latch on; `main_player_noticeable` → `main_player_interrupt(0x59)` | – | – | – |
| C7 | `80800508` (F7) | – | `main_player_push_out_of_box(low, high)` from the plate | – | – | – |
| C8 | – | – | – | – | – | – |
| C9 | `808005C0` (F9) | – | nothing | – | – | – |
| C10 | `808005C8` (F10) | ids, +0x34, position, state | `kind_value` := variant 0x32/0x33/0x34 → 0/1/2 (written as the ids halfword: `set_kind_value`); +0x34 := 0 (local word 7: `pause_index`); z := −365; y := 10; `start_animation(1)`; `set_timer` | – | variants | – |
| C12 | `80800684` (F12) | local 0..2 | `TOUCHED` in state 2: touch := the player's position; touch.z < −50 → touch.x −= 50; `main_player_interrupt_at(6, touch, actor)` | – | – | – |
| C13 | `80800734` (F13) | state, rotation z | variant 0x32: `update_loop_sound`, `main_player_push_out_of_box(the ROM box)`; 1 and 0x4FB → 2; 2 and clear → 1; 2: rotation z += target_yaw | – | – | – |
| C14 | `80800838` (F14) | target_yaw, position | target_yaw := dt × ±240 (by variant); position rows | – | – | – |
| C16 | `808008FC` (F16) | state, behaviour 27 | loop; 0x4FB → state 2, behaviour 27 set; else 1, clear; `main_player_stable` → `main_player_carry_to(−x × 144 or 504 × dt)`; `set_duration(33 or 9.43)` | – | – | – |
| C17 | `80800A98` (F17) | position | (0, −10, 0) | – | – | – |
| C18 | `80800ACC` (F18) | – | nothing | – | – | – |
| C20 | `80800AD4` (F20) | – | `switch::bind_timed(0x4FB)` | – | – | – |
| C22 | `chcrusherboulder_entrypoint_0` (F22) | – | – | – | – | descriptor: update and alternative update F29, draw F23, on remove F32, first update F31, message F37 |
| C23 | `80800000` (F23, draw) | block 1 | effect present → `set_env_colour(alpha, 255, alpha, 255)` from `MagicEffect::alpha`; the position moved 150 up along the inverted pitch (`vec3::offset_by_rotation`) and back; `apply_magic_tint`; `standard_draw`; position restored; `draw_magic_effect` | – | effect or none | – |
| C24 | `80800100` (F24) | – | the dust emitter on or off | – | – | – |
| C25 | `808001CC` (F25) | block 1 | `update_magic_column(…)`, `update_magic_effect` | – | – | – |
| C26 | `80800210` (F26) | rotation, timer | the wobble; timer < 20 → `start_path` speed 80 [`func_80105A9C`], `follow_path` [`func_80105834`] | – | – | – |
| C27 | `80800338` (F27, inside) | states 2..7, 12; local; behaviour 30 | the drop, the crush steps (local word 7's gap ramp), the roll along −x with random jitter and behaviour 30's alternation, `rumble_fading` while the latch, dust (F35), sounds; the C's fall-throughs kept (5 into 7, 7 into 1 or 12) | – | each state | – |
| C28 | `8080087C` (F28, outside) | states 1, 8, 11 | 1: `replace_progress_flag(0x9DE, false)` → F30(8); 8: F26, F25, timer −= dt, then once (`kind_latch_2`) `queue_glowbo_reward`; 11: dust | – | – | – |
| C29 | `808009C0` (F29) | behaviour 29 | `keep_out_of_sphere(position, 150, 240, 0xA)`; behaviour 29 → F27 else F28 | – | – | – |
| C30 | `80800A1C` (F30, set state) | block 1, local word 3, flags | `start_animation`; by state: 2 y := 750, Mumbo effect (block 1: `create_magic_effect(1, 25, spell_target(MumboPad(1)))`, reset, fill, fade in 0.1, tint, `set_target_class(2)`, randomise 250, a light at +300 with two ROM rows); 3..5 fade out 0.5, one-shot, `start_shake_at(0, 10, 0.8)`; 6 y := 15; 7 set 0x4FF, **set flag 0** [D], behaviour 30 off; 12 `stop_loop` and the handle's word [D, Q-5d4-6]; 8 the effect again (45, scale 0.65, rise 3), F26, pod shot 6 / 0x4810, timer 22.5; 11 pod shot 8 / 0x2830, `visible` off, timer 3, F35, `send_to_actor_id(0x180, 0x0A, 0)`, one-shot at a ROM point | – | each state | – |
| C31 | `80800D3C` (F31) | scale, behaviour 29 | scale 0.7; map 0xCB → behaviour 29; inside: 0x4FF set or 0x4FC clear → delete; 0x4FD → F30(6); 0x4FB → pod shot 2 / 0x2820 …; outside: by 0x9DF and 0x9DE | – | each flag branch | – |
| C32 | `80800ED0` (F32) | block 1 | `free_magic_effect(1)`, the loop stopped | – | – | – |
| C33–C36 | `80800F38`, `80801064`, `808010EC`, `80801128` (F33–F36) | – | particle bursts, dust, sparkle, debris (`new_emitter`, `emitter_preset`, `spawn`) | – | – | – |
| C37 | `80801184` (F37) | – | `SHOT_END` by shot 6, 0, 4, 2, 8, other: `start_cutscene` / `end_cutscene` / `in_cutscene_map` (4d L2 C10, C27), `main_release_pod` ep15, delete; replies 3/4 | – | each shot | – |

F8 and F21 rows: C8 is unused (numbering kept with F); C19, C21 are
getters in C1.

## 3. State

| Original | Class | Becomes |
|---|---|---|
| crusher local (plate, dust time, dust point, pause index as a float) | game state | T1 `CrusherLocal` |
| part local 0..2 | game state | T2 `RotatingPartLocal` |
| boulder local (word 3: the loop handle's word) | game state | T3 `BoulderLocal` (Q-5d4-6) |
| boulder data block 1 | game state | 4d L5's `MagicEffect` |
| behaviour 27 (conveyor), 29 (boulder: inside), 30 | game state | neutral views (Q-5d4-4) |
| pauses, boxes, scripts, sounds, colours, points | ROM | `CrushingShedData` |

## 4. Types (ids T)

Declarations: `glitter_gulch_mine.rs`. T1–T3; `crusher_state::{WAITING
1, CRUSHING 2, PAUSED 3}`; `boulder_state::{OUTSIDE 1, DROPPED 2,
CRUSHED 7, SPELL 8, DUST 11, ROLLING 12}` (the other numbers named by
the porter from C27's arms).

## 5. Functions (ids F)

| Id | Original | Rust item | Kind |
|---|---|---|---|
| F1–F21 | crusher.c's 20 (C1–C20) | `crusher_*`, `rotating_part_*`, `conveyor_*`, `switch_*`, `marker_*` (declared) | ported |
| F22–F37 | crusherboulder.c's 16 | `boulder_*` (declared) | ported |

36 functions, all ported; none merged or dropped.

## 6. The cut

One module, two TUs (the mapping's target). F27 is long (~270 lines):
cut by state into private helpers (one per arm), the fall-throughs as
calls of the next arm's helper (PORTING_GUIDE §6.3).

## 7. Idioms

K5; F30's Mumbo calls in the C's order; the loop's handle per Q-5d4-6.

## 8. Names (ids N)

Flags 0x4FB (`CRUSHER_SWITCH`, p), 0x4FC, 0x4FD, 0x4FF, 0x9DE, 0x9DF;
map 0xCB; actors 0x17A–0x17E, 0x180, 0x386; interrupts 6, 0x59; the
crushers' variants 0x32..0x34.

## 9. For the specification and the adapter

The pause index as a float (C4); the boulder's state arms and
fall-throughs (C27, C30); flag 0 set in F30 [D].

DEVIATIONS row (P1-09, Q-5d4-6): F30 writes only byte 0 of local word 3
(the loop handle); the C's float copy leaves stack contents in bytes
+0x25..+0x27, which cannot be derived; the adapter does not compare
those three bytes after F30 (O10). The porter checks the assembly.

## 10. Considered and rejected

- Splitting the boulder into its own module: the mapping gives one target.

## 11. Open questions

- **Q-5d4-6** (coordinator, adapter; [D]): F30 stores the loop kit's
  byte handle into local word 3 through a float copy of the byte's
  stack slot: the word's other three bytes are stack contents. Options:
  (a) the port writes byte 0 only and the adapter does not compare
  bytes +0x25..+0x27 of the boulder's block after F30 (O10); (b) zero
  them. Recommendation (a); the porter checks the assembly (`sb`/`lw`/
  `sw` sequence) at port time.
  **Answered (2026-12-12, P1-09):** (a) as planned: byte 0 only, the
  adapter excludes the other three bytes after F30, a DEVIATIONS row
  (§9); the porter checks the assembly.
- **Q-5d4-4** (stage F / P3-19): unnamed actor bits this group touches:
  behaviour +0x74 bit 27 (conveyor), bit 29 (boulder, wigwam), +0x7E
  bit 6 (the lake platform clears it), the byte +0x5F (the lake
  platform's sound source). Recommendation: neutral accessors with the
  offsets in their doc (as Q-5b4-8).
  **Answered (2026-12-12, P1-17):** neutral accessors in 4a's flag table
  (behaviour bits 27, 29; activity bit 14, the byte +0x7E bit 6, one
  accessor with 5c-1's), the kinds wrap private views; +0x5F is already
  5-0's "loop sound" (wave-4 change: work item W-3).

## 12. Checks

`cargo check` clean. Not checked: F27's arms in full detail (the porter
reads them from the C per arm).
