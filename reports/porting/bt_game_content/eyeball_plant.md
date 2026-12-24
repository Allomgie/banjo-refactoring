## Findings: bt_game_content::actors::enemies::eyeball_plant (from overlays/ch/fantasy/eyeball.c)

5b-3 of layer 5b: the Eyeballus Jiggium plant and its seed, 20 functions. `rest_fns.py` shows 0 open for the plan `5b/g3/eyeball_plant.md`.

| TU | Rust | Functions | Compared | Cases |
|---|---|---|---|---|
| `overlays/ch/fantasy/eyeball.c` | `eyeball_plant` (16), `eyeball_plant::seed` (4) | 20 | 20 | 1500 each |

### The port

- The module joins `enemy_kinds`, `EnemiesWorld` and `Enemies` (`EyeballPlantData`). The entries carry `kind_data(608, ...)` with the addresses of `D_80801F28` and `D_80802008`.
- The states are named `AnimationIndex` constants, since the state is the animation a plant plays. The local block is `EyeballLocal`, data block 0 is `JiggyLink` around the kit's `TrackedActor`.
- A struck plant goes through two rows of states, one for a closed and one for an open plant, which differ only in the next state: one function each (`wilt`, `fade_jiggy_out`) with the next states as arguments.
- The seed flies on `gargoyle::lob`, unchanged: `launch` with the seed's `LobArc`, `step` with its fall. Its block is main's `Motion`.
- `func_800F6720` is main's `player::api::state::in_first_person_family`.

### Differences to the plan

- F16 (`in_spit_range`): in range the function hands on `func_8010D248`, `PlayerSense::noticeable`; the plan has no return there. A plant spits only at a player that can be noticed. The C and the built object agree.
- F10 (`hold_camera`): the second parameter is read nowhere, the time is always the same constant; the port has no such parameter.

### The services methods (one line each)

Rule 19a: a callee is a services method when the bound of its port item is wider than the kind's bound (`ActorWorld`), or the item lies outside the actors. That is the reason for every line below; the others are called directly. The lobbed shot's two (`main_player`, `predicted_anchor_position`) are `LobServices`'.

