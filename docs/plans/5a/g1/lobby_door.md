# Plan: `interactables::lobby_door`, `ggm_lobby_door`, `lift_doors`, `battery_door`, `roof_doors`, `main_entrance`, `washer_door`, `weldar_door` (from `ch/factory/lobbydoor.c`, `ch/mine/lobbydoor.c`, `ch/factory/liftdoor.c`, `ch/factory/battery.c` (part), `ch/factory/roofbits.c` (part), `ch/factory/maindoor.c`, `ch/factory/btwmdoor.c`, `ch/bosskogsdoor.c`; decomp `dd255b2`)

> **Decision round 5a (2026-12-19, provisional):** the decisions in the
> section "Decision round 5a" at the end of this plan override its text
> where the two differ (`claude-workspace/wave5/coord/plancheck/DECISIONS_5A_DRAFT.md`).

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

The group's progress note and the group-wide questions are in `door.md`.
This unit: Grunty Industries' doors, and Glitter Gulch Mine's lobby door,
which is a near copy of GI's.

## 1. Summary

Eight modules, sixteen kinds:

| Module | Kinds | On |
|---|---|---|
| `lobby_door`, `ggm_lobby_door` | a door each that opens when a dialog ends and talks when the player comes near | door library, `kit::talk` |
| `lift_doors` | the shaft door, its call switch | door library; the timed switch |
| `battery_door` | the floor's door that follows the battery's flag | door library |
| `roof_doors` | the double door, its switch (which makes the door), the station's switch, the door a cutscene opens | door and switch library |
| `main_entrance` | the big door (own state machine), its two switches, the cutscene's switch | switch library |
| `washer_door` | the door that opens for the washing machine (own state machine) | – |
| `weldar_door` | Weldar's heavy door and the washing-machine switch (own state machines) | – |

**Names (the author, 2026-11-16, Q-5a1-11).** The decompilation calls
the kind `bosskogsdoor` ("Boss Kogs"); in the game the boss of Grunty
Industries is Weldar, so the port names it `weldar_door`, and its
trigger, which only the washing machine pulls and only while the
electromagnet is off, `washing_machine_switch`. The module's doc comment
says so and names the decompilation's file. The mapping's row
(`boss_kogs_door` in `mapping/overlays.toml` and `types_local.toml`)
changes with 5a-1's mapping fragment at the porting.

Shape: R-lib members; the two lobby doors share two functions over
`LobbyDoorParams`; the three kinds with state machines of their own keep
one to three floats in the local block (typed states) and run on the
actor's state number.

**Shared TUs (5-0 §7.2).** `ch/factory/battery.c`: 5a-4 has the larger
part (the battery); this unit plans four functions and uses one of
5a-4's (`func_80800480_chfactorybattery`, the floor's flag by the map),
as `battery::floor_flag` (§5, demand); no variable or table is shared
(Q-5a1-8 for the fifth function the mapping lists).
`ch/factory/roofbits.c`: this unit has the larger part (11 of 21
functions); the two parts share **nothing**: the breakables' tables
(`D_80800920` to `D_808009FC`) are 5a-3's, `D_80800A98` (T12) is this
unit's.

## 2. Contract (ids C…)

"L:" a library call run for real. `start_dialog` is `kit::talk`'s
`subaddiedialog_entrypoint_11`, `approach` its entry point 7.

