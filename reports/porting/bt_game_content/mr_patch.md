## Findings: bt_game_content::actors::bosses::mr_patch (wave 5, unit 5b-8)

Mr. Patch, the inflatable boss in Witchyworld's Big Top: 38 functions, the whole TU `overlays/ch/inflatableboss.c`, with the camera shot that later bosses share.

| TU | Rust | Functions | Compared | Cases | Mismatches |
|---|---|---|---|---|---|
| `overlays/ch/inflatableboss.c` | `actors::bosses::mr_patch`, `mr_patch::boss_shot` | 38 of 38 | 38 entries | 114000 | 0 |

### The port

- **Files.** New: `crates/bt-game-content/src/actors/bosses/mr_patch.rs`, `mr_patch/boss_shot.rs`, `mr_patch/tests.rs`.
- **Local hunks:**
  - `bt_game_content`: `actor_ids.rs` (`MR_PATCH`, `BALLOON_BOMB`, `MR_PATCH_ARENA_DOOR`, `FLIGHT_PAD`), `state.rs` (`Bosses.mr_patch`), `actors/bosses.rs` (module, `BossesWorld`, `mr_patch_kinds()` in `boss_kinds`), `actors/npc.rs` and `actors/npc/conga.rs` (the message that lets the player walk in is reachable; the TU's name in the doc).
  - `bt_game_core`: `Message::TARGET_POINTS` and `ReplyRef::MrPatchTargets` in `actors/framework/messages.rs`, `GameFlag::MR_PATCH_BEATEN` in `subsystems/progress.rs`.
  - `bt_game`: the override `target_points` in `world/forward/overrides/actors_framework/framework_world.rs`.
- **Rule 19a:** two narrow traits, `BossShotServices: ActorWorld` and `MrPatchServices: BossShotServices + ContentWorld`.
- **M8, gaps of the runtime:** they are services methods; none is closed here.
- **Core items added:** the three above. No new HandlersRef, TimerExpiry or CustomHitsRef.

#### Services (original, meaning, port item, bound)

`BossShotServices`:

- `main_enter_pod_with_node_camera`: `_capod_entrypoint_13`: puts the main camera into a pod with a node camera (`pod::main_enter_pod_with_node_camera`; bound `PodWorld`).
- `main_release_pod`: `_capod_entrypoint_14`: releases the main camera's pod (`pod::main_release_pod`; bound `PodWorld`).

`MrPatchServices`:

- `progress_flag`: `func_800DA298`: whether a progress flag is set (`Progress::get`; bound `ProgressWorld`).
- `set_progress_flag`: `func_800DA544`: sets a progress flag (`Progress::set`; bound `ProgressWorld`).
- `clear_progress_flag`: `func_800DA524`: clears a progress flag (`Progress::clear`; bound `ProgressWorld`).
- `frame_delta`: `func_800D8FF8`: the frame's time in seconds (`FrameTime::delta`; bound `EngineWorld`).
- `step_timer`: `func_800D9078`: counts a timer down by the frame's time; whether it ran out (`FrameTime::step_timer`; bound `EngineWorld`).
- `next_float_in`: `func_800DC178`: a float between two bounds (`Rng::next_float_in`; bound `EngineWorld`).
- `ending_cutscene_runs`: `_glcutDll_entrypoint_20`: whether the ending cutscene runs (`cutscene::director::ending_cutscene_runs`; bound `DirectorBounds`).
- `parade_camera_node`: `_chcredits_entrypoint_1`: the camera node of the ending's parade (`cutscene::credits::parade_camera_node`; bound `CreditsBounds`).
- `in_replay_mode`: `func_800D395C`: whether the replay menu started the fight (`SessionWorld::in_replay_mode`).
- `unlock_frontend_entry`: `_gcfrontend_entrypoint_9`: unlocks an entry of the replay menu (`SessionWorld::unlock_frontend_entry`).
- `leave_replay_entry`: `_gcfrontend_entrypoint_10`: leaves the replay (`SessionWorld::leave_replay_entry`).
- `restart_replay_entry`: `_gcfrontend_entrypoint_11`: starts the replay again (`SessionWorld::restart_replay_entry`).
- `show_map_intro_text`: `_chintrotext_entrypoint_2`: shows the map's name (`intro_text::show_map_intro_text`; bound `IntroTextBounds`).
- `show_intro_text`: `_chintrotext_entrypoint_1`: shows a line of a string file as an intro text (`intro_text::show_intro_text`; bound `IntroTextBounds`).
- `show_counter`: `func_800D2498`: shows a counter of the HUD (`ui::show_counter`; bound `UiState + UiWorld`).
- `spawn_collectible_now`: `func_800D10D4`: spawns a collectible at once (`registry::spawn_collectible_now`; bound `CollectibleServices`).
- `start_dialog`: `_subaddiedialog_entrypoint_11`: starts a dialog (`talk::start_dialog`; bound `DialogWorld`).
- `main_player`: `func_800F54E4`: the main player (`Roster::main`; bound `PartyWorld`).
- `has_transformation_in`: `func_800F64A4`: whether a player has one of the transformations (`queries::has_transformation_in`; bound `PlayersState`).
- `force_state`: `func_800F608C`: brings a player into a state (`requests::force_state`; bound `SendBounds`).
- `place`: `func_800F8294`: places a player (`lifecycle::place`; bound `PlayersState + LifecycleWorld + CameraWorld`).
- `set_control_lock`: `func_800F82D4`: locks or frees a player's control (`Player::set_control_lock`; bound `PlayersState`).
- `set_control_lock_at`: `func_800F8300`: locks a player's control, turned to a point (`Player::set_control_lock_at`; bound `PlayersState`).
- `reset_drone_walk`: `func_800F497C`: lets a player's drone walk start again (`Drone::reset_walk`; bound `PartyWorld`).
- `set_drone_byte_04`: `func_800F49A8`: a player's drone's pass-through byte (`Drone::set_pass_through`; `PlayerWorld::set_drone_byte_04`).
- `set_drone_on_arrival`: `func_800F49D4`: the hook a player's drone calls on arrival, and its argument (`Drone::set_on_arrival`; `PlayerWorld::set_drone_on_arrival`).
- `walk_to`: `func_800F4A58`: has a player's drone walk to a target (`drone::walk_to`; bound `DroneBounds + PlayerPositionWorld`).
- `place_player_camera_behind`: `_plcamera_entrypoint_8`: puts a player's camera behind the player (`player_camera::place_player_camera_behind`; bound `PlayerCameraServices`).
- `reset_main_camera`: `func_800A51C0`: resets the main camera (`facades::reset_main_camera`; bound `CameraWorld + PlayerWorld + PartyWorld`).
- `between_props`: `_subaddieDll_entrypoint_10`: the area two node props span (`GroundRect::between_props`; bound `ActorWorld + SpatialWorld`).
- `random_point`: `_subaddieDll_entrypoint_12`: a random place of an area (`GroundRect::random_point`, which needs the random numbers of `EngineWorld`).
- `props_of_id`: `_subaddiemarker_entrypoint_0`: the node props with an id (`kit::marker::props_of_id`; bound `ActorWorld + SpatialWorld`).
- `props_of_id_and_selector`: `_subaddiemarker_entrypoint_1`: those with an id and a selector (`kit::marker::props_of_id_and_selector`; bound `ActorWorld + SpatialWorld`).
- `appear_effect`: `_chappearfx_entrypoint_1`: the effect with which an actor appears (`appear_fx::appear_effect`; bound `AppearBounds`).
- `appear_effect_now`: `_chappearfx_entrypoint_2`: the same, not deferred (`appear_fx::appear_effect_now`; bound `AppearBounds`).
- `defer_message`: `func_80108B04`: sends the actor [`Message::AFTER_LOOP`] once the actors have run (`spawn::defer_message`; bound `DeferredWorld`).
- `play_animation`: `func_80102424`: plays an entry of the kind's animations, which becomes the actor's state (`playback::play_animation`; bound `AnimationWorld + EngineWorld`).
- `is_stopped`: `func_80101DDC`: whether the actor's animation has ended (`playback::is_stopped`; bound `AnimationWorld`).
- `has_passed`: `func_80101E14`: whether the animation has just passed a time (`playback::has_passed`; bound `AnimationWorld`).
- `animation_timer`: `func_80101F24`: the animation's time, 0 to 1 (`playback::timer`; bound `AnimationWorld`).
- `set_duration`: `func_80101CDC`: how long the animation takes (`playback::set_duration`; bound `AnimationWorld`).
- `set_smooth_transition`: `func_801020DC`: whether the next animation blends in (`playback::set_smooth_transition`; bound `AnimationWorld`).
- `set_transition_duration`: `func_80104248` with `func_8008B1C8`: how long the running blend takes (`AnimationController::set_transition_duration` of the actor's controller; bound `AnimationWorld`).
- `evaluate_animation`: `func_80104248` with `func_8008B304`: poses the actor's animation (`AnimationController::evaluate`; bound `AnimationWorld + EngineWorld`).
- `build_bone_matrices`: `func_8008AEDC` with `func_8008C200`: the bone matrices of the pose (`AnimationInstance::build_bone_matrices_with_overrides` of the controller's animation; bound `AnimationWorld + EngineWorld`).
- `bone_scale`: `func_8008AEDC` with `func_8008C27C` and `func_800DFBE0`: the size of a bone in the pose (`BonePose::scale` of `AnimationInstance::current_pose`; bound `AnimationWorld + EngineWorld`).
- `turn_yaw`: `func_80102BF8`: turns an actor towards its target yaw (`rotation::turn_yaw`; bound `ActorWorld + EngineWorld`).
- `move_actor_scaled`: `func_8010C3A8`: moves an actor, its speed scaled (`steps::move_actor_scaled`; bound `StepsEnv`).
- `follow_path`: `func_80105834`: moves an actor along its path (`paths::follower::follow_path`; bound `PathsEnv`).
- `acquire_expression`: `_suexpression_entrypoint_7`: gives the actor an expression block for a model (`Actor::acquire_expression`, which needs the tables of `ExpressionWorld`).
- `release_expression`: `_suexpression_entrypoint_8`: frees the actor's expression block (`Actor::release_expression`; D-W5-52: the original's block lies in the handle table).
- `update_expression`: `func_80100094` with `_suexpression_entrypoint_10`: a frame of the expression (`expression::update_expression`; bound `ActorWorld + ExpressionWorld + ModelWorld + EngineWorld + DialogWorld + PlayerWorld`).
- `apply_look_at`: `func_80100094` with `_suexpression_entrypoint_19`: turns the head in the next draw (`expression::apply_look_at`; bound `ActorWorld + ExpressionWorld + ModelRenderWorld`).
- `new_one_shot`: `_subaddieaudioquick_entrypoint_1`: a source for a sound that plays once (`kit::audio::new_one_shot`; bound `ActorWorld + SoundWorld`).
- `play_one_shot`: `_subaddieaudioquick_entrypoint_2`: plays a sound once at a point (`kit::audio::play_one_shot`; bound `ActorWorld + SoundWorld`).
- `play_one_shot_at`: `_subaddieaudioquick_entrypoint_3`: plays a sound once when the animation passes a time (`kit::audio::play_one_shot_at`; bound `AnimationWorld + SoundWorld`).
- `update_source`: `_subaddieaudioloop_entrypoint_7`: keeps a looping sound going at a point or ends it (`kit::audio::update_source`; bound `SoundWorld`).
- `set_pitch_curve`: `func_800C3868`: lets a source's pitch glide (`SoundSources::set_pitch_curve`; bound `SoundWorld`).
- `run_sound_script`: `func_800C4350`: runs a sound script on a source (`SoundWorld::run_sound_script`).
- `play_sound_script`: `func_800C4AF0`: plays a sound script at a point (`SoundWorld::play_sound_script`).
- `set_default_pitch`: `func_800C4B64`: the pitch of the next sound (`SoundWorld::set_default_pitch`).
- `set_theme_phase`: `func_800FDC28`: sets the phase of the music's theme (`Theme::set_theme_phase`; bound `MusicWorld`).
- `run_particle_script`: `func_800BABB8`: runs a particle script on an emitter, on none to make one (`ParticleWorld::run_particle_script`).
- `run_script_then_update`: `func_800BBD18`: moves an emitter to a position and point and gives it a frame (`particles::script::run_script_then_update`; bound `ParticleWorld`).
- `set_sphere_radius_range`: `func_800BA714`: the shell around the position that particles start in (`EmitterSettings::set_sphere_radius_range`; bound `ParticleWorld`).
- `set_emitter_asset_type_from`: `func_800BA670`: the asset an emitter's particles are drawn with, as its asset type only (`EmitterSettings::set_asset_type_from`; bound `ParticleWorld`).
- `spawn_particles`: `func_800BA22C`: spawns particles of an emitter (`Emitter::spawn`; bound `ParticleWorld`).
- `live_particle_count`: `func_800BA198`: how many particles of an emitter live (`Emitter::live_particle_count`; bound `ParticleWorld`).
- `emitter_is_finished`: `func_800BA28C`: whether an emitter has nothing left to show (`Emitter::is_finished`; bound `ParticleWorld`).
- `free_emitter`: `func_800BA2C4`: frees an emitter, whose handle the original then clears (`Emitter::free`; bound `ParticleWorld`).
- `draw_emitter`: `func_800BC358`: draws an emitter's particles (`particles::draw::draw_emitter`; bound `ParticleWorld`).
- `model_of`: `func_801039E4`: the model of a marker, made ready to be drawn (`model::model_of`; bound `ResourceWorld`).
- `cached_asset`: `func_800D674C`: the asset of an id, loaded on a miss (`ModelWorld::cached_asset`; bound `ModelWorld`).
- `model_section`: `func_800B27E0`: a section of a model, the skeleton here (`ModelWorld::model_section`; bound `ModelWorld`).
- `set_model_hold`: `func_80103D48`, `func_80103D70`: keeps the actor's model in the cache or lets it go (`model::set_model_hold`; bound `ActorWorld + ModelWorld`).
- `vertices_for`: `func_80103CDC`: the vertices the actor draws a model with (`vertices::vertices_for`; bound `ActorWorld + ModelWorld + ModelRenderWorld`).
- `bone_matrix_count`: `func_800AE080` with `func_800AE0B8`: how many bone matrices a list has, 1 without one (`BoneMatrixList::count_or`; bound `ModelRenderWorld`).
- `bone_position`: `func_800AE080` with `func_800AE630`: where a bone is in the model (`BoneMatrixList::bone_position`; bound `ModelRenderWorld`).
- `hit_sphere_place`: `func_800B2824` with `func_800AE080` and `func_800B0D80`: the centre and the radius of a hit sphere of a posed model (`hit_volumes::hit_sphere_place`; the volumes are `ModelWorld`'s, the matrices `ModelRenderWorld`'s).
- `drawn_point_or_position`: `_subaddieskeleton_entrypoint_3`: a point of the model drawn last, or the actor's position and false (`kit::skeleton::drawn_point_or_position`; bound `ActorWorld + EngineWorld`).
- `model_point`: `func_800DBEFC`: a point of the model drawn last (`ModelPoints::get`; `HitWorld::model_point`).
- `draw_by_message`: `func_80101808` with `func_801017D0`: draws the actor's model, which the kind prepares when it gets [`Message::PRE_DRAW`] (`model_draw::draw_with_hook` with `model_draw::pre_draw_by_message`; bound `DrawWorld`). The answer is what `func_800DE448` leaves in the result register, which nothing touches after it: the model it has drawn, or none if that was too far away, out of view or not loaded.
- `draw_model`: `func_800DE448`: draws a model; whether it was in view (`ModelRenderWorld::draw_model`; bound `ModelRenderWorld`).
- `set_env_alpha`: `func_800DF410`: the alpha of the next draw's environment colour (`ModelRenderWorld::set_env_alpha`; bound `ModelRenderWorld`).
- `set_render_callbacks`: `func_800DF660`: the callbacks of the next draw and their arguments (`DrawSettings::set_render_callbacks`; bound `ModelRenderWorld`).
- `set_packed_vertices_of`: `func_80100AC4` with `func_800DF720`: the packed vertices of the next draw (`ModelRenderWorld::set_packed_vertices_of`; bound `ModelRenderWorld`).
- `set_bone_matrices`: `func_800AE080` with `func_800DF72C`: the bone matrices of the next draw (`ModelRenderWorld::set_bone_matrices`; bound `ModelRenderWorld`).
- `set_point_buffer`: `func_800DF738`: where the next draw leaves the model's points (`ModelRenderWorld::set_point_buffer`; bound `ModelRenderWorld`).
- `set_part_selector`: `func_800DF744`: selects what a part of the drawn model shows (`ModelRenderWorld::set_part_selector`; bound `ModelRenderWorld`).
- `set_vertex_block`: `func_800DF818`: the vertices of the next draw (`ModelRenderWorld::set_vertex_block`; bound `ModelRenderWorld`).
- `set_render_mode`: `func_800DF830`: the render mode of the next draw (`ModelRenderWorld::set_render_mode`; bound `ModelRenderWorld`).
- `run_draw_mode`: `func_80101934`: what the actor's draw mode asks for (`model_draw::run_draw_mode`; bound `ActorWorld + EngineWorld + ModelRenderWorld`).

### Changes of the plan

- **`boss_shot`, for targitzan and lord_woo_fak_fak.** The plan's own trait for who holds a shot is not there. A boss embeds a `boss_shot::HeldShot` in his data block 0 with the framework's `impl Embeds<HeldShot>` and has `BossShotServices` among his services; `start::<W, Block>` and `release::<W, Block>` need nothing else. A new trait on a block's type would have been taken for a service of the world by the forwarding generator.
- **Errors of the plan's text,** each settled with the C:
  1. `func_80802058` hands the anchor of a stream the part's number (patch + 3), not the patch. So the first three patches take the high anchor there, which `func_80801164` and `func_808012EC` do not give them.
  2. The rows C31 to C33 are shifted against §5; the code follows §5 and the C.
  3. `func_80801DE0` spawns the boxing glove (0x13E) and its partner (0x36E) once each, not once per record.
  4. The end of text 0x10CC returns before the animation's speed is set; that of 0x1082 runs on into 0x1087.

### What the draw returns

`func_80801554` uses what `func_80101808` leaves in the result register, though that is declared `void`. Settled with the built object: `func_80101808` ends with the call of `func_800DE448`, that with the call of `func_800DE498`, and nothing touches the register after either. The value is the model that was drawn (the override's), or 0 on the four early returns: too far away, beyond the draw distance, out of view, not loaded. The services method `draw_by_message` answers `Option<AssetRef>` and its documentation says so.

**Wiring gap:** `model_draw::draw_with_hook` of main drops that model. The stand-in of `draw_by_message` stops with `not_ported!`. Until it is wired, Mr. Patch's three shadows (and his draw as a whole) stay away; an answer of `None` would lose the shadows silently.

### Rule 18: world forwarding

- `gen_world_forwarding.py` ran after the last change of the traits; `--check` is clean. No config edit.
- Changed by the generator: `forward/content_actors_bosses.rs`, `forward/mod.rs` and the files whose bounds name the bosses.
- One override row, `FrameworkWorld::target_points`: the points of `ReplyRef::MrPatchTargets` come from the content's state. The match is total; every other reply stops with `not_ported!`. Lord Woo Fak Fak and Grunty add their arms with their kinds.

### For W2b (`<Module>Data` types with decomp symbols)

`MrPatchData` (all `_chinflatableboss`):

| Field | Symbol |
|---|---|
| `walk_speeds`, `throws` | `D_80802D80`, `D_80802D8C` |
| `flight_times` | `D_80802D98`, with the word behind the table |
| `inflating_squeaks`, `inflated_squeaks`, `lights_squeaks` | `D_80802E98`, `D_80802EA0`, `D_80802EB4` |
| `throw_sound`, `hit_sound` | `D_80802EC4`, `D_80802ED0` |
| `deflate_sound`, `deflated_sound` | `D_80802EDC`, `D_80802EE8` |
| `burst_sound` | `D_80802F08` |
| `shred_sprites` | `D_80802F08`, from its thirteenth byte |
| `shreds` | `D_80802F2C` |
| `bounce_curve` | `D_80802F68` |
| `patch_stream`, `jet_stream` | `D_80802F90`, `D_80802FC4` |
| `hiss` | `D_80802FF8` |
| `squeak` | `D_80803008` |

### Integration notes

- `integration/lib_rs.txt`: one `pub mod` line. **MODULES entry (one):** `content_actors_bosses_mr_patch` (`SPEC`, `candidate`), as in this worker's `lib.rs`. No helper adapter without a SPEC.
- `integration/mapping.toml`: one block, `ported`, with a corrected summary. `integration/types.toml`: six types; main has none of these names. `integration/deviations.md`: six rows. `integration/deviations_sec5.md`: two rows (B-10).
- **Two existing adapters changed:** `actors_framework_messages.rs` and `actors_framework_player_sense_notice.rs` match `ReplyRef` in full and got the new variant in their `unreachable!` arm.

### Deviations and equivalence decisions

- **Guards (C8)** where the original writes through or reads from a pointer it does not test: the balloon bomb, the boxing glove and the flight pads that do not spawn, a fourth arena prop, a twenty-first listed prop (PC-5b8-8, D-W5-79), the attack phase of twelve torn patches. One row each or together; a unit test for each but the last.
- **The missing model in `update_body_radius`.** The original asks NULL for its skeleton and stops; the port goes on without one. The same case as the row of `func_801015D0`. One row; the oracle's cases always have a model there.
- **B-10, tiny numbers.** Seven entries have the specification's `b10`: `update`, `on_message`, `on_shot`, `burst_particles`, `pre_draw`, `on_dialog_ended`, `update_body_radius`.
  - The switch does two things. It takes the values at the smallest normal float (six per bounded float) out of the cases, and in a later fuzz campaign it keeps nonzero floats below 2^-30 out of these functions.
  - Measured before it was set (w5-o0006, 3000 cases per entry; plain / the host flushes results / it flushes results and operands): 98, 1, 7, 24, 53, 7 and 93 / 0 for all but `update_body_radius` with 1 / the same. That one is the missing model. The other 31 entries: 0 in all three passes.
  - Two causes, one row each in `integration/deviations_sec5.md`: the body's radius (a bone's size times his scale, which is never below 0.199) and the point of a section (its difference to an anchor).

### Verification

- Unit tests: 14 pass (`actors::bosses::mr_patch`): the kind and its descriptor, the number of throws he starts with, the motion a move leaves behind, the arena points in the order of their selectors, a list of twenty props, the guards, the player's arrival, the inflating in the frame of the arrival, and the jiggy after the deflating.
- Oracle: 7 tickets, two of them cancelled before they ran.
  - w5-o0001: a build error (two adapters match `ReplyRef` in full). w5-o0002, w5-o0004: cancelled (a stale forwarding file; the diagnosis loop).
  - w5-o0003: three entries at 0, then a fault of the bench (the allow list named a label of size 0).
  - w5-o0005: every entry by itself: 31 at 0; `draw` with 1115 mismatches, a fault of the bench (a stub's pointer compared as a word); six with tiny numbers.
  - w5-o0006: the measurement of B-10.
  - w5-o0007: green in the final form, 38 entries, 114000 cases, 0 traps, 0 mismatches.
  - After w5-o0007 only comments of `mr_patch.rs` changed (three, corrected after the coordinator's review); every target ran again on the final tree as the baseline of the last mutation round.
- **Directed cases:** 
  - `patch_anchor` with every number from 0 to 14, the edges 2, 3, 5 and 6 drawn more often; `update_air` with all twelve streams.
  - The particle count at 7, 8 and 9.
  - The flag 0x6AC set and not.
  - Every text of the end handler, and one other (0x1088).
  - `pick_next_home` from either area.
  - 399.5, 400 and 400.5 units from his destination; 7.5, 8 and 8.5 degrees from the player, on both sides; the animation at 0.429, 0.43 and 0.431.
- Mutation: 658 mutants, frozen after the first generation; 12 copies appended. Chunks w5-0003 to w5-0006, last round over the whole job w5-0007: **641 caught by the oracle, 5 caught by a unit test (m0002, m0132, m0146, m0176, m0494), 5 survived with a wrong target, 7 build errors**; each of the last twelve has a copy that is caught. 464 of the caught verdicts were carried over from w5-0004, w5-0005 and w5-0006; 25 more ran again as a check and ended as before. No loops (no `timeout`). Source hash of the result = source hash of the final tree: yes.
  - **Wrong targets in the first chunk (w5-0003).** Its five survivors are constants whose name exists twice in the module, so the generator gave them functions that use the other one. Each has a copy with the functions that use it; the copy counts: m0034 → m0646 (the text of the retry), m0044 → m0647 and m0045 → m0648 (the shots of the arrival and the retry), m0051 → m0649 (the options of his talk), m0123 → m0651 (no scene before the fight).
  - **Build errors.** m0103 → m0650 (one shadow bone less) and m0137 → m0652 (the draw mode is not set) are the compiling copies, and so are m0189 → m0653 and m0193 → m0654 (the conditions of two guards). An `||` does not exist in a chain of `let` conditions: m0444 → m0655, m0537 → m0656 and m0544 → m0657 drop the condition instead.
  - **m0176** (the first entry of `throws` by its place) survived the oracle in w5-0004, whose ROM words do not tell the first two entries apart; the unit test `he_starts_with_the_throws_of_the_first_phase` has made-up numbers for it.
  - **m0494** (`wander` does not write the moved motion back) survived in w5-0006: the oracle's stub of the move leaves the motion as it is. The unit test `what_a_move_does_to_his_motion_stays` has a move that changes it.
- `rest_fns.py`: 38 ported, 0 open.
- Lints: clippy with `-D warnings` (`bt_game_content`, `bt_game_core`, `bt_game` with tests; `port_tests`) and `cargo doc -D warnings` are clean, the full gate runs both again after the last edit; `lint_port`, `gen_world_forwarding --check`, `gen_tu_map --check`, `types_classify --check`, `check_mapping.py tree` and `cargo fmt --check` in both repositories have no finding; `table_values.py` has only chance hits (literals of the C such as 400.0, 8.0 and 0.43, offsets, small numbers).
- Process: no git.
