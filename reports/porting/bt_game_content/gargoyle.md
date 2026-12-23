## Findings: bt_game_content::actors::enemies::{gargoyle, stone_dart_gun} (from overlays/ch/{lava/gargoyle, stonedartgunhead}.c)

5b-3 of layer 5b, the group's first unit: the gargoyle with its fireball and the stone dart gun head with its dart, 24 functions. `rest_fns.py` shows 0 open for the plan `5b/g3/gargoyle.md`.

| TU | Rust | Functions | Compared | Cases |
|---|---|---|---|---|
| `overlays/ch/lava/gargoyle.c` | `gargoyle`, `gargoyle::fireball` | 11 | 11 | 1500 each |
| `overlays/ch/stonedartgunhead.c` | `stone_dart_gun`, `stone_dart_gun::dart` | 13 | 13 | 1500 each |

### The port

- `actors::enemies` is new: the kind list `enemy_kinds`, the bundle `EnemiesWorld` and the state `Enemies` (`GargoyleData`, `StoneDartGunData`). Every `KindEntry` carries `kind_data(OVERLAY, symbol address)` (D-W5-42; overlays 589 and 475).
- `gargoyle::lob` is the group's shared lobbed shot (`LobServices`, `LobArc`, `launch`, `step`). One change to the plan's API: `step` takes the actor's `position` as a parameter of its own (D-W5-102; noted in `anemone.md` §0.1).
- The projectiles use the framework's `Motion` as their local block; the gun head has `DartGunLocal`, the gargoyle `GargoyleLocal`.
- The last-bounce callback has no world in `bt_render`, so the lumps' puff goes through `set_bounce_hook`, as in `water::BounceHook`.
- The fireball's trail runs on odd frames (`frame_masked(1) != 0`); the plan says even ones. The code follows the original.

### The services methods (one line each)

Rule 19a: a callee is a services method when the bound of its port item is wider than the kind's bound (`ActorWorld`, for the gargoyle with `LightServices`). That is the reason for every line below; the others are called directly.

