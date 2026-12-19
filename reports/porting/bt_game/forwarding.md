# W3a-1: `forwarding` (generator, config, bundles, `World::step`)

Plan: `docs/plans/6-W/forwarding.md` (erratum 2026-12-19) and `world.md`. Base: main c329fd7, runner 4a00a7c.

## What the unit adds

- `tools/gen_world_forwarding.py` (`--check`, `--report`) and its unit tests `tools/tests/test_gen_world_forwarding.py`
  (19 tests: text helpers, parameters, `use` rewrite, owner naming, trait parsing). The tests replace mutation for the
  Python part.
- `crates/bt-game/src/world/forward/`: `config.toml`, `mod.rs` (`not_ported!`, `bundles_hold`), `markers.rs`, one
  generated file per owner (41 files, ~28k lines, `rustfmt`-clean), `overrides/<owner>/<trait>.rs` (the hand-written rows).
- `World::step` (stores the frame input, runs `session::run_frame` once) and `world::bundles_hold` (re-export) in `world.rs`;
  two unit tests (`every_bundle_holds`, `a_step_stores_the_input_and_runs_the_frame`).
- W1's hand stand-ins for `PoseBuffers` / `AnimationEvaluator` are gone: generated now, with `[associated]` types
  (`PoseHandle`, `i16`).

## Counts per owner

`forwarded` owners (`actors_framework`, `world`, `world_*`) get forms; every other owner is stand-ins (C-F4), the
lower crates (`bt_core` has no World trait) are W3a-2.

```
owner                           traits    methods        row  fn(world)         fn     method    locator      state       host   stand-in
actors                               1         18          0          0          0          0          0          0          0         18
actors_framework                    22        237          2         18          0          1          0          9          0        207
actors_hazards                       1         32          0          0          0          0          0          0          0         32
actors_player                      168       2255          0          0          0          0          0          0          0       2255
actors_transformations              36        563          0          0          0          0          0          0          0        563
bt_assets                            2          4          0          0          0          0          0          0          0          4
bt_audio                             5         47          0          0          0          0          0          0          0         47
bt_input                             3          7          0          0          0          0          0          0          0          7
bt_render                           41        235          0          0          0          0          0          0          0        235
collectibles                         4         79          0          0          0          0          0          0          0         79
content_collectibles                 2         32          0          0          0          0          0          0          0         32
content_interactables                2         75          0          0          0          0          0          0          0         75
session                              7        131          0          0          0          0          0          0          0        131
subsystems                          27        537          0          0          0          0          0          0          0        537
subsystems_camera                   17        186          0          0          0          0          0          0          0        186
subsystems_cheats                    2         62          0          0          0          0          0          0          0         62
subsystems_collision                 1          3          0          0          0          0          0          0          0          3
subsystems_combat                    7         60          0          0          0          0          0          0          0         60
subsystems_cutscene                 22        307          0          0          0          0          0          0          0        307
subsystems_dialog                    8        115          0          0          0          0          0          0          0        115
subsystems_effects                  30        322          0          0          0          0          0          0          0        322
subsystems_paths                     4         48          0          0          0          0          0          0          0         48
subsystems_physics                   3         39          0          0          0          0          0          0          0         39
subsystems_progress                  7         32          0          0          0          0          0          0          0         32
subsystems_ui                        7        158          0          0          0          0          0          0          0        158
world                               12        321          1         47          1         44          0          0          0        228
world_manager                        3         39          3          8          1          8          0          0          0         19
world_mesh_fx                       10         79          1          6          0         20          0          0          0         52
world_props                          1          3          0          0          0          1          0          0          0          2
world_scene                          6        131          2          9          0          6          0          0          0        114
world_spatial                        5         37          0          9          0          3          0          0          0         25
world_transit                        5        105          7         19          0         26          0          0          0         53
world_triggers                       2         50          5         20          0          5          0          1          0         19
TOTAL                              473       6349         21        136          2        114          0         10          0       6066
stand-ins by reason: {'why:owner': 5347, 'why:no accessor': 265, 'why:none': 167, 'why:arity': 38, 'why:many': 62, 'why:unported': 170, 'why:rejected': 17}
hand-written by W1 (skipped): ['ActorWorld', 'AnimationWorld', 'CameraState', 'CollectiblesState', 'CollisionState', 'CombatState', 'ContentWorld', 'CutsceneState', 'DeferredWorld', 'DialogState', 'EffectsState', 'FrameworkPlatformWorld', 'InventoryState', 'ManagerState', 'MeshFxState', 'PathState', 'PhysicsState', 'PlatformWorld', 'PlayersState', 'ProgressState', 'SceneState', 'SessionDraw', 'SessionState', 'SpatialState', 'TimerState', 'TransitState', 'TriggerState', 'UiState']
```

