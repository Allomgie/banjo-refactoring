## Findings: bt_game_core::world and bt_game_core::subsystems (wave 4b, step K0-D: the shared declarations)

K0-D ports no original function. It declares what the 4b core (K0-camera, K0-world,
K1a, K1b) and more than one unit need (INTERFACE section 14), so that the porters
that follow add code to existing files and never edit a module's root file.

Verification: no new oracle test. What has a body (`CubeRef::from_id`/`id`,
`Marker::player`, the constants, the `Default`s) has unit tests: every constant against
its plan row, the view's bits against the halfword at +0x1A. The committed oracle tests
run unchanged in behaviour (results below). `cargo doc` with warnings as errors is clean.

### Stages (the brief's seven)

All seven are complete: 1 types, 2 state, 3 skeleton, 4 traits and the moves of 5.2.3,
5 views and F40, 6 the bridge, 7 P2-19. Where a follow-up porter could take over: after
any of them, since each compiles on its own.

### Declarations by file (plan ids in brackets; `gN/x.md` = group plan, section 4/5 as compiled in `workers/p4b/gN`)

| File | Declarations |
|---|---|
| `world/manager.rs` | T1 `MapId` (+`NONE`), T2 `LevelId`, T3 `WorldState` (+`LOADING`), T4 `MapOptions` + bits (P1-05), T6 `MapRecordRef`, T5 `WorldCore` (placeholders named: `entrance`, `previous_map`), T7 `WarpKind`, T32 `WarpRequest`, T31 `GameCore`, S1 `WorldManager`, F1 `ManagerState`, F20 `ManagerWorld` (36 methods), provisional `MapStateStore` (4d L7) |
| `world/manager/environment_markers.rs` | T10 to T12 `ENVIRONMENT_MARKER_COUNT`, `EnvironmentHook`, `EnvironmentHooks`, `EnvironmentMarkers` |
| `world/manager/map_change.rs` | module doc only (F17 to F20) |
| `world/scene.rs` | T18 `DrawLayer` (+7 constants), T19 `DrawLayerMask` (committed, kept), T20 `MapLayer`, S2 `Scene`, F1 `SceneState`, `LayerGeometry`, `MapZoneWorld`, F21 `SceneWorld` (71), provisional `SkyTable`, `FlareTable` |
| `world/scene/{map_layers,map_tint,draw_lists,prop_draw,sky_layers}.rs` | `MapLayerRecord`, `MapModelRow`, `PartSelectors`, `SectionCheck`, `MapModel` (+ provisional `VertexEffects`, `MapSections`); `MapTintFade`; `DrawEntry`; `SpritePropDraw`; `SkyLayer`, `Sky` |
| `world/scene/culling.rs` | module doc only |
| `world/spatial.rs` | T8 `CubeRef` (i32, `OUTSIDE`, `from_id`, `id`), T9 `Cube`, T10 `CubeGrid`, T11 `SurfaceFlags` + 8 named bits (P2-29), T12 `CollisionTriangle`, T13 `TriangleHit`, T14 `ZoneList`, T15 `ZoneVolume`, T16 `ZoneGroup`, T17 `ZoneCursor`, `PlacedModel`, S3 `Spatial<W>` (+`bounds_margins`), F1 `SpatialState`, `GridWorld` (56), `GeometryWorld` (28), `ZoneWorld` (30), umbrella `SpatialWorld` |
| `world/spatial/{grid,nearest_prop,collision_list,floor_query,world_bounds,zones}.rs` | `GridLayout`; `SearchKind`, `PropFilter`, `FoundProp`, `NearestPropSearch`; `LastHit`; `FloorTriangle`; `WorldBoundsCheck` (R-component), `WorldBoundsMargin(s)`; `ZoneBounds` |
| `world/spatial/{segment_query,sphere_query,map_query}.rs` | module doc only |
| `world/transit.rs` (+`transit/warp_request.rs`) | `ReturnPoint`, S4 `Transit`, F1 `TransitState`, F23 `TransitWorld` (24), provisional `Warps`, `GotoTables`, `RestartTable`, `ChuffyTables`, `MapExitTables`; entrance lookup kept |
| `world/triggers.rs` | `TriggerKind`, `TriggerMarkerRow`, S5 `Triggers`, `TriggerState`, F24 `TriggerWorld` (5), provisional `ZoneTables` |
| `world/mesh_fx.rs` | S16 `MeshFx`, `MeshFxInstance`, `MeshEffect`, `MeshEffectData`, `MeshEffectKind`, `MeshEffectSlot`, `ControllerEffect`, `MapMeshWave`, `LeafKind`, `MeshFxState`, F37 `MeshFxWorld` (21), provisional leaf effects |
| `subsystems/collision.rs` (+`collision/{queries,...}.rs`) | T21 `CollisionQuerier`, `Asker` (P2-37), T22 `CollisionProvider`, S6 `Collision<W>`, F6 `CollisionState`, F25 `CollisionWorld` (15), `MarkerHits`, `BoundFactors`, `PosedModel`; `SurfaceKinds`, `GroundHit` in `queries.rs`; the other five files are module docs |
| `subsystems/physics.rs` (+`physics/{carry,steps}.rs`) | T23 `SurfaceAttachment`, T24 `CarrySlot`, S7 `Physics`, F7 `PhysicsState`, F26 `PhysicsWorld` (20, with `update_bounce`), `ATTACHMENTS_PER_BLOCK`, `LastStep`, `Motion`, `MoveSteps`, `MoveResult`; provisional `BounceSpawner`, `KeepOut` |
| `subsystems/paths.rs` (+`paths/{registry,follower}.rs`) | T25 `PathId`, S8 `Paths`, F8 `PathState`, F27 `PathWorld` (19), `PathRegistry`, `RegisteredPath`, `SplinePath`, `PathNode`, `PathFocus`, `PathFollower` + six word newtypes; provisional L8 records |
| `subsystems/timers.rs` | T27 `TimerSlot` (+`GOLIATH`), T5 `TimerExpiry`, S9 `Timers` (not generic, P3-21), `Timer`, `TimerConfig`, `TimerGates`, F9 `TimerState`, F28 `TimerWorld` (8, with `run_timer_expiry`) |
| `subsystems/camera.rs` (+13 files) | T26 `CameraRef`, S10 `Cameras`, F10 `CameraState`, F29 `CameraWorld` (104), F30 `ViewWorld` (30, with `camera_position` moved from `CameraWorld`), records of the seven camera plans: `ViewSlots`, `NodeDatabase`, `Camera` (T4), `ClipPlanes`, `DynamicCamera`, `Spring`, the seven components, `CameraCollision`, `Shakes`, `PlayerCameraControl`, `RegionTracker`, tables; provisional 4d L1 leaf records |
| `subsystems/progress.rs` | T7 `GameFlag` + 11 constants (N1 to N9 of g4 and `SKIP_MAP_STATE_STORE_ONCE`, `MAP_STATE_STORE_OFF` of g1), S11 `Progress`, `GameFlags`, `PlayTime`, `ProgressTables`, `ProgressState`, F31 `ProgressWorld` (24) |
| `subsystems/ui.rs`, `dialog.rs`, `cutscene.rs`, `effects.rs`, `cheats.rs` | T30 `HudItem`, S12 `Hud` + records, `UiState`, F32 `UiWorld` (50); T28 `DialogId`, `DialogHooks`, S13 `Dialog<W>`, `Conversation`, `DialogState`, F33 `DialogWorld` (34); S14 `Cutscenes`, `DelayedSound`, `DelayedLine`, F34 `CutsceneWorld` (19); S15 `Effects`, `DebrisBurst`, `DebrisColumn`, F35 `EffectsWorld` (13); T29 `Cheat` + constants, F36 `CheatWorld` (10). Provisional 4d L3/L4 records |
| `actors/framework/world.rs` | re-exports of the moved traits; F40 `FrameworkWorld` (5 methods); `PlayerWorld` +6 (F38), handles `MeshGroupsRef`, `PointLightGridRef`, `TextureBlockRef`, `ZoneSetRef`; `PendingFramework` and the provisional `CubeRef` removed |
| `actors/framework/markers.rs` | `Marker::player() -> PlayerSlot` (bits 15 to 5 of +0x1A, 5.5) |
| `actors/player.rs`, `session.rs` | provisional `AbilityId` (4c T28); `SessionWorld::game_mode`, `player_count` (F39) |
| `bt-render` `camera/current.rs` | P2-19: its own `ViewHandle` dropped |

