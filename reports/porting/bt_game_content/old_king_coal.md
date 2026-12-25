## Findings: bt_game_content::actors::bosses::old_king_coal (wave 5, unit 5b-7)

Old King Coal, the boss in Chuffy's boiler, and the three pieces he throws: 49 functions, the whole TU `overlays/ch/boiler/boss.c`.

| TU | Rust | Functions | Compared | Cases | Mismatches |
|---|---|---|---|---|---|
| `overlays/ch/boiler/boss.c` | `actors::bosses::old_king_coal`, `old_king_coal::pieces` | 49 of 49 | 49 entries | 147000 | 0 |

### The port

- **Files.** New: `crates/bt-game-content/src/actors/bosses/old_king_coal.rs`, `old_king_coal/pieces.rs`, `old_king_coal/tests.rs`.
- **Local hunks in `bt_game_content`:** `actor_ids.rs` (`OLD_KING_COAL` and its three pieces), `state.rs` (`Bosses.old_king_coal`), `actors/bosses.rs` (module, `BossesWorld`, `old_king_coal_kinds()` in `boss_kinds`). The arena door and the furnace fire have their ids on main.
- **Core items added,** each with a unit test:
  - `MarkerPacked::marker_bit_11` and `set_marker_bit_11` (M3, D-W5-74), beside bits 12 and 13.
  - `Marker::hit_test_parts` and `set_hit_test_parts` (M4, D-W5-72). `subsystems/collision/cube_props.rs` uses it. `subsystems/collision/area.rs` (line 175) reads the same bits by hand and is unchanged: a possible clean-up.
- **Rule 19a:** one narrow trait, `OldKingCoalServices: ActorWorld + ContentWorld`. No new HandlersRef, TimerExpiry or CustomHitsRef.

#### Services (original, meaning, port item, bound)

