# Findings report: `bt_game_content::actors::bosses::terry` (wave 5, unit `5b-6 terry`)

Terry the Terrydactyl, the boss of Terrydactyland: 34 of the 39 functions of `overlays/ch/dino/boss.c` (plan `plans/5b/g6/terry.md`). The other five, the overlay's second kind with the scene after the fight, are the unit of the aftermath.
Module `crates/bt-game-content/src/actors/bosses/terry.rs`, unit tests in `terry/tests.rs`; specification `verification/specs/bt_game_content/actors/bosses/terry.toml`; adapter `port_tests/src/content_actors_bosses_terry.rs` with its test of
the same name. `rest_fns.py` reports 0 open for the unit.

## Functions

| Original | Rust | What it does |
|---|---|---|
| `chdinoboss_entrypoint_0` | `terry_info` | Terry's descriptor. |
| `func_80800018` | `first_update` | Terry's first update: whether she still is to be fought, and the places of the nest. |
| `func_80800220` | `update` | A frame of Terry. |
| `func_80800C50` | `on_message` | Terry's message hook. |
| `func_80800E2C` | `eggs_returned` | How many of Terry's eggs are back in the nest. |
| `func_80800E88` | `struck` | Terry is struck: it counts only while she circles. The third hit of a round is the last one. |
| `func_80800F28` | `shot` | Terry is shot down: her health is used up. |
| `func_80800F70` | `set_state` | Puts Terry into a state: its animation, what it begins with, and the camera it is seen by. |
| `func_80801408` | `dialog_ended` | Terry goes on after a dialog has ended. |
| `func_808015AC` | `start_orbit` | Begins Terry's flight where her body was drawn when she took off. |
| `func_80801660` | `set_orbit_offset` | Puts Terry at her place in the flight, off by a pitch and a distance. |
| `func_808016C0` | `landing_effects` | What is heard and felt of the Terry who sits and stamps on her nest. |
| `func_808017A0` | `take_off_sound` | Her wings beat as she takes off. |
| `func_808017D0` | `hover_sound` | Her wings beat as she hovers. |
| `func_80801800` | `circle_sound` | Her wings beat as she circles. |
| `func_80801830` | `fall_sound` | Her wings flap as she tumbles. |
| `func_80801860` | `lying_sounds` | What is heard of the lying Terry. |
| `func_808018D0` | `beaten_sound` | The beaten Terry sobs. |
| `func_80801900` | `spit_goo_ball` | Spits a goo ball from Terry's mouth: at the player, or in the volley all over the nest at the next place of the route. Only a ball of that volley hatches. |
| `func_80801A44` | `aim_point` | The place on the ground where the player will be in a second, or where it is when there is no ground. |
| `func_80801AE4` | `shuffle_route` | Draws the places of the volley all over the nest: each one once, and none near the player. |
| `func_80801C28` | `volley_size` | The goo balls of a volley: the weaker Terry is, the more. |
| `func_80801C84` | `pause_between_shots` | The seconds between two shots at the player: the weaker Terry is, the fewer. |
| `func_80801CDC` | `show_health` | Shows Terry's health in the HUD. |
| `func_80801D08` | `turn` | Turns Terry a step towards where she is to look. |
| `func_80801DC8` | `update_camera` | Lets the players' cameras follow Terry, as the camera's mode has it. |
| `func_80801E90` | `main_camera_pose` | Where the main player's camera is, and its rotation. |
| `func_80801ECC` | `set_all_camera_poses` | Places the camera of every present player. |
| `func_80801F44` | `set_all_camera_modes` | Sets what moves the camera of every present player. |
| `func_80801FAC` | `set_camera_mode` | Changes how the cameras follow Terry, and whether the main player can move meanwhile. |
| `func_8080232C` | `blend_camera` | Places the cameras where they are to look at a target from. While they are on the way there, they go around the nest's middle from the pose they had. |
| `func_8080248C` | `pod_shot` | Starts a shot of the nest's node camera; it takes the place of the one that runs. |
| `func_80802500` | `end_pod_shot` | Ends the shot of the node camera, if one runs. |
| `func_80802540` | `push_player_out` | Pushes the main player out of the sitting Terry: out of her body, and away from two of her bones. |

