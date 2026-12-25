## Findings: bt_game_content::actors::enemies::{armoured_caveman, biggafoot} (from overlays/ch/armouredcaveman.c, overlays/ch/biggafoot.c)

5b-2 of layer 5b: the armoured cavemen of Terrydactyland and the biggafoot of Hailfire Peaks with what it throws, 29 functions. `rest_fns.py` shows 0 open for the plan `5b/g2/armoured_caveman.md`.

| TU | Rust | Functions | Compared | Cases |
|---|---|---|---|---|
| `overlays/ch/armouredcaveman.c` | `armoured_caveman` | 10 | 10 | 1500 each |
| `overlays/ch/biggafoot.c` | `biggafoot` (14), `biggafoot::projectile` (5) | 19 | 19 | 1500 each |

### The port

- The modules join `enemy_kinds`, `EnemiesWorld` and `Enemies` (`ArmouredCavemanData`, `BiggafootData`). The entries carry `kind_data(284, ...)` and `kind_data(310, ...)` with the addresses of `D_80800B20_charmouredcaveman`, `D_80801094_chbiggafoot` and `D_808010DC_chbiggafoot`.
- The states are named `AnimationIndex` constants, since the state is the animation an actor plays.
- Both kinds use the block of the move steps, main's `Motion`, and keep words of their own in it: the caveman its number and its flag (integers in the velocity), the biggafoot its two timers and its wobble. Each has a view with a name. The projectile's block is `Flight`.
- The four tables of the caveman's voice are one list of `VoiceSound`.
- The four calls that morph the drawn model are one service, `morph_model`, as `MorphSection::apply_weights` takes them.
- The caveman's behaviour bit 17 is main's `set_in_snapshot`.

### Differences to the plan

- C3, C5 (caveman): the deflect is asked for the bit of the eggs, not for the players'. In IDLE a deflect and the test for an attack both run in one frame, so that the attack can replace the answer.
- C4, F11 (caveman): the contact kind is read from the caveman's own marker, not from the shot's. The "egg" is the blast of a clockwork egg; the plain egg, which `is_egg` tells, does nothing.
- C11: in the game's ending the biggafoot keeps its anchor, and the trigger timer starts there too; a biggafoot that is gone leaves before.
- C12: the sphere, the turned box and the sounds run in every state, only the wobble in the states 5 to 9. The frame starts with a step of the actor's timer. A stomp turns to the player too; it becomes collidable only until it is struck.
- C14, message 0x0E: the marks of the flight's sound are tested in order and the first passed one sounds.
- C15: the dialog of a strike is the only one besides the approach's and the last; there is none to greet.
- C19: when the player is not near, the trigger timer starts again; then the main player must also be noticeable.
- C22: the step after the last one has a fixed shot of its own, the last dialog and an animation; the update has nothing for the state that follows.
- C21, C23: the tables of the shots and the reverbs have four entries.
- C27: the smoke comes in every frame, without a test for the projectile being drawn.

### The services methods (one line each)

Rule 19a: a callee is a services method when the bound of its port item is wider than the kind's bound (`ActorWorld`), or the item lies outside the actors. That is the reason for every line below; the others are called directly.

