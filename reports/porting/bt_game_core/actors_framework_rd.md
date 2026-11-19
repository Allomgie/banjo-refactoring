# Findings report: step R-D of wave 4a (the shared declarations of the 14 rests)

Worker w5, branch `port/w4a-rd`; committed as `3ca471a` (port) and `b7e9719` (runner).

**Note by the coordinator:** the harness blocked the porter's write of this file; the porter handed its report back as a message, and the coordinator saved it here unchanged in substance, with the author's consent (2026-11-19). The mutation result w5-0001 belongs to the committed tree; this file changes no code, so the coordinator accepts it without a refresh job.

R-D ports no original function. It declares, on main, what the 14 rests would otherwise add to shared files. Every new trait method is required (no default body). Test worlds and adapters get the new methods through stub macros.

## Files changed

**Port repo** (`crates/bt-game-core/src/`)
- `actors/framework/`: `world.rs`, `messages.rs`, `kind.rs`, `markers.rs`, `array.rs` (a doc only), `props/node.rs`, `test_stubs.rs`.
- Test worlds (one macro line each): `manager.rs`, `kit/util.rs`, `kit/zone.rs`, `spawn.rs`, `player_sense.rs`.
- Outside `actors/framework/`: `session.rs`, `subsystems/{camera,cheats,collision,dialog}.rs`, `world/spatial.rs`.

**Runner repo** (crate `port_tests` only)
- `src/framework_stubs.rs`, generated from `test_stubs.rs`.
- Adapter worlds in `actors_framework_{animation, g1_world, k1c1b_world, k1c2_floor, k1c2_resources, k1c2_world, manager, navigation, player_sense, rotation_flags_floor, search_links, spawn_respawn}.rs`.

**Fragments**
- Only `decomp_notes.md`: one row, `func_800D6C34` and `func_800D73CC` have the same body.
- No `lib_rs.txt` (no new adapter), no `mapping.toml`, no `deferred.toml`, no new spec.
- No `types.toml`: the new types are provisional 4b types and 4b owns their catalogue entries (D-4a-4, as K0-D did).

## Gate

| Command | Result |
|---|---|
| port: `cargo fmt --check`, `cargo clippy --all-targets -D warnings`, `cargo test` (222 `bt_game_core` tests) | pass |
| port: `cargo doc --no-deps -p bt_game_core` with warnings as errors | pass |
| port: `check_mapping.py tree`, `coverage`, `deferred`; `lint_port.py` | pass |
| port: `spec_skeleton.py --check` | pass for the three specs the gate checks; no new spec |
| runner: `cargo fmt`, `cargo clippy --release --all-targets -D warnings` | pass |
| runner: all 17 `actors_framework_*` oracle tests | pass, 0 mismatches |
| `gate_full.sh 5 --no-stamp` (whole suite, `types_classify.py --check`, `gen_tu_map.py --check`) | GREEN, 381 of 381 |

- Runs until green: 1 full gate, 2 port gate runs, 3 runner gate runs.
- Per-function table: none, because there is no function. The 17 existing oracle tests run unchanged.
- No SIGSEGV seen.
- At integration the coordinator added the new methods to K1-c3's spawn_respawn adapter world (it reached main after R-D branched), and merged `world.rs` and `session.rs` with K1-c3's declarations; the gate of w0 was GREEN.

## Declarations

Abbreviations in "Needs": anim animation, expr expression, draw model_draw, pres presentation, rot rotation_flags_floor, auto autospawn_snapshot, props props, spawn spawn_respawn, dmg damage_targets, nav navigation, sense player_sense, links search_links, talk talk_control.

Method docs name their original; none carries `doc(alias)`. Plans are the 4a group plans (`gN/name.md`). "4b" is `4b/INTERFACE.md`.

### `world.rs`, methods added to existing traits