## Shape

- **The states** are animation indices with names (`terry::states`). The update (`func_80800220`) is cut into the entrance, the volleys, the flight and the defeat; the set-state function into what begins on the ground, in the flight and with the fall, and one table of the camera's mode per state.
- **`Orbit`**: Terry flies on a sphere around the nest's middle; pitch, yaw and distance are one value, the two heights are `Orbit::NEAR` and `Orbit::FAR`.
- **`Camera`**: the camera of the fight is a struct of its own in the block, with the mode as a newtype `CameraMode`.
- **`Facing`** replaces the turn's mode number: the nest's middle, along her way, the player.

## Services (rules 19, 19a)

`TerryServices: ActorWorld + ContentWorld`. Each method stands for one callee whose port item's bound lies outside `ActorWorld`.

| Method | Original | Port item, bound |
|---|---|---|
| `progress_flag` | `func_800DA298` | `Progress::get`, bound `ProgressWorld` |
| `set_progress_flag` | `func_800DA544` | `Progress::set`, bound `ProgressWorld` |
| `clear_progress_flag` | `func_800DA524` | `Progress::clear`, bound `ProgressWorld` |
| `progress_counter` | `func_800DA564` | `ProgressWorld::progress_counter` |
| `current_map` | `func_800EA05C` | `Manager::current_map`, bound `ManagerWorld` |
| `frame_delta` | `func_800D8FF8` | `FrameTime::delta`, bound `EngineWorld` |
| `step_timer` | `func_800D9078` | `FrameTime::step_timer`, bound `EngineWorld` |
| `step_timer_or_expire` | `func_800D90A4` | `FrameTime::step_timer_or_expire`, bound `EngineWorld` |
| `chance` | `func_800DC298` | `Rng::chance`, bound `EngineWorld` |
| `next_int_in` | `func_800DC128` | `Rng::next_int_in`, bound `EngineWorld` |
| `next_float_in` | `func_800DC178` | `Rng::next_float_in`, bound `EngineWorld` |
| `ending_cutscene_runs` | `_glcutDll_entrypoint_20` | `cutscene::director::ending_cutscene_runs`, bound `DirectorBounds` |
| `start_cutscene` | `_glcutDll_entrypoint_6` | `cutscene::director::start_cutscene`, bound `DirectorBounds` |
| `end_cutscene` | `_glcutDll_entrypoint_17` | `cutscene::director::end_cutscene`, bound `DirectorBounds` |
| `transition_covers_screen` | `func_800C9510` | `SceneServices::transition_covers_screen` |
| `start_listed_transition` | `func_800C964C` | `SceneServices::start_listed_transition` |
| `start_letterbox_opening` | `func_800C52F4` | `Letterbox::start_opening`, bound the view and its lenses |
| `start_letterbox_closing` | `func_800C53EC` | `Letterbox::start_closing`, bound the view and its lenses |
| `in_replay_mode` | `func_800D395C` | `SessionWorld::in_replay_mode` |
| `unlock_frontend_entry` | `_gcfrontend_entrypoint_9` | `SessionWorld::unlock_frontend_entry` |
| `leave_replay_entry` | `_gcfrontend_entrypoint_10` | `SessionWorld::leave_replay_entry` |
| `restart_replay_entry` | `_gcfrontend_entrypoint_11` | `SessionWorld::restart_replay_entry` |
| `show_map_intro_text` | `_chintrotext_entrypoint_2` | `intro_text::show_map_intro_text`, bound `IntroTextBounds` |
| `show_intro_text` | `_chintrotext_entrypoint_1` | `intro_text::show_intro_text`, bound `IntroTextBounds` |
| `show_counter` | `func_800D2498` | `ui::show_counter`, bound `UiState + UiWorld` |
| `spawn_collectible` | `func_800D1000` | `registry::spawn_collectible`, bound `CollectibleServices` |
| `start_dialog` | `_subaddiedialog_entrypoint_11` | `talk::start_dialog`, bound `DialogWorld` |
| `approach` | `_subaddiedialog_entrypoint_7` | `talk::approach`, bound `ApproachWorld` |
| `current_dialog` | `func_800C064C` | `Dialog::current`, bound `DialogState` |
| `end_dialog_if` | `func_800C067C` | `dialog::end_dialog_if`, bound `DialogState + DialogWorld` |
| `player_camera` | `func_800F5EF8` | `player_control::player_camera`, bound `CameraState` |
| `camera_pose` | `func_8010FFB0` | `controller::camera_pose`, bound `CameraState + ViewWorld` |
| `set_camera_pose` | `func_8010FE14` | `controller::set_camera_pose`, bound `CameraState + ViewWorld` |
| `set_controller_mode` | `func_8010F9C0` | `controller::set_mode`, bound `CameraState + CameraWorld + PlayerWorld + StateMachineWorld + LifecycleWorld + AppearanceWorld + PartyWorld + ViewWorld + OcclusionWorld` |
| `main_enter_pod_with_node_camera` | `_capod_entrypoint_13` | `pod::main_enter_pod_with_node_camera`, bound `PodWorld` |
| `main_release_pod` | `_capod_entrypoint_14` | `pod::main_release_pod`, bound `PodWorld` |
| `start_shake` | `func_800E15CC` | `shakes::start_shake`, bound `CameraState + EngineWorld` |
| `start_rumble` | `func_80018820` | `Rumble::request_constant`, bound `EngineWorld` |
| `main_player` | `func_800F54E4` | `Roster::main`, bound `PartyWorld` |
| `main_player_position` | `func_8008FE68` | `main_player::player_position`, bound `PlayersState` |
| `predicted_position` | `func_8010D09C` | `player_sense::predicted_position`, bound `PlayerWorld + EngineWorld` |
| `is_present` | `func_800F6438` | `queries::is_present`, bound `PlayersState` |
| `has_transformation_in` | `func_800F64A4` | `queries::has_transformation_in`, bound `PlayersState` |
| `send_interrupt` | `func_800F7B9C` | `state_machine::send_interrupt`, bound `PlayersState + StateTableWorld` |
| `push_out_of_sphere` | `func_800F4F34` | `actions::push_out_of_sphere`, bound `PlayersState + BySlotServices` |
| `keep_players_within` | `_subaddiemulti_entrypoint_6` | `kit::multi::keep_players_within`, bound `PlayerWorld` |
| `set_main_player_control_lock` | `func_80090708` | `set_main_player_control_lock`, bound `PartyWorld + PlayerWorld` |
| `main_player_move_to` | `func_800907C0` | `main_player_move_to`, bound `PartyWorld + PlayerWorld` |
| `main_player_set_rotation` | `func_800906DC` | `main_player_set_rotation`, bound `PartyWorld + PlayerWorld` |
| `segment_hit` | `func_800C6A7C` | `collision::segment_hit`, bound `CollisionEnv` |
| `props_with_id` | `_gccubesearch_entrypoint_9` | `SpatialState::props_with_id` |
| `play_animation` | `func_80102424` | `playback::play_animation`, bound `AnimationWorld + EngineWorld` |
| `play_animation_without_transition` | `func_80102424` | `playback::play_animation_without_transition`, bound `AnimationWorld + EngineWorld` |
| `start_animation` | `func_80101FDC` | `playback::start_animation`, bound `AnimationWorld + EngineWorld` |
| `is_stopped` | `func_80101DDC` | `playback::is_stopped`, bound `AnimationWorld` |
| `has_passed` | `func_80101E14` | `playback::has_passed`, bound `AnimationWorld` |
| `animation_id` | `func_801022E4` | `playback::animation_id`, bound `AnimationWorld` |
| `bone_position` | `_subaddieskeleton_entrypoint_0` | `kit::skeleton::bone_position`, bound `ResourceWorld` |
| `model_point` | `_subaddieskeleton_entrypoint_1` | `kit::skeleton::model_point`, bound `ActorWorld + EngineWorld` |
| `drawn_point` | `_subaddieskeleton_entrypoint_2` | `kit::skeleton::drawn_point`, bound `ActorWorld + EngineWorld` |
| `turn_yaw` | `func_80102BF8` | `rotation::turn_yaw`, bound `ActorWorld + EngineWorld` |
| `defer_message` | `func_80108B04` | `spawn::defer_message`, bound `DeferredWorld` |
| `follow_path` | `func_80105834` | `paths::follower::follow_path`, bound `PathsEnv` |
| `set_standard_draw` | `func_80101870` | `model_draw::set_standard_draw`, bound `DrawWorld + ManagerWorld` |
| `play_one_shot_at` | `_subaddieaudioquick_entrypoint_3` | `kit::audio::play_one_shot_at`, bound `AnimationWorld + SoundWorld` |
| `play_one_shot_at_any` | `_subaddieaudioquick_entrypoint_4` | `kit::audio::play_one_shot_at_any`, bound `AnimationWorld + SoundWorld` |
| `set_theme_phase` | `func_800FDC28` | `Theme::set_theme_phase`, bound `MusicWorld` |

