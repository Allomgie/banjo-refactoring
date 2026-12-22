# Plan: `bt_game_content::subsystems::minigame::dodgems` (from `ch/dodgemcontrol.c`, part 1 of 3; decomp `dd255b2`)

> **Erratum (2026-12-19, 6-0 N15, Q-6-12):** session methods renamed by wave 6's interface plan; the porter uses the fixed names: `replay_active` → `in_replay_mode`.

> **Erratum (2026-12-19, wave-6 answers):** Presentation +0x78 bits 23..20 are the live accessor `PresentationFlags::kind_index` / `set_kind_index` (PS-1); read `kind_presentation_field` as that accessor (Q-61-10, Q-62-6).

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

> **Plan check 5c-8 (2026-12-22):** §2 names in full (tool 28 = plan
> 28); §2.1 gives main's items of the calls (where a row's word differs,
> §2.1 wins); the mini-game calls follow PC_5c-6 §8 (D-W5-83: records
> through `MinigameWorld`, the rank and the score popup called directly);
> this unit lands in one integration with U5, then U6 (Q-PC8-3, D-W5-97);
> record `claude-workspace/wave5/coord/plancheck/PC_5c-8.md`.

Group 5c-8, unit U4. Progress note, group report and all open questions:
`canary_mary_race.md`. The car is U5 (`dodgem_car.md`), the target
light and the doors U6 (`dodgem_lights_and_doors.md`); the three kinds of
the TU share the services trait `DodgemsServices` (T9; was the bundle
`DodgemsWorld`) and the ROM data (T6).

## 1. Summary

Witchyworld's dodgems: three domes (maps 0xDE, 0xDF, 0xE0) with one, two
or three rival cars, and the multiplayer game (map 0x186). The
controller kind spawns the cars, shows the intro (text, a node camera
with a rival's taunt, the rules), runs the game timer, keeps up to ten
coloured target lights lit (one spawned per frame into a free slot),
scores a car that drives into a light (1 to 3 points by colour), shows
the scores on the HUD and ends the game: in a dome the player wins with
the dome's target score (a flag that opens the next lobby door, then the
warp to the lobby); once won, a replay is a record attempt (the record
table of 5c-6); in multiplayer the scoreboard ranks the cars.

This unit is the controller (28 functions of the TU, as mapped).

## 2. Contract (ids C…)

"Block" is the controller's block 0 (`DodgemsState`, T4). The mode is
presentation bits 23..20 (`kind_presentation_field`, T1). A car's marker
read through `of_marker` without a car reads a null actor in the C: the
port panics (G11). Dialog ids by name (N3), the dialog's options as
passed.