| Trait | Method | Original | Port item and bound |
|---|---|---|---|
| `ArmouredCavemanServices` | `next_float_in` | `func_800DC178` | `Rng::next_float_in`; `EngineWorld` |
| `ArmouredCavemanServices` | `request_constant` | `func_80018820` | `Rumble::request_constant`; `EngineWorld` |
| `ArmouredCavemanServices` | `start_shake` | `func_800E15CC` | `camera::shakes::start_shake`; `CameraState + EngineWorld` |
| `ArmouredCavemanServices` | `ending_cutscene_runs` | `_glcutDll_entrypoint_20` | `cutscene::director::ending_cutscene_runs`; `DirectorBounds` |
| `ArmouredCavemanServices` | `progress_flag` | `func_800DA298` | `ProgressWorld::progress_flag`; `ProgressWorld` |
| `ArmouredCavemanServices` | `set_progress_flag` | `func_800DA544` | `ProgressWorld::set_progress_flag`; `ProgressWorld` |
| `ArmouredCavemanServices` | `progress_counter` | `func_800DA564` | `ProgressWorld::progress_counter`; `ProgressWorld` |
| `ArmouredCavemanServices` | `set_progress_counter` | `func_800DA7A8` | `ProgressWorld::set_progress_counter`; `ProgressWorld` |
| `ArmouredCavemanServices` | `count_progress_flags` | `func_800DA980` | `ProgressWorld::count_progress_flags`; `ProgressWorld` |
| `ArmouredCavemanServices` | `collected_state` | `func_800D0B68` | `collectibles::registry::collected_state`; `CollectibleServices` |
| `ArmouredCavemanServices` | `spawn_collectible` | `func_800D1000` | `collectibles::registry::spawn_collectible`; `CollectibleServices` |
| `ArmouredCavemanServices` | `is_stopped` | `func_80101DDC` | `animation::playback::is_stopped`; `AnimationWorld` |
| `ArmouredCavemanServices` | `has_passed` | `func_80101E14` | `animation::playback::has_passed`; `AnimationWorld` |
| `ArmouredCavemanServices` | `play_animation` | `func_80102424` | `animation::playback::play_animation`; `AnimationWorld + EngineWorld` |
| `ArmouredCavemanServices` | `turn_yaw` | `func_80102BF8` | `rotation::turn_yaw`; `ActorWorld + EngineWorld` |
| `ArmouredCavemanServices` | `move_actor` | `func_8010B990` | `physics::steps::move_actor`; `StepsEnv` |
| `ArmouredCavemanServices` | `keep_out_of_cylinder` | `_sudeflect_entrypoint_1` | `physics::deflect::keep_out_of_cylinder`; `DeflectWorld` |
| `ArmouredCavemanServices` | `has_transformation_in` | `func_800F64A4` | `player::api::queries::has_transformation_in`; `PlayersState` |
| `ArmouredCavemanServices` | `spawn_hit_sparks` | `func_80109600` | `HitWorld::spawn_hit_sparks`; `HitWorld` |
| `ArmouredCavemanServices` | `model_centre` | `func_80103DFC` | `metrics::model_centre`; `ActorWorld + ModelWorld` |
| `ArmouredCavemanServices` | `queue_reward_spawn` | `_chbaddiesetup_entrypoint_5` | `HitWorld::queue_reward_spawn`; `HitWorld` |
| `ArmouredCavemanServices` | `start_dialog` | `_subaddiedialog_entrypoint_11` | `kit::talk::start_dialog`; `DialogWorld` |
| `ArmouredCavemanServices` | `set_shot_scaled` | `_gcdialogcamera_entrypoint_3` | `dialog::camera::set_shot_scaled`; `DialogCameraBounds` |
| `ArmouredCavemanServices` | `play_one_shot_at` | `_subaddieaudioquick_entrypoint_3` | `kit::audio::play_one_shot_at`; `AnimationWorld + SoundWorld` |
| `ArmouredCavemanServices` | `play_one_shot_at_any` | `_subaddieaudioquick_entrypoint_4` | `kit::audio::play_one_shot_at_any`; `AnimationWorld + SoundWorld` |
| `ArmouredCavemanServices` | `run_sound_script` | `func_800C4350` | `SoundWorld::run_sound_script`; `SoundWorld` |
| `ArmouredCavemanServices` | `set_source_sound` | `func_800C301C` | `SoundWorld::set_source_sound`; `SoundWorld` |
| `ArmouredCavemanServices` | `set_source_pitch` | `func_800C31DC` | `SoundWorld::set_source_pitch`; `SoundWorld` |
| `ArmouredCavemanServices` | `set_source_volume` | `func_800C3058` | `SoundWorld::set_source_volume`; `SoundWorld` |
| `ArmouredCavemanServices` | `play_source` | `func_800C3BDC` | `SoundWorld::play_source`; `SoundWorld` |
| `ArmouredCavemanServices` | `create_from_script` | `func_800BBCB8` | `ParticleWorld::create_from_script`; `ParticleWorld` |
| `BiggafootServices` | `frame_time` | the state word | `EngineWorld::frame_time`; `EngineWorld` |
| `BiggafootServices` | `main_player` | `func_800F54E4` | `PartyWorld::main_player`; `PartyWorld` |
| `BiggafootServices` | `is_present` | `func_800F6438` | `player::api::queries::is_present`; `PlayersState` |
| `BiggafootServices` | `is_noticeable` | `func_800F6478` | `player::lifecycle::queries::is_noticeable`; `PlayersState + PlayerWorld + PlayerCollisionWorld + ManagerWorld` |
| `BiggafootServices` | `player_position` | `func_800F5A00` | `PlayerWorld::player_position_of`; `PlayerWorld` |
| `BiggafootServices` | `add_aim_offset` | `func_800F5BF0` | `player::api::queries::add_aim_offset`; `PlayersState` |
| `BiggafootServices` | `set_input_frozen_of` | `func_800F7F98` | `player::api::actions::set_input_frozen_of`; `PlayersState` |
| `BiggafootServices` | `in_special_sequence` | `func_800A9C98` | `SessionWorld::in_special_sequence`; `SessionWorld` |
| `BiggafootServices` | `ending_cutscene_runs` | `_glcutDll_entrypoint_20` | `cutscene::director::ending_cutscene_runs`; `DirectorBounds` |
| `BiggafootServices` | `progress_flag` | `func_800DA298` | `ProgressWorld::progress_flag`; `ProgressWorld` |
| `BiggafootServices` | `set_progress_flag` | `func_800DA544` | `ProgressWorld::set_progress_flag`; `ProgressWorld` |
| `BiggafootServices` | `clear_progress_flag` | `func_800DA524` | `ProgressWorld::clear_progress_flag`; `ProgressWorld` |
| `BiggafootServices` | `store_progress_flag` | `func_800DA3B8` | `ProgressWorld::store_progress_flag`; `ProgressWorld` |
| `BiggafootServices` | `props_of_id_and_selector` | `_subaddiemarker_entrypoint_1` | `kit::marker::props_of_id_and_selector`; `ActorWorld + SpatialWorld` |
| `BiggafootServices` | `is_stopped` | `func_80101DDC` | `animation::playback::is_stopped`; `AnimationWorld` |
| `BiggafootServices` | `has_passed` | `func_80101E14` | `animation::playback::has_passed`; `AnimationWorld` |
| `BiggafootServices` | `animation_timer` | `func_80101F24` | `animation::playback::timer`; `AnimationWorld` |
| `BiggafootServices` | `animation_id` | `func_801022E4` | `animation::playback::animation_id`; `AnimationWorld` |
| `BiggafootServices` | `start_animation` | `func_80101FDC` | `animation::playback::start_animation`; `AnimationWorld + EngineWorld` |
| `BiggafootServices` | `play_animation` | `func_80102424` | `animation::playback::play_animation`; `AnimationWorld + EngineWorld` |
| `BiggafootServices` | `turn_yaw` | `func_80102BF8` | `rotation::turn_yaw`; `ActorWorld + EngineWorld` |
| `BiggafootServices` | `move_actor` | `func_8010B990` | `physics::steps::move_actor`; `StepsEnv` |
| `BiggafootServices` | `defer_message` | `func_80108B04` | `spawn::defer_message`; `DeferredWorld` |
| `BiggafootServices` | `keep_out_of_sphere` | `_sudeflect_entrypoint_0` | `physics::deflect::keep_out_of_sphere`; `DeflectWorld` |
| `BiggafootServices` | `keep_out_of_turned_box` | `_sudeflect_entrypoint_3` | `physics::deflect::keep_out_of_turned_box`; `DeflectWorld` |
| `BiggafootServices` | `push_caught_players` | `_sudeflect_entrypoint_4` | `physics::deflect::push_caught_players`; `DeflectWorld` |
| `BiggafootServices` | `approach` | `_subaddiedialog_entrypoint_7` | `kit::talk::approach`; `ApproachWorld` |
| `BiggafootServices` | `start_dialog` | `_subaddiedialog_entrypoint_11` | `kit::talk::start_dialog`; `DialogWorld` |
| `BiggafootServices` | `set_shot_scaled` | `_gcdialogcamera_entrypoint_3` | `dialog::camera::set_shot_scaled`; `DialogCameraBounds` |
| `BiggafootServices` | `main_enter_pod` | `_capod_entrypoint_2` | `pod::main_enter_pod`; `PodWorld` |
| `BiggafootServices` | `main_leave_pod` | `_capod_entrypoint_3` | `pod::main_leave_pod`; `PodWorld` |
| `BiggafootServices` | `main_start_node_camera` | `_capod_entrypoint_6` | `pod::main_start_node_camera`; `PodWorld` |
| `BiggafootServices` | `main_node_camera_passed` | `_capod_entrypoint_17` | `pod::main_node_camera_passed`; `PodWorld` |
| `BiggafootServices` | `main_start_fixed_camera` | `_capod_entrypoint_20` | `pod::main_start_fixed_camera`; `PodWorld` |
| `BiggafootServices` | `morph_model` | `_dbmorph_entrypoint_3` | `MorphSection::apply_weights` on `vertices::vertices_with`; `ActorWorld + ModelWorld + ModelRenderWorld` |
| `BiggafootServices` | `standard_pre_draw` | `func_801015D0` | `model_draw::standard_pre_draw`; `DrawWorld` |
| `BiggafootServices` | `play_in_channel` | `func_8010D930` | `HitWorld::play_in_channel`; `HitWorld` |
| `BiggafootServices` | `play_one_shot` | `_subaddieaudioquick_entrypoint_2` | `kit::audio::play_one_shot`; `ActorWorld + SoundWorld` |
| `BiggafootServices` | `play_one_shot_at` | `_subaddieaudioquick_entrypoint_3` | `kit::audio::play_one_shot_at`; `AnimationWorld + SoundWorld` |
| `BiggafootServices` | `play_one_shot_at_any` | `_subaddieaudioquick_entrypoint_4` | `kit::audio::play_one_shot_at_any`; `AnimationWorld + SoundWorld` |
| `BiggafootServices` | `run_sound_script` | `func_800C4350` | `SoundWorld::run_sound_script`; `SoundWorld` |
| `BiggafootServices` | `set_source_reverb` | `func_800C32C4` | `SoundWorld::set_source_reverb`; `SoundWorld` |
| `BiggafootServices` | `play_source` | `func_800C3BDC` | `SoundWorld::play_source`; `SoundWorld` |
| `BiggafootServices` | `create_from_script` | `func_800BBCB8` | `ParticleWorld::create_from_script`; `ParticleWorld` |
| `BiggafootServices` | `explode` | `_chexploder_entrypoint_3` | `exploder::explode`; `ExploderBounds` |
| `BiggafootServices` | `set_exploder_speed` | `_chexploder_entrypoint_6` | `exploder::set_exploder_speed`; `ExploderBounds` |
| `BiggafootServices` | `set_exploder_section` | `_chexploder_entrypoint_9` | `exploder::set_exploder_section`; `ExploderBounds` |

