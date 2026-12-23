## Findings: bt_game_content::actors::enemies::{boxing_glove, stomping_plains_foot, tnt_box} (from overlays/ch/{boxingglove, dino/foot, tnt/box}.c)

5b-3 of layer 5b, the group's third unit: the boxing glove with its base, the foot of the Stomping Plains and the TNT box with its stick, 33 functions. `rest_fns.py` shows 0 open for the plan `5b/g3/boxing_glove.md`.

| TU | Rust | Functions | Compared | Cases |
|---|---|---|---|---|
| `overlays/ch/boxingglove.c` | `boxing_glove`, `boxing_glove::base` | 10 | 10 | 1500 each |
| `overlays/ch/dino/foot.c` | `stomping_plains_foot` | 11 | 11 | 1500 each |
| `overlays/ch/tnt/box.c` | `tnt_box`, `tnt_box::stick` | 12 | 12 | 1500 each |

### The port

- The three modules join `enemy_kinds`, `EnemiesWorld` and `Enemies` (`BoxingGloveData`, `StompingPlainsFootData`, `TntBoxData`). Every `KindEntry` carries `kind_data(OVERLAY, symbol address)` (overlays 241, 265 and 481).
- The glove's data block 0 is the typed `AvoidedSpheres`, made at the spawn (`ActorInfo::data_blocks`). The glove's and the base's local block is `Home`, the foot's `FootLocal`, the stick's main's `Motion`; the box has none.
- The states are named `AnimationIndex` constants, since each kind's state is the animation it plays.
- The two explosions share `blast` (flare and sparks) and `boom` (flash, sound, shake, rumble), which the original writes out twice.

Difference to the plan: `func_800F1E6C` (`yaw_towards_point`) stores the yaw 0.0 when the glove and the player share x and z; the plan says that the yaw stays. The port uses `unwrap_or(0.0)`, as the original.

### The services methods (one line each)

Rule 19a: a callee is a services method when the bound of its port item is wider than the kind's bound (`ActorWorld`, for the box with `LightServices`). That is the reason for every line below; the others are called directly.

