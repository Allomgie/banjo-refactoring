## Findings: bt_game_core::actors::framework (wave 4a, step K0-D: the shared declarations)

K0-D ports no original function. It is the first step of INTERFACE section 17
(step 1, split as section 17 allows): the declarations that the 4a core
(steps K0 and K1) and more than one unit need, so that the three leaf porters
of K0 can work in parallel without touching one shared file, and the units
after them add code to existing files and never edit the module tree.

Verification: no new oracle test. What is added with a body (flag views,
conversions, accessors, `Default`s) has unit tests, one per view bit position
against its plan row (102 unit tests in `bt_game_core` pass). Stage F's four oracle
tests run unchanged in behaviour (before and after: 0 mismatches in every
function; the numbers are in "Stage F" below). `cargo doc` with warnings as
errors is clean.

### Declarations by file

The plan id each comes from is in brackets (T = INTERFACE section 4, F =
section 5, section numbers of INTERFACE, `gN/name.md` for a group plan).

| File | Declarations |
|---|---|
| `array.rs` | `Actor` with every byte named and typed (T1, 4.1 as the group plans completed it): `collision_filter` (g2 T1), `local: [u8; 0x20]` and `Actor::LOCAL_SIZE` (Q-4a-3 settled by g2), `partner` (g2), `target_pitch`, `target_yaw` (g1), `timer` (P1-17), `health`, `loop_sound`, `vertex_instance`, `model_radius`, `vertex_radius`, `vertex_draw_radius`, `surface_attachment`, `model_min_y`, `model_max_y` (g1), `collision_scale` (g3), `tint`, `alpha` (g1) |
| `flags.rs` | the views of 4.2 for all seven words with their setters, from INTERFACE 4.2 and `g1/animation.md` 4.2, `g2/spawn_respawn.md` T1, `g3/damage_targets.md` 0.1; `FadeState` (g1 T4); `ActorIds::actor_id() -> ActorId`, `set_actor_id`, `placement`, `set_placement`; `ActivityFlags::frame_flag` renamed `drawn_this_frame` (g1, Q-F8) |
| `components.rs` | `BoneMatricesId`, `SurfaceAttachmentId` (T3, g1 T-W1/T-W2) |
| `kind.rs` | `ActorId`, `AnimationTableRef` (g1 T1), `KindFlags`, the `KindFlag` constants of g1 and g2 (4.4), `SpawnArgument` and `SpawnHook` (T11), `ActorInfo` with every data field (4.4, g2 T4, g1, g3 `draw`) |
| `markers.rs` | `Marker::points`, `Marker::bone_matrices` (g1 T4 of model_draw), `custom_hits: Option<CustomHitsRef>` (F3), `Marker::set_has_actor` (g2), `handlers` returns `MarkerHandlers<W>` (F3) |
| `handlers.rs` | `MarkerHandlers<W>`, `ContactSlot`, `ContactHook`, `HitHook`, `HitMatch` (T10, P1-14) (g3 T1 to T3) |
| `draw.rs` | `DrawHook` (g3) |
| `props.rs`, `props/{cube_prop,node,storage,tables,loader}.rs` | `CubeProp` in group 2's form (head, position, flags), `CubePropFlags` with all views, `CubePropRef`, `NodeProp`, `NodeKind`, `NodeShape`, `NodeParameter`, `NodeLinks`, `NodePropRef`, `CubeProps`, `PropRange`, `PropTables` (T7, `g2/props.md` 4, 6) |
| `floor.rs` | `FloorRecord`, `FloorRecords` (T5) |
| `respawn.rs` | `RespawnRecord`, `RespawnState`, `HomeTerritory`, `RespawnOptions`, `RespawnEntry`, `RespawnTable`, `RespawnTableRef`, `RespawnData`, `RespawnRecords` (T6) |
| `deferred.rs` | `DeferredCall`, `DeferredCalls<W>`, `DeferredHook`, `SpawnAt`, the word conversions (T12, Q-4a-6) |
| `population.rs` | `Population` (g2) |
| `player_sense.rs` | `PlayerSense`, `PlayersInRange` (T9) |
| `registry.rs` | `KindRegistry` with `new`, `register` (g2 `registry.md`) |
| `state.rs` | `BodyState`, `KitState`, `StunSound`, `PropertyDefaults` (T13; g1 `animation.md` T10 to T12) |
| `animation.rs` | `ActorAnimations<W>` (T14), `AnimationIndex`, `AnimationEntryFlags`, `AnimationEntry`, `SpeedDuration`, the shared-animation types (g1 T1 to T13) |
| `messages.rs` | the `Message` constants the plans name with a value (N33) |
| `world.rs` | `Framework` fields (T13), `ActorWorld::kind_of`, the additions to `EngineWorld`, `SceneWorld`, `CutsceneWorld`, `MeshFxWorld`, `PathWorld`, `ModelWorld`, `SpatialWorld`; the new traits `HandlerWorld`, `AnimationWorld`, `DeferredWorld`, `ManagerWorld`, `CollisionWorld`, `PlayerWorld`, `ProgressWorld`, `PhysicsWorld`, `CollectiblesWorld`, `UiWorld`, `MinigameWorld`, `SoundWorld`, `ParticleWorld`, `GfxWorld`, `ModelRenderWorld`; the handles `VertexBufferRef`, `ModelSectionRef`, `BoneOverridesRef`, `SoundScriptRef`, `ParticleScriptRef`, `RecolourSource` |
| `kit/*.rs` | the module files of the kit; `TrackedActor` (`link.rs`), `CustomHitsRef`, `CustomHits`, `CustomHitCache` (`custom_hits.rs`), `ChaseCache` (`chase.rs`), `RouteGraph`, `RouteGraphs` (`route.rs`), `SoundDesc` (`audio.rs`) |
| module files with a module doc only | `body.rs`, `rotation.rs`, `model.rs`, `resources.rs`, `metrics.rs`, `vertices.rs`, `model_draw.rs`, `expression.rs` (+ `joint`, `morph`), `eye_blink.rs`, `shadow.rs`, `spawn.rs`, `auto_spawn.rs`, `snapshot.rs` (+ `PathFollowerState`), `prop_lighter.rs` |
| other modules (provisional, owner named in the doc) | `actors/player.rs` `PlayerSlot` (g3, Q-4a-7); `actors/player/abilities.rs` `TaxiFlight` (4c-6); `subsystems/progress.rs` `GameFlag` (4b); `world/manager.rs` `MapId`, `LevelId`, `WorldState`, `MapOptions`, `MapRecordRef` (4b); `world/scene.rs` `DrawLayer`, `DrawLayerMask` (4b); `world/spatial.rs` `SurfaceFlags`, `CollisionTriangle`, `TriangleHit` (4b) |

