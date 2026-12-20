# Plan: `actors::npc::bottles::family`, `::bottles::dead` (from `ch/bottles/family.c`, `ch/bottles/dead.c`, decomp `dd255b2`)

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

Group 5c-3, unit 3 of 7. Group conventions, flag views, messages and
demand: `oogle_boogles.md` §0.

## 1. Summary

Bottles' family in Jinjo Village: three kinds 0x43B, 0x43C, 0x43D
(`chbottlesfamily_entrypoint_0..2`; the mapping guesses Mrs Bottles,
Speccy and Goggles, unverified: Q-5c3-2). 0x43B and 0x43D stand and talk
on approach; 0x43C wanders a route and talks; the dialog 0x1501 hands
over to the Tower of Tragedy cutscene (map 0x142, cutscene 0x66), the
dialog 0x1503 teaches ability 0x2B. `bottles::dead` is Bottles' body
(0x4BC): a scaled model with one part hidden. 28 functions: `family`
24, `dead` 4.

## 2. Contract (ids C)

The family keeps its dialog-shot phase in the ids word's nine bits
(`kind_value`, as 5c-5's cheato and King Jingaling). 0x43C's data block
0 is `WandererBlock` (T1: the route state, the sound timer at +0xC); its
local word 3 (+0x24) is the walking speed (T2). Block 1 of each kind is
the expression (`expression_of`, `_suexpression_entrypoint_20`).

| Id | Original | Reads / writes | Calls, in order | Raw values | Domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|
| C1 | `chbottlesfamily_entrypoint_0` .. `_2`, `chbottlesdead_entrypoint_0` | – | – | descriptors: 0x43B (update C3, first update C2, message C11, on remove C12), 0x43C (C5, C4, C6), 0x43D (C10, C9, C11, C12); alternative update the standard path step, draw the standard draw | – | registry rows | – |
| C2 | `80800024` (0x43B first update) | scale, `kind_latch` | `set_scale(scale / 3)`; latch := true; `ending_cutscene_runs` → `play_animation(5)` (the call passes the actor, unread [D]) | – | – | – | – |
| C3 | `80800080` (0x43B update) | – | `deflect_cylinder(position, scale × 50, scale × 50, 10)`; `play_one_shot_at_any(row, marks)`; `update_expression(expression_of, own, None)`; state 1 → C15(talk_43b) | – | – | – | – |
| C4 | `80800124` (0x43C first update) | block, timer | `start_route(route, position)`; sound timer := `random_f32_in(2.5, 5)`; timer := `random_f32_in(5, 10)` (**two draws**); ending → `play_animation(5)` | – | – | – | – |
| C5 | `808001B0` (0x43C update) | block, timer, target yaw, speed | deflect (as C3); expression. **1** C8; C7 false and `count_down(timer)` → C25. **2** target yaw := `yaw_to_player`; `turn_yaw(0.1, 4, 120)`. **3** `countdown(sound timer)` → `play_one_shot`, sound timer := `random_f32_in(2.5, 5)`; `play_footsteps(None)`; `aim_route(route, yaw, target yaw, 200, 0x401)`; `pick_route_node(route, next node, 7, 0.7, 8, 12)`; `steer_on_route(route, next node, 0.1, 4, 120)`; speed := `step_toward(speed, 200, frame × 300)`; `move_actor(0x1305)`; C7 false and `count_down(timer)` → `play_animation(1)`, timer := `random_f32_in(5, 10)`. **4** `play_footsteps(None)`; `turn_yaw(0.1, 4, 120)`; C7 false and `facing_target(10)` → `play_animation(3)`. **5** C8 | – | states of T5 | – | – |
| C6 | `8080046C` (0x43C message) | – | `ACTIVATED` → C11 (called with the actor only: the message and argument registers still hold 0x95 and the argument [D]), `reset_route`, → 1; others → C11's result [D as before] | – | – | – | – |
| C7 | `808004B4` (talk, 0x43C) | Content T4 | flag 0x3B → false; T4's first dialog := flag 0x1A5 ? 0x1539 : 0x1501; → C15(T4's record) | `int` without `return` on this path: the assembly leaves C17's result in v0 (checked) → its result | – | – | – |
| C25 | `80800520` (turn around) | target yaw, state, timer, speed | target yaw := yaw; `aim_route(route, yaw, yaw + 180, 200, 0x401)` false → `play_animation(3)`, else 4; timer := `random_f32_in(5, 10)`; speed := 0 | K&R | – | – | – |
| C8 | `808005D0` (idle sound) | – | `play_one_shot` at 0.08 (audioquick 3) | – | – | – | – |
| C9 | `80800600` (0x43D first update) | – | ending → `play_animation(5)` | `s32` without `return` | – | – | – |
| C10 | `80800630` (0x43D update) | `loop_sound` (+0x5F) | deflect (as C3); expression; state 1 → C15(talk_43d); `first_passed(marks)` → source := `loop_sound` or a new one (`audioquick_1`), `play_row_at(source, position, row)` (`func_800C4350`); `play_one_shot_at_any(row, marks)` | – | – | – | – |
| C11 | `80800720` (message, all three) | – | `DIALOG_ENDED` → C13(halves). `DIALOG_STEP` → C14(halves). `DIALOG_CAMERA` → C17. `DIALOG_SHOT` → C18(low, high unsigned). `ACTIVATED` → `acquire_expression(1, C16 as i16)`, `set_look_limits(60, 20)`, `set_range(1000)`. `PRE_DRAW` → `set_model_part(3, kind_latch)`, `standard_pre_draw`. Others 0; handled 1 | K&R | – | – | – |
| C12 | `8080086C` (on remove) | – | `release_expression(1)` | – | – | – | – |
| C13 | `8080088C` (dialog ended) | phase | 0x1503 → C19, `teach_ability(0x2B)`, `start_track_if_free(0xE)`. 0x1501 → C19, `start_cutscene(0x142, 0x66)`. Others → phase ≠ 0 → C19. Then 0x43C → `chance(0.5)` (**one draw**) → C25; else `start_animation(1)`, timer := `random_f32_in(5, 10)` × 0.5. Others → `start_animation(1)` | K&R | – | – | – |
| C14 | `8080099C` (dialog step) | – | dialog 0x1501 or 0x1539, step 1 and not `func_800C07F4()` (4b g4) → C21(4, 0x2020) | `s32` without `return` | – | – | – |
| C15 | `808009F0` (talk on approach) | phase | r := `approach(position, record)`; r some and ≠ 0x1208 → C20(3, 0); → r some | K&R | – | – | – |
| C16 | `80800A44` (expression model) | – | `actor_id()` 0x43C → 0xB0; 0x43D → 0xB1; others → 0xAF | the id read from the ids word [D: as 5c-2's C27] | – | – | – |
| C17 | `80800A84` (frame the dialog camera) | – | 0x43D → `set_shot_scaled(framing 2, scale)`, `set_shot_direction(rotation)`; 0x43C → `set_shot_scaled(framing 1, scale)`, `set_shot_direction((0, yaw_to_player, 0))`; 0x43B → `set_shot_scaled(framing 0, scale × 3)`, `set_shot_direction(rotation)`; then `set_shot_position(position)` | other ids: only the position | – | – | – |
| C18 | `80800B64` | phase | 5c-5's F-S5 (frame with 2, 1 unless framed) | K&R `int` | – | – | – |
| C19 | `80800BC0` | phase | 5c-5's F-S1 (the leave call with an unread second argument [D]) | – | – | – | – |
| C20 | `80800C08` (focus) | phase | phase 0 → `main_enter_pod(own, 0x18, 0)` (fourth argument unread [D]); 0, 1 → `main_set_pod_camera_kind(DIALOG)`, phase := 2, C17, `place_at_player`; 0..2 → `main_set_dialog_shot(shot, variant)`. No arm for 3 | the setters' order: scaled, direction, position (jolly: scaled, position, direction) | – | – | – |
| C21 | `80800CA4` | phase | 5c-5's F-S3 without speaker, no arm for 3 | – | – | – | – |
| C22 | `80800000_chbottlesdead` (first update) | scale | `set_scale(scale × 0.15)` | – | – | – | – |
| C23 | `80800034_chbottlesdead` (update) | – | `push_players_out` (called without the actor: the register still holds it [D]) | – | – | – | – |
| C24 | `80800054_chbottlesdead` (draw) | – | `set_model_part(3, 0)`; `standard_draw` | `s32` without `return` | – | – | – |

Exceptions: none to O6/O7. **O9**: none. Random: C4 (two
`random_f32_in`), C5 (one per refill), C25 (one), C13 (one `chance`,
then one `random_f32_in` on the second arm).

## 3. State (ids T)

T4 `BottlesFamilyState { talk_43c: ApproachDialog }` in `Content::npc`:
0x43C's approach record, whose first dialog C7 writes (K6; initial
value the ROM's).

## 4. Types (ids T)

Declared in `workers/p5/g5c3/src/npc/bottles.rs`: T1 `WandererBlock`,
T2 `WandererLocal` (speed), T3 `BottlesFamilyData` (the two other
records, three framings, sounds and marks by symbol), T4 (§3), T5
`states` (IDLE 1, FACE_PLAYER 2, WANDER 3, TURN 4, CREDITS 5),
`FAMILY_SHOT` (owner 0x18).

## 5. Functions (ids F)

| Id | Original | Rust item | Kind | Row | |
|---|---|---|---|---|---|
| F1..F3 | `chbottlesfamily_entrypoint_0` .. `_2` | `family::kind_43b_info`, `kind_43c_info`, `kind_43d_info` | ported | C1 | fixed |
| F4 | `80800024` | `family::first_update_43b` | ported | C2 | fixed |
| F5 | `80800080` | `family::update_43b` | ported | C3 | fixed |
| F6 | `80800124` | `family::first_update_43c` | ported | C4 | fixed |
| F7 | `808001B0` | `family::update_43c` | ported | C5 | fixed |
| F8 | `8080046C` | `family::on_message_43c` | ported | C6 | fixed |
| F9 | `808004B4` | `family::talk_43c -> bool` | ported | C7 | fixed |
| F10 | `80800520` | `family::turn_around` | ported | C25 | fixed |
| F11 | `808005D0` | `family::idle_sound` | ported | C8 | fixed |
| F12 | `80800600` | `family::first_update_43d` | ported | C9 | fixed |
| F13 | `80800630` | `family::update_43d` | ported | C10 | fixed |
| F14 | `80800720` | `family::on_message` | ported | C11 | fixed |
| F15 | `8080086C` | `family::on_remove` | ported | C12 | fixed |
| F16 | `8080088C` | `family::dialog_ended` | ported | C13 | fixed |
| F17 | `8080099C` | `family::dialog_step` | ported | C14 | fixed |
| F18 | `808009F0` | `family::talk_on_approach -> bool` | ported | C15 | fixed |
| F19 | `80800A44` | `family::expression_model -> i16` | ported | C16 | preferred |
| F20 | `80800A84` | `family::frame_dialog_camera` | ported | C17 | fixed |
| F21 | `80800B64` | `family::answer_dialog_shot` → `dialog_shot::answer_dialog_shot` | merged | C18 | fixed |
| F22 | `80800BC0` | `family::end_shot` → `dialog_shot::end_shot` | merged | C19 | fixed |
| F23 | `80800C08` | `family::frame_for_dialog` (own; Q-5c3-9) | ported | C20 | fixed |
| F24 | `80800CA4` | `family::start_node_shot` → `dialog_shot::start_node_shot(…, None)` | merged | C21 | fixed |
| F25 | `80800000_chbottlesdead` | `dead::first_update` | ported | C22 | fixed |
| F26 | `80800034_chbottlesdead` | `dead::update` | ported | C23 | fixed |
| F27 | `80800054_chbottlesdead` | `dead::draw` | ported | C24 | fixed |
| F28 | `chbottlesdead_entrypoint_0` | `dead::dead_info` | ported | C1 | fixed |

28 originals, 28 entries. The wrappers F21, F22, F24 read the phase
from `kind_value`, call the shared helper and write it back (K5).

## 6. The cut

`bottles.rs` with the inline modules `family` and `dead` (the mapping's
two targets); `BottlesFamilyData` and T4 in `Content::npc`. 600 lines of
C.

## 7. Idioms

- Hooks of one kind carry its actor id as a suffix (kept, P2-22: the
  author may name the kinds); the three kinds share C11 and C12.
- C6 forwards to C11 with the message and the argument (the C relies on
  the registers; ported explicitly, [D]).

## 8. Names (ids N)

N1 flags 0x3B (`JV_TOWER_OF_TRAGEDY_DONE`, the comment's reading),
0x1A5 (`JV_FAMILY_SECOND_VISIT`) (kept, the author may rename: P2-22). N2 dialogs
0x1501, 0x1503, 0x1539, 0x1208 (other form). N3 map 0x142
(`JV_JINJO_VILLAGE`), cutscene 0x66, ability 0x2B (4c). N4 expression
models 0xAF..0xB1.

## 9. For the specification and the adapter

- C7: the specification fixes the result from the assembly (C17's
  result), not from the C text.
- C20's setter order differs from 5c-5's F-S2; the dialog camera's
  three fields are independent (no stop between), so the order is not
  observable; kept as the C in the own copy.

## 10. Considered and rejected

- Merging C20 into F-S2 with the framing passed in: the scale (× 3 for
  0x43B) and the direction (towards the player for 0x43C) differ from
  F-S2's actor scale and rotation; P1-04 keeps the copy (Q-5c3-9 (a)).
- One update for 0x43B and 0x43D: they differ in the talk record and
  0x43D's loop sound.

## 11. Open questions

- **Q-5c3-9** (against 5c-5's F-S2): the family's focus (C20) frames
  with its own scale and direction. (a) keep the family's own copy
  (recommended; one original); (b) F-S2 gains `scale: f32` and
  `direction: &Vec3` (every caller passes the actor's).
  **Answered (2026-12-12, P1-04):** (a): the family keeps its own copy of
  the focus (C20, F23); the other shot helpers merge into 5c-5's.
- Q-5c3-2 (names): the three kinds and the flags of N1.
  **Answered (2026-12-12, P2-22):** the provisional names are kept; the
  author renames at will.
- `func_800C07F4` (C14) has no name in 4b g4's plan rows found; provisional
  `dialog_closing()` (§0.6).

## 12. Checks

- [x] 28 functions, 28 entries
- [x] random draws named (C4, C5, C25, C13)
- [x] no values of initialised data quoted
- [x] declarations in the scratch crate (`src/npc/bottles.rs`); `cargo check` passes