### The 25 rows of 5.2.3

| # | Status |
|---|---|
| 1 | applied: every committed service trait moved to its callee's root file, `world.rs` re-exports them (`SpatialWorld` as the umbrella of the split) |
| 2, 3, 4 | already on main (`map_has`, `current_map`, `world_state`); `WorldCore` is declared here (T5) |
| 5 | `current_level` was `&mut self`: applied (`&self`, state). The rest already on main |
| 6 | applied: `camera_position` moved from `CameraWorld` to `ViewWorld` (impls and bounds of 4a's units follow) |
| 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 19, 20, 21, 23 | already on main (checked method by method) |
| 17 | applied: `CubeRef(pub i32)` with `OUTSIDE`, `from_id`, `id`; the adapters' tokens are cast |
| 18 | applied: `set_target_class` is `set_draw_layer` (function, spec `damage_targets.toml`, adapter); `DrawLayerMask` already on main |
| 22 | already on main (the fourth argument is `normal`; the fifth keeps its committed name `mask`, the plan's `hits`) |
| 24 | not K0-D's: the timed queue is `bt_core::time`'s, no `TimerWorld::call_after` |
| 25 | applied: `FrameworkWorld`, `Marker::player` |

Also applied, not rows: `ManagerWorld::map_has_lens_flare` moved to `SceneWorld` (F21 lists it there); the four
committed `PathWorld` methods typed with `PathId` (T25: `find_path_through`, `find_path_at`, `set_follower_path`,
`path_parameter`); the author's change of 2026-11-21: `prop_range_change` is a required method of `GridWorld`
(doc: test seam, removal planned for the polishing phase).

### Names taken from the owner instead of a stand-in

`GameFlag` constants (g4, not the planners' `FloorHit`-style stand-ins), `MapId`/`LevelId`/`CubeRef`/`PathId` (4b
interface), `SurfaceFlags::WATER_SURFACE` (g1) for g2's `WATER_KIND` (same bit 17), `TriangleHit`/`CollisionTriangle`
(g1), `Collision<W>` fields of g2's three plans, `DialogHooks` (committed form). Group stand-ins not copied: `PartyWorld`,
`MovementWorld`, `ScreenEffectWorld`, `PlatformWorld`, the `*Env` supertraits, the `*Query` traits.
Signature conflicts settled for the committed form (INTERFACE row 14, `g1/spatial_grid.md` Q-4b1-15): `props_with_id`,
`props_with_ids`, `nearest_prop` keep stage F's signatures against 4d L7's forms; the L7 methods with new names are added.
F38: the six `PlayerWorld` methods have INTERFACE's names, 4c names `party_mode` (`PartyMode`), `member_is_parked`,
`send_interrupt`; 4c may rename.

### Deviations from the plan

| Plan id | Done instead | Why | Evidence |
|---|---|---|---|
| `g3/components.md`, `g3/dynamic.md` section 6 | one file `components.rs`; the spring in `dynamic.rs` | `check_mapping.py tree` accepts a file only below a mapped module | tool message in 4a K0-D, same rule |
| `g1/spatial_grid.md` scratch header (`layer_counts.rs`) | no such file | the plan's section 6 says the layer counts have no file of their own | section 6 |
| group plans' unit-private records (`SweepCandidate`, `CollisionList`, `MoverState`, `ModelHitVolumes`, `FollowerHead` views, `*Env`, `*Query`) | not declared | INTERFACE 14: a declaration only one unit's rest uses stays with that rest | 14, last paragraph |
| `g4` ROM tables (`EffectTables`, `CheatTables`, `MeshWaveTable`, `InfobarTables`) | not declared | held by `bt_game`'s loader behind query traits (unit-private) | the plans' `*Query` traits |
| `PathFollowerState` (4a) | kept in the committed `PathWorld` methods | the replacement by `PathFollower` is 4a's snapshot unit's | `g2/paths.md` "4a's to plan" |
| `DEVIATIONS` | none | no function is ported | |

Left with the rests: methods of foreign traits that the groups added (`PlayerWorld`, `PartyWorld`, `ModelWorld`,
`ModelRenderWorld`, `ScreenEffectWorld`, `EngineWorld` additions, the 4c/4d traits), `FrameworkWorld`'s methods beyond the five.

### Changes to committed code

| Change | Where |
|---|---|
| traits moved, `pub use` in `world.rs`; `SpatialWorld` split (26 impls re-cut into `GridWorld`/`GeometryWorld`/`ZoneWorld`, the `unreached_spatial_*` macros split in three) | `actors/framework/*`, `port_tests/src/*` |
| `PendingFramework` removed (it had exactly one method, `update_bounce`); bounds became `PhysicsWorld`; 23 test-world impls dropped (three logged the call: now unreachable stubs, no test reads the log) | same |
| new required methods stubbed by generated `k0d_*_stubs!` macros (`test_stubs.rs`, `framework_stubs.rs`) in every test world | same |
| `prop_range_change` required: the three adapters that reach the pool functions (`props_core_a`, `props_core_b`, `props_overlays_b`) have an empty body with a comment, the other worlds an unreached stub | `port_tests/src` |
| `CubeRef` i32; `HashMap`/`BTreeMap` keys of two test worlds | tests |
| `set_target_class` renamed `set_draw_layer`; spec and adapter | `markers.rs`, `damage_targets.toml`, adapter |
| `PathId` in four methods of `PathWorld`: `spawn.rs` (`path.0 >= 0`) and the adapters | `spawn.rs`, adapters |
| `camera_position` to `ViewWorld`; `map_has_lens_flare` to `SceneWorld`; bounds in `player_sense`, `kit/audio`, `kit/stun_fx`, `props`, `manager`, `auto_spawn`, `population` | prod and tests |
| P2-19 | `bt-render/camera/current.rs`, adapter `render_effects_transition.rs`, `render_camera.rs` |

Oracle results: the gate `gate_full.sh 2 --no-stamp`: first run 409 of 412 jobs green (red: `damage_targets`, `props_core_a`,
and one more; causes: an over-wide rename of `set_target_classes`, and the required `prop_range_change`), both fixed; the
second run is in the final answer. The committed oracle tests that run unchanged in behaviour report 0 mismatches.

### Unsure whether core or shared

`SceneWorld`/`CameraWorld`/`UiWorld` leaf-entry methods (R-leaf): declared, because the rests must not edit root files.
Provisional placeholders for 4d records the state structs hold: declared empty with the owner named. `Marker::player` is
declared here although 4c writes it.

### C lookups

None.

### Mutation check

Tool `mut.sh`, job file `scripts/mutants.toml` (generated: every constant of the files with values, `CubeRef::from_id`/`id`,
the shift of `Marker::player`). The ticket, the result path and the counts are in the final answer (the report is in
the hashed tree).

### Decisions a reviewer should check

- `SpatialWorld` stays as a blanket umbrella trait; stage F's bounds keep compiling.
- `Spatial<W>` is generic (the search holds a filter of the game, 4b 3.4), `SpatialState: Sized`.
- Constants for flags 0x647 and 0x650 are named by what `change_map` does.
- The catalogue fragment skips names that exist (`MapId`, `GameFlag`, `Roll`, `Yaw`, `SplinePath`, `Timers`, `FoundProp`, a second `ControllerMode`).
