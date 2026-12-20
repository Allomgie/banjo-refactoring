# W3a-2: `forwarding`, the `world` rows (the 161 none/many methods)

Plan: `docs/plans/6-W/forwarding.md` (erratum 2026-12-19). Base: main 2f2c6e7, runner 4a00a7c. W3a-1's report
(`forwarding.md`) holds the checklist.

## Result

Of the 161 methods of the owner `world` that W3a-1 left as generated `not_ported!` stand-ins, **149 are override rows now**
and **12 stay stand-ins** (reasons below). There is no config form: form (e) takes a field reference with no call and no
conversion, and every getter among the 161 needs at least a `.copied()`, a field of a field or a struct built from
fields, so each is a row. `config.toml` is unchanged.

| trait | methods | rows | free function | method of a field | field / literal | stand-ins |
|---|---|---|---|---|---|---|
| `SceneWorld` | 44 | 42 | 27 | 10 | 5 | 2 |
| `GridWorld` | 25 | 25 | 12 | 11 | 2 | 0 |
| `MeshFxWorld` | 20 | 14 | 7 | 7 | 0 | 6 |
| `ManagerWorld` | 17 | 15 | 11 | 1 | 3 | 2 |
| `TransitWorld` | 15 | 15 | 8 | 7 | 0 | 0 |
| `GeometryWorld` | 14 | 14 | 14 | 0 | 0 | 0 |
| `ZoneWorld` | 12 | 12 | 8 | 4 | 0 | 0 |
| `MeshFxActorQuery` | 8 | 7 | 0 | 4 | 3 | 1 |
| `TriggerWorld` | 4 | 4 | 3 | 1 | 0 | 0 |
| `MeshWaveTableQuery` | 1 | 0 | 0 | 0 | 0 | 1 |
| `MapZoneWorld` | 1 | 1 | 0 | 1 | 0 | 0 |
| **total** | **161** | **149** | | | | **12** |

Rows are in `crates/bt-game/src/world/forward/overrides/world/<trait>.rs` (11 files; `scene_world.rs` keeps W3a-1's
`map_has_zones`). `forward/world.rs` is regenerated; `--check` passes. No target changed visibility (all were `pub`).
No trait signature changed.

## How a row names its target

- **"many"**: the doc lists several originals, one per hook the trait method stands for; the row calls the port item that
  carries one of them as alias (`func_800BEA88` -> `MapModel::layer_mesh_groups`).
- **"none"**: the trait method's own doc names no original, so the name only found the candidate (C-F2). A row was
  written only where the docs of both sides describe the same thing: the trait's group doc (a doc line over a run of
  methods that lists entrypoints in order), the owner module's table, or a state word (`D_...`) both sides name, against
  the target's alias and doc. The evidence of every row is in the last section; no row rests on the signature alone.
  Two rows have weaker evidence and are flagged there: `GridWorld::prop_with_value` (the trait doc is silent; the
  `prop_search` module table maps `gccubesearch_entrypoint_17` to it, but `node_and_cube_by_placement` carries the same
  original) and `prop_range_change` (no target at all, see above).