| Trait | Method | Original | Port item and bound |
|---|---|---|---|
| `BoxingGloveServices` | `main_player` | `func_800F54E4` | `PartyWorld::main_player`; `PartyWorld` |
| `BoxingGloveServices` | `main_player_control_lock` | `func_8008FF18` | `player::api::main_player::main_player_control_lock`; `PlayersState` |
| `BoxingGloveServices` | `predicted_position` | `func_8010D09C` | `player_sense::predicted_position`; `PlayerWorld + EngineWorld` |
| `BoxingGloveServices` | `frame_time` | the state word (`func_800D8FF8`) | `EngineWorld::frame_time`; `EngineWorld` |
| `BoxingGloveServices` | `next_float_in` | `func_800DC178` | `Rng::next_float_in`; `EngineWorld` |
| `BoxingGloveServices` | `is_stopped` | `func_80101DDC` | `animation::playback::is_stopped`; `AnimationWorld` |
| `BoxingGloveServices` | `play_animation` | `func_80102424` | `animation::playback::play_animation`; `AnimationWorld + EngineWorld` |
| `BoxingGloveServices` | `start_animation` | `func_80101FDC` | `animation::playback::start_animation`; `AnimationWorld + EngineWorld` |
| `BoxingGloveServices` | `progress_flag` | `func_800DA298` | `ProgressWorld::progress_flag`; `ProgressWorld` |
| `BoxingGloveServices` | `map_segment_hit` | `func_800BEF00` | `spatial::map_query::map_segment_hit`; `MapQueryWorld` |
| `BoxingGloveServices` | `play_one_shot` | `_subaddieaudioquick_entrypoint_2` | `kit::audio::play_one_shot`; `ActorWorld + SoundWorld` |
| `BoxingGloveServices` | `update_loop_sound` | `_subaddieaudioloop_entrypoint_4` | `kit::audio::update_loop_sound`; `ActorWorld + SoundWorld` |
| `StompingPlainsFootServices` | `main_player` | `func_800F54E4` | `PartyWorld::main_player`; `PartyWorld` |
| `StompingPlainsFootServices` | `is_present` | `func_800F6438` | `PlayerWorld::is_present`; `PlayerWorld` |
| `StompingPlainsFootServices` | `is_noticeable` | `func_800F6478` | `player::lifecycle::queries::is_noticeable`; `PlayersState + PlayerWorld + PlayerCollisionWorld + ManagerWorld` |
| `StompingPlainsFootServices` | `player_position` | `func_800F5A00` | `PlayerWorld::player_position_of`; `PlayerWorld` |
| `StompingPlainsFootServices` | `predicted_position` | `func_8010D09C` | `player_sense::predicted_position`; `PlayerWorld + EngineWorld` |
| `StompingPlainsFootServices` | `frame_time` | the state word (`func_800D8FF8`) | `EngineWorld::frame_time`; `EngineWorld` |
| `StompingPlainsFootServices` | `animation_timer` | `func_80101F24` | `animation::playback::timer`; `AnimationWorld` |
| `StompingPlainsFootServices` | `is_stopped` | `func_80101DDC` | `animation::playback::is_stopped`; `AnimationWorld` |
| `StompingPlainsFootServices` | `has_passed` | `func_80101E14` | `animation::playback::has_passed`; `AnimationWorld` |
| `StompingPlainsFootServices` | `play_animation` | `func_80102424` | `animation::playback::play_animation`; `AnimationWorld + EngineWorld` |
| `StompingPlainsFootServices` | `play_one_shot` | `_subaddieaudioquick_entrypoint_2` | `kit::audio::play_one_shot`; `ActorWorld + SoundWorld` |
| `StompingPlainsFootServices` | `play_one_shot_at` | `_subaddieaudioquick_entrypoint_3` | `kit::audio::play_one_shot_at`; `AnimationWorld + SoundWorld` |
| `StompingPlainsFootServices` | `progress_flag` | `func_800DA298` | `ProgressWorld::progress_flag`; `ProgressWorld` |
| `StompingPlainsFootServices` | `set_progress_flag` | `func_800DA544` | `ProgressWorld::set_progress_flag`; `ProgressWorld` |
| `StompingPlainsFootServices` | `ending_cutscene_runs` | `_glcutDll_entrypoint_20` | `cutscene::director::ending_cutscene_runs`; `DirectorBounds` |
| `StompingPlainsFootServices` | `show_intro_text` | `_chintrotext_entrypoint_1` | `ui::intro_text::show_intro_text`; `IntroTextBounds` |
| `StompingPlainsFootServices` | `enter_pod_with_node_camera` | `_capod_entrypoint_13` | `camera::pod::main_enter_pod_with_node_camera`; `PodWorld` |
| `StompingPlainsFootServices` | `set_theme_phase` | `func_800FDC28` | `Theme::set_theme_phase`; `MusicWorld` |
| `StompingPlainsFootServices` | `create_from_script` | `func_800BBCB8` | `ParticleWorld::create_from_script`; `ParticleWorld` |
| `StompingPlainsFootServices` | `start_shake` | `func_800E15CC` | `camera::shakes::start_shake`; `CameraState + EngineWorld` |
| `StompingPlainsFootServices` | `start_rumble` | `func_80018820` | `Rumble::request_constant`; `EngineWorld` |
| `StompingPlainsFootServices` | `send_interrupt` | `func_800F7B9C` | `player::state_machine::send_interrupt`; `PlayersState + StateTableWorld` |
| `StompingPlainsFootServices` | `hit_from_marker` | `func_800F79DC` | `state_machine::requests::hit_from_marker`; `SendBounds` |
| `StompingPlainsFootServices` | `place_shadow` | `_chbadshad_entrypoint_1` | `shadow::place_shadow`; `ShadowWorld` |
| `StompingPlainsFootServices` | `set_standard_draw` | `func_80101870` | `model_draw::set_standard_draw`; `DrawWorld + ManagerWorld` |
| `TntBoxServices` | `main_player` | `func_800F54E4` | `PartyWorld::main_player`; `PartyWorld` |
| `TntBoxServices` | `player_touches_actor` | `func_8010CEF8` | `player_sense::player_touches_actor`; `ActorWorld + PlayerWorld + PartyWorld` |
| `TntBoxServices` | `shoot` | `func_800F7A7C` | `state_machine::requests::shoot`; `SendBounds` |
| `TntBoxServices` | `main_player_hit` | `func_80090494` | `player::api::main_player::main_player_hit`; `PartyWorld + StateMachineWorld` |
| `TntBoxServices` | `frame_time` | the state word (`func_800D8FF8`) | `EngineWorld::frame_time`; `EngineWorld` |
| `TntBoxServices` | `frame_count` | `func_8001211C` | `FrameCounter::frames`; `EngineWorld` |
| `TntBoxServices` | `next_float_in` | `func_800DC178` | `Rng::next_float_in`; `EngineWorld` |
| `TntBoxServices` | `is_stopped` | `func_80101DDC` | `animation::playback::is_stopped`; `AnimationWorld` |
| `TntBoxServices` | `has_passed` | `func_80101E14` | `animation::playback::has_passed`; `AnimationWorld` |
| `TntBoxServices` | `play_animation` | `func_80102424` | `animation::playback::play_animation`; `AnimationWorld + EngineWorld` |
| `TntBoxServices` | `button_frames` | `_subaddiejoy_entrypoint_6` | `kit::joy::button_frames`; `JoyWorld` |
| `TntBoxServices` | `defer_message` | `func_80108B04` | `spawn::defer_message`; `DeferredWorld` |
| `TntBoxServices` | `set_respawn_state` | `func_80107070` | `respawn::set_respawn_state`; `PhysicsWorld + AnimationWorld + EngineWorld + ManagerWorld + SoundWorld + SpatialWorld + TriggerWorld` |
| `TntBoxServices` | `scaled_model_radius` | `func_80103EAC` | `metrics::scaled_model_radius`; `ActorWorld + ModelWorld` |
| `TntBoxServices` | `move_actor` | `func_8010B990` | `physics::steps::move_actor`; `StepsEnv` |
| `TntBoxServices` | `in_map_bounds` | `func_800BFA1C` | `spatial::map_query::in_map_bounds`; `SceneWorld` |
| `TntBoxServices` | `play_one_shot` | `_subaddieaudioquick_entrypoint_2` | `kit::audio::play_one_shot`; `ActorWorld + SoundWorld` |
| `TntBoxServices` | `start_shake_at` | `func_800E1610` | `camera::shakes::start_shake_at`; `CameraState + EngineWorld` |
| `TntBoxServices` | `start_rumble` | `func_80018820` | `Rumble::request_constant`; `EngineWorld` |
| `TntBoxServices` | `fade_out_light` | `_chlightfader_entrypoint_1` | `EffectsWorld::fade_out_light`; `EffectsWorld` |
| `TntBoxServices` | `add_emitter` | `func_800B53A4` | `EmitterManager::add`; `ParticleWorld` |
| `TntBoxServices` | `run_particle_script` | `func_800BABB8` | `ParticleWorld::run_particle_script`; `ParticleWorld` |
| `TntBoxServices` | `set_emitter_asset` | `func_800BA3FC` | `Emitter::set_asset`; `ParticleWorld` |
| `TntBoxServices` | `spawn_particles` | `func_800BA22C` | `Emitter::spawn`; `ParticleWorld` |
| `TntBoxServices` | `create_from_script` | `func_800BBCB8` | `ParticleWorld::create_from_script`; `ParticleWorld` |
| `TntBoxServices` | `set_standard_draw` | `func_80101870` | `model_draw::set_standard_draw`; `DrawWorld + ManagerWorld` |
| `TntBoxServices` | `set_draw_distance_of` | `func_80101970` | `model_draw::set_draw_distance_of`; `DrawWorld + ManagerWorld` |
| `TntBoxServices` | `set_render_mode` | `func_800DF830` | `ModelRenderWorld::set_render_mode`; `ModelRenderWorld` |
| `TntBoxServices` | `set_env_alpha` | `func_800DF410` | `ModelRenderWorld::set_env_alpha`; `ModelRenderWorld` |
| `TntBoxServices` | `cached_asset` | `func_800D674C` | `ModelWorld::cached_asset`; `ModelWorld` |
| `TntBoxServices` | `draw_model` | `func_800DE448` | `ModelRenderWorld::draw_model`; `ModelRenderWorld` |