Called directly (inside the bound): `spawn_at_point`, `send_to_marker`, `of_marker`, the reply registers (the exploder of a message), `set_collidable`, `reset_activity_radius`, `is_egg`, `yaw_to_player`, `yaw_towards`, `turn_yaw_by`, `set_scale`, the fade's `start_fade_out` and `alpha`, the players' sense, the marks for deletion and all arithmetic.

### The data types for W2b (`<Module>Data`, decomp symbols)

| Type | Symbols |
|---|---|
| `ArmouredCavemanData` (`Enemies::armoured_caveman`) | `D_80800B68`, `D_80800B78`, `D_80800BA4`, `D_80800BB0`, `D_80800BBC`, `D_80800BCC`, `D_80800BDC`, `D_80800BEC`, `D_80800BF4`, `D_80800BFC`, `D_80800C08`, `D_80800C14`, `D_80800C20` (all `_charmouredcaveman`) |
| `BiggafootData` (`Enemies::biggafoot`) | `D_80801030`, `D_80801038`, `D_80801124`, `D_8080113C`, `D_80801148`, `D_80801154`, `D_8080115C`, `D_80801170`, `D_80801188`, `D_80801198`, `D_808011B4`, `D_808011C4`, `D_808011D4`, `D_808011E4`, `D_808011F4`, `D_80801200`, `D_80801208`, `D_80801218`, `D_80801224` (all `_chbiggafoot`) |
| `ProjectileData` (`BiggafootData::projectile`) | `D_80801238`, `D_80801244` (`_chbiggafoot`) |