- `progress_flag`: `func_800DA298`: whether a progress flag is set (`Progress::get`; bound `ProgressWorld`).
- `set_progress_flag`: `func_800DA544`: sets a progress flag (`Progress::set`; bound `ProgressWorld`).
- `clear_progress_flag`: `func_800DA524`: clears a progress flag (`Progress::clear`; bound `ProgressWorld`).
- `step_timer`: `func_800D9078`: counts a timer down by the frame's time; whether it ran out (`FrameTime::step_timer`; bound `EngineWorld`).
- `next_float_in`: `func_800DC178`: a float between two bounds (`Rng::next_float_in`; bound `EngineWorld`).
- `chance`: `func_800DC298`: true with a probability (`Rng::chance`; bound `EngineWorld`).
- `request_rumble`: `func_800187B4`: a rumble of a controller's channel that goes from one intensity to another (`Rumble::request`; bound `EngineWorld`).
- `request_constant`: `func_80018820`: a constant rumble (`Rumble::request_constant`; bound `EngineWorld`).
- `ending_cutscene_runs`: `_glcutDll_entrypoint_20`: whether the ending cutscene runs (`cutscene::director::ending_cutscene_runs`; bound `DirectorBounds`).
- `in_replay_mode`: `func_800D395C`: whether the replay menu started the fight (`SessionWorld::in_replay_mode`).
- `unlock_frontend_entry`: `_gcfrontend_entrypoint_9`: unlocks an entry of the replay menu (`SessionWorld::unlock_frontend_entry`).
- `leave_replay_entry`: `_gcfrontend_entrypoint_10`: leaves the replay (`SessionWorld::leave_replay_entry`).
- `restart_replay_entry`: `_gcfrontend_entrypoint_11`: starts the replay again (`SessionWorld::restart_replay_entry`).
- `show_map_intro_text`: `_chintrotext_entrypoint_2`: shows the map's name (`intro_text::show_map_intro_text`; bound `IntroTextBounds`).
- `show_intro_text`: `_chintrotext_entrypoint_1`: shows a line of a string file as an intro text (`intro_text::show_intro_text`; bound `IntroTextBounds`).
- `show_counter`: `func_800D2498`: shows a counter of the HUD (`ui::show_counter`; bound `UiState + UiWorld`).
- `spawn_collectible`: `func_800D1000`: spawns a collectible once the actors have run (`registry::spawn_collectible`; bound `CollectibleServices`).
- `start_timer`: `func_800CE8D8`: starts a game timer (`timers::start_timer`; bound `TimerState`).
- `enable_timer`: `func_800CE88C`: counts the enable count of a game timer up, or down (`timers::enable_timer`; bound `TimerState`).
- `timer_running`: `func_800CEAA8`: whether a game timer runs (`timers::timer_running`; bound `TimerState`).
- `timer_expired`: `func_800CEAD0`: whether a game timer has run out (`timers::timer_expired`; bound `TimerState`).
- `dialog_active`: `func_800C0638`: whether a dialog runs (`Dialog::active`; `DialogWorld::dialog_active`).
- `start_dialog`: `_subaddiedialog_entrypoint_11`: starts a dialog (`talk::start_dialog`; bound `DialogWorld`).
- `main_player`: `func_800F54E4`: the main player (`Roster::main`; bound `PartyWorld`).
- `force_state`: `func_800F608C`: brings a player into a state (`requests::force_state`; bound `SendBounds`).
- `place`: `func_800F8294`: places a player (`lifecycle::place`; bound `PlayersState + LifecycleWorld + CameraWorld`).
- `set_control_lock`: `func_800F82D4`: locks or frees a player's control (`Player::set_control_lock`; bound `PlayersState`).
- `set_control_lock_at`: `func_800F8300`: locks a player's control, turned to a point (`Player::set_control_lock_at`; bound `PlayersState`).
- `reset_drone_walk`: `func_800F497C`: lets a player's drone walk start again (`Drone::reset_walk`; bound `PartyWorld`).
- `set_drone_byte_04`: `func_800F49A8`: a player's drone's pass-through byte (`Drone::set_pass_through`; `PlayerWorld::set_drone_byte_04`).
- `set_drone_on_arrival`: `func_800F49D4`: the hook a player's drone calls on arrival, and its argument (`Drone::set_on_arrival`; `PlayerWorld::set_drone_on_arrival`).
- `walk_to`: `func_800F4A58`: has a player's drone walk to a target (`drone::walk_to`; bound `DroneBounds + PlayerPositionWorld`).
- `push_out_of_cylinder`: `func_800F4EC8`: pushes a player out of a cylinder (`push_out_of_cylinder`; bound `PlayersState + BySlotServices`).
- `querier`: `func_800CB854`: who asks the collision now (`collision::querier`; bound `CollisionState`).
- `reset_main_camera`: `func_800A51C0`: resets the main camera (`facades::reset_main_camera`; bound `CameraWorld + PlayerWorld + PartyWorld`).
- `force_camera`: `func_800F4AF4`: forces a player's camera into a mode (`player_control::force_camera`; bound `CameraState + CameraWorld + PlayerWorld`).
- `clear_forced_camera`: `func_800F4B20`: lets a player's forced camera go (`player_control::clear_forced_camera`; bound `CameraState + CameraWorld + PlayerWorld`).
- `player_dynamic_mode`: `_plcamera_entrypoint_10`: the mode of a player's dynamic camera (`player_camera::player_dynamic_mode`; bound `PlayerCameraServices`).
- `set_player_camera_target`: `_plcamera_entrypoint_9`: aims a player's camera at a point; false once it is there (`player_camera::set_player_camera_target`; bound `PlayerCameraServices`).
- `set_player_sway_reference`: `func_800F5EF8`, `func_80110014` and `func_80116088`: the point a player's dynamic camera sways about (`player_control::player_camera`, `controller::dynamic` and `components::set_sway_reference`; bound `CameraState + PlayerWorld`).
- `start_shake_at`: `func_800E1610`: a camera shake that starts at a point (`shakes::start_shake_at`; bound `CameraWorld`). The shake's handle has no reader here.
- `main_enter_pod`: `_capod_entrypoint_2`: puts the main camera into a pod (`pod::main_enter_pod`; bound `PodWorld`).
- `main_leave_pod`: `_capod_entrypoint_3`: takes the main camera out of its pod (`pod::main_leave_pod`; bound `PodWorld`).
- `main_start_node_camera`: `_capod_entrypoint_6`: starts the shot of a node in the pod (`pod::main_start_node_camera`; bound `PodWorld`).
- `main_set_dialog_shot`: `_capod_entrypoint_7`: a dialog's shot and its variant (`pod::main_set_dialog_shot`; bound `PodWorld`).
- `main_set_pod_camera_kind`: `_capod_entrypoint_8`: which camera the pod has (`pod::main_set_pod_camera_kind`; bound `PodWorld`).
- `dialog_camera_takes`: `_gcdialogcamera_entrypoint_0`: whether the dialog's camera takes a shot (`dialog::camera::dialog_camera_takes`; bound `DialogCameraBounds`).
- `set_shot_scaled`: `_gcdialogcamera_entrypoint_3`: the box the dialog's camera frames the speaker with (`dialog::camera::set_shot_scaled`; bound `DialogCameraBounds`).
- `set_shot_position`: `_gcdialogcamera_entrypoint_4`: where the speaker is (`dialog::camera::set_shot_position`; bound `DialogCameraBounds`).
- `set_shot_direction`: `_gcdialogcamera_entrypoint_5`: how the speaker is turned (`dialog::camera::set_shot_direction`; bound `DialogCameraBounds`).
- `place_at_player`: `_gcdialogcamera_entrypoint_8`: the player as the dialog's second participant (`dialog::camera::place_at_player`; bound `DialogCameraBounds`).
- `props_with_id`: `_gccubesearch_entrypoint_9`: the props with an id, at most `max` (`prop_search::props_with_id`; bound `SpatialState + ActorWorld`).
- `defer_message`: `func_80108B04`: sends the actor [`Message::AFTER_LOOP`] once the actors have run (`spawn::defer_message`; bound `DeferredWorld`).
- `defer_call`: `_chbaddiesetup_entrypoint_5`: queues a call of a hook with words after the actors have run (`DeferredCalls::push`; bound `DeferredWorld`).
- `spawn_bouncing`: `_chbaddiesetup_entrypoint_10`: spawns something that bounces off at an angle (`deferred::spawn_bouncing`; bound `PhysicsWorld`).
- `cool_furnace`: `_chboilerid_entrypoint_5`: lets the furnace cool down (`furnace_fire::cool_furnace`; bound `FurnaceEnv`).
- `heat_furnace`: `_chboilerid_entrypoint_6`: heats the furnace for a time (`furnace_fire::heat_furnace`; bound `FurnaceEnv`).
- `explode_model`: `_chexploder_entrypoint_5`: has a model explode (`exploder::api::explode_model`; bound `ExploderBounds`).
- `set_exploder_radius`: `_chexploder_entrypoint_12`: the radius of the debris' collision (`exploder::api::set_exploder_radius`; bound `ExploderBounds`).
- `play_animation`: `func_80102424`: plays an entry of the kind's animations, which becomes the actor's state (`playback::play_animation`; bound `AnimationWorld + EngineWorld`).
- `is_stopped`: `func_80101DDC`: whether the actor's animation has ended (`playback::is_stopped`; bound `AnimationWorld`).
- `has_passed`: `func_80101E14`: whether the animation has just passed a time (`playback::has_passed`; bound `AnimationWorld`).
- `animation_timer`: `func_80101F24`: the animation's time, 0 to 1 (`playback::timer`; bound `AnimationWorld`).
- `set_duration`: `func_80101CDC`: how long the animation takes (`playback::set_duration`; bound `AnimationWorld`).
- `entry_duration`: `func_8010203C`: how long an entry of the kind's animations takes (`playback::entry_duration`; bound `AnimationWorld`).
- `follow_path`: `func_80105834`: moves an actor along its path (`paths::follower::follow_path`; bound `PathsEnv`).
- `set_path_speed`: `func_80105A9C`: the speed on the path (`paths::follower::set_path_speed`; bound `ActorWorld + PathState`).
- `path_speed`: `func_80105AC4`: the same, to read (`paths::follower::path_speed`; bound `ActorWorld + PathState`).
- `set_snap_to_floor`: `func_80105BAC`: the path follower keeps the actor on the floor (`paths::follower::set_snap_to_floor`; bound `ActorWorld + PathState`).
- `shake`: `_subaddieDll_entrypoint_7`: shakes the actor (`kit::util::shake`; bound `ActorWorld + EngineWorld`).
- `acquire_expression`: `_suexpression_entrypoint_7`: gives the actor an expression block for a model (`Actor::acquire_expression`, which needs the tables of `ExpressionWorld`).
- `release_expression`: `_suexpression_entrypoint_8`: frees the actor's expression block (`Actor::release_expression`; D-W5-52: the original's block lies in the handle table).
- `ignore_dialog_once`: `func_80100094` with `_suexpression_entrypoint_9`: the expression does not follow the dialog in this frame (`ExpressionBlock::ignore_dialog_once` of `Actor::expression`; D-W5-52).
- `update_expression`: `func_80100094` with `_suexpression_entrypoint_10`: a frame of the expression (`expression::update_expression`; bound `ActorWorld + ExpressionWorld + ModelWorld + EngineWorld + DialogWorld + PlayerWorld`).
- `play_one_shot`: `_subaddieaudioquick_entrypoint_2`: plays a sound once at a point (`kit::audio::play_one_shot`; bound `ActorWorld + SoundWorld`).
- `play_one_shot_at`: `_subaddieaudioquick_entrypoint_3`: plays a sound once when the animation passes a time (`kit::audio::play_one_shot_at`; bound `AnimationWorld + SoundWorld`).
- `play_one_shot_at_any`: `_subaddieaudioquick_entrypoint_4`: the same for the first time of a list that ends with -1 (`kit::audio::play_one_shot_at_any`; bound `AnimationWorld + SoundWorld`).
- `update_loop_sound`: `_subaddieaudioloop_entrypoint_4`: keeps the actor's looping sound going or ends it (`kit::audio::update_loop_sound`; bound `ActorWorld + SoundWorld`).
- `play_sound_script`: `func_800C4AF0`: plays a sound script at a point (`SoundWorld::play_sound_script`).
- `set_theme_phase`: `func_800FDC28`: sets the phase of the music's theme (`Theme::set_theme_phase`; bound `MusicWorld`).
- `add_emitter`: `func_800B53A4`: a new emitter with room for some particles (`EmitterManager::add`; bound `ParticleWorld`).
- `run_particle_script`: `func_800BABB8`: runs a particle script on an emitter, on none to make one (`ParticleWorld::run_particle_script`).
- `create_from_script`: `func_800BBCB8`: some particles of a script on an emitter of their own (`particles::script::create_from_script`; bound `ParticleWorld`). The emitter has no reader here.
- `spawn_particles`: `func_800BA22C`: spawns particles of an emitter (`Emitter::spawn`; bound `ParticleWorld`).
- `drawn_point_or_position`: `_subaddieskeleton_entrypoint_3`: a point of the model drawn last, or the actor's position and false (`kit::skeleton::drawn_point_or_position`; bound `ActorWorld + EngineWorld`).
- `model_of`: `func_801039E4`: the model of a marker, made ready to be drawn (`model::model_of`; bound `ResourceWorld`).
- `model_section`: `func_800B2768`: a section of a model, the morphs here (`ModelWorld::model_section`; bound `ModelWorld`).
- `model_vertices`: `func_800B2840`: the vertices of a model (`ModelWorld::model_vertices`; bound `ModelWorld`).
- `vertices_with`: `func_80103CB8`: the vertices the actor draws a model with, the model loaded (`vertices::vertices_with`; bound `ActorWorld + ModelWorld + ModelRenderWorld`).
- `vertices_for`: `func_80103CDC`: the same without loading it (`vertices::vertices_for`; bound `ActorWorld + ModelWorld + ModelRenderWorld`).
- `bone_matrix_count`: `func_800AE0E8`: how many bone matrices a list has, 1 without one (`BoneMatrixList::count_or`; bound `ModelRenderWorld`).
- `apply_morph_weights`: `_dbmorph_entrypoint_3`: applies morphs to an actor's vertices (`ModelRenderWorld::apply_morph_weights`; bound `ModelRenderWorld`).
- `transform_morphed_vertices`: `func_800AE080` with `_dbmorph_entrypoint_4`: moves the morphed vertices with the bones (`ModelRenderWorld::transform_morphed_vertices`; bound `ModelRenderWorld`).
- `standard_pre_draw`: `func_801015D0`: the pre-draw step of the standard draw (`model_draw::standard_pre_draw`; bound `DrawWorld`).
- `set_env_colour`: `func_800DF5D8`: the environment colour of the next draw and its alpha (`ModelRenderWorld::set_env_colour`; bound `ModelRenderWorld`).
- `set_part_selector`: `func_800DF744`: selects what a part of the drawn model shows (`ModelRenderWorld::set_part_selector`; bound `ModelRenderWorld`).

