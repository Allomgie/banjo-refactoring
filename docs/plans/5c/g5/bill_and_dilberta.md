# Plan: `actors::npc::{bullion_bill, dilberta}` (from `ch/mine/prospector.c`, `ch/prisonbits.c` (Dilberta's part), decomp `dd255b2`)

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

> **Plan check 5c-5 (2026-12-22):** §2 names every original in full (tool check); names aligned to main at `29b3c97` (record `claude-workspace/wave5/coord/plancheck/PC_5c-5.md` §4): `Message::DIALOG_AIM_YOURSELF` (0x52), `Message::DIALOG_FRAME_SHOT` (0x57), `drawn_this_frame`, the flag views as 4a named them, and the other calls listed there; items missing on main are in its §5, open points in its §6 (not answered here).

Group 5c-5; shared sections in `jolly_roger.md` §0.

## 1. Summary

**Bullion Bill** in Glitter Gulch Mine mourns Dilberta: his first talk
starts the prison cutscene (map 0xB9, cutscene 12); once she is freed
(flag 0x5C) his talk spawns her at a marked point (prop 0x152) after the
dialog loop; she walks a path to him, he gives a jiggy. **Dilberta** has
three kinds: walking to Bill in the mine (`dilberta::in_mine`), a second
mine kind with no behaviour of its own (`dilberta::mine_figure`), and the
prisoner of Mayahem Temple's prison compound (`dilberta::in_prison`), who
paces her territory, talks through 5c-6's sub game, walks out when the
door opens (flag 0x514), thanks the player and leaves along a path,
setting 0x5C. 37 functions: Bill 16, Dilberta 21 (9 in `prospector.c`,
12 in `prisonbits.c`). Four of Bill's are entries of `dialog_shot`
(§0.5); two Dilberta sound helpers of the two TUs merge into one.

## 2. Contract (ids C)