| Trait | Method | Original | Port item and bound |
|---|---|---|---|
| `EyeballPlantServices` | `frame_time` | the state word | `EngineWorld::frame_time`; `EngineWorld` |
| `EyeballPlantServices` | `next_unit` | `func_800DC0C0` | `Rng::next_unit`; `EngineWorld` |
| `EyeballPlantServices` | `next_float_in` | `func_800DC178` | `Rng::next_float_in`; `EngineWorld` |
| `EyeballPlantServices` | `next_int_in` | `func_800DC128` | `Rng::next_int_in`; `EngineWorld` |
| `EyeballPlantServices` | `is_stopped` | `func_80101DDC` | `animation::playback::is_stopped`; `AnimationWorld` |
| `EyeballPlantServices` | `has_passed` | `func_80101E14` | `animation::playback::has_passed`; `AnimationWorld` |
| `EyeballPlantServices` | `play_animation` | `func_80102424` | `animation::playback::play_animation`; `AnimationWorld + EngineWorld` |
| `EyeballPlantServices` | `player_position` | `func_800F5A00` | `PlayerWorld::player_position_of`; `PlayerWorld` |
| `EyeballPlantServices` | `in_first_person_family` | `func_800F6720` | `player::api::state::in_first_person_family`; `PlayersState` |
| `EyeballPlantServices` | `send_interrupt` | `func_800F7B9C` | `player::state_machine::send_interrupt`; `PlayersState + StateTableWorld` |
| `EyeballPlantServices` | `set_control_lock` | `func_800F82D4` | `Player::set_control_lock`; `PlayersState` |
| `EyeballPlantServices` | `set_main_camera_mode` | `func_800A50B0` | `camera::facades::set_main_camera_mode`; `CameraState + CameraWorld + PlayerWorld + StateMachineWorld + LifecycleWorld + AppearanceWorld + PartyWorld + ViewWorld + OcclusionWorld` |
| `EyeballPlantServices` | `set_view_position_and_rotation` | `func_800E39D8` | `View::set_position_and_rotation`; outside the actors (`bt_render`) |
| `EyeballPlantServices` | `progress_flag` | `func_800DA298` | `ProgressWorld::progress_flag`; `ProgressWorld` |
| `EyeballPlantServices` | `set_progress_flag` | `func_800DA544` | `ProgressWorld::set_progress_flag`; `ProgressWorld` |
| `EyeballPlantServices` | `collected_state` | `func_800D0B68` | `collectibles::registry::collected_state`; `CollectibleServices` |
| `EyeballPlantServices` | `is_spawned` | `func_800D0A9C` | `collectibles::registry::is_spawned`; `CollectibleServices` |
| `EyeballPlantServices` | `spawn_collectible_now` | `func_800D10D4` | `collectibles::registry::spawn_collectible_now`; `CollectibleServices` |
| `EyeballPlantServices` | `start_dialog` | `_subaddiedialog_entrypoint_11` | `kit::talk::start_dialog`; `DialogWorld` |
| `EyeballPlantServices` | `defer_message` | `func_80108B04` | `spawn::defer_message`; `DeferredWorld` |
| `EyeballPlantServices` | `map_segment_hit` | `func_800BEF00` | `spatial::map_query::map_segment_hit`; `MapQueryWorld` |
| `EyeballPlantServices` | `map_ray_hit` | `func_800BF340` | `spatial::map_query::map_ray_hit`; `MapQueryWorld` |
| `EyeballPlantServices` | `keep_out_of_sphere` | `_sudeflect_entrypoint_0` | `physics::deflect::keep_out_of_sphere`; `DeflectWorld` |
| `EyeballPlantServices` | `push_players_out_of_actor` | `func_8010C93C` | `physics::push_out::push_players_out_of_actor`; `PhysicsEnv` |
| `EyeballPlantServices` | `push_main_player_out_of_actor_sphere` | `func_8010C964` | `physics::push_out::push_main_player_out_of_actor_sphere`; `PhysicsEnv` |
| `EyeballPlantServices` | `model_point` | `_subaddieskeleton_entrypoint_1` | `kit::skeleton::model_point`; `ActorWorld + EngineWorld` |
| `EyeballPlantServices` | `bone_overrides_of` | `func_8010262C` | `animation::posing::bone_overrides_of`; `ActorWorld + ModelRenderWorld` |
| `EyeballPlantServices` | `reset_bone_overrides` | `func_800E0ACC` | `ModelRenderWorld::reset_bone_overrides`; `ModelRenderWorld` |
| `EyeballPlantServices` | `set_bone_override_weight` | `func_800E0AF0` | `ModelRenderWorld::set_bone_override_weight`; `ModelRenderWorld` |
| `EyeballPlantServices` | `add_bone_override` | `func_800E0AFC` | `ModelRenderWorld::add_bone_override`; `ModelRenderWorld` |
| `EyeballPlantServices` | `standard_pre_draw` | `func_801015D0` | `model_draw::standard_pre_draw`; `DrawWorld` |
| `EyeballPlantServices` | `set_part_selector` | `func_800DF744` | `ModelRenderWorld::set_part_selector`; `ModelRenderWorld` |
| `EyeballPlantServices` | `explode_skeleton_at` | `_chskeletonexplode_entrypoint_7` | `exploder::skeleton::explode_skeleton_at`; `ExploderBounds` |
| `EyeballPlantServices` | `set_skeleton_section` | `_chskeletonexplode_entrypoint_3` | `exploder::skeleton::set_skeleton_section`; `ExploderBounds` |
| `EyeballPlantServices` | `set_skeleton_sound_set` | `_chskeletonexplode_entrypoint_4` | `exploder::skeleton::set_skeleton_sound_set`; `ExploderBounds` |
| `EyeballPlantServices` | `play_packed_positional_sound` | `func_800C4140` | `SoundWorld::play_packed_positional_sound`; `SoundWorld` |
| `EyeballPlantServices` | `play_packed_sound` | `func_800C3F48` | `SoundWorld::play_packed_sound`; `SoundWorld` |
| `EyeballPlantServices` | `update_loop_sound` | `_subaddieaudioloop_entrypoint_4` | `kit::audio::update_loop_sound`; `ActorWorld + SoundWorld` |
| `EyeballPlantServices` | `start_track_if_free` | `func_800FC6B0` | `MusicWorld::start_track_if_free`; `MusicWorld` |
| `EyeballPlantServices` | `add_emitter` | `func_800B53A4` | `ParticleWorld::add_emitter`; `ParticleWorld` |
| `EyeballPlantServices` | `set_asset` | `func_800BA3FC` | `Emitter::set_asset`; outside the actors (`bt_render`) |
| `EyeballPlantServices` | `run_particle_script` | `func_800BABB8` | `ParticleWorld::run_particle_script`; `ParticleWorld` |
| `EyeballPlantServices` | `spawn_particles` | `func_800BA22C` | `ParticleWorld::spawn_particles`; `ParticleWorld` |

Called directly (inside the bound): `TrackedActor`, `actors_of_id`, `spawn_at_point`, `of_marker`, `set_collidable`, `reset_activity_radius`, `set_alpha_and_stop_fade`, `distance_to_player`, the players' sense, the marks for deletion, the blocks and all arithmetic.

### The data types for W2b (`<Module>Data`, decomp symbols)

| Type | Symbols |
|---|---|
| `EyeballPlantData` (`Enemies::eyeball_plant`) | `D_80801E98`, `D_80801EEC`, `D_80801F70`, `D_80801FB0`, `D_80801FC0` (all `_chfantasyeyeball`) |