`play_animation_without_transition` is a new shared core item (D-W5-105), `bt_game_core::actors::framework::animation::playback::play_animation_without_transition`. The original sets the flag 0x200 in entry 21 of its own table (`dino/boss.c`:513),
calls set-state and clears the flag again; the port's tables are ROM content. Both functions share the private body `play_entry`, which adds the extra flag at the two places the entry's flags are read; `play_animation` keeps its signature and behaviour.
Only the change from `FADE_OUT` (19) to `BEATEN_TALK` (21) uses it, and no other path leads into state 21.

Regeneration: `tools/gen_world_forwarding.py` wrote `crates/bt-game/src/world/forward/content_actors_bosses.rs`; `--check` passes.

## Differences from the plan

- C25 (`func_80801D08`): mode 1 is the yaw to the nest's middle minus 90 degrees (along her way), not a route point.
- C19 (`func_80801900`): the ball flies at the player only in state 8; in every other state at the next place of the drawn order. The original has no test that returns without a ball.
- C21 (`func_80801AE4`): the draw skips every place within 400 units of the player, not the nearest one.
- C9 (`func_80801408`): the texts 0x17B7 and 0x120B put Terry into state 20 and release the pod; they spawn nothing.
- C23 (`func_80801C84`): it is the pause between two shots (1.8 to 0.3 seconds), named `pause_between_shots`.
- C26 (`func_80801DC8`) moves the camera, not the orbit: `update_camera`. C31 goes around the nest's middle by angles and distances; it does not lerp the position.
- C34 (`func_80802540`): only the main player is pushed (`push_player_out`): out of the body, then away from two bones.
- Health is `Actor::health[2]` (+0x5E). Block +0x11C (the health of the round) and +0x168 are written and never read.
- No `TerryLocal` and no `TerryWorld` bundle: the block holds everything, and the functions are bound by `TerryServices`, or by `ActorWorld` where that is enough.