**Bill.** Local block T2 (`BullionBillLocal`): the talk point at +0x28
(word 4). Data block 0 T3 (`BullionBillBlock`): Dilberta's start point,
its yaw (+0x0C), the shot phase (+0x10, `ShotPhase`). Data block 1 the
expression. Views: the state; `drawn_this_frame` (activity bit 12, "drawn this
frame", §0.3). The rules record `D_8080110C` is **state** (T1, C6 writes
its `animation` byte, `D_8080111A` is the label of that byte). Bill's
`DIALOG_FRAME_SHOT` answer shifts the high half **arithmetically** (no cast in
the C, as king jingaling's).

| Id | Original | Reads / writes | Calls, in order | Raw values | Domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|
| C1 | `chmineprospector_entrypoint_0` | – | – | descriptor: update C2, alternative update `follow_path`, draw C4, on-remove C21 (Dilberta's, shared), first update C3, spawn hook `construct_from_argument`, message C5 | – | registry row | – |
| C2 | `func_80800024_chmineprospector` (update) | local, state | `update_expression(None)`; point := talk point with `y` := position's; `main_player_push_out_of_cylinder(point, 200, −20, state < 5 ? 120 : 80)`; `drawn_this_frame` → `place_shadow(actor, point, scale)`. State 1: `set_look_pause(1)`, C7, then flag 0x5C → C6(freed texts, 7) else C6(before texts, 2). 2: `is_stopped` → `play_animation(3)`. 3: `timer_within(0.38, 0.8)` false → `set_look_pause(1)`; C8. 4: `is_stopped` → `play_animation(1)`. 5: `is_stopped` → C15(shot 3, variant 1), `start_dialog(marker, 0xF90, 0xE, talk point, 0x3F)`, `play_animation(7)`; then always `play_one_shot_at(position, arrival sound, 0.8)`. 6: C9, C6(reunited texts, 7). 7, 8: C9. Others: nothing | the radius chosen on the state number as `i32` | states 1..8, others | – | the results of C6 |
| C3 | `func_8080029C_chmineprospector` (first update) | local, block 0, state | talk point := position; `props_of_id(0x152)`'s first → start point := its position, start yaw := its yaw. `ending_cutscene_runs` → `play_animation(8)`, return. Flag 0x83 → `play_animation(6)` | K&R with the actor as a word | prop found or not; the flags | – | – |
| C4 | `func_80800340_chmineprospector` (draw) | local | `set_standard_draw(actor, list)`; `drawn_this_frame` → talk point := the shared point buffer's point 4 (`model_point(shared_points, 4)`, 4a g1 `BodyState::shared_points`), its `y` := position's | K&R: the C passes only the actor; the list stays in the argument registers (the first statement) [D] | drawn or not | – | – |
| C5 | `func_80800398_chmineprospector` (message hook) | block 0, state | `SHOT_END`: argument 8 → C14, reply 4; else 3. `DIALOG_ENDED` → C10(dialog high, answer low). `DIALOG_STEP` → C11(dialog high, node low). `dilberta::messages::DIALOG_CLOSED` (0x31, §0.4; sent by Dilberta in the mine at her arrival; the sender's module constant, P1-01, P1-03) → set flag 0x83, `play_animation(5)`. `AFTER_LOOP` → C12. `DIALOG_AIM_YOURSELF` → `set_shot_scaled(framing, scale)`, `set_shot_position(talk point)`. `DIALOG_FRAME_SHOT` → C13(low half, high half arithmetic). `ACTIVATED` → `acquire_expression(1, 0x3F)`, `set_look_limits(60, 20)`, phase := 0. Handled 1, others 0 | K&R; the scale passed as its bits (the callee reads the float) | messages; `DIALOG_FRAME_SHOT` arguments with bit 31 | as king jingaling's | – |
| C6 | `func_80800540_chmineprospector` (approach) | **state** `rules.animation` | `rules.animation` := the argument (before the call: the record is read by the approach); `approach_by_form(actor, talk point, rules, texts)`; none → false. `role_of_dialog(actor, dialog, texts)`: `FIRST` → C15(3, 0); `REPEAT` → C15(3, 1); true | the table passed as a word with its row count [port: a slice] | the three tables | – | the result (no caller reads it) |
| C7 | `func_808005F0_chmineprospector` | – | `chance(0.2)` → `play_one_shot_at(talk point, idle sound, 0.8)` | K&R | – | the draw is a stub | – |
| C8 | `func_80800638_chmineprospector` | – | `play_one_shot_at(talk point, talk sound, 0.03)`; `play_one_shot_at(talk point, idle sound, 0.65)` | – | – | – | the results |
| C9 | `func_8080068C_chmineprospector` | – | `play_one_shot_at_any(talk point, reunion sound, times)`; `chance(0.3)` → `play_one_shot_at(talk point, reunion sound b, 0.5)` | – | – | stub | the results |
| C10 | `func_808006EC_chmineprospector` (dialog ended) | state | 0xF90 → `spawn_collectible(JIGGY, None, 1, None)`, C16(8, 0x30), `play_animation(6)`. Else the roles of the dialog in the three tables: reunited table for own form → C14, `play_animation(6)`. Before table `FIRST` → C14, `play_animation(4)`, `start_cutscene(0xB9, 12)`. Freed table not for own form → C14, `play_animation(state == 7 ? 6 : 4)`; else nothing | K&R; C14 called with an extra argument it does not read [D]; the answer is not read | dialogs × roles | – | – |
| C11 | `func_8080084C_chmineprospector` (dialog step) | – | freed table's role for own form → C16(1, 0x30), `defer_message(actor, 0)` (→ `AFTER_LOOP`, C12) | the node is not read | – | – | – |
| C12 | `func_808008A4_chmineprospector` (spawn Dilberta) | block 0 | marker := own marker (read before the spawn); `spawn_pitched(DILBERTA_IN_MINE, start point, 0.0, start yaw)`; `copy_lighting_options(new, actor_of_marker(marker))`; `set_path_speed(new, 450)` | the spawn panics when it fails (4a g2 C6); its position conversion is the callee's stop point | – | – | – |
| C13 | `func_80800910_chmineprospector` | phase | F-S5 with F-S2(shot 2, variant 1) | – | phase 2 and not | – | – |
| C14 | `func_80800970_chmineprospector` | phase | F-S1 | K&R | – | – | – |
| C15 | `func_808009B0_chmineprospector` | phase | F-S2 (Bill's framing, the talk point) | no arm for phase 3 (§0.5¹) | phases 0..2 | phase 3 excluded | phase 3 |
| C16 | `func_80800A64_chmineprospector` | phase | F-S3 with `speaker: None` (P1-04) | no arm for phase 3 (§0.5¹) | phases 0..2 | as C15 | as C15 |

**Dilberta in the mine** (`in_mine`, entry 2; `mine_figure`, entry 1).
Data block 1 the expression. Presentation bit 13 (byte +0x7A bit 5) is
read through Dilberta's private view `already_placed` over the high bit
of `PresentationFlags::blink_state()` (bits 13..12; main has no single-bit
accessor; P1-17, Q-5c5-3; PC-5c5-4, D-W5-80). The path follower's path id (4a g2
`path_follower_state`'s ten-bit field).

| Id | Original | Reads / writes | Calls, in order | Raw values | Domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|
| C17 | `chmineprospector_entrypoint_1`, `chmineprospector_entrypoint_2` | – | – | descriptors: `mine_figure` (the empty update, alternative update `follow_path`, standard draw, first update C24, spawn hook; no message hook); `in_mine` (the empty update, alternative update C18, standard draw, on-remove C21, first update C19, spawn hook, message C20) | – | registry rows | – |
| C18 | `func_80800AF0_chmineprospector` (alternative update: the walk) | state | `update_expression(None)`; `main_player_push_out_of_cylinder(position, 60, 0, 40)`. State 1: `follow_path`; `parameter_passed(0.2)` → `start_dialog(marker, 0xF91, 6, position, 0x32)`; `parameter_passed(0.6)` → `send_to_actor_id(BULLION_BILL, messages::DIALOG_CLOSED, 0)` (0x31); `at_path_end` → `play_animation(2)`; C22. State 2: C23(mine row). Others nothing | the state read unsigned | states 1, 2, others | – | – |
| C19 | `func_80800BF4_chmineprospector` (first update) | state, position | flag 0x5C clear and no ending cutscene → `mark_for_deletion`, return. Flag 0x83 or the ending cutscene → position := the path of the follower's path id (`func_800D7520`) at 0.999 (`spline_path::position`), `play_animation(2)`; else `already_placed` (presentation bit 13, `blink_state()`'s high bit) → `mark_for_deletion`, return. `set_path_speed(450)` | the path id is the signed ten-bit field | the flags; bit 13 | – | – |
| C20 | `func_80800CD4_chmineprospector` (message hook) | – | `ACTIVATED` → `acquire_expression(1, 0x32)`, `set_look_limits(60, 20)`, 1; others 0 | – | – | – | – |
| C21 | `func_80800E00_chmineprospector` (on remove; Bill's too) | – | block 1 present → `release_expression(1)` | declared `s32` without a return [D] | block present or not | – | the result |
| C22 | `func_80800D34_chmineprospector` (walk sounds) | – | `play_one_shot_at(position, walk sound, 0.5)`; `chance(0.1)` → `play_one_shot(position, walk sound b)` | K&R | – | stub | the result |
| C23 | `func_80800D8C_chmineprospector`, `func_80800C18_chprisonbits` (idle sounds) | – | `play_one_shot_at_any(position, row.first, row.first_times)`; `play_one_shot_at(position, row.second, 0.75)`; `play_one_shot_at(position, row.third, 0.6)` | the two copies differ only in their rows (R-param: `Place`) | the two rows | – | the results |
| C24 | `func_80800DF8_chmineprospector` (`mine_figure`'s first update) | – | nothing | the parameter is not read | – | – | – |

**Dilberta in the prison** (`in_prison`; actor 0x117). Local block:
4b g2's `Motion` (the speed at +0x24 is written here and read by the
moves). Data block 0 T4 (`PrisonDilbertaBlock`): the pace target, the
exit point (+0x10), 5c-6's `SubGame` (+0x1C). **Plan check 5c-5:** `steps::Motion` is on main but its `impl KindState for Motion` is not (D-W5-60, D-W5-78: the first unit that lands adds it); 5c-6's `SubGame` (`subsystems::minigame::sub_game`) is not on main, so this kind waits for 5c-6's sub-game unit (D-W5-29; `PC_5c-5.md` §5 M5, M6). Data block 1 the
expression. Views: the state (`(u16 at +0x72) >> 10`, the same six bits);
4a g3 `territory_group()` (stored plus one; the C subtracts the one).
Her `DIALOG_FRAME_SHOT` answer shifts the high half **logically** (the C casts).

| Id | Original | Reads / writes | Calls, in order | Raw values | Domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|
| C25 | (descriptor, `chprisonbits_entrypoint_4`: moves to `dilberta::in_prison` by P3-03 / P4-05; the mapping row moves at the porting) | – | – | update C27, alternative update C28, standard draw, on-remove C29, first update C26, spawn hook, message C30 | – | registry row | – |
| C26 | `func_8080044C_chprisonbits` (first update) | block 0, state | `sub_game::start(game, FACE_PLAYER)`; `game.set_view(prison framing)`; `ending_cutscene_runs` → `play_animation(10)`, return. Flag 0x5C and `current_map() == 0xB9` → `mark_for_deletion`, return. C34; exit point := the position of `first_prop_with_id_near_actor(0x127, Some(actor))` (`_gspropctrl_entrypoint_11`) | K&R; the C passes the actor to `start` too (5c-6's signature drops it); no prop: the C hands a null prop to the position call [port: panic, outside the domain] | the flags, the map | – | – |
| C27 | `func_80800518_chprisonbits` (update) | local `Motion`, block 0, state | `push_players_out_of_actor_column(actor, 0x28, 0x1E)`; block 1 present → `update_expression(None)`. State 3: C31 none and C32 false → `play_animation_randomly(0x1F, 0x11, C35 ? 1.0 : 0.4, Some(2))`. State 2: C35 → speed := 450, `turn_to_player_and_animate((frame_delta × 350) as i32, None)`, `move_actor(0x300105)`, C31. Else: C31 none and C32 false → `play_animation_randomly(0x1F, 7, 0.3, Some(3))`; `turn_and_move(pace target, 420, (frame_delta × 350) as i32, 0x300105)` has `ROUTE_BLOCKED` or `HIT_WALL` and `facing_target(20)` → C34; `is_point_in_circle_xz(position, 100, pace target)` → C34. State 5: C32, `turn_to_player_and_animate(5, Some(6))`. 6: `turn_to_player_and_animate(6, None)`. 7: speed := 350; `turn_towards_and_animate(frame_delta × 350, None, exit point)`; `move_actor(5)`; within 120 of the exit point → `main_release_pod(false)`, `set_input_frozen_of(main_player, false)`, `sub_game::frame_players(game, actor, 3, 1, 0x2000)`, `start_dialog(marker, 0xF18, 0xE, position, 0x32)`, `play_animation(4)`. 4: C23(prison row), `turn_to_player_and_animate(9, None)`. 10: nothing. 8: `turn_towards_and_animate(8.0, None, exit point)`; `facing_target(60)` → target := (exit x, own y, exit z), speed := 300, `turn_and_move(exit point, 300, 6, 0x1005)`, within 100 of the target → `start_path(actor, find_path_at_node_prop(0x127)'s path, speed, true)` (the speed read after the move). Others nothing | **stop points**: the two `(frame_delta × 350) as i32` conversions of state 2 (O9); the moves' selector panics are 4b's (G8). The state read as `u32` | states 2..8, 10, others | – | – |
| C28 | `func_8080090C_chprisonbits` (alternative update) | block 0 | `follow_path`; `at_path_end` → set flag 0x5C, `sub_game::close(game)`, `mark_for_deletion` | – | – | – | the result of `close` |
| C29 | `func_80800970_chprisonbits` (on remove) | block 0 | block 1 present → `release_expression(1)`; `sub_game::close(game)` | declared `int` without a return [D] | – | – | the result |
| C30 | `func_808009C4_chprisonbits` (message hook) | block 0, state | `DIALOG_ENDED` → C33(dialog high, answer low). `MAP_LOADED`: argument 0xC → `sub_game::run_shot(game, actor, 0x11, 0x2820, None)`, `start_dialog(marker, 0xF42, 0x44, position, 0x32)`, `play_animation(9)`, 1; else 0. `RESOURCES_ACQUIRED` → `acquire_expression(1, 0x32)`, `set_look_limits(45, 15)`, `set_head_shares(1, 1)`. `RESOURCES_RELEASED` → `release_expression(1)`. `DIALOG_FRAME_SHOT` → `sub_game::show_intro(game, actor, low half, high half logical)`'s reply. `DIALOG_AIM_YOURSELF` → focus := (0, `yaw_to_player`, 0), `set_shot_scaled(prison framing, scale)`, `set_shot_direction(focus)`. Handled 1, others 0 | the release passes the message as an extra argument, not read [D] | messages | – | – |
| C31 | `func_80800BB4_chprisonbits` (approach) | block 0 | `approach(actor, position, prison approach)`; a dialog other than 0x1208 → `sub_game::frame_players(game, actor, 4, 0, 0)`; returns the dialog | – | none, 0x1208, other | – | – |
| C32 | `func_80800C84_chprisonbits` | state | flag 0x514 → `play_animation(7)`, true; else false | K&R | – | – | – |
| C33 | `func_80800CC4_chprisonbits` (dialog ended) | block 0, state | 0xF18 → `play_animation(8)`, `sub_game::run_shot(game, actor, 0xE, 0x2030, None)`. 0xF42 → `close(game)`, `end_cutscene`. Others (0xF4F among them) → `close(game)`, `play_animation(3)` | K&R; extra arguments to `play_animation` and `close` not read [D]; declared `int` without a return [D]; the answer is not read | dialogs | – | the result |
| C34 | `func_80800DAC_chprisonbits` (pick the pace target) | block 0 | pace target := `random_point_in_territory(territory_group())`; its `y` := position's | declared `int` without a return [D] | – | – | the result |
| C35 | `func_80800DFC_chprisonbits` | – | flag 0x5B clear and `main_player_present() ≠ 0` and `player_in_territory(actor)` (short-circuit in this order) | – | – | – | – |
| C36 | `chprisonbits_entrypoint_5` (start the thanks dialog) | her block 0, state | `first_of_id(0x117)`: found and flag 0x6A4 clear → `sub_game::run_shot(her game, her, 2, 0x430, None)`, `start_dialog(her marker, 0xF4F, 0x44, her position, 0x32)`, `play_animation(her, 9)`, set flag 0x6A4 | the two parameters are not read | found or not; the flag | – | – |

Exceptions to O6/O7: none. O9: C27 (two conversions). Bill: no stop
points of his own (C12's spawn converts inside 4a's function).

## 3. State (ids T)

T1 `BullionBillContent { rules: ApproachRules }` in `Content::npc`
(the record's `animation` is written by C6, its initial value from ROM).
Tables (read-only): `BullionBillData` (the three text tables, the framing,
six sound rows and the times row); `DilbertaData` (the walk sounds, the
two idle rows `IdleSounds`, the prison framing, the prison approach
record).

## 4. Types (ids T)

```rust
/// T2. Bill's local block (R-local).
pub struct BullionBillLocal { pub unread_18: [u32; 4], pub talk_point: Vec3, pub unread_34: u32 }
/// T3. Bill's data block 0 (R-block).
pub struct BullionBillBlock { pub dilberta_start: Vec3, pub dilberta_yaw: f32, pub shot: ShotPhase }
pub const BULLION_BILL_SHOT: ShotParams = ShotParams { owner: PodOwner(0xF) };
pub enum BillTexts { Before, Freed, Reunited }
/// T4. Dilberta's data block 0 in the prison (R-block; 5c-6's SubGame at +0x1C).
pub struct PrisonDilbertaBlock { pub pace_target: Vec3, pub unread_0c: u32, pub exit_point: Vec3, pub game: SubGame }
/// C23's row choice (R-param).
pub enum Place { Mine, Prison }
pub mod bullion_bill::states { /* IDLE 1, STARTING_TALK 2, TALKING 3, ENDING_TALK 4,
    DILBERTA_ARRIVING 5, REUNITED 6, GIVING_JIGGY 7, ENDING 8 */ }
pub mod dilberta::in_mine::states { /* WALKING_IN 1, ARRIVED 2 */ }
/// Dilberta to Bill at her arrival (0x31; the sender's module constant,
/// P1-01, P1-03); Bill imports it.
pub mod dilberta::messages { pub const DIALOG_CLOSED: Message = Message(0x31); }
pub mod dilberta::in_prison::states { /* PACING 2, IDLE 3, THANKING 4, DOOR_OPENING 5,
    WATCHING 6, WALKING_OUT 7, LEAVING 8, IN_CUTSCENE 9, ENDING 10 */ }
```

## 5. Functions (ids F)

| Id | Original | Rust item | Kind | Row | |
|---|---|---|---|---|---|
| F1 | `chmineprospector_entrypoint_0` | `bullion_bill::bullion_bill_info` | ported | C1 | fixed |
| F2 | `80800024` | `bullion_bill::update` | ported | C2 | fixed |
| F3 | `8080029C` | `bullion_bill::first_update` | ported | C3 | fixed |
| F4 | `80800340` | `bullion_bill::draw` | ported | C4 | fixed |
| F5 | `80800398` | `bullion_bill::on_message` | ported | C5 | fixed |
| F6 | `80800540` | `approach_with_animation(world, actor, texts: BillTexts, animation: u8) -> bool` | ported | C6 | preferred |
| F7 | `808005F0` | `play_idle_sound` | ported | C7 | preferred |
| F8 | `80800638` | `play_talk_sounds` | ported | C8 | preferred |
| F9 | `8080068C` | `play_reunion_sounds` | ported | C9 | preferred |
| F10 | `808006EC` | `dialog_ended(world, actor, dialog, answer)` | ported | C10 | fixed |
| F11 | `8080084C` | `dialog_step(world, actor, dialog, node)` | ported | C11 | fixed |
| F12 | `808008A4` | `spawn_dilberta` | ported | C12 | preferred |
| F13 | `80800910` | `answer_dialog_shot` → F-S5 | merged (§0.5) | C13 | fixed |
| F14 | `80800970` | `end_shot` → F-S1 | merged | C14 | fixed |
| F15 | `808009B0` | `frame_for_dialog` → F-S2 | merged (phase 3 unobservable) | C15 | fixed |
| F16 | `80800A64` | `start_node_shot` → F-S3 | merged (as F15) | C16 | fixed |
| F17 | `chmineprospector_entrypoint_1` | `dilberta::mine_figure::mine_figure_info` | ported | C17 | fixed |
| F18 | `chmineprospector_entrypoint_2` | `dilberta::in_mine::in_mine_info` | ported | C17 | fixed |
| F19 | `80800AF0` | `in_mine::walk_to_bill` | ported | C18 | fixed |
| F20 | `80800BF4` | `in_mine::first_update` | ported | C19 | fixed |
| F21 | `80800CD4` | `in_mine::on_message` | ported | C20 | fixed |
| F22 | `80800D34` | `in_mine::play_walk_sounds` | ported | C22 | preferred |
| F23 | `80800D8C_chmineprospector`, `80800C18_chprisonbits` | `dilberta::play_idle_sounds(world, actor, place)` | merged (two copies, R-param; both aliases on it) | C23 | preferred |
| F24 | `80800DF8` | `mine_figure::first_update` | ported | C24 | fixed |
| F25 | `80800E00` | `dilberta::release_expression_on_remove` | ported (Bill's descriptor names it too) | C21 | fixed |
| F26 | `8080044C` | `in_prison::first_update` | ported | C26 | fixed |
| F27 | `80800518` | `in_prison::update` | ported | C27 | fixed |
| F28 | `8080090C` | `in_prison::leave_along_path` | ported | C28 | fixed |
| F29 | `80800970_chprisonbits` | `in_prison::on_remove` | ported | C29 | fixed |
| F30 | `808009C4` | `in_prison::on_message` | ported | C30 | fixed |
| F31 | `80800BB4` | `in_prison::approach -> Option<u32>` | ported | C31 | preferred |
| F32 | `80800C84` | `in_prison::leave_if_door_open -> bool` | ported | C32 | preferred |
| F33 | `80800CC4` | `in_prison::dialog_ended` | ported | C33 | fixed |
| F34 | `80800DAC` | `in_prison::pick_pace_target` | ported | C34 | preferred |
| F35 | `80800DFC` | `in_prison::eager_to_talk -> bool` | ported | C35 | preferred |
| F36 | `chprisonbits_entrypoint_5` | `in_prison::start_thanks_dialog(world)` | ported | C36 | fixed |
| F37 | `chprisonbits_entrypoint_4` | `in_prison::in_prison_info` (with the alias; moved here, P3-03, P4-05: mapping change, part A's work item) | ported | C25 | fixed |

37 originals, 36 items (F23 holds two); plus F37, the prison getter
that P3-03 moves into this module (38 with it). Bundles `BullionBillWorld`,
`DilbertaWorld` over the traits the rows name (4a g1 expression,
animation, presentation; 4a g3 talk kit, find, player sense; 4b g2
physics steps and paths; 4c main player; 4d L1 pod, L2 director, L3
dialog camera, L7 prop search, L8 path find; 5a-5 collectibles; 5c-6 sub
game).

## 6. The cut

`bullion_bill.rs` (F1 to F16) and `dilberta.rs` with `in_mine`,
`mine_figure`, `in_prison` (F17 to F36): the mapping's two targets.
Bill's descriptor names F25 across the module boundary (the mapping puts
the shared on-remove into `dilberta`).

## 7. Idioms

- C12: the marker read before the spawn and the actor found again
  through it afterwards, as the C does (the spawn may move actors).
- C27: the local `Motion` read into a local, the moves called with
  `&mut`, written back (K5); the speed read after `turn_and_move` (state
  8's `start_path`).
- C33's arms 0xF4F and the default are one arm.
- F23 with the row chosen by `Place` from `DilbertaData`.

## 8. Names (ids N)

N1 flags: `DILBERTA_MET` (0x5B, by its use), `DILBERTA_FREED` (0x5C),
`DILBERTA_REUNITED` (0x83), `PRISON_DOOR_OPEN` (0x514), `THANKS_SAID`
(0x6A4). N2 actors and props: `BULLION_BILL` (0x143),
`DILBERTA_IN_MINE` (0x152; also the start prop's id), `DILBERTA_IN_PRISON`
(0x117), `PRISON_EXIT_PROP` (0x127; also the leaving path's node prop);
map `PRISON_COMPOUND` (0xB9); `JIGGY` (`CollectibleRef(0x10, 1)`). N3
texts: `JIGGY_SPEECH` 0xF90, `WALKING_IN` 0xF91, `THANKS` 0xF18,
`IN_CUTSCENE` 0xF42, `THANKS_AGAIN` 0xF4F; `NO_TALK` 0x1208 (the talk
kit's).

## 9. For the specification and the adapter

- C5: `DIALOG_FRAME_SHOT` arguments with bit 31 (Bill arithmetic, Dilberta
  logical).
- C15, C16: phase 3 outside the domain.
- C26: no exit prop: outside the domain.
- C27: frame times at the conversion limit (not reachable in a frame).
- The sound and chance draws as stubs.

## 10. Considered and rejected

- Porting C23 twice (one per TU): the bodies are the same calls on
  different rows; one function with the row (R-param).
- Expressing `dialog_shot` through 5c-6's `sub_game` (which the prison
  Dilberta uses for the same pod and dialog-camera job): the sub game
  frames the players and keeps its own block; Bill's copy is the
  single-player helper of §0.5. Noted for Q-5c5-1.
- 5d-2's getter calling `dilberta::in_prison::in_prison_info()`
  (Q-5c5-8's fallback): the getter moves here (P3-03).

## 11. Open questions

- **Q-5c5-8** (coordinator; 5d-2): the prison Dilberta's descriptor
  getter `chprisonbits_entrypoint_4` is mapped to 5d-2's
  `prison_compound`, her hooks to `dilberta`. Recommendation: move the
  getter to `dilberta` (a kind's getter goes with its hooks); else 5d-2's
  getter returns `dilberta::in_prison::in_prison_info()`. Both work with
  this plan.
  **Settled (2026-12-12, P3-03):** answered by 5d-2: the getter moves to
  `dilberta::in_prison` (the mapping row moves at the porting, P4-05);
  this plan's F37 carries it.
- 0x31 is also sent by Dilberta to Bill (C18): added to Q-5c5-4.
  **Answered (2026-12-12, P1-01):** a module constant of the sender,
  `dilberta::messages::DIALOG_CLOSED`, imported by Bill (P1-03: 0x31
  has a meaning per sender).
- Q-5c5-3 (presentation bit 13, `jolly_roger.md` §11): **Answered
  (2026-12-12, P1-17):** 4a's neutral accessor `presentation_bit_13()`,
  read through Dilberta's private view.
  **Answered (provisional, D-W5-80, 2026-12-22):** main has no `presentation_bit_13()`; the
  private view `already_placed` reads `blink_state()`'s high bit (PC-5c5-4).

## 12. Checks

- [x] every function has a row and an F id (37; F37 the moved getter, P3-03)
- [x] stop points: C27 (O9)
- [x] raw values named (the shifts, K&R calls, the ten-bit path id)
- [x] no values of initialised data, no quoted C
- [x] declarations in the scratch crate (`src/npc/bullion_bill.rs`, `src/npc/dilberta.rs`); `cargo check` passed
