# Plan: `bt_game_content::subsystems::minigame::mini_sub_challenge` (from `ch/minisubgame.c`, decomp `dd255b2`)

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

> **Plan check 5c-10 (2026-12-22):** aligned to main `ecbb66a` and to the
> checked 5c-6 API (PC_5c-6 §8, D-W5-83). `chompas_belly.md` §0.8 maps every
> callee to its main item and its reach (rule 19a); where a row here says
> another word, §0.8 wins. The bound is one narrow
> `MiniSubChallengeServices: ActorWorld + ContentWorld + SubGameServices +
> MinigameWorld + ScorePopupServices` plus a method per S row it reaches.
> Two callees were misread: `func_800F7A2C` is `requests::hit_from_point`
> (C10's push of a player, kind 7) and `func_8009055C` sends interrupt 0x85
> with a word (C8, the former "state flag"); C7's point is the main player's
> position. The spawn point's mesh effects are `set_layer_effect_enabled`.
> Progress flag 0 is `GameFlag::FLAG_0` (D-W5-82, added by the first
> lander). Missing items and questions:
> `claude-workspace/wave5/coord/plancheck/PC_5c-10.md` §5, §6.

Group 5c-10; the group's conventions, flag views, messages and questions
are in `chompas_belly.md` §0.

## 1. Summary

The mini-sub challenge: the host (0x4AD) explains, then for 60 seconds
mines (0x4AE) of three kinds rise at up to 60 prop points and bob
towards the sub; shooting a mine scores its kind plus one, a mine that
reaches the player explodes and pushes the players in its radius; the
host says the result by its own ladder (not `finish_round`: three
records, a 60-point jiggy rule). 13 functions.

## 2. Contract (ids C)

The host's data block 0 is `MineField` (T2); its local words: score,
mines in use, point count, a short wait (T3); `partner` the
demonstration mine. A mine's `partner` is the host; `kind_value` its
kind (0..2); local words T5. Progress flag 0 is "mines harmless"
(Q-5c10-11). No row has a stop point, a wrap or a draw unless it says
so.

| Id | Original | Reads / writes | Calls, in order | Raw values | Domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|
| C1 | `chminisubgame_entrypoint_0`, `chminisubgame_entrypoint_1` | – | – | descriptors: host (first C2, update C3, on-remove C4, message C5), mine (update C9, message C10) | – | registry rows | – |
| C2 | `func_80800018_chminisubgame` (host first update) | block, point count | `props_with_id(0x1C0, 60)` into a local list (the C's global scratch `B_80801590`: a local); count; each prop's position into the block; `sub_game::start(game, NONE)`; `sub_game::hide_timer(0)` | – | 0, 60 props | the prop handles | the scratch list |
| C3 | `func_808000C8_chminisubgame` (host update) | state, block, locals | **2**: `set_counter(0xFC, score, 0)`; `timer_expired(0)` → C3a; else falls into 1. **1**: mines < 15 and **random** `chance(0.2)` → slot := C7 (its draws); **random** roll `next_unit`: < 0.1666666 → kind 2, < 0.5 → 1, else 0 (the initial value); slot ≠ −1 → `defer_message(actor, pair(kind, slot))`. **5**: `collected_state(jiggy)` and `step_timer_or_expire(wait)` → `set_main_player_control_lock(2)`, `sub_game::frame_players(5, 1, 0)`, `start_dialog(0xCEB, 0x46)`, state 3. **C3a** (time up): result := `submit_record(RecordOrder::HIGHER_IS_BETTER, RecordId(0x88), score)`; `set_layer_effect_enabled(0, 0x5AA, 1)`; lock 2; `sub_game::frame_players(5, 1, 0)`; `send_to_all(MINE, TOUCHED)`; the ladder: replay → by result 1, 0, −1: 0x104A (track 0x16), 0x104B, 0x104C (0x17); not collected and score ≥ 60 → 0x1030, options 0x44, 0x16; else options 6: not collected → score 0: 0x1034, 1: 0x1046, else 0x1032 (0x17); collected → result 1: 0x1031 (0x16), else score ≠ 0 ? 0x1033 : 0x1034 (0x17); `set_theme_phase(0, track)`; `start_track_if_free(track)`; `start_dialog(dialog, options, None, 0x22)`; state 3 | the pair: kind in the high half, slot in the low half (both `i16`) | states; counts 14, 15; the ladder's every arm | – | – |
| C4 | `func_80800430_chminisubgame` (host on-remove) | block | `sub_game::hide_timer(0)`; open → `sub_game::close` | – | – | – | – |
| C5 | `func_80800484_chminisubgame` (host message hook; 140 lines) | state, block, locals, partner | **`ACTIVATED`**: jiggy collected and not spawned → state 5, wait 0.5; else `set_main_player_control_lock(2)`, **set** flag 0 (mines harmless while it explains); replay → `sub_game::frame_players`, `start_dialog(0x1049, 6)`; flag 0x6E5 → `sub_game::frame_players`, `start_dialog(0x102D, 6)`; else `sub_game::run_shot(5, 0x20)`, `start_dialog(collected ? 0x102D : 0x102C, 6)`. **`AFTER_LOOP`** → C6(pair). **`DIALOG_ENDED`** → C8. **`DIALOG_CHOICE`**: 0x1032 → score; 0x102C → 60; 0x1033, 0x104C: answer 0 → score, else as the default; default `record(RecordId(0x88))`. **`DIALOG_STEP`**: `defer_message(pair(answer − 1, −1))` with `sub_game::run_shot(9, 0xA0)` first for answer 3; partner → send `TOUCHED`, partner := none. **`POD_NODE_REACHED`** 9 and a partner → `main_set_node_camera_look_point(its position)`; reply 3. **`SHOT_END`** 1 → lock 0, close, state 5, wait 0.5, reply 4; else 3. **`DIALOG_FRAME_SHOT`** → `sub_game::show_intro`. **`PLAYER_DIED`**: not replay → 0; else mesh effects off, `send_to_all(MINE, TOUCHED)`, `start_dialog(0xCEB, 0x46)`, state 3. Handled 1, default 0 | the halves | each message and arm | – | – |
| C6 | `func_80800484_chminisubgame` (`AFTER_LOOP`'s arm: spawn a mine) | block, the new mine, partner | slot < 0 → at the host, else at the point, cell := used, mines += 1; `spawn_at_point(MINE, point, 0)`; mine partner := host; slot ≥ 0 → the mine's yaw := `yaw_towards(host, camera point)` (`func_800E3980`'s point, measured from the host); mine `kind_value` := kind; mine slot := slot; record := the kind's row: `set_model`, radius := **random** `next_float_in`, `timer` := **random** `next_float_in`, life := `timer`, base y := y, phase 0, `target_pitch` := amplitude (an integer field to float); slot < 0 → host partner := the mine; slot ≥ 0 or kind 2 → `start_fade_in`. Returns 1 | **stop point** (spawn) | slots −1, 0..59; kinds 0..2 | the kind's row index | – |
| C7 | `func_80800AAC_chminisubgame` (pick a free point) | cells | up to point-count tries: **random** `next_int_in(0, count)`; the point farther than 1200 from the main player's position (`func_8008FE68`, `main_player::player_position`): a cooling cell becomes free (the try goes on); a free cell → answer the index; after the tries −1 | – | 0 props; every cell state | – | – |
| C8 | `func_80800BA8_chminisubgame` (host dialog ended) | state, block, flags | 0x102C, 0x102D, 0x1049 → `sub_game::frame_players`; flag 0x6E5 or replay → next 0xCEC, else 0x102E (0x46). 0x102E: answer 1 → 0x102F (0x46), `sub_game::run_shot(0xD, 0x20)`; else 0xCEC. 0x102F: partner → send `TOUCHED`, none; next 0xCEC; `sub_game::frame_players`. 0xCEC: close; mines 0, score 0; `set_now(0xFC, 0)`; `set_theme_phase(0xC)`; `main_player_send_interrupt_with_word(INTERRUPT_85, 1)` (`func_8009055C`); lock 0; state 2; `start_timer(0, 60, 60)`; `enable_timer(0, true)`; `unlock_frontend_entry(0x6A)`; set flag 0x6E5; clear flag 0; mesh effects off. 0x1030: `spawn_collectible(jiggy, None, 1, 0)`; `sub_game::run_shot(1, 0)`. 0x1031..0x1034, 0x104A..0x104C → 0xCEB (0x46). 0xCEB: replay → answer 1 `restart_replay_entry`, else `leave_replay_entry`; else answer 1 → map 0x181 entrance 1, else 0x1A9 entrance 0x1B; `main_player_send_interrupt_with_word(INTERRUPT_85, 0)`; lock 0; state 4; `warp_to`. Then a next dialog → `start_dialog(next, options, None, 0x22)` | – | each dialog; answers | – | – |
| C9 | `func_80800EC8_chminisubgame` (mine update) | mine, its locals | **3**: slot ≥ 0 → yaw towards the camera's point, `turn_yaw(0.1, 4, 180)`; flag 0 clear → `play_animation(1)`. **1**: `timer` < 5 → `play_animation(2)`; falls into 2. **2**: the target (`player_or_camera_position`, `func_8010D600`); `target_yaw` := yaw to it; `turn_yaw`; phase += (240 + (`timer` / life) × −120) × dt; y := base y + `sin_degrees(phase)` × `target_pitch`; `step_timer(timer)` or `noticeable_player_within(position, radius as i32)` → C10(self, `TOUCHED`) | **stop point**: `radius as i32` (O9) | states; the timer past 5 | – | – |
| C10 | `func_80801058_chminisubgame` (mine message hook) | mine, host locals | **`SHOT`**: player := `owner_of(egg)`; points := `kind_value` + 1; host score += points; `score_popup::queue(points, player, position, 1)`; the egg's marker has an actor → `QUIET_BLAST`; falls into **`TOUCHED`**: the host's actor if not given; `set_collidable(false)`; flag 0 clear → each player within `radius as i32` → `hit_from_point(player, 7, position)`; C12; slot ≥ 0 → C11(host, slot); `mark_for_deletion`; 1. `RESOURCES_*` → 1; others 0 | **stop point**: `radius as i32` | flag 0; slot −1 | – | – |
| C11 | `func_80800A64_chminisubgame` (free a point) | host locals, cells | mines −= 1; cell := cooling | – | – | – | – |
| C12 | `func_80801248_chminisubgame`, `func_808011DC_chminisubgame` (the explosion) | – | no cutscene running and (flag 0 or the timer not expired) → `start_shake_at`, `play_sound_script(position, boom)`; three bursts (C12a: `add_emitter` at the position, the sprite of the kind's row (kind × 3 + n), count) with counts 2, 6, 4; two particle scripts | – | – | – | – |

Exceptions to O6/O7: none. O9: C6 (spawn), C9 and C10 (the radius).

## 3. State (ids T)

- **T1 `MiniSubChallengeData`** (`Content::minigames.mini_sub_challenge`,
  ROM): the three mine rows (model, radius and lifetime bands,
  amplitude), the sprites, the explosion's scripts and sound, the
  descriptors' tables.

## 4. Types (ids T)

```rust
/// T2. The host's data block 0 (R-block): the points and their cells, then the sub game.
pub struct MineField { pub points: Vec<Vec3>, pub cells: Vec<PointCell>, pub sub_game: SubGame } // 60 each (the adapter's fixed size)
/// T4. A point's cell [O2: three stored values, every test by value].
pub struct PointCell(pub u8);   // FREE 0, USED 1, COOLING 2
/// T3. The host's locals: wait (word 0), score (4), mines (5), point count (6).
pub struct MiniSubHostLocal { pub wait: f32, pub unread: [u32; 3], pub score: i32, pub mines: i32, pub point_count: i32 }
/// T5. The mine's locals: radius (word 3), phase (4), life (5), base y (6), slot (7).
pub struct MineLocal { pub unread: [u32; 3], pub radius: f32, pub phase: f32, pub life: f32, pub base_y: f32, pub slot: i32 }
/// T6. The mine's kind [O2]: 0..2 (the points less one). T7 the AFTER_LOOP pair (`MineOrder { kind, slot }`).
```

States: host `IDLE 1`, `PLAYING 2`, `TALKING 3`, `LEAVING 4`,
`JIGGY_WAIT 5`; mine `RISING 1`, `CHASING 2`, `TURNING 3`.

## 5. Functions (ids F)

| Id | Original | Rust item | Kind | Row | |
|---|---|---|---|---|---|
| F1 | `chminisubgame_entrypoint_0` | `host_info` | ported | C1 | fixed |
| F2 | `chminisubgame_entrypoint_1` | `mine_info` | ported | C1 | fixed |
| F3 | `func_80800018_chminisubgame` | `first_update` | ported | C2 | fixed |
| F4 | `func_808000C8_chminisubgame` | `update`; helper `time_up` (C3a) | ported, helper | C3 | fixed / preferred |
| F5 | `func_80800430_chminisubgame` | `on_remove` | ported | C4 | fixed |
| F6 | `func_80800484_chminisubgame` | `on_message`; helper `spawn_mine(world, host, order: MineOrder) -> i32` (C6) | ported, helper | C5, C6 | fixed / preferred |
| F7 | `func_80800A64_chminisubgame` | `free_point(world, host, slot: i32)` | ported | C11 | fixed |
| F8 | `func_80800AAC_chminisubgame` | `pick_point(world, host) -> i32` (−1: none) | ported | C7 | fixed |
| F9 | `func_80800BA8_chminisubgame` | `dialog_ended(world, host, dialog: i32, answer: i32)` | ported | C8 | fixed |
| F10 | `func_80800EC8_chminisubgame` | `mine::update` | ported | C9 | fixed |
| F11 | `func_80801058_chminisubgame` | `mine::on_message` | ported | C10 | fixed |
| F12 | `func_808011DC_chminisubgame` | `mine::burst(world, mine, sprite: u8, count: i32)` | ported | C12 | fixed |
| F13 | `func_80801248_chminisubgame` | `mine::explode(world, mine)` | ported | C12 | fixed |

## 6. The cut

One file (about 480 lines of Rust expected); the mine in a private
`mod mine`. F6 (140 lines) keeps the message switch and moves the
`AFTER_LOOP` arm into `spawn_mine` (preferred).

## 7. Idioms

- C3: state 2 falls into state 1 when the time is not up (the C's
  fall-through): `if !time_up { spawn_step(…) }` in one arm.
- C9: state 1 falls into 2: a shared helper `chase`.
- C10: `SHOT` falls into `TOUCHED`.
- C3a, C8: the ladders as `match` on tuples, the result's three values
  as `RecordResult`.

## 8. Names (ids N)

N1 `HOST` 0x4AD, `MINE` 0x4AE, `MINE_POINT` 0x1C0, `JIGGY` `(0x1F, 1)`,
`RECORD` 0x88, `JIGGY_SCORE` 60, `MAX_MINES` 15, `MIN_DISTANCE` 1200.
N2 flags `ROUND_FLAG` (the local alias of `GameFlag::FLAG_0`, Q-5c10-11, P1-06, D-W5-82), `RULES_HEARD` (0x6E5). N3 texts
0x102C..0x1034, 0x1046, 0x1049..0x104C, 0xCEB, 0xCEC; the counter 0xFC;
replay entry 0x6A; the maps 0x181 and 0x1A9; the interrupt `INTERRUPT_85` (`InterruptId(0x85)`, not on main: a module constant); the
voice 0x22.

## 9. For the specification and the adapter

- C3: counts 14 and 15; each roll band; the ladder's every arm with the
  three `RecordResult`s.
- C6: slot −1 with kinds 0 and 2 (the fade-in rule), slot 0..59.
- C7: no props; all cells used; a cooling cell freed.
- C9, C10: a radius outside `i32` (O9); flag 0 set and clear.

## 10. Considered and rejected

- `finish_round` for C3a: three records and the 60-point jiggy rule do
  not match T20's lines (Q-5c10-2).
- A global for `B_80801590`: scratch of one call (R-1.5: a local).

## 11. Open questions

- **Q-5c10-12 (against 5c-6).** The mines' `TOUCHED` (0x3E) is sent by
  the host to every mine and by a mine to itself: the receiver's name
  `DETONATE` would read better than 4a's `TOUCHED`. Recommended: keep
  4a's name and alias (P2-18: the sender's name).
  **Answered (2026-12-12, P1-01):** `TOUCHED` stays (one meaning, the
  sender's name).

## 12. Checks

- [x] 13 functions, 13 F ids
- [x] stop points C6, C9, C10; draws C3, C6, C7
- [x] declarations in `src/mini_sub_challenge.rs` (group report)