### Marker handlers (INTERFACE 15, F3): exactly what changed in committed C4 code

- `HandlersTable(u16)` and `HandlersTable::EMPTY` are gone. The table is the value
  `MarkerHandlers<W>` (five optional hooks, `Copy`, `handlers.rs`), handed out
  by the new `HandlerWorld::marker_handlers(HandlersRef)`.
- `markers::default_handlers` is gone. `markers::handlers` now returns
  `MarkerHandlers<W>` (bounds `ActorWorld + HandlerWorld`): for
  `HandlersRef::DEFAULT` it returns `MarkerHandlers::default()` itself, any
  other getter is the up-call. It keeps the alias `func_800EC3C4` and gets
  `func_800EBB50`. The function itself is not moved to `handlers.rs`; that is
  the unit of group 3 (`damage_targets.md` 6).
- `PendingFramework::marker_handlers` is gone; the three implementors of the
  trait in stage F's tests and adapters lose the method.
- `Marker::custom_hits: u32` is `Option<CustomHitsRef>` (`CustomHitsRef` over
  `NonZeroU16`, `kit/custom_hits.rs`); `Marker::set_custom_hits` takes the
  `Option`. `Marker::unknown_04` and `unknown_10` are `points` and
  `bone_matrices`.
- Specification `markers.toml`: the `[[function]]` entry of `func_800EBB50`
  (`default_handlers`) is removed (the function still runs as a callee of
  `func_800EC3C4`, whose table word is compared); the word at +0x0C and the
  argument of `set_custom_hits` are drawn from 0 to 0xFFFF (the original's
  pointer is the registry's place of the table, O14; [A], see decisions).
- Adapter `actors_framework_markers.rs`: a `HandlerWorld` impl whose tables
  answer their place to the asking hook (`handlers_tag`); the word of the
  table is read back from it.

### Stage F: changes and oracle results

| Change | Where |
|---|---|
| `Actor` fields named and typed | `array.rs`; adapter `actors_framework_array/model.rs` (`read_actor`, `actor_bytes`) |
| `Marker::points`, `bone_matrices`, `custom_hits` | `markers.rs`; same adapter model |
| `ActorIds::actor_id` returns `ActorId` | `messages.rs`, `manager.rs` (`KEEPS_LINKED_ACTOR` is an `ActorId`) |
| `ActivityFlags::frame_flag` renamed `drawn_this_frame`, `clear_frame_flag` renamed `clear_drawn_this_frame` | `manager.rs` (the function names `Actors::clear_frame_flags` and the specification stay) |
| `CubeProp` in group 2's form: `head` (the marker as slot plus one), `marker()`, `set_marker`; `CubePropFlags::random` renamed `phase` | `markers.rs`, adapter `actors_framework_markers.rs` (`read_prop`, `write_prop`) |
| `ActorInfo` has every data field | adapter `actors_framework_manager.rs` builds it with `..ActorInfo::default()` |
| `partner` (+0x3C) is a marker pointer | specs `manager.toml`, `messages.toml` list it (NULL); the vectors of the array, manager and messages tests set it NULL |
| `custom_hits` (+0x0C) of the markers the tests draw from random bytes | tests `actors_framework_array.rs`, `_messages.rs` draw 0 to 0xFFFF; specs `array.toml`, `messages.toml`, `manager.toml` list the field with the range |

Oracle results (`cargo test --release -p port_tests --test <name>`), before
the change and after:

| Test | Cases | Mismatches before | Mismatches after |
|---|---|---|---|
| `actors_framework_array` | 4800 | 0 | 0 |
| `actors_framework_messages` | 4400 | 0 | 0 |
| `actors_framework_manager` | 9200 | 0 | 0 |
| `actors_framework_markers` | 14000 | 0 | 0 |

(the markers test has 14400 cases in the stage F report, 14000 here: the removed
`default_handlers` entry had 400.)

### Deviations from the plan

| Plan id | What was done instead | Why | Evidence |
|---|---|---|---|
| `g1/model_draw.md` 6 (`draw.rs`) | the file is `model_draw.rs` | `g3/damage_targets.md` 6 also names `draw.rs` (the kind's draw hook and the actors' entry into the draw); two files cannot share the name | the two plans |
| `g1/animation.md` 6 (`animation/{pool,playback,posing,shared}.rs`) | one file `animation.rs` with the four parts as sections | `tools/check_mapping.py tree` accepts only a file whose module or parent module the mapping names; `animation` is not a mapped module | `check_mapping.py tree`: "animation/pool.rs: bt_game::actors::framework::animation::pool is not in the mapping" |
| INTERFACE 5.1, `g1`, `g2`, `g3` (new methods are required) | **Resolved in review.** The 48 new methods of the committed traits are required, with no default body (`model_has_hit_volumes` keeps its derived default). The test worlds of stage F get them from `#[cfg(test)]` macros (`framework/test_stubs.rs`, `unreached_<trait>!`) in bt-game-core and from the helper module `port_tests/src/framework_stubs.rs` in the adapters; the bodies are `unreachable!` in test code. The `unprovided!` macro is gone. | a world that forgets an up-call now fails to compile | review |
| INTERFACE 5.1 (`SessionWorld`) | not declared | INTERFACE 16 (APPLY_DECISIONS 9): `bt_game::session` is stage F's tail, 4a declares none of it | the instruction of the brief |
| `g1/world.rs` `FloorHit`; `SpatialWorld::floor_below`; `CollisionWorld::cast_ray`, `segment_hits_geometry` | `SpatialWorld::map_segment_hit(from, to, normal, skip: SurfaceFlags) -> Option<TriangleHit>`, `CollisionWorld::segment_hit` with 4b's types, declared provisionally in `world/spatial.rs` | 4b INTERFACE 5.2.3 rows 9 and 10 (F7: the module is 4b's) | the 4b plan |
| `g2` `ProgressWorld::set_progress_flag(flag, on)`; INTERFACE 5.1 `section_flag` | `set_progress_flag(flag)`, `clear_progress_flag(flag)`; `ManagerWorld::map_has(options)`, `current_map`, `world_state`, `current_level`, `map_record`, `map_level` | `g3` Q-g3-11 (`func_800DA544` takes the flag alone), 4b rows 2 to 5 and 19 | the two plans |
| `g1` `ModelWorld::asset_type` (`-> u32`) and `g2` (`-> i32`) | one method, `-> u32` | Q-g2-10: one callee (`func_800D738C` wraps `func_800D58FC`); the value is `& 0xF` | `core2/1EAED30.c` |
| `g2` `PopulationWorld` (a scratch stand-in) | `Framework::{respawns, props, population}` and `ActorWorld::kind_of` | INTERFACE 4.5, 5.4 of g2 | the plans |
| `g2` `KindFlags` and `g1` `KindFlags` | one type in `kind.rs` | the same two words | the two plans |
| `g3` `TargetClass`, `TargetLists`, `Framework::targets` | dropped; `DrawLayer` and `DrawLayerMask` (4b's, provisional in `world/scene.rs`); no view of the marker's bits 8 to 1 | INTERFACE 15 (F2) | the view is `set_target_class` and its neighbours, functions of g3 |
| `g3` `ChaseCache::default` | `frame: 0` (placeholder) | the original's initial value is overlay data that K0-D did not read | open item for `kit::chase` |
| `PlayerWorld` (38 methods) and the other single-unit trait methods | seven methods only (`main_player`, `player_position`, `player_position_of`, `main_player_present`, `main_player_noticeable`, `main_player_transformation`, `main_player_movement_class`); the rest stays with its rest (list below) | INTERFACE 17: a method only one unit's rest calls stays with that rest | the call table (`workers/w1/order/asm_calls.tsv`) |
| `g1` `SpriteWorld`, `CheatWorld`, `DialogWorld`, `LightingWorld`, `PoseAccess`; `g2` `TimerWorld`, `SceneWorldAdditions::{map_light_state, restore_map_state, init_draw_lists, free_draw_lists, map_has_lens_flare, level_feature}`, `SpatialWorldAdditions::{init_zone_bounds, free_zone_bounds, register_cube_zones, spawn_placed_actors, finish_cube_setup, nearest_prop, props_near}`, `PlayerWorldAdditions` | not declared | one unit's rest each (`TimerWorld`: 4b row 24, the callee is `bt_core::time`'s queue through `EngineWorld`) | |