The lists of marks lose the negative number that ends them.

### Stand-ins changed by regeneration (`tools/gen_world_forwarding.py`)

`crates/bt-game/src/world/forward/content_actors_enemies.rs` (the stand-ins of the two services traits) and `mod.rs`. No override rows and no load rows.

### Foreign files touched (local hunks)

- `crates/bt-game-content/src/state.rs`, `src/actors/enemies.rs`: the fields, the modules, the bundles and the kind lists.
- `mips-runner/port_tests/src/lib.rs`: three `pub mod` lines and two `MODULES` entries.
- `mips-runner/port_tests/src/content_actors_enemies_gargoyle_world.rs` (shared): `Local::Flight`, also for what the biggafoot's getter spawns, and in the descriptor `marker_kind` (which `is_egg` reads) and the message hook (the callback `a.on_message`). Its ten other users ran with it and are green: `boxing_glove`, `stomping_plains_foot`, `piranha`, `crystal_baddie`, `tnt_box`, `minjo`, `lava_hand`, `stone_dart_gun`, `gargoyle`, `wall_snake`.

Helper adapter without `SPEC`: `content_actors_enemies_armoured_caveman_world` (the services of both kinds). The two specs are generated by the worker's `scripts/gen_specs.py`.

### Coverage gaps (rule 20) and deviations

