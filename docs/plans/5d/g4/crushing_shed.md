# Plan: `world::environments::glitter_gulch_mine::crushing_shed` (from `ch/crusher.c`, `ch/crusherboulder.c`; decomp `dd255b2`)

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

Group 5d-4; conventions in `jiggywiggy_temple.md` §0.

> **Plan check 5d-4 (2026-12-23):** tool 36 = plan 36, names in full; the
> callees are main's items (`jiggywiggy_temple.md` §0.5 has the group's map
> and the reach of each); rows C3 to C7, C12 to C16 and C23 to C37
> corrected against the C, C27's and C30's arms written out. Record:
> `PC_5d-4.md`.

## 1. Summary

Glitter Gulch Mine's crushing shed.

- **Crushers** (0x17A, three by variant 0x32..0x34): wait for the switch
  flag 0x4FB, then crush in a cycle of pauses (a ROM table per crusher);
  at the hit dust, a one-shot, a shake at the crusher and a rumble; a
  player under the plate is crushed (interrupt 0x59); the player is kept
  out of the frame's box.
- **Rotating part** (0x17C) spins by its target yaw while the switch is
  on; variant 0x32 also keeps the player out of a fixed box and plays a
  loop. Touched in its spinning state it hits the player (hit kind 6).
- **Conveyor** (0x17B) pushes the player along −x (slow or fast by flag 0,
  which the boulder sets) with its animation's speed.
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
| C1 | `chcrusher_entrypoint_0`, `chcrusher_entrypoint_1`, `chcrusher_entrypoint_2`, `chcrusher_entrypoint_3`, `chcrusher_entrypoint_4` (F1, F11, F15, F19, F21) | – | – | – | – | five descriptors (crusher: update F4, draw F3, on remove F9, first F10, message F2; part: update F13, handlers `combat::damageable_handlers`, first F14, message F12; conveyor: update F16, first F17, on remove F18; switch: update `switch::update_timed`, handlers `switch::toggle_handlers`, first F20; marker: none) |
| C2 | `func_80800000_chcrusher` (F2) | – | `MAP_LOADED` (0x49, P1-02) → `spawn_at_point(0x386, (x, 0, z), −90)` | – | – | – |
| C3 | `func_80800068_chcrusher` (F3, draw) | local 0..2, 4..6 | `standard_draw`; `drawn_this_frame` → model point 6 → plate, point 4 → dust | – | – | – |
| C4 | `func_808000D4_chcrusher` (F4, update) | state, timer, latch, local | WAITING 1: 0x4FB clear → PAUSED. CRUSHING 2: `has_passed(0.75)` and `drawn_this_frame` → F5, dust_time 0.3; `has_passed(0.9)` → one-shot, `start_shake_at(axis 2, 80, 0.85, position)`, `request_constant` (rumble); `has_passed(0.48)` → WAITING or PAUSED (flag). PAUSED 3: latch off, timer += dt; pauses[`kind_value`][pause_index as i32] ≤ timer → pause_index := (i + 1) mod 4 as a float, timer 0, WAITING or CRUSHING. Then `drawn_this_frame`, latch clear, CRUSHING → F6; `drawn_this_frame` → F7; `update_loop_sound` **every frame** with enable = dust_time > 0, dust_time −= dt while above 0 | **Stop**: the float index's conversion | states; flag; `kind_value` 0..2 | – |
| C5 | `func_80800394_chcrusher` (F5) | – | `create_from_script(dust, None, …, dust script)` | – | – | – |
| C6 | `func_808003E4_chcrusher` (F6) | latch | the main player's anchor 5 (`main_player_anchor`) against `plate` ± the box's half sizes + 25: x between, y above the plate, z below the maximum; the C has no upper y and no lower z test [D] → latch on; `main_player_noticeable` → `main_player_send_interrupt(0x59)` | – | – | – |
| C7 | `func_80800508_chcrusher` (F7) | – | `main_player_push_out_of_box(low, high)` from the plate (z half + 25, height + 1000); the sensed player's position is read before it and not used | – | – | – |
| C8 | – | – | – | – | – | – |
| C9 | `func_808005C0_chcrusher` (F9) | – | nothing | – | – | – |
| C10 | `func_808005C8_chcrusher` (F10) | ids, +0x34, position, state | `kind_value` := variant 0x32/0x33/0x34 → 0/1/2 (written as the ids halfword: `set_kind_value`); +0x34 := 0 (local word 7: `pause_index`); z := −365; y := 10; `start_animation(1)`; `set_timer` | – | variants | – |
| C12 | `func_80800684_chcrusher` (F12) | local 0..2 | `TOUCHED` in state 2: touch := the player's position; touch.z < −50 → touch.x −= 50; `main_player_hit(6, HitSource::Point(touch))` [`func_80090494`; a hit kind, not an interrupt] | – | – | – |
| C13 | `func_80800734_chcrusher` (F13) | state, rotation z | variant 0x32: `update_loop_sound`, `main_player_push_out_of_box(the ROM box)`; 1 and 0x4FB → 2; 2 and clear → 1; 2: rotation z += target_yaw | – | – | – |
| C14 | `func_80800838_chcrusher` (F14) | target_yaw, position, rotation z | target_yaw := dt × ±240 (by variant); position rows; the variants other than 0x32 also turn rotation z by 22.5 | – | – | – |
| C16 | `func_808008FC_chcrusher` (F16) | state, behaviour 27 (`animates`) | loop; 0x4FB → state 2, `animates` on; else state 1, off; the speed (144 or 504) and the duration (33 or 9.43) by **flag 0**, not by the state; `main_player_stable` and the player's x in (−2300, 2000) and z < 0 → `main_player_move_to(position − x × speed × dt)`; `set_duration` | – | flag 0, the range's edges | – |
| C17 | `func_80800A98_chcrusher` (F17) | position | (0, −10, 0) | – | – | – |
| C18 | `func_80800ACC_chcrusher` (F18) | – | nothing | – | – | – |
| C20 | `func_80800AD4_chcrusher` (F20) | – | `switch::bind_timed(0x4FB)` | – | – | – |
| C22 | `chcrusherboulder_entrypoint_0` (F22) | – | – | – | – | descriptor: update and alternative update F29, draw F23, on remove F32, first update F31, message F37 |
| C23 | `func_80800000_chcrusherboulder` (F23, draw) | block 1 | effect present → `set_env_colour(alpha, 255, alpha, 255)` from `MagicEffect::alpha`; the position moved by (0, 150, 0) turned by (−pitch, yaw, roll) (`vec3::rotate_xyz`) and then 150 down; effect → `apply_magic_tint`; `set_standard_draw` [`func_80101870`]; position restored; effect → `draw_magic_effect` | – | effect or none | – |
| C24 | `func_80800100_chcrusherboulder` (F24) | the position (y raised and restored) | the effect's frame at a position: `update_magic_sphere(effect, 225, 0, 25, position, offset row, rotation row)`, `update_magic_effect`, `set_magic_light_position` 300 above the position (was read as a dust emitter) | – | – | – |
| C25 | `func_808001CC_chcrusherboulder` (F25) | block 1 | `fade_in_magic_effect(3.0)`, then C24 at the actor's position | – | – | – |
| C26 | `func_80800210_chcrusherboulder` (F26) | rotation, timer | timer < 20 → `set_path_speed(80)` [`func_80105A9C`], `follow_path` [`func_80105834`], the rotation saved before and restored after; then each of the three angles += `next_float_in(−0.25, 0.25)`, held in ±10 | – | – | – |
| C27 | `func_80800338_chcrusherboulder` (F27, inside) | states 2..7, 12; local word 7 (the gap), word 3; behaviour 30 | see "C27's arms" below | – | each state | – |
| C28 | `func_8080087C_chcrusherboulder` (F28, outside) | states 1, 8, 11 | 1: `replace_progress_flag(MUMBO_SPELL_ASKED, false)` was set → F30(8). 8: F26, F25; timer > 0 → −= dt; else once (`kind_latch_2`) `queue_reward`. 11: timer −= dt; > 0 and bit 1 of the frame counter clear and `next_unit() < 0.3` → F35 | – | – | – |
| C29 | `func_808009C0_chcrusherboulder` (F29) | behaviour 29 | `keep_out_of_sphere(position, 150, 240, 0xA)`; behaviour 29 (`kind_behaviour_bit_29`) → F27 else F28 | – | – | – |
| C30 | `func_80800A1C_chcrusherboulder` (F30, set state) | block 1, local word 3, flags | `start_animation(state)`; then the arms below | – | each state | – |
| C31 | `func_80800D3C_chcrusherboulder` (F31) | scale, behaviour 29 | scale 0.7; behaviour 29 := map 0xCB. Inside: 0x4FF set or 0x4FC clear → `mark_for_deletion`; 0x4FD → F30(6); else pod shot 2 (0x4FB set) or 0, flags 0x2820, F30(2). Outside: 0x4FF set → `replace_progress_flag(0x500, true)` was clear → F30(11), else delete; 0x4FC set → delete; 0x4FD set → delete | – | each flag branch | – |
| C32 | `func_80800ED0_chcrusherboulder` (F32) | block 1, local word 3, flag 0 | block 1 present → `free_magic_effect(1)`; `stop_loop_sound`; local word 3 := `stop_source(handle)` [D, Q-5d4-6]; **clears flag 0** | – | – | – |
| C33 | `func_80800F38_chcrusherboulder` (F33) | local word 7 | every fourth frame (`frame_masked(3)` is 0): at the ROM point, twice: z := −325 + gap, then −325 − gap; `next_unit() < 0.6` → F34; z 25 further out; one unused `next_unit()`; F36. Then every frame `update_loop_sound(on, grind)` | – | – | – |
| C34 | `func_80801064_chcrusherboulder` (F34) | – | a new emitter by `run_particle_script(None, position, None, 1.0, dust)`, then the second script on it by the side (z < −325 or not); the scale argument is not used | – | – | – |
| C35 | `func_808010EC_chcrusherboulder` (F35) | – | `create_from_script(ROM point, None, 1.0, 3, sparkle)` | – | – | – |
| C36 | `func_80801128_chcrusherboulder` (F36) | – | a new emitter by the debris script at the position, `set_emitter_asset(0x9DD)`, `spawn_particles(1)`; the scale argument is not used | – | – | – |
| C37 | `func_80801184_chcrusherboulder` (F37) | flag 0x4FC | `SHOT_END`: 6 → set 0x4FC, `start_cutscene(0xCB, 0x19)`, reply 3; 0, 2 → `end_cutscene`, 3; 4 → `main_release_pod(keep view)` [ep15], `start_cutscene(0xC7, 0x19)`, 4; 8 → `in_cutscene_map` → `end_cutscene`, 3; else `in_cutscene` → `end_cutscene`; `main_release_pod`, `mark_for_deletion`, 4; other shots 3. Other messages 0 | – | each shot | – |