### The camera shots are not mr_patch's `boss_shot`

He holds the camera's pod in three ways: not at all, for his own shots, for a dialog's shots. He uses the pod's entry points 2, 3, 6, 7 and 8; `boss_shot` uses 13 and 14. There is nothing to share.

### Differences of the plan, settled with the C

1. `func_80802730` ends with `_gcdialogcamera_entrypoint_8` (`dialog::camera::place_at_player`); the plan has "shot 1" there.
2. `func_80800030` searches raw node props (`props_with_id`), not the kit's markers; the selector is a field of the prop.
3. `func_80802114`: when the countdown expires the order is phase, sound, state, text.
4. `func_808008B0` answers 1 to `ACTIVATED` and `PARTY_DEFEATED`, 0 to a message it does not know.
5. The morphs: main has `ModelRenderWorld::apply_morph_weights` and `transform_morphed_vertices`, not the words of the entry points.

### The [D] points, settled with the built object

- `func_80800E90` calls `func_80801B88` without arguments: the actor and the attacker are still in the argument registers.
- Several floats go through integer registers and are read as floats by their callee: the rumble of the drop, the length in the sparks, the first footstep's time, the point and the yaw of the bounced spawn, the heating time.
- The table of the three walk speeds is reached through the symbol of its first float; the point typed as an integer is a pointer.
- The functions declared to return an `int` without a `return`: no caller reads a result.

