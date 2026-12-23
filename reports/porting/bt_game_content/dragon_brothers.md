# Findings report: `bt_game_content::actors::bosses::dragon_brothers` (wave 5, unit `5b-6 dragon_brothers`)

The dragon of the Hailfire Peaks bosses Chilli Billi and Chilly Willy: 31 of the 60 functions of `overlays/ch/dragonbrothers.c` (plan `plans/5b/g6/dragon_brothers.md`). The other 29 (pods, fireball, egg shot, platform) are the unit
`dragon_parts`. Module `crates/bt-game-content/src/actors/bosses/dragon_brothers.rs`, unit tests in `dragon_brothers/tests.rs`; specification `verification/specs/bt_game_content/actors/bosses/dragon_brothers.toml`; adapter
`port_tests/src/content_actors_bosses_dragon_brothers.rs` with its test of the same name. `rest_fns.py` reports 0 open for the unit.

## Functions

| Original | Rust | What it does |
|---|---|---|
| `chdragonbrothers_entrypoint_0` | `dragon_info` | The dragon's descriptor. Data block 1 is the expression's, which the first update acquires. |
| `func_80800000` | `command_pods` | Tells every pod that is not hidden for good what to do. |
| `func_80800070` | `first_update` | The dragon's first update: which brother it is, whether it is still there and how hard its fight is. |
| `func_808003D8` | `on_remove` | Frees the dragon's expression. |
| `func_808003F8` | `pods_open` | Whether the dragon's state lets the pods throw eggs back. |
| `func_80800438` | `leave_pod_camera` | Leaves the pod camera; whether it ran. |
| `func_808004A4` | `return_camera` | Hands the camera back to the player: in front of the player's face (`close`), or at the arena's edge in the player's direction. The original places it before and after the reset. |
| `func_808005A4` | `camera_preset` | A preset of the pod camera. |
| `func_8080063C` | `camera_lead` | The yaw the pod camera strives for: the player's, and ahead of it when the player runs around the arena. |
| `func_808006C8` | `update_pod_camera` | A frame of the pod camera: it swings around the arena after the player, and the C button down changes its preset. |
| `func_808008C8` | `start_pod_camera` | Enters the pod camera to follow the player around the arena, unless it runs. |
| `func_8080098C` | `speaker_shot` | Shows the speaking dragon with the dialog camera, taking the camera over from the pod camera or from the node camera's shot. |
| `func_80800A80` | `pod_shot` | Starts a shot of the arena's node camera, on a subject if there is one. |
| `func_80800B34` | `end_shot` | Ends the running shot; with `follow`, the pod camera follows the player again. |
| `func_80800B9C` | `set_player_locked` | Locks the player's control, turned to the dragon, or frees it. |
| `func_80800C08` | `breath_effects` | The breath that leaves the falling dragon's mouth in the middle of the animation, in seven of eight frames. |
| `func_80800D20` | `say` | The dragon says something. |
| `func_80800D98` | `start_talk_step` | Starts a step of what the dragon says or shows. Leaving the wait for the player fixes whom the dragon fights. |
| `func_8080110C` | `is_clear_yaw` | Whether a yaw keeps clear of the pods (every quarter turn) and of the player. |
| `func_808011C0` | `aim_yaw` | The clear yaw nearest to the dragon's own, searched to both sides in steps of a degree; or (`at_player`) the first one below the player's. |
| `func_808012B4` | `set_state` | Puts the dragon into a state: ends the old one, plays the new one's animation and begins it. |
| `func_8080183C` | `start_volley` | Starts a volley of fireballs. |
| `func_808018BC` | `start_sweep` | Ends the round: the dragon prepares its sweep. |
| `func_80801924` | `egg_hit` | An egg that hurts the dragon hits it. |
| `func_80801A4C` | `turn_by` | Turns the dragon for a frame towards a yaw that is `turn` degrees away: the speed of the turn grows up to a limit that shrinks with the way that is left. |
| `func_80801C44` | `face_player` | Turns the dragon to the player, `offset` degrees beside; without an offset it leads a running player. |
| `func_80801CEC` | `sweep_turn` | Turns the dragon to its target yaw, at twice the pace of `turn_by`. |
| `func_80801D40` | `on_message` | The dragon's message hook. |
| `func_80802534` | `player_can_talk` | Whether the player can be talked to: stands firmly, in any form. |
| `func_80802574` | `update` | A frame of the dragon. |
| `func_808034DC` | `draw` | Draws the dragon, with its wings spread when it flies. |