**C27's arms** (fall-throughs as in the C: 5 into 7):

| State | What it does |
|---|---|
| 2 | C24; y > 5 → y −= 210 × dt; else latch off, timer 0, F30(3) |
| 3 | C24; y := 15; gap := 0; F30(5) if 0x4FB is set, else F30(4); set 0x4FD and `MUMBO_SPELL_DONE` (0x9DF) |
| 4 | C24; the effect's `intensity` ≤ 0.02 → `free_magic_effect`, `set_draw_layer(0)`, F30(6) |
| 6 | 0x4FB set → pod shot 4 / 0x4030, F30(7) |
| 5 | as 4, but F30(7); then always arm 7 |
| 7 | x < −2850 → F30(12). x < −1900: the gap += 2 while x > −2350 and gap < 500, else −= 2 while above 0; z > −325 and `next_unit() < 0.4` → z −= `next_float_in(4, 8)`, roll := −`next_float_in(2, 8)`; z < −375 likewise the other way; behaviour 30 set (slow): x −= 144 × dt × `next_float_in(0.2, 0.3)`, word 3 := `update_source(handle, position, on, roll sound, positional from territory bit 0)`, `next_unit() < 0.2` → clear it; clear: x −= 144 × dt × `next_float_in(0.9, 1)`, `next_unit() < 0.2` → set it; then F33; once per latch the ramped rumble `request(0, 1, 1, 6.5)`. Else x −= 144 × dt |
| 1, 12, other | nothing |

