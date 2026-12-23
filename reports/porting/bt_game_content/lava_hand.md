## Findings: bt_game_content::actors::enemies::{lava_hand, wall_snake} (from overlays/ch/{lava/hand, wallsnakebaddy}.c)

5b-3 of layer 5b, the group's second unit: the lava hand with its flames and the wall snake, 18 functions. `rest_fns.py` shows 0 open for the plan `5b/g3/lava_hand.md`.

| TU | Rust | Functions | Compared | Cases |
|---|---|---|---|---|
| `overlays/ch/lava/hand.c` | `lava_hand`, `lava_hand::flame` | 12 | 12 | 1500 each |
| `overlays/ch/wallsnakebaddy.c` | `wall_snake` | 6 | 6 | 1500 each |

### The port

- Both kinds' modules join `enemy_kinds`, `EnemiesWorld` and `Enemies` (`LavaHandData`, `WallSnakeData`). Every `KindEntry` carries `kind_data(OVERLAY, symbol address)` (overlays 591 and 471).
- The hand's local block is `LavaHandLocal`: the light's id (`Option<LightId>`, 0 for none) and its two radii. The actor's target yaw is the scale of the risen hand and the flame's target pitch the running number of its hand's marker, as in the original.
- The original's repeated cases are one body each: `burn` for both sides (the state it sinks into is a parameter), `sink`, `swipe`, the sound cues as a table of marks and pitch bounds.
- The snake has no local state.

Four differences to the plan, accepted by the coordinator with the short list: `set_draw_layer` is main's name for `func_8010A800`; the snake's reward goes through `HitWorld::queue_reward_spawn` and not through a method of `DeferredWorld`; a flame without a partner panics; `cached_asset` gives an `Option`.

### The services methods (one line each)

Rule 19a: a callee is a services method when the bound of its port item is wider than the kind's bound (`ActorWorld`, for the hand with `LightServices`). That is the reason for every line below; the others are called directly.

