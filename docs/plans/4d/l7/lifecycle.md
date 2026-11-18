# Plan: `bt_game_core::world::manager::lifecycle` (from `gs/worldDll.c`; decomp `dd255b2`)

> **PROGRESS NOTE (group 4d L7, the world's data; a resumed run starts here)**
>
> - **State (2026-11-17, 3):** read everything of planner brief §3 (stage
>   F's record, the 4d interface plan, QUESTIONS, the 4b-1 plans and their
>   compiled declarations, the mapping entries of the 17 TU parts, the C
>   of every function, ARCHITECTURE's patterns and decision log,
>   PORTING_GUIDE §3 and §6 to §8 with the cited RULES, VERIFICATION §3 and
>   §4, REVIEW_CRITERIA §4 and §5). The scratch crate holds 4b-1's crate as
>   `src/g1` (stand-ins) and compiles. Working notes: `workers/p4d/l7/notes/`.
> - **Plans written:** see §6 (the cut); each row says "written" once its
>   plan and declarations exist.
> - **State (2026-11-17, 5):** all 13 plans written (§6), questions
>   Q-4dL7-1 to Q-4dL7-63, G rows G-L7-1 to G-L7-20; the scratch crate
>   compiles with every unit's declarations.
> - **Next:** none in the scope; the final answer is given.
> - **Answers applied (2026-11-18):** Q-4dL7-1 to Q-4dL7-63 in every
>   plan's §11 (catalog `QUESTIONS_W4_OPUS.md`); body changes: the
>   snapshot as bytes (`map_state_store.md`), `section_holds_point` and
>   `section_water_level_at` (`spatial_map_sections.md`),
>   `HEIGHT_BAND_SQUARED` (`zone_bounds.md`), the collision call with the
>   cell size and `START_UNDERWATER` (`cube_grid.md`),
>   `nearest_prop_with_ids` / `_nearby` (`prop_search.md`), L2's cutscene
>   names (§5.2 rows 10, 53), the G rows' domains and glitch candidates
>   (P1-22) and reproductions (P1-23). Open: none (Q-4dL7-11's and
>   Q-4dL7-12's domains stay unsettled by the answer itself).
>   Round 2 (2026-11-18): 4a's views for the prop store (`props.md`,
>   `prop_search.md` N3), `EngineWorld::screen_edges_mut` (row 8 above),
>   `level.md`'s APPLY_DECISIONS #18 line.

Group-wide questions: §11 of this plan (Q-4dL7-1 to Q-4dL7-12). The
other plans of the group carry their own questions from Q-4dL7-13 on.

## 1. Summary

The lifecycle of a map: the fixed order in which about a hundred
subsystems are freed when a map is left (`free_map_subsystems`) and set
up when a map is entered (`init_map_subsystems`), the parse of the map's
set-up file that the set-up runs in the middle (`load_map_setup`), and
the change of the world's state, which tells five subsystems of the old
and the new state before it is stored (`apply_world_state`). The order
is behaviour (ARCHITECTURE §4.19: "one explicit `World::load` / `Drop`
sequence"). Shape: R-leaf of `world::manager`; no state of its own (it
writes the root's `WorldCore`); four free functions generic over the
world, reached through the root's `ManagerWorld` methods that 4b-1
already names (`free_map_subsystems`, `init_map_subsystems`,
`apply_world_state`); each callee through its module's service trait
(R-up), the lower crates' through their service traits or `EngineWorld`
(R-lower).

## 2. Contract (ids C)

| Id | Original | Reads / writes | Calls | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `gsworldDll_entrypoint_0` (C3 only) | the set-up stream | `wait_for_graphics`; `open_map_setup(map)`; then until tag `END`: tests in the order 2, 1 (`read_cubes`), 4 (`parse_lights`), 5, 6 (`load_camera_nodes`), 7 (`read_cube_extras`); `close` | none (the parsers' own) | – | none | the map of C3; the second argument is not read (dropped) | – | a tag the loop does not know never ends the loop (the ROM's files have none) |
| C2 | `_1` (4b-1 `free_world`, `func_800EA0A8`) | r `core.map` | the free list (§2.1), in order | none | – | none | – | `D_80132DC0` | the five empty callees (§2.1) |
| C3 | `_2` (4b-1 `init_world`, `func_800EA0CC`: `setup_mode` 0) | w `core.previous_map` (from `core.map`), `core.state` (`LOADING`), `core.map`, `core.map_record`, `core.entrance` (low halfword), in this order; r `core.entrance` for the cameras | `map_record(map)` between the stores; the init list (§2.2), C1 at its place unless `setup_mode` is `SKIP_SETUP` | none | – | **`entrance` keeps 16 bits; the cameras get the stored halfword** | `map`: a `MapId` (4b-1); `entrance` any `int`; `setup_mode` any `int`, the game passes 0 | `D_80132DC0` | – |
| C4 | `_3` (4b-1 `set_world_state`, `func_800EA148`; C2's second call) | r `core.state` (as the old state, read at each call); w `core.state` last | `wait_for_graphics`; `world_state_changed(old, next)` (camera); `unused_source_hook(old, next)` (sfx); `theme_state_changed(old, next)` (music); `environment_state_changed(next)` (the root); `set_update_state(old, next)` (particles) | none | – | **`next` stored as its low halfword** | `next`: 4b-1's `WorldState` (narrowed to the halfword, Q-4b1-6) | – | the arguments of `wait_for_graphics` (K&R; not read) |

**Exceptions.** O6, O7: none (C3's stores come before every call but the
pure lookup `map_record`, which cannot stop). O9: none.

**[D] forms.** C1's second argument is never read; C4 passes two
arguments to `wait_for_graphics`, which takes none (both dropped).

**G rows.**

- **G-L7-1.** C1 when the cache gives no set-up stream for the map: the
  original reads through null. Panic "lifecycle: map {map} has no set-up
  stream" (DEVIATIONS row; unreachable for the maps the game warps to,
  unknown for others: the map comes from the warp requests, 4b-1).

### 2.1 The free list (C2), in order

Out of the list, with nothing to call: `func_800D8800`,
`func_800C6A60`, `func_800EBC04` (empty bodies), `func_800BFCB4`
(`none::matching_artifact`), `func_80100610` (D-20,
`none::replaced_by_std`). The spec lets them run (`allow`).

| # | Original | Module | Called as (owner's name; R-up where none exists) |
|---|---|---|---|
| 1 | `_gccollectDll_entrypoint_5` | `collectibles::map_setup` | `CollectiblesWorld::free_map_collectibles` (R-up, Q-4dL7-3) |
| 2 | `func_800EA148(3)` | the root | `ManagerWorld::set_world_state(WorldState::LOADING)` (runs C4) |
| 3 | `func_800C00E0` | `subsystems::dialog` | `DialogWorld` (4b g4's name) |
| 4 | `_sufade_entrypoint_2` | `bt_render::effects::screen_flash` | the port's free (R-lower) |
| 5 | `_subaddierouteDll_entrypoint_0` | `actors::framework::kit::route` | `FrameworkWorld` (4a g3's `free`) |
| 6 | `func_800C7500` | the root | `ManagerWorld::leave_environment_markers` |
| 7 | `func_800D743C` | `subsystems::paths` | `PathWorld::free_path_followers` |
| 8 | `func_800A5CC4` | `actors::framework` | `FrameworkWorld` (R-up) |
| 9 | `func_800D8898` | `subsystems::physics` | `PhysicsWorld::free_carry` |
| 10 | `_glcutDll_entrypoint_5` | `subsystems::cutscene::director` | `CutsceneWorld::begin_cutscene_play` (interface §5.2's `cutscene_step_3`, renamed by L2: Q-4dL2-6, P2-106) |
| 11 | `func_800F732C` | `actors::player::party` | `PartyWorld::remove_all_players` |
| 12 | `func_800B5E04` | `bt_render::sprite::print_queue` | `free` |
| 13 | `func_800FA660` | `subsystems::ui` | `UiWorld::free_counter_slots` |
| 14 | `_chbounce_entrypoint_1` | `subsystems::physics::bounce` | `PhysicsWorld::free_bounce` (§5.2) |
| 15 | `func_800E1748` | `subsystems::camera` | `CameraWorld` (4b g3's name) |
| 16 | `func_800A5630` | `subsystems::camera` | `CameraWorld::free_node_database` |
| 17 | `func_800B5AD4` | `bt_render::particles::shared_emitters` | `group_init` |
| 18 | `func_800B5824` | the same | `release_all_in_use` |
| 19 | `func_800B5054` | `bt_render::particles::manager` | `free_all` |
| 20 | `func_800B7CC4` | `bt_render::particles::weather` | `free` |
| 21 | `_gcgoto_entrypoint_12` | `world::transit::goto` | `TransitWorld::init_warps` (§5.2) |
| 22 | `func_800BD5DC` | `world::spatial` | `GridWorld::free_cube_grid` |
| 23 | `func_800CB9AC` | `world::spatial` | the root's item (`ZoneBounds::end_map`, empty) through `ZoneWorld` |
| 24 | `func_800C5770` | `world::scene` | `SceneWorld::free_map_tint` |
| 25 | `func_800BF420` | `world::scene` | `SceneWorld::free_map_model` |
| 26 | `func_800C90D0` | `bt_render::lighting::map_lights` | `free_light_list` |
| 27 | `func_800BFF28` | `world::scene` | `SceneWorld::free_sky` |
| 28 | `_idworldmake_entrypoint_3` | `world::mesh_fx::registry` | `MeshFxWorld::free_map_mesh_effects` (§5.2) |
| 29 | `func_80100B4C` | `bt_render::model::vertex_instances` | `free_all` |
| 30 | `_sulights_entrypoint_8` | `bt_render::lighting::animator` | the port's free |
| 31 | `func_800C7A60` | `bt_core::math::spline_path` | `library_free` |
| 32 | `func_800AB9D0` | `world::spatial` | – (4b-1: replaced by `Vec`, nothing to call) |
| 33 | `func_800FFDBC` | `actors::framework::manager` | `release_all_resources` |
| 34 | `func_8010D89C` | `bt_audio::sfx::channel_pool` | `free_all` |
| 35 | `func_800E4CE8` | `bt_assets::cache::stream` | `free_all` |
| 36 | `func_800E9774` | `actors::framework` | `FrameworkWorld` (4a g2's name for the props' free) |
| 37 | `func_800D2E4C` | `world::spatial` | `GridWorld::free_layer_counts` |
| 38 | `_gldialog_entrypoint_3` | `bt_assets::text::dialog` | the port's `on_world_free` |
| 39 | `func_800FF038(core.map)` | `bt_audio::music::level_theme` | `end_level_theme(map)` |
| 40 | `func_800DBB24` | `bt_render::model::anim_textures` | `free_pool` |
| 41 | `func_800E8B04` | `bt_render::sprite::frame_animator` | `free` |
| 42 | `func_800D2970` | `bt_render::effects::fog` | `reset` |
| 43 | `func_800E86DC` | `bt_render::occlusion` | `release_all` |
| 44 | `func_800BC8A0` | `bt_render::effects::mirror` | `release` |

### 2.2 The init list (C3), in order

Out of the list: `func_800D8800` (empty), `func_8010052C` (empty,
`replaced_by_std`), `func_800BFCBC` (`matching_artifact`),
`func_800AB980` (4b-1: `Vec::new`, nothing to call).

| # | Original | Module | Called as |
|---|---|---|---|
| 1 | `func_800A9EC0(map)` | `bt_assets::cache::budget` | `select_for_map` |
| 2 | `func_800BC690` | `bt_render::effects::mirror` | `set_up` |
| 3 | `func_800E829C` | `bt_render::occlusion` | `reset_views` |
| 4 | `func_800E8A60` | `bt_render::sprite::frame_animator` | `initialise` |
| 5, 6 | `func_800EA334(1)`, `func_800EA34C(1)` | the root | `ManagerWorld::set_update_enabled(1)`, `set_draw_enabled(1)` |
| 7 | `func_800D9FFC` | `subsystems::progress` | `ProgressWorld` (4b g4's `clear_reset_flags`) |
| 8 | `func_800A5320` | `bt_render::camera::screen_edges` | `ScreenEdgeDirections::compute(side_factor)`, stored through `EngineWorld::screen_edges_mut` (Q-4dL7-4, P4-01) |
| 9 | `func_800D298C` | `bt_render::effects::fog` | `load_map` |
| 10 | `func_800A5AB0` | `subsystems::camera` | `CameraWorld::select_map_camera_settings` |
| 11 | `func_80100B3C` | `bt_render::model::vertex_instances` | `reset_anim_id` |
| 12 | `func_800C6A68` | `subsystems::collision` | `CollisionWorld` (R-up: the providers' reset) |
| 13 | `_idworldmake_entrypoint_4` | `world::mesh_fx::registry` | `MeshFxWorld::init_map_mesh_effects` (§5.2) |
| 14 | `func_800C90AC` | `bt_render::lighting::map_lights` | `create_light_list` |
| 15 | `func_800BF444` | `world::spatial` | `GeometryWorld::register_map_collision` |
| 16 | `_gcwater_entrypoint_0` | `world::spatial::water` (L7) | `GeometryWorld::mark_water_map` (`cube_grid.md`) |
| 17 | `func_800C5778` | `world::scene` | `SceneWorld::reset_map_tint` |
| 18 | `_gldialog_entrypoint_2` | `bt_assets::text::dialog` | the port's `reset` |
| 19 | `func_800D8870` | `subsystems::physics` | `PhysicsWorld::init_carry` |
| 20 | `func_800A5C04` | `actors::framework` | `FrameworkWorld` (R-up) |
| 21 | `func_800EBB94` | `actors::framework::markers` | `free_all` |
| 22 | `func_800E9728` | `actors::framework` | `FrameworkWorld` (4a g2's props' init) |
| 23 | `_gcgoto_entrypoint_13` | `world::transit::goto` | `TransitWorld::clear_warp_lock` (§5.2) |
| 24 | `func_800C7A58` | `bt_core::math::spline_path` | `library_init` |
| 25 | `func_800A55E0` | `subsystems::camera` | `CameraWorld::create_node_database` |
| 26 to 29 | `func_800B5028`, `func_800B5884`, `func_800B5B04`, `func_800B7D14` | `bt_render::particles` | `create_list`, `clear_in_use_flags`, `group_free`, `forget_handles` |
| 30 | `func_800BFF4C` | `world::scene` | `SceneWorld::load_sky` |
| 31 | `func_800CB988` | `world::spatial` | `ZoneWorld::reset_zone_bounds` |
| 32 | `func_800BD570` | `world::spatial` | `GridWorld::init_cube_grid` |
| 33 | `func_800FA010` | `subsystems::ui` | `UiWorld::reset_counter_slots` |
| 34 | `gsworldDll_entrypoint_0(map)` | this unit | C1, unless `setup_mode == SKIP_SETUP` |
| 35 | `func_800BF68C` | `world::scene` | `SceneWorld::finish_map_model_load` |
| 36 | `func_800D2CD0` | `world::spatial` | `GridWorld::count_layer_nodes` |
| 37 | `func_800D5250` | `subsystems::dialog` | `DialogWorld` (4b g4's `reset_line`) |
| 38 | `func_800C00BC` | `subsystems::dialog` | `DialogWorld::init_dialog` |
| 39 | `func_800DA048` | `subsystems::progress` | `ProgressWorld` (4b g4's `clear_global`) |
| 40 | `_glintrosyncDll_entrypoint_6(map)` | `subsystems::cutscene::intro_sync` | `CutsceneWorld::set_intro_speed_for(map)` (§5.2) |
| 41 | `func_800D7418` | `subsystems::paths` | `PathWorld::init_path_followers` |
| 42 | `_glhittableDll_entrypoint_0` | `subsystems::combat::hit_table` | `CombatWorld::init_hit_table` (§5.2) |
| 43 | `func_8010D790` | `bt_audio::sfx::channel_pool` | `reset` |
| 44 | `func_800A5C28` | `actors::framework` | `FrameworkWorld` (R-up: the map's start set-up) |
| 45 | `_gcstatusDll_entrypoint_11`, then `func_800F73C4(count)` | `session::multiplayer`, `actors::player::party` | `SessionWorld::player_count`, `PartyWorld::init_players(count)` |
| 46 | `func_800E1788` | `subsystems::camera` | `CameraWorld` (4b g3's `init_shakes`) |
| 47 | `func_800FE740` | `bt_audio::music::level_theme` | `init_level_theme` |
| 48 | `func_800C73A4` | the root | `ManagerWorld::load_environment_markers` |
| 49 | `_chbounce_entrypoint_0` | `subsystems::physics::bounce` | `PhysicsWorld::init_bounce` (§5.2) |
| 50 | `func_800A5124(core.entrance)` | `subsystems::camera` | `CameraWorld::start_cameras(entrance)` |
| 51 | `func_800B5DFC` | `bt_render::sprite::print_queue` | `update` |
| 52 | `func_800A5C94` | `actors::framework` | `FrameworkWorld::spawn_after_load` |
| 53 | `_glcutDll_entrypoint_4` | `subsystems::cutscene::director` | `CutsceneWorld::clean_up_cutscene` (§5.2's `cutscene_step_6`, renamed by L2: Q-4dL2-6, P2-106) |

## 3. State (ids T)

None of its own. It writes `WorldManager::core` (`D_80132DC0`) through
`ManagerState` (R-leaf: the root's state).

## 4. Types (ids T)

```rust
/// T1 [fixed]. The tags of the set-up stream that C1 tests (O2: ROM data
/// read byte by byte; the reader takes the byte). Names (P).
pub mod setup_tag {
    pub const END: u8 = 0;
    pub const CUBES: u8 = 1;
    /// Consumed and skipped, no data follows (P).
    pub const SKIPPED_2: u8 = 2;
    pub const LIGHTS: u8 = 4;
    /// Consumed and skipped, no data follows (P).
    pub const SKIPPED_5: u8 = 5;
    pub const CAMERA_NODES: u8 = 6;
    pub const CUBE_EXTRAS: u8 = 7;
}

/// T2 [fixed]. The `setup_mode` that leaves the set-up file unread.
pub const SKIP_SETUP: i32 = 0xF;

/// T3 [preferred]. The bound of the lifecycle's functions: every trait its
/// lists reach (a bound alias with a blanket impl; not a service trait).
pub trait LifecycleWorld: ManagerState + ManagerWorld + SceneWorld + GridWorld
    + ZoneWorld + GeometryWorld + PlatformWorld + ModelWorld + CameraWorld
    + CutsceneWorld + TransitWorld + PhysicsWorld + CombatWorld + MeshFxWorld
    + ProgressWorld + DialogWorld + UiWorld + PathWorld + PartyWorld
    + SessionWorld + CollectiblesWorld + FrameworkWorld + CollisionWorld
    + EngineWorld {}
```

`SKIPPED_2` and `SKIPPED_5` break R-5.1's spirit only as long as the
tags' meaning is unknown (Q-4dL7-5). Catalogue: none (no original data).

## 5. Functions (ids F)

| Id | Original(s) | Rust item | Kind | Contract | fixed/preferred |
|---|---|---|---|---|---|
| F1 | `gsworldDll_entrypoint_0` | `load_map_setup<W: LifecycleWorld>(world, map: MapId)` | ported [D: second argument dropped] | C1 | fixed |
| F2 | `_1` | `free_map_subsystems<W: LifecycleWorld>(world)`; `ManagerWorld::free_map_subsystems` (4b-1) | ported | C2 | fixed |
| F3 | `_2` | `init_map_subsystems<W: LifecycleWorld>(world, map: MapId, entrance: i32, setup_mode: i32)`; `ManagerWorld::init_map_subsystems` (4b-1) | ported | C3 | fixed |
| F4 | `_3` | `apply_world_state<W: LifecycleWorld>(world, next: WorldState)`; `ManagerWorld::apply_world_state` (4b-1) | ported [D] | C4 | fixed |

Every function of the mapping once: 4 ported. `_4` and
`func_8080054C` are `none::matching_artifact` (not this unit's; see
Q-4dL7-2).

## 6. The cut (the group's units)

| Unit (plan) | Modules | Functions | Lines of C | State |
|---|---|---|---|---|
| `lifecycle.md` | `world::manager::lifecycle` | 4 | 154 | written |
| `map_table.md` | `world::manager::map_table`, `::map_load` | 5 + 2 | 69 | written |
| `level.md` | `world::manager::level` | 8 | 118 | written |
| `map_state_store.md` | `world::manager::map_state_store` | 5 | 77 | written |
| `map_model.md` | `world::scene::map_model` | 12 | 389 | written |
| `scene_map_sections.md` | `world::scene::map_sections` | 32 | 629 | written |
| `spatial_map_sections.md` | `world::spatial::map_sections` | 10 | 259 | written |
| `sky.md` | `world::scene::sky` | 5 | 145 | written |
| `lens_flare.md` | `world::scene::lens_flare` | 5 | 153 | written |
| `props.md` | `world::scene::props` | 6 | 126 | written |
| `cube_grid.md` | `world::spatial::cube_grid`, `::water` | 12 + 1 | 254 | written |
| `prop_search.md` | `world::spatial::prop_search` | 24 | 417 | written |
| `zone_bounds.md` | `world::spatial::zone_bounds` | 32 | 564 | written |

163 functions (the lines are the mapping's function lines; 5,179 is the
TU parts' total with data and headers). The two parts of `gc/mapsects.c`
are planned under their own roots, as the brief asks; the record of a
section and the manager's bytes are declared once, by
`scene_map_sections.md` (T in that plan), and the spatial part reads
them through `SceneState`. Small TU parts go with the unit whose root
and callers they share: `map_load` with `map_table` (one TU), `water`
with `cube_grid` (a step of the same set-up).

## 7. Idioms

- F2 and F3 are flat lists in the original's order, one call per line,
  each with a line comment naming the original (the list is the
  documentation; ARCHITECTURE §4.19). No table of function pointers, no
  loop over steps (§10).
- F1 is a `loop` over `Reader::next_tag_is` in the original's order of
  tests (each test may consume the tag; the order decides which test
  sees it).
- F4 reads the old state once per call (each callee may change the
  world; the original reads `*cur_map` again for each call): read it
  before each call.

## 8. Names (ids N)

N1 `load_map_setup`, `free_map_subsystems`, `init_map_subsystems`,
`apply_world_state` (the last three are 4b-1's). N2 `setup_tag::*`
(P). The callees' names are their owners' (interface §5.5); where a
callee has no name yet, R-up gives it under the callee module's trait,
and the porter takes the owner's name once it exists.

## 9. For the specification and the adapter

- One spec per function, `overlay = "gsworldDll"`. Every callee of the
  lists is a stub (each crosses an interface: R-7.4), with its arguments;
  the log is the contract. The five empty callees and the two artifacts
  run (`allow`). C2's stub of `func_800EA148` is a stub too (it re-enters
  C4, which has its own test).
- C1: `_gsmaker_entrypoint_16` cannot be a plain stub (its answer depends
  on the call): C1's test runs the reader for real against a set-up
  asset (I9, `form = "inflated"`, `select` the set-up assets) with the
  four parsers (`func_800BDC68`, `func_800C90F4`, `_cadbio_entrypoint_0`,
  `func_800BDC90`) as stubs that log the stream's position. If the
  runner cannot hand the stream object to a stub, C1 is tested through
  C3 with `setup_mode` 0 (VERIFICATION §3, I17).
- State: `D_80132DC0` as a block (`WorldCore`).

## 10. Considered and rejected

- **A step enum and one up-call (`run_map_step(MapStep)`, as 4c's
  R-lifecycle):** one bound instead of 24 traits, one stub per step. The
  interface plan already fixes trait methods for the eight 4d callees
  (§5.2) and R-up for the others; a second form for the rest would mix
  two conventions in one list. Kept as Q-4dL7-1.
- **Dropping the empty callees from the port but keeping a call:** an
  empty owner item would be a call that does nothing; left out instead.

## 11. Open questions (group-wide first)

- **Q-4dL7-1 (the lists' form).** Options: (a) each callee through its
  module's service trait, bound alias `LifecycleWorld` (planned); (b) a
  `MapStep` enum with one `ManagerWorld::run_map_step`, the concrete
  `World` forwarding (4c's R-lifecycle). Recommendation (a), as the
  interface plan's §5.2 already names eight of the calls as trait
  methods.
  **Answered (2026-11-18, P2-136):** (a): each callee through its module's trait, with the bound alias `LifecycleWorld`.
- **Q-4dL7-2 (against 4b-1: `check_world`).** 4b-1's `ManagerWorld`
  declares `check_world` as the leaf's method for `_gsworldDll_entrypoint_4`,
  which the mapping gives to `none::matching_artifact` (a stripped
  assertion: a volatile read, an empty call). Recommendation: 4b-1 drops
  the method; its F9 `check_world` does nothing and says why.
  **Answered (2026-11-18, P2-30):** `check_world` is dropped from `ManagerWorld` (applied to 4b-1 by part A).
- **Q-4dL7-3 (R-up names for 4a to 4c callees).** About fifteen callees
  of the lists have no Rust name in the plans read (§2.1, §2.2 "R-up").
  Recommendation: the porter takes the owner's item once it exists;
  until then the names in the declarations are placeholders of the
  stand-ins.
  **Answered (2026-11-18, P4-16):** the coordinator collects the R-up names in one list for the owners; the porter takes the owner's name once it exists.
- **Q-4dL7-4 (`func_800A5320`, the screen edges).** The port's
  `ScreenEdgeDirections::compute(side_factor)` returns the five
  directions that the original stores into its globals, from the ROM
  float `D_801255C0`. The lifecycle needs a place for them: an
  `EngineWorld` accessor to the stored `ScreenEdgeDirections` and the
  factor (R-lower form 1). Demand on the owner of `EngineWorld` (4a).
  Proposed: `EngineWorld::screen_edges_mut()` and `screen_edge_factor()`.
  **Answered (2026-11-18, P4-01):** the `EngineWorld` accessors for the screen-edge directions, applied to the 4a plans by part A.
- **Q-4dL7-5 (set-up tags 2 and 5).** Consumed without data. Names wait
  for whoever plans the set-up file's writer side (none in the game).
  `SKIPPED_2`, `SKIPPED_5`.
  **Answered (2026-11-18, P2-137):** accepted as (P), named by behaviour until an owner names them.
- **Q-4dL7-6 (against 4b-1: `MapSetupRef`).** 4b-1's provisional
  `MapSetupRef` is `&mut bt_assets::level::stream::Reader` (the
  interface plan uses it for `load_camera_nodes`). Demand on 4b-1:
  `read_cubes`, `read_cube_extras`, `read_cube_section`,
  `read_cube_extra_section` take `&mut Reader`; `MapSetupRef` goes.
  **Answered (2026-11-18, P4-04):** applied to 4b-1's plan by part A (`MapSetupRef` as `&mut Reader`).
- **Q-4dL7-7 (against 4b-1: the leaves' state fields).** Demands on
  4b-1 (R-field): `MapModel` +0x68..+0x83 becomes the field
  `sections: MapSections` (replacing `sections_enabled` and
  `unknown_78`; `scene_map_sections.md`); `MapModelRow::unknown_0c`
  becomes `second_vertex_set: [u8; 2]` (`map_model.md`); `Scene` gains
  `sky_table: SkyTable` (`sky.md`) and `flare_table: FlareTable`
  (`lens_flare.md`); `WorldManager` gains `map_states: MapStateStore`
  (`map_state_store.md`). The prop search and the water need no field
  (Q-4dL7-55 withdraws the earlier `Spatial.search` demand).
  **Answered (2026-11-18, P4-04):** the leaves' state fields are applied to 4b-1's plan by part A.
- **Q-4dL7-8 (against 4b-1: methods).** Demands: `SceneWorld::map_cube_size()`
  (mapDll ep5, which the cube grid calls; no argument, Q-4dL7-50),
  `GeometryWorld::mark_water_map`,
  the prop search methods of 4b §5.2.1 that 4b-1 did not compile
  (`prop_search.md` lists them; Q-4dL7-56), no `ZoneWorld` additions
  (`zone_bounds.md` uses 4b-1's six names; its demands are on
  `ZoneBounds` and `ZoneVolume`, Q-4dL7-58, Q-4dL7-59),
  `ManagerWorld::map_known(map)` (sectionDll ep5).
  **Answered (2026-11-18, P4-04):** the methods are applied to 4b-1's plan by part A (`SceneWorld::map_cube_size()` without an argument).
- **Q-4dL7-9 (the block `D_80127194`).** Shared with L8's warp lock
  (+0x42C) and L2's intro clock (+0x43C): the interface plan's row 12
  makes each part a field of its leaf. The map state store's part is
  +0x000..+0x42B (`map_state_store.md`). The adapters map the parts
  from the one global.
  **Answered (2026-11-18, P2-138):** accepted: the shared block's parts are fields per leaf.
- **Q-4dL7-10 (4a g2's `map_record` and `map_level` as `i32`).** 4a g2's
  `world.rs` declares them with `i32`; 4b-1's typed forms are the root's
  and win. Recommendation: 4a g2 takes `MapId`, `Option<MapRecordRef>`
  and `LevelId`.
  **Answered (2026-11-18, P2-13):** 4b-1's typed forms win; 4a g2 takes `MapId`, `Option<MapRecordRef>` and `LevelId` (applied by part A).
- **Q-4dL7-11 (unknown maps).** Several L7 functions read garbage or
  through null for a map without a row (sectionDll ep2 to ep4, mapDll
  ep3 and ep6, skyDll's lookup). Each is a G row of its plan, with a
  panic where the original reads through null or beside a table, and the
  original's defined result where it has one. Reachability: the maps
  come from warp requests and ROM data; unknown.
  **Answered (2026-11-18, P1-22):** panics with unique messages and DEVIATIONS rows, glitch candidates; the domain is unsettled: 9 maps with a set-up asset have no row (0xA0, 0xE8, 0xF0, 0xF2, 0xF3, 0xF5, 0x149, 0x175, 0x184), and 20 warp sites pass a non-literal map (the case checks).
- **Q-4dL7-12 (the progress flag 0x647).** `change_map` (4b-1) asks for
  map 0's record when the flag is set; no setter of 0x647 was found in
  the C (it may be set through a data-driven path). With it, `map_level`
  reads through null (`map_table.md` G row).
  **Answered (2026-11-18, P1-22):** panic with a DEVIATIONS row, a glitch candidate; the domain is unsettled: no setter of 0x647 is in the C, and the data-driven flag setters and saves are not walked (the case checks).

## 12. Checks

- [x] Every function of the mapping once (4).
- [x] No body, no formula, no quoted C, no data values.
- [x] O6/O7: none; O9: none; O5: `setup_mode`'s and `next`'s sources named.
- [x] Declarations compile (`src/lifecycle.rs`, `cargo check`).
- [ ] Not checked: the exact names of the R-up callees (Q-4dL7-3).
