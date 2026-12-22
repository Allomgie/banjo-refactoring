# Plan: `bt_game_content::subsystems::minigame::trash_can` (from `ch/trashcangame.c`, decomp `dd255b2`)

> **Erratum (2026-12-19, wave-6 answers):** Presentation +0x78 bits 23..20 are the live accessor `PresentationFlags::kind_index` / `set_kind_index` (PS-1); read `kind_presentation_field` as that accessor (Q-61-10, Q-62-6).

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

> **Plan check 5c-10 (2026-12-22):** aligned to main `ecbb66a` and to the
> checked 5c-6 API (PC_5c-6 §8, D-W5-83). `chompas_belly.md` §0.8 maps every
> callee to its main item and its reach (rule 19a); where a row here says
> another word, §0.8 wins. The bound is one narrow
> `TrashCanServices: ActorWorld + ContentWorld + MinigameWorld +
> ScorePopupServices + DoorWorld` plus a method per S row it reaches (the
> sub game is not used). The door 0x533 is a door-library door: C4 and C5
> send it `interactables::door::messages::{OPEN, CLOSE}`, not the Pot o'
> Gold lid's constants (Q-PC10-2). The camera phase is a private type over
> `placement_value` (as D-W5-91, D-W5-95; Q-PC10-4). Main's
> `ApproachDialog` keeps the repeat dialog as `repeat_dialog: u16`. Missing items and questions:
> `claude-workspace/wave5/coord/plancheck/PC_5c-10.md` §5, §6.

Group 5c-10; the group's conventions, flag views, messages and questions
are in `chompas_belly.md` §0.

## 1. Summary

Trash Compactor's garbage game (Grunty Industries' trash can): garbage
pops out of holes and the player shoots it for one to three points by
its model, 60 seconds; the single-player **host** (0x475) talks,
demonstrates, runs the round and its own result ladder (record 0x86,
the 50-point jiggy rule; not `finish_round`); the **multiplayer host**
(0x51C) runs the same round for up to four players and names the
winner by its own tie rule (not F-H3: no scoreboard); the **garbage**
(0x476) rises, waits or jumps out, sinks; the **lid deflector** (0x50E)
pushes a player in one transformation off the can's opening; the
**door** (0x533) is a door-kit door. 32 functions.

## 2. Contract (ids C)

Both hosts keep the four scores in local words 0, 6, 5, 4 (player 0..3,
T3); the multiplayer host its best score and winner in words 1, 2. The
garbage count is `target_pitch` read as an integer (T26), its limit
local word 7; `timer` the spawn period. The single-player host's camera
phase is its private view `camera_phase` over 4a g2's
`placement_value` (Q-5c10-4, P1-20), its demonstration spot
`kind_index`. A garbage's `partner` is its host, its local
words 0..2 its base point, `kind_latch` "jumps out". No row has a stop
point, a wrap or a draw unless it says so.