### Rule 18: world forwarding

- `gen_world_forwarding.py` ran after the last change of the trait; `--check` is clean. No config edit, no override row.
- Changed by the generator: `forward/content_actors_bosses.rs` (the stand-ins of `OldKingCoalServices`).

### For W2b (`<Module>Data` types with decomp symbols)

`OldKingCoalData` (all `_chboilerboss`):

| Field | Symbol |
|---|---|
| `dialog_box` | `D_80802AA0` |
| `arm_burst`, `head_burst` | `D_80802AB0`, `D_80802D38` |
| `smoke`, `fire` | `D_80802ACC`, `D_80802D68` |
| `strain_sound`, `throw_sound`, `foot_sound` | `D_80802B08`, `D_80802B14`, `D_80802B20` |
| `hit_sounds` | `D_80802B34`, `D_80802B40` |
| `walk_speeds` | `D_80802B4C`, with the word behind the table |
| `animation_speed`, `attack_times` | `D_80802B58`, `D_80802B5C` |
| `stoke_sound`, `beaten_sound` | `D_80802D2C`, `D_80802D60` |
| `column`, `narrow_column`, `wide_column` | `D_80802D88`, `D_80802DA4`, `D_80802DB0` |
| `dust`, `stomp_dust` | `D_80802DBC`, `D_80802E00` |
| `sparks`, `spark_smoke` | `D_80802E44`, `D_80802E6C` |
| `drop_sound`, `rattle_sound` | `D_80802EA4`, `D_80802EB0` |
| `arm_rattles`, `head_rattles` | `D_80802EC4`, `D_80802ED0` |
| `alarm_sound` | `D_80802EE4` |
| `explosion`, `explosion_sound` | `D_80802EF8`, `D_80802F60` |