## Shape

- **One kind, two brothers.** What differs between them (flags, texts, name, music, model, weakness) is a const table `Brother` (`ICE`, `FIRE`); the presentation's bit 8, which the first update sets from the map, chooses the row.
- **The states** are animation indices with names (`dragon_brothers::states`), the scripted scenes are `TalkStep`. The update (`func_80802574`, a 16-case switch) is cut into the entrance, the fight, the sweep and the defeat; the set-state function into leaving the old state and entering the new one.
- **The parts' view.** The four pods, the platform, the fireball and the egg shot read and write the block `Dragon` (`pod_commands`, `eggs_at_pod`, `platform_command`, `eggs_in_flight`, `last_egg_type`). The types `PodCommand` and `PlatformCommand` are public for `dragon_parts`.
- **`EGG_HIT` (0x54)** is declared in `dragon_brothers::messages` until the egg shot's module exists; `dragon_parts` may move it.

## Services (rules 19, 19a)

`DragonBrothersServices: ActorWorld + ContentWorld`. Each method stands for one callee whose port item's bound lies outside `ActorWorld`; the four expression functions are services by D-W5-52 (the case holds the original's block of the expression, not the port's).

| Method | Original | Port item, bound |
|---|---|---|
| `progress_flag` | `func_800DA298` | `Progress::get`, bound `ProgressWorld` |
| `set_progress_flag` | `func_800DA544` | `Progress::set`, bound `ProgressWorld` |
| `clear_progress_flag` | `func_800DA524` | `Progress::clear`, bound `ProgressWorld` |
| `replace_progress_flag` | `func_800DA9E4` | `Progress::replace`, bound `ProgressWorld` |
| `current_map` | `func_800EA05C` | `Manager::current_map`, bound `ManagerWorld` |
| `frame_delta` | `func_800D8FF8` | `FrameTime::delta`, bound `EngineWorld` |
| `frame_masked` | `func_8001210C` | `FrameCounter::masked`, bound `EngineWorld` |
| `chance` | `func_800DC298` | `Rng::chance`, bound `EngineWorld` |
| `hold_frames` | `func_80016B30` | `Controller::hold_frames`, bound `EngineWorld` |
| `shoulder_button_hold_frames` | `func_80016B54` | `Controller::shoulder_button_hold_frames`, bound `EngineWorld` |
| `ending_cutscene_runs` | `_glcutDll_entrypoint_20` | `cutscene::director::ending_cutscene_runs`, bound `DirectorBounds` |
| `in_replay_mode` | `func_800D395C` | `SessionWorld::in_replay_mode` |
| `unlock_frontend_entry` | `_gcfrontend_entrypoint_9` | `SessionWorld::unlock_frontend_entry` |
| `leave_replay_entry` | `_gcfrontend_entrypoint_10` | `SessionWorld::leave_replay_entry` |
| `restart_replay_entry` | `_gcfrontend_entrypoint_11` | `SessionWorld::restart_replay_entry` |
| `show_map_intro_text` | `_chintrotext_entrypoint_2` | `intro_text::show_map_intro_text`, bound `IntroTextBounds` |
| `show_intro_text` | `_chintrotext_entrypoint_1` | `intro_text::show_intro_text`, bound `IntroTextBounds` |
| `show_counter` | `func_800D2498` | `ui::show_counter`, bound `UiState + UiWorld` |
| `is_spawned` | `func_800D0A9C` | `registry::is_spawned`, bound `CollectibleServices` |
| `spawn_collectible` | `func_800D1000` | `registry::spawn_collectible`, bound `CollectibleServices` |
| `start_dialog_without_choice` | `func_800C05B8` | `dialog::start_dialog_without_choice`, bound `DialogState + DialogWorld` |
| `end_dialog_if` | `func_800C067C` | `dialog::end_dialog_if`, bound `DialogState + DialogWorld` |
| `set_shot_scaled` | `_gcdialogcamera_entrypoint_3` | `dialog::camera::set_shot_scaled`, bound `DialogCameraBounds` |
| `set_shot_position` | `_gcdialogcamera_entrypoint_4` | `dialog::camera::set_shot_position`, bound `DialogCameraBounds` |
| `aim_dialog_camera_at` | `_gcdialogcamera_entrypoint_6` | `dialog::camera::aim_at`, bound `DialogCameraBounds` |
| `place_dialog_camera_at_player` | `_gcdialogcamera_entrypoint_8` | `dialog::camera::place_at_player`, bound `DialogCameraBounds` |
| `player_camera` | `func_800F5EF8` | `player_control::player_camera`, bound `CameraState` |
| `enter_pod` | `_ncpod_entrypoint_16` | `pod::enter_pod`, bound `PodWorld` |
| `leave_pod` | `_ncpod_entrypoint_17` | `pod::leave_pod`, bound `PodWorld` |
| `set_pod_pose` | `func_80110024` | `Pod::set_pose` of `pod::pod_mut`, bound `CameraState` |
| `set_pod_camera_kind` | `func_80110024` | `pod::set_pod_camera_kind`, bound `PodWorld` |
| `start_node_camera` | `_ncpod_entrypoint_20` | `pod::start_node_camera`, bound `PodWorld` |
| `set_dialog_shot` | `_ncpod_entrypoint_21` | `pod::set_dialog_shot`, bound `PodWorld` |
| `set_dialog_side` | `func_80110024` | `pod::set_dialog_side`, bound `PodWorld` |
| `update_main_camera_now` | `func_800A5144` | `facades::update_main_camera_now`, bound `CameraState + CameraWorld + ViewWorld + PlayerWorld + MovementWorld + PartyWorld + OcclusionWorld + EngineWorld + SceneWorld + GeometryWorld + UnderwaterWorld` |
| `reset_main_camera` | `func_800A51C0` | `facades::reset_main_camera`, bound `CameraWorld + PlayerWorld + PartyWorld` |
| `set_main_dynamic_position` | `func_800A5240` | `facades::set_main_dynamic_position`, bound `CameraWorld + PlayerWorld + PartyWorld` |
| `set_main_dynamic_rotation` | `func_800A526C` | `facades::set_main_dynamic_rotation`, bound `CameraWorld + PlayerWorld + PartyWorld` |
| `start_shake_at` | `func_800E1610` | `shakes::start_shake_at`, bound `CameraState + EngineWorld` |
| `slot_of` | `_plsu_entrypoint_1` | `Roster::slot_of`, bound `PartyWorld` |
| `main_player` | `func_800F54E4` | `Roster::main`, bound `PartyWorld` |
| `player_position` | `func_800F5A00` | `Player::position`, bound `PlayersState` |
| `anchor_position` | `func_800F5A2C` | `queries::anchor_position`, bound `PlayersState + PlayerStatesWorld + AppearanceWorld` |
| `is_present` | `func_800F6438` | `queries::is_present`, bound `PlayersState` |
| `in_climb_state` | `func_800F6AA4` | `state::in_climb_state`, bound `PlayersState` |
| `is_noticeable` | `func_800F6478` | `queries::is_noticeable`, bound `PlayersState + PlayerWorld + PlayerCollisionWorld + ManagerWorld` |
| `send_interrupt` | `func_800F7B9C` | `state_machine::send_interrupt`, bound `PlayersState + StateTableWorld` |
| `main_player_velocity` | `func_8008FFBC` | `main_player_velocity`, bound `PlayersState` |
| `main_player_has_transformation_in` | `func_80090178` | `main_player_has_transformation_in`, bound `PlayersState` |
| `main_player_stable` | `func_80090248` | `main_player_stable`, bound `PlayersState` |
| `main_player_can_talk` | `func_8008FA2C` | `main_player_can_talk`, bound `PartyWorld + PlayerWorld` |
| `set_main_player_control_lock` | `func_80090708` | `set_main_player_control_lock`, bound `PartyWorld + PlayerWorld` |
| `main_player_set_control_lock_at` | `func_80090734` | `main_player_set_control_lock_at`, bound `PartyWorld + PlayerWorld` |
| `set_model_keeping_animation` | `func_801032B0` | `model::set_model_keeping_animation`, bound `ResourceWorld` |
| `play_animation` | `func_80102424` | `playback::play_animation`, bound `AnimationWorld + EngineWorld` |
| `is_stopped` | `func_80101DDC` | `playback::is_stopped`, bound `AnimationWorld` |
| `has_passed` | `func_80101E14` | `playback::has_passed`, bound `AnimationWorld` |
| `first_passed` | `func_80101E4C` | `playback::first_passed`, bound `AnimationWorld` |
| `animation_timer` | `func_80101F24` | `playback::timer`, bound `AnimationWorld` |
| `set_animation_timer` | `func_80101EE4` | `playback::set_timer`, bound `AnimationWorld` |
| `drawn_point` | `_subaddieskeleton_entrypoint_2` | `kit::skeleton::drawn_point`, bound `ActorWorld + EngineWorld` |
| `acquire_expression` | `_suexpression_entrypoint_7` | `Actor::acquire_expression`, which needs the tables of `ExpressionWorld` |
| `release_expression` | `_suexpression_entrypoint_8` | `Actor::release_expression`; D-W5-52: the original's block lies in the handle table |
| `ignore_dialog_once` | `func_80100094` | `ExpressionBlock::ignore_dialog_once` of `Actor::expression`; D-W5-52 |
| `update_expression` | `func_80100094` | `expression::update_expression`, bound `ActorWorld + ExpressionWorld + ModelWorld + EngineWorld + DialogWorld + PlayerWorld` |
| `defer_message` | `func_80108B04` | `spawn::defer_message`, bound `DeferredWorld` |
| `follow_path` | `func_80105834` | `paths::follower::follow_path`, bound `PathsEnv` |
| `set_part_selector` | `func_800DF744` | `ModelSettings::set_part_selector`, bound `ModelRenderWorld` |
| `set_standard_draw` | `func_80101870` | `model_draw::set_standard_draw`, bound `DrawWorld + ManagerWorld` |
| `play_with_pitch_and_volume` | `func_800C3FC0` | `Sfx::play_with_pitch_and_volume`, bound `SoundWorld` |
| `play_one_shot` | `_subaddieaudioquick_entrypoint_2` | `kit::audio::play_one_shot`, bound `ActorWorld + SoundWorld` |
| `play_one_shot_at` | `_subaddieaudioquick_entrypoint_3` | `kit::audio::play_one_shot_at`, bound `AnimationWorld + SoundWorld` |
| `update_loop_sound` | `_subaddieaudioloop_entrypoint_4` | `kit::audio::update_loop_sound`, bound `ActorWorld + SoundWorld` |
| `create_from_script` | `func_800BBCB8` | `script::create_from_script`, bound `ParticleWorld` |
| `set_theme_phase` | `func_800FDC28` | `Theme::set_theme_phase`, bound `MusicWorld` |