### C lookups

- `D_80124400` (`kit/custom_hits.rs`, `CustomHitCache::default`): kind "unverifiable"
  (a value the plans leave out); the C shows the eight initial words
  `{0, 0, 0, 0, -1, 0, 0, 0}`: centre zero, radius zero, marker number -1,
  frame 0. The plan said only "a number no marker has".
- `D_808001D0_suchase` (`ChaseCache`): no C definition (initialised overlay
  data, ROM content); not read. Placeholder `Default`, listed above.
- `func_800D738C` and `func_800D58FC` (`ModelWorld::asset_type`): "plan unclear" (Q-g2-10); the C shows that
  `func_800D738C` only calls `func_800D58FC`, which returns `word & 0xF`.

### Decisions a reviewer should check

- **Custom hits as a registry id.** The original's word at +0x0C is a pointer.
  The port holds `Option<CustomHitsRef>` (O14) and the specifications and
  tests draw the word from 0 to 0xFFFF. This narrows what the oracle draws
  (a pointer-sized word); the port cannot represent any other value. \[A\]
- **`partner` (+0x3C) as a marker pointer** (g2 T1): the specifications draw
  NULL; the original's unused bits are not drawn any more.
- **Bits with two plans' names** (lifecycle 22, 16; behaviour 15..7, 4;
  presentation 15..14, 1; territory 21; components 16): both views exist, each
  doc names the other (the precedent is Q-4a-10). Lifecycle 22 is
  `thrown` (g1) and `hand_over_started` (g3); lifecycle 16 `visible` (g3) and
  `shadow_on_floor` (g1); components 16 `has_draw_offset` (g1) and
  `shadow_at_spawn` (g2). INTERFACE 4.2 names behaviour bit 30 "a constructor
  option read by the resource set-up" and `g3` names it `talk_latched`; the
  g3 name is used.