### Stand-ins changed by regeneration (`tools/gen_world_forwarding.py`)

`crates/bt-game/src/world/forward/content_actors_enemies.rs` (the stand-ins of `EyeballPlantServices`) and `mod.rs`. No override rows and no load rows.

### Foreign files touched (local hunks)

- `crates/bt-game-content/src/state.rs`, `src/actors/enemies.rs`: the field, the module, the bundle and the kind list.
- `mips-runner/port_tests/src/lib.rs`: two `pub mod` lines and one `MODULES` entry.
- `mips-runner/port_tests/src/content_actors_enemies_gargoyle_world.rs` (shared): the field `model_point_at` of `EnemyCase`, where the original has a point of a model written to. No other kind reads it. Its eight other users in this tree ran with it and are green: `gargoyle`, `boxing_glove`, `lava_hand`, `piranha`, `stomping_plains_foot`, `stone_dart_gun`, `tnt_box`, `wall_snake`.

Helper adapter without `SPEC`: `content_actors_enemies_eyeball_plant_world`. The spec is generated by the worker's `scripts/gen_specs.py`.

### Coverage gaps (rule 20) and deviations

- **B-10 (subnormal):** measured without a filter over 12000 cases of each entry that differs, plain / with the host flushing results too: `view_camera` 5016 / 0, `turn_eye` 15 / 0, `update` 7 / 0, `seed::update` 2 / 0; the 16 other entries have no difference in 6000 cases each. The test takes exactly three numbers as zero: a pitch or yaw of `view_camera` below 360 times the smallest normal float, and for `turn_eye` and `update` a frame time or a place of the player across the ground below four times it. With that the 1500 cases agree; of 12000 one case of `update` is left (the sign of a zero, gone with the flush). Rows in `integration/deviations_sec5.md`.
- **The original's own stop** in `turn_eye` and `update`: a player above or below the eye but for a hair makes an infinite quotient, and the conversion to a whole number stops the console; the port panics in the same cases (`traps` in the specification).
- **A plant that needs its jiggy has one** in the cases of `update` (the states 6, 7, 8, 10 and 11): without a jiggy the original writes through a null pointer, the port panics (two unit tests).
- **A spawn that gives nothing, pieces without an exploder, a strike without a marker:** the same, one unit test each (`pieces_without_an_exploder_panic` also stands for the mutants m0279 and m0280, which do not compile). Rows in `integration/deviations.md`.
- **The answer of `in_spit_range`** is a `bool`; the original hands on the halfword of the sense. The cases of this entry have 0 or 1 there; the callers only test it.
- **The edge of the pitches below the eye** (310) is a directed case of `turn_eye`: the test searches the height that the port's own angle sees at exactly that pitch, and fails if there is none. A unit test cannot do it, since the crate's tests share a sine table of zeros. The other edge (180) is a pitch the angle never gives.
- **The state after a change** is a stub's effect that the cases do not have (`func_80102424`), so the state stays on both sides; the unit tests follow it after a real change.
- **The kinds' tables** (ids, descriptors, hooks) are a unit test; the `info` getters are compared by the descriptor's address.

### Verification

- **Oracle:** seven tickets, `w7-o0001` to `w7-o0007` (one cancelled while waiting, two with a temporary diagnosis of B-10, deleted since). The last one on the frozen sources: 20 of 20 entries, 1500 cases each, 0 mismatches. The eight other users of `gargoyle_world` in `w7-o0003`: green.
- **Unit tests:** 14 of the module, green.
- **Mutation:** 441 mutants, 429 caught (one by a unit test), 2 equivalent, 10 build errors, 0 survivors. Three chunks (`w7-0001` to `w7-0003`) before the directed case at the pitch 310; then on the frozen sources two halves (`w7-0004`, `w7-0005`) and the whole job as the last round (`w7-0006`: 406 verdicts carried over, 35 mutants run). Source hash of the result = source hash of the final tree: yes.
  - Equivalent: m0226 (`set_state`, the reset of the activity radius: `hold_camera`, the next call, does the same again, as in the original), m0349 (`turn_eye`, the pitch above 180: the angle is never exactly 180).
  - Loop: m0310 (`pick_view`, the yaw steps backwards) could turn without end; caught by mismatches, without a time-out.
  - Build errors with a caught counterpart: m0070 (m0434, the rates exchanged), m0105 (m0435, the alpha always 0), m0140 (m0139, the same change in a form that compiles), m0245 (m0437), m0265 (m0439, the jiggy not tracked), m0277 (m0438, the size of the bursting seed), m0297 (m0440), m0377 (m0441). m0279 and m0280 are the panic without an exploder, which has its unit test.
- **Lints:** clippy with `-D warnings`, rustfmt, `cargo doc`, `lint_port.py`, `check_mapping.py tree`, `gen_world_forwarding.py --check`, `spec_skeleton.py --check` and `rest_fns.py`: clean.