Regeneration: `tools/gen_world_forwarding.py` wrote `crates/bt-game/src/world/forward/content_actors_bosses.rs`; `--check` passes.

## Differences from the plan

- Names: `set_camera_mode` is `speaker_shot`, `restart_pod_camera` `end_shot`, `talk_step` `start_talk_step`, `gap_class` `is_clear_yaw` (a `bool`), `end_volley` `start_volley`, `end_sweep` `start_sweep`. Fields: `player_transformed` is `camera_follows`, `blink_disabled` `is_speaking`, `attack_rounds` `volleys`.
- `camera_preset` returns a `CameraPreset` (distance, pitch, height), not a `Vec3`: the three values are no point.
- `is_sweeping` (+0x54) is missing in the plan's block; the original sets it in the states `INHALE` and `SWEEP`.
- C7 (`return_camera`): mode 1 is the close view on the player's head, not a reset before the placement.
- C15 (`func_80800B9C`), O5 "third argument unread" is wrong: the original passes the position on to `func_80090734`.
- C24: there is no HUD call in the hit function; the counter is drawn by the update.
- No `DragonWorld` bundle: the functions are bound by `DragonBrothersServices`, or by `ActorWorld` where that is enough.

## Decisions

- **\[D\] The fireball's spawn** panics on `None` where the console would write through null (P1-11; `integration/deviations.md`). The guard is never hit.
- **\[D\] A mouth that was not drawn**: `drawn_point` gives `None` for a skeleton without the point; the breath is then left out, and the roar sounds from the dragon's position (its fallback in the original for a dragon that was not drawn).
- **\[E\] B-10**: `integration/deviations_sec5.md` lists five functions; the drawn points, the block's floats and the frame time are plain numbers in the cases.

