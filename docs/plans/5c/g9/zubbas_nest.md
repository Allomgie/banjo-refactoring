# Plan: `subsystems::minigame::zubbas_nest` with `zubbas_nest::zubba` (from `ch/waspnestgame.c`, decomp `dd255b2`)

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

> **Plan check 5c-9 (2026-12-22):** §2 names every original in full (tool 31 = plan 31). Names, messages and flags are main's; the mini-game API is PC_5c-6 §8 (D-W5-83, -84). New §2.1: main's item and the reach (rule 19a) for every callee; where a row's word differs, §2.1 wins. 0x45 `GAME_OVER` stays the module constant. Lands after 5c-6 U1, U2 and U4. Details: `wave5/coord/plancheck/PC_5c-9.md`.

Group 5c-9; the group's shared sections are §0 of `balloon_burst.md`.

## 1. Summary

The Zubbas' nest: the **controller** (actor 0x1E3) explains the game
(with a demonstration the first time), runs a 60-second round in which
zubbas come in waves from above or out of the three nests and are shot
for one to three points each, gives a Cheato page at 40 and a jiggy at
50, keeps the buzz of the two zubbas nearest to the camera, and ends
with the result; the **zubba** (actor 0x1E4) hovers or flies at its
target, bounces off the walls, falls and lands when shot, and leaves when
the game is over. 31 functions.

## 2. Contract (ids C)