| Trait | Method | Original | Port item and bound |
|---|---|---|---|
| `LavaHandServices` | `main_player` | `func_800F54E4` | `PartyWorld::main_player`; `PartyWorld` |
| `LavaHandServices` | `player_position` | `func_800F5A00` | `PlayerWorld::player_position_of`; `PlayerWorld` |
| `LavaHandServices` | `frame_time` | the state word (`func_800D8FF8`) | `EngineWorld::frame_time`; `EngineWorld` |
| `LavaHandServices` | `next_unit` | `func_800DC0C0` | `Rng::next_unit`; `EngineWorld` |
| `LavaHandServices` | `next_float_in` | `func_800DC178` | `Rng::next_float_in`; `EngineWorld` |
| `LavaHandServices` | `next_int_in` | `func_800DC128` | `Rng::next_int_in`; `EngineWorld` |
| `LavaHandServices` | `animation_timer` | `func_80101F24` | `animation::playback::timer`; `AnimationWorld` |
| `LavaHandServices` | `is_stopped` | `func_80101DDC` | `animation::playback::is_stopped`; `AnimationWorld` |
| `LavaHandServices` | `has_passed` | `func_80101E14` | `animation::playback::has_passed`; `AnimationWorld` |
| `LavaHandServices` | `play_animation` | `func_80102424` | `animation::playback::play_animation`; `AnimationWorld + EngineWorld` |
| `LavaHandServices` | `button_frames` | `_subaddiejoy_entrypoint_6` | `kit::joy::button_frames`; `JoyWorld` |
| `LavaHandServices` | `set_model` | `func_80103140` | `model::set_model`; `ResourceWorld` |
| `LavaHandServices` | `bone_position` | `_subaddieskeleton_entrypoint_0` | `kit::skeleton::bone_position`; `ResourceWorld` |
| `LavaHandServices` | `set_loop_pitch` | `_subaddieaudioloop_entrypoint_0` | `kit::audio::set_loop_pitch`; `ActorWorld + SoundWorld` |
| `LavaHandServices` | `set_loop_volume` | `_subaddieaudioloop_entrypoint_1` | `kit::audio::set_loop_volume`; `ActorWorld + SoundWorld` |
| `LavaHandServices` | `stop_loop_sound` | `_subaddieaudioloop_entrypoint_2` | `kit::audio::stop_loop_sound`; `ActorWorld + SoundWorld` |
| `LavaHandServices` | `update_loop_sound` | `_subaddieaudioloop_entrypoint_4` | `kit::audio::update_loop_sound`; `ActorWorld + SoundWorld` |
| `LavaHandServices` | `play_packed_positional_sound` | `func_800C4140` | `SoundWorld::play_packed_positional_sound`; `SoundWorld` |
| `LavaHandServices` | `defer_message` | `func_80108B04` | `spawn::defer_message`; `DeferredWorld` |
| `LavaHandServices` | `set_respawn_state` | `func_80107070` | `respawn::set_respawn_state`; `PhysicsWorld + AnimationWorld + EngineWorld + ManagerWorld + SoundWorld + SpatialWorld + TriggerWorld` |
| `LavaHandServices` | `run_particle_script` | `func_800BABB8` | `ParticleWorld::run_particle_script`; `ParticleWorld` |
| `LavaHandServices` | `set_standard_draw` | `func_80101870` | `model_draw::set_standard_draw`; `DrawWorld + ManagerWorld` |
| `LavaHandServices` | `standard_pre_draw` | `func_801015D0` | `model_draw::standard_pre_draw`; `DrawWorld` |
| `LavaHandServices` | `cached_asset` | `func_800D674C` | `ModelWorld::cached_asset`; `ModelWorld` |
| `LavaHandServices` | `set_env_alpha` | `func_800DF410` | `ModelRenderWorld::set_env_alpha`; `ModelRenderWorld` |
| `LavaHandServices` | `set_render_mode` | `func_800DF830` | `ModelRenderWorld::set_render_mode`; `ModelRenderWorld` |
| `LavaHandServices` | `draw_model` | `func_800DE498` | `ModelRenderWorld::draw_model`; `ModelRenderWorld` |
| `WallSnakeServices` | `main_player` | `func_800F54E4` | `PartyWorld::main_player`; `PartyWorld` |
| `WallSnakeServices` | `player_height` | `func_800F5F7C` | `player::movement::position::Position::y`; `PlayersState` |
| `WallSnakeServices` | `frame_time` | the state word (`func_800D8FF8`) | `EngineWorld::frame_time`; `EngineWorld` |
| `WallSnakeServices` | `frame_count` | `func_8001211C` | `FrameCounter::frames`; `EngineWorld` |
| `WallSnakeServices` | `animation_timer` | `func_80101F24` | `animation::playback::timer`; `AnimationWorld` |
| `WallSnakeServices` | `is_stopped` | `func_80101DDC` | `animation::playback::is_stopped`; `AnimationWorld` |
| `WallSnakeServices` | `has_passed` | `func_80101E14` | `animation::playback::has_passed`; `AnimationWorld` |
| `WallSnakeServices` | `play_animation` | `func_80102424` | `animation::playback::play_animation`; `AnimationWorld + EngineWorld` |
| `WallSnakeServices` | `button_frames` | `_subaddiejoy_entrypoint_6` | `kit::joy::button_frames`; `JoyWorld` |
| `WallSnakeServices` | `play_one_shot` | `_subaddieaudioquick_entrypoint_2` | `kit::audio::play_one_shot`; `ActorWorld + SoundWorld` |
| `WallSnakeServices` | `set_respawn_state` | `func_80107070` | `respawn::set_respawn_state`; `PhysicsWorld + AnimationWorld + EngineWorld + ManagerWorld + SoundWorld + SpatialWorld + TriggerWorld` |
| `WallSnakeServices` | `probe_floor_ahead` | `func_80105010` | `floor::probe_floor_ahead`; `ActorWorld + SpatialWorld` |
| `WallSnakeServices` | `drops_reward` | `func_8010A430` | `combat::drops_reward`; `HitWorld` |
| `WallSnakeServices` | `queue_reward_spawn` | `_chbaddiesetup_entrypoint_5` | `HitWorld::queue_reward_spawn`; `HitWorld` |
| `WallSnakeServices` | `set_part_selector` | `func_800DF744` | `ModelRenderWorld::set_part_selector`; `ModelRenderWorld` |
| `WallSnakeServices` | `set_standard_draw` | `func_80101870` | `model_draw::set_standard_draw`; `DrawWorld + ManagerWorld` |
| `WallSnakeServices` | `bone_position` | `func_800DBEFC` | `ModelPoints::get`; `EngineWorld` |
| `WallSnakeServices` | `add_emitter` | `func_800B53A4` | `EmitterManager::add`; `ParticleWorld` |
| `WallSnakeServices` | `set_emitter_asset_type_from` | `func_800BA670` | `Emitter::set_asset_type_from`; `ParticleWorld` |
| `WallSnakeServices` | `run_particle_script` | `func_800BABB8` | `ParticleWorld::run_particle_script`; `ParticleWorld` |
| `WallSnakeServices` | `configure_emitter` | `func_800BAB80` | `ParticleWorld::configure_emitter`; `ParticleWorld` |
| `WallSnakeServices` | `spawn_particles` | `func_800BA22C` | `Emitter::spawn`; `ParticleWorld` |

Called directly (inside the bound): the `player_sense` readers, `spawn_at_point`, `of_marker`, `set_collidable`, `set_draw_layer`, `respawns.in_cycle`, the marks for deletion, the reply register; the point lights through main's `LightServices`.

