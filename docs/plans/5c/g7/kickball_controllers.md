# Plan: `kickball::{controller, mayan, colosseum}` (from `ch/stoneballcontrol.c`, `ch/collballcontrol.c`: the controllers; decomp `dd255b2`)

> **Erratum (2026-12-19, 6-0 N15, Q-6-12):** session methods renamed by wave 6's interface plan; the porter uses the fixed names: `replay_active` → `in_replay_mode`.

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

> **Plan check 5c-7 (2026-12-22):** aligned to main `29b3c97` and to 5c-6's checked API (`PC_5c-6.md` §8, D-W5-83): the ranking is `scoreboard::rank` called directly over `ScoreboardServices` (was `MinigameWorld::rank_scores`); the records and the tournament's order stay `MinigameWorld` methods (5c-6 U1). §2 names every original in full (C33: the Colosseum's 8 kicker rows). This unit ports 43 originals (§0.1 of `kickball.md`); it is the third of the group (after `kickball.md`, `kickball_kickers.md`; D-W5-93), renames flag 0x65A and moves its 23 shared rows to `kickball::controller` (§11, Q-PC7-1, -3, -4). Main's names: §5 and §0.7 of `kickball.md`. Record: `claude-workspace/wave5/coord/plancheck/PC_5c-7.md`.

Group 5c-7, unit 2 of 4. The group's conventions, flag views, messages,
the twins' comparison and the demand are §0 of `kickball.md`.

## 1. Summary

The match controller of each game: the opening (players held at their
starts, the stage's shot and line), the match (the timer, the balls kept
at their quotas, the scores on the HUD), the end (the ranking, the
record, the jingle, the result dialog, the exit), and its message hook
(the shot's end and steps, the dialogs' ends and queries, the deferred
ball spawns). 50 originals: 22 rows are the 12 functions of the shared
`kickball::controller` (11 pairs and the Mayan opening step, §0.2), 8
Colosseum rows are shared kicker functions planned in
`kickball_kickers.md`, 18 are each game's own (9 + 9), 2 descriptors.

## 2. Contract table

Shared (`kickball::controller`, R-param over `&KickballGame`):

| C | Original | Reads / writes | Calls | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `func_80800000_chstoneballcontrol`, `func_80800000_chcollballcontrol` (both) | r the actor's marker and position | `kit::talk::start_dialog(world, Some(marker), text.0, options with the code's bits, &position, the code's portrait as the argument)` (`text: DialogId`, D-W5-84) | none | the options word | – | – | – | the Mayan's result (no caller reads it) |
| C2 | `func_80800114_chstoneballcontrol`, `func_80800114_chcollballcontrol` (both) | ROM row [stage][index] | – | none | – | – | stage 0 to 4, index below the game's columns [O5: data-driven: the tables are ROM content; out of range panics (E)] | – | – |
| C3 | `func_80800130_chstoneballcontrol` / `func_80800138_chcollballcontrol` | ROM row [stage] | – | none | – | – | as C2 | – | – |
| C4 | `func_80800F24_chstoneballcontrol` / `func_80800D60_chcollballcontrol` | w lifecycle bit 19 | `SessionWorld::in_replay_mode` only when not played before (the `||`'s order); short: bit 19 on, `show_intro_text(game's strings, game's index + stage, 0, 0)`; else bit 19 off, `show_map_intro_text(true)` | none | – | – | stage 0 to 4 | – | – |
| C5 | `func_80800144_chstoneballcontrol` (Mayan; the Colosseum's update arm) | r presentation 23..20, bit 20; w state number | `hold_players_at_start` (F19); flag 0x6AD (`ui::intro_text::SHOWING_FLAG`) clear, phase ≠ 1, not talking → phase 2: `main_release_pod(false)`; a round → `fix_main_camera(0)`; C1(opening text, 0); state `READY` (raw) | none | – | – | – | – | – |
| C6 | `func_8080079C_chstoneballcontrol` / `func_808006FC_chcollballcontrol` (update) | r/w block 0's two cooldowns (−= frame time), state number, timer | `OPENING` C5; `READY` F19; `RESULT` F21(flash, count); `PLAYING` F21(no flash), the game's replenish, `timers::timer_crossed_time(world, TimerSlot(0), 6.0)` (D1) → `set_theme_phase` (the game's; services method) and return, `timers::timer_expired(world, TimerSlot(0))` → the game's end; `FREE_PLAY` replenish; `LEAVING` F21(flash), timer > 0 → timer −= frame time, else `warp_to(game's exit)` | none | – | – | – | the game's end and replenish as `fn` arguments (I1) | – |
| C7 | `func_8080120C_chstoneballcontrol` / `func_80801038_chcollballcontrol` (on-remove) | r `set_up`, stage | set up → `store_progress_flag(GameFlag::KICKBALL_RUNNING, 0)`; multiplayer → players 0 to 7 present → `ControlMaskStack::pop` | none | – | – | – | – | – |
| C8 | `func_80801734_chstoneballcontrol` / `func_80801500_chcollballcontrol` | r team count | C10 per slot | none | – | – | – | – | – |
| C9 | `func_808017AC_chstoneballcontrol` / `func_80801578_chcollballcontrol` | – | the kicker's actor (`actor_of_marker(marker)`); mode `PLAY` → `kicker::set_state(CHASE)`, `HOLD` → `STAND` | none | – | – | marker set [O5: a kicker slot holds its marker] | – | – |
| C10 | `func_80801808_chstoneballcontrol` / `func_808015D4_chcollballcontrol` | r `slot_kinds[slot]` | `PLAYER` → C11; `KICKER` → C9 | none | – | – | slot below 4 | – | – |
| C11 | `func_80800EBC_chstoneballcontrol` / `func_80800CF8_chcollballcontrol` [D: declared `int`, no `return`; no caller reads it] | – | `PLAY` → `set_control_lock(player, 0)`; `HOLD` → lock 2, `attach::send_attach_event(world, player, 3, 0, 0)` | none | – | – | modes 0, 1; others nothing | – | – |
| C12 | `func_80800DB4_chstoneballcontrol` / `func_80800BF0_chcollballcontrol` (blast; the Mayan original's mapping target is `mayan::ball`, so its row counts in `kickball_balls.md` C13) | r team count | per slot: a player within 200 of the centre (`is_point_in_circle_xz`) → `send_interrupt(player, InterruptId::STONY_KICKED)` (0x38); else the slot's kicker (F10, `actor_of_marker`) within 200 → `kicker::knock` | none | – | – | non-player slots hold a kicker [O5] | – | – |

Mayan (`kickball::mayan`):

| C | Original | Reads / writes | Calls | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C13 | `func_80800210_chstoneballcontrol` (spawn) | w the ball's position x and z, partner | by kind: `spawn_at_actor(the game's ball id, controller)`; not the temple → x, z `next_float_in(±470)`; temple: kind ≠ 6 → the field's rectangle, kind 6 → the fixed point | the spawn's position conversion (4a's row) | – | – | kinds 1, 2, 3, 6 [O5: other kinds use an unset register; the argument arrives by `AFTER_LOOP`, whose senders in the group send 1 to 3; not data-driven; panic `"mayan::spawn_ball: ball kind outside the arms (glitch candidate, P1-12)"` with a DEVIATIONS row marked as a glitch candidate: Q-5c7-7]; a spawn that fails: `None` panics (the C writes through null) | – | – |
| C14 | `func_80800360_chstoneballcontrol` (message; **port from the assembly**, the mapping's note) | r/w presentation 23..20, bit 20, block 0's stage, winner, score; w state | `SHOT_END` → phase 2, reply 3; `POD_NODE_REACHED` (0x0E, P1-03) → the stage's chance (rounds only), `main_node_camera_passed(world, chance)` (the row's value is the node camera's mark, D-W5-16) → `kit::talk::start_dialog(the stage's line, 6, the stage's kicker's position, 0)`, talking on, reply 3; `DIALOG_ENDED` by text: the result texts → `MinigameWorld::submit_record(RecordOrder::HIGHER_IS_BETTER, record of stage, score 0)` `RecordResult::Beaten` → the record line, else the "again?" line; that line's end → replay: `restart_replay_entry` or `leave_replay_entry` by the answer; else `warp_to(current map, 1)` or the temple; the opening line's end → `set_theme_phase`, `start_timer(TimerSlot(0), seconds, seconds)`, `enable_timer(TimerSlot(0), true)`, `set_all_modes(PLAY)`, state `PLAYING`; the stage lines' ends → talking off; the multiplayer results → `leave_replay_entry`. `DIALOG_CHOICE`: the winner, the record (`MinigameWorld::record`); `AFTER_LOOP` → C13; `MAP_LOADED` (0x49, P1-02) → rounds: not replay and `replace_progress_flag(first-time flag of the stage, true)` was clear → `main_enter_pod_with_node_camera(marker, None, 1, the code's flags)`, phase 1; else `fix_main_camera(0)`; multiplayer → `kit::multi::fix_cameras(world, 0)`. Default 0, else 1 | the float-to-`i32` of the seconds (`truncate_to_i32` of the converted ROM value) | the two halves of the argument as `i16` | – | the chance of stages 3, 4 is unset [O5: `POD_NODE_REACHED` comes only during the rounds' shot; panic `"mayan::on_message: node-reached chance unset for stage 3 or 4 (glitch candidate, P1-12)"`, a DEVIATIONS row marked as a glitch candidate: Q-5c7-7] | – | – |
| C15 | `func_80800908_chstoneballcontrol` (end) | w state, winners, winner, timer | state `RESULT`, `set_theme_phase(0)`, `set_all_modes(HOLD)`; `scoreboard::rank(world, &scores, count, false)` (5c-6 U3; was `rank_scores`); rounds: played before → won alone: jingle, result text; else the other text, jingle (the C's order per arm); not before → won alone: `submit_record`, `set_progress_flag(0x9CB)`, jingle (`MusicWorld::start_track_if_free`), `start_animation(LEAVING)`, timer 2.5; second or third: the line, jingle (orders per arm); fourth: line, jingle; else winners by place 1, `winner` and the text by the ranking's winner, jingle, line | none | – | – | count 2 to 4 (Q-5c6-8) | – | – |
| C16 | `func_80800F9C_chstoneballcontrol` (first update) | w block 0 (stage, `set_up`, team count, slot kinds, kickers) | stage F5; `set_up` off; flag 0x667 or not a Stony (`main_player_has_transformation_in`) → `Framework::mark_for_deletion`; not the temple → `store_progress_flag(GameFlag::KICKBALL_RUNNING, 1)`; team count ROM row; stage 0/1 → C4(flag), stage 2 → C4(`is_spawned`, `func_800D0A9C`, P1-24) then as 3; multiplayer → present players `ControlMaskStack::push` (mask 0), count = `SessionWorld::player_count`; M5; slot kinds; per slot: kicker → `spawn_at_actor(kicker id)`, its marker, its partner; M6; temple → M7, state `FREE_PLAY` (raw); F20; `set_up` on | the spawn's (4a) | – | – | – | – | – |
| C17 | `func_8080128C_chstoneballcontrol` | w holding, kickers for slots below the count | – | none | – | – | – | – | – |
| C18 | `func_80801330_chstoneballcontrol` (place) | r slot kind; w the kicker's position, block +8, yaw, target yaw | kicker: F18, copy into the kicker's previous position, F17 yaw, `kicker::set_slot`; player and not the temple: lock 2, `set_rotation`, F18, `place`; then holding cleared | none | – | – | – | – | – |
| C19 | `func_8080145C_chstoneballcontrol` (replenish) | r the counts (from the ROM start row), stage | M8; temple: by flags 0x5F/0x9EA, 0x5E/0x9E9 the kind, only with no ball → `defer_message(kind)`; else the first kind below its quota → defer; else the total below quota 0 → M9 | none | – | – | – | – | the count's start row is ROM (Q-5c7-9) |
| C20 | `func_80801638_chstoneballcontrol` (count) | w counts 0 to 2, increments 1 to 3 | `kit::find::actors_of_ids(framework, the ROM list, 20)`; by actor id; total | none | – | – | – | out array (I21) | – |
| C21 | `func_80801884_chstoneballcontrol` (random) | r stage, state | a random unit first; not (temple and state `OPENING`) → by the stage's two thresholds the kind 1, 2 or 3, `defer_message` | none | – | – | stage row [O5, E] | – | – |
| C22 | `chstoneballcontrol_entrypoint_0` | – | descriptor (K2) | – | – | – | – | registry row | – |

Colosseum (`kickball::colosseum`; the shared kicker rows `80800040` to
`808000F4`, `80800B5C`, `808010B8`, `808010F8` are K-F1 to K-F5, K-F7 to
K-F9 of `kickball_kickers.md`):

| C | Original | Reads / writes | Calls | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C23 | `func_8080014C_chcollballcontrol` [D: K&R with the actor as `s32`] | w scores of the team count | the second round's start score (a code literal), else 0 | none | – | – | – | – | – |
| C24 | `func_808001B8_chcollballcontrol` (spawn) | w position x, z, partner; big balls' bit 19 | kinds 1, 6 scoring; 5 scoring and big; 3 bursting; 2 penalty; 4 penalty and big; x, z `next_float_in(±470)` | the spawn's | – | – | kinds 1 to 6 [O5 as C13; panic `"colosseum::spawn_ball: ball kind outside the arms (glitch candidate, P1-12)"`] | – | – |
| C25 | `func_808002B8_chcollballcontrol` (message; **port from the assembly**) | as C14 | as C14 with the Colosseum's texts and: the record with `LOWER_IS_BETTER` and the score plus the code's offset (the query subtracts it); the "again?" line's options; the opening line's end also C23; the stage line at the slot stage + 1's kicker. The C shows fallthroughs from `SHOT_END` into `POD_NODE_REACHED` into `DIALOG_ENDED` and no reply at the end: the porter takes the arms and the replies from the assembly in `oracle_build/us` (P1-12, P2-01; Q-5c7-7); the stage-3/4 chance panics as C14 with `"colosseum::on_message: …"` | as C14 | as C14 | – | as C14 | – | – |
| C26 | `func_808008FC_chcollballcontrol` (end) | as C15 | as C15 with: `set_all_modes(HOLD)` before `set_theme_phase(0)`; `scoreboard::rank(…, true)`; the rounds' test is stage below 4 (so the temple's stage 3, which no Colosseum map has, takes it); the record `RecordOrder::LOWER_IS_BETTER` with the offset, flag 0xA17; multiplayer: `MinigameWorld::set_tournament_ascending(1)` first (5c-6's `rank` calls F-M24 again inside) | none | – | – | as C15 | – | – |
| C27 | `func_80800DD8_chcollballcontrol` (first update) | as C16 | as C16 without the flag 0x667 test and the temple; flag 0x65A (`KICKBALL_RUNNING`) always; intro flags 0x368, 0x369, the collectible's; the slots cleared inline; kicker id 0x19F; CC-F6 | as C16 | – | – | – | – | – |
| C28 | `func_80801108_chcollballcontrol` (place) | as C18 without the kicker's previous position and the holding's clear; the player without the temple's test | – | none | – | – | – | – | – |
| C29 | `func_808011E8_chcollballcontrol` (replenish) | r counts | CC-F8; kinds 1 to 5 below their quotas → defer; else total below quota 0 → CC-F9 | none | – | – | – | – | the count's start row (zeroed by CC-F8 first) |
| C30 | `func_80801350_chcollballcontrol` (count) | w six counts | `GridWorld::cubes_around_and_outside(position)` with `CubeProps::in_range` (was `markers_around(position, outside too)`): marker kinds by size (bit 19 of the actor) | none | – | – | – | out array | – |
| C31 | `func_80801650_chcollballcontrol` (random) | r stage, state | a random unit; the exit map and state `OPENING` → nothing; below threshold 0 and not the second round → `chance(0.5)` (drawn first) or round 1 → scoring else big scoring; below threshold 1 → `chance(0.5)` penalty else big penalty; else bursting; defer | none | – | – | stage row [O5] | – | – |
| C32 | `chcollballcontrol_entrypoint_0` | – | descriptor | – | – | – | – | registry row | – |
| C33 | `func_80800040_chcollballcontrol`, `func_80800070_chcollballcontrol`, `func_8080009C_chcollballcontrol`, `func_808000C8_chcollballcontrol`, `func_808000F4_chcollballcontrol`, `func_80800B5C_chcollballcontrol`, `func_808010B8_chcollballcontrol`, `func_808010F8_chcollballcontrol` (mapping target `colosseum`; plan check 5c-7) | → the shared `kicker::{top_speed, carry_speed, slow_speed, speed_step, brake_step, knock, set_slot, slot_of}`: contracts C1 to C5, C7 to C9 of `kickball_kickers.md` | – | – | – | – | – | – | – |

## 3. State

The controller's block 0 is `Match` (T7 of `kickball.md`). No state of
its own; the ROM rows are `KickballData::{mayan, colosseum}`
(`GameTables`).

## 4. Types

`controller::states` (T-C1 [fixed, Q-5-9]: `OPENING` 1, `READY` 3,
`PLAYING` 4, `RESULT` 6, `FREE_PLAY` 7, `LEAVING` 8); `SlotMode` (T-C2
[fixed, O2]: `PLAY` 0, `HOLD` 1); `mayan::BallSpawn`,
`colosseum::BallSpawn` (T-C3 [fixed, O2]: the deferred spawn's kinds;
two types because the games' sets differ); `mayan::GAME`,
`colosseum::GAME` (`KickballGame` consts, R-param [preferred, Q-5c7-1]);
the texts (`DialogId`, D-W5-84) and records (`RecordId`, 5c-6 U1) as
constants of `mayan::texts`, `mayan::records` and the Colosseum's (code
literals); the flags beside `GameFlag` (5-0 §4.3; 0x65A is main's
`KICKBALL_NO_JUMP`, which this unit renames `GameFlag::KICKBALL_RUNNING`
with `stony.rs`'s reader in the same commit, D-W5-93), the ball and kicker ids in `actor_ids`, the maps as
`MapId` constants with the `maps.h` names (`kickball.md` §0.3).

## 5. Functions

| F | Original | Rust | Status | C | Decision |
|---|---|---|---|---|---|
| C-F1 | `func_80800000_chstoneballcontrol`, `func_80800000_chcollballcontrol` | `controller::say` | merged (§0.2 (c)) | C1 | fixed |
| C-F2 | `func_80800114_chstoneballcontrol`, `func_80800114_chcollballcontrol` | `controller::quota` | merged | C2 | fixed |
| C-F3 | `func_80800130_chstoneballcontrol`, `func_80800138_chcollballcontrol` | `controller::match_seconds` | merged | C3 | fixed |
| C-F4 | `func_80800F24_chstoneballcontrol`, `func_80800D60_chcollballcontrol` | `controller::show_intro` | merged (R-param) | C4 | preferred (Q-5c7-1) |
| C-F5 | `func_80800144_chstoneballcontrol` | `controller::opening_step` | merged (the Colosseum's arm) | C5 | preferred (Q-5c7-1) |
| C-F6 | `func_8080079C_chstoneballcontrol`, `func_808006FC_chcollballcontrol` | `controller::update` (+ hooks `mayan::update`, `colosseum::update`) | merged (R-param) | C6 | preferred (Q-5c7-1) |
| C-F7 | `func_8080120C_chstoneballcontrol`, `func_80801038_chcollballcontrol` | `controller::on_remove` | merged | C7 | fixed |
| C-F8 | `func_80801734_chstoneballcontrol`, `func_80801500_chcollballcontrol` | `controller::set_all_modes` | merged | C8 | fixed |
| C-F9 | `func_808017AC_chstoneballcontrol`, `func_80801578_chcollballcontrol` | `controller::set_kicker_mode` | merged | C9 | fixed |
| C-F10 | `func_80801808_chstoneballcontrol`, `func_808015D4_chcollballcontrol` | `controller::set_slot_mode` | merged | C10 | fixed |
| C-F11 | `func_80800EBC_chstoneballcontrol`, `func_80800CF8_chcollballcontrol` | `controller::set_player_mode` | merged | C11 | fixed |
| C-F12 | `func_80800DB4_chstoneballcontrol` (row in `kickball_balls.md`), `func_80800BF0_chcollballcontrol` | `controller::blast` | merged | C12 | fixed |
| M-F1 | `func_80800210_chstoneballcontrol` | `mayan::spawn_ball(world, controller, BallSpawn)` | ported | C13 | fixed |
| M-F2 | `func_80800360_chstoneballcontrol` | `mayan::on_message` (message hook) | ported (from the assembly) | C14 | fixed |
| M-F3 | `func_80800908_chstoneballcontrol` | `mayan::end_match` | ported | C15 | fixed |
| M-F4 | `func_80800F9C_chstoneballcontrol` | `mayan::first_update` (hook) | ported | C16 | fixed |
| M-F5 | `func_8080128C_chstoneballcontrol` | `mayan::clear_slots` | ported | C17 | fixed |
| M-F6 | `func_80801330_chstoneballcontrol` | `mayan::place_slot` | ported | C18 | fixed |
| M-F7 | `func_8080145C_chstoneballcontrol` | `mayan::replenish` | ported | C19 | fixed |
| M-F8 | `func_80801638_chstoneballcontrol` | `mayan::count_balls(world, controller, &mut [i32; 4])` | ported | C20 | fixed |
| M-F9 | `func_80801884_chstoneballcontrol` | `mayan::spawn_random` | ported | C21 | fixed |
| M-F10 | `chstoneballcontrol_entrypoint_0` | `mayan::controller_info` (+ `controller_entry`) | ported | C22 | fixed |
| CC-F1 | `func_8080014C_chcollballcontrol` | `colosseum::reset_scores` | ported | C23 | fixed |
| CC-F2 | `func_808001B8_chcollballcontrol` | `colosseum::spawn_ball` | ported | C24 | fixed |
| CC-F3 | `func_808002B8_chcollballcontrol` | `colosseum::on_message` | ported (from the assembly) | C25 | fixed |
| CC-F4 | `func_808008FC_chcollballcontrol` | `colosseum::end_match` | ported | C26 | fixed |
| CC-F5 | `func_80800DD8_chcollballcontrol` | `colosseum::first_update` | ported | C27 | fixed |
| CC-F6 | `func_80801108_chcollballcontrol` | `colosseum::place_slot` | ported | C28 | fixed |
| CC-F7 | `func_808011E8_chcollballcontrol` | `colosseum::replenish` | ported | C29 | fixed |
| CC-F8 | `func_80801350_chcollballcontrol` | `colosseum::count_balls(world, controller, &mut [i32; 6])` | ported | C30 | fixed |
| CC-F9 | `func_80801650_chcollballcontrol` | `colosseum::spawn_random` | ported | C31 | fixed |
| CC-F10 | `chcollballcontrol_entrypoint_0` | `colosseum::controller_info` | ported | C32 | fixed |
| – | `func_80800040…808000F4`, `80800B5C`, `808010B8`, `808010F8` (Colosseum) | `kicker::{top_speed, carry_speed, slow_speed, speed_step, brake_step, knock, set_slot, slot_of}` | merged (`kickball_kickers.md` K-F1 to K-F5, K-F7 to K-F9) | U4 | fixed |

Rows: Mayan 21 (C-F1 to C-F11 but C-F12's Mayan alias, M-F1 to M-F10),
Colosseum 29 (C-F1 to C-F4, C-F6 to C-F12, CC-F1 to CC-F10, the 8 kicker
rows). Descriptors (K2): update C-F6's hook, the alternative update
`follow_path`, draw `func_8010A730`, on-remove C-F7, first update M-F4 /
CC-F5, spawn hook, message M-F2 / CC-F3.

**Bound (plan check 5c-7):** `KickballControllerServices:
KickballServices + ScoreboardServices` (was the bundle `ControllerWorld`;
`ScoreboardServices` as 5c-6 §8 asks of its users). What the code
reaches: `SessionWorld` (`in_replay_mode`, was `replay_active`;
`leave_replay_entry`, `restart_replay_entry`, `player_count`),
`MusicWorld::start_track_if_free`, `ProgressWorld`, `TimerState` (the
free `timers` functions), the pod (`PodWorld`), `IntroTextBounds`,
`PlayerWorld`, `StateMachineWorld`, `CollectibleServices` (`is_spawned`),
`GotoServices` (`warp_to`), `GridWorld`, `DialogWorld`. Methods (one line
each, the existing trait's name and signature): `submit_record`, `record`,
`set_tournament_ascending` (`MinigameWorld`, 5c-6 U1, D4),
`set_theme_phase(&mut self, phase: u32)` (`func_800FDC28`; the music mode,
was `set_music_mode`), `actor_of_marker(&mut self, marker) -> ActorIndex`
(`func_80106790`). Direct: `scoreboard::rank` (5c-6 U3), the pod's
`main_*` functions, `fix_main_camera`, `kit::talk::start_dialog`,
`kit::find::actors_of_ids`, `kit::multi::fix_cameras`, `spawn_at_actor`,
`defer_message`, the timers, `show_intro_text`, `show_map_intro_text`.
Main's names of every other callee: `kickball.md` §0.7.

## 6. Cut

`kickball/controller.rs` (C-F1 to C-F12, `states`, `SlotMode`, the views;
about 120 lines), `kickball/mayan.rs` (M-F1 to M-F10, `GAME`, constants;
about 200), `kickball/colosseum.rs` (CC-F1 to CC-F10; about 200).

## 7. Idioms

- I1 [preferred, Q-5c7-1]: the shared update takes the game's end and
  replenish as `fn(&mut W, ActorIndex)` arguments (the games' own
  functions differ); the hook slots are `mayan::update`,
  `colosseum::update` (two lines each).
- I2 [fixed]: the message hooks read the argument's two halves as `i16`
  (4a g3's form of `DIALOG_ENDED`) and return the reply as `i32`.
- I3 [fixed]: the state number's raw writes (C5, C14, C16) use 5-0's
  `set_kind_state`; `start_animation(LEAVING)` where the C calls it.
- I4 [fixed]: the match end's calls keep each arm's order (jingle before
  or after the line, as the C has it per arm).
- I5 [fixed]: the records are `RecordId(the code's base + stage)`; the
  Colosseum's value is the score plus the code's offset, the query
  subtracts it (`wrapping_add`/`wrapping_sub`: scores are small).

## 8. Names

`controller` (the match's actor), `say`, `opening_step`, `show_intro`,
`set_all_modes` / `SlotMode` (play or hold), `blast`, `replenish` (keep
the field's balls at the quotas), `quota`, `spawn_random`, `end_match`,
`place_slot`, `count_balls`, `reset_scores`; the texts' constants named
by use (`OPENING`, `WON`, `LOST_AGAIN`, `RECORD`, `AGAIN`, …).

## 9. Spec / adapter

- The oracle runs the message hooks with the message and the argument
  word; the dialogs, the pod, the timers, the session, the records are
  stubs (order and arguments compared).
- The hooks built for a controller with a `Match` block and the
  presentation bits; `update`'s state arms each with its stage.
- DEVIATIONS rows: C13/C24's unknown kinds, C14/C25's chance for stages
  3 and 4 (Q-5c7-7; each a panic with its own message, marked as a
  glitch candidate, P1-12/P1-22), C2/C3/C21/C31 out of their ROM rows.

## 10. Rejected

- Merging the message hooks or the match ends with a game flag (they
  differ in arms and order: 5-0 §10).
- Calling `controller::opening_step` from the Colosseum without the
  Mayan alias on it (the Mayan's own function keeps its entry point).

## 11. Open questions

- **Q-5c7-7 (undefined values; for the porter and the coordinator).** (1)
  `80800210` and `808001B8` leave the ball unset for a kind outside their
  arms: planned as a panic with a DEVIATIONS row (the kinds come by
  `AFTER_LOOP` from the controllers' own replenishers: 1 to 3, the
  Colosseum 1 to 5; kind 6 has an arm but no sender in the group). (2) The
  `POD_NODE_REACHED` arm's chance is unset for stages 3 and 4 (the shot runs only
  in the rounds): panic with a DEVIATIONS row. (3) The controllers'
  message hooks are "port from the assembly" in the mapping; the
  Colosseum's C falls from `SHOT_END` into `POD_NODE_REACHED` into
  `DIALOG_ENDED` and ends without a reply: the porter takes the arms and
  the replies from the assembly; the plan's rows assume the Mayan's
  shape where the assembly agrees.
  **Answered (2026-12-12, P1-12):** (1) and (2) panic, each with a unique
  message and a DEVIATIONS row marked as a glitch candidate (P1-22); (3)
  the Colosseum controllers' arms and replies come from the assembly
  (P2-01).
- **Q-5c7-8 (DEMAND on 5c-6).** The Colosseum's match end calls
  `func_800AA200` (5c-6 F-M24 `Tournament::set_ascending`), which is not
  on `MinigameWorld`'s list: planned as
  `MinigameWorld::set_tournament_ascending(value)`.
  **Answered (2026-12-12, P1-05):** 5c-6 adds
  `MinigameWorld::set_tournament_ascending` (F-M24's function); C26 calls
  it.
  (Plan check 5c-7: in 5c-6's checked plans as F-M30, `(&mut self, value:
  u32)`, `PC_5c-6.md` §8.)
- **Q-PC7-1 (plan check 5c-7; flag 0x65A).** Main names it
  `GameFlag::KICKBALL_NO_JUMP` (4d T3's reader name, marked [P]); the two
  controllers are its only setters (the match runs), the stony's jump its
  one reader. Recommended: rename it to the setters' meaning.
  **Answered (provisional, D-W5-93, 2026-12-22):** `kickball_controllers.md` renames 0x65A to
  `GameFlag::KICKBALL_RUNNING` and switches `stony.rs`'s reader in the
  same commit (local hunks in `progress.rs`, `stony.rs`; as D-W5-84).
- **Q-PC7-3 (plan check 5c-7; P2-34's mapping move).** Which unit
  moves which of the merged rows. Recommended: each unit its own.
  **Answered (provisional, D-W5-93, 2026-12-22):** each unit moves the mapping rows of the shared functions it
  declares, in its own commit (`kickball_controllers.md` 23 rows to
  `kickball::controller`, `kickball_balls.md` 24 to `kickball::ball`,
  `kickball_kickers.md` 38 to `kickball::kicker`, 8 of them from
  `colosseum`).
- **Q-PC7-4 (plan check 5c-7; the order of U2 to U4).** The three
  units call each other (U2 → U4's `set_state`, `knock`, `set_slot`; U3 →
  U2's `blast`, U4's `slot_of`; U4 → U3's `ball::states`).
  **Answered (provisional, D-W5-93, 2026-12-22):** order `kickball.md` → `kickball_kickers.md` →
  `kickball_controllers.md` → `kickball_balls.md`; the first of the
  kickers and the balls to land adds `kickball/ball.rs` with only
  `pub mod states` (D-W5-78), the balls fill it.

## 12. Checks

- [x] 50 rows (21 + 29); every merged original's alias on its shared
      function (`cargo check`: `src/kickball/controller.rs`, `mayan.rs`,
      `colosseum.rs`).
- [x] The narrowings name their source (C2, C3, C21, C31 ROM rows; C13,
      C24 by message; C14, C25 by the shot).
- [x] No quoted C; the ROM tables named, not valued.
