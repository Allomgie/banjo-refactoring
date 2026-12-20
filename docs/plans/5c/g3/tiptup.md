# Plan: `actors::npc::tiptup` (from `ch/tiptup.c`, decomp `dd255b2`)

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

Group 5c-3, unit 5 of 7. Group conventions, flag views, messages and
demand: `oogle_boogles.md` §0.

## 1. Summary

Tiptup (0x358) in Jolly Roger's Lagoon asks for his egg to be hatched;
the egg (0x35A) asks the player standing on it to hatch it (interrupt
0x53, answered by Kazooie's hatch state, which sends `HATCH`); the baby
turtle (0x359) comes out, Tiptup frames the scene, the player shoots
the baby with an egg, Tiptup dives and swims off along a path and jiggy
0x20 appears on the dialog step. 25 functions in one module (the
mapping's target `tiptup`), with the baby's and the egg's hooks in the
inline modules `baby` and `egg`.

## 2. Contract (ids C)

Tiptup's local block is `TiptupLocal` (T1): the loop sound's source
(byte +0x28) and the shot phase (+0x2C). The baby's and the egg's local
block is `DrawnPointLocal` (T2: bone 4's drawn point). All three keep
their section in `kind_value` (ids 8..0) and link by `partner` (+0x3C):
Tiptup → baby, baby → Tiptup, egg → baby.

| Id | Original | Reads / writes | Calls, in order | Raw values | Domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|
| C1 | `chtiptup_entrypoint_0` .. `_2` | – | – | descriptors: Tiptup (update the standard, alternative update C2, on remove C4, first update C3, message C5); baby (standard update, alternative update C16, first update C17, message C18, the standard `func_80108ED0` slot); egg (update and alternative update C21, first update C22, message C23) | – | registry rows | – |
| C2 | `80800024` (Tiptup alternative update) | state, timer | `deflect_projectiles(position, 250, 0, 70, 0xE)`; C10. **1** C6. **4** one-shot at 0.7 → C9(position, position, 8, 1.5, row); stopped → `play_animation(5)`, `clear_activity_radius(actor, true)`. **5** not `at_path_end` and `count_down_repeating(timer, 2.4)` → one-shot; not `func_8001210C(3)` → extra := `path_progress` < 0.45 ? none : row; point := position + 50 along the yaw, y − 40; C9(position, point, 3, 1, extra); the standard path step; `update_loop_sound(position, not at_path_end, row)` | – | states of T4 | – | – |
| C3 | `80800200` (Tiptup first update) | `kind_value`, partner | `is_spawned(jiggy 0x20)` and not ending → `mark_for_deletion`, return; section := `section_of`; `probe_section_floor(section, false)`; baby := `first_of_id(0x359)` → partner := its marker; `set_path_speed(400)`; ending → `play_animation(6)` | – | – | – | – |
| C4 | `808002C8` (on remove) | local source | source := `stop_loop_source(source)` (`audioloop_3`) | `s32` without `return` | – | – | – |
| C5 | `808002F4` (Tiptup message) | local | `DIALOG_ENDED` → C8. `DIALOG_STEP` → C7. `DIALOG_CAMERA` → `set_shot_scaled(framing, scale)`. `DIALOG_SHOT` → C11. `SHOT_END` arg 4 → C12, `mark_marker_for_deletion(partner)`, `mark_for_deletion(own)`, → 4; other args → 3. `ACTIVATED` → source := 0. `RESOLVE_DIALOG` low half 1, 3 → flag 0xBD ? 0xFF8 : 0xFF7; 2 → 0xBD ? 0xFF8 : 0x104F; others → 0. `RESOURCES_ACQUIRED`, `_RELEASED` → 1. Others 0; handled 1 | – | – | – | – |
| C6 | `808004C4` (talk on approach) | – | `approach_by_form(position, rules, texts)` some and role ≠ `OTHER_FORM` → C13(2, 0) | – | – | – | – |
| C7 | `80800534` (dialog step) | – | C15(0x40, 0); `spawn_collectible(jiggy 0x20, None, 0, None)` (on every step: no dialog test, as the C) | `s32` without `return` | – | – | – |
| C8 | `80800578` (dialog ended) | state | 0xFFA → `set_control_lock(main, 0)` (`main_player` gets the actor, unread [D]), `play_animation(4)`, C14(4, 0x30). Others → phase ≠ 0 → C12; `play_animation(flag 0xBE ? 3 : 1)` | K&R `int` without `return` | – | – | – |
| C9 | `80800614` (bubbles) | – | emitter := `particle_emitter(kind)` (`func_800B53A4`); `run_particle_script(emitter, from, to, speed, bubbles)`; extra some → the same with extra; `release_emitter(emitter, kind)` (`func_800BA22C`) | – | – | – | – |
| C10 | `80800694` (animation sounds) | local source | `animation_id()` (the actor missing [D]): 0x18A → one-shots at 0.7, 0.35; one at any. 0x189 → `first_passed(marks)` → source := source or a new one (`audioquick_1`); `play_row_at(source, position, row)` | – | – | – | – |
| C11..C15 | `80800774`, `808007CC`, `80800808`, `808008B4`, `80800934` | local shot | 5c-5's F-S5, F-S1, F-S2, F-S3, F-S4 with jolly's phase-3 arms; owner 0x16; F-S3 with `speaker: None`; the pod calls with an unread extra argument [D]. **F-S4 stores 3 (`HELD`) where jolly's stores 1**: Tiptup passes `after: HELD` (P1-04, Q-5c3-1 (a)) | – | – | – | – |
| C16 | `808009B4` (baby alternative update) | state, flags, local | bone 4's point (`skeleton_3`) found → `place_shadow(point, 0.8)`. **1** return (no tail). **2** C19; stopped → `play_animation(3)`, collidable on (`func_8010A590`), Tiptup := `actor_of_marker(partner)`, `set_control_lock(main, 0)`, `say(Tiptup, 0xFF9, 0xC, Tiptup's position, 0x54)`. **3, 7** `has_passed(0.2)` → `kind_latch_2` toggled; set → one-shot. **4** one-shot at 0.4; stopped → `play_animation(5)`, `clear_activity_radius(actor, true)`, set flag 0xBE, Tiptup: `play_animation(3)`, one-shot, C13(Tiptup, 3, 1), `say(0xFFA, 0x46, …, 0x54)`, `clear_activity_radius(actor, true)`. **5** C20; `set_path_speed(curve(timer, speeds, 3) × 200)`; `follow_path_to_end`. **6** C19; stopped → 7. Tail: `attack_on(main, own)` ≠ 1 → `push_out_of_sphere(main, point, 0, 30)` | – | – | – | – |
| C17 | `80800C70` (baby first update) | `kind_value`, visible | flag 0xBE and not ending → `mark_for_deletion`; else section, probe floor; ending → 6; flag 0xBD → 3, collidable on; else 1, `set_active(false)`, `visible` := false; `set_snap_to_floor`; `set_shadow_at_spawn(true)` | K&R | – | – | – |
| C18 | `80800D78` (baby message) | partner | `SHOT` → `set_control_lock_at(main, 2, position)`, collidable off, `play_animation(4)`, `clear_activity_radius(actor, true)`, `start_track(0xE)`, 1. `ACTIVATED` → Tiptup found → partner := its marker; 1. Others 0 | – | – | – | – |
| C19 | `80800E2C` | – | one-shots at the point at 0.02, 0.14; one at any | `int` without `return` | – | – | – |
| C20 | `80800E9C` (swim effects) | timer | `count_down_repeating(timer, 2.2)` → one-shot at the point; one-shot at 0.1 → three points (the point's x, z with the position's y): mid + 20 along the yaw, y − 10; left and right + 10 along yaw ± 70; C9(left, mid, 1, 0.5, row), C9(right, mid, …) | – | – | – | – |
| C21 | `80800FE8` (egg update) | state | bone 4's point (`drawn_point`) → `place_shadow(point, 1)`. **1** slot := `slot_standing_on(own)`; ≠ −1 → `interrupt_with_marker(slot, INTERRUPT_LIFT, own)` (4c's interrupt table, P2-29); return. **2** stopped → `play_animation(3)`, set flag 0xBD. **3** `push_out_of_sphere(main, point, 30, 80)` | – | – | – | – |
| C22 | `808010CC` (egg first update) | `kind_value` | section := `section_of` (called without the actor [D]); probe floor; ending → 4, return; flag 0xBD → collidable off, 3; else `set_prop_flag`, 1 | – | – | – | – |
| C23 | `80801180` (egg message) | partner | `HATCH` → target := position + 150 along yaw + 40; `func_800F77E8(main, target)` (4c); `set_control_lock_at(main, 2, position)`; `play_animation(2)`; collidable off; baby := `actor_of_marker(partner)`, Tiptup := baby's partner; `clear_prop_flag`; baby: `play_animation(2)`, `set_active(true)`, `visible` := true; set flag 0xBC; C14(Tiptup, 0xB, 0x820). `ACTIVATED` → partner := the baby's marker or none. `SHOT` → Tiptup found in state 1 → `say(Tiptup, 0x1045, 0xE, …, 0x54)`, `play_animation(Tiptup, 2)`. Others 0; handled 1 | the partner unwrapped: the baby is placed with the egg (O3 note) | – | – | – |

Exceptions: none to O6/O7. **O9**: none. Random: none (C2's
`func_8001210C(3)` is a frame test, no draw).

## 3. State (ids T)

None in `Content`.

## 4. Types (ids T)

Declared in `workers/p5/g5c3/src/npc/tiptup.rs`: T1 `TiptupLocal`, T2
`DrawnPointLocal`, T3 `TiptupData`, T4 `states` (WAITING 1, EGG_SHOT 2,
PROUD 3, DIVES 4, SWIMS_OFF 5, CREDITS 6), `baby::states` (IN_EGG 1,
HATCHING 2, HATCHED 3, SHOT 4, SWIMS 5, CREDITS 6, CREDITS_IDLE 7),
`egg::states` (WHOLE 1, HATCHING 2, SHELL 3, CREDITS 4), `TIPTUP_SHOT`
(owner 0x16). Interrupt 0x53 is 4c's `INTERRUPT_LIFT` (P2-29), not
declared here.

## 5. Functions (ids F)

| Id | Original | Rust item | Kind | Row | |
|---|---|---|---|---|---|
| F1..F3 | `chtiptup_entrypoint_0` .. `_2` | `tiptup_info`, `baby_info`, `egg_info` | ported | C1 | fixed |
| F4 | `80800024` | `alternative_update` | ported | C2 | fixed |
| F5 | `80800200` | `first_update` | ported | C3 | fixed |
| F6 | `808002C8` | `on_remove` | ported | C4 | fixed |
| F7 | `808002F4` | `on_message` | ported | C5 | fixed |
| F8 | `808004C4` | `talk_on_approach` | ported | C6 | fixed |
| F9 | `80800534` | `dialog_step` | ported | C7 | fixed |
| F10 | `80800578` | `dialog_ended` | ported | C8 | fixed |
| F11 | `80800614` | `emit_bubbles` | ported | C9 | fixed |
| F12 | `80800694` | `animation_sounds` | ported | C10 | fixed |
| F13 | `80800774` | `answer_dialog_shot` → F-S5 | merged | C11 | fixed |
| F14 | `808007CC` | `end_shot` → F-S1 | merged | C12 | fixed |
| F15 | `80800808` | `frame_for_dialog` → F-S2 | merged | C13 | fixed |
| F16 | `808008B4` | `start_node_shot` → F-S3(…, None) | merged | C14 | fixed |
| F17 | `80800934` | `start_fixed_shot` → F-S4(…, after: `HELD`) (P1-04) | merged | C15 | fixed |
| F18 | `808009B4` | `baby::alternative_update` | ported | C16 | fixed |
| F19 | `80800C70` | `baby::first_update` | ported | C17 | fixed |
| F20 | `80800D78` | `baby::on_message` | ported | C18 | fixed |
| F21 | `80800E2C` | `baby::hatch_sounds` | ported | C19 | fixed |
| F22 | `80800E9C` | `baby::swim_effects` | ported | C20 | fixed |
| F23 | `80800FE8` | `egg::update` (both update slots) | ported | C21 | fixed |
| F24 | `808010CC` | `egg::first_update` | ported | C22 | fixed |
| F25 | `80801180` | `egg::on_message` | ported | C23 | fixed |

25 originals, 25 entries. The shot wrappers take Tiptup's index (the
baby and the egg call them with their partner).

## 6. The cut

`tiptup.rs` (the mapping's one target) with the inline modules `baby`
and `egg` for the two other kinds' hooks; `TiptupData` in
`Content::npc`. 638 lines of C.

## 7. Idioms

- Partners resolved with `actor_of_marker` each time (as the C), no
  cached index.
- The egg's two update slots name one function (one `fn` in both fields,
  as 5c-5's jolly).

## 8. Names (ids N)

N1 flags 0xBC (`JRL_TIPTUP_EGG_HATCHED`), 0xBD (`JRL_TIPTUP_BABY_OUT`),
0xBE (`JRL_TIPTUP_BABY_SHOT`) (by the code's use; kept, the author may
rename: P2-22). N2 jiggy 0x20. N3 dialogs 0xFF7..0xFFA, 0x104F, 0x1045.
N4 voice 0x54. N5 interrupt 0x53: 4c's `INTERRUPT_LIFT`, provisional
(P2-29, Q-5c3-5).

## 9. For the specification and the adapter

- C11..C15: Tiptup's phase reaches 3 (C15), so the phase-3 arms of
  jolly's copies are observable here; the adapter covers phases 0..3.
- C16 state 1 returns before the push-out tail (kept).

## 10. Considered and rejected

- A private copy of F-S4 for Tiptup: one stored constant differs; the
  shared helper with a parameter (Q-5c3-1 (a)) keeps one body.
- Separate modules `tiptup_baby`, `tiptup_egg` outside the mapping's
  target: inner modules suffice.
- `HATCH_REQUEST` for interrupt 0x53 (the planner's name, by the egg's
  reason): P2-29 names it by the player's reaction, `INTERRUPT_LIFT`.

## 11. Open questions

- **Q-5c3-1** (against 5c-5's F-S4): Tiptup's fixed shot stores phase 3
  where jolly's stores 1. (a) F-S4 gains `after: ShotPhase` (jolly
  passes `SHOT`, Tiptup `HELD`; recommended); (b) Tiptup keeps a
  private copy. Also: 5c-5's note "no kind writes 3" no longer holds.
  **Answered (2026-12-12, P1-04):** (a): 5c-5's F-S4 gains
  `after: ShotPhase` (jolly passes `SHOT`, Tiptup `HELD`); 5c-5's note
  is corrected.
- **Q-5c3-5** (name, with 5c-2): interrupt 0x53 is the egg's request to
  the player standing on it; 5c-2 names it `INTERRUPT_LIFT`
  (provisional) for its own sender. Planned `HATCH_REQUEST`; one name
  for 4c's interrupt table.
  **Answered (2026-12-12, P2-29):** against the planner: one name in 4c's
  interrupt table by the player's reaction, provisional `INTERRUPT_LIFT`
  (the player is the only receiver; wave-4 change: part A's work item);
  `HATCH_REQUEST` moves to §10.
- `func_800F77E8` (C23, 4c g3 row C18), `func_8001210C` (C2),
  `func_800B53A4`/`func_800BA22C` (C9): provisional names (§0.6).

## 12. Checks

- [x] 25 functions, 25 entries
- [x] random draws: none
- [x] no values of initialised data quoted
- [x] declarations in the scratch crate (`src/npc/tiptup.rs`); `cargo check` passes