**C30's arms** (block 1 is the Mumbo effect):

| State | What it does |
|---|---|
| 2 | y := 750; `create_magic_effect(1, 25, spell_target(MumboPad(1)))`, `reset_magic_effect`, `fill`, `begin_fade_in(0.1)`, `set_tint(0x80, colour row)`, `set_draw_layer(2)`, `randomise(250)`, `create_magic_light` 300 above with the two rows |
| 3 | one-shot, `start_shake_at(axis 0, 10, 0.8, position)` |
| 4, 5 | `begin_fade_out(0.5)` |
| 6 | y := 15 |
| 7 | set 0x4FF, set **flag 0**, behaviour 30 off |
| 8 | `create_magic_effect(1, 45, …)`, `reset_magic_effect`, `set_scale(0.65)`, `begin_fade_in(3)`, `set_tint`, `set_draw_layer(2)`, the light as 2; F26; pod shot 6 / 0x4810; timer 22.5 |
| 11 | pod shot 8 / 0x2830; `visible` off; timer 3; F35; `send_to_actor_id(0x180, 0x0A, 0)` (`collectibles::jiggy::bits::messages::SHOW_PIECES`, PC-5d4-4); one-shot at a ROM point |
| 12 | `stop_loop_sound`; word 3 := `stop_source(handle)` [D, Q-5d4-6] |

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
the porter from C27's and C30's arms).