## Adapter

- `player_camera` gives out the slot as the port's `CameraRef`, and every camera service logs the read of the slot's camera (`func_800F5EF8`, and `func_80110024` for the calls on the pod) before its own call: the original asks for the camera at each call.
- `main_player_velocity` logs the unused read of the position (`func_800F5A00`) that the original makes before `func_8008FFBC` everywhere but in `func_8080063C`.
- Rule 20: `StubArg::ptr(0)` stands for the arguments the original always passes as null (the dialog's two hooks, the script's second point).
- The case holds three actors (the dragon, an egg shot, a fireball, in a random order) with markers; the test steers the state, the step of the talk, the yaws and the messages to values that belong together.
- `func_800136D0` is in the allow list for `func_800136E4`, a label within it that is no symbol.

## Declarations added

- Core: `Message::PARTY_DEFEATED` (`messages.rs`; the same line comes with `mingy_jongo`), `Presentation::presentation_bit_8` (`flags.rs`, with its test).
- Content: `pub mod dragon_brothers` in `actors/bosses.rs`, the field `dragon_brothers` of the bosses' content (`state.rs`).
- `port_tests/src/lib.rs`: the module and its `MODULES` row.
- `integration/`: `mapping.toml` (31 of 60, `in_progress`), `types.toml` (9 types), `lib_rs.txt`, `deviations.md`, `deviations_sec5.md`.