### The data types for W2b (`<Module>Data`, decomp symbols)

| Type | Symbols |
|---|---|
| `LavaHandData` (`Enemies::lava_hand`) | `D_80801324`, `D_80801330`, `D_808013A0` (all `_chlavahand`) |
| `WallSnakeData` (`Enemies::wall_snake`), `BurstPart` | `D_808006F4`, `D_80800700`, `D_80800710`, `D_80800720`, `D_80800750`, `D_8080075C`, `D_80800764`, `D_8080078C`, `D_80800798`, `D_8080079C`, `D_808007A8` (all `_chwallsnakebaddy`) |

### Stand-ins changed by regeneration (`tools/gen_world_forwarding.py`)

`crates/bt-game/src/world/forward/content_actors_enemies.rs` (the stand-ins of the two services traits) and `mod.rs`. No override rows and no load rows.

### Foreign files touched (local hunks)

- `crates/bt-game-content/src/state.rs`, `src/actors/enemies.rs`: the two fields, modules, bundles and kind lists.
- `mips-runner/port_tests/src/lib.rs`: three `pub mod` lines and two `MODULES` entries.
- `mips-runner/port_tests/src/content_actors_enemies_gargoyle_world.rs` (gargoyle's world `EnemyCase`), every change:
  - `call`, `aref`, `option_arg` and `actor_stub` are `pub(crate)`;
  - the variant `Local::LavaHand` with its two arms (typing the local block and writing it back);
  - `type_local` ignores an actor that is typed already: the constructor's stub hands out the same actor for both flames;
  - `set_light_radii_pair`, `set_light_channels` and `free_light` are the case's stubs instead of `never!`;
  - `set_light_position` takes the local block as the point's place only for `Local::Motion` (the fireball), a copy in the frame for the hand;
  - three comments and the message of `never!` name the enemies.

  Gargoyle's and the stone dart gun's oracle tests ran again after these changes: 24 entries, 0 mismatches (w6-o0001).

Helper adapter without `SPEC`: `content_actors_enemies_lava_hand_world` (the two services traits over `EnemyCase`). The specs are generated by the worker's `scripts/gen_specs.py`.

### Coverage gaps (rule 20) and deviations

- **B-10 (subnormal):** no entry carries a `b10` switch; all 18 are compared with the tiny values on and show no difference.
- **Both flames are one actor in the cases:** the harness relocates a pointer a stub returns only for its first call, so the constructor hands out the same actor twice. That the hand's partner is the first flame, and that each flame gets its own model, partner and radius, is the unit test `the_flames_and_their_hand_are_linked`.
- **A bone is always found in the cases** except for `throw_flame`: without the bone the original goes on with a point it has not set. The port skips it (unit tests `a_light_without_its_bone_stays_and_keeps_its_radii`, `a_flame_is_drawn_at_the_bones_its_hand_has`).
- **The 13th bone** of `throw_flame` is the word behind the original's table; the cases draw 0 to 11, the unit test `the_draw_behind_the_last_bone_throws_no_flame` has 12.
- **Failed spawns (P1-11)** and a flame without a partner panic where the original goes through NULL (three unit tests). Rows in `integration/deviations.md`.
- **The kinds' tables** (ids, descriptors, hooks) are unit tests; the three `info` getters are compared by the descriptor's address.

### Verification

- Oracle, two runs: w6-o0001 (17 of 18 green; `on_message` had two different flames from the constructor's stub, which the harness cannot relocate), w6-o0002 (lava_hand again: green). Together 18 entries, 27,000 cases, 0 mismatches.
- Mutation: the final tree's two tickets w6-0005 (335 mutants) and w6-0006 (one), "source hash of the result = source hash of the final tree: yes" for both. Of 335 mutants that compile, 331 are caught by the oracle, 2 by a unit test alone and 2 are equivalent; none survives.
  - Caught by a unit test alone: the two overlay numbers (`m0000`, `m0233`), which only the registry reads.
  - Equivalent: `m0067` (`0.0 < side` in `rise`: a side of 0.0 is taken by the branch before) and `m0085` (`progress >= SHRINK_MARK` in `swipe`: at the mark `remap_clamped` adds 0.0 to the full scale).
  - The first round (w6-0002) left `m0083` (`progress <= GROWN_MARK`): the cases now draw the scales 0.23 and 0.24, for which the two branches differ by a rounding.
  - Eleven generated mutants do not compile; ten have a compiling copy in w6-0005, `m0286` has `m0345` in w6-0006.
- Lints: `cargo fmt --check` and `clippy -D warnings`, `cargo doc -D warnings`, `lint_port.py`, `check_mapping.py tree`, `gen_world_forwarding.py --check`, `rest_fns.py` (0 open): green.