### Integration notes

- `integration/lib_rs.txt`: one `pub mod` line. **MODULES entry (one):** `content_actors_bosses_old_king_coal` (`SPEC`, `candidate`). No helper adapter without a SPEC.
- `integration/mapping.toml`: one block, `ported`, with a corrected summary. `integration/types.toml`: eight types; main has none of these names. `integration/deviations.md`: six rows.
- **Descriptor slots left `None`** are named in the module's documentation (D-W5-111).

### Deviations and equivalence decisions

- **Guards (C8)** where the original goes on with something it does not test: the thrown piece that does not spawn, an arena point without its prop, a hit without an attacker, the drawing without a model or without vertices, the explosion without its debris, a piece without its thrower. One row each; a unit test for each.
- **The fourth walking speed (`func_80801584`), no deviation.** The count of lost pieces indexes a table of three speeds. In the game it is 0, 1 or 2 there: `func_808012C8` starts a throw only while its piece's bit is set and never during another throw; the piece clears the bit when its update (`func_80801F44`) first runs, which needs the partner that `func_80801584` sets after the spawn. For a count of 3 the original reads the word behind the table; the port has it as the fourth entry (`D_80802B58`), and the oracle's cases draw all eight patterns of the bits.
- **B-10, tiny numbers:** none. Every entry is at 0 with the smallest normal floats among its cases; no entry has a `b10`.