| Id | Original (callers) | Reads / writes | Calls, in order | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `chdodgemcontrol_entrypoint_0` (4a's kind table) | – | – | none | – | – | – | the descriptor (5-0 K2): update C3, draw `standard_draw`, on remove C20, first update C19, message C12 | – |
| C2 | `func_8080000C` (C3, U5 ×5) | r `cars` | `of_marker` | none | an empty slot panics (G11) | none | index < `car_count` | – | – |
| C3 | `func_8080010C` (kind: update) | r/w block; r state, mode | see F3 | none | the slot's state is read once per slot: every car in range acts (a collected light can be taken by a later car, or scored twice in multiplayer) | none | – | – | – |
| C4 | `func_80800350` (C7) | – | `next_unit` | none | below 0.5 red, below 0.8333333 green, else blue | none | – | – | – |
| C5 | `func_808003B0` (C7) | – | `next_float_in(−645, 645)` for x, then for z | none | y is 0 | none | – | – | – |
| C6 | `func_8080040C` (C7) | r slots, positions | `distance_squared` per lit slot | none | free when no other lit slot is within 200 (squared 40000, `<`) | none | skip: a slot | – | – |
| C7 | `func_808004E4` (C12) | w slot, colour, position | `spawn_at_actor(0x37F, controller)`; the light's partner := the controller's marker; slot `Lit`; C4; the light's `kind_value` := slot; C5 and C6 until free; light position, slot position | none | a failed spawn panics (G11); the draws are not bounded | none | slot < capacity | – | – |
| C8 | `func_808005CC` (C10, C12) [K&R: the mode as an int] | – | – | none | 45, 45, 45, 60; other modes 0 | none | – | – | – |
| C9 | `func_8080061C` (C10, C13, C21) [D: `int` without a return; callers pass a fourth argument, unused] | – | by dialog: the two multiplayer endings `start_track_if_free(0x10)`; `WON`, `NEW_RECORD` (0x16); `LOST`, `NO_RECORD` (0x17); each then `set_theme_phase(0)`. Then `start_dialog(own marker, dialog, options \| 6, position, 0x22)` | none | – | none | – | – | the dialog's result |
| C10 | `func_808006CC` (C12) | w block, state | see F10 | none | – | none | dialog, choice: the argument's halves as `i16` | – | – |
| C11 | `func_808008EC` (C12, C13) | r mode | – | none | 60, 50, 40; other modes 0 | none | – | – | – |
| C12 | `func_80800938` (kind: message) | r/w block | see F12 | none | other messages answer 0 | none | – | – | – |
| C13 | `func_80800CA0` (C3) | w state, `flashed`, `winner` | see F13 | none | a record attempt in multiplayer ends without a dialog | none | – | `winner`: 5c-6's `Ranking::winner` plus one, 0 for none | the record's result in a won first game |
| C14 | `func_80800FC4` (C3) | r state; r/w scores | car 0: points above 0 `play_pooled_sound(4, false, own position, score up)`, else `(5, …, score down)` | none | only in `PLAYING`; a take-away below 0 is refused; 0 points plays the down sound | none | points 1 to 3 (C3 only) | – | – |
| C15 | `func_80801214` (C25) | r ROM `start_yaws` | – | none | – | none | car 0 to 3 (O5) | – | – |
| C16 | `func_80801258` (C25) | r ROM `start_positions` | – | none | – | none | car 0 to 3 (O5) | – | – |
| C17 | `func_808012C8` (C19) | w lifecycle 19 | asked or `replay_active`: `show_intro_text(0x18B1, mode + 0x12, 0, 0)`; else `show_map_intro_text(true)` | none | `replay_active` only when not asked | none | – | – | the answer of `show_map_intro_text` |
| C18 | `func_80801344` (C19) [D: `int` without a return] | r mode | `set_counter_style`: item 0xC3 with 0x5B (domes) or 0x23 (multiplayer; other modes none), then (0xC4, 0x24), (0xC5, 0x25), (0xC6, 0x26) | none | – | none | – | – | – |
| C19 | `func_808013D0` (kind: first update) | w block, mode, lifecycle 19 | see F19 | none | other maps set nothing (mode as constructed, capacity 0); capacity above 10 is 10 | `car_count` from `player_count` as `u8` | – | – | the records' results |
| C20 | `func_808015E8` (kind: on remove) | r mode | – | none | does nothing | – | – | – | – |
| C21 | `func_8080160C` (C3) | r block, mode, lifecycle 19; w state | see F21 | none | – | none | – | – | the release's answer |
| C22 | `func_80801744` (C24) | w car's lifecycle 29, 28..27, 24 | – | none | domes: car 0 `set_player_driven(true)`, `set_controller(0)`; car 1 bit 24 set through 4a's `set_lifecycle_bit_24` (Q-5c8-7, P1-17; wave-4 change: work item W-3); multiplayer: `set_player_driven(false)`, `set_controller(index)` | the index's low two bits | – | – | – |
| C23 | `func_808017F0` (C19) | w `cars`, `ready` | – | none | the first `car_count` slots cleared | none | – | – | – |
| C24 | `func_80801844` (C12) | w `cars`; the cars' partner, mode | per car: `spawn_at_actor(0x305, controller)`, partner := own marker, slot := its marker, mode := own mode, C25, `copy_lighting_options(car, controller)`, C22 | none | a failed spawn panics (G11) | none | – | – | the C's result (the controller re-read after the spawns: the port's index is stable) |
| C25 | `func_80801928` (C24) [D: `int` without a return] | w car's position, yaw, target yaw, `kind_value`; scores, `ready` | `of_marker`, C16, C15 | none | – | none | index < 4 | – | – |
| C26 | `func_808019C4` (C10, C13) | r `car_count` | C27 per car | none | – | none | – | – | – |
| C27 | `func_80801A3C` (C12, C26) [K&R] | r `cars` | slot present: U5 `command(marker, command)` | none | – | none | – | – | – |
| C28 | `func_80801A8C` (C3) | r scores, `flashed`; w `hud_shown` | per counter (one in a dome, `car_count` in multiplayer): not yet shown `set_counter_now(0xC3 + i, 0)`, else `set_counter(0xC3 + i, score, 0)`; flash and `flashed[i]`: `flash_counter` | none | a mode above 3 reads an uninitialised count in the C: the port panics (O5) | none | – | – | the counters' answers |

**F3 (update) by state:** `WAITING`: C21. `PLAYING`: C28(false); then
the game ends (C13) when `timer_crossed_time(0, 6.0)` is false and
`timer_expired(0)` true; then every slot below the capacity: `Lit` →
for every car (C2) within 150 of the slot's position (squared 22500,
`<`): in a dome a car other than car 0 marks the slot `Taken`; else (car
0, or any car in multiplayer) `score_popup::queue(world, points, 0, &position, 1)` (5c-6's content function, direct; was `show_score`),
C14(car, points), slot `Collected`. When a slot is `Free`:
`defer_message(own, −1)` once after the loop. `GAME_OVER`: C28(true).

**F10 (dialog ended):** the multiplayer endings: `leave_replay_entry`.
`RULES`: C9(`READY`, 0). `READY`, `READY_MULTIPLAYER`: `start_timer(0,
C8 as float, C8)`, `enable_timer(0, true)` (`func_800CE88C`, P4-01), C26(`Start`),
`set_kind_state(PLAYING)`, `set_theme_phase(12)`. `WON[m]`: store the
dome's win flag (N2) with 1, `warp_to(0xDD, 5)`. `TRY_AGAIN`: replay:
choice 1 `restart_replay_entry`, else `leave_replay_entry`; not a replay:
choice 1 `warp_to(current_map, 1)`, else `warp_to(0xDD, 5)`. `LOST`,
`NEW_RECORD`, `NO_RECORD`: C9(`TRY_AGAIN`, 0x40). The taunts:
`intro_done`. Others: nothing.

**F12 (message):** `SHOT_END`: `shot_ended` → 3. `POD_NODE_REACHED` (0x0E, P1-03): in a dome
`main_node_camera_passed(0.5)` → C27(mode + 1, `Taunt`) → 3.
`MAP_LOADED` (0x49, Q-5c8-10, P1-02): C24; `current_map` (the C branches on
it with empty arms: the call stays); domes: `replace_progress_flag(0x419
+ mode, true)` answers false and not `replay_active` →
`main_enter_pod_with_node_camera(own marker, none, 1, 0x2020)`,
`intro_shot`; else `intro_done`, `shot_ended`, `fix_main_camera(0)`;
multiplayer: `intro_done`, `shot_ended`, `kit::multi::fix_cameras(world, 0)` (main's; was `multi_start(0)`) → 1.
`DIALOG_ENDED`: C10 → 1. `DIALOG_CHOICE` by the dialog: `RULES` with
choice 0 → C11, else C8; `MULTIPLAYER_WINNER` → `winner`; `WON`,
`NEW_RECORD` → car 0's score; `NO_RECORD[m]` → `MinigameWorld::record(RecordId(0x8A + m))`;
`LOST` → C11; others → 1. `AFTER_LOOP` with −1: C7 for the first `Free`
slot below the capacity → 1.

**F13 (game over):** `set_kind_state(GAME_OVER)`, C26(`Stop`). A record
attempt in a dome: `MinigameWorld::submit_record(RecordOrder::HIGHER_IS_BETTER,
RecordId(0x8A + mode), car 0's score)` is `RecordResult::Beaten` → `NEW_RECORD[m]`, else `NO_RECORD[m]`; C9. A first
game in a dome: car 0's score at least C11 → `WON[m]` and
`submit_record` (the same row), else `LOST`; C9. Multiplayer:
`scoreboard::rank(world, &scores, car_count, false)` (5c-6, direct,
D-W5-83; was `rank_scores`); `flashed[i]` := `places[i].rank == 1`; a
winner (`Ranking::winner`) → `winner`, `start_track_if_free(0x16)`, `MULTIPLAYER_WINNER`;
none → (0x17), `MULTIPLAYER_DRAW`; C9.

**F19 (first update):** `MinigameWorld::record(RecordId(0x8A))` is 0 →
`MinigameWorld::submit_record` 3 for the three dome records
(`RecordOrder::HIGHER_IS_BETTER`). By `current_map`: 0xDE, 0xDF,
0xE0 set the mode (0, 1, 2), capacity 3, C17 (asked by
`SECOND_DOOR_OPEN`, `THIRD_DOOR_OPEN`, the dodgem jiggy (0x16, 1)
collected) and the car count from the ROM row; 0x186: for players 0 to
7 `is_present` → `push_control_mask(player, 0)`, mode 3, the car count
`player_count`, capacity 3. Then the capacity clamp, `shot_ended` false,
C23, `set_map_part(1, 1)`, C18.

**F21 (wait for start):** `ui::intro_text::SHOWING_FLAG` (0x6AD, main's
public constant; was `START_BLOCKED`) set → nothing. Else every car
must be `ready` (else return); with `shot_ended` and `intro_done`:
`intro_shot` → `main_release_pod` (K&R: the car count and the block, K6);
domes `fix_main_camera(0)`; `set_map_part(1, 0)`; C9 with
`READY_MULTIPLAYER` (multiplayer), `READY` (record attempt) or `RULES`,
options 0; `set_kind_state(INTRO_DIALOG)`.

### 2.1 Main items of the calls (plan check 5c-8, 2026-12-22)

Reach by rule 19a: **direct** for pure functions, `Actor`/`Framework`
methods and items bound by `ActorWorld`; else a method of
`DodgemsServices` (T9; U5 and U6's target light use it) with the name
and signature given; where an existing trait has the callee, that
trait's method (the trait a supertrait of `DodgemsServices`).

| Plan word (rows) | Original | Main item | Reach |
|---|---|---|---|
| `of_marker`, the block (C2, all) | `func_80106790`, `func_80100094` | `Actors::of_marker`, `Actor::local_data` | direct |
| the game timer (C3, F10) | `func_800CEB54`, `func_800CEAD0`, `func_800CE8D8`, `func_800CE88C` | `subsystems::timers::{timer_crossed_time(slot, threshold), timer_expired(slot), start_timer(slot, time, display: i16), enable_timer(slot, enable)}` (`TimerState`); slot `TimerSlot(0)` | services of those names |
| distances, copies (C3, C6, C7) | `func_800EEB40`, `func_800EE7F8` | `bt_core::math::vec3::{distance_squared, copy}` | direct |
| `show_score(points, 0, position, 1)` (C3) | `_chscorepoints_entrypoint_2` | content `subsystems::minigame::score_popup::queue(world, points: i32, viewer: i32, position: &Vec3, options: i32)` (5c-6 U4; not on main yet) | direct (`ScorePopupServices` a supertrait; PC_5c-6 §8) |
| `defer_message(own, −1)` (C3) | `func_80108B04` | `actors::framework::spawn::defer_message(world, actor, argument: u32)` | services `defer_message(&mut self, actor: ActorIndex, argument: u32)` |
| the colour, the position (C4, C5) | `func_800DC0C0`, `func_800DC178` | `Rng::{next_unit, next_float_in}` | services `next_unit`, `next_float_in(low, high)` (5a's form) |
| spawns (C7, C24) | `func_801084B0`, `func_80108944` | `spawn::spawn_at_actor(world, actor_id, actor) -> Option<ActorIndex>`; `spawn::copy_lighting_options(world, to, from)` (`ResourceWorld`) | `spawn_at_actor` direct; services `copy_lighting_options` |
| music (C9, C13) | `func_800FC6B0`, `func_800FDC28` | `MusicWorld::start_track_if_free(track)`; `Theme::set_theme_phase` | `MusicWorld::start_track_if_free`; services `set_theme_phase(&mut self, phase: u32)` |
| `start_dialog` (C9) | `_subaddiedialog_entrypoint_11` | `kit::talk::start_dialog(world, owner, dialog: u32, options, camera_target: &Vec3, argument: i16) -> u32` | services (that signature); dialogs as `DialogId` (D-W5-84) |
| replay entries, replay, players (F10, C17, F12, F19) | `_gcfrontend_entrypoint_10`, `_11`, `func_800D395C`, `_gcstatusDll_entrypoint_11` | `SessionWorld::{leave_replay_entry, restart_replay_entry, in_replay_mode, player_count}` (the erratum's `in_replay_mode`) | `SessionWorld` methods |
| flags (F10, F12, F19, F21) | `func_800DA3B8`, `func_800DA9E4`, `func_800DA298` | `GameFlags::{store, replace, get}` | services `store_progress_flag(&mut self, flag: GameFlag, value: bool)`, `replace_progress_flag(&mut self, flag: GameFlag, on: bool) -> bool`, `progress_flag` (the landed names) |
| `warp_to`, `current_map` (F10, F12, F19) | `_gcgoto_entrypoint_1`, `func_800EA05C` | `goto::warp_to`, `WorldManager::current_map` | services `warp_to(&mut self, map: MapId, entrance: i32)`, `current_map(&mut self) -> MapId` |
| the pod (F12, F21) | `_capod_entrypoint_17`, `_13`, `_14` | `pod::{main_node_camera_passed(mark: f32) -> bool, main_enter_pod_with_node_camera(track, target, node, flags) -> bool, main_release_pod(keep_view: bool) -> i32}` | services of those names (K6 for the argument) |
| `fix_main_camera(0)` (F12, F21) | `func_800A54F8` | `subsystems::camera::facades::fix_main_camera(world, place)` (`CameraWorld + PlayerWorld`) | services `fix_main_camera(&mut self, place: i32)` |
| `multi_start(0)` (F12) | `_subaddiemulti_entrypoint_4` | `actors::framework::kit::multi::fix_cameras(world, place)` (`PlayerWorld + CameraWorld`) | services `fix_cameras(&mut self, place: i32)` |
| `record`, `submit_record` (F12, F13, F19) | `func_800D211C`, `func_800D2054` | `MinigameWorld::{record(RecordId) -> i16, submit_record(RecordOrder, RecordId, value: i32) -> RecordResult}` (5c-6 U1; `RecordId(0x8A + mode)`, `RecordOrder::HIGHER_IS_BETTER`, `RecordResult::Beaten`; not on main yet) | `MinigameWorld` methods (supertrait) |
| `rank_scores(scores, car_count, false)` (F13) | `_sumultiscore_entrypoint_2` | `subsystems::minigame::scoreboard::rank(world, scores: &[i32; 4], count: usize, ascending: bool) -> Ranking` (5c-6 U3; not on main yet) | direct (`ScoreboardServices` a supertrait; D-W5-83); `flashed[i]` := `places[i].rank == 1`, the winner from `Ranking::winner` |
| sounds (C14) | `func_8010D930` | `bt_audio::sfx::channel_pool` play | services `play_pooled_sound(&mut self, pool: i32, pan: i32, position: &Vec3, sound: SoundScriptRef)` (the landed name; the plan's `false` is pan 0) |
| intro texts (C17) | `_chintrotext_entrypoint_1`, `_2` | `ui::intro_text::{show_intro_text(world, strings: u16, index: i16, timing: u8, placement: IntroPlacement), show_map_intro_text(world, even_excluded: bool) -> bool}` | services of those names |
| HUD counters (C18, C28) | `func_800D2748`, `func_800D2770`, `func_800D24E8`, `func_800D28A0` | `UiWorld::{set_counter_style(item, style: u8), set_counter_now(item, value), set_counter(item, value, extra) -> bool, flash_counter(item) -> bool}` | `UiWorld` methods (the plan's names) |
| the dodgem jiggy (F19) | `func_800D0A9C` | `collectibles::registry::is_spawned` | services |
| players (F19) | `func_800F6438`, `func_800F4CEC` | `actors::player::api::queries::is_present(world, player) -> i32`; `ControlMaskStack::push` | services `is_present(&mut self, player: PlayerSlot) -> i32`, `push_control_mask(&mut self, player: PlayerSlot, mask: ControlMask)` (the landed names) |
| `set_map_part(1, …)` (F19, F21) | `func_800BF744` | `world::scene::map_layers::PartSelectors::set(part, value)` | services `set_map_part(&mut self, part: i32, value: i32)` (the landed name) |
| the mode, the state, the car flags (§3, C22, C25) | – | `PresentationFlags::{kind_index, set_kind_index}` (the erratum); `TerritoryFlags::set_kind_state`; `LifecycleFlags::{kind_latch_2, set_player_driven, set_controller, set_lifecycle_bit_24, kind_value, set_kind_value}` | direct |
| `START_BLOCKED` 0x6AD (F21, N2) | – | `subsystems::ui::intro_text::SHOWING_FLAG` (main's public constant; as PC_5c-7) | direct |
| messages (F12, N4) | – | `Message::{SHOT_END, POD_NODE_REACHED, DIALOG_ENDED, DIALOG_CHOICE, AFTER_LOOP, MAP_LOADED}` | direct |

## 3. State (ids T…)

- **Block 0** `DodgemsState` (T4): cars +0x00 (markers), scores +0x10,
  `flashed` +0x20 (words), `ready` +0x30, light positions +0x34 (ten),
  light slots +0xAC, light colours +0xB6 (ten of twelve bytes), HUD shown
  +0xC0, winner +0xC1, car count +0xC2, shot ended +0xC3, intro done
  +0xC4, light capacity +0xC5, intro shot +0xC6.
- **Fields:** the mode (presentation bits 23..20, also on every car);
  lifecycle 19 = record attempt (4a's `kind_latch_2`, P1-17; a view
  `record_attempt`); the state number (also stored directly:
  `set_kind_state`).
- **Progress:** the win flags 0xA9, 0xAA, 0xB0 (written), the door flags
  0xAC, 0xAD, the intro flags 0x419 + mode, 0x6AD (read); records 0x8A to
  0x8C; timer slot 0; HUD items 0xC3 to 0xC6.
- **Content:** `Content::minigames.dodgems` (`DodgemsData`, T6; a field
  this unit adds to main's empty `Minigames`), ROM rows.

## 4. Types (ids T…)

| Id | Type | Notes |
|---|---|---|
| T1 | `DodgemsMode(u8)`: `ONE_RIVAL`, `TWO_RIVALS`, `THREE_RIVALS`, `MULTIPLAYER`; `single_player()`, `time_limit()` (F8), `target_score()` (F11), `record()` | O2: newtype, a four-bit field; the per-mode functions have a `default:` answering 0 |
| T2 | `enum LightSlot { Free, Lit, Collected, Taken }` | O2: only these four are written; the readers have no other arm |
| T3 | `enum LightColour { Red, Green, Blue }`, `points()`, `index()` | O2: C4 produces only these |
| T4 | `DodgemsState` | §3. O1: `ready`, `flashed`, `hud_shown`, `shot_ended`, `intro_done`, `intro_shot` are stored 0 or 1 only and only tested; `winner` stays a number (C12 answers it). O4: `cars` has one test (C27's word is 0) |
| T5 | `enum CarCommand { Start, Stop, Taunt, React }` | O2: U5's `command` (the original's 0 to 3, no `default:`; the callers pass literals) |
| T6 | `DodgemsData { car_counts, start_yaws, start_positions, car_parts, turn_interrupts, light_models, burst_assets, burst_script, sounds, reaction_marks }` | R-rows, the TU's ROM tables |
| T7 | `DodgemSounds` | the sound rows of the three kinds |
| T8 | `mod state` (`WAITING` 1, `INTRO_DIALOG` 2, `PLAYING` 3, `GAME_OVER` 4) | `AnimationIndex` constants, a do-nothing last arm |
| T9 | `trait DodgemsServices: ActorWorld + ContentWorld + MinigameWorld + ScoreboardServices + ScorePopupServices + LightServices + UiWorld + SessionWorld + MusicWorld + SoundWorld` (narrow, erratum 2026-12-20; was the bundle `DodgemsWorld`) | the three kinds of the TU; its own methods are §2.1's and U5's, U6's |

## 5. Functions (ids F…)

| Id | Original(s) | Rust item | Kind | Contract | fixed/preferred |
|---|---|---|---|---|---|
| F1 | `chdodgemcontrol_entrypoint_0` | `dodgems_entry()`, `dodgems_info()` | kind | C1 | fixed |
| F2 | `func_8080000C` | `car(world, controller, index) -> ActorIndex` | fn | C2 | fixed |
| F3 | `func_8080010C` | `dodgems_update` (hook); helper `collect_lights -> bool` | hook | C3 | fixed signature |
| F4 | `func_80800350` | `random_light_colour(world) -> LightColour` | fn | C4 | fixed |
| F5 | `func_808003B0` | `random_arena_point(world) -> Vec3` | fn | C5 | fixed |
| F6 | `func_8080040C` | `point_is_free(world, controller, &Vec3, skip) -> bool` | fn | C6 | fixed |
| F7 | `func_808004E4` | `spawn_light(world, controller, slot)` | fn | C7 | fixed |
| F8 | `func_808005CC` | `DodgemsMode::time_limit(self) -> i32` | fn | C8 | preferred |
| F9 | `func_8080061C` | `say(world, controller, dialog: u32, options: u32)` | fn | C9 | fixed |
| F10 | `func_808006CC` | `on_dialog_ended(world, controller, dialog: i16, choice: i16)` | fn | C10 | fixed |
| F11 | `func_808008EC` | `DodgemsMode::target_score(self) -> i32` | fn | C11 | preferred |
| F12 | `func_80800938` | `dodgems_message` (hook); helpers `on_map_loaded`, `dialog_choice -> i32` | hook | C12 | fixed signature |
| F13 | `func_80800CA0` | `game_over(world, controller)` | fn | C13 | fixed |
| F14 | `func_80800FC4` | `award(world, controller, car: usize, points: i32)` | fn | C14 | fixed |
| F15 | `func_80801214` | `start_yaw(&DodgemsData, car) -> f32` | fn | C15 | preferred |
| F16 | `func_80801258` | `start_position(&DodgemsData, car) -> Vec3` | fn | C16 | preferred |
| F17 | `func_808012C8` | `show_intro(world, controller, record_attempt: bool)` | fn | C17 | fixed |
| F18 | `func_80801344` | `set_hud_styles(world, controller)` | fn | C18 | fixed |
| F19 | `func_808013D0` | `dodgems_first_update` (hook) | hook | C19 | fixed signature |
| F20 | `func_808015E8` | `dodgems_on_remove` (hook, empty) | hook | C20 | fixed signature |
| F21 | `func_8080160C` | `wait_for_start(world, controller)` | fn | C21 | fixed |
| F22 | `func_80801744` | `configure_car(world, controller, car: ActorIndex)` | fn | C22 | fixed |
| F23 | `func_808017F0` | `reset_cars(world, controller)` | fn | C23 | fixed |
| F24 | `func_80801844` | `spawn_cars(world, controller)` | fn | C24 | fixed |
| F25 | `func_80801928` | `place_car(world, controller, index)` | fn | C25 | fixed |
| F26 | `func_808019C4` | `command_all_cars(world, controller, CarCommand)` | fn | C26 | fixed |
| F27 | `func_80801A3C` | `command_car(world, controller, index, CarCommand)` | fn | C27 | fixed |
| F28 | `func_80801A8C` | `update_hud(world, controller, flash: bool)` | fn | C28 | fixed |

Views: `mode(world, actor) -> DodgemsMode` (also the cars'),
`record_attempt(world, controller) -> bool`.

## 6. The cut

- The 28 functions are the controller's (the mapping's target); the
  start tables (F15, F16) and the car set-up (F22, F25) stay here as
  mapped, though only the controller's spawn calls them.
- F3's light loop is a helper (`collect_lights`, the "a slot is free"
  answer); F12 keeps the dispatch with two helpers (`on_map_loaded`,
  `dialog_choice`).
- The per-mode numbers (F8, F11; U5's three) are methods of `DodgemsMode`
  (or of the car) with a last arm answering 0.

## 7. Idioms

- The state's direct stores (`unk70_10 = …`) are `set_kind_state` (5c-1's
  helper); the car's states through U5's `set_car_state`.
- `defer_message(own, −1)`: the argument as 4a passes it (`u32::MAX`).
- Random draws keep their order and count (§6.1): C4 one per light, C5
  two per try.
- K&R calls with a surplus argument (C9's fourth, C21's release) are [D]:
  the callee sees its own parameters only.
- Dialog ids, flags, records by name (N2, N3); `HudItem(0xC3 + i)` as
  `SCORE_COUNTERS[i]`.

## 8. Names (ids N…)

| Id | Item | Name |
|---|---|---|
| N1 | module | `subsystems::minigame::dodgems` (mapping) |
| N2 | `flags` | 0x6AD is main's `ui::intro_text::SHOWING_FLAG` (was the provisional `START_BLOCKED`), `INTRO_SEEN` 0x419 (+ mode), `WON_ONE_RIVAL` 0xA9, `WON_TWO_RIVALS` 0xAA, `WON_THREE_RIVALS` 0xB0, `SECOND_DOOR_OPEN` 0xAC, `THIRD_DOOR_OPEN` 0xAD |
| N3 | `dialogs` (`DialogId` constants, D-W5-84) | `RIVAL_1_TAUNT` 0x10BB, `RIVAL_3_TAUNT` 0x10BC, `RIVAL_2_TAUNT` 0x10BD, `RULES` 0x10FC, `READY` 0x10D3, `READY_MULTIPLAYER` 0x10EB, `WON` [0x10D4, 0x10D5, 0x10D6], `LOST` 0x10D7, `NEW_RECORD` [0x10EC, 0x10EE, 0x10F0], `NO_RECORD` [0x10ED, 0x10EF, 0x10F1], `MULTIPLAYER_WINNER` 0x10D9, `MULTIPLAYER_DRAW` 0x10DA, `TRY_AGAIN` 0xCEB |
| N4 | messages | P1-03's table: `POD_NODE_REACHED` 0x0E (P), 0x30 `DIALOG_CHOICE`, 0x49 `MAP_LOADED` (Q-5c8-10, P1-02) |

## 9. For the specification and the adapter

- The oracle compares block 0 byte for byte: `cars` as marker words (0
  for none), `flashed` as words 0/1, `ready`, the slots and colours as
  bytes, `winner` plus one.
- C3: the game ends only when the timer is at 0 and did not cross 6 s
  this frame; the light rules act per car in range, in car order (§2).
- C14 is reached only with points 1 to 3; the refusal and the down sound
  stay (unreached).
- C17's text index `mode + 0x12` and C22's controller field are the
  wrapped values of their fields as stored.

## 10. Considered and rejected

- **The mapping's const table per mode:** the five per-mode functions
  answer 0 for a mode outside 0 to 3 and two depend on the car; methods
  with a last arm keep that. Rejected as a table.
- **`Vec<ActorHandle>` for the cars (mapping):** the block holds four
  marker words compared by the oracle; `[Option<MarkerId>; 4]`.
- **An enum for the mode:** a four-bit field of the actor (values out of
  the set reach the 0 arms); newtype.

## 11. Open questions

All in `canary_mary_race.md` §11; this unit raises Q-5c8-7, Q-5c8-10 and
Q-5c8-12; the plan check's Q-PC8-3 (order, D-W5-97) concerns it.

## 12. Checks

- K1 (U1): the 28 originals here, the 28 of U5 and the six of U6 cover
  the TU's 62.
- K6: C21's `main_release_pod` receives the car count where 4d's
  parameter is `keep_view`: the porter passes what the callee tests (the
  assembly of `capod_entrypoint_14`; as U3's K5).
- `cargo check` (`workers/p5/g5c8`).