- Every free-function row was checked for recursion: no target body calls the trait method it implements, and no
  cycle exists among the rows (script over the targets' bodies).

## Converting rows (for the author, Q-6W-4 (a))

| row | conversion |
|---|---|
| `MapZoneWorld::zone_set` | `ZoneSetRef(u32)` -> the trait's `Option<i32>`: `i32::try_from(..).expect("below 2^31")` (a zone set is a ROM address word). |
| `SceneWorld::set_mesh_effects_enabled_except` | the trait's raw `u32` mask -> `MapMeshEffectKinds(mask)` (the registry keeps the raw word, T3). |
| `TransitWorld::set_warp_kind` | `WarpKind(u8)` -> the setter's `u32` (`u32::from`). |
| `MeshFxActorQuery::actor_marker` | the actor's `Option<MarkerId>` -> `MarkerId` with `expect("the actor has a marker")`. |
| `SceneWorld::set_map_tint_now` | `Scene::set_tint` with the literal duration `0.0` (the original's `func_800C59F0` is that call). |
| `SceneWorld::apply_map_part_selectors` | copies the selectors out of the state, then calls (the free function's doc asks the caller for exactly this). |
| `SceneWorld::map_layer_geometry`, `GridWorld::grid_layout` | state getters: a `LayerGeometry` / `GridLayout` assembled from the fields (copies; the traits' docs say "state, not a call"). |
| `TransitWorld::empty_warp_trigger`, `TriggerWorld::camera_path_of_selector`, `::camera_path_node_id` | the ported item takes no world (or ignores it): the row drops `world` and passes the rest. |

One row does less than "convert and call": `GridWorld::prop_range_change` has an empty body. Its doc (D-4a-12) calls it
"a test seam of the oracle adapters, whose removal is planned for the polishing phase": the game itself has no such
call, so there is nothing to forward. A stand-in would panic on every marker the pools make or free. Author: say if you
prefer the stand-in.

## Stand-ins left (12), with the reason

| method | reason |
|---|---|
| `SceneWorld::environment_zone_at`, `::environment_zone_flag` | `_glzone_entrypoint_4`/`_5`: look-ups in a zone set's asset data; the port has the zone set's handle only (`MapModel::zones`), no reader. Waits for W3a-3's asset state. |
| `MeshFxWorld::init_mesh_effect`, `::update_mesh_effect`, `::release_mesh_effect` | the hook table `D_80124440`: a dispatch on `LeafKind` over the leaves. A row would hold the `match`, not one call; the owner needs a dispatcher first (`mesh_fx.rs`, plan 4d L6). |
| `MeshFxWorld::glow_alpha_level`, `::map_controller_mut`, `::set_wibble_height_offset` | each reads or changes the typed payload of a registry entry (`MapEffectData::GlowAlpha` etc.). The owner has no accessor (`MapMeshEffects::glow_alpha_mut`, ...): a row would hold the pattern match. Adding the three accessors is a change of `mesh_fx/registry.rs` and so the owner's. |
| `ManagerWorld::map_level` | the level of a map is a column of the map table: waits for W2a's tables. |
| `ManagerWorld::environment_state_changed` | no original named, no ported item: the manager's environment hook has no body in the owner yet. |
| `MeshFxActorQuery::actor_blocked` | "behaviour bit 22": `BehaviourFlags` has no accessor for bit 22 (`thrown` / `hand_over_started` are bits of the *lifecycle* word, +0x64). Naming the bit is the actors' owner decision. |
| `MeshWaveTableQuery::mesh_wave_table` | `D_80123580` is ROM table content: waits for W2a. |

## Rows that call into other owners' stand-ins

Several rows compile and work through a method of another owner that is still a stand-in (`ModelRenderWorld`,
`SoundWorld` of W3a-3, `game_mut` before this unit): e.g. `init_controller`, `update_controller`, `release_controller`
need the render/sound state of W3a-3. They panic with that owner's `not_ported!`, not with this unit's.

## Checks

`python3 tools/gen_world_forwarding.py --check` passes; the tool's 24 unit tests pass; `cargo fmt --check`, clippy
`-D warnings` (all targets) and `cargo doc -D warnings` of `bt_game` are clean. One row carries
`#[allow(clippy::too_many_arguments)]` (`GeometryWorld::model_sweep_hit`, eight parameters of the trait's signature, which
the trait allows for the same reason).

## Mutation, oracle

None: the rows have no spec target (`mut.sh` refuses a mutant without an oracle target), and each row is one call or one
field. Same as W1.

## Evidence per row (C-F2: the name only found the candidate)

For each row: what the trait method's doc and the target's doc share. "Group doc": the trait's doc line above a run of methods lists entrypoints in order, and the target's alias is the entry at the method's place in the run.

**`scene_world`**

- `advance_sky`: both docs: `func_800BFF70`
- `apply_map_part_selectors`: trait doc of `set_map_part`: `func_800BF774`; target alias
- `collect_visible_cubes`: both docs: `func_800D3104`
- `current_draw_layer`: both docs: `func_800EB854`
- `draw_layer`: both docs: `func_800EB51C`
- `draw_model_prop`: both docs: `func_800BFAD0`
- `draw_opaque_sections`: trait group doc lists entrypoint 18; target's alias
- `draw_plain_prop`: trait group doc lists entrypoint 3; target's alias
- `draw_sprite_prop`: both docs: `func_800BFB58`
- `draw_translucent_sections`: trait group doc lists entrypoint 19; target's alias
- `draw_world`: both docs: `func_800E9F20`
- `finish_map_model_load`: both docs: `func_800BF68C`
- `free_map_model`: both docs: `func_800BF420`
- `free_map_model_data`: trait group doc lists entrypoint 4; target's alias
- `free_map_tint`: both docs: `func_800C5770`
- `free_sky`: both docs: `func_800BFF28`
- `last_hit_model`: trait group header "state, not calls" (Q-4b1-2); field doc +0x1B0 "the model the last map query hit (Q-4b1-2)"
- `load_map_model`: both docs: `func_800BF8BC`
- `load_sky`: both docs: `func_800BFF4C`
- `load_sky_layer_textures`: trait group doc lists entrypoint 2; target's alias
- `load_sky_layers`: trait group doc lists entrypoint 1; target's alias
- `load_sky_textures`: both docs: `func_800C0064`
- `map_has_zones`: W3a-1's row: `func_800BEC1C`
- `map_layer_geometry`: trait group header Q-4b1-2; fields of `LayerGeometry` doc "what the map queries read of a layer"
- `map_layer_mesh_groups`: both docs: `func_800BEA88`
- `map_layer_model`: both docs: `func_800BEB28`
- `map_opaque_bounds`: trait group header Q-4b1-2 (state); target alias `func_800BECE0`
- `map_points`: both docs: `func_800BEC10`
- `map_sections_enabled`: trait group header Q-4b1-2 (state); target alias `func_800BF8B0`/`func_800BFAA4`
- `refresh_map_sections`: both docs: `func_800BEAF4`
- `reset_map_tint`: trait doc of `free_map_tint`: `func_800C5778`; target alias
- `sections_lost_player`: trait group doc lists entrypoint 24; target's alias
- `set_last_hit_model`: as `last_hit_model`
- `set_map_part`: both docs: `func_800BF744`
- `set_map_tint_now`: trait doc of `free_map_tint`: `func_800C59F0`; target's doc: "`func_800C59F0` is this with a duration of 0"
- `set_mesh_effect_enabled`: trait doc `_idworldmake_entrypoint_5`, `_6`, `_7`; registry alias `idworldmake_entrypoint_7`
- `set_mesh_effects_enabled_except`: as above, entrypoint 6
- `set_sky_part`: both docs: `func_800BFCD0`
- `set_up_map_layers`: trait group doc lists entrypoint 1; target's alias
- `sky_point`: both docs: `func_800BFFB4`
- `update_map_sections`: both docs: `func_800BF710`
- `update_map_tint`: both docs: `func_800C57F0`
- `update_sections`: trait group doc lists entrypoint 9; target's alias

**`grid_world`**

- `begin_nearest_prop_search`: both docs: `func_800EB880`
- `clear_prop_filter`: trait doc of `set_prop_filter`: `func_800EB860`, `func_800EB874`; target alias `func_800EB874`
- `collect_zones_in_cubes`: trait group doc lists entrypoint 6; target's alias
- `consider_cube_for_search`: both docs: `func_800EB8C0`
- `count_layer_nodes`: both docs: `func_800D2CD0`
- `finish_cubes`: trait group doc lists entrypoint 5; target's alias
- `free_cube_grid`: both docs: `func_800BD5DC`
- `free_cube_grid_storage`: trait group doc lists entrypoint 2; target's alias
- `free_layer_counts`: both docs: `func_800D2E4C`
- `grid_layout`: trait doc: `func_800BE52C`/`554`/`58C` "state, not calls"; `GridLayout` holds the fields they read
- `init_cube_grid`: both docs: `func_800BD570`
- `layer_has_nodes`: both docs: `func_800D2E90`
- `nearby_node_cube`: both docs: `D_80128458` (`Spatial::nearby_node_cubes`)
- `nearest_prop_found`: trait doc of `begin_nearest_prop_search`: `func_800EBB30`; target alias
- `nearest_prop_position_by_id_flat`: trait group doc lists entrypoint 13; target's alias
- `node_range`: trait doc "first two halfwords" = `Cube::nodes` (+0x00)
- `node_range_mut`: as `node_range`
- `prop_range`: trait doc "last two halfwords" = `Cube::props` (+0x04)
- `prop_range_change`: trait doc D-4a-12: "test seam of the oracle adapters"; no original to forward to (exception, see above)
- `prop_range_mut`: as `prop_range`
- `prop_with_value`: module table of `prop_search` maps `gccubesearch_entrypoint_17` to it; trait group header names L7 `prop_search`'s functions (the trait doc itself is silent; `node_and_cube_by_placement` carries the same original, flagged)
- `read_cube_extra_section`: trait group doc lists entrypoints 3, 4 (`read_cube_section`, this one); target alias `gccubeDll_entrypoint_4`
- `read_cube_extras`: both docs: `func_800BDC90`
- `read_cubes`: both docs: `func_800BDC68`
- `set_prop_filter`: both docs: `func_800EB860`

**`mesh_fx_world`**

- `find_map_glow_alpha`: both docs: `idworld_entrypoint_0`/`idglowa_entrypoint_1`
- `find_map_wibble`: both docs: `idworld_entrypoint_4`/`idwibble_entrypoint_5`
- `find_mesh_controller`: both docs: `func_8010649C`
- `has_map_mesh_effects`: both docs: `D_80127EF8` (the registry vector, `None` = NULL)
- `init_controller`: both docs: `func_800EDB20`
- `init_map_mesh_wave`: both docs: `func_800EC898`
- `mesh_bounce_after_actors`: trait doc `_idbounce_entrypoint_6`, `_7`; target alias `idbounce_entrypoint_7`
- `mesh_fx_groups`: trait group doc lists `func_801065A4`; target alias
- `mesh_fx_making_for`: both docs: `func_80106314`
- `release_controller`: both docs: `func_800EDAF4`
- `running_flash_effect`: both docs: `func_80106520`
- `update_controller`: both docs: `func_800EE108`
- `update_mesh_bounce_after_actors`: `mesh_fx.rs` module table: `func_800EE748` = this item
- `update_mesh_bounce_before_actors`: `mesh_fx.rs` module table: `func_800EE718` = this item = the trait method of the same name

**`manager_world`**

- `change_map`: both docs: `func_800A76F4`
- `current_level`: both docs: `D_8012762C`
- `draw_switch`: trait doc `D_80132DCC`; target `draw_enabled` = `func_800EA358` "the draw switch, the halfword as it is"
- `enter_level`: both docs: `gclevel_entrypoint_0`
- `game`: both docs: `D_80127630`
- `game_mut`: as `game`
- `leave_environment_markers`: both docs: `func_800C7500`
- `leave_level`: both docs: `gclevel_entrypoint_1`
- `load_environment_markers`: both docs: `func_800C73A4`
- `load_map`: both docs: `func_800A72A4`
- `map_has`: both docs: `func_800EA068`
- `prepare_map`: both docs: `gcsectionDll_entrypoint_0`
- `release_map`: both docs: `gcsectionDll_entrypoint_1`
- `set_level_from_map`: trait group doc lists entrypoint 2; target's alias
- `unload_map`: both docs: `func_800A7380`

**`transit_world`**

- `clear_keep_level`: both docs: `func_800A8240`
- `empty_warp_trigger`: trait group doc `_gcgoto_entrypoint_9`, `_10`, `_11`, `_7`; target alias `gcgoto_entrypoint_7`
- `keep_level`: both docs: `func_800A824C`
- `pop_return_point`: both docs: `func_8009EBD0`
- `push_return_point`: both docs: `func_8009EB24`
- `request_warp`: both docs: `func_800A7990`
- `request_warp_with_reset`: both docs: `func_800A791C`
- `restart_as`: both docs: `surestart_entrypoint_0`
- `return_point`: both docs: `func_8009EC08`
- `set_keep_level`: both docs: `func_800A8230`
- `set_warp_kind`: trait doc of `target_warp_with_reset`: `func_800A7B18`; target alias
- `set_warp_transition`: both docs: `func_800A7A90`
- `target_warp_with_reset`: both docs: `func_800A79D4`
- `warp_from_temple`: trait group doc lists entrypoint 11; target's alias
- `warp_to_jade_snake_grove`: trait group doc lists entrypoint 10; target's alias

**`geometry_world`**

- `check_world_bounds`: both docs: `func_800989E4`
- `gather_map_floor_triangles`: both docs: `func_800BED70`
- `gather_section_floor_triangles`: both docs: `gcmapsects_entrypoint_20`
- `init_world_bounds`: both docs: `func_80098898`
- `map_hit_model`: both docs: `func_800BEB4C`
- `map_path_is_clear`: both docs: `func_800BEE40`
- `model_segment_hit`: both docs: `func_800AB868`
- `model_sphere_hit`: both docs: `func_800AD1AC`
- `model_sweep_hit`: both docs: `func_800AC848`
- `section_segment_hit`: both docs: `gcmapsects_entrypoint_25`
- `sections_path_is_clear`: trait group doc lists entrypoint 21; target's alias
- `sections_sphere_hit`: trait group doc lists entrypoint 26; target's alias
- `sections_sweep_hit`: trait group doc lists entrypoint 23; target's alias
- `set_map_hit_model`: both docs: `func_800BEB58`

**`zone_world`**

- `allocate_zone_bounds`: trait group doc lists entrypoint 1; target's alias
- `close_zone_groups`: trait group doc lists entrypoint 8; target's alias
- `end_zone_bounds`: trait doc `func_800CB988`, `func_800CB9AC`; target alias `func_800CB9AC`
- `finish_zone_bounds`: both docs: `func_800CBA44`
- `in_sound_area`: both docs: `func_800CCEF4`
- `merge_overlapping_groups`: trait group doc lists entrypoint 7; target's alias
- `merge_zone_groups`: both docs: `func_800CBA20`
- `release_zone_bounds`: trait group doc lists entrypoint 2; target's alias
- `reset_zone_bounds`: both docs: `func_800CB988`
- `sort_zone_volumes`: both docs: `func_800CB9FC`
- `sound_area_has_reverb`: both docs: `func_800CBC00`
- `sound_area_set`: both docs: `func_800CBBE0`

**`mesh_fx_actor_query`**

- `actor_drawn`: trait doc activity bit 12 = `drawn_this_frame` (bit 12)
- `actor_has_two_buffers`: trait doc territory bit 24 = `TerritoryFlags::alternates` (bit 24)
- `actor_marker`: trait doc +0x00 = `Actor::marker`
- `actor_mesh_fx`: trait doc +0x90 = `Actor::mesh_fx` (+0x90)
- `actor_resources_acquired`: trait doc territory bit 3 = `resources_acquired` (bit 3)
- `marker_model_asset`: trait doc +0x14 = `Marker::model` (+0x14)
- `set_actor_mesh_fx`: as `actor_mesh_fx`

**`trigger_world`**

- `camera_path_node_id`: both docs: `func_800D542C`
- `camera_path_of_selector`: both docs: `func_800D5424`
- `collect_trigger_kinds`: both docs: `func_800CE308`
- `init_trigger_kinds`: both docs: `func_800CE2DC`

**`map_zone_world`**

- `zone_set`: both docs: `func_800BEC1C`