| Id | Original | Reads / writes | Calls, in order | Raw values | Domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|
| C1 | `chtrashcangame_entrypoint_0`, `chtrashcangame_entrypoint_1`, `chtrashcangame_entrypoint_2`, `chtrashcangame_entrypoint_3`, `chtrashcangame_entrypoint_4` | – | – | descriptors: host, multiplayer host, garbage, lid deflector, door | – | registry rows | – |
| C2 | `func_80800000_chtrashcangame`, `func_80800014_chtrashcangame`, `func_80800098_chtrashcangame`, `func_80800144_chtrashcangame` (scores) | the four words | clear all; read player's; set (only in the multiplayer host's state 3 or the host's state 8; else nothing); add (read, set) | players 0..3; others read 0 [A] | states; players | – | – |
| C3 | `func_80800180_chtrashcangame` (host update; 50 lines) | state, locals | `keep_out_of_cylinder(position, scale, 0, …, 30)` (`_sudeflect_entrypoint_1`). **1**: `step_timer_or_expire(timer)` → state 2. **3**: jiggy `(0x4E, 1)` collected → the talk record's repeat dialog := 0x13F0 (alias store, O8: T4 state); `approach(…)` → C11(2, 0). **8**: `timer` 0.3 → `defer_message(0)`; `talk_button(position, 400)` (`_subaddiedialog_entrypoint_4`) → **random** `start_dialog(next_int_in(collected ? 0x1403 : 0x1401, 0x1405), 7, position, 0x6A)`; `timer_expired(0)` → C5; `show_counter(0xF8, score 0)`. **9, 11**: `turn_yaw_to_player_or_camera` (`func_8010CEAC`), the counter. **13**: no 0x21F actor → 14. **14**: `step_timer` → 15. **15**: `turn_yaw_to_player_or_camera`. Then C8 (animation sounds) and C14 (ambient particles) | – | states | the talk record | – |
| C4 | `func_808003D0_chtrashcangame` (host set state; 17 states) | state, locals | **1** `timer` := **random** `next_float_in(15, 25)`; **2** `start_dialog(` **random** `next_int_in(0x13FE, 0x1401), 4, position, 0x6A)`; **3** count 0, limit 10, C13; **4** spot := **random** `next_int_in(1, 4)`, C12(0x13F1, 0x4E); **5** C12(0x13F2); **6** C12(collected ? 0x13FD : 0x13F3, 0xF); **7** count 0; replay → 0x1444 and `EggSelection::set_mode(main, EggMode(1))` (`func_800946C4`), collected → 0x13F5, else 0x13F4; C12(…, 0xF); C2 clear; `unlock_frontend_entry(0x72)`; `send_to_actor_id(DOOR, door::messages::CLOSE)`. **8** C13; `start_timer(0, 60, 60)`; `enable_timer(0, true)`; `timer` 0.3; C2 set(0, 0); count 0; `set_theme_phase(12)`. **9** `start_track_if_free(0x17)`; **11** `(0x16)`. **10** C12(collected ? 0x13FC : 0x13FB, 0x4E), `submit_record(RecordOrder::HIGHER_IS_BETTER, RecordId(0x86), score 0)`. **12** `spawn_collectible((0x4E, 1), position, 6, 0)`, C10(6, 0x10). **13** C13. **14** `timer` 0.5. **15** C12(0x13FC, 0x4E), `submit_record`. **16** count 0, limit 10, C13, C12(0x1443, 0x4E). **17** C12(0x1451, 0xF). Then `play_animation(state)` | – | each state | – | – |
| C5 | `func_80800728_chtrashcangame` (host result) | – | `set_theme_phase(0)`; `send_to_actor_id(DOOR, door::messages::OPEN)`; replay → by `record(RecordId(0x86))` equal, below, above: `start_track` 0x17, 0x17, 0x16; C12(0x1446, 0x1445, 0x1447; 0xF); state 0x12; else collected → equal 0x13F9 (state 9), below 0x13F8 (9), else 0x13FA (11); else score < 50 → 0x13F6 (9), else 0x13F7 (11) | the record widened sign-extended; the K&R function returns nothing | each arm | – | – |
| C6 | `func_8080093C_chtrashcangame` (host message hook) | – | `DIALOG_ENDED` → C9; `DIALOG_STEP`, `DIALOG_CHOICE` → C9's numbers (C9b); `AFTER_LOOP` → C15(argument); `SHOT_END` 6 → state 13, reply 4; `DIALOG_AIM_YOURSELF` → `set_shot_position(position)`, `set_shot_scaled(framing, scale)`, 3; `DIALOG_FRAME_SHOT` → `dialog_camera_takes` → C11(low, high), reply 2, else 1; `ACTIVATED` → the state's start | – | each message | – | – |
| C7 | `func_80800B64_chtrashcangame` (garbage near) | – | the count of garbage within a radius of a point (the length of `actors_of_id_within(0x476, point, radius)`) | the K&R function's result comes from the callee's register [D]: the port returns it | – | – | – |
| C8 | `func_80800BA8_chtrashcangame` (animation sounds) | – | by the state's animation: three tables of times; at each passed time a packed sound with a **random** pitch (`next_float_in` × 1023, 11 bits) | the pitch packing | – | – | – |
| C9 | `func_8080134C_chtrashcangame`, `func_80801558_chtrashcangame` (dialog ended, dialog number) | state | the transitions of 0x13F1..0x13FE, 0x1443, 0x1444, 0x1451 to the states; `leave_replay_entry` / `restart_replay_entry` in the replay; the numbers: the score, the record, 50 | – | each dialog; answers | – | – |
| C10 | `func_808016B4_chtrashcangame` (node shot) | phase (`camera_phase`) | heggy's shape (Q-5c10-10): phase 0 → `main_enter_pod(marker, 0x2A, flags)`; phase 2; `main_start_node_camera(0, node, flags)` | – | – | – | – |
| C11 | `func_80801740_chtrashcangame` (answer shot) | phase | the shot by the answer's slot: `main_set_dialog_shot(shot, variant)` after a pod entry when out | – | – | – | – |
| C12 | `func_808017F0_chtrashcangame` (frame and say) | phase | as Pot o' Gold's C22 with voice 0x6A at the position | – | phases | – | – |
| C13 | `func_8080189C_chtrashcangame` (end shot) | phase | F-S1's statements | – | – | – | – |
| C14 | `func_808018E4_chtrashcangame` (ambient particles) | local word 3 | `count_down` → a **random** territory point, a **random** colour of four, particles there | – | – | – | – |
| C15 | `func_808019EC_chtrashcangame` (spawn garbage; 110 lines) | count, limit, spot | mode 0: count < limit → **random** point in the territory not within the radius of other garbage (C7), the model by a **random** roll (or the multiplayer row); modes 1..3: the fixed points (C10 with slots 0, 2, 4 first); `spawn_at_point(0x476, point)`; garbage partner := host; latch := mode = the spot or **random** `chance(0.3)`; count += 1 | **stop point** (spawn) | modes 0..3; count at the limit | – | – |
| C16 | `func_80801CF0_chtrashcangame` (multiplayer first update) | – | `place_players_at_props(1)`; each player `EggSelection::set_mode(player, EggMode(1))` | – | – | – | – |
| C17 | `func_80801D54_chtrashcangame` (multiplayer update) | state, locals | **1**: no screen effect and flag 0x6AD clear → C18(2); falls into 2: nothing. **3**: the territory's volume (`territory_volume(group − 1, volume − 1)`) → `keep_players_within(centre, its radius squared)`; each player's counter `show_counter(0xC3 + i, score i, 0)`; `step_timer_or_expire(timer)` → `timer` 0.3, `defer_message(0)`; `timer_expired(0)` → C18(4). **4**: each player: the winner's counter flashes, `show_counter` | territory bits 9..4 the volume | states | – | – |
| C18 | `func_80801EE8_chtrashcangame` (multiplayer set state) | locals | **2**: `start_dialog(0x13ED, 0xF, None, 0x6A)`; scores clear. **3**: `timer` 0.3; count 0; limit 10; each player: score 0, `set_style(0xC3 + i, 0x5F + i)`; `start_timer(0, 60, 60)`; `enable_timer(0, true)`; `release_players`; `set_theme_phase(12)`. **4**: best := score 0, winner 0, `set_tournament_score(0, best)`; `start_track(0x10)`; for players 1..: higher → best, winner; equal → tie; `set_tournament_score(i, score)`; `start_dialog(tie ? 0x13DF : 0x13DE, 7, None, 0x6A)`; `lock_players(1)`. Then `start_animation(state)` | the tie is set when a later score equals the best so far and never cleared by a higher one [A: as the C] | ties at each position | – | – |
| C19 | `func_808020D8_chtrashcangame` (multiplayer message hook) | – | `DIALOG_ENDED`: 0x13ED → C18(3); 0x13DE, 0x13DF → `leave_replay_entry`; 1. `DIALOG_CHOICE`: answer ≠ 0 → best, else winner + 1. `ACTIVATED` → `lock_players(0)`, `fix_cameras(0)`; 1. `AFTER_LOOP` → C15(low half); 1. Others 0 | – | – | – | – |
| C20 | `func_808021BC_chtrashcangame` (garbage first update) | garbage | y := `floor_height_or_default(position, 1000, −1000, 0)` (`func_800C6920`); base := position; `play_animation(1)`; `timer` 0; yaw := yaw from it to the main player | – | – | – | – |
| C21 | `func_8080223C_chtrashcangame` (garbage update; 90 lines) | garbage, the host's count | **1** (rise): passed 0.01 and (distance to the player < 1500 or `func_800DB9B0`) → not multiplayer: particles; a sound with a **random** pitch; y := base + (`sin_degrees(t × 135)` − 0.707) × height × 1.25; scale := t × 0.8 + 0.2; done → latch ? 3 : (`timer` := **random** `next_float_in(2, 3)`, 2). **3** (jump): a sound at 0.1 (near), particles at the table's times with a spread by a **random** coin; done → 4. **2**: `step_timer_or_expire` → 4. **4** (sink): a sound at 0.05; done → the host's count −= 1, `mark_marker_for_deletion(self)`; y and scale as 1. Then scale ≤ 0.5; `push_out_of_sphere(main, position, radius × 2, radius × 0.4)` | the yaw ±75 as `i16` | states | – | – |
| C22 | `func_8080292C_chtrashcangame` (garbage hit) | the host's scores and count | `SHOT`: emitter := `add_emitter(multiplayer ? 2 : 6)`; a script; not multiplayer → a second script, else player := `owner_of(egg)`; the model: three pairs → points 1, 2, 3 with their sprite and colour; C2 add(player, points); spawn; host count −= 1; `score_popup::queue(points, player, position, 1)`; `mark_marker_for_deletion(self)`; a packed sound with a **random** pitch; 1. Others 0 | a model outside the three pairs leaves the points unset [D]: the port panics (G) | the six models | – | – |
| C23 | `func_80802C40_chtrashcangame` (lid deflector update) | – | the main player has transformation 0x400 → point := (x, 1300, z) + 150 y; `keep_out_of_sphere(point, 0, 200, 2)` (`_sudeflect_entrypoint_0`) | the C reads the actor as floats (its position's x and z) | – | – | – |
| C24 | `func_80802CC0_chtrashcangame` (door first update) | – | `door::make_sliding(yaw, 90, height, 0x802, 0)`; `door::use_sound_preset(2)`; `door::set_move_time(2.0)` | – | – | – | – |

Exceptions to O6/O7: none. O9: C15 (spawn).

## 3. State (ids T)

- **T1 `TrashCanData`** (`Content::minigames.trash_can`, ROM): the
  sound tables and times, the four colours, the particle records, the
  garbage models and their sprites and colours, the fixed points'
  framings, the descriptors' tables.
- **T4 `TrashCanContent`** (`Content::minigames.trash_can`, state):
  `talk: ApproachDialog` (C3 writes its repeat dialog; initial from the
  ROM).

## 4. Types (ids T)

```rust
/// T3. Both hosts' locals.
pub struct TrashCanHostLocal { pub score_0: i32, pub best: i32, pub winner: i32, pub ambient: f32,
    pub score_3: i32, pub score_2: i32, pub score_1: i32, pub limit: i32 }
/// T5. The garbage's locals: the base point.
pub struct GarbageLocal { pub base: Vec3 }
/// T6. Garbage spawn modes [O2]: RANDOM 0, SPOT_1..SPOT_3.
pub struct SpawnMode(pub i32);
```

States: host 1..17 and 0x12 (named by C4's arms), multiplayer host
`WAITING 1`, `RULES 2`, `PLAYING 3`, `RESULT 4`, garbage `RISE 1`,
`WAIT 2`, `JUMP 3`, `SINK 4`.

## 5. Functions (ids F)

| Id | Original | Rust item | Kind | Row | |
|---|---|---|---|---|---|
| F1–F4 | `func_80800000_chtrashcangame`, `func_80800014_chtrashcangame`, `func_80800098_chtrashcangame`, `func_80800144_chtrashcangame` | `clear_scores`, `score_of`, `set_score`, `add_score` | ported | C2 | fixed |
| F5 | `func_80800180_chtrashcangame` | `update` | ported | C3 | fixed |
| F6 | `func_808003D0_chtrashcangame` | `set_state` | ported | C4 | fixed |
| F7 | `func_80800728_chtrashcangame` | `result` | ported | C5 | fixed |
| F8 | `func_8080093C_chtrashcangame` | `on_message` | ported | C6 | fixed |
| F9 | `func_80800B64_chtrashcangame` | `garbage_near(world, point) -> i32` | ported | C7 | fixed |
| F10 | `func_80800BA8_chtrashcangame` | `animation_sounds` | ported | C8 | fixed |
| F11 | `func_8080134C_chtrashcangame` | `dialog_ended` | ported | C9 | fixed |
| F12 | `func_80801558_chtrashcangame` | `dialog_number -> i32` | ported | C9 | fixed |
| F13 | `func_808016B4_chtrashcangame` | `node_shot` | ported (copy, Q-5c10-10) | C10 | preferred |
| F14 | `func_80801740_chtrashcangame` | `answer_shot` | ported (copy) | C11 | preferred |
| F15 | `func_808017F0_chtrashcangame` | `frame_and_say` | ported (copy) | C12 | preferred |
| F16 | `func_8080189C_chtrashcangame` | `end_shot` | ported (copy of F-S1) | C13 | preferred |
| F17 | `func_808018E4_chtrashcangame` | `ambient_particles` | ported | C14 | fixed |
| F18 | `func_808019EC_chtrashcangame` | `spawn_garbage(world, host, mode: SpawnMode)` | ported | C15 | fixed |
| F19 | `chtrashcangame_entrypoint_0` | `host_info` | ported | C1 | fixed |
| F20 | `func_80801CF0_chtrashcangame` | `multiplayer_first_update` | ported | C16 | fixed |
| F21 | `func_80801D54_chtrashcangame` | `multiplayer_update` | ported | C17 | fixed |
| F22 | `func_80801EE8_chtrashcangame` | `multiplayer_set_state` | ported | C18 | fixed |
| F23 | `func_808020D8_chtrashcangame` | `multiplayer_on_message` | ported | C19 | fixed |
| F24 | `chtrashcangame_entrypoint_1` | `multiplayer_info` | ported | C1 | fixed |
| F25 | `func_808021BC_chtrashcangame` | `garbage::first_update` | ported | C20 | fixed |
| F26 | `func_8080223C_chtrashcangame` | `garbage::update` | ported | C21 | fixed |
| F27 | `func_8080292C_chtrashcangame` | `garbage::on_message` | ported | C22 | fixed |
| F28 | `chtrashcangame_entrypoint_2` | `garbage_info` | ported | C1 | fixed |
| F29 | `func_80802C40_chtrashcangame` | `lid_update` | ported | C23 | fixed |
| F30 | `chtrashcangame_entrypoint_3` | `lid_info` | ported | C1 | fixed |
| F31 | `func_80802CC0_chtrashcangame` | `door_first_update` | ported | C24 | fixed |
| F32 | `chtrashcangame_entrypoint_4` | `door_info` | ported | C1 | fixed |

## 6. The cut

One file, about 900 lines of Rust expected (one mapping target);
`mod garbage` private. F18 (110 lines) splits the random mode from the
fixed modes (helper `random_spot`, preferred).

## 7. Idioms

- C17: state 1 falls into 2 (nothing).
- C18: the ranking as the C's loop (keep the tie rule; no F-H3).
- C21: the rise and the sink share the position and scale lines: a
  helper `follow_animation`.

## 8. Names (ids N)

N1 `HOST` 0x475, `MULTIPLAYER_HOST` 0x51C, `GARBAGE` 0x476, `LID`
0x50E, `DOOR` 0x533, `ROBOT` 0x21F. N2 `JIGGY` `(0x4E, 1)`, `RECORD`
0x86, `JIGGY_SCORE` 50, `GARBAGE_LIMIT` 10. N3 texts 0x13DE, 0x13DF,
0x13ED, 0x13F0..0x1406, 0x1443..0x1447, 0x1451; replay entry 0x72; the
counters 0xF8, 0xC3; the voice 0x6A; the camera owner 0x2A; the
transformation 0x400; the models (three pairs).

## 9. For the specification and the adapter

- C2: the set outside states 3 and 8 (nothing).
- C5: each arm with the record equal, below, above.
- C15: every mode; the limit reached.
- C18: ties at the first, a middle and the last place; a higher score
  after a tie (the rule kept).
- C21, C22: each state; each model pair; a model outside them (G).

## 10. Considered and rejected

- F-H3 for C18: no scoreboard, its own tie rule.
- Splitting the multiplayer host into a module: one mapping target.

## 11. Open questions

- **Q-5c10-10 (against 5c-5 Q-5c5-1 and 5c-9 Q-5c9-7).** Pot o' Gold
  (`2124`, `219C`, `227C`) and the trash can (`16B4`, `1740`, `17F0`,
  `189C`) carry the dialog-shot helpers in heggy's and the saucer's
  shape (owners 0x29, 0x2A; the phase in a local word or in
  `placement_value`); only the end shots equal F-S1. This answers
  Q-5c5-1's count for potogoldgame and adds two kinds to Q-5c9-7's
  option (a). Copies per kind (as 5c-9's (b)), preferred.
  **Answered (2026-12-12, P1-04):** copies per kind (the heggy shape:
  heggy, the saucer, Pot o' Gold, the trash can, Mr. Fit); 5c-5's
  `dialog_shot` widens only by `speaker` and `after`.
- **Q-PC10-2 (plan check 5c-10; also pot_o_gold).** Whose 0x07 / 0x08 the
  door 0x533 (C4, C5) receives: P1-01's lid constants or the 5a-1 door
  library's.
  **Answered (provisional, D-W5-98, 2026-12-22):** the doors 0x533 and 0x409 take
  `interactables::door::messages::{OPEN, CLOSE}`; the Pot o' Gold's lid keeps
  `entrance::messages` (narrows P1-01: for the author).
- **Q-PC10-4 (plan check 5c-10; also pot_o_gold).** The type of the camera
  phase: 5c-5's `ShotPhase` or a private one.
  **Answered (provisional, D-W5-98, 2026-12-22):** one private shot-phase type per
  kind (as D-W5-91, D-W5-95).

## 12. Checks

- [x] 32 functions, 32 F ids
- [x] stop point C15; draws C3, C4, C8, C14, C15, C21, C22
- [x] the alias store (C3) named
- [x] declarations in `src/trash_can.rs` (group report)