### Verification

- Unit tests: 17 pass (`actors::bosses::old_king_coal`): the four kinds and their descriptors, the throw in the frame of the health mark, the stoking in the frame of the countdown's end, the player's arrival, the prize above him, a piece that takes itself off once, the thrower as the piece's partner, and one for each guard. Two in `markers.rs` for the core items.
- Oracle: 5 tickets, two of them cancelled.
  - w2-o0001: the four entry points at 0; the other 45 stopped in the bench (the reply cell's layout made a marker of random bytes, which the loader refuses).
  - w2-o0002: cancelled before it ran (the specification had not changed).
  - w2-o0003: 48 entries at 0; `first_update` stopped in the bench (the adapter's world had no array of node props).
  - w2-o0004: cancelled (clippy findings in the test).
  - w2-o0005: green in the final form, 49 entries, 147000 cases, 0 traps, 0 mismatches.
- **Directed cases:** 
  - Every state from 0 to 18; the health at 15 to 17, 30 to 32 and 40 to 42, with each of the eight patterns of the piece bits, and what he last saw above, at and below it.
  - The countdown in every phase and one beyond, its timer running and expired; the attack timer at 0 and just above; a dialog running or not.
  - The furnace as his partner, found near him, and absent.
  - The ending cutscene, the retry flag and the replay, each on and off.
  - The animation's time at 0.149, 0.15, 0.151, 0.499, 0.5, 0.501, 0.699, 0.7 and 0.701; the other marks are answers of the stub `func_80101E14`, on both sides, as every chance draw.
  - The pod's modes 0 to 3; the shots' ends 8, 0x14, 0x13 and others; every text of the end handler.
- Mutation: 606 mutants (238 statements removed, 214 numbers, 117 conditions and arithmetic, 30 booleans, 7 compiling copies), frozen after the first generation, the copies appended. Chunks w2-0001 to w2-0004, last round over the whole job w2-0005: **586 caught by the oracle, 10 caught by a unit test, 2 equivalent, 8 build errors, 0 survived.** 551 of the caught verdicts were carried over from the chunks; 30 more ran again as a check and ended as before. No loops (no `timeout`), no alarm. The sources have not changed since that round.
  - Build errors, each with a compiling counterpart that is caught: m0063 (m0601), m0097 (m0602), m0098 (m0603), m0178 (m0604), m0203 (m0605), m0348 (m0599), m0507 and m0508 (both m0600: the two are the same change once it compiles, the panic replaced by leaving the function).
  - Equivalent, accepted by the coordinator: m0326 (at the edge 0.15 the product is exactly 1.0 in `f32`, the other branch's value) and m0331 (at the edge 0.5 both branches give 1.0).
  - Only a unit test can see: m0093 and m0600 (guards where the original would write through NULL), m0142 (the player's arrival, a call that comes back later), m0479 to m0484 (the prize's deferred call), m0340 (the default branch reads the second morph weight; the oracle's cases set both weights alike, as he always does in play, so the unit test gives two different ones).
- `rest_fns.py`: 49 ported, 0 open.
- Lints: clippy with `-D warnings` (`bt_game_content`, `bt_game_core`, `bt_game` with tests; `port_tests` lib and the test) and `cargo doc -D warnings` (the same crates and `port_tests`) are clean; `lint_port`, `gen_world_forwarding --check`, `gen_tu_map --check`, `types_classify --check`, `check_mapping.py tree` and `cargo fmt --check` in both repositories have no finding; `table_values.py` has only chance hits (small numbers, ids from the C).
- Process: no git.
