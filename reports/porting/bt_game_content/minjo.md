## Findings: bt_game_content::actors::enemies::{minjo, crystal_baddie} (from overlays/ch/bad/jinjo.c, overlays/ch/crystalbaddie.c)

5b-2 of layer 5b: the Minjo and the crystal baddie, 27 functions. `rest_fns.py` shows 0 open for the plan `5b/g2/minjo.md`.

| TU | Rust | Functions | Compared | Cases |
|---|---|---|---|---|
| `overlays/ch/bad/jinjo.c` | `minjo` | 16 | 16 | 1500 each |
| `overlays/ch/crystalbaddie.c` | `crystal_baddie` | 11 | 11 | 1500 each |

### The port

- The modules join `enemy_kinds`, `EnemiesWorld` and `Enemies` (`MinjoData`, `CrystalBaddieData`). The entries carry `kind_data(401, ...)` with the address of `D_80801288` and `kind_data(352, ...)` with that of `D_80800664`.
- The states are named `AnimationIndex` constants, since the state is the animation the actor plays. The local block is main's `Motion`: the anchor, the speed, and in the velocity the speed it tends to.
- The Minjo's data block 0 is `Minjo`; the crystal baddie's is `Steering`, which the Minjo's holds as its first part.
- What the two originals write out twice is one function each in `minjo::route_chaser` (the plan's helper F17 and the driven way).

### What the six later units can take over

- `minjo::route_chaser`: the trait `RouteChaserServices` (17 methods; a kind's own trait extends it), `Steering`, `steer_to_anchor`, `follow_stick`, `finds_player`, `loses_player`, `notices_player`, `head_for_player`, `target_speed`/`set_target_speed`, `step_timer`, `move_scaled`. A kind whose data block starts with the steering implements the kit's `Embeds<Steering>`. The module holds what the two kinds do alike with the same numbers: its functions take no parameter that only a later kind would need, and a kind with other numbers writes its own block. The trait has only methods both kinds call.
- In the runner: `content_actors_enemies_route_chaser_world` (the shared services over `EnemyCase`, and `with_chaser`, which types data block 0 for a call through `ChaserBlock`) and `content_actors_enemies_route_chaser_cases` (drawn words and floats, the block, the player's place at the edges of distances and angles).

### Differences to the plan

The plan is wrong at §6.4, C6 and C7, and the port follows the C. C2 and C21 are points the plan left open, settled by the assembly.

- §6.4: entering DEAD clears the whole territory group and volume, not the group's two top bits. The two flags `blocks_routes` and `chases` are cleared as the plan says.
- C6: nine colours, 0 to 8: the upper bound of the draw is exclusive.
- C7: the wander sound plays in seven of eight frames.
- C2: the emitter's third argument is only stored, never read; the port has no such parameter. C21: `draw` has no result of its own.
- §10 keeps the steering inside each module; it is shared here, because the two bodies are the same.
- Three emitter setters without an `EmitterSetting` on main are services methods of their own (`set_asset`, `set_acceleration_range`, `set_angular_velocity_range`).

### The services methods (one line each)

Rule 19a: a callee is a services method when the bound of its port item is wider than the kind's bound (`ActorWorld`), or the item lies outside the actors. That is the reason for every line below; the others are called directly.

| Trait | Method | Original | Port item and bound |
|---|---|---|---|
| `RouteChaserServices` | `frame_time` | the state word | `EngineWorld::frame_time`; `EngineWorld` |
| `RouteChaserServices` | `chance` | `func_800DC298` | `Rng::chance`; `EngineWorld` |
| `RouteChaserServices` | `play_animation` | `func_80102424` | `animation::playback::play_animation`; `AnimationWorld + EngineWorld` |
| `RouteChaserServices` | `is_stopped` | `func_80101DDC` | `animation::playback::is_stopped`; `AnimationWorld` |
| `RouteChaserServices` | `play_footsteps` | `func_80105230` | `bt_audio::sfx::footsteps::play_footsteps`; `Environment + FootstepEnvironment` |
| `RouteChaserServices` | `set_part_selector` | `func_800DF744` | `ModelRenderWorld::set_part_selector`; `ModelRenderWorld` |
| `RouteChaserServices` | `set_respawn_state` | `func_80107070` | `respawn::set_respawn_state`; `PhysicsWorld + AnimationWorld + EngineWorld + ManagerWorld + SoundWorld + SpatialWorld + TriggerWorld` |
| `RouteChaserServices` | `acquire_route` | `_subaddierouteDll_entrypoint_1` | `kit::route::acquire_route`; `ActorWorld + SpatialWorld` |
| `RouteChaserServices` | `is_turn_frame` | `_subaddierouteDll_entrypoint_4` | `kit::route::is_turn_frame`; `ActorWorld + EngineWorld` |
| `RouteChaserServices` | `steer` | `_subaddierouteDll_entrypoint_7` | `kit::route::steer`; `SteerWorld` |
| `RouteChaserServices` | `turn_after_step` | `_subaddierouteDll_entrypoint_5` | `kit::route::turn_after_step`; `ActorWorld + EngineWorld` |
| `RouteChaserServices` | `turn_yaw` | `func_80102BF8` | `rotation::turn_yaw`; `ActorWorld + EngineWorld` |
| `RouteChaserServices` | `stick_strength_or_yaw` | `_subaddiejoy_entrypoint_9` | `kit::joy::stick_strength_or_yaw`; `JoyWorld` |
| `RouteChaserServices` | `move_actor_scaled` | `func_8010C3A8` | `physics::steps::move_actor_scaled`; `StepsEnv` |
| `RouteChaserServices` | `may_chase` | `_suchase_entrypoint_1` | `kit::chase::may_chase`; `ActorWorld + EngineWorld + SpatialWorld` |
| `RouteChaserServices` | `player_in_territory` | `func_8010C500` | `player_sense::player_in_territory`; `ActorWorld + SpatialWorld` |
| `RouteChaserServices` | `refresh_territory_volume` | `_subaddieDll_entrypoint_3` | `kit::util::refresh_territory_volume`; `ActorWorld + SpatialWorld` |
| `MinjoServices` | `next_unit` | `func_800DC0C0` | `Rng::next_unit`; `EngineWorld` |
| `MinjoServices` | `next_int_in` | `func_800DC128` | `Rng::next_int_in`; `EngineWorld` |
| `MinjoServices` | `frame_masked` | `func_8001210C` | `FrameCounter::masked`; `EngineWorld` |
| `MinjoServices` | `current_level` | the state word | `ManagerWorld::current_level`; `ManagerWorld` |
| `MinjoServices` | `in_replay_mode` | `func_800D395C` | `SessionWorld::in_replay_mode`; `SessionWorld` |
| `MinjoServices` | `replace_progress_flag` | `func_800DA9E4` | `ProgressWorld::replace_progress_flag`; `ProgressWorld` |
| `MinjoServices` | `has_passed` | `func_80101E14` | `animation::playback::has_passed`; `AnimationWorld` |
| `MinjoServices` | `animation_timer` | `func_80101F24` | `animation::playback::timer`; `AnimationWorld` |
| `MinjoServices` | `animation_id` | `func_801022E4` | `animation::playback::animation_id`; `AnimationWorld` |
| `MinjoServices` | `set_duration_by_speed` | `func_801026CC` | `animation::playback::set_duration_by_speed`; `AnimationWorld + CheatWorld` |
| `MinjoServices` | `set_model` | `func_80103140` | `model::set_model`; `ResourceWorld` |
| `MinjoServices` | `standard_pre_draw` | `func_801015D0` | `model_draw::standard_pre_draw`; `DrawWorld` |
| `MinjoServices` | `main_player_faces_away_from` | `func_800901CC` | `main_player::main_player_faces_away_from`; `PartyWorld + PlayerInputWorld` |
| `MinjoServices` | `push_players_out_of_actor_sphere` | `func_8010D690` | `physics::push_out::push_players_out_of_actor_sphere`; `PhysicsEnv` |
| `MinjoServices` | `start_dialog` | `_subaddiedialog_entrypoint_11` | `kit::talk::start_dialog`; `DialogWorld` |
| `MinjoServices` | `new_one_shot` | `_subaddieaudioquick_entrypoint_1` | `kit::audio::new_one_shot`; `ActorWorld + SoundWorld` |
| `MinjoServices` | `set_source_release_policy` | `func_800C330C` | `SoundWorld::set_source_release_policy`; `SoundWorld` |
| `MinjoServices` | `set_source_volume` | `func_800C3058` | `SoundWorld::set_source_volume`; `SoundWorld` |
| `MinjoServices` | `set_source_pitch` | `func_800C31DC` | `SoundWorld::set_source_pitch`; `SoundWorld` |
| `MinjoServices` | `run_sound_script` | `func_800C4350` | `SoundWorld::run_sound_script`; `SoundWorld` |
| `MinjoServices` | `play_source` | `func_800C3BDC` | `SoundWorld::play_source`; `SoundWorld` |
| `MinjoServices` | `is_playing` | `func_800C3D78` | `SoundSources::is_playing`; outside the actors (`bt_audio`) |
| `MinjoServices` | `finish_source` | `func_800C2FDC` | `SoundWorld::finish_source`; `SoundWorld` |
| `MinjoServices` | `add_emitter` | `func_800B53A4` | `ParticleWorld::add_emitter`; `ParticleWorld` |
| `MinjoServices` | `set_asset` | `func_800BA3FC` | `Emitter::set_asset`; outside the actors (`bt_render`) |
| `MinjoServices` | `set_acceleration_range` | `func_800BA450` | `Emitter::set_acceleration_range`; outside the actors (`bt_render`) |
| `MinjoServices` | `set_angular_velocity_range` | `func_800BA834` | `Emitter::set_angular_velocity_range`; outside the actors (`bt_render`) |
| `MinjoServices` | `configure_emitter` | one per setting (`func_800BA...`) | `ParticleWorld::configure_emitter`; `ParticleWorld` |
| `MinjoServices` | `spawn_particles` | `func_800BA22C` | `ParticleWorld::spawn_particles`; `ParticleWorld` |
| `CrystalBaddieServices` | `next_float_in` | `func_800DC178` | `Rng::next_float_in`; `EngineWorld` |
| `CrystalBaddieServices` | `play_one_shot` | `_subaddieaudioquick_entrypoint_2` | `kit::audio::play_one_shot`; `ActorWorld + SoundWorld` |
| `CrystalBaddieServices` | `play_one_shot_at` | `_subaddieaudioquick_entrypoint_3` | `kit::audio::play_one_shot_at`; `AnimationWorld + SoundWorld` |
| `CrystalBaddieServices` | `move_actor` | `func_8010B990` | `physics::steps::move_actor`; `StepsEnv` |
| `CrystalBaddieServices` | `set_standard_draw` | `func_80101870` | `model_draw::set_standard_draw`; `DrawWorld + ManagerWorld` |
| `CrystalBaddieServices` | `rumble` | `_subaddiejoy_entrypoint_10` | `kit::joy::rumble`; `JoyWorld` |
| `CrystalBaddieServices` | `explode_at` | `_chexploder_entrypoint_4` | `exploder::api::explode_at`; `ExploderBounds` |
| `CrystalBaddieServices` | `set_exploder_radius` | `_chexploder_entrypoint_12` | `exploder::api::set_exploder_radius`; `ExploderBounds` |
| `CrystalBaddieServices` | `set_exploder_max_bounces` | `_chexploder_entrypoint_14` | `exploder::api::set_exploder_max_bounces`; `ExploderBounds` |
| `CrystalBaddieServices` | `set_exploder_section` | `_chexploder_entrypoint_9` | `exploder::api::set_exploder_section`; `ExploderBounds` |
| `CrystalBaddieServices` | `set_exploder_dust` | `_chexploder_entrypoint_15` | `exploder::api::set_exploder_dust`; `ExploderBounds` |
| `CrystalBaddieServices` | `create_from_script` | `func_800BBCB8` | `ParticleWorld::create_from_script`; `ParticleWorld` |

Called directly (inside the bound): `noticeable_player_within`, `yaw_towards`, `of_marker`, `prop_position`, `reset_activity_radius`, the mark for deletion, the territory, the data block and all arithmetic.

### The data types for W2b (`<Module>Data`, decomp symbols)

| Type | Symbols |
|---|---|
| `MinjoData` (`Enemies::minjo`) | `D_8080124C`, `D_808012D0`, `D_808012DC`, `D_808012E8`, `D_808012F8`, `D_80801308`, `D_80801324`, `D_80801330`, `D_8080133C`, `D_80801348`, `D_80801370`, `D_8080137C`, `D_80801384` (all `_chbadjinjo`) |
| `CrystalBaddieData` (`Enemies::crystal_baddie`) | `D_808006AC`, `D_808006BC`, `D_808006CC` (all `_chcrystalbaddie`) |

### Stand-ins changed by regeneration (`tools/gen_world_forwarding.py`)

`crates/bt-game/src/world/forward/content_actors_enemies.rs` (the stand-ins of the three services traits) and `mod.rs`. No override rows and no load rows.

### Foreign files touched (local hunks)

- `crates/bt-game-content/src/state.rs`, `src/actors/enemies.rs`: the fields, the modules, the bundle and the kind list.
- `mips-runner/port_tests/src/lib.rs`: four `pub mod` lines and two `MODULES` entries.

Helper adapters without `SPEC`: `content_actors_enemies_route_chaser_world`, `content_actors_enemies_route_chaser_cases`. The specs are generated by the worker's `scripts/gen_specs.py`.

### Coverage gaps (rule 20) and deviations

- **B-10 (subnormal):** no filter; every entry gets every small number and none differs.
- **A shot without a marker, pieces without an exploder, a Minjo without its marker:** the original reads through a null pointer, the port panics. The cases name one; the first two are unit tests. Rows in `integration/deviations.md`.
- **An exploder that is the actor itself** is left out: the pieces come from another actor's marker.
- **The state after a change** is a stub's effect in the cases (`func_80102424` sets it), so it stays there on both sides; the unit tests follow the states after a real change.
- **The motion after a move** is a stub's effect that the cases do not have (the move steps leave the motion as it is); a unit test per kind checks that the chase keeps what the steps leave.
- **The kinds' tables** (ids, descriptors, hooks) are unit tests; the `info` getters are compared by the descriptor's address.

### Verification

- Oracle: six tickets.
  - w3-o0001: a build error (an import). w3-o0002: stopped at the first entries (a layout's name and an unknown function in the specs).
  - w3-o0003: 23 of 27 entries green, unfiltered. The four others were faults of the harness side: the sound's address was the linked one, not the relocated one, and the exploder could be the actor itself. w3-o0004 and w3-o0005: their diagnosis; the crystal baddie green.
  - w3-o0006: green, 27 entries, 40,500 cases, 0 mismatches; the gargoyle, whose world is the base, green in the same run.
- Mutation: final round w3-0004, the whole job of 376 mutants: 370 caught by the oracle, 5 by a unit test alone, 1 equivalent, 0 survived, 0 build errors; 178 of the verdicts are carried over from w3-0003 (the first half on the same sources); source hash of the result = source hash of the tree at its end: yes. After it only the module comment of `minjo/route_chaser.rs` changed (four `//!` lines: what the module holds and what it does not); no code, test or case is different. The coordinator compared the tree with the round's snapshot himself and released this difference.
  - Caught by a unit test alone: the overlay numbers (`m0000`, `m0300`), which only the registry reads; the motion kept after a move (`m0299`, `m0341`); the panic without an exploder (`m0387`).
  - Equivalent: `m0148` (the place for the stick's yaw, which the callee does not write without options).
  - Four tickets in all. The first round (w3-0001 and w3-0002, 378 mutants) had two survivors, `m0299` and `m0341`: the move steps' stub leaves the motion as it is, so no case saw whether it is kept; each has a unit test now. It had 12 build errors: ten have compiling copies (`m0378` to `m0387`); `m0081` changes the length of an array type in a signature and `m0367` negates a macro, for which there is no compiling form. 388 mutants are frozen.
- Lints: `cargo fmt --check` and `clippy -D warnings` of both repos, `cargo doc -D warnings`, `lint_port.py`, `check_mapping.py tree`, `gen_world_forwarding.py --check`, `rest_fns.py` (0 open): green.
