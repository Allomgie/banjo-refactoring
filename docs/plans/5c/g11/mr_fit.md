# Plan: `subsystems::minigame::mr_fit` (from `ch/fantasy/athlete.c`)

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

Group 5c-11; the group's §0 (conventions, messages, demand) is in
`jiggywiggy_challenge.md`.

> **Plan check 5c-11 (2026-12-22):** §2 names in full; §2.1 gives main's
> items of the calls (where a row's word differs, §2.1 wins); messages
> 0x52, 0x57 by the catalogue's names; the flag views by `flags.rs`.
> The shot phase's type: PC-5c11-1 (D-W5-91, §11). Record
> `claude-workspace/wave5/coord/plancheck/PC_5c-11.md`.

## 1. Summary

Mr. Fit (one kind, entry 0) greets the player, jogs along three lanes
(straight pieces measured from pairs of props 0x478, 0x47A, 0x47B) and
two spline paths to his two events, offers each event, warps the player
to the event's map entrance (0x17, 0x18), races the player there on the
event's lane (whoever crosses the line first wins; falling off the lane
loses), says the result, and after both events gives jiggy 0x48 and
leaves. A cutscene can run him instead (states 34, 35). He keeps a
music override (flag 0xA51) between his second event's offer and his
leaving, talks with a four-phase approach talk, and uses the pod's
dialog camera (G3).

## 2. Contract (ids C)

Data block 0 is `MrFitState` (T3: three lanes, then seven path splines
and yaws). Local words: +0x18 the shot phase (`MrFitShot`, the kind's own type,
the second shape; D-W5-91), +0x24 the speed, +0x2C the player's crossing value
(1.0 when out of the box), +0x30 the target speed, +0x34 Mr. Fit's
crossing value. `timer` +0x58; `target_yaw` +0x54, saved yaw +0x50;
the talk phase `unk79_4` = `PresentationFlags::kind_index` /
`set_kind_index`; lost `unk64_19` = `LifecycleFlags::kind_latch_2`, won
`unk64_20` = `kind_latch` (plan check 5c-11, D-W5-8, -9).