| Trait | Method | Original | Port item and bound |
|---|---|---|---|
| `LobServices` | `main_player` | `func_800F54E4` | `PartyWorld::main_player`; `PartyWorld` |
| `LobServices` | `predicted_anchor_position` | `func_8010D12C` | `player_sense::predicted_anchor_position`; `PlayerWorld + EngineWorld` |
| `GargoyleServices` | `player_position` | `func_800F5A00` | `PlayerWorld::player_position_of`; `PlayerWorld` |
| `GargoyleServices` | `is_noticeable` | `func_800F6478` | `player::lifecycle::queries::is_noticeable`; `PlayersState + PlayerWorld + PlayerCollisionWorld + ManagerWorld` |
| `GargoyleServices` | `push_players_out_of_actor_scaled` | `func_8010C908` | `physics::push_out::push_players_out_of_actor_scaled`; `PhysicsEnv` |
| `GargoyleServices` | `probe_floor_ahead` | `func_80105010` | `floor::probe_floor_ahead`; `ActorWorld + SpatialWorld` |
| `GargoyleServices` | `frame_time` | the state word (`func_800D8FF8`) | `EngineWorld::frame_time`; `EngineWorld` |
| `GargoyleServices` | `frame_masked` | `func_8001210C` | `FrameCounter::masked`; `EngineWorld` |
| `GargoyleServices` | `next_float_in` | `func_800DC178` | `Rng::next_float_in`; `EngineWorld` |
| `GargoyleServices` | `next_int_in` | `func_800DC128` | `Rng::next_int_in`; `EngineWorld` |
| `GargoyleServices` | `animation_timer` | `func_80101F24` | `animation::playback::timer`; `AnimationWorld` |
| `GargoyleServices` | `is_stopped` | `func_80101DDC` | `animation::playback::is_stopped`; `AnimationWorld` |
| `GargoyleServices` | `has_passed` | `func_80101E14` | `animation::playback::has_passed`; `AnimationWorld` |
| `GargoyleServices` | `play_animation` | `func_80102424` | `animation::playback::play_animation`; `AnimationWorld + EngineWorld` |
| `GargoyleServices` | `button_frames` | `_subaddiejoy_entrypoint_6` | `kit::joy::button_frames`; `JoyWorld` |
| `GargoyleServices` | `set_loop_pitch` | `_subaddieaudioloop_entrypoint_0` | `kit::audio::set_loop_pitch`; `ActorWorld + SoundWorld` |
| `GargoyleServices` | `stop_loop_sound` | `_subaddieaudioloop_entrypoint_2` | `kit::audio::stop_loop_sound`; `ActorWorld + SoundWorld` |
| `GargoyleServices` | `update_loop_sound` | `_subaddieaudioloop_entrypoint_4` | `kit::audio::update_loop_sound`; `ActorWorld + SoundWorld` |
| `GargoyleServices` | `update_loop_sound_in_range` | `_subaddieaudioloop_entrypoint_5` | `kit::audio::update_loop_sound_in_range`; `ActorWorld + SoundWorld + PlayerWorld + CutsceneWorld + ViewWorld` |
| `GargoyleServices` | `play_packed_positional_sound` | `func_800C4140` | `SoundWorld::play_packed_positional_sound`; `SoundWorld` |
| `GargoyleServices` | `defer_message` | `func_80108B04` | `spawn::defer_message`; `DeferredWorld` |
| `GargoyleServices` | `bone_overrides_of` | `func_8010262C` | `animation::posing::bone_overrides_of`; `ActorWorld + ModelRenderWorld` |
| `GargoyleServices` | `add_bone_override` | `func_800E0AFC` | `ModelRenderWorld::add_bone_override`; `ModelRenderWorld` |
| `GargoyleServices` | `scaled_model_radius` | `func_80103EAC` | `metrics::scaled_model_radius`; `ActorWorld + ModelWorld` |
| `GargoyleServices` | `explode_skeleton` | `_chskeletonexplode_entrypoint_6` | `exploder::skeleton::explode_skeleton`; `ExploderBounds` |
| `GargoyleServices` | `set_skeleton_sound_set` | `_chskeletonexplode_entrypoint_4` | `exploder::skeleton::set_skeleton_sound_set`; `ExploderBounds` |
| `GargoyleServices` | `set_respawn_state` | `func_80107070` | `respawn::set_respawn_state`; `PhysicsWorld + AnimationWorld + EngineWorld + ManagerWorld + SoundWorld + SpatialWorld + TriggerWorld` |
| `GargoyleServices` | `add_emitter` | `func_800B53A4` | `EmitterManager::add`; `ParticleWorld` |
| `GargoyleServices` | `set_bounce_hook` | `func_800BA544` | `EmitterSettings::set_last_bounce_callback`; `ParticleWorld` |
| `GargoyleServices` | `run_particle_script` | `func_800BABB8` | `ParticleWorld::run_particle_script`; `ParticleWorld` |
| `GargoyleServices` | `spawn_particles` | `func_800BA22C` | `Emitter::spawn`; `ParticleWorld` |
| `GargoyleServices` | `create_from_script` | `func_800BBCB8` | `ParticleWorld::create_from_script`; `ParticleWorld` |
| `GargoyleServices` | `map_ray_hit` | `func_800BF340` | `spatial::map_query::map_ray_hit`; `MapQueryWorld` |
| `GargoyleServices` | `fade_out_light` | `_chlightfader_entrypoint_1` | `EffectsWorld::fade_out_light`; `EffectsWorld` |
| `StoneDartGunServices` | `push_players_out_of_actor_column` | `func_8010C820` | `physics::push_out::push_players_out_of_actor_column`; `PhysicsEnv` |
| `StoneDartGunServices` | `nearest_prop_position_by_id_flat` | `_gccubesearch_entrypoint_13` | `spatial::prop_search::nearest_prop_position_by_id_flat`; `SpatialState + ActorWorld` |
| `StoneDartGunServices` | `first_prop_with_id_near` | `_gccubesearch_entrypoint_1` | `spatial::prop_search::first_prop_with_id_near`; `SpatialState + ActorWorld` |
| `StoneDartGunServices` | `frame_time` | the state word (`func_800D8FF8`) | `EngineWorld::frame_time`; `EngineWorld` |
| `StoneDartGunServices` | `animation_timer` | `func_80101F24` | `animation::playback::timer`; `AnimationWorld` |
| `StoneDartGunServices` | `set_animation_timer` | `func_80101EE4` | `animation::playback::set_timer`; `AnimationWorld` |
| `StoneDartGunServices` | `has_passed` | `func_80101E14` | `animation::playback::has_passed`; `AnimationWorld` |
| `StoneDartGunServices` | `start_animation` | `func_80101FDC` | `animation::playback::start_animation`; `AnimationWorld + EngineWorld` |
| `StoneDartGunServices` | `play_animation` | `func_80102424` | `animation::playback::play_animation`; `AnimationWorld + EngineWorld` |
| `StoneDartGunServices` | `button_frames` | `_subaddiejoy_entrypoint_6` | `kit::joy::button_frames`; `JoyWorld` |
| `StoneDartGunServices` | `stick` | `func_80016068` | `kit::joy::stick`; `JoyWorld` |
| `StoneDartGunServices` | `play_one_shot` | `_subaddieaudioquick_entrypoint_2` | `kit::audio::play_one_shot`; `ActorWorld + SoundWorld` |
| `StoneDartGunServices` | `play_one_shot_at` | `_subaddieaudioquick_entrypoint_3` | `kit::audio::play_one_shot_at`; `AnimationWorld + SoundWorld` |
| `StoneDartGunServices` | `set_loop_pitch` | `_subaddieaudioloop_entrypoint_0` | `kit::audio::set_loop_pitch`; `ActorWorld + SoundWorld` |
| `StoneDartGunServices` | `update_loop_sound` | `_subaddieaudioloop_entrypoint_4` | `kit::audio::update_loop_sound`; `ActorWorld + SoundWorld` |
| `StoneDartGunServices` | `play_positional_sound_muffled_underwater` | `func_800C4104` | `SoundWorld::play_positional_sound_muffled_underwater`; `SoundWorld` |
| `StoneDartGunServices` | `defer_message` | `func_80108B04` | `spawn::defer_message`; `DeferredWorld` |
| `StoneDartGunServices` | `yaw_relative_to` | `func_800E3AA4` | `bt_render::camera::current::yaw_relative_to`; `ViewWorld` |
| `StoneDartGunServices` | `run_particle_script` | `func_800BABB8` | `ParticleWorld::run_particle_script`; `ParticleWorld` |
| `StoneDartGunServices` | `set_emitter_min_y` | `func_800BA4D0` | `EmitterSettings::set_min_y`; `ParticleWorld` |
| `StoneDartGunServices` | `spawn_particles` | `func_800BA22C` | `Emitter::spawn`; `ParticleWorld` |
| `StoneDartGunServices` | `create_from_script` | `func_800BBCB8` | `ParticleWorld::create_from_script`; `ParticleWorld` |
| `StoneDartGunServices` | `set_part_selector` | `func_800DF744` | `ModelSettings::set_part_selector`; `ModelRenderWorld` |
| `StoneDartGunServices` | `set_standard_draw` | `func_80101870` | `model_draw::set_standard_draw`; `DrawWorld + ManagerWorld` |
| `StoneDartGunServices` | `move_actor` | `func_8010B990` | `physics::steps::move_actor`; `StepsEnv` |