- **Setters.** A setter exists for every single-bit view (the constructor of
  group 2 copies about thirty bits). The setter of the draw mode
  (`set_draw_mode`, `func_8010A85C`) is an original function of group 3 and is
  not declared.
- **Neutral accessors of 5-0** (P1-17, P3-19: ids bits 8..0, presentation bits
  23..20, lifecycle 19 and 20) are code items of their first unit (4d L8,
  APPLY_A 5.2), not K0-D's: only `Actor::timer` is named.
- **Unsure whether core or shared**, and the reason for each choice: the
  `PlayerWorld` bulk (one unit's rest each, left out); `UiWorld`, `MinigameWorld`,
  `CollectiblesWorld`, `ProgressWorld` (called by `suautobaddies_entrypoint_0`,
  a K1 core function: declared); `SoundWorld` and `ParticleWorld` (the core
  and the respawn: declared); `MeshFxWorld` (core: declared); the node prop's
  views (read by g3's searches and 4d: declared where they are plain bits);
  `HitMatch` (used by g3's hooks, owner 4d: declared provisionally).
- **Names across the groups** (checked against the owner): the declarations
  of K0-D use `replace_prop_flag` (g3, not `raise_prop_flag`),
  `player_or_camera_position_in_play` (g3, not `player_position_if_sensed`),
  `PlayerSense::present` (g3, not `state`), `GameFlag`/`MapId`/`LevelId` (4b,
  not the planners' stand-ins), `TriangleHit`/`SurfaceFlags` (4b, not
  `FloorHit`), `CustomHitsRef` over `NonZeroU16` (g3, not the g1 stand-in's
  `u16`), `ActorId` (g2), `AnimationIndex(u32)` (g1, not g3's `u16`),
  `RespawnState` (g2), `SoundDesc` (g1, for the respawn data), `PlayerSlot(i32)`
  (g3). K0-D declares no function, so no function bears the stand-in names.

### Left with the rest (not declared)

Trait methods: `ModelWorld::{asset_cached, sprite_format_flags, hit_volumes,
joint_position, palette_colours, sprite_animation}`; `ModelRenderWorld::{mesh_group_vertex_count,
run_leaf_kernel, visit_mesh, run_bounce_kernel}` (4d's kernels and visitors);
`SoundWorld::{set_default_sound, play_pooled_sound}`; `SpatialWorld`
territory getters, `props_with_id`, `props_with_ids`, `first_prop_with_id`,
`section_*`, `far_distance`; `SceneWorld::{clear_draw_lists, add_to_draw_list}`;
`CameraWorld` additions (4b's `ViewWorld`); `EngineWorld::{input, rumble_mut,
screen_edges_mut, screen_edge_factor}`; `CollisionWorld::{sphere_hits_model,
floor_height_between}`; `PhysicsWorld::slide_out_of_circle`; `DialogWorld`;
`MusicWorld`; the remaining `PlayerWorld` methods; `SessionWorld`. Types: the
kit units' own types (`ShadowLocal`, `EyeBlink`, `ExpressionTables`,
`ActorPalette`, `HitVolumes`, the route and talk types, `Hop`), `DrawMode`,
`SpriteAnimation` (P4-01), `SpawnAt`'s functions. Functions: every original
function; `PendingFramework` keeps all its methods but `marker_handlers`.

### Mutation check

Tool: `claude-workspace/workers/mut.sh`, job file `scripts/mutants.toml` of
worker w2 (generated by `scripts/gen_mutants.py`: every shift, mask, width,
constant, sign test and `+ 1` / `- 1` of the production code of the files K0-D
added with a body, plus hand-picked mutants of the changes in `markers.rs`,
`manager.rs`, `messages.rs` and `array.rs`). The oracle targets are stage F's four
tests; the unit targets are the `bt_game_core` tests of the module.

Last job: ticket `w2-0004`, result
`/home/lukas/banjo-tooie_refactoring/workers/w2/mut/w2-0004/result.md`. 250
mutants:

| Verdict | Mutants |
|---|---|
| caught | 41 |
| caught-unit | 205 |
| expected-equivalent | 4 |
| survived | 0 |
| build-error, not-applied | 0 |

- **caught (41):** the stage F oracle sees the bits its own functions decide
  on (the manager: lifecycle 17 and 26, behaviour 4, 5, 21, 27 and 28,
  presentation 2 and 3, activity 12 to 15 and the path follower, territory 3, 23
  and 24; the ids word's actor id), the kind flag
  `RELEASE_BEFORE_FIRST_UPDATE`, the `Message` ids 0x93 and 0x95, the marker
  changes (handlers form, `set_custom_hits`, the prop's marker), the manager's
  and the messages' actor-id comparisons and the local block's size.
- **caught-unit (205):** the views, setters, conversions and records that no
  original function of stage F reads (the plan's bits of the other units, the
  props' packed words, the respawn, deferred, registry and player types). The
  bit positions are plan data, not behaviour of a stage F function, so only a
  unit test (one per view, against the plan's row) can see them; this is the
  expected verdict of K0-D.
- **expected-equivalent (4):** three widths of `with_field` that grow past
  bit 31 (the mask is truncated to the same bits: the placement at 21, the
  territory group at 25, the environment zone at 24), and the `or(Some(..))`
  that would turn the `expect` of a marker's prop without a marker into no
  panic: unreachable, as every prop the oracle gives holds its marker (the
  `expect` only replaces the original's read through NULL).
- **Rounds.** Round 1 (`w2-0001`, 333 mutants): 190 caught-unit, 41 caught, 102
  survived: three overflow widths (equivalent, above), 95 constants inside doc
  comments (noise of the generator, which now skips comments), and two real
  gaps, closed: `shadow_mode`'s width was never tested against a neighbouring
  set bit (test `every_field_view_reads_exactly_its_bits` now checks every
  integer view against its neighbours) and the value of `ActorInfo::NO_MODEL`
  (now asserted). Round 2 (`w2-0002`, 250 mutants): one survivor (the unreachable
  `expect` above, now flagged) and one wrongly flagged mutant (the shrinking
  width of `set_radius` is caught). Round 3 (`w2-0003`) was the same job with
  the flags corrected: no survivor.