## Tests and checks

- Oracle: 7 runs (`w2-o0001` to `w2-o0007`); the last: 31 functions, 3000 cases each, 0 traps, 0 mismatches.
- Unit tests: 10 in `dragon_brothers::tests`. They cover what the oracle cannot see: the descriptor's hooks; the change of state (the oracle's stub of the animation leaves the state as it is, so the old and the new state are the same there); and two pairs of
  points that are equal in the ROM (the jiggy's `D_80805570`/`D_80805614`, the entrances `D_80805650`/`D_8080565C`), whose swap only a test with different points shows; and the step of the talk after a sweep, which the re-entered sweep overwrites under the same stub.
- Mutation, first round (`w2-0002`, `w2-0005`, `w2-0006`, `w2-0007`): 1231 generated mutants, 1197 caught, 4 caught by a unit test, 1 timeout (`d330`, the endless search of `aim_yaw`), 23 survivors, 6 build errors. Of the survivors 8 are equivalent; for the
  other 15 the unit tests or the steering of the cases grew (the edge of the entrance, 10 degrees beside the player, the exact times of the sweep, the limit of the turn's speed). The 6 build errors have compiling copies (`a001` to `a006`).
- Equivalent: `d134`, `d135`, `d468`, `d470`, `d825`, `d827` (x and z of a vector that `set_xz_direction_keep_y` overwrites); `d563`, `d565` (a comparison of `turn` with 0 where its magnitude is above 2).
- Mutation, final round: four parts (`w2-0011` to `w2-0014`) on one tree, source hash `9c8459dc753a`: 1231 mutants, 1211 caught, 10 caught by a unit test, 1 timeout (`d330`), 8 expected-equivalent, 0 build errors, 1 survivor. The survivor `d1007` (the end of the sweep
  without `start_talk_step(.., TalkStep::NONE)`) was a real gap; the unit test `a_sweep_that_ends_ends_its_step_too` closes it: `w2-0015`, caught by the unit test, on the tree with this test (source hash `9e2b02b3b32e`). The two trees differ only in this test
  in `dragon_brothers/tests.rs`.
- After these tickets one comment line changed: line 13 of the adapter `port_tests/src/content_actors_bosses_dragon_brothers.rs` linked `DragonServices::player_camera`, the trait's name in the plan; it is `DragonBrothersServices::player_camera`. The first
  gate was RED on this broken link (step `runner_doc`). Without `reports/`, the hash the tool compares (`code_hash`) is
  `79bec81c1ed1` for `w2-0011` to `w2-0014`, `ccbfc6a938f4` for `w2-0015` and `077e03e49720` for the final tree. The final tree with the old line put back gives `ccbfc6a938f4` again: the line is the only change since `w2-0015`.
- The tickets `w2-0011` to `w2-0015` therefore name older hashes than the final tree. They stand by two decisions of the author of 2026-12-23, for this unit only: first, that an added unit test does not ask for a new round (it cannot turn a caught
  mutant into a survivor); second, that this one comment line does not either. No ticket was repeated.
- Lints: `cargo fmt --check` and clippy with `-D warnings` in both repositories, `cargo doc` with `-D warnings` of the port, `check_mapping.py tree` and `gen_world_forwarding.py --check` without findings; `cargo doc` of the runner with the gate.
- Gate: `gate_full.sh 2 --no-stamp`, see the final message.