Called directly (inside the bound): the `player_sense` readers, `turn_yaw_by`, `facing_target`, `spawn_at_point`, `spawn_at_actor`, `reset_activity_radius`, `of_marker`, the marks for deletion, the reply register, `prop_position_f32`, `NodeParameter`; the point lights through main's `LightServices`.

### The data types for W2b (`<Module>Data`, decomp symbols)

| Type | Symbols |
|---|---|
| `GargoyleData` (`Enemies::gargoyle`) | `D_80800D2C_chlavagargoyle`, `D_80800D3C_chlavagargoyle` |
| `FireballData` (`GargoyleData::fireball`) | `D_80800DC4`, `D_80800DD0`, `D_80800E08`, `D_80800E44`, `D_80800E50`, `D_80800E98`, `D_80800ED8` (all `_chlavagargoyle`) |
| `StoneDartGunData` (`Enemies::stone_dart_gun`) | `D_80800E78`, `D_80800E80`, `D_80800E8C`, `D_80800E9C`, `D_80800EAC`, `D_80800EBC`, `D_80800EE0` (all `_chstonedartgunhead`) |
| `DartData` (`StoneDartGunData::dart`) | `D_80800F58_chstonedartgunhead`, `D_80800FA0_chstonedartgunhead` |

### Stand-ins changed by regeneration (`tools/gen_world_forwarding.py`)

