# Plan: `subsystems::minigame::{multiplayer_fps, multiplayer_fps::radar, multiplayer_fps::spawn_points}` (from `ch/fpsgame.c`, `sc/radar.c`, `su/deathmatch.c`)

> **Erratum (2026-12-19, 6-0 N15, Q-6-12):** session methods renamed by wave 6's interface plan; the porter uses the fixed names: `game_type` → `game_kind`; `it_player` → `designated_player`; `leave_multiplayer_round` → `leave_replay_entry`.

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

Group 5c-11; the group's §0 is in `jiggywiggy_challenge.md`.

> **Plan check 5c-11 (2026-12-22):** heading in the tool's form (the three
> modules), §2 names in full; §2.1 gives main's items of the calls
> (where a row's word differs, §2.1 wins); messages 0x71, 0x75, 0x78 by
> the catalogue's names; C40's height clamp is main's `clamp_symmetric`.
> Record `claude-workspace/wave5/coord/plancheck/PC_5c-11.md`.

## 1. Summary

The multiplayer first-person shooter's **controller** (actor 0x2C4, one
kind) sets the round up by the game type (death match, teams,
elimination, tag, one hit; `_gcstatusDll_entrypoint_14`): each player's
first-person mode and weapon set, the scoreboard's cards (5c-6), and in
tag the "it" player. It spawns the pickups on the map's cubes, says the
intro, then runs the round: kills score on the board (by team), downed
players fade out and come back at a spawn point far from the others
(`spawn_points`), proximity eggs are tracked per player (ten at most:
the oldest is dismissed), a round clock blinks in its last seconds, and
the round ends on the clock, the score limit or the last one standing.
The results card shows each score and highlights the best; phase 7
writes the tournament's scores and leaves. The **radar** draws, per
view, a background and a blip per player (friends white, enemies red;
special forms as arrows with a height).

## 2. Contract (ids C)

Data block 0 is `FpsState` (T9, 0x6B8 bytes): player count (+0), flag
word (+4, bit 0 "frozen"), pending downs (+8), the "it" timer and period
(+0xC, +0x10), the scoreboard (+0x14, 5c-6's `Scoreboard`), four
respawn slots (+0x530), phase (+0x550), phase timer (+0x554), the clock
(+0x558..+0x567), four egg lists (+0x568, 0x54 each). The scoreboard's
calls are 5c-6's methods (`add_score` ep7, `score` ep8, `set_score` ep9,
`highlight_result` ep10, `flash` ep11) and free functions (`set_up` ep3,
`add_card` ep4, `show_popup` ep5, `update` ep6, `draw` ep12).