- **No filter for small numbers (B-10).** The cases agree without one.
- **The main player** is asked for once in `face_player`; the original asks twice for the same answer (the getter has no effect). The adapter asks again and compares; the cases keep one main player for the frame.
- **Reads through null** and behind a table: eight rows in `integration/deviations.md`. The cases give a hit an attacker, the throw's shot a projectile, a projectile a thrower, the biggafoot its home prop and the countdown a step below 4. Each stop of the port has a unit test.
- **The state after a change** is a stub's effect that the cases do not have (`func_80102424`), so the state stays on both sides; the unit tests follow it after a real change, the caveman's flags too.
- **The kinds' tables** (ids, descriptors, hooks) are a unit test; the `info` getters are compared by the descriptor's address.

### Verification

- **Oracle:** `w17-o0001` to `w17-o0005`. On the final sources `w17-o0005` (`biggafoot`, after two more case values) with 19 of 19 entries and `w17-o0004` (`armoured_caveman`, unchanged since) with 10 of 10: 1500 cases each, 0 mismatches; the mutation jobs' baselines ran both again. The ten other users of `gargoyle_world` in `w17-o0002`: green.
- **Unit tests:** 18 of the three modules, green.
- **Mutation:** 436 mutants, 434 caught (7 by a unit test), 2 build errors, 0 equivalent, 0 survivors. The first pass in three chunks (`w17-0002` to `w17-0004`, after a first try of chunk a in `w17-0001`) left four survivors; all were gaps of the tests, none a fault of the port. Then, on the frozen sources, the three chunks again (`w17-0005` to `w17-0007`) and the whole job as the last round (`w17-0008`: 405 verdicts carried over, 31 mutants run). Source hash of the result = source hash of the final tree: yes.
  - Survivors of the first pass, all caught now: m0133 (`is_beaten_by`, the edge of the angle: the unit test used a wrong angle), m0182 (the overlay's number: the unit test compared the constant with itself), m0326 and m0328 (`on_message`, the upper bound of the wobble's weight and the model argument 1: neither value was among the oracle's cases).
  - Build errors with a caught counterpart: m0351 (m0434, no projectile is spawned), m0428 (m0435, no stop without an exploder).
- **Lints:** clippy with `-D warnings`, rustfmt, `cargo doc`, `lint_port.py`, `check_mapping.py tree`, `gen_world_forwarding.py --check`, `spec_skeleton.py --check` and `rest_fns.py`: clean.