## 5. Functions (ids F)

| Id | Original | Rust item | Kind |
|---|---|---|---|
| F1–F21 | `chcrusher_entrypoint_0` … `func_80800AD4_chcrusher`: crusher.c's 20 (C1–C20, by the numbers in §2; F8 unused) | `crusher_*`, `rotating_part_*`, `conveyor_*`, `switch_*`, `marker_*` (declared) | ported |
| F22–F37 | `chcrusherboulder_entrypoint_0`, `func_80800000_chcrusherboulder` … `func_80801184_chcrusherboulder`: crusherboulder.c's 16 (C22–C37) | `boulder_*` (declared) | ported |

36 functions, all ported; none merged or dropped.

## 6. The cut

One module, two TUs (the mapping's target). F27 is long (~270 lines):
cut by state into private helpers (one per arm), the fall-throughs as
calls of the next arm's helper (PORTING_GUIDE §6.3).

## 7. Idioms

K5; F30's Mumbo calls in the C's order; the loop's handle per Q-5d4-6.

## 8. Names (ids N)

Flags 0x4FB (`CRUSHER_SWITCH`, p), 0x4FC, 0x4FD, 0x4FF, 0x9DE, 0x9DF;
0x500, 0 (`FLAG_0`, D-W5-82); maps 0xCB, 0xC7; actors 0x17A–0x17E, 0x180, 0x386; interrupt 0x59, hit kind 6; the
crushers' variants 0x32..0x34.

## 9. For the specification and the adapter

The pause index as a float (C4); the boulder's state arms and
fall-throughs (C27, C30); flag 0 set in F30 [D].

DEVIATIONS row (P1-09, Q-5d4-6): F30 writes only byte 0 of local word 3
(the loop handle); the C's float copy leaves stack contents in bytes
+0x25..+0x27, which cannot be derived; the adapter does not compare
those three bytes after F30 (O10). The porter checks the assembly.
**Plan check 5d-4:** the same float copy of the byte is in F27 (state 7)
and F32; the same DEVIATIONS row and exclusion cover all three (PC-5d4-6,
D-W5-103).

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

- **PC-5d4-4** (plan check 5d-4): the constant for 0x0A to the jiggy
  bits' container (C30, state 11): see `PC_5d-4.md` §6.
  **Answered (provisional, D-W5-103, 2026-12-23):** the private `SHOW_PIECES` becomes
  the public `collectibles::jiggy::bits::messages::SHOW_PIECES` and the
  boulder imports it. Local hunk on main, made by this unit:
  `crates/bt-game-content/src/collectibles/jiggy/bits.rs` (the constant
  moves into `pub mod messages`; its user there switches).
- **PC-5d4-6** (plan check 5d-4): Q-5d4-6's answer names F30 only;
  F27 and F32 write the same junk bytes: see `PC_5d-4.md` §6.
  **Answered (provisional, D-W5-103, 2026-12-23):** one DEVIATIONS row for F27, F30 and
  F32; the adapter excludes the three bytes after each (§9).

## 12. Checks

`cargo check` clean. Not checked: F27's arms in full detail (the porter
reads them from the C per arm).