| Id | Original | Reads / writes | Calls, in order | Raw values | Domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|
| C1 | `chfpsgame_entrypoint_0` | – | descriptor `D_808021A0`: actor 0x2C4, update C3, `follow_path`, draw C17, on-remove C4, data block 0 of 0x6B8 bytes, first update C2, spawn `func_80107C2C`, message C5 | – | – | registry row | – |
| C2 | `func_808002FC_chfpsgame` first update | block | type := `game_type`; flags := 0; C13(INTRO); C27; count := `player_count` (`_gcstatusDll_entrypoint_11`); by type: 1, 4 → C34(type); 3 → C35; 2 → C36; 6 → C37; 5 → C11; others nothing | – | types 1..6, others | – | – |
| C3 | `func_808008D4_chfpsgame` update | – | C19, C14, C20, C23 (in that order) | the int function without a return | – | – | – |
| C4 | `func_8080090C_chfpsgame` | – | nothing | – | – | – | – |
| C5 | `func_80800914_chfpsgame` message | block | `MAP_LOADED` (P1-02) → C10 (with the actor looked up again), 1. `KILL` (scorer := word & 0xF, victim := word >> 4): by type: 5 → victim is "it" → `play_sfx_jingle(0x19)` (`func_800FC660`), C12, it timer := period; else pending + 1; 3 → `func_800FC660(0x19)`, C12, reply 1; 6 → C12, the victim's form 0xC → pending + 1; others → C12, pending + 1. `Message::MATCH_PLAYER_DIED` (0x71, was `DOWN`; player := word): type 6 → `send_interrupt_with_value(player, 0x83, 4.0)`; else C18(player, DOWN); pending − 1. `SHOW_EGG_POPUP` → `show_popup(board, word & 0xF, EGGS, (word >> 4) & 0xF)`. `EGG_LANDED` (0x73; was `EGG_PLACED`, D-W5-92) → C29(`egg_owner(word)`, word). `EGG_GONE` → C32(`egg_owner(word)`, word). `Message::CLOCKWORK_STATUS` (0x75, was `SET_TIMED_PICTURE`; the seconds in the high half, the owner's slot in the low half) → `set_score(board, word & 0xFFFF, TIMED_PICTURE, word >> 16)`. `DIALOG_ENDED` with text 0xCEC (high half) → C13(PLAYING). Handled 1, others 0 | the victim's arithmetic shift (`word >> 4` of an `i32`); the halves | each message, each type | – | – |
| C6 | `func_8080000C_chfpsgame`, `func_80800074_chfpsgame` | flags | set / clear / test bit n of the flag word (only bit 0 used) | – | – | – | – |
| C8 | `func_808000BC_chfpsgame` (mask) | – | OR over the session's players of `pressed_any(i, mask as u16)` | – | – | – | – |
| C9 | `func_80800138_chfpsgame` (on) | – | for each present player (`player_present(i)`, `func_800F6BE4`): `freeze_player(i, on)` (`func_800F7F98`); the count from `func_800F5898` | – | – | – | – |
| C10 | `func_8080019C_chfpsgame` (&actor) pickups | – | marker := the actor's; cubes 0x2BA (up to 28); map; weapon set; per cube: `pickup_for_prop(map, set, cube selector − 0x32)` → id (0 none; 1..5 → 0x1C8..0x1CC; 6 → 0x2B8; 7 → 0x1CD; others keep the previous cube's id); id ≠ 0 → `spawn_at_cube(id, cube, cube field)`, its `placement_value` := 0x33, look the controller up again (D-27) | a result above 7 on the first cube reads an unset id: the port panics (Q-5c11-13, P1-10; §9) | results 0..7 | – | – |
| C11 | `func_8080075C_chfpsgame` tag set-up | block | it := `it_player`; period by count (2: 6.0, 3: 4.0, 4: 2.0; others keep it); it timer := period; `set_up(board)`; cards (CHARACTER_SCORE, 0, 1), (EGGS, 2, 1); per player: it → `deathmatch_set_supply(p, 3, 0x19, 0x19)`, `deathmatch_select(p, 3)`; others → `deathmatch_set_supply(p, 1, 1, −1)`, `board.set_card_layer(p, EGGS, 0)` (5c-6's method, P1-05; Q-5c11-11) | the raw poke: board byte (player × 0x13C + 0x86) is `players[p].cards[2].layer`, which `set_card_layer` writes | counts 2..4 | – | – |
| C12 | `func_80800BCC_chfpsgame` (scorer, victim) kill score | board | team := `team_of(scorer)`; delta := 1, −1 when victim ≥ 0 and on the same team; team < 4 → `add_score(scorer, CHARACTER_SCORE, delta)`, `flash(scorer, CHARACTER_SCORE, 0.75)`; else every player of the team | – | teams 0..3, ≥ 4 | – | – |
| C13 | `func_80800CF8_chfpsgame` (phase) enter phase | block | INTRO: C9(true). READY: frozen := false. PLAYING: C9(false), `set_target_class(actor, 0x18)` (`func_8010A828`), C21; the main player's form 6 or 0xC → `set_music(0xC)`. LAST_STANDING: timer 2.0, frozen. OVER: C9(true), frozen, C22, C28, `messages::broadcast(world, Message::RECALLED, 0)` (0x78 to every actor; was `send_to_all_of(0x78, 0)` with `ROUND_OVER`). FADING: each player C18(ROUND_OVER); `start_jingle(0x16)`; form 6 or 0xC → `set_music(0)`. RESULTS: best := `score(0, CHARACTER_SCORE)`; timer 5.0; `add_card(RESULT, 5, 2)`; per player v := score, `set_score(i, RESULT, v)`, best := max; per player score = best → `highlight_result(i)`. LEAVING: per player `set_tournament_score(k, score(k))`; `leave_multiplayer_round`. Then phase := it | the max as the C's `v ≠ best && best < v` | phases 0..7 | – | – |
| C14 | `func_80800FF4_chfpsgame` phase machine | block | INTRO: no screen effect (`func_800C954C`) → say(0xCEC, 0x22, none, 0x6F), C13(READY). PLAYING: C17b; C15 → C13(OVER), return; C16 → C13(LAST_STANDING). LAST_STANDING: C17b; `count_down(timer)` → OVER, return; C15 → OVER. OVER: pending = 0 → FADING. FADING: all players' fade-out done (stops at the first not done) → C13(RESULTS); then **as RESULTS** (I1). RESULTS: `count_down(timer)` → LEAVING, return; timer < 4.5 and C8(0xD000) → LEAVING. Others nothing | – | phases | – | – |
| C15 | `func_8080121C_chfpsgame` round over | – | C26 → true; score limit ≠ 0 and some player's score = limit → true | – | – | – | – |
| C16 | `func_808012CC_chfpsgame` | – | type 3 and the sum of `deathmatch_count(p, 1)` over the players is 0 | – | – | – | – |
| C17b | `func_8080135C_chfpsgame` tag step | block | type 5 and `count_down(it timer)` → `func_800FC660(0xE)`, it timer := period, C12(it, −1) | – | – | – | – |
| C18 | `func_808013DC_chfpsgame` (player, state) respawn | slots | DOWN: `start_view_fade(p, 0x13)`, `fade_invisibility(p, 1, 0.0, 1.0)`, `(p, 2, 1.0, 0.01)`. WAITING: `set_bytes_54(p, 0, 0)`, `set_player_active(p, false)`, `set_player_visible(p, false)`, slot timer 5.0. RETURNING: `start_view_fade(p, 0x12)`; `spawn_points::choose(p)` → `set_player_rotation(p, rot)`, `set_player_position(p, pos)`; `set_health(p, max_health(p))`; `set_bytes_54(p, 1, 1)`; `end_invisibility(p)`; visible, collidable, active; `send_interrupt_with_value(p, 0x83, 0.0)`; `freeze_player(p, true)`. ALIVE: `freeze_player(p, false)`. ROUND_OVER: the previous state ALIVE or RETURNING → `start_view_fade(p, 0x13)`. Then slot state := state | – | states 0..4 | – | – |
| C19 | `func_808015EC_chfpsgame` respawn steps | slots | per session player: DOWN: fade-out done → C18(WAITING); WAITING: not frozen and (`count_down(slot timer)` or the player's controller presses 0xD000) → C18(RETURNING); RETURNING: fade-in done → C18(ALIVE) | the `||` short-circuits the controller read | – | – | – |
| C20 | `func_80801758_chfpsgame` | board | `update(board)` | – | – | – | – |
| C17 | `func_80801780_chfpsgame` draw | block | by the layer (`current_layer`): 3 → `draw(board, list, 1)`, `radar::build`, `radar::draw(list)`; 4 → C25, `draw(board, list, 2)` | – | layers 3, 4, others | – | – |
| C21 | `func_80801814_chfpsgame` start the clock | clock | minutes := `time_limit` (`_gcstatusDll_entrypoint_17`); ≠ 0 → minutes byte, seconds 0, start := minutes × 60 + 0.99, C24(10.99); else start 0, C24(0); remaining := start | – | – | – | – |
| C22 | `func_808018B0_chfpsgame` | clock | blinking 0, alpha 0, start 0 | – | – | – | – |
| C23 | `func_808018E0_chfpsgame` clock step | clock | start ≠ 0: `count_down(remaining)`; m := remaining × (1/60); whole := m as i32 as f32; minutes := whole as i32; seconds := ((m − whole) × 60) as i32 (both stored as bytes); blinking: step := (dt × 256) as i32; `count_down(blink timer)` → C24(0); blink timer > 1.0 → alpha := min(alpha + step × 4, 255); < 0.5 → max(alpha − step × 2, 0); else remaining < 10.99 → C24(60); else seconds = 0 → C24(2.5) | **stop points**: the four float-to-int conversions (O9: NaN `dt` or remaining); the byte stores keep the low 8 bits | – | – | – |
| C24 | `func_80801A8C_chfpsgame` (seconds) | clock | blink timer := seconds; blinking := seconds ≠ 0 | int without a return | – | – | – |
| C26 | `func_80801ADC_chfpsgame` | clock | start ≠ 0 and remaining = 0 | – | – | – | – |
| C25 | `func_80801B30_chfpsgame` clock draw | – | blinking only: frame := (frac(remaining × 0.5) × 20) as i32; picture origin (0x8F, 0x72), scale 0.75, sprite 0xB4F at that frame with the alpha; font: begin, alpha, style 3, white, open; the text minutes ":" two-digit seconds at (0x99, 0x72); close | **stop point**: the frame's conversion (O9); the text is formatted in Rust (`format!("{}:{:02}")`, the same bytes) | – | the font stub | – |
| C27 | `func_80801C5C_chfpsgame` | lists | each list's count and first id := 0 | – | – | – | – |
| C28 | `func_80801C9C_chfpsgame` remove all eggs | lists | per list: while count ≠ 0: count −= 1, `send_to_marker(eggs[count], REMOVE_EGG, 0)` | a negative count runs below the list: the port panics (Q-5c11-13, P1-10; §9) | counts 0..10 | – | – |
| C29 | `func_80801D40_chfpsgame` (owner, egg) register | list | C30; count ≥ 10 → C31; eggs[count] := (egg, `frame_counter`); count + 1 | – | owners 0..3 | – | – |
| C30 | `func_80801DF0_chfpsgame` | – | every registered egg of the first (player count) lists within 300 (squared distance < 90000) of the new egg → `send_to_actor(it, SHOT, 0)`; any → the new egg too | – | – | – | – |
| C31 | `func_80801F34_chfpsgame` dismiss the oldest | list | oldest := the first entry with the smallest time below now; `send_to_marker(oldest, DISMISS, 0)`; count − 1; swap-remove | no entry older than now leaves `oldest` unset: the port panics (Q-5c11-13, P1-10; §9) | – | – | – |
| C32 | `func_80802020_chfpsgame` (owner, egg) | list | count − 1 first; then the first match below the new count is replaced by the last | an unknown egg still decrements; an empty list goes to −1, where the port panics (Q-5c11-13, P1-10; §9) | – | – | – |
| C34..C37 | `func_808003D0_chfpsgame` (type), `func_808004E0_chfpsgame`, `func_808005B0_chfpsgame`, `func_808006A8_chfpsgame` | block, players | 1/4: weapon set := `weapon_set`; per player `set_weapon_set(p, set)`, `set_first_person_mode(p, 1, character_of(p))`; `set_up(board)`; cards (HEALTH, 0, 1), (CHARACTER_SCORE, 1, 1), (EGGS, 2, 1), (TIMED_PICTURE, 3, 0). 3: per player `set_weapon_set(p, 0)`, mode 3; cards (CHARACTER_SCORE, 0, 1), (EGGS, 2, 1). 2: set, mode 2; cards CHARACTER_SCORE, EGGS, (TIMED_PICTURE, 3, 0). 6: per player `set_lives(p, 1)`, `set_health(p, 1)` (`func_800A1870`), `deathmatch_set_mode(p, 1, 1)`; card (CHARACTER_SCORE, 0, 1) | – | – | – | – |

The radar and the spawn points:

| Id | Original | Reads / writes | Calls, in order | Raw values | Domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|
| C39 | `func_80800000_scradar` (list, origin, blip) | – | coordinates of the blip (`x`, `y` + origin, quarter pixels, `& !3`); SELF: a white cross; PLAYER: a dot with a halo; FLASHING: a cross shown when `frame_counter_bit(4)`; LARGE_FORM falls into SMALL_FORM: an arrow with a height offset (height × 8) as i32 | **stop point**: the height's conversion (O9); raw GBI macros (fog colour, texture rectangle) as typed commands | kinds 0..4 | display list | – |
| C40 | `func_8080074C_scradar`, `func_80800768_scradar`, `func_808007D4_scradar` | blip | set rgb; kind: form 0xC → SMALL_FORM, 6 → LARGE_FORM, state flag 0x20 → FLASHING, else PLAYER; place: relative position; horizontal distance; angle := wrap(atan(x, z, d) − viewer angle); d := min(d, 5000) × 0.01; x := (−sin(angle) × d) as i16; y := (−cos × d) as i16 ([D] I3); kinds 3, 4: height := `clamp_symmetric(rel y × 0.001, 1.0)` (−1..1, `func_800F0DC0`; plan check: was "min(…, 1.0)"), else 0 | **stop points**: x, y conversions (O9: NaN) | – | – | – |
| C41 | `scradar_entrypoint_0` build | radar state | views := `view_count`; special := C40-kind(player 0) = LARGE_FORM (I4); per view: friends 1, sprite and alpha by its team (ROM, the alpha column by `special`), enemies 0; per present player (0..7): its view, team, model alpha; per view: same team → own view and local player → friends[0] (alpha 0xC0), else friends[n++] (0x60); else enemies[n++] (model alpha); player stored; per view: origin ((w + x − 25) << 2, (h + y − 19) << 2) from the view rectangle; friends ≥ 1: friends[0] at (0, 0), kind SELF; viewer position and facing + 180; friends 1.. → C40 place, white; enemies → red (255, 32, 32), C40 place | a team of more than 6 runs into the enemies' slots (outside the domain: 4 players); the own player not local leaves friends[0].player from before (I4) | – | – | – |
| C42 | `scradar_entrypoint_1` draw | – | per view with friends: scale 1.25, alpha, mode 1, the background sprite into the frame; `begin_blips(list)`; per view: each friend, each enemy C39; pipe sync; cycle type 2-cycle | raw commands typed | – | display list | – |
| C45 | `sudeathmatch_entrypoint_0` (player) | spawn state | other alive players' positions; props 0x2B7 (up to 40) → none → `None`; candidates 0..n−1; n −= 1; candidates[last] := candidates[n]; while n > 0: pick := (`random_f32()` × (n − 0.5)) as i32; a player within 400 (squared < 160000) → n ≥ 2: swap-remove the pick, else accept; accept: offset x := `random_f32_in(−1, 1)` × radius, z likewise (radius `prop_radius`, as i32), position := prop + offset; rotation (0, `prop_yaw`, 0); last := the prop; `Some` | **random**: one draw per try, two on accepting; **stop point**: the pick's conversion (O9); exactly one prop gives `None` (n = 0 after the first step; I5) | props 0..40; last < 40 | random stub | – |

O9 stop points: C23, C25, C39, C40, C45. Exceptions to O6/O7: none
(`choose` returns `Option<SpawnPoint>` instead of the C's out-parameters
and 0/1).

### 2.1 Main items of the calls (plan check 5c-11, 2026-12-22)

Reach by rule 19a (as the challenge plan's §2.1): **direct** for pure
functions, `Actor`/`Framework` methods and items bound by `ActorWorld`;
else a method of `FpsServices` with the name and signature given (an
existing world trait's where main has one). The scoreboard and the
tournament are 5c-6's (not on main yet; record §7).

| Plan word (rows) | Original | Main item | Reach |
|---|---|---|---|
| `game_type`, `it_player`, `player_count`, `character_of`, `team_of`, `time_limit`, `score_limit`, `weapon_set`, `leave_multiplayer_round` (erratum) | `_gcstatusDll_entrypoint_14`, `_15`, `_11`, `_13`, `_16`, `_17`, `_18`, `_19`, `_gcfrontend_entrypoint_10` | `session::SessionWorld::{game_kind, designated_player, player_count, character_of, team_of, time_limit, score_limit, weapon_set, leave_replay_entry}` (all `i32`, players as `i32`) | `SessionWorld` |
| scoreboard `set_up`, `add_card`, `show_popup`, `update`, `draw`, `add_score`, `score`, `set_score`, `highlight_result`, `flash`, `set_card_layer` | `_sumultiscore_entrypoint_3..12` | 5c-6 `subsystems::minigame::scoreboard` F-B4, F-B5, F-B7, F-B8, F-B19, F-B14..F-B18, F-B23 | 5c-6 dependency (core shell `scoreboard`, D-15) |
| `set_tournament_score` (C13) | `func_800AA20C` | 5c-6 `MinigameWorld::set_tournament_score` (`Tournament::set_round_score`, `minigame.md` F-M25) | 5c-6 dependency |
| `play_sfx_jingle`, `func_800FC660` (C5, C17b) | `func_800FC660` | `Music::start_track_at` (that wrapper) | `MusicWorld::start_track` |
| `start_jingle` (C13) | `func_800FC6B0` | `Music::start_track_if_free` | `MusicWorld::start_track_if_free` |
| `set_music(0xC / 0)` (C13) | `func_800FDC28` | `Music::set_theme_phase` | services `set_theme_phase(&mut self, phase: u32)` (main's name) |
| `send_interrupt_with_value` (C5, C18) | `func_800F7C0C` | `state_machine::requests::send_interrupt_with_value` | services of that name (`SendBounds`) |
| `egg_owner(word)` (C5) | `_suegg_entrypoint_7` | `actors::player::abilities::eggs::common::egg_owner(world, egg: MarkerId) -> PlayerSlot` | services of that name (`EggActorBounds`) |
| `pressed_any(i, mask)` (C8) | `func_80016BBC` | `bt_input::controller::InputState::pressed_buttons(pad, mask) -> u32` | services over the input state |
| `player_present`, the count (C9, C45) | `func_800F6BE4`, `func_800F5898`, `func_800F6438` | `Players::in_use`, `Players::slot_count`, `api::queries::is_present` | services of those names |
| `freeze_player(i, on)` (C9, C18) | `func_800F7F98` | `api::actions::set_input_frozen_of(world, player, frozen)` | services of that name |
| cubes; the map (C10) | `_gccubesearch_entrypoint_9`, `func_800EA05C` | `world::spatial::prop_search::props_with_id`, `WorldManager::current_map` | services of those names |
| `pickup_for_prop(map, set, n)` (C10) | `_bsfirstp_entrypoint_3` | `first_person::combat::FirstPersonTables::aim_record_field(state, index, field) -> u32` | services over the first person's tables |
| `spawn_at_cube` (C10) | `func_801085CC` | `actors::framework::spawn::spawn_at_short` | direct |
| `placement_value := 0x33` (C10) | – | `BehaviourFlags::set_placement_value` | direct |
| `deathmatch_set_supply`, `deathmatch_select`, `deathmatch_set_mode`, `deathmatch_count` (C11, C16, C34..C37) | `_badeathmatch_entrypoint_10`, `_7`, `_11`, `_9` | `abilities::deathmatch_ammo::DeathmatchAmmo::{set_ammo(egg, ammo, max), set_current(egg), set_locks(locks, on)}`, `deathmatch_count` | services over the player's `DeathmatchAmmo`; `deathmatch_count` of that name |
| `set_target_class(actor, 0x18)` (C13) | `func_8010A828` | `actors::framework::draw::set_target_classes(framework, actor, DrawLayerMask)` | direct |
| the main player's form (C13, C40) | `func_800F5410`, `func_800F54E4`, `func_800F53D0` | `CommonState::transformation`, `Players::main`, `Players::get` | services `main_player_transformation`, `transformation_of(player)` (main's names) |
| `count_down` (C14, C17b, C19, C23) | `func_800F1574`, `func_800D8FF8` | `bt_core::time::countdown_step(timer, delta) -> bool`, `FrameTime::delta` | direct |
| screen effect (C14) | `func_800C954C` | `bt_render::effects::transition_objects::TransitionPool::main_is_active` | services over the transition pool |
| say (C14) | `_subaddiedialog_entrypoint_11` | `kit::talk::start_dialog` | services `start_dialog` (`DialogWorld`) |
| `start_view_fade`, fade done, the player's pane (C14, C18, C19) | `func_800C968C`, `func_800C96CC`, `func_800C9714`, `func_800A4C68` | `TransitionPool::{start_listed, has_finished, is_active_or_missing}`, `camera::player_control::player_pane` | services over them |
| `fade_invisibility`, `end_invisibility` (C18) | `_bainvisible_entrypoint_8`, `_3` | `appearance::invisibility::{force_alpha, fade_in}` | services of those names (`InvisibilityBounds`) |
| `set_bytes_54` (C18) | `func_800A38F0` | `CommonState::set_push_switches(pushable, pushes_others)` | services over the player |
| `set_player_active` (C18) | `func_800F44DC` | `actors::player::lifecycle::set_active(world, player, active: i32)` | services of that name |
| `set_player_visible` (C18) | `func_80093370`, `func_8009337C` | `PlayerModel::{set_shown, set_shown_in_own_view}` | services over the player's model |
| `set_player_rotation`, `set_player_position` (C18) | `func_800F832C`, `func_800F8294` | `Player::set_rotation`, `lifecycle::place` | services |
| `set_health`, `max_health`, `set_lives` (C18, C37) | `func_800A1870`, `func_800A1760`, `func_800A18C8` | `vitals::{set_health, max_health, init_deathmatch_health}` | services of those names |
| `set_weapon_set`, `set_first_person_mode` (C34..C36) | `_bsfirstp_entrypoint_4`, `_5` | `first_person::combat::{apply_match_ammo, apply_match_health}` | services of those names (`CombatBounds`) |
| the controller presses (C19) | `func_800F54F0` | `Buttons::controller` | services over the player |
| `current_layer` (C17) | `func_800EB854` | `world::scene::draw_lists::Scene::current_draw_layer` | services |
| clock picture (C25) | `_fxdialog_entrypoint_1`, `_2`, `_4` | `subsystems::ui::screen_draw::DialogPictures::{set_origin, set_scale}`, `draw_dialog_sprite` | services |
| font (C25) | `func_800B7F14`, `func_800B811C`, `func_800B8C50`, `func_800B8C8C`, `func_800B8C98`, `func_800B8CBC`, `func_800B8E28` | `bt_render::sprite::bitmap_font::TextStyle::{begin, end, reset, set_alpha, set_font, set_color, draw_string}` | services over the world's text style |
| `frame_counter`, `frame_counter_bit(4)` (C29, C39) | `func_8001211C`, `func_8001210C` | `bt_core::time::FrameCounter::{frames, masked}` | direct |
| `send_to_marker` (C28, C31) | `func_8010114C` | `messages::send_to_marker` | direct |
| `send_to_actor(it, SHOT, 0)` (C30) | `func_8010108C` | `messages::send_message` | direct |
| the round-over broadcast (C13) | `func_80101238` | `messages::broadcast(world, message, arg) -> i32` | direct |
| distances, min/max (C30, C45) | `func_800EEB40`, `func_800EFC7C`, `func_800F0E28`, `func_800F1418` | `vec3::{distance_squared, distance_squared_xz}`, `scalar::{max_i32, min_i32}` | direct |
| radar: views, pane, shown, rectangle (C41, C42) | `func_800A946C`, `func_800A940C`, `func_800A9420`, `func_800A8A04` | `subsystems::camera::views::ViewSlots::{pane_count, pane, view_is_shown}`, `bt_render::gfx::split_screen::SplitScreen::pane_rect` | services |
| radar: player state, position, facing, alpha (C40, C41) | `func_800F6438`, `func_800F5A00`, `func_800F5F24`, `func_80092258`, `func_8009E674` | `api::queries::is_present`, `Player::position`, `movement::yaw::Yaw::get`, `appearance::model_draw::model_alpha`, `StateMachine::current_has` | services |
| radar: trig (C40) | `func_800136E4`, `func_800137F4`, `func_80013788`, `func_80013B70`, `func_800F0DC0`, `sqrtf` | `trig::{normalize_degrees, sin_cos_degrees, SinCos, atan2_degrees_with_hypot}`, `scalar::clamp_symmetric`, `f32::sqrt` | direct |
| radar: sprites, arena, tint (C42) | `func_800E2434`, `func_800E253C`, `func_800E257C`, `func_800E30E0`, `func_800A7180`, `func_800D674C`, `func_800B9990` | `bt_render::sprite::renderer::SpriteRenderer::{set_blend_alpha, set_scale, set_alpha, draw_screen_sprite_centered}`, `gfx::arena::FrameArenas::current`, `AssetCache::get`, `effects::tint::call_tint_setup` | services |
| radar: GBI macros (C39, C42) | the fog colour, texture rectangle, pipe sync, cycle type | `bt_render` `Command`s; whether `Command` has the texture rectangle and the fog colour: not checked on main (6-3 `radar.md` §12 asks the same; the first porter adds them) | – |
| spawn points: draws, prop place, radius, yaw (C45) | `func_800DC0C0`, `func_800DC178`, `_gspropctrl_entrypoint_11`, `_8`, `_12`, `func_800EE780` | `Rng::{next_unit, next_float_in}`, `vec3::short_to_float`, `NodeProp::radius`, `NodeParameter::high`, `vec3::add` | direct |
| data block (all) | `func_80100094`, `func_80106790` | `Actor::local_data`, `Actors::of_marker` | direct |

`spawn_points::choose` answers the core's
`actors::player::lifecycle::spawn::SpawnServices::deathmatch_spawn_point(&mut
self, player: PlayerSlot) -> Option<(Vec3, Vec3)>` (the place, and a
vector whose `y` is the yaw): its signature follows that up-call (record
§8).

## 3. State (ids T)

- **T1 `MultiplayerFpsContent`** (`Content::minigames.multiplayer_fps`):
  the radar's four views (`RadarState`, the TU's BSS `B_80800E50`,
  written every frame by C41) and the spawn points' last-used index
  (`SpawnPointState`, `B_808003C8`, kept across calls) as variables
  (Q-5c11-9, -10); the radar's ROM records (sprites and alphas by team).
  The two scratch arrays of `su/deathmatch.c` become locals.

## 4. Types (ids T)

T2 `GameType(i32)` (DEATHMATCH 1, TEAMS 2, ELIMINATION 3,
DEATHMATCH_PICKUPS 4, TAG 5, ONE_HIT 6; provisional, Q-5c11-12), T3
`Phase(i32)` (INTRO 0 .. LEAVING 7), T4 `Respawn(i32)` (ALIVE 0, DOWN 1,
WAITING 2, RETURNING 3, ROUND_OVER 4), T5 `PlayerRespawn`, T6
`RoundClock`, T7 `PlacedEgg`, T8 `EggList` (count `i32`), T9
`FpsState`, T10 `Kill`, T11 `BlipKind(u8)`, T12 `Blip`, T13
`RadarView`, T14 `RadarState`, T15 `RadarData`, T16
`SpawnPointState`, T17 `SpawnPoint`.

## 5. Functions (ids F)

| Id | Original | Rust item | fixed / pref |
|---|---|---|---|
| – | entry 0 | `fps_entry`, `fps_info` | fixed |
| F1..F5 | `808002FC`, `808008D4`, `8080090C`, `80800914`, `80801780` | `first_update`, `update`, `on_remove`, `message`, `draw` | fixed |
| F6, F7 | `8080000C`, `80800074` | `set_frozen`, `is_frozen` (bit 0 only: the bit argument is the literal 0 at every call) | pref |
| F8..F10 | `808000BC`, `80800138`, `8080019C` | `any_player_pressed`, `freeze_players`, `spawn_pickups` | pref |
| F33..F36, F11 | `808003D0`, `808004E0`, `808005B0`, `808006A8`, `8080075C` | `set_up_deathmatch`, `set_up_elimination`, `set_up_teams`, `set_up_one_hit`, `set_up_tag` | pref |
| F12..F20 | `80800BCC`, `80800CF8`, `80800FF4`, `8080121C`, `808012CC`, `8080135C`, `808013DC`, `808015EC`, `80801758` | `score_kill`, `enter_phase`, `step_phase`, `round_over`, `elimination_over`, `step_tag`, `enter_respawn`, `step_respawns`, `update_board` | pref |
| F21..F26 | `80801814`, `808018B0`, `808018E0`, `80801A8C`, `80801ADC`, `80801B30` | `start_clock`, `stop_clock`, `step_clock`, `blink`, `clock_ran_out`, `draw_clock` | pref |
| F27..F32 | `80801C5C`, `80801C9C`, `80801D40`, `80801DF0`, `80801F34`, `80802020` | `clear_eggs`, `remove_all_eggs`, `register_egg`, `set_off_neighbours`, `dismiss_oldest`, `unregister_egg` | pref |
| F37..F42 | `func_80800000_scradar`, `8080074C`, `80800768`, `808007D4`, entry 0, entry 1 | `radar::draw_blip`, `set_rgb`, `blip_kind_of`, `place_blip`, `build`, `draw` | entry points fixed |
| F43 | `sudeathmatch_entrypoint_0` | `spawn_points::choose(player) -> Option<SpawnPoint>` | fixed |

F6, F7 take the bit as the C does not need it: the C passes 0 at all
five calls; the port keeps one flag (O11; the word stays a word in the
state for the specification). Bundle `FpsWorld: GroupWorld`.

## 6. The cut

`multiplayer_fps.rs` (F1..F36), `multiplayer_fps/radar.rs` (F37..F42,
T11..T15), `multiplayer_fps/spawn_points.rs` (F43, T16, T17). No
function over 80 lines (C13 ~75, C41 ~80: the per-view pass and the
per-player pass may become two helpers, preferred).

## 7. Idioms

- **I1.** C14's FADING falls into RESULTS in the same call (with the
  timer as left by LAST_STANDING, or 5.0 if RESULTS was entered): a
  `match` arm that calls the RESULTS step at its end.
- **I2.** C5's kill word: `scorer = word & 0xF`, `victim = word >> 4` on
  `i32` (arithmetic: a −1 victim stays −1).
- **I3.** C40 calls the cosine without an argument in the C ([D]: the
  porter reads the compiled original; the register holds the angle
  passed to the sine, so `cos(angle)` is expected).
- **I4.** C41 decides the background's alpha column for every view by
  player 0's form; the own player's slot 0 is filled only for the local
  player of a view; otherwise slot 0 keeps the last frame's player
  (faithful; state of `RadarState`).
- **I5.** C45's quirks kept: the last-used candidate is overwritten by
  the last one before the loop (so it cannot be drawn again unless it
  is the last); with one prop the loop does not run; with one candidate
  left near a player it is accepted.
- **I6.** C10's id per result: a `match` over 0..7; other results keep
  the previous cube's id (`last: Option<ActorId>`, unset before the
  first cube: Q-5c11-13 (i)).

(C ids C7, C33, C38, C43, C44 are not used.)

## 8. Names (ids N)

N1 messages (§0.4); N2 cards (5c-6's `CardKind`); N3 jingles 0x16, 0x19,
0xE; the intro text 0xCEC (0x22, voice 0x6F); interrupt 0x83; fades
0x12, 0x13; buttons 0xD000; pickups 0x1C8..0x1CD, 0x2B8; cubes 0x2BA;
spawn props 0x2B7; music 0xC; the round-over broadcast `Message::RECALLED` (0x78); the clock sprite
0xB4F; the team colours of the blips (code literals).

## 9. For the specification and the adapter

- `FpsState` as `[[state]]` with 5c-6's scoreboard layout; `RadarState`
  and `SpawnPointState` as module state.
- C5: each message and type; victims −1 and on the same team.
- C14: FADING with the fades done and not; RESULTS at 4.5.
- C23, C25: NaN `dt` and remaining (stop points); the byte stores.
- C28..C32: counts 0, 10, a dismiss with equal times, an unknown egg.
- C41: 1..4 views, a team of four, player 0 in each form.
- C45: 0, 1, 2 and 40 props; players near every prop; the draws.
- Q-5c11-13 (P1-10): three panics with unique messages, each with a
  **DEVIATIONS row marked as a glitch candidate** (P1-22): the pickup
  table and the egg messages keep them out of play; outside that domain
  the port stops rather than invent a behaviour.
  - C10: "multiplayer_fps: pickup result above 7 on the first cube" (the
    original reads an unset id);
  - C31: "multiplayer_fps: no egg older than the frame" (the original
    sends `DISMISS` to an unset marker);
  - C32/C28: "multiplayer_fps: egg list index below 0" (the original
    decrements before its search and C28 then runs below the list).

## 10. Considered and rejected

- F-H3 for the results (5c-9/5c-10): it sorts and flashes; this ranks by
  `highlight_result` without a sort (G1).
- The radar as its own module outside the minigame: its only user is
  the shooter (§4.14).

## 11. Open questions

- **Q-5c11-9 (against 5-0's state rules; BSS).** `su/deathmatch.c`'s
  last-used index persists across calls and rounds; its two arrays are
  scratch. Options: (a) the index as state of
  `Content::minigames.multiplayer_fps`, the arrays as locals; (b) all
  three as state. Recommended (a).
  **Answered (2026-12-12, P1-13):** (a) reproduce: the last-used index
  is `Content::minigames.multiplayer_fps` state, the two arrays locals.
- **Q-5c11-10 (against 5-0; BSS).** The radar's four views are written
  every frame but read across frames by I4 (slot 0's player). Options:
  (a) module state (faithful); (b) a local per frame (changes I4).
  Recommended (a).
  **Answered (2026-12-12, P1-13):** (a) the four views are module state
  (K6, as P2-05), read across frames.
- **Q-5c11-11 (against 5c-6).** C11 pokes the EGGS card's layer of each
  non-"it" player to 0 (a raw byte of the board). Options: (a) 5c-6 adds
  `Scoreboard::set_card_layer(player, kind, layer)`; (b) the field is
  public and the kind writes it. Recommended (a).
  **Answered (2026-12-12, P1-05):** (a) 5c-6 adds
  `Scoreboard::set_card_layer(player, kind, layer)` (with
  `set_tournament_ascending`); C11 calls it.
- **Q-5c11-12 (names; against 5c-6 §4.18 / the session's owner).** The
  game types 1..6 and their names (`GameType`) are provisional, as is
  where the type lives (5c-6's `MinigameMode` is the minigames' mode,
  not the shooter's type). Recommended: the session's owner names them.
  **Answered (2026-12-12, P2-22):** the provisional names stay (the
  author renames at will); the multiplayer session's owner picks the
  type's home, not 5c-6's `MinigameMode`.
- **Q-5c11-13 (fidelity; PORTING_GUIDE "uninitialised", "out of
  bounds").** (i) C10: a pickup result above 7 on the first cube reads
  an unset id; (ii) C31: `oldest` unset when no egg is older than the
  frame counter (ten eggs in one frame); (iii) C32 decrements before
  searching (an unknown egg or an empty list), after which C28 runs
  below the list. Options: (a) report: the port panics with a message
  at (i), (ii) and at an index below 0 in (iii), DEVIATIONS rows;
  (b) define values (0, the first, clamp). Recommended (a) (domains:
  the pickup table and the egg messages keep them unreachable in play).
  **Answered (2026-12-12, P1-10):** (a) the port panics with a unique
  message at (i), (ii) and an index below 0 in (iii), each with a
  DEVIATIONS row marked as a glitch candidate (§9).

## 12. Checks

- [x] every function has a row and an F id (44: 37 + 6 + 1)
- [x] stop points: C23, C25, C39, C40, C45
- [x] random draws named in order (C45)
- [x] raw values named (the kill word, the board poke, quarter pixels)
- [x] no values of initialised data, no quoted C
- [x] declarations in the scratch crate; `cargo check` clean