## Decisions

- **\[D\] The goo ball's spawn** panics on `None` where the console would write through null (P1-11; `integration/deviations.md`). Checked: 0x398's descriptor (`D_80800B58_chphlegm`) has the standard constructor `func_80107C2C`. The guard is never hit.
- **\[D\] A player without a camera** stops the port in the three camera functions; the main player and every present player have one.
- **\[D\] The order in `start_orbit`**: the actor's position is written before the angles are calculated, as in the original; it shows only when the calculation stops.
- **\[D\] A body that was not drawn**: `drawn_point` gives `None`; the start of the flight then stays as it was, as in the original.

## Adapter

- The pose the camera leaves is written into the block (+0x148, +0x154) by the original when the mode changes, and into the frame when the cameras are given back; the adapter names the places accordingly.
- `player_camera` gives out the drawn value of `func_800F5EF8` as the port's `CameraRef` (0 to 255).
- **Small numbers (B-10).** The oracle test draws an operand as zero only where a function calculates with it, and only below the magnitude the evidence gives: 1.1e-19 for seven functions (the square is subnormal below it), 1e-30 for five (a product with a
  sine or the frame's time), and 1e-15 for one number, the orbit's distance in `update` (its product with a sine is a coordinate that is squared next). The other 22 functions get every small number and have no mismatch. Evidence: `w3-o0008` ran all functions
  without a filter; 1581 of 102000 cases differed, and each became equal once its small operands were zero. For two cases of `update` that took 1e-18 and 1e-15; `w3-o0009` showed that the distance alone makes the difference. `integration/deviations_sec5.md` has a row for these cases and one for the 25 in which the port stops at the arcsine table and the original before it.
- The cases hold three actors (Terry and two others with drawn ids) with markers. The test steers the messages, the texts, the player's place, the places of the nest and the draws of the volley; the draws end with every place once, so that the search always ends.
- `func_800136E4`, `func_800EEFD4`, `func_800F1574` and the easing functions run as the original's own code; so do the timers, the search for an actor and the message loop.

- **Values of the original's tables (D-W5-108)** are read from the `[[rom]]` words. `scripts/table_values.py` puts the byte tables of `dino/boss.c` together to words and floats and lists every line of the unit's files that holds one of their values; each hit was compared with the literals of the C code. All are literals of the code or chance matches of small and round numbers; the one other hit, an animation in the oracle test, was replaced before the final round.

## Declarations added

- Core: `playback::play_animation_without_transition` with the private `play_entry` and `AnimationEntryFlags::with` (`playback.rs`, with a unit test); `Message::PARTY_DEFEATED` (`messages.rs`; already on main with `dragon_brothers`, the same line).
- Content: `pub mod terry` in `actors/bosses.rs`, the field `terry` of the bosses' content (`state.rs`), `terry::messages::TALK_REQUEST` (0x31).
- `port_tests/src/lib.rs`: the module and its `MODULES` row.
- `integration/`: `mapping.toml` (34 of 39, `in_progress`), `types.toml` (8 types), `lib_rs.txt`, `deviations.md`, `deviations_sec5.md`.

## Tests and checks

- Oracle: `w3-o0010` on the final test: 34 functions with 3000 cases each, 102000 cases, 0 mismatches. Eight runs in all: `w3-o0001` to `w3-o0004` and `w3-o0006` while the port and the test were finished, `w3-o0008` and `w3-o0009` as the diagnosis of the small numbers, `w3-o0010` as the last. The shared animation core was run with `actors_framework_animation` in `w3-o0006` (`func_80102424`, 607 cases, 0 mismatches).
- Unit tests: 10 in `terry::tests`. They cover what the oracle cannot see: the descriptor's hooks; the change of state (the oracle's stub of the animation leaves the state as it is); the cut to the beaten Terry; the flags beside those of the four eggs (the oracle's stub answers with the four bits asked for); a volley without shots; a camera mode nobody sets; the last bits of the yaw behind Terry; the side of the camera at half a degree; and the body that was not drawn.
- Mutation: closing job `w3-0011` over the whole list: 943 mutants, 931 caught by the oracle, 10 by unit tests, 2 equivalent (d800, p07), no survivor, no build error. Of the 931, 883 verdicts were carried over from the parts `w3-0006` to `w3-0010` (same sources) and 47 of those parts ran again as a check with the same result; no alarm. Source hash of the result = source hash of the final tree: yes (`reports/` excluded). The list: 927 generated mutants, frozen, and 23 appended by hand; 7 generated ones did not compile and are left out for their copies. The first part had run before as `w3-0004` and was run again after a change of the oracle test. One target per function; a mutant asks its own function first, then the callers. `main_camera_pose` holds nothing the generator's operators fit, so its two mutants (p14, p15) are written by hand; seven mutants did not compile and have compiling copies: d004 and d005 (p16, p17), d612, d699, d700, d703 and d704 (p18 to p22). Five mutants survived the oracle and are caught by unit tests written for them: d391 (the mask of the four eggs), d603 (half a turn back instead of on: the same angle, other last bits above 180 degrees), d679 (a volley without shots), d742 (a camera mode nobody sets) and d774 (the camera less than one degree beside Terry's own yaw). p14 (position and rotation of `main_camera_pose` exchanged) is caught through `set_camera_mode`, which stores both: the adapter does not compare the function's own result. d800 is equivalent: `has_arrived` is overwritten while the camera blends, and otherwise clears a flag that is clear already.
- Lints: `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings` and `cargo doc --workspace --no-deps` with `-D warnings` in both repositories, `gen_world_forwarding.py --check` and `check_mapping.py tree`: all clean on the final tree.
- Gate: `gate_full.sh 3 --no-stamp`, see the final message.