| Declaration | Plan / id | Needs |
|---|---|---|
| `EngineWorld::input`, `rumble_mut` | g3/damage_targets 0.2 (F3, Q-g3-16) | talk (`kit::joy`, `kit::talk`) |
| `SceneWorld::map_light_state` | g2/spawn_respawn 5.4 | spawn |
| `SceneWorld::far_distance` | 4b row 8; g1/animation 5.1 | draw (C29), pres (C40) |
| `SceneWorld::init_draw_lists`, `free_draw_lists` | g2/spawn_respawn 5.4 | spawn, props (C60) |
| `SceneWorld::clear_draw_lists`, `add_to_draw_list(prop, DrawLayer, &ShortVec3)` | g3/damage_targets 0.2, C26; 4b F21 | dmg |
| `CutsceneWorld::cutscene_map -> MapId` | g2/autospawn_snapshot 5.3; 4b row 5 | auto |
| `CameraWorld::fix_camera(Option<CameraRef>, i32)`, `snap_player_camera` | g3 0.2; 4b F29, row 7 | nav (C34) |
| `PathWorld::follow_path` | g1/animation 5.1; 4b F27 | pres (the shadow kind's alternative update) |
| `ModelWorld::asset_cached` (`func_800D6C34`) | g1/animation 5.1 | draw (C12, `func_80103AC0`) |
| `ModelWorld::sprite_format_flags` | g1/animation 5.1 | pres (C39) |
| `ModelWorld::joint_position` | g1/animation 5.1 | pres (C41) |
| `ModelWorld::palette_colours` | g1/animation 5.1 | pres (C34) |
| `SpatialWorld::props_with_id(id, limit) -> Vec<NodePropRef>` (entry 9) | 4b row 14; 4a INTERFACE §15 | spawn, links |
| `SpatialWorld::props_with_ids` (entry 7), `first_prop_with_id` (entry 14) | 4b row 14 | nav |
| `SpatialWorld::nearest_prop(&IntVec3, kind, radius) -> Option<(CubeRef, CubePropRef)>` (entry 16) | 4b row 14; g2/props (`props_near`) | spawn, props |
| `SpatialWorld::territory_group_count`, `territory_volume_count`, `territory_blocker_count`, `territory_volume`, `territory_blocker`, `territory_volume_has_walls` | g3 0.2; 4b F22, row 13 | nav (`kit::route`) |
| `SpatialWorld::section_holds_point`, `section_at`, `section_segment_hit` | g3 0.2; 4b rows 15, F22 | links (`kit::section` C21 to C23) |
| `SpatialWorld::init_zone_bounds`, `free_zone_bounds`, `register_cube_zones`, `spawn_placed_actors`, `finish_cube_setup` | g2/spawn_respawn 5.4; 4b F22 | spawn (C45, C46, C48); props (`spawn_placed_actors`) |
| `ManagerWorld::restore_map_state(MapId)` | g2/spawn_respawn 5.4; 4b row 5 | spawn (C45) |
| `CollisionWorld::floor_height_between -> Option<f32>` | g1/animation 5.1; 4b row 11 | rot (C45) |
| `CollisionWorld::sphere_hits_model(&PosedModel, centre, radius, &mut normal, mask)` | g3 0.2; 4b row 22 | links (C27) |
| `PhysicsWorld::slide_out_of_circle` | g3 0.2; 4b F26 | nav |
| `PhysicsWorld::init_carry`, `free_carry`, `clear_carry_slots`, `record_carried_players`, `move_carried_players` | 4a INTERFACE §15; 4b F26, row 20 | props (C60, C61, C63) |
| `CollectiblesWorld::item_counter`, `add_to_counter` | g3 0.2 | talk (C19) |
| `PlayerWorld::player_point` | g1/animation 5.1 | expr (C10) |
| `PlayerWorld::init_taxi_pack`, `free_taxi_pack` | g2/spawn_respawn 5.4 | spawn (C45, C48) |
| `PlayerWorld::slot_count`, `is_present`, `hit_sphere_count`, `hit_sphere`, `anchor_position`, `has_transformation_in`, `add_aim_offset`, `standing_on` | g3 0.2; 4b F38 | sense; `is_present` also nav and talk; `has_transformation_in` also talk; `standing_on` also nav; `hit_sphere` also links |
| `PlayerWorld::can_interact` | g3 0.2 | sense, talk (C15), dmg (C1) |
| `PlayerWorld::can_talk`, `can_talk_on_button`, `yaw_of`, `cancel_talk`, `offers_item`, `held_item`, `held_item_marker`, `held_item_ready`, `hand_over_to`, `set_input_frozen` | g3 0.2 | talk |
| `PlayerWorld::main_player_hit_sphere`, `attack_on`, `set_control_lock`, `force_state`, `place`, `set_rotation`, `move_to`, `camera_of -> Option<CameraRef>`, `eggs_have_owners`, `egg_owner` | g3 0.2; 4b row 7 | nav |
| `PlayerWorld::set_control_lock_with` | g3 0.2 | no rest plan calls it; declared because 0.2 lists it |

### `world.rs`, new traits (R-lower form 2, like `SoundWorld`)

| Declaration | Plan / id | Needs |
|---|---|---|
| `SpriteWorld` (8 methods) | g1/animation 5.1 | pres (F59 to F61) |
| `LightingWorld::ambient_colour` | g1/animation 5.1 | pres (F52) |
| `MusicWorld::start_track` | g3 0.2 | talk (C19) |
| `ViewWorld::camera_grid_position`, `camera_yaw` | g3 0.2; 4b F30 | dmg (C26); talk (C20, C23) |

### Root files of 4b modules (provisional types and new traits; the docs name the owner)

| Declaration | File | Plan / id | Needs |
|---|---|---|---|
| `CameraRef(u8)` | `subsystems/camera.rs` | 4b T26 | nav |
| `Cheat(i32)`, `CheatWorld::cheat_active` | `subsystems/cheats.rs` | 4b T29, F36; g1/animation C25 | anim |
| `PosedModel<'a>` | `subsystems/collision.rs` | 4b §4.3; g3/search_links 4 | links |
| `DialogId`, `DialogHook`, `DialogChoiceHook`, `DialogHooks<W>`, `DialogWorld` (`start_dialog`, `dialog_active`, `dialog_speaker`, `dialog_expression`, `dialog_line_started`) | `subsystems/dialog.rs` | 4b T28, T23, F33; g3/talk_control C12, C15; g1/expression C10 | talk; expr (the last three methods) |
| `ZoneVolume` | `world/spatial.rs` | 4b T15, row 13 | nav (the planners' `TerritoryVolume`) |
| `SessionWorld::population_suppressed` | `session.rs` | g2/spawn_respawn 5.4 (Q-g2-11) | spawn |
| `SessionWorld::in_multiplayer` | `session.rs` | 4b F39; g3/damage_targets C1 | dmg |

### Constants, ids and views in shared files

| Declaration | File | Plan / id | Needs |
|---|---|---|---|
| `Message::TOUCHED` 0x3E, `STRUCK` 0x3F, `SHOT` 0x40, `HIT_QUERY` 0x41 | `messages.rs` | g3/damage_targets 4 (N33) | dmg |
| `Message::PLAYER_NOTICE` 0x32 | `messages.rs` | g3/player_sense 4 | sense |
| `Message::DIALOG_ENDED` 0x2E, `DIALOG_STEP` 0x2F, `DIALOG_CHOICE` 0x30, `DIALOG_QUERY` 0x3A | `messages.rs` | g3/talk_control 4 (Q-g3-32) | talk |
| `Message::RESOLVE_DIALOG` 0xB8, `ITEM_RECEIVED` 0x2D | `messages.rs` | g3/talk_control C11, C19 | talk |
| `KindFlag::CONTACTS_WHILE_BUSY` (second word, bit 27) | `kind.rs` | g3/damage_targets 4 | dmg (C1) |
| `HandlersRef::ACTOR` (1), `PLAYER` (2) | `markers.rs` | g2/spawn_respawn T4; 4a INTERFACE §16 P2-12 | spawn, dmg; `PLAYER` is 4c-4's |
| `Marker::slot_flag`, `set_slot_flag` (bit 0 of `actor_slot`) | `markers.rs` | g2/autospawn_snapshot 4 (Q-g2-41) | auto |
| `Marker::handlers_muted`, `set_handlers_muted` (the same bit) | `markers.rs` | g3/damage_targets 4 | dmg |
| `NodeLinks::sounds_3d` (bit 1) | `props/node.rs` | g2/props 4 | spawn |
| `NodeLinks::path_control` (bits 2 to 0) | `props/node.rs` | g2/props 4 | props |
| `Actor::partner` doc names g3's `target` for the same field | `array.rs` | g3/damage_targets 4 | dmg, links |

- Where two plans name one bit or field differently, both names exist or each doc names the other (precedent Q-4a-10).
- Unit tests cover every new view's bit position and every constant's value.

### Test worlds

- `test_stubs.rs` has new macros: `unreached_player_world!`, `unreached_camera_world!`, and `*_extras!` / `unreached_engine_input!`.
- The existing `unreached_*_world!` macros now expand the `*_extras!` macros, so their users changed nothing.
- Hand-written worlds that use no existing macro call the matching `*_extras!` macro in one line: 7 in `bt_game_core`, 21 adapter worlds.
- `K1c2World`'s `PhysicsWorld` gets 6 methods inline.
- Traits with no test implementor need nothing: `ManagerWorld`, `CollisionWorld`, `CollectiblesWorld`, `SessionWorld`, and the new traits.

## Not placed, with reasons

**K1-c3's** (not repeated)
- `SessionWorld::{special_sequence, in_story_mode, in_replay_mode, replay_entry_unlocked}`, `ManagerWorld::map_has_lens_flare`, and the six auto-spawn rules. 4b puts `map_has_lens_flare` in `SceneWorld`; K1-c3's placement stands until 4b.
- Neighbours added by R-D: `SessionWorld::{population_suppressed, in_multiplayer}` and `CutsceneWorld::cutscene_map`.

**No 4a rest calls them** (4c/4d items that the plans assigned to 4a)
- `EngineWorld::{screen_edges_mut, screen_edge_factor}`, `ModelWorld::sprite_animation` (P4-01, L7).
- `ModelRenderWorld::{mesh_group_vertex_count, run_leaf_kernel, visit_mesh, run_bounce_kernel}` (P2-07).
- `PoseAccess` (P2-05).
- `SoundWorld::{set_default_sound, play_pooled_sound}`: g1/animation 5.1 says "group 3 calls it", but no g3 plan does.
- `ModelWorld::hit_volumes`: K1-c1b made `HitVolumeWorld`.

**No method needed**
- `TimerWorld::call_after`: 4b row 24, use `EngineWorld::timed_calls_mut`.
- `section_flag`: it is `ManagerWorld::map_has`.
- `zone_volume_at`, `floor_below`, `cast_ray`, `segment_hits_geometry`: K0-D's `territory_volume_at`, `map_segment_hit`, `segment_hit`.

**Stays inside the rest's own file**
- Bound bundles: `SpriteDrawWorld`, `AutoSpawnWorld`, `SteerWorld`, `ApproachWorld`, `ExchangeWorld`, `JoyWorld`.
- `SharedAnimationTable` (animation's own world trait).
- `NodeLinks::reset_options`, `CubePropFlags::reset_for_new` (props' own C65 and C66).
- The kit units' own types.

**Original-function ports that plans put into shared files** (ports, not declarations)
- `LifecycleFlags::{ignored_hit_sources_among, set_ignored_hit_sources, heed_hit_sources, ignore_hit_sources}` and `BehaviourFlags::set_draw_mode` (dmg, `flags.rs`).
- `Actor::has_local_data` (auto, `array.rs`).
- damage_targets and autospawn_snapshot should put these `impl` blocks in their own module files (`handlers.rs`, `auto_spawn.rs`), as K1 did for animation, rotation and expression.

## Deviations from the plan

| Plan id | Done instead | Why / evidence |
|---|---|---|
| g2/spawn_respawn 5.4, g2/props (`nearest_prop(id, &mut [..])`, `props_near`) | `props_with_id` (entry 9) and `nearest_prop` (entry 16) in 4b's forms | 4a INTERFACE §15 (entries 9 and 16 were swapped) and 4b row 14. 4b's group-plan `SearchKind`/`FoundProp` form is left to 4b's porter. |
| g3 0.2, g1/animation 5.1 (`zone_volume_at`, `floor_below`, `cast_ray`, `segment_hits_geometry`, `section_floor_below`, `TerritoryVolume`) | 4b names: `territory_volume_at`, `map_segment_hit`, `segment_hit` (K0-D), `section_segment_hit`, `ZoneVolume` | 4b rows 9, 10, 12, 13, 15 |
| g3 0.2 (`CameraWorld::camera_grid_position`, `camera_yaw`) | New trait `ViewWorld`; `camera_position` stays in `CameraWorld` | 4b row 6 and F30; stage F committed `camera_position` in `CameraWorld` |
| g3 0.2 (`start_dialog`) | 4b's form: `DialogId`, `camera_target: Option<&Vec3>`, `hooks: DialogHooks<Self>` | 4b row 21, P2-57 (`4b/g4/dialog.md`) |
| g3 0.2 (`camera_of -> u32`, `fix_camera(u32, ..)`) | `Option<CameraRef>` | 4b row 7 |
| g3 0.2 (`sphere_hits_model(.., hit_point, filter)`) | The fourth argument is the normal; `PosedModel.actor` is an `Option` | 4b row 22 |
| g1/animation 5.1 (`floor_height_between -> bool`, `far_distance` in `SpatialWorld`) | `-> Option<f32>`; `SceneWorld::far_distance` | 4b rows 11 and 8 |
| g2/spawn_respawn 5.4 (`SceneWorld::restore_map_state`) | `ManagerWorld::restore_map_state(MapId)`; `cutscene_map -> MapId` | 4b row 5; K0-D's `ManagerWorld` |
| g2/spawn_respawn 5.4 (`TimerWorld::call_after`) | Not declared | 4b row 24 |
| g3 0.2 (`DialogWorld` "new" in `world.rs`) | `DialogWorld` and `CheatWorld` live in the root files of their 4b modules | The brief: new traits of 4b modules go with the provisional types. `MusicWorld`, `ViewWorld`, `SpriteWorld`, `LightingWorld` stay in `world.rs` as R-lower traits. |
| g3/talk_control 4 (`DIALOG_*`: no values) | Values 0x2E, 0x2F, 0x30, 0x3A from `subaddiedialog_entrypoint_12` to `_15`, in the plan's assumed name order | Q-g3-32, checked when `gc/dialog/exec` is ported |

## C lookups

| Function | Kind | What the C showed |
|---|---|---|
| `func_80109F18`, `_40`, `_68`, `_90` | plan unclear | Message ids 0x3E to 0x41. `func_80109F18` takes a pointer parameter and passes `*&arg`, i.e. the argument itself. |
| `func_8010D5DC` | plan unclear | `PLAYER_NOTICE` = 0x32 |
| `subaddiedialog_entrypoint_12` to `_15`, `func_808010C8_subaddiedialog`, `func_80800224_subaddieitem` | plan unclear | 0x2E, 0x2F, 0x30, 0x3A; resolve 0xB8; item 0x2D |
| `func_800D6C34`, `func_800D73CC` | plan unclear | Same body. `func_80103AC0` calls `func_800D6C34`, so `ModelWorld` needs both `asset_cached` and K1's `asset_in_cache`. |
| `func_800EA370`, `func_800EA3A0`, `func_800EA390`, `func_800EA398` | plan unclear | `func_800EA370` only calls `func_800EA3A0` (the clear). The other two are empty. |
| `func_800AE0B8` | plan unclear | It takes a model section, not a block of bone matrices. It is a lower function, not a world method. |

## Glitch candidates, narrowed domains, closed deferred entries

None.

## Mutation check

- Last job: ticket **w5-0001** (45 mutants): caught-unit 45; survived, build-error, not-applied, caught, timeout: 0.
- Mutants cover every new message id plus and minus one; four wrong values of `CONTACTS_WHILE_BUSY`; the two handler-table numbers; every mask, shift, inversion and store of `slot_flag`, `set_slot_flag`, `handlers_muted`, `set_handlers_muted`, `sounds_3d` and `path_control`.
- All are caught-unit: R-D has no original function, so no oracle entry reaches a declaration. The unit tests are one per bit position or value.
- `source hash of the result = source hash of the final tree: yes` for the committed code.

## Decisions a reviewer should check

- **`ViewWorld` beside `CameraWorld`**: 4b F30 also lists `camera_position` in `ViewWorld`. It stays in `CameraWorld` because stage F committed it there; 4b moves it.
- **`set_control_lock_with`** is declared although no rest plan calls it.
- **`HandlersRef::ACTOR` = 1 and `PLAYER` = 2** are arbitrary registry places (DEFAULT = 0).
- **`nearest_prop` returns `(CubeRef, CubePropRef)`** (INTERFACE §15), not 4b's group form.
- **`NodeLinks::path_control`** is declared although only props reads it. It sits in the same table as `sounds_3d`, which spawn reads.

## Open questions

- Do the provisional 4b types (`CameraRef`, `Cheat`, `DialogId`, `DialogHooks`, `PosedModel`, `ZoneVolume`) get catalogue entries now or with 4b (D-4a-4)? R-D followed K0-D and added none.