| Id | Original | Reads / writes | Calls, in order | Stop points | Raw, wraps | Domain; adapter; not observable |
|---|---|---|---|---|---|---|
| C1 | `func_8080000C_chfactorylobbydoor`, `func_8080000C_chminelobbydoor` (first updates; alike up to a jiggy and a preset) | w state | `map_entrance() == 1`: `is_spawned(jiggy)` (P1-24: the name as 5a-5 reads `func_800D0A9C`); if set `starting_transformation()`; not set or not Banjo-Kazooie → `start_animation(door::CLOSED)`. L: `make_sliding(0, quarter turn, literal, STAYS_ACTIVE, none)`; exists: L: `set_move_time`, L: `use_sound_preset` | none (literals) | – | the kind starts in `door::OPEN` (its descriptor's first state): the builder then answers `Open` |
| C2 | `func_808000A8_chfactorylobbydoor`, `func_808000A8_chminelobbydoor` (updates) | – | the kind's talk (C3 or C4), L: `update` | – | – | – |
| C3 | `func_808000D0_chfactorylobbydoor` | r the announcement's record | `approach(actor, position, record)`; if it started a dialog: `tannoy::announce` (5d-1) | none | – | [D] no `return` |
| C4 | `func_808000D0_chminelobbydoor` | r/w the hint's record (its two texts) | `ability_learned(first)`, `ability_learned(second)`; the first alone: two texts; both: one text twice; else unchanged; `approach` | none | – | O8: the record is the overlay's (a static): the texts stay written |
| C5 | `func_80800108_chfactorylobbydoor`, `func_8080018C_chminelobbydoor` (message hooks; alike up to the text) | – | `DIALOG_ENDED`: the argument's high half is the opening text → `send_message(self, OPEN, 0)`; reply 1 either way. Else L: `on_message` | none | the high 16 bits of the argument, signed | arguments with the text in the high half, in the low half, neither |
| C6 | `func_80800018_chfactoryliftdoor` (first update) | r variant | L: `make_sliding(0, quarter turn, literal, DELETE_WHEN_OPEN, lift_flag(variant))`; exists: L: `set_move_time`, `use_sound_preset`; always `set_draw_layer(0)` | none | the flag is the variant plus a literal | variants 0 to 511 |
| C7 | `func_8080008C_chfactoryliftdoor` (the call switch's first update) | r variant | `switch::bind_timed(lift_flag)`, `set_ignored_hit_sources`, `probe_floor_ahead`, `progress_flag(flag)` → `set_collidable` (off) | none | – | – |
| C8 | `func_808000F0_chfactoryliftdoor` (its message hook) | – | `OPEN`: `send_to_actor_id(the lift doors, OPEN, 0)`, `set_collidable` (off); reply 1. Else 0 | none | – | N: the target id is the shaft door's own kind (its descriptor's id), not a lift |
| C9 | `func_8080150C_chfactorybattery` (first update) | w behaviour bits 30, 29 | `current_map`; floor 1: `set_model`, `floor_flag`, L: `make_pitch(…, floor's flag)`, L: `set_event`; floors 2 to 4: `scaled_model_height`, `floor_flag`, L: `make_sliding`, L: `set_event`; then L: `use_sound_preset`, `set_move_time`, `set_open_delay`; `floor_flag`, `progress_flag` → both bits | the builders' | – | maps: the four floors; on any other map the original has no block and writes through a null handle: panic (Q-5-9's form) |
| C10 | `func_80801728_chfactorybattery` (update) | r/w the two bits | `progress_flag(hint said)`; `noticeable_player_within_circle(position, literal)`; `floor_flag`, `progress_flag`; all three "no, yes, no": `set_progress_flag`, `start_dialog(hint)`, bit 30. Then `!bit 29`: `floor_flag`, `progress_flag` → `start_dialog(thanks)`, bit 29. L: `update` | none | – | `floor_flag` asks the map at every call (three times a frame): not cached |
| C11 | `func_80801804_chfactorybattery` (message hook) | – | `ACTIVATED`: `current_map`, floor 1 → `set_model`; always L: `on_message` | none | – | – |
| C12 | `func_80800624_chfactoryroofbits` (double door, first update) | r yaw | `scaled_model_height`; L: `make_sliding(yaw, quarter turn, height, six options, the door's flag)`; L: `set_move_time`, `set_open_delay`, `use_sound_preset`, `set_event(0)`, `set_event_flag(0)`, `set_event(1)`, `set_event_flag(1)` | the builder's | – | the builder's answer is not tested |
| C13 | `func_808006E8_chfactoryroofbits`, `func_808007B8_chfactoryroofbits` (switch first updates) | – | L: `bind_flag`; the station's: L: `deactivate_when_pressed` | none | – | – |
| C14 | `func_80800708_chfactoryroofbits` (double door's switch, message hook) | r `double_door_place` | the deferred message: `spawn_at_point(the double door, place, literal yaw)`; `ACTIVATED`: `kit::find`'s first of the door's id: none → `defer_message(0)`; always L: `switch::on_message` | none | – | A: the spawn's stub hands out an actor |
| C15 | `func_808007E4_chfactoryroofbits` (station switch, message hook) | – | `OPEN`: `start_cutscene(the station's map, cutscene)`; always L: `switch::on_message` | none | – | [D] no `return`: the library's reply |
| C16 | `func_80800840_chfactoryroofbits` (cutscene door, first update) | – | L: `make_yaw(quarter turn, SHOT_ONCE, the door's flag)`, `set_move_time`, `set_open_delay`, `use_sound_preset` | the builder's | – | – |
| C17 | `func_80800890_chfactoryroofbits` (its message hook) | – | `MAP_LOADED`: the argument is the door's cutscene → `main_enter_pod_with_node_camera`, L: `on_message(OPEN, 0)`'s reply; else 0. Other messages: L: `on_message` | none | – | – |
| C18 | `func_80800000_chfactorymaindoor` (first update) | w height, timer, `closed_height` | `progress_flag(entrance open)`: `start_animation(MAIN_OPEN)`, `scaled_model_height`, the raised height; else the timer. Then `closed_height` = the height (the raised one for an open door) | none | – | – |
| C19 | `func_80800078_chfactorymaindoor` (update) | r/w timer, height | `MAIN_CLOSED`: `progress_flag(first)`, `progress_flag(second)` (the second only if the first): `replace_return_point`, `start_animation(MAIN_RISING)`, `main_enter_pod_with_node_camera(marker, marker, …)`. `MAIN_RISING`: `step_timer_or_expire`; ran out: `start_animation(MAIN_OPEN)`, `play_one_shot`, `stop_loop_sound`, `scaled_model_height`, the height; else `update_loop_sound`, `scaled_model_height`, `remap_clamped`, the height. `MAIN_OPEN`: `set_progress_flag`, `set_active(false)` | none | – | states 0 to 63; the timer at 0 and its start value |
| C20 | `func_808001F0_chfactorymaindoor` (message hook) | w timer, state | `MAP_LOADED` with the door's cutscene: `start_animation(MAIN_RISING)`, the timer from a remap of a literal, the shot; 1; else 0. `ACTIVATED`: `current_map` is the inside map and the state `MAIN_RISING`: the same with other literals; reply 1. `SHOT_END`: argument is the first shot and `current_map` the inside map → `start_cutscene`; reply 3. Else 0 | none | – | – |
| C21 | `func_80800344_chfactorymaindoor` (the two switches' first update) | r variant | L: `bind_flag`, L: `set_pressers`, one pair of literals per variant | none | – | – |
| C22 | `func_808003A8_chfactorymaindoor` (their message hook) | r variant, `Marker::animation` (+0x16) | `ACTIVATED` for one variant: `set_model`; always L: `switch::on_message` | none | – | – |
| C23 | `func_8080041C_chfactorymaindoor`, `func_8080043C_chfactorymaindoor` (the cutscene's switch) | – | L: `switch::bind_pounded(flag)`. Message hook: `OPEN` → `start_cutscene`; always L: `switch::on_message_pounded` | none | – | [D] no `return` |
| C24 | `func_80800000_chfactorybtwmdoor` (first update) | w `closed_height`, timer | the height; `player_in_territory`, `main_player`, `has_transformation_in(washer)` (the last two only inside) → the timer at its open or its closed end | none | – | [D] the first callee gets the actor through the unchanged register |
| C25 | `func_80800068_chfactorybtwmdoor` (update) | r/w `look_timer`, timer, behaviour bits 30, 29; w height | §7 | none | – | the exact comparisons of the timer with its two ends; `look_timer`'s band |
| C26 | `func_80800000_chbosskogsdoor` (first update) | r variant; w timer, `closed_height` | `progress_flag(door open)`: the timer = the variant / 10, `start_animation(WELDAR_DOOR_OPEN)`; else 0 | none | – | variant 0: the remap of C27 has an empty range (the original's result stays, R-4.5a) |
| C27 | `func_80800090_chbosskogsdoor` (update) | r/w `start_delay`, `spark_point`, timer; w height | §7; last in every state: `scaled_model_height`, `remap_clamped`, the height | none | – | states 0 to 63; the spark point at and beside each limit |
| C28 | `func_80800458_chbosskogsdoor` (message hook) | w state, `spark_point`, `start_delay` | `MAP_LOADED` with the door's cutscene: `main_enter_pod_with_node_camera`, `start_animation(WELDAR_DOOR_WAITING)`, the point (three literals), the delay; 1. Else 0 | none | – | – |
| C29 | `func_808004F4_chbosskogsdoor` (switch, first update) | w behaviour bit 30 | `progress_flag(door open)`: `play_animation(SWITCH_DONE)`, the bit; else `play_animation(SWITCH_IDLE)` | none | – | `play_animation` draws random numbers for some table rows (4a group 1's C14) |
| C30 | `func_80800544_chbosskogsdoor` (switch, update) | r lifecycle bit 20; r/w `dust_height`, timer | `SWITCH_IDLE`: touched → `play_animation(SWITCH_PULLED)`, `play_one_shot`, the dust at 0; else `set_active(false)`. `SWITCH_PULLED`: `has_passed(a)` → sound; else `has_passed(b)` → sound, `ParticleWorld::create_from_script`; `animation::timer` above b: a point from literals and `dust_height`, `frame_delta`, the height's step, `ParticleWorld::create_from_script`; `is_stopped` → the timer, `play_animation(SWITCH_HOLDING)`. Others: nothing | none | – | the animation timer at both marks |
| C31 | `func_80800714_chbosskogsdoor` (switch, message hook) | r/w bits 20, 30 | `STOOD_ON_TALK`: `main_player`, `has_transformation_in(washer)`: yes: `progress_flag(MAGNET_OFF)` and `SWITCH_IDLE` → the bit 20, `set_active(true)`, `main_enter_pod_with_node_camera`; no: `!bit 30` → `start_dialog`, the bit; reply 1. `ACTIVATED`: `play_animation(current state)`, `pose_vertices_now`; 1. `SHOT_END`: the switch's shot → `main_release_pod`, `play_animation(SWITCH_DONE)`, `start_cutscene`; reply 4; another shot 3. Else 0 | none | – | – |
| C32 | the sixteen getters: `chfactorylobbydoor_entrypoint_0`, `chminelobbydoor_entrypoint_0`, `chfactoryliftdoor_entrypoint_0`, `chfactoryliftdoor_entrypoint_1`, `chfactorybattery_entrypoint_2`, `chfactoryroofbits_entrypoint_2`, `chfactoryroofbits_entrypoint_3`, `chfactoryroofbits_entrypoint_4`, `chfactoryroofbits_entrypoint_5`, `chfactorymaindoor_entrypoint_0`, `chfactorymaindoor_entrypoint_1`, `chfactorymaindoor_entrypoint_2`, `chfactorybtwmdoor_entrypoint_0`, `chbosskogsdoor_entrypoint_0`, `chbosskogsdoor_entrypoint_1` (fifteen), and `chfactorybattery_entrypoint_1` (Q-5a1-8: 5a-4's) | – | – | – | – | unit tests |

No exception to O6 or O7; no stop point of the unit's own. O8: C4.

## 3. State (ids T…)

| Original | Class | Becomes |
|---|---|---|
| `D_808001A8_chfactorylobbydoor`; the static `D_80800238_chminelobbydoor` | initialised data; the second is written by the code | `LobbyDoorContent::announcement`, `GgmLobbyDoorContent::hint` (T3, T4): the record is a row of `kit::talk`'s approach dialogs (4a group 3's `ApproachDialog`) kept in the content state; the hint's two texts are state whose start values the loader sets (5-0 §3.7) |
| behaviour bits 30, 29 of the battery door, the washer door; bit 30 and lifecycle bit 20 of the washing-machine switch | game state | views per kind (Q-5a1-5): `hint_said` / `thanks_said`; `washer_line_said` / `other_line_said`; `line_said`, `touched` |
| the main door's, washer door's, Weldar's door's, the washing-machine switch's local words | game state | `MainDoor`, `WasherDoor`, `WeldarDoor`, `WashingMachineSwitch` (T15, T18, T21, T22) |
| `D_80800A98_chfactoryroofbits` | initialised data | `RoofDoorsData::double_door_place` (T12) |
| the sound and particle scripts of `maindoor`, `btwmdoor`, `bosskogsdoor`; the washing-machine switch's animation table | initialised data | `MainEntranceData`, `WasherDoorData`, `WeldarDoorData` (O14); the animation table is the descriptor's (`KindData`) |
| flags, texts, maps, cutscenes, shots, times, Weldar's door's stage limits and points | code | module constants |

## 4. Types (ids T…)

Compiled in `workers/p5/g5a1/src/gi_doors.rs` (T1 to T23 there). Notes:

- **T2 `LobbyDoorTalk`** is this plan's stand-in for "an `ApproachDialog`
  in the content state"; the porter uses 4a group 3's type directly
  (`pub announcement: ApproachDialog`, `pub hint: ApproachDialog`) and
  the stand-in is not ported. `kit::talk::approach` takes `&ApproachDialog`
  beside the world: the record is copied out, passed, and for C4 stored
  back with its texts (4a §4.6's pattern; O8).
- **T5 `LobbyDoorParams { jiggy: CollectibleRef, sound_preset: usize,
  opening_text: TextId }`**, a `const` per door (R-param for the two
  functions the doors share; the rest of each door is its own).
- **T8 `lift_flag(variant: u16) -> GameFlag`**: the variant plus a
  literal (the mapping's "should become a table": it is arithmetic in the
  original and stays so).
- **T15 `MainDoor { closed_height: f32 }`** (+0x1C); **T18 `WasherDoor {
  look_timer: f32 (+0x0C), closed_height: f32 (+0x1C) }`**; **T21
  `WeldarDoor { spark_point: Vec3 (+0x00), start_delay: f32 (+0x14),
  closed_height: f32 (+0x1C) }`**; **T22 `WashingMachineSwitch { dust_height: f32
  (+0x10) }`**. All `KindState`, `Default` zero. The actor's timer is
  each door's open amount in seconds (said in the type's doc).
- State constants per kind (K2): `MAIN_*` (3), `WASHER_*` (3), `WELDAR_DOOR_*`
  (9), `SWITCH_*` (4).
- Switch hosts: `Switch` itself (Q-5a1-7).

Constants for the id spaces: `GameFlag`: the lift flags' base, the
battery hint's flag, the double door's three, `STATION_UNLOCKED_GI`
(`station_doors.md`), the cutscene door's, `PHYSICAL_GI_MAIN_ENTRANCE_OPEN`
and its two switches', the cutscene switch's, Weldar's door's two;
`actor_ids::LIFT_DOOR`, `ROOF_DOUBLE_DOOR`; `MapId`s of GI's inside, its
station, its outside, the basement; 4c's `TransformationMask` constant of
the washing machine (the mask the two kinds pass; Q of the mapping:
confirmed only by 4c's table); `AbilityId` constants of the two moves;
`Message::STOOD_ON_TALK` (0x91; on main, 4d's name after the sender;
was `PLAYER_ON`; 5a-2's switch library handles it too), `AFTER_LOOP` (0x3D, 4a group 2's deferred message),
`DIALOG_ENDED` exists.

## 5. Functions (ids F…)

| Id | Original | Rust item (module) | Kind | Contract |
|---|---|---|---|---|
| F1 | – | `pub fn lobby_first_update(world, actor, params: &LobbyDoorParams)`, `pub fn lobby_on_message(world, actor, message, argument, params) -> i32` (`lobby_door`) | the shared functions (R-param for these two) | C1, C5 |
| F2–F5 | `func_8080000C`, `func_808000A8`, `func_808000D0`, `func_80800108` of `chfactorylobbydoor` | `fn lobby_door_first_update`, `lobby_door_update`, `lobby_door_announce`, `lobby_door_on_message` | ported (first and last: thin, over F1) | C1–C3, C5 |
| F6–F9 | `func_8080000C`, `func_808000A8`, `func_808000D0`, `func_8080018C` of `chminelobbydoor` | `fn ggm_lobby_door_first_update`, `…_update`, `…_hint`, `…_on_message` (`ggm_lobby_door`) | ported (over F1) | C1, C2, C4, C5 |
| F10–F12 | `func_80800018`, `func_8080008C`, `func_808000F0` of `chfactoryliftdoor` | `fn lift_door_first_update`, `lift_call_switch_first_update`, `lift_call_switch_on_message` (`lift_doors`) | ported | C6–C8 |
| F13–F15 | `func_8080150C`, `func_80801728`, `func_80801804` of `chfactorybattery` | `fn battery_door_first_update`, `…_update`, `…_on_message` (`battery_door`) | ported | C9–C11 |
| F16–F22 | the seven functions of C12 to C17 | `fn double_door_first_update`, `double_door_switch_first_update`, `double_door_switch_on_message`, `station_switch_first_update`, `station_switch_on_message`, `cutscene_door_first_update`, `cutscene_door_on_message` (`roof_doors`) | ported | C12–C17 |
| F23–F29 | the seven functions of C18 to C23 | `fn main_door_first_update`, `main_door_update`, `main_door_on_message`, `entrance_switch_first_update`, `entrance_switch_on_message`, `cutscene_switch_first_update`, `cutscene_switch_on_message` (`main_entrance`) | ported | C18–C23 |
| F30, F31 | `func_80800000`, `func_80800068` of `chfactorybtwmdoor` | `fn washer_door_first_update`, `washer_door_update` with F31a `fn washer_finish_slide(world, actor)` (`washer_door`) | ported; the helper is the block both slide states end with (preferred) | C24, C25 |
| F32–F34 | `func_80800000`, `func_80800090`, `func_80800458` of `chbosskogsdoor` | `fn weldar_door_first_update`, `weldar_door_update` with F33a `fn advance_spark_point(world, actor, axis: Axis, limit: f32, next: AnimationIndex)`, `weldar_door_on_message` (`weldar_door`) | ported; the helper is the block three stages repeat (O7: loop sound, step, limit and state, particles) | C26–C28 |
| F35–F37 | `func_808004F4`, `func_80800544`, `func_80800714` | `fn washing_machine_switch_first_update`, `washing_machine_switch_update`, `washing_machine_switch_on_message` | ported | C29–C31 |
| F38–F52 | the fifteen getters of C32 | K2's pair per kind: `lobby_door_`, `ggm_lobby_door_`, `lift_door_`, `lift_call_switch_`, `battery_door_`, `double_door_`, `double_door_switch_`, `station_switch_`, `cutscene_door_`, `main_door_`, `entrance_switch_`, `cutscene_switch_`, `washer_door_`, `weldar_door_`, `washing_machine_switch_` | ported | C32 |
| – | `chfactorybattery_entrypoint_1` | – | deferred to 5a-4 (Q-5a1-8) | – |

52 originals of the mapping: 51 ported, 1 deferred to 5a-4's unit.

Descriptor slots, from the C: lobby doors: their update and message
hook; lift door, double door: the library's two; battery door, cutscene
door: the library's update (battery: its own), their message hook; lift
call switch: update `switch::update_timed`, handlers `chswitch_entrypoint_0`'s
table (Q-5-6); double-door and station switch, entrance switches:
`switch::update`; cutscene switch: `switch::update_pounded`; main door,
washer door (no message hook), Weldar's door and the washing-machine switch: their own.

**Demand:** 5a-4: `pub fn battery::floor_flag<W: ManagerWorld>(world:
&mut W) -> Option<GameFlag>` (`func_80800480_chfactorybattery`: the flag
of the floor's map, `None` on any other map (P2-12, O4; the C's flag 0);
it asks the map at every call). 5d-1: `tannoy::announce(world)` (5-0's
F3) with the bundle `TannoyWorld = SoundWorld + CutsceneWorld` (P1-07);
this unit's bundle names `TannoyWorld`. 4c: `LifecycleWorld::starting_transformation`
(on main; `func_8009E958`, `PlayerHandover::transformation`),
`TransitWorld::replace_return_point(old: ReturnPoint, new: ReturnPoint) -> bool`
(on main; `func_8009EC88`, four literals: two `ReturnPoint`s), the washing machine's mask. 5a-5:
`is_spawned` (`func_800D0A9C`, P1-24; was `is_collected`). 4b: `map_entrance` (`func_800EA090`). The kit:
`approach`, `start_dialog` (4a group 3's `kit::talk`), `noticeable_player_within_circle`,
`player_in_territory`, `kit::find`'s entry point 2, `defer_message`,
`spawn_at_point`, `set_ignored_hit_sources`, `probe_floor_ahead`,
`pose_vertices_now`, the animation's `has_passed`, `is_stopped`, `timer`
as 4a names them. `bt_core::time::count_up_to_limit` direct.

## 6. The cut

One file per module (eight). Long functions: `weldar_door_update` (75
lines of C) with F33a; `washer_door_update` (60) with F31a;
`main_door_update` and `main_door_on_message` are `match`es with short
arms. `roofbits.c`'s other ten functions are 5a-3's file
(`roof_breakables`).

## 7. Idioms

- **`washer_door_update`.** `WASHER_RESTING`: only when `look_timer`
  runs out (it is then set again): the player in the territory **and**
  the door not fully open → for the washing machine: its line once (with
  the announcement), the start sound, `WASHER_OPENING`; for another
  form: the other line once. Otherwise, the player outside **or** not
  the washing machine, **and** the door not fully closed: the start
  sound, `WASHER_CLOSING`. The second test asks the territory and the
  transformation again (the calls repeat, in the original's order).
  `WASHER_OPENING` counts the timer up to its end, `WASHER_CLOSING`
  down to zero; both end with F31a. The height follows the timer in
  every state. "Fully open" and "fully closed" are exact comparisons of
  the timer with its two ends.
- **`weldar_door_update`.** `WELDAR_DOOR_WAITING`: the delay, then the flag is
  set at once. Three stages move the spark point along one axis up to a
  limit (F33a); the fourth moves it down, and at its limit plays a sound
  and stops the loop, with four particles instead of one;
  `WELDAR_DOOR_RISING` counts the timer up to the variant's tenth;
  `WELDAR_DOOR_OPEN` keeps the actor inactive. The height's store runs in every
  state, also the ones without an arm.
- **The battery door on a map outside the four floors** is outside the
  domain (C9): `block_mut` panics where the original writes through a
  null handle.
- **`lift_call_switch_on_message`** answers 0 for every other message:
  it does not forward to the switch library.
- **`cutscene_door_on_message`** sends `OPEN` by calling the library's
  hook directly, not by a message.

## 8. Names (ids N…)

| Original | Name |
|---|---|
| `btwmdoor` | the **washer door** (the mapping's reading) |
| `bosskogsdoor`'s two kinds | **Weldar's door** and the **washing-machine switch** (the author's names, Q-5a1-11; the decompilation says "Boss Kogs": the kind the player in one form stands on to start the opening; the code does not say what it is) |
| its `actorData[0..3]`, `[5]`, `[7]`; the switch's `[4]` | `spark_point`, `start_delay`, `closed_height`; `dust_height` |
| `liftdoor`'s second kind | the **call switch** |
| roofbits' kinds 3 to 6 | the **double door**, its **switch**, the **station switch**, the **cutscene door** |
| maindoor's kinds | the **main door**, the **entrance switches**, the **cutscene switch** |
| message 0x91 | `STOOD_ON_TALK` (main's name) |

## 9. For the specification and the adapter

- **Library members:** the door's block by the library's model; stubs
  with `"random_bool"`: `is_spawned`, `progress_flag`,
  `ability_learned`, `has_transformation_in`, `player_in_territory`,
  `noticeable_player_within_circle`; drawn values: `map_entrance` (0, 1,
  2), `starting_transformation` (0, 1, 2), `current_map` (the four
  floors for C9 to C11; any for C20), `scaled_model_height`.
- **The hint's record (C4):** the content state before and after; the
  four combinations of the two abilities; the record's other words
  unchanged.
- **Own state machines:** the local floats ↔ their offsets; states 0 to
  63; timers at their ends (the washer door: 0, 3 and both neighbours;
  Weldar's door: 0, the variant's tenth); the bits 30, 29 and 20 both
  ways; variants 0, 1, 10, 511.
- **Weldar's door:** `spark_point` at each stage's limit and one step
  before it (`frame_delta` fixed in a specification file of its own).
- **The spawn of the double door** (C14): the stub's actor is not used
  further.
- **Domain evidence (Q-5a1-14):** C9's four floor maps hold if the
  placement check (§11) finds the battery door only there.
- **Unit tests only:** the descriptors' slots; `lift_flag`; the
  `LobbyDoorParams` constants name different jiggies.

## 10. Considered and rejected

- **One module for both lobby doors:** the mapping has two targets and
  their talk functions differ; two functions are shared (F1).
- **A table for the lift flags, a table of the battery door's four
  floors:** literals of a `switch` in the code; C9's arms differ in
  calls, not only in values.
- **`bool` fields in the local block for "line said":** the original
  keeps them in the actor's behaviour bits (R-block's spirit: no second
  home); views.
- **Weldar's door's stages as a keyframe list** (the mapping's note):
  the fourth stage differs in code; three of five share F33a.
- **Caching `floor_flag` in C10:** each call asks the map (a stub call
  the oracle counts).

## 11. Open questions

- Q-5a1-5 (the bits), Q-5a1-6 (the timed and the pounded switch's
  names), Q-5a1-8 (`chfactorybattery_entrypoint_1`), Q-5a1-11 (answered: Weldar, the washing-machine switch), Q-5a1-12 apply.
- **Q-5a1-14 (O5).** The battery door's domain is narrowed to the four
  floor maps (C9). Recommended: accept (the kind is placed nowhere
  else; the original has no defined behaviour there).
  **Answered (2026-11-16, W4_W5 §E and §E2):** accepted; the evidence is
  the placement on the maps, checked at 5a-1's plan check: a ROM test
  (ignored without `BT_ROM`) walks every map's set-up asset through
  `bt_assets::level::stream` and prints, for the battery door, the
  temple's boss door and the round doors, only the maps and variants
  found (counts, no bytes); the check also searches the C for code
  spawns of the three kinds' ids (a computed variant widens the domain).
  C9's panic outside the four maps stays.

## 12. Checks

- [x] All 52 functions read in full (and the rest of the two shared TUs);
      each appears once in §5.
- [x] Contract complete; stop points and wraps filled.
- [x] Thresholds: §9.
- [x] Tables and scripts: O14; the talk records: O8.
- [x] Flags and sentinels: the bit views (Q-5a1-5), no integer flag
      field.
- [x] No `&mut` output.
- [x] No duplicate type (grep for `LobbyDoor`, `MainDoor`, `Washer`,
      `Weldar`, `WashingMachine`); `LobbyDoorTalk` is a stand-in for 4a's `ApproachDialog`.
- [x] Long functions cut; no signature over seven parameters.
- [x] Repeated blocks: F1, F31a, F33a.
- [x] Names: Weldar's door and the washing-machine switch named by the
      author (Q-5a1-11).
- [x] Data as ROM content; no values. No bodies, no quoted C.
- [x] The declarations compile (`src/gi_doors.rs`).
- [ ] Not checked: 4a group 3's `ApproachDialog` field by field against
      the two records (the two texts are its `first_dialog` and
      `repeat_dialog` by its plan's offsets); 5a-4's reading of
      `battery.c`; the washing machine's mask in 4c's table.

## Decision round 5a (2026-12-19, provisional)

Decided provisionally by the coordinator (the author's rule of 2026-12-19); rows in `claude-workspace/wave5/coord/plancheck/DECISIONS_5A_DRAFT.md`. Where this section and the text above differ, this section holds.

- **Order (D-W5-33).** Before this unit: door, targitzan_temple (the placement test), 5a-2 U1 (timed and pounded switches), 5a-4 U1 (`battery::floor_flag`), 5a-5 `collectibles` (`is_spawned`), PS-0 (mapping), PS-2.
- **Tannoy (D-W5-20).** `tannoy::announce` comes with PS-2 (pulled forward from 5d-1); called directly, bound `TannoyWorld`. This unit no longer waits for 5d-1.
- **Placement (D-W5-17).** Q-5a1-14's evidence is the ROM placement test `targitzan_temple`'s unit writes; C9's domain follows its counts.
- **Mapping (D-W5-31).** PS-0 renames `boss_kogs_door` to `weldar_door` and moves the battery's getter to `battery` before this unit.
- **Flag names (D-W5-8, D-W5-9).** PS-1 (a pre-step before the group units) adds the neutral accessors by storage: lifecycle bit 20 `LifecycleFlags::kind_latch`, bit 19 `kind_latch_2` (main's `ambient_alternate` and `loop_volume_raised` become the effects kinds' private views), bit 24 `lifecycle_bit_24`, bits 28..27 the setter `set_controller`; ids bits 8..0 `ActorIds::kind_value` (no longer K0c's); presentation bits 23..20 `PresentationFlags::kind_index`, bit 2 `presentation_bit_2`; behaviour bit 29 `BehaviourFlags::kind_behaviour_bit_29`; the marker word +0x28 bits 12 and 13 `marker_bit_12`, `marker_bit_13`; the marker +0x18 bits 20..17 `contact_kind` (each with its setter). Where this plan calls one of them "not on main", "missing", "W-3" or "K0c adds it", PS-1 holds; each kind wraps the accessor in its private view by meaning. Bits main names after a framework decider keep main's name (territory 17 `cutscene_only`, behaviour 30 `talk_latched`, lifecycle 16 `visible`); the kind's view wraps them.
- **Message 0x0B (D-W5-10).** `Message::SHOT_END`, added by PS-1 (with `pod.rs`'s literal and `heal.rs`'s local `CANCEL` pointed at it). Where this plan says it is not in the catalogue, PS-1 holds.
- **Shared up-calls (D-W5-19).** PS-2 adds to the owner traits, with the stubs of every implementor: `SoundWorld::{set_default_sound, set_default_volume, set_default_pitch, play_sound_list, play_sound_with_pitch_and_volume, play_packed_sound, play_packed_positional_sound, play_sound_script, play_positional_sound_muffled, play_positional_sound_muffled_underwater, set_source_position, set_source_audible_range, stop_source}`, `ModelRenderWorld::{set_extra_scale, set_fade_color}`, `ViewWorld::{current_view_rotation, current_view_sees_sphere}`, `SessionWorld::unlock_frontend_entry`, and 5d-1's `tannoy::announce` with `TannoyWorld` (D-W5-20). Where this plan calls one of them missing, plans an R-up for it in this unit, or names it as if it were on main, PS-2 holds and this unit uses PS-2's name.