The controller's local block (`NestLocal`, T2) holds the reward point
(prop 0x201), the score and the zubbas alive (both written by the
zubbas through the controller's actor). Data block 0 (`NestState`, T3):
the two nearest zubbas and their distances (−1 none), the buzz handles,
the sub game, the nests. Timer slot 0 is the round's; `timer` the wait
for the reward. The zubba's local block (`ZubbaLocal`, T4): its target,
the hover's phases, and +0x28 as velocity or hover axis (O3);
`kind_value` its type (the points: 1 to 3, 0 the demonstration's);
`partner` the controller; `target_yaw` the yaw it turns to;
`talk_latched` the side of the last bounce. `is_spawned` and
`collected_state` (`D0A9C`, `D0B68`) by 5a-5's names (P1-24); this TU reads them
as "given" and "collected" (a reward is pending while given and not
collected), which supports Q-5a5-1 as 5c-5 found. No row has a stop
point, a wrap or a random draw unless it says so.

| Id | Original | Reads / writes | Calls, in order | Raw values | Domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|
| C1 | `chwaspnestgame_entrypoint_0`, `chwaspnestgame_entrypoint_1` | – | – | the descriptors: controller (update C5, empty update, empty draw, on-remove C4, first C3, spawn hook, message C6); zubba (the animation table of T1, update C27, empty update, `draw_with_message_setup`, on-remove C26, handlers getter, first C25, spawn hook, message C28) | – | the registry's rows | – |
| C2 | `func_80800018_chwaspnestgame` (state change; 83 lines) | local, block, `timer` | **2**: clear flag 0; `sub_game::close`; set flag 0x6E6; `unlock_frontend_entry(0x73)`; `set_theme_phase(12)`; `set_main_player_control_lock(0)`; alive := 0, score := 0; `start_timer(0, 60.0, 60)`; `enable_timer(0, true)` (P4-01); `set_counter_now(0xF5, 0)`. **3**: record := `submit_record(RecordOrder::HIGHER_IS_BETTER, RecordId(0x87), score)`; lock 2; `frame_players(5, 1, 0)`; `send_to_actor_id(ZUBBA, GAME_OVER, 0)`; (dialog, track) := helper `result_dialog(record)`: replay → by the record 0x144E (better, 0x16), 0x144F (equal, 0x17), 0x1450 (0x17); page not given and score ≥ 40 → 0x140A (0x16); jiggy not given and ≥ 50 → 0x140C (0x16); else rewards missing → score 0: 0x1410, 1: 0x144C, more: 0x140E (0x17); record beaten → 0x140D (0x16); else score ≠ 0 → 0x140F, 0 → 0x1410 (0x17); `set_theme_phase(0)`; `start_track(track)`; `say(marker, dialog, 6, None, 0x99)`. **5**: lock 0; `sub_game::close`; `timer` := 0.5. Then `start_animation(state)` (every state) | `is_spawned` read up to four times in the C's order (page, jiggy, jiggy, page) | states 1..5; scores 0, 1, 39, 40, 49, 50; each reward combination; record results | – | – |
| C3 | `func_808002EC_chwaspnestgame` (first update) | local, block | `props_of_id(0x201)`: the first one's position → reward point; both nearest cleared (`clear`), distances −1; per nest i: `props_of_id_and_selector(0x1C0, 0x33 + i)`: the first one's position; `sub_game::start(game, NONE)`; `sub_game::hide_timer(0)` | none found: the C copies an uninitialised buffer [port: panic, outside the domain] | – | – | – |
| C4 | `func_80800400_chwaspnestgame` (on remove) | block | both buzz handles := 0 (not released); `sub_game::hide_timer(0)`; game open → `sub_game::close`; `set_theme_phase(0xC)` | – | – | – | – |
| C5 | `func_8080047C_chwaspnestgame` (update) | block, local, state, `timer` | per nearest i: distance > 0 → handle 0 → handle := `run_script(0, nearest[i], buzz sound)`; `wander_pitch(handle, state 2 ? (1.0, 1.1) : (0.8, 0.9), 0.05)`; `run_script(handle, nearest[i], none)`; distance := −1. **2**: `set_counter(0xF5, score, 0)`; alive < 10 and **random** `chance(0.1)` → n := 1, **random** roll < 0.1667 → 3, < 0.5 → 2; `defer_message(actor, n)`; `timer_expired(0)` → C2(3). **5**: a reward given and not collected (jiggy, then page) → nothing; else `step_timer_or_expire(timer)` → lock 2, `frame_players`, `say(0xCEB, 0x46)`, `start_animation(3)` | the chance's literal is the C's (a float just below 0.1); the roll only after the chance | states 1, 2, 5, others; alive 9, 10 | – | – |
| C6 | `func_80800724_chwaspnestgame` (message hook) | block, local, `timer` | `ACTIVATED`: a reward pending → `timer` := 0.5, state 5; else lock 2; replay → `frame_players`, `say(0x144D, 6)`; flag 0x6E6 → `frame_players`, `say(0x144B − missing rewards, 6)`; else `run_shot(game, 8, 0x20, None)`, `say(0x1407 − missing rewards, 6)`, set flag 0, `defer_message(actor, 0)`; then C2(1). `AFTER_LOOP`: argument > 0 → C10(argument); < 0 → C11(−argument); 0 → C8. `DIALOG_ENDED` → C14(high, low). `DIALOG_CHOICE` → C13, its result. `DIALOG_STEP`: step := low half; `send_to_actor_id(ZUBBA, GAME_OVER, 0)`; `run_shot(game, demonstration_shot(step), 0x20, None)`; `defer_message(actor, −step)`. `SHOT_END` → C12, its reply. `DIALOG_FRAME_SHOT` → `show_intro(low, high unsigned)`, its result. `PLAYER_DIED`: not replay → 0; else `send_to_actor_id(ZUBBA, GAME_OVER, 0)`, `say(0xCEB, 0x46)`, `start_animation(3)`. Handled 1, others 0 | missing rewards = (page not given) + (jiggy not given), subtracted from the text id; the step indexes the type table from word 3 (T1) | each message; rewards 0, 1, 2 missing; steps 1..3 (others read beside the table: outside the domain) | – | – |
| C7 | `func_80800AF8_chwaspnestgame` (spawn a zubba) | the new zubba | `spawn_at_point(ZUBBA, position, 0)`; partner := the controller's marker; target := `target`; `kind_value` := type; `set_model(zubba, model(type), 0)`; returns the zubba | **stop point**: the spawn's conversion (O9); the C passes the controller by reference (re-read, [D] as balloon burst's C12); no new actor: the C writes through null [port: panic] | types 0..3 | – | – |
| C8 | `func_80800B80_chwaspnestgame` (the demonstration's zubba) | partner, the zubba's behaviour bit 20 | `player_position`, `set_xz_direction(main player's yaw (`func_80090010`), 300)`, y := 100, `add_assign`: a point the C computes and does not use (pure reads; kept, §6.7 allows leaving it out); C7(the controller's position, the same as target, type 0); partner := the zubba; the zubba's behaviour bit 20 := false (Q-5c9-3) | – | – | – | the unused point |
| C9 | `func_80800C00_chwaspnestgame` (random vector) | – | **random** x, y, z each `next_float_in(−100, 100)` in that order; `set_length(length)` | `set_length` of a zero vector (bt-core's) | – | – | – |
| C10 | `func_80800C7C_chwaspnestgame` (spawn from above) | local | centre := C9(500) + 1950 up; direction := C9(100); the segment centre ± direction × 100 (`add_scaled`); `segment_cylinder_intersection(start, end, (0, −600, 0), 4000, 5100)` → hit: point −= direction, target += direction; C7(point, target, type); alive += 1 | six draws in order; the two outputs are separate arrays (PORTING_GUIDE's split by use) | hit or not | – | – |
| C11 | `func_80800D7C_chwaspnestgame` (spawn at a nest) | block | point := nests[nest − 1]; C7(point, point, nest) | nest outside 1..3 reads beside the table [outside the domain] | nests 1..3 | – | – |
| C12 | `func_80800DE4_chwaspnestgame` (shot end) | local | shot 0: jiggy not given and score ≥ 50 → `frame_players`, `say(0x140B, 4)`, reply 4; else C2(5), reply 4. Shot 4: C2(5), reply 4. Others: reply 3 | K&R; the actor typed as bytes | shots 0, 4, others; score 49, 50 | – | – |
| C13 | `func_80800EB8_chwaspnestgame` (dialog number) | local | 0x1405, 0x1449 → answer ≠ 0 ? 50 : 40; 0x1406, 0x144A → 50; 0x1409 → 60; 0x140E, 0x144C → score; 0x140F, 0x1450: answer 0 → score; all others (and those with answer ≠ 0) → `record(RecordId(0x87))` | the record's `i16` widened | – | – | – |
| C14 | `func_80800F98_chwaspnestgame` (dialog ended; 108 lines) | block, local | helper `follow_dialog` → (next, options), the calls of the arms in the C's order: 0x1405..0x1407 → `frame_players`, (0x1408, 0x46). 0x1408: answer 1 → (0x1409, 4), `run_shot(game, 0xC, 0x20, None)`; else (0xCEC, 4), `send_to_actor_id(ZUBBA, GAME_OVER, 0)`. 0x1409: `send_to_actor_id(…)`, `frame_players`, then as 0x1449. 0x1449, 0x144A, 0x144B, 0x144D → (0xCEC, 4). 0xCEC → C2(2). 0xCEB: replay → answer 1 restart, else leave; else lock 0, C2(4), `warp_to(answer 1 ? (0x139, 1) : (0x136, 0x13))`. 0x140A → `spawn_collectible(PAGE, reward point, 1, None)`, `run_shot(game, 0, 0x20, None)`. 0x140B, 0x140C → `spawn_collectible(JIGGY, None, 1, None)`, `run_shot(game, 4, 0x20, None)`. The result dialogs (0x140D..0x1410, 0x144C, 0x144E..0x1450) → (0xCEB, 0x46). Then next ≠ 0 → `say(marker, next, options, None, 0x99)` | the fall-through of 0x1409 into 0x1449's arm (the C's) | each dialog; answers 1 and others; replay | – | – |
| C15 | `func_80801260_chwaspnestgame` (report a kill) | the controller's local | score += points; alive −= 1 | declared `int` without a return [D]; K&R (a marker word) | – | – | – |
| C16 | `func_8080129C_chwaspnestgame` (report a zubba gone) | the controller's local | alive −= 1 | – | – | – | – |
| C17 | `func_808012C8_chwaspnestgame` | – | nothing | – | – | – | – |
| C18 | `func_808012D0_chwaspnestgame` (face the player) | `target_yaw` | `player_or_camera_position`; `target_yaw` := `yaw_towards(zubba, point)`; `turn_yaw(0.1, 4, 180)`; C17 | – | – | – | – |
| C19 | `func_80801324_chwaspnestgame` (rescale) | – | length ≠ 0 → `scale_assign(vector, new / length)` | the vector as a word in the C | 0 and not | – | – |
| C20 | `func_80801364_chwaspnestgame` (zubba state change) | local, rotation | state 2 and the new ≠ 5 → `release_shared(10)`; by the new: 2 → `acquire_shared(10)`; 1 → axis := (player z − z, 0, player x − x) (`player_position`), `normalize`, phases := 0, axis y := 1, target := position; 5 → `set_collidable(false)`; 3 → `play_script_at(position, hit sound)`, `set_collidable(false)`; 4 → `play_script_at(position, land sound)`, pitch := 0; 6 → velocity cleared; 7 → `start_fade_out_and_delete`; then `play_animation(state)` | axis y is set after the normalisation (the C's order: a unit vector in x-z with y 1) | each pair of states | – | – |
| C21 | `func_808014BC_chwaspnestgame` (integrate) | position, velocity | per axis: position += v × dt + a × dt × dt; then v += a × dt | the C's sums in order (x, y, z; positions then velocities) | – | – | – |
| C22 | `func_80801590_chwaspnestgame` (approach; returns arrived) | velocity, position, bounce bit | to := target − position; d := `length`; C19(to, d, d < 2r ? 8 × max : 2 × max); old := position; C21(to); speed := `length(velocity)` > max → C19(velocity, speed, max); new := position; bounce bit set → new := position; else new := old, old := position; `map_segment_hit(old, new, hit, 0x20020)` → bit := not bit; angles := yaw and tilt of the hit's normal (`func_800F1988`, bt-core `yaw_and_tilt_of_vector`), roll 0; emitter := `run_script(None, new, None, 1.0, bounce puff)`; `set_initial_rotation(angles as i16)`; `spawn(emitter, 1)`; `play_script_at(position, bounce sound)`. Returns d < r / 2 | the angles truncated to `i32` then to `i16` (wrap); the segment's direction depends on the bit | hit or not; bit set or not; d around 2r and r/2 | – | – |
| C23 | `func_808017DC_chwaspnestgame` (fall) | position, velocity | acceleration (0, −g, 0); old := position; C21; test → `map_segment_hit(old, position, hit, 0x20020)` as bool; else false | – | – | – | – |
| C24 | `func_80801880_chwaspnestgame` (hover) | local, position | phase horizontal += speed × dt; phase vertical += speed × dt; x := centre x + axis x × amp × `cos_degrees(horizontal)`; z := centre z + axis z × amp × `cos_degrees(horizontal)`; y := centre y + axis y × amp × `sin_degrees(vertical)` | the C addresses the actor as an array of floats (the fields of T4 by offset) | – | – | – |
| C25 | `func_80801954_chwaspnestgame` (zubba's first update) | – | `distance_squared(target, position)` > 1 → C20(2), else C20(1); flag 0 → `set_collidable(false)` | – | – | – | – |
| C26 | `func_808019D4_chwaspnestgame` (zubba's on remove) | state | state 2 or 5 → `release_shared(10)` | – | – | – | – |
| C27 | `func_80801A10_chwaspnestgame` (zubba's update) | state | **1**: C31, C18, C24(50, 240, 190). **2**: C31, C30, C22(100, 500) arrived → not flag 0: C16(partner), `mark_marker_for_deletion(marker)`, return; flag 0: C20(1). **5**: C31, C30, C22(200, 2000) arrived → `mark_marker_for_deletion`. **3**: C17, C23(1000, true) → C20(4). **4**: `is_stopped` → C20(7). **6**: C31, C23(500, true) → C20(7) | – | each state | – | – |
| C28 | `func_80801B9C_chwaspnestgame` (zubba's message hook) | – | `TOUCHED` → `play_script_at(position, touch sound)`, 1. `SHOT` → player := `owner_of(egg marker)`; `score_popup::queue(type, player, position, 1)`; C15(partner, type); C20(3); 1. `GAME_OVER`: state 2 → C20(5); 1 → C20(6); 1. `PRE_DRAW`: state 2 or 5 → `apply_shared(actor, 10, argument)`, else `standard_pre_draw`; 1. Others 0 | – | each message and state | – | – |
| C30 | `func_80801CE4_chwaspnestgame` (face the velocity) | rotation | `pitch_and_yaw_of_vector(velocity)` → pitch := −pitch, yaw := yaw | `int` without a return [D] | – | – | – |
| C31 | `func_80801D28_chwaspnestgame` (report as nearest) | the controller's block | d := `distance(position, camera position)` (`func_800E3980`); i := the first slot with distance < 0 or d < distance; i < 2 → shift slot 0 to 1 when i is 0; slot i := (position, d) | – | the slots' four orders | – | – |

Exceptions to O6/O7: none. O9: C7 (C8, C10, C11 through it). The id
C29 is not used.

### 2.1 Main's items for the callees (plan check 5c-9)

Paths are below `bt_game_core` (`kit`, `animation`, `spawn`, `messages`
and the like below `actors::framework`; `main_player` below
`actors::player::api`) unless a crate is named. "direct": called as it
is, if the unit's bound carries the callee's; "services": one method of
`ZubbasNestServices`, the doc line naming the port item. The trait's supertraits from
5c-6: `MinigameServices`, `SubGameServices`, `MinigameWorld`; what they
declare (`set_theme_phase`) is not declared again. Rows are the calling
C rows; the original's own functions are left out.

| Callee | Main's item | Reach | Rows |
|---|---|---|---|
| `_chscorepoints_entrypoint_2` | content `subsystems::minigame::score_popup::queue(world, points, viewer, &position, options)` (5c-6 U4) | direct | C28 |
| `_gcfrontend_entrypoint_10` | `SessionWorld::leave_replay_entry()` | direct | C14 |
| `_gcfrontend_entrypoint_11` | `SessionWorld::restart_replay_entry()` | direct | C14 |
| `_gcfrontend_entrypoint_9` | `SessionWorld::unlock_frontend_entry(entry)` | direct | C2 |
| `_gcgoto_entrypoint_1` | `transit::goto::warp_to(world, MapId, exit)` | direct | C14 |
| `_subaddiedialog_entrypoint_11` | `kit::talk::start_dialog(world, owner: Option<MarkerId>, dialog: u32, options: u32, camera_target: &Vec3, argument: i16) -> u32` | direct | C2, C5, C6, C12, C14 |
| `_subaddiefade_entrypoint_3` | `Actor::start_fade_out_and_delete` (`kit::fade`) | direct | C20 |
| `_subaddiemarker_entrypoint_0` | `kit::marker::props_of_id` | direct | C3 |
| `_subaddiemarker_entrypoint_1` | `kit::marker::props_of_id_and_selector` | direct | C3 |
| `_subaddiemulti_entrypoint_5` | `kit::multi::owner_of` | direct | C28 |
| `_susubgame_entrypoint_0` | `sub_game::start(world, &mut game, SubGameOptions::NONE)` (5c-6 U2) | direct | C3 |
| `_susubgame_entrypoint_11` | `sub_game::hide_timer(world, timer: TimerSlot)` (5c-6 U2) | direct | C3, C4 |
| `_susubgame_entrypoint_2` | `SubGame::step()` (5c-6 U2) | direct | C4 |
| `_susubgame_entrypoint_3` | `sub_game::show_intro(world, game, host, text, argument) -> i32` (5c-6 U2) | direct | C6 |
| `_susubgame_entrypoint_4` | `sub_game::close(world, game) -> bool` (5c-6 U2) | direct | C2, C4 |
| `_susubgame_entrypoint_5` | `sub_game::frame_players(world, game, host, shot, argument, flags)` (5c-6 U2) | direct | C2, C5, C6, C12, C14 |
| `_susubgame_entrypoint_6` | `sub_game::run_shot(world, game, host, shot, flags, target: Option<MarkerId>)` (5c-6 U2) | direct | C6, C14 |
| `func_800138D0` | `bt_core::math::trig::cos_degrees` | direct | C24 |
| `func_80013970` | `bt_core::math::trig::sin_degrees` | direct | C24 |
| `func_8008FE68` | `main_player::player_position` | direct | C8, C20 |
| `func_80090010` | `main_player::main_player_yaw` | direct | C8 |
| `func_80090708` | `main_player::set_main_player_control_lock` | direct | C2, C5, C6, C14 |
| `func_800BA22C` | `ParticleWorld::spawn_particles(emitter, count)` | direct | C22 |
| `func_800BA77C` | no world path; `set_initial_rotation(emitter, x: i16, y: i16, z: i16)` (the pack whack's and the snowball's services name) | services (rule 19a) | C22 |
| `func_800BABB8` | `ParticleWorld::run_particle_script` | direct | C22 |
| `func_800BEF00` | `spatial::map_query::map_segment_hit` | direct | C22, C23 |
| `func_800C3224` | no world path; `wander_pitch` (new) | services (rule 19a) | C5 |
| `func_800C4350` | `SoundWorld::run_sound_script` | direct | C5 |
| `func_800C4AF0` | `SoundWorld::play_sound_script(Option<&Vec3>, Option<SoundScriptRef>)` | direct | C20, C22, C28 |
| `func_800CE88C` | `TimerWorld::enable_timer(slot, enable)` | direct | C2 |
| `func_800CE8D8` | `TimerWorld::start_timer(slot, time: f32, display: i16)` | direct | C2 |
| `func_800CEAD0` | `TimerWorld::timer_expired(slot)` | direct | C5 |
| `func_800D0A9C` | `collectibles::registry::is_spawned` | direct | C2, C5, C6, C12 |
| `func_800D0B68` | `collectibles::registry::collected_state` | direct | C5, C6 |
| `func_800D1000` | `collectibles::registry::spawn_collectible(world, item, Option<&Vec3>, mode: u32, parent)` | direct | C14 |
| `func_800D2054` | `MinigameWorld::submit_record(RecordOrder, RecordId, i32) -> RecordResult` (5c-6 U1) | direct | C2 |
| `func_800D211C` | `MinigameWorld::record(RecordId) -> i16` (5c-6 U1) | direct | C13 |
| `func_800D24E8` | `UiWorld::set_counter(item, value: i32, extra: i32) -> bool` | direct | C5 |
| `func_800D2770` | `UiWorld::set_counter_now(item, value)` | direct | C2 |
| `func_800D395C` | `SessionWorld::in_replay_mode` | direct | C2, C6, C14 |
| `func_800D8FF8` | `EngineWorld::frame_time().delta()` | direct | C21, C24 |
| `func_800D90A4` | `FrameTime::step_timer_or_expire` | direct | C5 |
| `func_800DA298` | `ProgressWorld::progress_flag` | direct | C6, C25, C27 |
| `func_800DA524` | `ProgressWorld::clear_progress_flag` | direct | C2 |
| `func_800DA544` | `ProgressWorld::set_progress_flag` | direct | C2, C6 |
| `func_800DC0C0` | `Rng::next_unit` | direct | C5 |
| `func_800DC178` | `Rng::next_float_in` | direct | C9 |
| `func_800DC298` | `Rng::chance` | direct | C5 |
| `func_800E3980` | `ViewWorld::camera_position()` | direct | C31 |
| `func_800EE7B4` | `bt_core::math::vec3::add_scaled` | direct | C10 |
| `func_800EE7F8` | `bt_core::math::vec3::copy` | direct | C3, C7, C11, C20, C22, C23, C31 |
| `func_800EEAD4` | `bt_core::math::vec3::distance` | direct | C31 |
| `func_800EEB40` | `bt_core::math::vec3::distance_squared` | direct | C25 |
| `func_800EEB9C` | `bt_core::math::vec3::set_xz_direction` | direct | C8 |
| `func_800EEF94` | `bt_core::math::vec3::length` | direct | C22 |
| `func_800EF04C` | `bt_core::math::vec3::add_assign` | direct | C8, C10 |
| `func_800EF2A0` | `bt_core::math::vec3::normalize` | direct | C20 |
| `func_800EF334` | `bt_core::math::vec3::scale_assign` | direct | C19 |
| `func_800EF368` | `bt_core::math::vec3::set_length` | direct | C9 |
| `func_800EF3DC` | `bt_core::math::vec3::subtract_assign` | direct | C10 |
| `func_800EFA4C` | `bt_core::math::vec3::set` | direct | C10, C23 |
| `func_800EFB24` | `bt_core::math::vec3::subtract` | direct | C22 |
| `func_800EFD24` | `bt_core::math::vec3::clear` | direct | C3, C20 |
| `func_800F0734` | `bt_core::math::geometry::segment_cylinder_intersection` | direct | C10 |
| `func_800F1988` | `bt_core::math::angle::yaw_and_tilt_of_vector` | direct | C22 |
| `func_800F1A88` | `bt_core::math::angle::pitch_and_yaw_of_vector` | direct | C30 |
| `func_800FC6B0` | `MusicWorld::start_track_if_free` | direct | C2 |
| `func_800FDC28` | `set_theme_phase(phase: u32)` (5c-6's `MinigameServices` method) | services (rule 19a) | C2, C4 |
| `func_800FFA88` | `Framework::mark_marker_for_deletion(marker)` | direct | C27 |
| `func_80100094` | the kind's local block (`KindState`, 5-0) | direct | C2, C3, C4, C5, C6, C11, C12, C14, C31 |
| `func_80101180` | `messages::send_to_actor_id` | direct | C2, C6, C14 |
| `func_801015D0` | `model_draw::standard_pre_draw` | direct | C28 |
| `func_80101DDC` | `animation::playback::is_stopped` | direct | C27 |
| `func_80101FDC` | `animation::playback::start_animation` | direct | C2, C5, C6 |
| `func_80102424` | `animation::playback::play_animation` | direct | C20 |
| `func_80102BF8` | `rotation::turn_yaw` | direct | C18 |
| `func_80102D78` | `rotation::yaw_towards` | direct | C18 |
| `func_80103140` | `model::set_model` | direct | C7 |
| `func_80106790` | `Actors::of_marker` | direct | C15, C16, C31 |
| `func_80108528` | `spawn::spawn_at_point` | direct | C7 |
| `func_80108B04` | `spawn::defer_message` | direct | C5, C6 |
| `func_8010A570` | `markers::set_collidable(world, actor, on)` | direct | C20, C25 |
| `func_8010D600` | `player_sense::player_or_camera_position` | direct | C18 |
| `func_8010DC50` | `animation::shared::acquire_shared` | direct | C20 |
| `func_8010DCB4` | `animation::shared::release_shared` | direct | C20, C26 |
| `func_8010DD20` | `animation::shared::apply_shared` | direct | C28 |

## 3. State (ids T)

- **T1 `ZubbasNestData`** (`Content::minigames.zubbas_nest`, ROM): the
  type table (eight halfwords: the models by type and, from word 3, the
  demonstration's shots by step; one table, the C reads both through two
  symbols), the zubba's animation table, five sound records (buzz, hit,
  land, bounce, touch) and the bounce's particles. No variables.

## 4. Types (ids T)

```rust
/// T2. The controller's local block.
pub struct NestLocal { pub reward_point: Vec3, pub score: i32, pub unread_28: [u32; 3], pub alive: i32 }
/// T3. The controller's data block 0.
pub struct NestState {
    pub nearest: [Vec3; 2], pub distances: [f32; 2], // NO_DISTANCE = −1
    pub buzz: [u8; 2], pub unread_22: [u8; 2],
    pub sub_game: SubGame,                           // +0x24
    pub nests: [Vec3; 3],                            // +0x3C
}
/// T4. The zubba's local block; `motion` (+0x28) is the velocity or the hover axis (O3).
pub struct ZubbaLocal { pub target: Vec3, pub phase_vertical: f32, pub motion: Vec3, pub phase_horizontal: f32 }
impl ZubbaLocal { pub fn velocity(&mut self) -> &mut Vec3; pub fn hover_axis(&mut self) -> &mut Vec3; }
// states: INTRO 1, PLAYING 2, RESULT 3, LEAVING 4, AWAITING_REWARD 5;
// zubba::states: HOVERING 1, ATTACKING 2, FALLING 3, LANDED 4, LEAVING 5, DROPPING 6, FADING 7
pub mod messages { pub const GAME_OVER: Message = Message(0x45); } // module constant (P), Q-5c9-2, P1-01
```

## 5. Functions (ids F)

| Id | Original | Rust item | Kind | Row | |
|---|---|---|---|---|---|
| F1 | `chwaspnestgame_entrypoint_0` | `nest_info` (with `nest_entry`) | ported | C1 | fixed |
| F2 | `80800018` | `change_state(world, actor, state: AnimationIndex)`; helper `result_dialog(world, actor, record: RecordResult) -> (DialogId, i32)` | ported, helper (83 lines) | C2 | fixed / preferred |
| F3 | `808002EC` | `first_update` | ported | C3 | fixed |
| F4 | `80800400` | `on_remove` | ported | C4 | fixed |
| F5 | `8080047C` | `update` | ported | C5 | fixed |
| F6 | `80800724` | `on_message` | ported | C6 | fixed |
| F7 | `80800AF8` | `spawn_zubba(world, controller, position, target, zubba_type) -> ActorIndex` | ported | C7 | preferred |
| F8 | `80800B80` | `spawn_demonstration_zubba` | ported | C8 | preferred |
| F9 | `80800C00` | `random_vector(world, length) -> Vec3` | ported, O6 | C9 | preferred |
| F10 | `80800C7C` | `spawn_from_above(world, actor, zubba_type)` | ported | C10 | preferred |
| F11 | `80800D7C` | `spawn_at_nest(world, actor, nest)` | ported | C11 | preferred |
| F12 | `80800DE4` | `shot_end(world, actor, shot) -> i32` | ported | C12 | fixed |
| F13 | `80800EB8` | `dialog_number -> i32` | ported | C13 | fixed |
| F14 | `80800F98` | `dialog_ended`; helper `follow_dialog(world, actor, dialog, answer) -> (i32, i32)` | ported, helper (108 lines) | C14 | fixed / preferred |
| F15 | `80801260` | `report_kill(world, controller: Option<MarkerId>, points)` | ported | C15 | preferred |
| F16 | `8080129C` | `report_gone(world, controller)` | ported | C16 | preferred |
| F17 | `chwaspnestgame_entrypoint_1` | `zubba::zubba_info` | ported | C1 | fixed |
| F18 | `808012C8` | `zubba::idle_step` (empty) | ported | C17 | preferred |
| F19 | `808012D0` | `zubba::face_player` | ported | C18 | preferred |
| F20 | `80801324` | `zubba::rescale(vector, length, new_length)` | ported | C19 | preferred |
| F21 | `80801364` | `zubba::change_state` | ported | C20 | fixed |
| F22 | `808014BC` | `zubba::integrate(world, actor, acceleration)` | ported | C21 | preferred |
| F23 | `80801590` | `zubba::approach(world, actor, radius, max_speed) -> bool` | ported | C22 | preferred |
| F24 | `808017DC` | `zubba::fall(world, actor, gravity, test_hit: bool) -> bool` | ported | C23 | preferred |
| F25 | `80801880` | `zubba::hover(world, actor, amplitude, speed_horizontal, speed_vertical)` | ported | C24 | preferred |
| F26 | `80801954` | `zubba::first_update` | ported | C25 | fixed |
| F27 | `808019D4` | `zubba::on_remove` | ported | C26 | fixed |
| F28 | `80801A10` | `zubba::update` | ported | C27 | fixed |
| F29 | `80801B9C` | `zubba::on_message` | ported | C28 | fixed |
| F30 | `80801CE4` | `zubba::face_velocity` | ported | C30 | preferred |
| F31 | `80801D28` | `zubba::report_nearest` | ported | C31 | preferred |

31 originals, 31 entry points. Bundle `ZubbasNestWorld` (now the narrow trait `ZubbasNestServices`, §2.1; the list is what the code reaches) over
`ActorWorld`, `LocalsWorld`, `ContentWorld`, `ProgressWorld`,
`PlayerWorld`, `TalkWorld`, `TimerWorld`, `SessionWorld`,
`CollectiblesWorld` (and 5a-5's spawn), `SoundWorld`, `RenderWorld`,
`FrameworkWorld`, `SpatialWorld`, `MinigameWorld`, the UI.

## 6. The cut

`zubbas_nest.rs` (F1 to F16), `zubbas_nest/zubba.rs` (F17 to F31): the
mapping's two targets. F2 gets the result dialog's choice as a helper
(it holds the four reward tests); F14 gets the arms' calls and the next
dialog as a helper, the `say` stays in the entry (one call after the
`match`, as the C).

## 7. Idioms

- C2: `match state` for the arms, `start_animation(state)` after it for
  every state.
- C6: the text ids "minus the missing rewards" as `DialogId(base −
  missing)` with `missing` a sum of two `u16::from(bool)`.
- C14: the fall-through of 0x1409 as an arm that does its two calls and
  then the 0x1449 group's assignment (no shared label).
- C22: the swap of `old` and `new` by the bounce bit as one `let (from,
  to) = if bit { (old, position) } else { (position, old) }` (the C's
  values: with the bit `new` is the position; else the segment runs from
  the position back to the old point).

## 8. Names (ids N)

N1 `ZUBBA` (0x1E4), `REWARD_PROP` (0x201), `NEST_PROP` (0x1C0,
selectors 0x33 to 0x35), `JIGGY` (`CollectibleRef(0x4B, 1)`), `PAGE`
(`CollectibleRef(0x18, 4)`), `RECORD` (0x87), `PAGE_SCORE` (40),
`JIGGY_SCORE` (50), `MOST_ALIVE` (10), `ROUND_SECONDS` (60). N2 flags
`PLAYED_ONCE` (0x6E6), demonstration (0). N3 the exits (0x139, 1) and
(0x136, 0x13), replay entry 0x73, the counter 0xF5. N4 texts by C2, C6,
C14 (intro 0x1405..0x1407, replay intros 0x1449..0x144B, rules 0x1408,
demonstration 0x1409, the results 0x140A..0x1410, 0x144C..0x1450,
`READY` 0xCEC, `PLAY_AGAIN` 0xCEB). N5 `SHARED_ANIMATION` (10).

## 9. For the specification and the adapter

- The zubba's local block as a `[[state]]` with the +0x28 view chosen
  by the state (O3).
- C5: the chance and the wave roll (two draws, the second only after
  the first passes); C9, C10: six draws per wave from above.
- C7: positions outside the `i32` range (O9).
- C22: the angles' wrap to `i16`.
- C3, C11: no prop, nests outside 1..3: outside the domain.

## 10. Considered and rejected

- Dropping C8's unused point (§6.7): it is two reads of the player and
  pure vector work; kept for the stub log's order of calls (the player
  reads are stubs in the tests).
- `Option<f32>` for the distances: the C tests the sign and writes −1;
  the update and the zubba test them differently (`> 0`, `< 0`), so
  `NO_DISTANCE` keeps both tests as the C.
- Merging C15 and C16: different originals, both with callers.

## 11. Open questions

- Behaviour bit 20 (C8): Q-5c9-3.
- Message 0x45 (`GAME_OVER`, the nest to its zubbas): Q-5c9-2. Answered
  by P1-01: a module constant (P).
- 5a-5's Q-5a5-1: this TU's reading supports it (no new question).

## 12. Checks

- [x] every function has a row and an F id (31)
- [x] stop points: C7 (O9)
- [x] random draws named in order (C5, C9, C10)
- [x] raw values named (the text ids by subtraction, the type table's
      second symbol, the K&R calls, the missing return, the `i16` wrap)
- [x] no values of initialised data, no quoted C
- [x] declarations in the scratch crate (`src/zubbas_nest.rs`,
      `src/zubbas_nest/zubba.rs`); `cargo check` passed