Stand-in reasons (totals): other owner 5,347, no accessor 265 (the singletons of `bt_render`, `bt_audio`, `bt_assets` are fields of the still empty `RenderState`/`AudioState`/`AssetState`: W3a-2), none 167 / many 62 (C-F2: no or several originals: a row or stand-in, never a guess; 161 of them in `world`, see below), unported 170 (the original has no port), arity 38, rejected 17 (the generated form does not compile: `[reject]`, each needs a row).

Forms: row 21, `fn(world)` 136, `fn` 2, accessor method 114, state 10 (`[state]`, form (e), `engine.*` fields), locator 0, host 0. Forms (d) locator and (g) host are in the generator but no in-scope trait needs them yet.

**Why not all ~147 rows (agreed with the coordinator: `world`'s 161 none/many go to a later unit):** most remaining ones need what does not exist before W2a/W3a-2 or W4: the asset cache and its handles (`cached_asset`, `AssetRef`, `VertexBufferRef`: 8 rejected forms), the render/audio state (`box_is_visible`, `unproject`, particle scripts: `RenderState` is empty), the tables (`map_table`, `kind_data`, `node_prop`, `rom_word`). Writing a row there would invent a field or a conversion. They stay generated stand-ins, listed in the checklist below by trait. Done here: 14 conversion rows, 7 plain delegations, and the 10 field getters as `[state]` entries.

## Converting rows (for the author, Q-6W-4 (a))

Every row converts and calls, nothing more; each has a one-line rule (D-n) in its source file.

| Row | Rule |
|---|---|
| `world_transit::goto_services::request_warp` | D-1: `MapId(map as u16)`; the original hands an `int`, the root keeps the low halfword (warp_request [E]) |
| `world_scene::map_sections_services::main_player_present`, `world_triggers::control_zone_services::{main_player_present, is_present}` | D-2: `!= 0`, `int` 0/1 to `bool` |
| `world_transit::chuffy_services::set_target_classes` | D-3: the `int` class mask to `DrawLayerMask(u8)` (`as u8`, eight layers) |
| `chuffy_services::set_actor_state`, `control_zone_services::start_state` | D-4: the `int` state to `AnimationIndex(u32)` (`as u32`, C's conversion) |
| `chuffy_services::set_main_player_control_lock` | D-5: the `int` lock to `ControlLock(u8)` (`as u8`, four values) |
| `world_transit::map_exit_world::warp_from` | D-6: `ExitTarget` to the `int` map and exit the target takes |
| `map_exit_world::{chuffy_cab_exit, chuffy_wagon_exit}` | D-7: `ChuffyExit` and `ExitTarget` are the same pair (map, exit) |
| `control_zone_services::medium_of` | D-8: `SurfaceKind` to the original's `int` (`.0`) |
| `world_mesh_fx::furnace_env::enter_water` | D-9: the `short` into `WaterType` |
| `world_scene::flare_services::sky_point` | D-10: the `int` layer as an index (`as usize`) |

Plain delegations and field reads (no conversion): `world_manager::{level_services::player_level_entered, map_store_services::{store,restore}_map_collectibles}` (the port's function does not take the map), `control_zone_services::yaw_to_player`, `world::scene_world::map_has_zones` (`zones().is_some()`), `actors_framework::engine_world::{frame_time, frame_throttle_mut}`.

## Host traits (Q-6W-8)

By ARCHITECTURE §2 a device's trait goes to `[host]`: **`bt_audio::Synthesizer`** is one (its module doc: "`bt_platform::audio_backend`
implements it"); it is **not entered yet** because the World has no field that implements it before W3a-2 (`audio`
is empty): W3a-2 adds the field and the entry. **`bt_assets::EncryptedAssetLoader`** (the gldb overlay, ported by a later
wave) and **`bt_assets::AnimatedTextures`** (`core2/1EB52C0.c`, game code) are game code behind a trait, not devices: no
`[host]`, they get forwarding in their wave. `[host]` stays empty.

## `bt_platform`

`bt_platform` is not a source of World traits: `bt_game` does not depend on it (D-W5-44). The one trait it implements that the World needs, `bt_audio::Synthesizer` (`audio_backend`), gets its `[host]` entry and the `audio` field in W3a-2.

## Alignment with main (differences to the plan, af49620)

- The plan's "progress note", "Main at bc2b2fe" and "Decision round 5a" sections do not exist in `forwarding.md` or `world.md`; the erratum and the brief were used.
- `config.toml` has two sections the plan does not name: `[owners] forwarded` (owners whose methods get forms) and
  `[reject]` (a generated form that does not compile becomes a stand-in "needs a row"); `[world] traits` for a blanket-impl trait that is not a bundle.
- A blanket impl over marker traits only (`impl<W: UnreachableRestWorld> StateAnswers for W`) makes no bundle: the World implements such a trait itself.
- `bt-platform` is not a source: `bt_game` does not depend on it.
- `Embeds<P>` (generic trait) is in `[not_world]`; generic traits are skipped until a config entry exists.
- `LetterboxSlots` and `Embeds` are added to `[not_world]` beyond the 20 of `forwarding_inventory` §7; the closure rule makes every subtrait of a not_world trait not_world (`BubbleEnvironment`, `Environment`, `ProbeEnvironment`, `UnderwaterEnvironment`, `ViewUpdateSlots`).
- Associated types without a final owner are `u32` handles in `[associated]` until W2a/W4; `PosedModelDrawing::Skeleton` is `ModelSectionRef`.
- The generator formats its output with `rustfmt` (edition 2024) so `cargo fmt --check` and `--check` agree.
- `World::new` / `WorldError::Load` are not in this part (W2a not on main in this worktree).

## Type catalogue

The unit defines no new type (the rows are functions, `not_ported!` is a macro): no `integration/` fragment.

## Checklist of the next unit: `world`'s none/many methods (161, still generated `not_ported!` stand-ins)

By trait; "none" = the doc names no original, "many" = several. About 20 are pure field getters (they become `[state]` entries); the rest delegate to a method of a W1 field under another name and need rows, each checked against its owner plan.

- **SceneWorld** (44): `environment_zone_at` (many), `environment_zone_flag` (many), `load_map_model` (many), `finish_map_model_load` (none), `free_map_model` (none), `update_map_sections` (many), `refresh_map_sections` (none), `map_layer_mesh_groups` (many), `map_layer_model` (none), `map_points` (none), `set_map_part` (many), `apply_map_part_selectors` (none), `free_map_tint` (many), `reset_map_tint` (none), `update_map_tint` (none), `set_map_tint_now` (none), `free_sky` (many), `load_sky` (none), `load_sky_textures` (none), `advance_sky` (none), `set_sky_part` (none), `sky_point` (none), `draw_world` (many), `draw_layer` (none), `current_draw_layer` (none), `collect_visible_cubes` (none), `draw_model_prop` (none), `draw_sprite_prop` (none), `map_layer_geometry` (none), `map_sections_enabled` (none), `map_opaque_bounds` (none), `last_hit_model` (none), `set_last_hit_model` (none), `set_up_map_layers` (none), `free_map_model_data` (none), `draw_opaque_sections` (none), `draw_translucent_sections` (none), `update_sections` (none), `sections_lost_player` (none), `load_sky_layers` (none), `load_sky_layer_textures` (none), `draw_plain_prop` (none), `set_mesh_effects_enabled_except` (none), `set_mesh_effect_enabled` (none)
- **GridWorld** (25): `node_range` (none), `node_range_mut` (none), `prop_range` (none), `prop_range_mut` (none), `prop_range_change` (none), `nearest_prop_position_by_id_flat` (none), `prop_with_value` (none), `init_cube_grid` (many), `free_cube_grid` (none), `read_cubes` (many), `read_cube_extras` (none), `grid_layout` (many), `nearby_node_cube` (none), `count_layer_nodes` (many), `free_layer_counts` (none), `layer_has_nodes` (none), `set_prop_filter` (many), `clear_prop_filter` (none), `begin_nearest_prop_search` (many), `consider_cube_for_search` (none), `nearest_prop_found` (none), `free_cube_grid_storage` (none), `read_cube_extra_section` (none), `finish_cubes` (none), `collect_zones_in_cubes` (none)
- **MeshFxWorld** (20): `update_mesh_bounce_before_actors` (none), `update_mesh_bounce_after_actors` (none), `find_mesh_controller` (many), `running_flash_effect` (none), `mesh_fx_groups` (none), `mesh_fx_making_for` (none), `init_controller` (many), `update_controller` (none), `release_controller` (none), `init_map_mesh_wave` (none), `init_mesh_effect` (none), `update_mesh_effect` (none), `release_mesh_effect` (none), `mesh_bounce_after_actors` (none), `has_map_mesh_effects` (none), `find_map_glow_alpha` (many), `glow_alpha_level` (none), `map_controller_mut` (none), `find_map_wibble` (many), `set_wibble_height_offset` (none)
- **ManagerWorld** (17): `map_has` (many), `current_level` (none), `map_level` (none), `draw_switch` (none), `load_map` (many), `unload_map` (none), `change_map` (none), `load_environment_markers` (many), `leave_environment_markers` (none), `environment_state_changed` (none), `game` (none), `game_mut` (none), `enter_level` (many), `leave_level` (none), `prepare_map` (many), `set_level_from_map` (none), `release_map` (none)
- **TransitWorld** (15): `return_point` (many), `push_return_point` (none), `pop_return_point` (none), `restart_as` (many), `request_warp_with_reset` (many), `request_warp` (none), `target_warp_with_reset` (many), `set_warp_transition` (none), `set_warp_kind` (none), `set_keep_level` (many), `clear_keep_level` (none), `keep_level` (none), `warp_to_jade_snake_grove` (none), `warp_from_temple` (none), `empty_warp_trigger` (none)
- **GeometryWorld** (14): `section_segment_hit` (many), `model_segment_hit` (many), `model_sweep_hit` (none), `model_sphere_hit` (none), `map_hit_model` (many), `set_map_hit_model` (none), `gather_map_floor_triangles` (many), `map_path_is_clear` (none), `init_world_bounds` (many), `check_world_bounds` (none), `sections_sweep_hit` (none), `sections_sphere_hit` (none), `gather_section_floor_triangles` (none), `sections_path_is_clear` (none)
- **ZoneWorld** (12): `reset_zone_bounds` (many), `end_zone_bounds` (none), `sort_zone_volumes` (many), `merge_zone_groups` (none), `finish_zone_bounds` (none), `sound_area_set` (many), `sound_area_has_reverb` (none), `in_sound_area` (none), `allocate_zone_bounds` (none), `release_zone_bounds` (none), `merge_overlapping_groups` (none), `close_zone_groups` (none)
- **MeshFxActorQuery** (8): `actor_mesh_fx` (none), `set_actor_mesh_fx` (none), `actor_marker` (none), `marker_model_asset` (none), `actor_has_two_buffers` (none), `actor_resources_acquired` (none), `actor_blocked` (none), `actor_drawn` (none)
- **TriggerWorld** (4): `init_trigger_kinds` (many), `collect_trigger_kinds` (none), `camera_path_of_selector` (many), `camera_path_node_id` (none)
- **MeshWaveTableQuery** (1): `mesh_wave_table` (none)
- **MapZoneWorld** (1): `zone_set` (many)

## Mutation, oracle

The Python part is covered by the unit tests. The Rust part is generated forwarding and eight rows: no spec target, so
`mut.sh` has nothing to mutate (not submitted). No oracle entry (plan §9); no extra MODULES entries.

## Slips

One read-only `git status` (via `git -C . status | head -0`) was run by mistake; nothing was changed by it.