Called directly (inside the bound): the `player_sense` readers, `yaw_to_player`, `first_of_id`, `actors_of_id`, `of_marker`, `set_collidable`, the fade's tint and alpha, `spawn_at_actor`, the marks for deletion; the point light through main's `LightServices`.

### The data types for W2b (`<Module>Data`, decomp symbols)

| Type | Symbols |
|---|---|
| `BoxingGloveData` (`Enemies::boxing_glove`) | `D_80800798`, `D_808007A0` (both `_chboxingglove`) |
| `StompingPlainsFootData` (`Enemies::stomping_plains_foot`) | `D_80800860`, `D_80800880`, `D_80800890`, `D_808008A0` (all `_chdinofoot`) |
| `TntBoxData` (`Enemies::tnt_box`) | `D_808008D0`, `D_808008F4`, `D_80800938`, `D_80800A18`, `D_80800A3C`, `D_80800A78`, `D_80800A80`, `D_80800AC8` (all `_chtntbox`) |

### Stand-ins changed by regeneration (`tools/gen_world_forwarding.py`)

`crates/bt-game/src/world/forward/content_actors_enemies.rs` (the stand-ins of the three services traits) and `mod.rs`. No override rows and no load rows.

### Foreign files touched (local hunks)

- `crates/bt-game-content/src/state.rs`, `src/actors/enemies.rs`: the three fields, modules, bundles and kind lists.
- `mips-runner/port_tests/src/lib.rs`: four `pub mod` lines and three `MODULES` entries.
- `mips-runner/port_tests/src/content_actors_enemies_gargoyle_world.rs` (gargoyle's world `EnemyCase`), every change:
  - `call`, `main`, `at`, `aref`, `option_arg`, `script_arg` and `actor_stub` are `pub(crate)`; new: `marker_arg`;
  - the variants `Local::Home`, `Foot`, `Unused` and `Stick` with their arms (typing the local block and writing it back);
  - `type_local` ignores an actor that is typed already;
  - `set_light_radii_pair` is the case's stub instead of `never!`;
  - `set_light_colour` passes the TNT box's table for the box's colour, a copy in the frame for the others;
  - `set_light_position` takes the local block as the point's place only for `Local::Motion` (the fireball);
  - comments and the message of `never!` name the enemies.

  The lava hand's unit (w6) makes some of the same changes with the same text; the merge has to keep one copy of each.

Helper adapter without `SPEC`: `content_actors_enemies_boxing_glove_world` (the three services traits over `EnemyCase`). The specs are generated by the worker's `scripts/gen_specs.py`.

### Coverage gaps (rule 20) and deviations

- **B-10 (subnormal):** no entry carries a `b10` switch; all 33 are compared with the tiny values on and show no difference.
- **A glove without a base and a stick that cannot be made** panic where the original goes through NULL (unit tests). Rows in `integration/deviations.md`.
- **A throw at a player too far above with a range below 5 units** traps in the original (the root of a negative number); the port's speed is NaN there. Only a model radius below 5 gives such a range. The cases leave it out.
- **The alpha the foot is drawn with** is a unit test: the stub of the standard draw does not see it.
- **The kinds' tables** (ids, descriptors, hooks) and the empty data block at the spawn are unit tests; the `info` getters are compared by the descriptor's address.

### Verification

- Oracle: eight tickets, four of which ran the cases.
  - w5-o0001 and w5-o0003 ended as build errors (the forwarding was not regenerated; a type in an adapter); w5-o0002 and w5-o0004 were cancelled before their start.
  - w5-o0005: 28 of the 33 entries green. The other five were the harness side: the stub of the light's colour named a copy in the frame where the original passes its table, and in 174 cases the glove's base was marked for deletion, so that the original reads through NULL.
  - w5-o0006: green, 3 specifications, 33 entries, 49,500 cases, 0 mismatches; gargoyle's and the stone dart gun's 24 entries, whose shared world changed, are green in the same run.
  - w5-o0007 and w5-o0008 (the TNT box again, after the first mutation round): the actors have tints of their own and the player also stands exactly at the throw's range. In w5-o0007 the original trapped in 63 cases (below); w5-o0008 leaves those out and is green, 12 entries, 18,000 cases.
- Mutation: final round w5-0003 on the final tree, 370 mutants: 365 caught by the oracle, 5 by a unit test alone, 0 survived, 0 build errors; source hash of the result = source hash of the final tree: yes.
  - Caught by a unit test alone: the three overlay numbers (`m0000`, `m0091`, `m0229`), which only the registry reads, and the foot's alpha at its draw (`m0126`, `m0176`).
  - The first round (w5-0001, the same mutants) left four: `m0126` and `m0176` (closed by the unit test of the draw), `m0321` (`drop <= -range`: the player exactly at the range) and `m0327` (the stick's tint: every actor had the same one); the last two are closed by cases.
  - 378 mutants are frozen. Eight do not compile and were left out of both rounds: seven have a compiling copy (`m0371` to `m0377`); `m0268` changes the length of an array type in a signature, for which there is no compiling form.
- Lints: `cargo fmt --check` and `clippy -D warnings` of both repos, `cargo doc -D warnings`, `lint_port.py`, `check_mapping.py tree`, `gen_world_forwarding.py --check`, `rest_fns.py` (0 open): green.