| Id | Original | Reads / writes | Calls, in order | Raw values | Domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|
| C1 | `chfantasyathlete_entrypoint_0` | – | descriptor `D_808031B4` (update C3, first update C2, message C6; the state table `D_80803034`, ROM) | – | – | registry row | – |
| C2 | `func_80800060_chfantasyathlete` first update | blocks | a cutscene runs (`cutscene_runs(actor)`) → C5(IN_CUTSCENE), return; jiggy 0x48 not collected (`is_spawned((0x48, 1))`, `func_800D0A9C`, P1-24's name): C9; props 0x47B (2): lane 2 from (prop 0 → a point, prop 1 → start), C8; flag 0x3DD → entrance ≠ 0x18 → C5(AT_SECOND_EVENT); else props 0x47A: lane 1 (prop 0 start, prop 1 point), C8; flag 0x3DC → entrance ≠ 0x17 → C5(AT_FIRST_EVENT); else props 0x478: lane 0 (prop 1 start, prop 0 point), C8, C5(WAITING). Then entrance 0x17: `set_player_state(main, 3)` (`func_800F608C`); 0x6D6 → C5(0x6D7 ? FIRST_WON : FIRST_LOST), clear 0x6D6; else C5(FIRST_START). Entrance 0x18: 0x6D6 → C5(0x6D7 ? SECOND_WON : SECOND_LOST), clear 0x6D6; else C5(SECOND_START). Jiggy collected → `mark_for_deletion` | fewer props than two leave the stack slots unset (outside the domain: the maps place them); two `enter_state` calls in one first update are possible (state 1 then 11: kept, in order) | flags; entrances 0x17, 0x18, other | – | – |
| C3 | `func_80800314_chfantasyathlete` update | state, blocks | by state: **1** talk by the player's form (`form_of(main)`: 1 → 0x13E0 / 0x13E1, 0xA → 0x1454 / 0x13E1, 0xB → 0x1455 / 0x1456, else none) with flag 0x3D9, range 0x1F4 (C12); the player not busy (`func_800F6720`) and 0x3D9 set: player position; C7 on lane 0 → GREETED. **2** player on the ground → PAUSE. **3** `count_down(timer)` → EXPLAINING. **4** talk 0x13E2 (C12, no flag, no range). **5** C13 → 6. **6, 7, 20, 21** C9b speed; `follow_path`; path done → next state. **8** player has move 0x200 and form 0xC: `count_down(timer)` → talk (0x341 ? 0x1435 : 0x1434, face); else `timer` := 2.0, talk 0x13E3 / 0x13E4 with flag 0x3DA. **11, 25** `target_yaw` := `path_yaw(actor, 0)` (`func_80105B0C`); C13. **12** C14(lane 1) → FIRST_DONE, set 0x341. **14** talk 0x13E7 (face). **15** talk 0x13E6. **17, 19, 31** C13 → 18, 20, 32. **18, 32** player beyond 0x1F4 or button (0, 1) newly → AT_FIRST_EVENT, AT_SECOND_EVENT. **22** item 3 count > 0 (`func_800F549C`) → talk 0x1437 (flag 0x448, face), else 0x13E8 / 0x13E9 (flag 0x3DB, face). **26** C14(lane 2) → SECOND_DONE. **27** jingles 0x16 and 0x17 both stopped → `go_to(map, 0x18)`. **28** talk 0x13EC (face). **29** talk 0x13EB. **33** speed, `follow_path`; done → C17, C4(false), `mark_for_deletion`. **34** animation done → CUTSCENE_DONE. Then `settle_on_floor`; C11 | the talk's result is not read | states 1..35 | – | – |
| C4 | `func_80800000_chfantasyathlete` (enable) music override | flag 0xA51 | enable: `replace_progress_flag(0xA51, 1)` was clear → `set_music_override(1)` (`func_800C78CC`); disable: was set → `(0)` | the int function without a return (no caller reads it) | – | – | – |
| C5 | `func_8080094C_chfantasyathlete` (state) enter state (~300 lines) | blocks, flags | leaving AT_SECOND_EVENT → C4(true); by the new state: 1 speed scale 1.0, C10(0, 0xA), speeds 0; 2 jingle 0x10; 3 set 0x3DC, `timer` 0; 5 C15(node 0x3B, 0x2810), `kit_mode(1)`, `follow_path_speed(0)`, `target_yaw` := the yaw (+0x48) the path set, the yaw restored; 6 target speed 750; 7 C10(1, 6), C15(0x3C, 0x2810), speeds 800; 8 C10(2, 5 if from 7 else 0xA), `kit_mode(0)`, speeds 0, `timer` 2.0, C17; 9, 23 talk phase 2, say 0x1412 / 0x1414 at his position (0xF, 0x6B); 10, 24 C17, clear 0x6D6, `go_to(map, 0x17 / 0x18)`; 11 a point 65 ahead and 200 up of the player, C10(2, 6), say 0x13E5 there, C16(2, 0), `kit_mode(1)`, `set_player_flag(main, 0x7F)`; 12, 26 race set-up (won, `set_kind_latch_2(false)` (the +0x65 bit 3, lifecycle bit 19, P1-17); scales 1.0; target speed 1050 / 1400; `set_music(0x13)`; C17); 13, 27 0x6D7 := not lost, set 0x6D6, `go_to(map, 0x17 / 0x18)`; 14, 15, 28, 29 C10(2 or 5, 0xA), yaw (+0x48) := `yaw_to_player` (`func_8010CD28`); 15 also set 0x3DD; 16 say 0x1413, `set_player_flag(main, 0x80)`; 17 `target_yaw` := path yaw 2, C17; 19 C10(3, 5) with the yaw kept, C15(0x3D, 0x2811); 20 `kit_mode(1)`, speeds; 21 C15(0x3E, 0x2811), C10(4, 6), speeds 750, flag 0x80; 22 `kit_mode(0)`, C10(5, 5 if from 21 else 0xA), speeds 0, C4(false), C17; 25 a point 335 ahead and 200 up, C10(5, 6), say 0x13EA; 30 `clear_player_flag(main, 0)` (`func_800F82D4`), say 0x1415; 31 `target_yaw` := path yaw 5; 32 C17; 33 `spawn_collectible(0x48, 1, position)`, C15(0x40, 0x2830), C10(6, 5), `kit_mode(1)`, `timer` 1.0, speeds 0 / 700; 34 position := the ROM point. Then `set_state(state)` | the order of stores and calls per arm as listed | states 1..34 | – | – |
| C6 | `func_808011E4_chfantasyathlete` message | state, talk phase | `DIALOG_ENDED` (high half the text, low the answer): talk phase := DONE; 0x13E2 → 5; 0x1434, 0x1435: answer 1 → FIRST_GO else FIRST_DECLINED; 0x1411, 0x1412 → AT_FIRST_EVENT; 0x13E5 → FIRST_RACE; 0x13E7: 1 → FIRST_START else FIRST_NO_RETRY; 0x1413 → TURNING_AWAY; 0x13E6 → `set_save_bits(0x6B, 0x4000)` (`func_800C01A8`), TURNING_TO_SECOND; 0x13E8, 0x13E9, 0x1437: 1 → SECOND_GO else SECOND_DECLINED; 0x1414 → AT_SECOND_EVENT; 0x13EA → SECOND_RACE; 0x13EC: 1 → SECOND_START else SECOND_NO_RETRY; 0x1415 → WAIT_FOR_LEAVE_AGAIN; 0x13EB → LEAVING; the greeting texts (0x13E0, 0x13E1, 0x13E3, 0x13E4, 0x1454..0x1456) → C17; reply 1. `DIALOG_AIM_YOURSELF` (0x52): framing (the model's height, radius twice, height × 0.25) with the scale; 1. `DIALOG_FRAME_SHOT` (0x57; low half the text, high the choice): `dialog_camera_takes(Shot)` → C16(text, choice), 2; else 1. `PRE_DRAW`: `standard_pre_draw`; by the state's animation id (ROM row): 0x3F9, 0x3FA, 0x3FD, 0x3FE → parts (3, 0), (4, 1); 0x3FB, 0x3FC, 0x3FF, 0x400 → (3, 1), (4, 2); 1. Others 0 | the halves: `DIALOG_ENDED` high/low, `DIALOG_FRAME_SHOT` low/high (I2) | each text; answers 1, other | – | – |
| C7 | `func_80801114_chfantasyathlete` crossing | the crossing value | inside the lane's box (`point_in_box(mid, half, 1000, 0, point)`): dir := normalise(point − start); progress := dot(lane dir, dir); crossed := progress ≥ 0 and last ≤ 0; last := progress; else last := 1.0, false | – | – | – | – |
| C8 | `func_808015D8_chfantasyathlete` lane | – | dir := normalise(end − start); mid := (start + end) × 0.5; half := distance × 0.5 | – | – | – | – |
| C9 | `func_80801654_chfantasyathlete` paths | block | props 0x479 (up to 10): index := selector − 0x32; yaw[index] := the prop's yaw; path[index] := `spline_at(position)` | an index outside 0..6 writes beside the arrays (outside the domain: the map) | – | – | – |
| C9b | `func_80801718_chfantasyathlete` speed | local | speed := `approach(speed, target, 50)`; the state's animation id: 0x3FA → animation speed `remap(speed, 250, 1000, 1.25, 0.5)`, path speed := speed × `curve(animation progress, jog curve)`; 0x3FC → `remap(speed, 250, 800, 1.5, 0.75)`, run curve | the curves copied from the ROM (6 and 5 points) | – | – | – |
| C10 | `func_808018B8_chfantasyathlete` (part, flags) | – | flags bit 2 → `place_at_path_start(path)`; `follow_path(actor, path, 0.0, bit 2 ? 0 : 1)`; bit 8 → yaw := the path's yaw | – | parts 0..6 | – | – |
| C11 | `func_80801974_chfantasyathlete` sounds | – | by the animation id: at given animation fractions (`animation_passed(t)`, the C's `||` chains stop at the first true), `play_packed_sound(word, position, 0x04B000FA)` with word := ((`random_f32_in(a, b)` × 1023) as u32 as u16) << 21 + the sound id; 0x3FC's second and 0x3FF's sound are literal words; 0x3FE returns after its first sound | **random**: one draw per sound played, in order; the conversion is in range (no stop) | the eight animation ids | – | – |
| C12 | `func_80802730_chfantasyathlete` talk | talk phase, flags | phase 0: in range (range 0 → yes) and player on the ground: `target_yaw` := `yaw_to_player` (`func_8010CD28`); saved yaw := yaw; flag given: set → button (0, 1) newly → phase 1, say repeat text, C18, true; clear → phase 1, set the flag, say first text, C18, true; no flag → phase 1, say first, C18, true; else false. 1: C13 → phase 2; true. 2: true. 3: `target_yaw` := saved; C13 → phase 0, false; true | the dialog flags (face ? 0x40 : 1) \| 0xE | phases 0..3, others false | – | – |
| C13 | `func_80802950_chfantasyathlete` | – | `turn_toward(0.2, 0.1, 10)`; `turned` | – | – | – | – |
| C14 | `func_8080298C_chfantasyathlete` (lane) race | flags, speed | C9b; `follow_path`; player position; not lost: player below mid y − 150 and not on the ground → lock (`func_800F7ECC(main, 3, 0)`), `set_music(0)`, not won → jingle 0x17, lost; true; player crosses (C7, +0x2C) → `set_music(0)`, jingle 0x16, won. Not won: same fall test (jingle 0x17, lost, true); Mr. Fit crosses (C7 with his position, +0x34) → `set_music(0)`, jingle 0x17, lost. Won or lost: lock; speed × 0.9; both jingles stopped → true. Else false | – | – | – | – |
| C15 | `func_80802C18_chfantasyathlete` (marker, node, flags) node shot | shot phase | phase 0: `enter_pod(marker, 0x2B, 0x10)`, then as 1; 1: phase := 2, then as 2; 2: `start_node_camera(marker, node, flags)` | – | phases 0..2 | – | – |
| C16 | `func_80802C94_chfantasyathlete` (text, choice) dialog shot | shot phase | phase 0: `enter_pod(marker, 0x2B, 0)` (the C passes a fourth argument, the actor, that the callee does not declare (K&R): dropped, P2-10), then as 2; 2: `set_pod_camera_kind(1)`, phase 1, (text, choice) := (2, 1), `focus_on_marker(marker)`, `place_at_player`, then as 1; 1: `set_dialog_shot(text, choice)` | the extra argument dropped (Q-5c11-15, P2-10; [D] the porter reads the callee in `oracle_build/us`) | phases 0..2 | – | – |
| C17 | `func_80802D38_chfantasyathlete` end shot | shot phase | phase ≠ 0 → `exit_pod(0, actor)`, phase 0 | int without a return | – | – | – |
| C18 | `func_80802D74_chfantasyathlete` | shot phase | phase ≠ 1 → C16(2, 0) | as C17 | – | – | – |
| C19 | `func_80802DA8_chfantasyathlete` cutscene update | – | a cutscene runs → C3 | as C17 | – | – | – |

No stop points (C11's conversion is in range). Exceptions to O6/O7:
none.

### 2.1 Main items of the calls (plan check 5c-11, 2026-12-22)

Reach by rule 19a (as the challenge plan's §2.1): **direct** for pure
functions, `Actor`/`Framework`/`PlayerSense` methods and items bound by
`ActorWorld`; else a method of `MrFitServices` with the name and
signature given.

| Plan word (rows) | Original | Main item | Reach |
|---|---|---|---|
| `cutscene_runs(actor)` (C2, C19) | `_glcutDll_entrypoint_20` | `subsystems::cutscene::director::ending_cutscene_runs(world) -> bool` (the C's actor argument is K&R, dropped as P2-10) | services `ending_cutscene_runs(&mut self) -> bool` |
| `is_spawned((0x48, 1))`, `spawn_collectible` (C2, C5) | `func_800D0A9C`, `func_800D1000` | `collectibles::registry::{is_spawned, spawn_collectible}` | services (`CollectibleServices`) |
| props, their place and yaw (C2, C9) | `_gccubesearch_entrypoint_9`, `_gspropctrl_entrypoint_11`, `_12`, `_8` | `world::spatial::prop_search::props_with_id`, `vec3::short_to_float`, `props::node::NodeParameter::high`, `NodeProp::radius` | services `props_with_id`; the rest direct |
| map and entrance (C2, C3, C5) | `func_800EA05C`, `func_800EA090` | `world::manager::WorldManager::{current_map, map_entrance}` | services of those names |
| `set_player_state(main, 3)` (C2) | `func_800F608C` | `actors::player::state_machine::requests::force_state(world, player, way)` | services `force_state(&mut self, player: PlayerSlot, way: i32)` |
| `mark_for_deletion` (C2, C3) | `func_800FFA88` | `Framework::mark_marker_for_deletion(marker)` | direct |
| `form_of(main)`; the main player (C3, C5, C14) | `func_800F5410`, `func_800F54E4` | `CommonState::transformation`, `Players::main`; together `actors::player::api::main_player::main_player_transformation<W: PlayersState>` | services `main_player_transformation(&mut self) -> TransformationId` (main's name, `GotoServices`) |
| player not busy (C3) | `func_800F6720` | `actors::player::api::state::in_first_person_family(world, player)` | services of that name |
| item 3 count (C3) | `func_800F549C` | `actors::player::api::queries::state_timer_of(world, player, timer) -> f32` (a state timer, not an item count) | services of that name |
| player on the ground; position; move; form set (C3, C12, C14) | `func_800F6C5C`, `func_800F5A00`, `func_800F5C94`, `func_800F64A4` | `Player::is_stable`, `Player::position`, `lifecycle::queries::movement_class`, `api::queries::has_transformation_in` | services of those names |
| button newly (C3, C12) | `func_80016B30` | `bt_input::controller::InputState::hold_frames(pad, button)` | services over the input state |
| range test (C3, C12) | `func_8010C9B0` | `PlayerSense::noticeable_player_within(centre, radius)` | direct |
| `count_down(timer)` (C3) | `func_800D90A4` | `FrameTime::step_timer_or_expire` | direct |
| talk / say (C3, C5, C12) | `_subaddiedialog_entrypoint_11` | `kit::talk::start_dialog` | services `start_dialog` (`DialogWorld`) |
| flags (C2..C6) | `func_800DA298`, `func_800DA544`, `func_800DA524`, `func_800DA3B8`, `func_800DA9E4` | `GameFlags::{get, set, clear, store, replace}` | `ProgressWorld::{progress_flag, set_progress_flag, clear_progress_flag, store_progress_flag, replace_progress_flag}` |
| `set_music_override` (C4) | `func_800C78CC` | `Music::suspend_or_resume_zone_music(env, suspend: u32)` | services `suspend_or_resume_zone_music(&mut self, suspend: u32)` (main's name, `warp_pad`, `cutscene::director`) |
| `set_music(n)` (C5, C14) | `func_800FDC28` | `Music::set_theme_phase(phase: u32)` | services `set_theme_phase(&mut self, phase: u32)` (main's name, `collectibles::jinjo::shared`) |
| jingles; "both stopped" (C3, C5, C14) | `func_800FC6B0`, `func_800FCCD4` | `MusicWorld::start_track_if_free`; `Music::is_track_playing` | `MusicWorld`; services `track_playing(&mut self, track: i32) -> bool` |
| `go_to(map, entrance)` (C3, C5) | `_gcgoto_entrypoint_1` | `world::transit::goto::warp_to(world, map: MapId, exit: i32)` | services `warp_to` (`GotoServices`) |
| `set_save_bits(0x6B, 0x4000)` (C6) | `func_800C01A8` | `subsystems::dialog::set_dialog_camera(world, shot: i16, argument: i32)` (a dialog camera request, not save bits) | services `set_dialog_camera` |
| `kit_mode(n)` (C5) | `_subaddieDll_entrypoint_4` | `kit::util::reset_activity_radius(world, actor, everywhere: bool)` | direct (D-W5-52) |
| `place_at_path_start`, `follow_path(actor, path, 0.0, …)`, `follow_path_speed`, `follow_path`, `path_yaw`, path done (C3, C5, C10, C14) | `func_8010573C`, `func_801058C4`, `func_80105A9C`, `func_80105834`, `func_80105B0C`, `func_80105A5C` | `subsystems::paths::follower::{place_and_orient, start_path, set_path_speed, follow_path, path_yaw, at_path_end}` | services of those names (`PathState`, `EngineWorld`, `PathsEnv`) |
| `spline_at(position)`; the path (C9) | `_glsplinefind_entrypoint_3`, `func_800D7520`, `func_800C7A68` | `paths::find::find_path_at_point`, `paths::registry::path`, `bt_core::math::spline_path::position` | services `find_path_at_point`; the spline direct |
| `settle_on_floor` (C3) | `func_8010C908` | `subsystems::physics::push_out::push_players_out_of_actor_scaled` (it pushes the players out of his collision) | services of that name (`PhysicsEnv`) |
| `turn_toward`, `turned` (C13) | `func_80102BAC`, `func_80102CCC` | `Actor::turn_yaw_damped(factor, dead_zone, max_step)`, `Actor::yaw_reached` | direct |
| `yaw_to_player` (C5, C12) | `func_8010CD28` | `player_sense::yaw_to_player(framework, actor)` | direct |
| `point_in_box(mid, half, 1000, 0, point)` (C7) | `func_800F00A4` | `bt_core::math::geometry::is_point_in_cylinder(center, radius, y_top, y_bottom, point)` (a cylinder, not a box) | direct |
| vectors, angle (C5, C7, C8) | `func_800EE780`, `func_800EE7F8`, `func_800EEAD4`, `func_800EEB9C`, `func_800EF04C`, `func_800EF2A0`, `func_800EF334`, `func_800EFB24`, `func_800F1CF0` | `vec3::{add, copy, distance, set_xz_direction, add_assign, normalize, scale_assign, subtract}`, `angle::xz_sine_between` | direct |
| `approach`, `remap`, `curve` (C9b) | `func_800F15F8`, `func_800F10B4`, `func_800F3780` | `scalar::{approach, remap_clamped}`, `curve_lookup::CurvePoint::evaluate` | direct |
| animation progress, speed, done, `animation_passed`, `set_state` (C3, C5, C9b, C11) | `func_80101F24`, `func_80101CDC`, `func_80101DDC`, `func_80101E14`, `func_80102424` | `animation::playback::{timer, set_duration, is_stopped, has_passed, play_animation}` | services of those names (`AnimationWorld`) |
| `play_packed_sound(word, position, …)` (C11) | `func_800C4140` | `bt_audio::sfx::Sfx::play_packed_positional` | `SoundWorld::play_packed_positional_sound` (PS-2) |
| `random_f32_in` (C11) | `func_800DC178` | `Rng::next_float_in` | direct |
| `lock (main, 3, 0)` (C14) | `func_800F7ECC` | `actors::player::state_machine::state_timers::StateTimers::set(id, time)` | services over the main player's state timers |
| `set_player_flag(main, 0x7F / 0x80)` (C5) | `func_800F7B9C` | `actors::player::state_machine::send_interrupt` | services `send_interrupt` |
| `clear_player_flag(main, 0)` (C5) | `func_800F82D4` | `Player::set_control_lock(ControlLock)` | services over the main player |
| `enter_pod`, `exit_pod(0, actor)`, `start_node_camera`, `set_dialog_shot`, `set_pod_camera_kind` (C15..C17) | `_capod_entrypoint_2`, `_3`, `_6`, `_7`, `_8` | `subsystems::camera::pod::{main_enter_pod, main_leave_pod(world, keep_view: bool) -> i32, main_start_node_camera, main_set_dialog_shot(world, shot, variant), main_set_pod_camera_kind(world, PodCameraKind)}` | services of those names (`PodWorld`) |
| `dialog_camera_wants`, framing, `focus_on_marker`, `place_at_player` (C6, C16) | `_gcdialogcamera_entrypoint_0`, `_3`, `_6`, `_8` | `subsystems::dialog::camera::{dialog_camera_takes(world, Shot) -> bool, set_shot_scaled(world, framing, scale), aim_at(world, MarkerId), place_at_player}` | services of those names (`DialogCameraBounds`) |
| model metrics (C6) | `func_80103EAC`, `func_80103EF4` | `metrics::{scaled_model_radius, scaled_model_height}` | services of those names |
| `standard_pre_draw`, parts (C6) | `func_801015D0`, `func_800DF744` | `model_draw::standard_pre_draw` (`DrawWorld`), `bt_render::model::settings::DrawSettings::set_part_selector(index, value)` | services `standard_pre_draw`; the selector through the actor's draw settings |
| data block (C2, C9) | `func_80100094` | `Actor::local_data` (`KindBlock`) | direct |

## 3. State (ids T)

- **T1 `MrFitData`** (`Content::minigames.mr_fit`, ROM): the state
  table (read by C6 and C11 per state: the animation id), the cutscene
  point, the two speed curves. No variables.

## 4. Types (ids T)

T2 `Lane` (start, direction, middle, half length; 0x28 bytes), T3
`MrFitState`, T4 `TalkPhase(u8)` (IDLE 0, ASKED 1, TALKING 2, DONE 3),
T5 `MrFitLocal` (the shot phase as the private `MrFitShot(u8)`: NONE 0,
FRAMED 1, NODE_SHOT 2; not 5c-5's `ShotPhase`, whose numbers mean
other phases; Q-5c9-7, P1-04, D-W5-91). States N1 (35, by
the original's numbers, neutral names: the events are "first" and
"second" in the code's order).

## 5. Functions (ids F)

| Id | Original | Rust item | fixed / pref |
|---|---|---|---|
| – | entry 0 | `mr_fit_entry`, `mr_fit_info` | fixed |
| F1..F3 | `80800060`, `80800314`, `808011E4` | `first_update`, `update`, `message` | fixed |
| F4, F5 | `80800000`, `8080094C` | `set_music_override`, `enter_state` | pref |
| F6..F11 | `80801114`, `808015D8`, `80801654`, `80801718`, `808018B8`, `80801974` | `crossed_line`, `lane_ends` (`Lane::from_points`), `read_lanes` (`read_paths`), `step_speed`, `set_model` (`follow_part`), `play_sounds` | pref |
| F12..F14 | `80802730`, `80802950`, `8080298C` | `talk`, `turn_to_yaw`, `race` | pref |
| F15..F18 | `80802C18`, `80802C94`, `80802D38`, `80802D74` | `node_shot`, `dialog_shot`, `end_shot`, `frame_for_dialog` | pref |
| F19 | `80802DA8` | `cutscene_update` | pref |

F2 is split into `update_talks`, `update_moves`, `update_races` (by the
state groups); F5 (~300 lines) into one helper per event
(`enter_first_event_state`, `enter_second_event_state`) and the common
moves, keeping each arm's order. Bundle `MrFitWorld: GroupWorld`.

## 6. The cut

One file `mr_fit.rs`. F15..F18 stay private copies (Q-5c9-7 (b)); F17
is 5c-5's F-S1 in behaviour (phase ≠ 0 → exit, 0) but stays a private
copy over `MrFitShot` (no call of F-S1; D-W5-91).

## 7. Idioms

- **I1.** C15 and C16 fall through their phases (`match` with explicit
  calls of the next step, no loop).
- **I2.** The two halves are read the other way round in `DIALOG_FRAME_SHOT`
  (low half the text) than in `DIALOG_ENDED` (high half): kept.
- **I3.** C3's state 27 warps every frame until the jingles stop, and
  C5's 27 warps on entering: kept (two calls).
- **I4.** C11's `||` chains: `animation_passed(a) || animation_passed(b)`
  in order, short-circuit (the stub sees only the calls made).

## 8. Names (ids N)

N1 states; N2 flags `GREETED` (0x3D9), `FIRST_TALKED` (0x3DA),
`SECOND_TALKED` (0x3DB), `FIRST_EVENT_OPEN` (0x3DC), `SECOND_EVENT_OPEN`
(0x3DD), `FIRST_WON_BEFORE` (0x341), `RESULT_PENDING` (0x6D6),
`RESULT_WON` (0x6D7), `MUSIC_OVERRIDE` (0xA51), 0x448 (the item talk);
N3 props 0x478, 0x47A, 0x47B (lanes), 0x479 (paths); entrances 0x17,
0x18; jiggy 0x48; jingles 0x10, 0x16, 0x17; nodes 0x3B..0x3E, 0x40.

## 9. For the specification and the adapter

- `MrFitState` and the local words as `[[state]]`.
- C2: both entrances, the flags, two `enter_state`s in one call.
- C6: each text with answers 1 and 0; `DIALOG_FRAME_SHOT` with the camera
  answer true and false.
- C11: each animation id at the fractions; the draws in order.
- C14: the fall below 150, each crossing, both flags.

## 10. Considered and rejected

- 5c-5's `dialog_shot` for C15..C18: its phase numbers differ (SHOT 1,
  FRAMED 2) and its framing takes ROM framing values; Mr. Fit's is
  heggy's shape (Q-5c9-7).
- Event names (sack race, high jump): not in the code; neutral names.

## 11. Open questions

- **Q-5c11-14 (against 5-0's flag views).** States 12 and 26 clear bit 3
  of the byte +0x65 together with `unk64_20`; no view names that bit.
  Recommended: a neutral accessor in 4a's flag table.
  **Answered (2026-12-12, P1-17):** the bit is lifecycle bit 19, 4a's
  neutral accessor `kind_latch_2` (wave-4 change: work item W-3); C5
  clears it with `set_kind_latch_2(false)`.
- **Q-5c11-15 (against 4d L1).** C16 passes `enter_pod` a fourth
  argument (the actor) that the entry point does not declare (K&R); C15
  passes three. Recommended: the port drops it (the callee cannot read
  it); [D] the porter confirms in the compiled callee.
  **Answered (2026-12-12, P2-10):** as planned, [D]: the porter reads
  the assembly in `oracle_build/us`; the extra argument is dropped.
- (With Q-5c9-7, answered in the group report: a third user of the
  second shape; P1-04 keeps the copies per kind.)
- **PC-5c11-1 (plan check 5c-11; against D-W5-80).** T5 planned the
  shot phase as 5c-5's `ShotPhase` with this shape's meanings (0 none,
  1 framed, 2 node shot); D-W5-80 fixes `ShotPhase` as IDLE 0, SHOT 1,
  FRAMED 2, HELD 3. Recommended: a private `MrFitShot(u8)`, F17 a
  private copy; PC_5c-5 §8's user list drops Mr. Fit and the challenge.
  **Answered (provisional, D-W5-91, 2026-12-22):** Mr. Fit keeps its own
  private shot-phase type (the heggy shape, P1-04/Q-5c9-7 (b)), not
  `ShotPhase`; PC_5c-5 §8's user list loses Mr. Fit and the challenge.
  Applied in §2, T5, §6.

## 12. Checks

- [x] every function has a row and an F id (20)
- [x] stop points: none
- [x] random draws named in order (C11)
- [x] raw values named (halves, the packed sound words)
- [x] no values of initialised data, no quoted C
- [x] declarations in the scratch crate; `cargo check` clean
