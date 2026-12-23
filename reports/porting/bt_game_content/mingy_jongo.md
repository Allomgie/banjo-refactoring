## Findings: bt_game_content::actors::bosses::mingy_jongo (wave 5, unit 5b-5 U2)

Mingy Jongo, the Cloud Cuckooland boss: the boss's 25 functions of `overlays/ch/evilmumbo.c` (12,300 B). It is one kind (actor 0x37C, overlay 426). The TU's other 20 functions (spell, arena prop, flash) belong to the unit `mingy_jongo_parts`, so the TU stays `in_progress`.

| TU | Rust | Functions | Compared | Cases | Mismatches |
|---|---|---|---|---|---|
| `overlays/ch/evilmumbo.c` | `actors::bosses::mingy_jongo` | 25 of 45 (the descriptor's getter as `entry`, compared by its hooks) | 28 entry lines (`update` with 4 animation ids) | 42000 | 0 |

### The port

- **Files.**
  - New: `crates/bt-game-content/src/actors/bosses/mingy_jongo.rs` and `mingy_jongo/tests.rs`.
  - `actors/bosses.rs`: `pub mod mingy_jongo`, the bundle `BossesWorld` and the family's list `boss_kinds` (the first boss, so the list is new).
  - `state.rs`: `Content::bosses` gets the field `mingy_jongo: MingyData`.
  - `actor_ids.rs`: `MINGY_JONGO` 0x37C, `MINGY_JONGO_SPELL` 0x37D, `MINGY_JONGO_ARENA_PROP` 0x37E, `MINGY_JONGO_FLASH` 0x380.
- **Shared core items added** (D-W5-78):
  - `TerritoryFlags::territory_bit_22` and its setter, named by storage (D-W5-9, P1-17); 5c-1 uses the same bit.
  - `Message::PARTY_DEFEATED` (0x9F; M2, D-W5-71). 5b-6's dragon_brothers (w2) adds the same constant. The sender `states::die` keeps its private constant until 5b-4's unit.
- **Kind pattern.** `ActorInfo` with first_update, update, follow-path, on_remove, on_message and draw hooks, and the standard handlers (`HandlersRef::DAMAGEABLE`). Data block 0 is `MingyJongo`, the typed local block `MingyLocal`. The descriptor is `KindDataRef` overlay 426, offset 0x4460 (D-W5-42).
- **Services** (rule 19a): the narrow trait `MingyServices: ActorWorld + ContentWorld`, with the bundle `MingyWorld`. Direct calls are only those bound by `ActorWorld` or less: the spawns, the collidable bits, the draw layer, the deletion mark, the player sense, the notice. One line per method (original, meaning, port item, bound):

- `fetch_data_block`: `func_80100094`: fetches the actor's data block `slot`; the typed block is then read from the actor (the original asks for it where it uses it).
- `has_expression_block`: `func_80100094`: whether the actor has a block in the expression's slot.
- `frame_delta`: `func_800D8FF8`: the time of the last frame (`FrameTime::delta`; bound `EngineWorld`).
- `frame_masked`: `func_8001210C`: the frame counter masked (`FrameCounter::masked`; bound `EngineWorld`).
- `next_unit`: `func_800DC0C0`: a float in 0 to 1 (`Rng::next_unit`; bound `EngineWorld`).
- `next_int_in`: `func_800DC128`: an integer from `low` up to `high` (`Rng::next_int_in`; bound `EngineWorld`).
- `next_float_in`: `func_800DC178`: a float between two bounds (`Rng::next_float_in`; bound `EngineWorld`).
- `chance`: `func_800DC298`: true with a probability (`Rng::chance`; bound `EngineWorld`).
- `progress_flag`: `func_800DA298`: whether a progress flag is set (`Progress::get`; bound `ProgressWorld`).
- `set_progress_flag`: `func_800DA544`: sets a progress flag (`Progress::set`; bound `ProgressWorld`).
- `clear_progress_flag`: `func_800DA524`: clears a progress flag (`Progress::clear`; bound `ProgressWorld`).
- `replace_progress_flag`: `func_800DA9E4`: sets or clears a progress flag and returns what it was (`Progress::replace`; bound `ProgressWorld`).
- `is_spawned`: `func_800D0A9C`: whether a collectible has spawned (`registry::is_spawned`; bound `CollectibleServices`).
- `spawn_collectible`: `func_800D1000`: spawns a collectible (`registry::spawn_collectible`; bound `CollectibleServices`).
- `in_replay_mode`: `func_800D395C`: whether the game replays a finished fight (`SessionWorld::in_replay_mode`; bound `SessionWorld`).
- `unlock_frontend_entry`: `_gcfrontend_entrypoint_9`: unlocks an entry of the frontend's replays (`SessionWorld::unlock_frontend_entry`; bound `SessionWorld`).
- `leave_replay_entry`: `_gcfrontend_entrypoint_10`: leaves the replay entry (`SessionWorld::leave_replay_entry`; bound `SessionWorld`).
- `restart_replay_entry`: `_gcfrontend_entrypoint_11`: restarts the replay entry (`SessionWorld::restart_replay_entry`; bound `SessionWorld`).
- `ending_cutscene_runs`: `_glcutDll_entrypoint_20`: whether the ending cutscene runs (`director::ending_cutscene_runs`; bound `DirectorBounds`).
- `show_intro_text`: `_chintrotext_entrypoint_1`: shows an intro text (`intro_text::show_intro_text`; bound `IntroTextBounds`).
- `show_map_intro_text`: `_chintrotext_entrypoint_2`: shows the map's intro text; whether it did (`intro_text::show_map_intro_text`; bound `IntroTextBounds`).
- `show_counter`: `func_800D2498`: shows a HUD counter (`ui::show_counter`; bound `UiState + UiWorld`).
- `set_theme_phase`: `func_800FDC28`: sets the phase of the music's theme (`Theme::set_theme_phase`; bound `MusicWorld`).
- `start_dialog_without_choice`: `func_800C05B8`: starts a dialog without a choice hook; the dialog's number (`dialog::start_dialog_without_choice`; bound `DialogState + DialogWorld`).
- `main_player`: `func_800F54E4`: the main player (`Roster::main`; bound `PartyWorld`).
- `in_class_2`: `func_800F6C88`: whether a player's state is of class 2 (`api::state::in_class_2`; bound `PlayersState`).
- `set_player_camera_target`: `_plcamera_entrypoint_9`: aims a player's camera at a point; false once it is there (`player_camera::set_player_camera_target`; bound `PlayerCameraServices`).
- `force_camera`: `func_800F4AF4`: forces a player's camera into a mode (`player_control::force_camera`; bound `CameraState + CameraWorld + PlayerWorld`).
- `clear_forced_camera`: `func_800F4B20`: lets a player's forced camera go (`player_control::clear_forced_camera`; bound `CameraState + CameraWorld + PlayerWorld`).
- `reset_main_camera`: `func_800A51C0`: resets the main camera (`facades::reset_main_camera`; bound `CameraWorld + PlayerWorld + PartyWorld`).
- `main_enter_pod`: `_capod_entrypoint_2`: puts the main camera into a pod (`pod::main_enter_pod`; bound `PodWorld`).
- `main_leave_pod`: `_capod_entrypoint_3`: takes the main camera out of its pod (`pod::main_leave_pod`; bound `PodWorld`).
- `main_start_node_camera`: `_capod_entrypoint_6`: starts a node camera on the main camera's pod (`pod::main_start_node_camera`; bound `PodWorld`).
- `main_set_dialog_shot`: `_capod_entrypoint_7`: the pod's dialog shot (`pod::main_set_dialog_shot`; bound `PodWorld`).
- `main_set_pod_camera_kind`: `_capod_entrypoint_8`: the pod's camera kind (`pod::main_set_pod_camera_kind`; bound `PodWorld`).
- `dialog_camera_takes`: `_gcdialogcamera_entrypoint_0`: whether the pod's dialog camera does not take a shot (`dialog::camera::dialog_camera_takes`; bound `DialogCameraBounds`).
- `set_shot_scaled`: `_gcdialogcamera_entrypoint_3`: the dialog camera's framing, scaled (`dialog::camera::set_shot_scaled`; bound `DialogCameraBounds`).
- `set_shot_position`: `_gcdialogcamera_entrypoint_4`: the dialog camera's position (`dialog::camera::set_shot_position`; bound `DialogCameraBounds`).
- `aim_at`: `_gcdialogcamera_entrypoint_6`: aims the pod at a marker's actor (`dialog::camera::aim_at`; bound `DialogCameraBounds`).
- `place_at_player`: `_gcdialogcamera_entrypoint_8`: puts the dialog camera at the player (`dialog::camera::place_at_player`; bound `DialogCameraBounds`).
- `main_player_reset_drone_walk`: `func_8008F8B0`: lets the main player's drone walk start again (`main_player_reset_drone_walk`; bound `PartyWorld + BySlotWorld`).
- `main_player_set_drone_byte_04`: `func_8008F8D8`: the main player's drone's first option byte (`main_player_set_drone_byte_04`; bound `PartyWorld + PlayerWorld`).
- `main_player_set_drone_on_arrival`: `func_8008F904`: the hook the main player's drone calls on arrival, and its argument (`main_player_set_drone_on_arrival`; bound `PartyWorld + PlayerWorld`).
- `main_player_set_drone_byte_05`: `func_8008F938`: the main player's drone's second option byte (`main_player_set_drone_byte_05`; bound `PartyWorld + PlayerWorld`).
- `main_player_walk_to`: `func_8008F990`: makes the main player walk to a target (`main_player_walk_to`; bound `PartyWorld + StateMachineWorld`).
- `main_player_can_talk_on_button`: `func_8008FA60`: whether the main player may talk on the button (`main_player_can_talk_on_button`; bound `PartyWorld + PlayerWorld`).
- `main_player_push_out_of_cylinder`: `func_8008FB10`: pushes the main player out of a cylinder (`main_player_push_out_of_cylinder`; bound `PartyWorld + PlayerWorld`).
- `main_player_has_transformation_in`: `func_80090178`: whether the main player is one of the forms of a mask (`main_player_has_transformation_in`; bound `PlayersState`).
- `main_player_stable`: `func_80090248`: whether the main player stands still in a stable state (`main_player_stable`; bound `PlayersState`).
- `set_main_player_control_lock`: `func_80090708`: sets the main player's control lock (`set_main_player_control_lock`; bound `PartyWorld + PlayerWorld`).
- `main_player_set_control_lock_at`: `func_80090734`: locks the main player's control, facing a target (`main_player_set_control_lock_at`; bound `PartyWorld + PlayerWorld`).
- `push_control_mask`: `func_800F4CEC`: pushes a control mask of a player (`ControlMaskStack::push` of the player's state; bound `PlayersState`).
- `pop_control_mask`: `func_800F4CC0`: pops a player's control mask (`ControlMaskStack::pop`; bound `PlayersState`).
- `can_talk_face_to_face`: `_subaddiedialog_entrypoint_3`: whether the player may talk and the actor and the player face each other (`kit::talk::can_talk_face_to_face`; bound `ActorWorld + PlayerWorld + PartyWorld`).
- `play_one_shot`: `_subaddieaudioquick_entrypoint_2`: plays a one-shot sound of the actor (`kit::audio::play_one_shot`; bound `ActorWorld + SoundWorld`).
- `play_one_shot_at`: `_subaddieaudioquick_entrypoint_3`: plays a one-shot sound once the actor's animation has passed a time (`kit::audio::play_one_shot_at`; bound `AnimationWorld + SoundWorld`).
- `play_one_shot_at_any`: `_subaddieaudioquick_entrypoint_4`: plays a one-shot sound for the first time of a list the actor's animation has passed (`kit::audio::play_one_shot_at_any`; bound `AnimationWorld + SoundWorld`).
- `update_loop_sound`: `_subaddieaudioloop_entrypoint_4`: starts, keeps or stops the actor's loop sound (`kit::audio::update_loop_sound`; bound `ActorWorld + SoundWorld`).
- `play_packed_positional_sound`: `func_800C4140`: plays a packed sound at a position (`SoundWorld::play_packed_positional_sound`; bound `SoundWorld`).
- `play_positional_sound_later`: `func_800C9C70`: plays a sound at a position after a delay (`cutscene::play_positional_sound_later`; bound `EngineWorld + SoundWorld`).
- `play_animation`: `func_80102424`: plays an entry of the kind's animation table, which is also the state (`animation::playback::play_animation`; bound `AnimationWorld + EngineWorld`).
- `has_passed`: `func_80101E14`: whether the actor's animation has passed a time (`animation::playback::has_passed`; bound `AnimationWorld`).
- `is_stopped`: `func_80101DDC`: whether the actor's animation has stopped (`animation::playback::is_stopped`; bound `AnimationWorld`).
- `first_passed`: `func_80101E4C`: the first of the times the actor's animation has passed (`animation::playback::first_passed`; bound `AnimationWorld`).
- `animation_timer`: `func_80101F24`: the animation's time (`animation::playback::timer`; bound `AnimationWorld`).
- `set_animation_timer`: `func_80101EE4`: sets the time of the actor's animation (`animation::playback::set_timer`; bound `AnimationWorld`).
- `set_duration`: `func_80101CDC`: sets the duration of the actor's animation (`animation::playback::set_duration`; bound `AnimationWorld`).
- `animation_id`: `func_801022E4`: the id of the animation the actor plays (`animation::playback::animation_id`; bound `AnimationWorld`).
- `set_model_keeping_animation`: `func_801032B0`: sets the actor's model, keeping its animation (`model::set_model_keeping_animation`; bound `ResourceWorld`).
- `acquire_expression`: `_suexpression_entrypoint_7`: makes the actor's expression block in a slot for a model (`Actor::acquire_expression`, which needs the tables of `ExpressionWorld`).
- `set_expression_presets`: `func_80100094` and `_suexpression_entrypoint_4`: the presets of the actor's expression block (`ExpressionBlock::set_presets`, which needs the tables of `ExpressionWorld`).
- `set_expression_limits`: `func_80100094` and `_suexpression_entrypoint_12`: the limits of the look of the actor's expression block (`ExpressionBlock::set_look_limits`; D-W5-52: the block is the handle table's).
- `update_expression`: `func_80100094` and `_suexpression_entrypoint_10`: one frame of the actor's expression (`expression::update_expression`; bound `ActorWorld + ExpressionWorld + ModelWorld + EngineWorld + DialogWorld + PlayerWorld`).
- `release_expression`: `_suexpression_entrypoint_8`: releases the actor's expression block of a slot (`Actor::release_expression`; D-W5-52: the original frees the block of the handle table).
- `draw_with_message_setup`: `func_801018A4`: the draw of an actor whose kind sets itself up by message (`model_draw::draw_with_message_setup`; bound `DrawWorld + ManagerWorld`).
- `follow_path`: `func_80105834`: moves an actor along its path (`paths::follower::follow_path`; bound `PathsEnv`).
- `standard_pre_draw`: `func_801015D0`: the standard pre-draw of the actor's model (`model_draw::standard_pre_draw`; bound `DrawWorld`).
- `clear_part_selectors`: `func_800DF3E0`: sets every part selector of the model to 0 (`ModelSettings::clear_part_selectors`; bound `ModelRenderWorld`).
- `set_part_selector`: `func_800DF744`: sets a part selector of the model (`ModelSettings::set_part_selector`; bound `ModelRenderWorld`).
- `drawn_point`: `_subaddieskeleton_entrypoint_2`: a point of the drawn model, `None` when the actor was not drawn in this frame (`kit::skeleton::drawn_point`; bound `ActorWorld + EngineWorld`).
- `map_segment_hit`: `func_800BEF00`: the first surface the segment `from` to `to` meets; `to` becomes the point of the hit and `normal` its normal (`map_query::map_segment_hit`; bound `MapQueryWorld`).
- `props_with_id`: `_gccubesearch_entrypoint_9`: the node props with an id, at most `limit` (`prop_search::props_with_id`; bound `SpatialState + ActorWorld`).
- `add_emitter`: `func_800B53A4`: a new emitter with room for `capacity` particles (`EmitterManager::add`; bound `ParticleWorld`).
- `run_particle_script`: `func_800BABB8`: runs a particle script (`particles::script::run_script`; bound `ParticleWorld`).
- `create_from_script`: `func_800BBCB8`: runs a particle script at a position with a count (`particles::script::create_from_script`; bound `ParticleWorld`).
- `set_velocity_cone`: `func_800BA994`: makes an emitter's velocity a cone (`Emitter::set_velocity_cone`; bound `ParticleWorld`).
- `set_initial_rotation`: `func_800BA77C`: the rotation an emitter's particles start with (`Emitter::set_initial_rotation`; bound `ParticleWorld`).
- `spawn_particles`: `func_800BA22C`: spawns particles of an emitter (`Emitter::spawn`; bound `ParticleWorld`).
- `defer_message`: `func_80108B04`: queues the message `AFTER_LOOP` to an actor (`spawn::defer_message`; bound `DeferredWorld`).
- `exploder_of_message`: `func_80101080` and `func_80106790`: the exploder the message in flight came from (`MessageRegisters::pointer` and `Actors::of_marker`; as the breakables').
- `explode`: `_chexploder_entrypoint_3`: starts an explosion of an actor (`exploder::explode`; bound `ExploderBounds`).
- `set_exploder_speed`: `_chexploder_entrypoint_6`: the speeds the pieces are thrown with (`exploder::set_exploder_speed`; bound `ExploderBounds`).
- `set_exploder_section`: `_chexploder_entrypoint_9`: the shown state of a section of the exploded model (`exploder::set_exploder_section`; bound `ExploderBounds`).
- `keep_exploder_bones`: `_chexploder_entrypoint_10`: keeps the pieces of the listed bones moving (`exploder::keep_exploder_bones`; bound `ExploderBounds`).
- `set_exploder_radius`: `_chexploder_entrypoint_12`: the radius of the pieces' collision sphere (`exploder::set_exploder_radius`; bound `ExploderBounds`).
- `set_exploder_impact_sound`: `_chexploder_entrypoint_13`: the pieces' impact sound (`exploder::set_exploder_impact_sound`; bound `ExploderBounds`).
- `set_exploder_max_bounces`: `_chexploder_entrypoint_14`: how often a piece may bounce (`exploder::set_exploder_max_bounces`; bound `ExploderBounds`).
- `set_exploder_dust`: `_chexploder_entrypoint_15`: the dust of an impact and its scale (`exploder::set_exploder_dust`; bound `ExploderBounds`).
- `set_exploder_model`: `_chexploder_entrypoint_16`: the model of the pieces (`exploder::set_exploder_model`; bound `ExploderBounds`).

### Rule 18: world forwarding

- `python3 tools/gen_world_forwarding.py` was run after the last change of the trait; `--check` is clean. No override row, no config edit, no load row.
- Changed: `crates/bt-game/src/world/forward/content_actors_bosses.rs` (new: the stand-ins of `MingyServices`, 99 `not_ported!` methods) and `forward/mod.rs` (its `mod` line, the bundles `BossesWorld` and `MingyWorld`).

### For W2b (`<Module>Data` types with decomp symbols)

`MingyData` (each field's doc names its symbol, all `_chevilmumbo`):

- Points and framing: `D_8080427C` (arena centre), `D_80804288` (home), `D_80804294` (walk target), `D_808043E4` (dialog framing), `D_808043F4` (dialog position), `D_80804400` (arena prop).
- Sounds (`MingySounds`): `D_80804140`, `414C`, `415C`, `416C`, `4178`, `4184`, `4190`, `4198`, `41A4`, `41C0`, `41D0`, `41DC`, `41E8`, `41F8`, `4244`, `4254`, `426C`, `42F4`.
- Particle scripts (`MingyParticles`): `D_808042A0`, `42D0`, `4304`, `434C`.
- Cue times (`MingyTimes`, without the terminator -1.0): `D_80804388`, `4398`, `43A4`, `43B4`, `43C4`, `43D4`.
- Exploder bones (without the terminator -1): `D_8080440C`, `4414`, `441C`, `4428`, `4430`, `4434`, `4438`, `443C`, `4440`.
- The kind's descriptor: `D_80804460`.

### Integration notes

- `integration/lib_rs.txt`: `pub mod content_actors_bosses_mingy_jongo;`; one `SPEC` constant, MODULES entry `content_actors_bosses_mingy_jongo`.
- `integration/mapping.toml`: one block, `in_progress` (25 of 45). `integration/types.toml`: ten types, all `origin = []`. `integration/deviations.md`: one row (the endless draw). `integration/deviations_sec5.md`: one row (B-10).
- `port_tests/src/content_kind_registration.rs` (shared guard) has a hunk: it walks `boss_kinds` too.
- Merge points with 5b-6 (w2): `Message::PARTY_DEFEATED`, `actors/bosses.rs`.
- Test code: adapter `port_tests/src/content_actors_bosses_mingy_jongo.rs`, test `port_tests/tests/content_actors_bosses_mingy_jongo.rs`, spec `verification/specs/bt_game_content/actors/bosses/mingy_jongo.toml`.

### Deviations and equivalence decisions

- **\[O9\] The spawn-point draw.** Without a point that qualifies the original draws for ever; the port panics "mingy jongo: no spawn point qualifies" (Q-5b5-16, P1-12). It tests the points without drawing, so the draws stay the original's whenever one qualifies.
- **\[D\] Spawns through NULL** (P1-11): the three spawns of `AFTER_LOOP` panic on `None`.
- **\[D\] C4.** `leave_pod` passes `false`; the original calls the pod's leave with 0.
- **\[D\] C8.** The walk's pace is the constant `WALK_SPEED` = 200.0 as `WalkPace::Speed`.
- **\[O1\]** The block's bytes that are only set to 0 and 1 are `bool` (`staff_glow`, `disguise_shown`, `health_shown`, `retry`).
- **B-10**: `turn_to_target`, `settle_on_floor`, `sparks`, `scorch` and `update` have the special values off, with the reason in the spec.

### Verification

- Unit tests: 18 pass (`actors::bosses::mingy_jongo`).
- Oracle:
  - w18-o0001 to o0006 found faults of the spec and the adapter only, none of the port: the spec's syntax; a stub under which the original's `track_forced_camera` and `force_player_camera` call each other without end; callees missing from the allow list; the bone lists 4, 5 and 7, which hold the same bones and are told apart by the part lost last; floor normals longer than a unit vector.
  - w18-o0007 was cancelled for lint fixes. w18-o0008 left 10 cases of `settle_on_floor` and `scorch` that differ by subnormals near 1e-39 (B-10; special values off since then).
  - After the first mutation chunk the test steers three of four cases (`steer`): the scene step a state waits for, animation times at the values the code compares to, a coin of 0, a drop that has just landed, and messages with arguments their answer knows. w18-o0009 stopped in that helper itself (no block in the removal's NULL cases); its 25 entries before that had 0 mismatches. w18-o0011 ran the three entries left: 0 mismatches.
  - The baseline of w18-0006 found one more subnormal sum, in `sparks` (B-10; special values off since then).
  - After the first full mutation round the steering also covers the peel's counter around its steps, a cast that is over, a drop that stands still or rises, the pause's end at the health limit, the player at the retry's lowest height, and the times from and until which a shot hits him.
  - w18-o0012, all 28 entries (1500 cases each) and `content_kind_registration`: 0 traps, 0 mismatches.
- Mutation:
  - First rounds (w18-0002, 0003, 0007, 0008): the survivors were rare pairs of values, boundaries and hooks; the steering and the unit tests close them. None showed a fault of the port.
  - w18-0010, 0012 and 0013 (884 mutants) left two real survivors, both exact boundaries (`peel` at frame 0, `explode_away` at a timer of 0); two unit tests close them, so the round was run again.
  - Final round, 901 mutants in 167 items, four tickets on the final tree (source hash of the result = source hash of the final tree: yes for each): 899 caught (874 by the oracle, 2 by a panic of the registration test, 23 by unit tests), 2 equivalent as expected, 0 survivors, 0 build errors. w18-0014: 226 of 226 caught; w18-0015: 224 of 225, 1 equivalent; w18-0016: 224 of 225, 1 equivalent; w18-0017: 225 of 225.
  - Equivalent (2): the store of `CameraMode::PLAYER` in `track_forced_camera` (`force_player_camera` stores `FORCED` for both and reads the mode only to leave the pod for the node and dialog cameras); alpha 256 in place of 255 (`set_alpha_clamped` clamps to 255).
  - The list is generated (`scratch/gen_mutants.py`) and was generated again after each round, not frozen: its ids differ from round to round, so only the final round counts. Mutants that did not build were replaced by compiling copies (an index one down, a negated `matches!`, a whole chain removed). Left out: the length of the array of parts, and the removal of a constant or of a `let` line, for which nothing else compiles.
- `rest_fns.py`: 25 ported, 0 open for this unit.
- Coverage gaps (rule 20):
  - The message `AFTER_LOOP` is not among the cases, because its spawns need the whole spawn machinery. Unit tests cover its three spawns.
  - The spawn-point search answers no props in the cases. A unit test covers the copy of the places.
  - The camera look's stub fails once, then holds (`values = [0, 1]`), since a look that always fails recurses without end in both programs.
- Lints: fmt (both repositories), clippy `-D warnings` (bt_game_content all targets; the port_tests test), rustdoc `-D warnings`, `lint_port.py` 0 findings, `check_mapping.py tree` 0 problems, `gen_tu_map.py --check`, `gen_world_forwarding.py --check` and `types_classify.py --check` clean.
- Process: no git.