`crates/bt-game/src/world/forward/content_actors_enemies.rs` (new: the stand-ins of the three services traits) and `mod.rs` (`EnemiesWorld`). No override rows and no load rows.

### Foreign files touched (local hunks)

- `crates/bt-game-core/src/actors/framework/messages.rs`: `Message::ATTACH_POINT` (0x97), D-W5-78.
- `crates/bt-game-core/src/subsystems/physics/steps.rs`: `impl KindState for Motion {}`, the line P04 has too, D-W5-78.
- `crates/bt-game-content/src/state.rs`, `src/actors/enemies.rs`: the group's state, bundle and kind list.
- `mips-runner/port_tests/src/lib.rs`: four `pub mod` lines and two `MODULES` entries.

Helper adapters without `SPEC`: `content_actors_enemies_gargoyle_world` (the case's world), `content_actors_enemies_gargoyle_cases` (the case builder). Both are new; no shared test world of main was changed. The specs are generated by the worker's `scripts/gen_specs.py`.

### Coverage gaps (rule 20) and deviations

- **B-10 (subnormal):** one function carries the `b10` switch, found by a run of all 24 without any switch (w5-o0004): the gun's `update` (5 of 1500 cases). A yaw just above the smallest normal float makes the quotient of an angle and 360 subnormal; the console flushes it, the port's conversion to a whole number traps. Latent; row in `integration/deviations_sec5.md`. The other 23 entries are compared with the tiny values on and show no difference.
- **Failed spawns (P1-11):** the fireball's and the dart's spawn panic where the original writes through NULL; unreachable while the descriptors 0x402 and 0x123 have the standard constructor. The gun without a base prop panics where the original reads through NULL. Rows in `integration/deviations.md`; unit tests `a_fireball_that_cannot_be_made_panics`, `a_dart_that_cannot_be_made_panics`, `a_gun_without_a_base_prop_panics`.
- **The last-bounce hook:** the case sees only which symbol the emitter gets; that the port's hook is `puff` is the unit test `a_burst_ends_its_lumps_in_puffs`.
- **The kinds' tables** (ids, descriptors, hooks) are unit tests; the two `info` getters are compared by the descriptor's address.
- The local blocks stay finite: the original's float unit traps on a NaN operand.

### Verification

- Oracle, five runs: w5-o0001 (built; both specifications refused: a callback the gargoyle's file does not have, and an `allow` name without a size), w5-o0002 (the constructor stub's value), w5-o0003 (gargoyle green; the gun 11 of 13, `func_80100368` missing in `allow`), w5-o0004 (no `b10` switch: only the gun's `update` differs), w5-o0005: green, 2 specifications, 24 entries, 36,000 cases, 0 mismatches.
- Mutation: first round w5-0002 (415 frozen mutants of every ported body and its constants): 399 caught, 10 build errors, 6 survived. Ten compiling copies of the build errors are appended (m0415 to m0424). Tests were added for five survivors: m0000 and m0202 (the overlay numbers), m0301 (the spin at exactly 87), m0400 (the dart at exactly 150 units), m0407 (the motion written back after a move). m0098 (`blow_up`, yaw - 180 against + 180) is judged equivalent: both name the same direction. After the round the strike's test got the states' names (`UNENTERED` for 9), so m0369 lost its line and is left out; m0425 to m0428 are appended for the new text. Final round w5-0004 on the final tree, 428 mutants: 416 caught (7 of them by the unit tests), 11 build errors, 1 survived (m0098); source hash of the result = source hash of the final tree: yes. The eleventh build error, m0375, names its place by a count that the new text moved; its copy m0429 ran alone on the same tree (w5-0005: caught, hash yes). No other counted mutant moved (checked by script).
- Lints: `cargo fmt --check` and `clippy -D warnings` of both repos, `cargo doc -D warnings`, `lint_port.py`, `check_mapping.py tree`, `gen_world_forwarding.py --check`, `rest_fns.py` (0 open): green; on the final tree the formatting, clippy and doc checks ran in the closing gate only.
