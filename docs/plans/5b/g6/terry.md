# Plan: `actors::bosses::terry` (from `ch/dino/boss.c`, decomp `dd255b2`; Terry the Terrydactyl)

> **Plan check 5b-6 (2026-12-22):** heading, C13–C18/F13–F18 written out, the contract's callee names, §3's health, §5's bound and §6.1's handlers aligned with main 7459abb; every change old → new in `wave5/coord/plancheck/PC_5b-6.md` §4. `PARTY_DEFEATED` is M2.

> **Erratum (2026-12-20, oracle shape):** where this plan bounds hooks or a family by a bundle of wave-4 traits, the bound is a narrow `<Family>Services` trait instead, and the bundle is the list of what the code reaches. See 5-0 §3.5, "Amendment (2026-12-20)".

Read with `dragon_brothers.md` §0.

## 1. Summary

Terry (0x36F) in her nest. She waits until Banjo (transformation mask
1) comes near, talks (the eggs returned: flag 0x175's four bits), roars,
then fights: she flies an **orbit** over a route of up to 20 points
(props of id 0x154, flown in a shuffled order), spits **volleys** of goo
balls (0x398) at the player's predicted position, and lands on her
**home** where the player can strike her (`STRUCK` three times in S 10
→ S 22). Health is the actor byte +0x5E (30), on the HUD (item 0xC8);
`SHOT` at the end gives S 23 (the defeat: flag 0xE5, the lines, music
off). The camera: four modes (free, orbit, far orbit, fixed) set for
every player in the party, a blend between poses, and the cutscene's
letterbox. The nest's doors (0x461, 0x469) get `OPEN` / `CLOSE`.

## 2. Contract (ids C…)

| Id | Original; callers | Reads / writes | Calls, in order | Stops, draws | Domain; adapter |
|---|---|---|---|---|---|
| C1 | `chdinoboss_entrypoint_0` | – | – | – | the descriptor (§6.1) |
| C2 | `func_80800018`; first update | block, scale, home, health, handlers | block 0; scale; home := position; flag 1 cleared; `set_ignored_hit_sources`; handlers off (`handlers::set_handlers_enabled`); the director's test (`director::ending_cutscene_runs`); `play_animation`; replay or flags (0xE5, 0x172) → C31 + talk + C8, or health and C30 (S 1); intro text (`show_map_intro_text`); the route (`props_with_id` 0x154, the count) and the home's yaw | – | replay on and off; each flag |
| C3 | `func_80800220`; update | many | §6.2 | C24's | each S 1..26, `_ => {}` |
| C4 | `func_80800C50`; message hook | – | `STRUCK` → C6; `SHOT` → C7; `SHOT_END` 11 → C32, cutscene 0x33 in map 0x112 (reply 4); 40 → C31 (1, 0x30), line 0x17B3, S 3 (4); others 3; `DIALOG_ENDED` → C9; `terry::messages::TALK_REQUEST` (0x31, Terry's module constant, P1-03) → C31 (0x1B), line 0x17DF; `AFTER_LOOP` → C19; `PLAYER_DIED` (replay) → line 0xCEB; `PARTY_DEFEATED` (M2) → music 0 (`set_theme_phase`), S 25 | – | each; default 0 |
| C5 | `func_80800E2C`; C2, C9 | – | `ProgressWorld::progress_counter(0x175, 4)` (`func_800DA564`); the set bits counted | – | 0..4 |
| C6 | `func_80800E88`; C4 | `hits` | flag 0xE5 clear and S 10: hits + 1; 3 → handlers off; S ≠ 22 → S 22 | – | the argument unread (O5) |
| C7 | `func_80800F28`; C4 | – | flag 0xE5 clear → S 23, C31 (0x2A, 0x438) | – | [D] `s32` without `return` (O6: none); argument unread (O5) |
| C8 | `func_80800F70`; many | many | §6.3 | – | each S of §6.3 |
| C9 | `func_80801408`; C4 | – | by text: 0x17B3, 0x1801 → S; 0x17B4, 0x17B5, 0x17FC, 0x17B6, 0x17B7 → the jiggy (`spawn_collectible`), shots, the front end (`SessionWorld::restart_replay_entry`); 0x120B, 0x17DF; 0xCEB → the replay's exit (`leave_replay_entry`) | – | each text and one other |
| C10 | `func_808015AC`; C8 (S 6) | orbit | the bone point's angles and distance (`angle::pitch_and_yaw_between_points`, wraps) | – | – |
| C11 | `func_80801660`; many | `TerryLocal` | the orbit's centre from the offsets (`set_direction`) | – | – |
| C12 | `func_808016C0`; update | – | sounds by the animation's time; the shake (`start_shake`) and rumble (`request_constant`) at the landing | – | – |
| C13–C18 | `func_808017A0`, `func_808017D0`, `func_80801800`, `func_80801830`, `func_80801860`, `func_808018D0`; update | – | one or two `kit::audio` one-shots each (`play_one_shot_at`, `play_one_shot_at_any`) | – | – |
| C19 | `func_80801900`; C4 | – | not when lifecycle bit 20 or S out of the volley: C20; the bone point (`kit::skeleton::model_point`); the ball spawned (`spawn_at_point`; the C writes through the result unchecked: `None` panics "terry: goo ball spawn failed", a guard never hit, P1-11 as for Q-5b2-12, §9), random scale, velocity towards C20's point (`set_length`) | **Draws** one | – |
| C20 | `func_80801A44`; C19 | – | the predicted position of the main player (`predicted_position`, the actor's `+0x14` time), the ray down (`segment_hit`) or the player's position | – | O6: result |
| C21 | `func_80801AE4`; C8 (S 11) | `order` | the route's order shuffled (`next_int_in`), skipping the point nearest the player | **Draws** per point | counts 0..6 |
| C22 | `func_80801C28`; C3, C8 | – | the volley size by health bands (the code's thresholds) | – | each band |
| C23 | `func_80801C84`; C12 | – | health / 30 remapped | – | – |
| C24 | `func_80801CDC`; many | – | `ui::show_counter(HudItem 0xC8, health, 0)` | – | – |
| C25 | `func_80801D08`; update | `target_yaw` | mode 0 home, 1 route point, 2 player: `yaw_towards`, then `turn_yaw` | – | modes 0..2 |
| C26 | `func_80801DC8`; update | local | by camera mode 0..3: the orbit point around the main player (`main_player::player_position`, `set_direction`, `rotate_y`, `add_assign`), C29 | – | each mode |
| C27 | `func_80801E90`; C28 | – | the main player's camera pose (`player_control::player_camera`, `controller::camera_pose`) | – | O6: the two out-parameters are the result |
| C28 | `func_80801ECC`; C26, C29 | – | for each of the 8 slots present (`is_present`): `controller::set_camera_pose` of `player_camera(slot)` | – | slots 0..7 |
| C29 | `func_80801F44`; C30 | – | for each of the 8 slots present: `controller::set_mode` of `player_camera(slot)` | – | – |
| C30 | `func_80801FAC`; C8 | `camera` | §6.4 | **Draws** one (`chance`) | modes 0..3; locked on / off |
| C31 | `func_8080232C`; C26 | `camera.blend_*` | the blend timer (`step_timer`), the remap, the lerp of position and target, look rotation, C28 | – | blend running and done |
| C32 | `func_8080248C`; many | `said.shot_running` | a running shot ended (`main_release_pod`); the shot started (`main_enter_pod_with_node_camera`) | – | – |
| C33 | `func_80802500`; many | `said.shot_running` | running → `main_release_pod` | – | – |
| C34 | `func_80802540`; update | – | `push_out_of_sphere` of the main player at three bones (`kit::skeleton::bone_position`) | – | – |

Exceptions: O6 at C7, C20, C27; O5 at C6, C7. No O7 exception.

## 3. State

| Original | Class | Becomes |
|---|---|---|
| data block 0 (0x178) | game state | `Terry` (T1) with `TerryCamera` (T3) and `Said` (T2) |
| local words 0..2 | game state | `TerryLocal` (R-local) |
| actor +0x5E | game state | the health: a private view `health` over main's `Actor::health[2]` (`health: [u8; 3]` at +0x5C; Q-5b6-2, Q-5b6-10) |
| `timer` +0x58 | game state | T25 |
| the descriptor, animations, sounds, the HUD and volley tables | initialised data | the descriptor; `TerryData` |

Offsets checked: route +0x00..+0x103, home +0x104..+0x127, said
+0x128..+0x12B, orbit +0x12C..+0x137, camera +0x138..+0x177.

## 4. Types

Declarations: `workers/p5/g5b6/src/terry/mod.rs` (compiled).

- **T1 `Terry`**, **T2 `Said`** (the word's bits 31, 30, 27 and the
  bytes +0x12A, +0x12B: R-bit, five `bool`s), **T3 `TerryCamera`**
  (mode as `i16`, O2), **T4 `TerryLocal`**, **T8 `TerryData`**, **T9
  `TerryContent`**.
- Constants (p): `MAP_NEST` (the cutscene maps 0x112, 0x115), the flags
  0, 1, 0x172, 0x173, 0xE5, 0x6AD, 0x175, the texts of C4 and C9,
  `ROUTE_PROP_ID` 0x154, `GOO_BALL_ID` 0x398, `ENTRY_DOOR_ID` 0x461,
  `EXIT_DOOR_ID` 0x469, `HEALTH_ITEM` 0xC8, `FULL_HEALTH` 30.

## 5. Functions (ids F…)

`<W>` is `TerryWorld` (`TerryServices`, `dragon_brothers.md` §0.1). Fixed unless (p).

| Id | Original | Rust item | Kind | Row |
|---|---|---|---|---|
| F1 | `chdinoboss_entrypoint_0` | `terry_info`, `terry_entry` | ported | C1 |
| F2 | `func_80800018` | `first_update` | ported | C2 |
| F3 | `func_80800220` | `update` + §6.2's six helpers | split (373) | C3 |
| F4 | `func_80800C50` | `on_message` | ported | C4 |
| F5 | `func_80800E2C` | `eggs_returned -> i32` | ported | C5 |
| F6 | `func_80800E88` | `struck` | ported (O5) | C6 |
| F7 | `func_80800F28` | `shot` | ported (O5, O6) | C7 |
| F8 | `func_80800F70` | `set_state` + `enter_round_state`, `enter_other_state` | split (132) | C8 |
| F9 | `func_80801408` | `dialog_ended(world, actor, text, result)` | ported | C9 |
| F10 | `func_808015AC` | `start_orbit` | ported | C10 |
| F11 | `func_80801660` | `set_orbit_offset(world, actor, pitch, yaw)` | ported | C11 |
| F12 | `func_808016C0` | `landing_effects` | ported | C12 |
| F13–F18 | `func_808017A0`, `func_808017D0`, `func_80801800`, `func_80801830`, `func_80801860`, `func_808018D0` | `play_sound_1` … `play_sound_6` (p: the porter names them by their sound) | ported | C13–C18 |
| F19 | `func_80801900` | `spit_goo_ball` | ported | C19 |
| F20 | `func_80801A44` | `aim_point -> Vec3` | ported (O6) | C20 |
| F21 | `func_80801AE4` | `shuffle_route` | ported | C21 |
| F22 | `func_80801C28` | `volley_size -> u8` | ported | C22 |
| F23 | `func_80801C84` | `health_fraction -> f32` | ported | C23 |
| F24 | `func_80801CDC` | `show_health` | ported | C24 |
| F25 | `func_80801D08` | `turn(world, actor, mode)` | ported | C25 |
| F26 | `func_80801DC8` | `update_orbit` | ported | C26 |
| F27 | `func_80801E90` | `main_camera_pose -> (Vec3, Vec3)` | ported (O6) | C27 |
| F28 | `func_80801ECC` | `set_all_camera_poses` | ported | C28 |
| F29 | `func_80801F44` | `set_all_camera_modes` | ported | C29 |
| F30 | `func_80801FAC` | `set_camera_mode` + `leave_camera_mode`, `enter_camera_mode`, `follow_cutscene` | split (113) | C30 |
| F31 | `func_8080232C` | `blend_camera` | ported | C31 |
| F32 | `func_8080248C` | `pod_shot(world, actor, shot, flags)` | ported | C32 |
| F33 | `func_80802500` | `end_pod_shot` | ported | C33 |
| F34 | `func_80802540` | `push_players_out` | ported | C34 |

34 originals: 31 ported, 3 split.

## 6. The cut

### 6.1 The descriptor

| update | alt. | draw | remove | handlers | first update | spawn | message | blocks |
|---|---|---|---|---|---|---|---|---|
| F3 | `follow_path` | `set_standard_draw` | – | `Some(HandlersRef::DAMAGEABLE)` | F2 | std | F4 | block 0 `Terry` |

### 6.2 The update (F3, 373 lines: split)

`update`: block; flag 1 → C24; the state's step: `intro_states` (S 1
the player near and Banjo → the shot and S 2 or 3, `OPEN` to the entry
door; 2, 3 the bone point; 4 the countdown, music 6, S 5; 5, 6 the
fight's start: flag 0x6AD, volley size, flag 0x172, the replay entry
0x27), `flight_states` (S 7..9: C25, the sounds, C26, the countdown,
`AFTER_LOOP` per shot, `shots_left`), `attack_states` (S 10..13: the
landing, handlers, the line once, C21), `hurt_states` (S 14..19, 22:
hidden, shown, the approach, the home), `end_states` (S 20, 21,
23..26: the defeat, the jiggy, `CLOSE`/`OPEN` to the exit door 0x469,
the replay); then C26 and `animation_sounds` (the three animation ids
with their sounds). Every `match` ends `_ => {}`.

### 6.3 The set-state (F8, 132 lines: split)

`set_state`: block; `play_animation`; `enter_round_state` (S 7..13: the
orbit's pitch and distance, C11, the timer (random), `shots_left`,
`hits`, the lines 0x17FC and 0x17B4 once, handlers, `round_health`,
C21; the camera mode and lock it asks for) and `enter_other_state` (S 3,
4, 5, 6, 14..19, 23: music, C32, flags, intro text 0x18B9, C10,
`visible`, the defeat's angles, line 0x1802 once, the home, the screen
effect); last C30 with the two results. The helpers return the camera
mode and the lock (the C's two locals).

### 6.4 The camera (F30, 113 lines: split)

`set_camera_mode`: the lock changed → `set_main_player_control_lock`;
the mode changed → `leave_camera_mode` (save the main camera's pose,
C29 back to the player's mode, the interrupt) and `enter_camera_mode`
(by mode: the side angle (random `chance`), the fixed position, C28,
C29); then `follow_cutscene` (the cutscene started or ended: the
letterbox opening or closing (`letterbox::start_opening`,
`start_closing`), `director::start_cutscene` / `end_cutscene`
(`_glcutDll_entrypoint_6` / `_17`), the map); the blend's reset.

## 7. Idioms

- The block in short borrows (K5); `Said` read and written as one value.
- The eight player slots: `PlayerSlot(0..8)` with `is_present`.

## 8. Names

- N6 **orbit**: the flight around the arena; N7 **volley**: one round
  of goo balls (`volley_size`, `shots_left`).

## 9. For the specification and the adapter

- The replay and every flag of C2 and S 6 both ways; the 8-slot loops
  with 1 and 2 players present.
- C21's draws and C30's `chance` are observable (the order, the side).
- **DEVIATIONS row (P1-11 as for Q-5b2-12):** C19's goo ball spawn
  (`dino/boss.c`:980) panics on `None` where the console writes through
  null; unreachable while 0x398's descriptor has the standard
  constructor (`P1-11_CHECKS.md` §1). A guard never hit.

## 10. Considered and rejected

- **A camera unit of its own** (`terry_camera`): rejected; the camera
  is Terry's block and is called only from her set-state (one module).

## 11. Open questions

- **Q-5b6-9 (against 4b-3 `controller.md`).** C28 and C29 set the pose
  and the mode of every present player's camera, not only the main
  player's; 4b-3 lists `terry` as a user of `set_mode` and
  `set_camera_pose` once each. Planned with the slot loop over
  `camera_of(slot)` (plan check: main's `player_control::player_camera(world, slot) -> Option<CameraRef>`); recorded so 4b-3 counts the multi-player use.
  **Answered (2026-12-12, P2-26):** as planned; 4b counts Terry's
  multi-player camera use in its block (part A's work item).
- **Q-5b6-10 (L1, Q-5b6-2).** The health in actor byte +0x5E: planned
  as stage F's accessor once named; until then the offset in the doc.
  **Answered (2026-12-12, P1-17):** 4a's flag table declares a neutral
  accessor for actor +0x5E by position; Terry wraps it as `health`.

## 12. Checks

- [x] 34 functions declared (`cover.sh`); `cargo check` passes.
- [ ] Not checked: the assembly of C7 ([D]).
