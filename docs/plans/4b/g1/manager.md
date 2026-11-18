# Plan: `bt_game_core::world::manager` (from `core2/1EC3810.c`, `core2/1E80A70.c`, `core2/1EA0AA0.c`; decomp `dd255b2`)

> **PROGRESS NOTE (group 4b-1, the world; a resumed run starts here)**
>
> - **State (2026-11-16):** all nine unit plans written; the declarations of
>   all nine compile in `workers/p4b/g1` (`cargo check` clean against the
>   snapshot `af49620`). Nothing of the group's scope is left out.
> - **Answers applied (2026-11-18):** P4-04 (the leaves' fields and
>   methods: `WorldManager::map_states`, `Scene::sky_table`, `flare_table`,
>   `MapModel::sections`, `second_vertex_set`, `Transit`'s five tables,
>   `Triggers::zone_tables`, `set_level_from_map`, `map_known`,
>   `map_cube_size`, `mark_water_map`, `GridWorld`'s prop search,
>   `MapZoneWorld`, `&mut Reader`, `code_chamber_hit(hit)`, `ZoneVolume`'s
>   bits 31..20, `volume_span`'s aliases), P2-29 and P2-81 (`SurfaceFlags`'
>   names, `CollisionTriangle::current_id`), P2-30, P2-31, P2-32, P2-33,
>   P2-34, P2-36 (`send_message_around`), P2-102, P2-113, P2-25
>   (`&mut Vec3` centres), P1-05 (`MapOptions`' bits), P3-05 (Q-4b1-9).
>   The leaves' types are stand-ins in `standins.rs` until their owners
>   port them. Round 2 (2026-11-18): `MapOptions` gets T2's
>   `SHORT_FUSE`, `MINIGAME`, `PLAYERS_HIT_PLAYERS` (P1-05); bit 5 is
>   L7's `SPLIT_SCREEN` (T2's `VERSUS` dropped: APPLY_DECISIONS #26);
>   `send_message_around` is `GridWorld`'s (the split `SpatialWorld`);
>   `draw_model`'s `offset` holds (APPLY_DECISIONS #14). Open: bit 5's
>   name; the names marked (P) wait for P4-16's list. `cargo check` clean
>   (g1, and g2's copy of the units).
> - **The cut (the units, their plans and scratch files):**
>
>   | Unit (plan) | Module | Functions | Lines of C | Scratch file |
>   |---|---|---|---|---|
>   | `manager.md` (this plan) | `world::manager` | 32 | 345 | `manager.rs` |
>   | `scene_map.md` | `world::scene`: the map's models, the tint | 43 | 452 | `scene_map.rs` |
>   | `scene_draw.md` | `world::scene`: the draw pass, draw lists, culling, prop draws, sky | 24 | 407 | `scene_draw.rs` |
>   | `spatial_grid.md` | `world::spatial`: the cube grid, layer counts, nearest-prop search | 39 | 500 | `spatial_grid.rs` |
>   | `spatial_collision_list.md` | `world::spatial`: the queries against a collision list | 24 | 1,110 | `spatial_collision_list.rs` |
>   | `spatial_map.md` | `world::spatial`: the map's queries, the world-bounds check | 18 | 365 | `spatial_map.rs` |
>   | `spatial_zones.md` | `world::spatial`: the zone bounds | 40 | 544 | `spatial_zones.rs` |
>   | `transit.md` | `world::transit` | 26 | 252 | `transit.rs` |
>   | `triggers.md` | `world::triggers` | 10 | 149 | `triggers.rs` |
>   | | **all** | **256** | **4,124** | |
>
>   The mapping gives the group 256 functions (the brief's 245 is the count
>   of `shared_4b.py`, whose pattern misses eleven K&R definitions: seven
>   of `world::transit`, two of `world::triggers`, two of `world::spatial`);
>   the lines are the functions' own, without the TUs' heads.
> - **Read in full:** both briefs and the planner brief; the 4b interface
>   plan; stage F's record; `QUESTIONS_W4_W5.md`; the mapping entries of
>   all 18 TU parts (`summary`, `rust_notes`, `open_questions`; none has an
>   `asm_review`; `evidence` not read); the C of all 256 functions with
>   the TUs' heads (`1E96E60`, `1E97EF0`, `1E83B90`, `1EA5180`, `1E995C0`
>   whole; the other thirteen by function); `gs/worldDll.c` whole;
>   PORTING_GUIDE §3, §6 to §8; VERIFICATION §3 and §4; REVIEW_CRITERIA §4
>   and §5; ARCHITECTURE §4.3 to §4.6, §4.19, §4.20, §5 and the decision
>   log; 4a's interface plan §5, §8, §13 to §15; 4c's §5.2.2 and §5.2.3;
>   4d's §3, §5.1, §5.2.3 to §5.2.4, §5.5 and its declarations of the
>   world's traits; 5-0's §5.1 and §5.3; 4a group 2's `props.md` §3 to §5;
>   4a group 3's `damage_targets.md` §0; the scratch files `types.rs`,
>   `state.rs`, `traits.rs`, `pattern.rs` of `workers/p4b/scratch`, 4a
>   group 1's `world.rs` and group 2's `props.rs`.
> - **Read by grep only:** the other 4a, 4c-3, 5a-1 and 5b-1 group plans
>   (for the group's 256 function names: `scripts/named.py`), the rest of
>   the 4c, 4d and 5-0 interface plans, RULES, `mapping/types.toml`.
> - **Not read:** the bodies of the leaves (`gc/mapDll`, `gc/mapsects`,
>   `gc/cubeDll`, `gc/boundDll`, `gc/skyDll`, `gc/goto`) beyond their
>   entry points' heads and the lines cited in the plans; the callers in
>   wave 5 beyond their counts (`scripts/callers.py`).
> - **Scripts** (`workers/p4b/g1/scripts`): `dump.py` (the group's
>   functions per TU, `out/c_*.txt`, `out/fnlist.txt`), `callers.py
>   table|who|out` (who calls the group's functions, what they call),
>   `named.py` (where other plans name them), `alias.py` (the port's item
>   for an original), `mkiface.py` (the stand-ins of the interface plan),
>   `assemble.py` (writes these plans from `scripts/plans/*.md` and the
>   scratch files: **edit there, not here**).

## 0. For the whole group (read with every plan of group 4b-1)

### 0.1 Conventions of the nine plans

- **Declarations.** §4 and §5 of each plan are the unit's scratch file,
  as compiled. An item's doc comment carries its id, `[fixed]` or
  `[preferred]`, the original(s) and the one-line contract. `H` ids are
  private helpers. "4b" after `fixed` means the 4b interface plan fixes it.
- **Stand-ins.** `workers/p4b/g1/src/standins.rs` and `src/iface/` hold
  what other plans declare. A method marked NEW there is added by this
  group by R-up; the trait it is shown in is its home. Group 1 never
  declares those traits.
- **Contract tables.** Columns as the planner brief's §4.2. "–" means
  none, checked. "list" is the display list. Callers are counted by
  `callers.py` (function-level, whole decompilation).
- **Wrappers of a leaf.** Where a root function only hands its block to
  an entry point of a leaf (4d), it is ported as a function of one
  up-call (the leaf's method of the root's service trait, named here by
  R-up), so that 4b's oracle tests it now; 4d's leaf function is what the
  concrete `World` forwards the method to.
- **State of another module** is reached by a method documented "state,
  not a call" (4b §5.1), which the adapter fills and does not log.
- **Defragmentation, heap handles, overlay tidy** (`defrag`, `func_80081724`,
  `func_800A71E0`'s loop, the `*_defrag` functions): dropped (D-20,
  R-3.6); each plan lists its functions.

### 0.2 What the group finds against other plans (cross-plan items)

| Plan | Finding | In |
|---|---|---|
| 4b §3.4, S3 | `Spatial` is generic (`Spatial<W>`, `SpatialState: Sized`, `GridWorld: Sized`): the nearest-prop search holds a filter of the game | `spatial_grid.md` T9 |
| 4b S5 | `Triggers::kinds_present` is `bt_core::collections::BitFieldBuffer` (ported), not `[u8; 8]` | `triggers.md` |
| 4b S4 | `Transit::return_points` is `[ReturnPoint; 4]` with a separate wrapping count, not a `Vec` | `transit.md` |
| 4b T5, T31, T32 | the placeholders are named (`entrance`, `previous_map`; `keep_level`, `queued_mode`, …) | this plan, T5 to T9 |
| 4b §3.3 | `WorldBoundsCheck::active` is named `outside` | `spatial_map.md` |
| 4c group 3 | the return-point methods take and give `ReturnPoint`; `return_to_map` is `TransitWorld`'s (its Q-4c3-3, option (a)) | `transit.md` |
| 4a group 2 | `NodeProp::reserved` has a reader; `NodeLinks` bit 7 and `NodeKind` 3, 4, 5 are named | Q-4b1-12 |
| 4d | three signatures of `MeshFxWorld`, one of `TransitWorld` | Q-4b1-7, Q-4b1-12 |
| 4d §5.2.4 | the nine callees of the world's roots that no plan had named are named: `set_update_enabled`; `map_layer_model`, `set_map_part`, `set_sky_part`; `pop_return_point`, `request_warp`, `set_listed_warp_transition`, `set_keep_level`, `warp_pending` | the units' traits |
| 4a group 1 | `draw_model`'s position and rotation are optional | Q-4b1-19 (`scene_map.md`) |
| 4b §5.2.2 | the names 4b leaves to group 1: `ModelWorld::asset_for_draw`, `release_deferred_assets`, `collect_unused_assets` (`func_800BFC34`, `func_800D58CC`, `func_800D6E54`); `ModelRenderWorld::set_mesh_group_vertices`, `set_mesh_group_other_vertices` (`_glid_entrypoint_5`, `_6`); `ScreenEffectWorld` with nine methods; `ViewWorld` with ten more | `standins.rs` |
| 5a-1, 5b-1 | `func_800EB860` / `func_800EB874` and `func_8009EC88` | Q-4b1-14 |

### 0.3 Open questions of the group (ids Q-4b1-…)

Written once, here; the unit plans refer to the ids.

- **Q-4b1-1 (against 4b T32). `WarpRequest::pending` is a kind, not a
  flag.** `func_800A7B18` stores the low byte of its argument; the callers
  pass 1 and 3, the game's update switches on 1, 2 and 3. Blocks: T7, T8.
  Options: (a) `kind: WarpKind` (a newtype, O2) with `is_pending()`; (b)
  `pending: u8`. Recommended and assumed: (a).
- **Q-4b1-2 (against 4b §3.2). Who owns the map's "last hit model"**
  (`D_801285B0` +0x1B0). Only `world::spatial`'s map queries and the
  sections' queries write it; the collision's owner query reads it. 4b
  puts it into `Scene`. Options: (a) as 4b: `MapModel::last_hit_model`,
  reached from `world::spatial` by two state methods of `SceneWorld`; (b)
  a field of `Spatial::last_hit` (no other module's state is written).
  Recommended: (b). Assumed: (a).
- **Q-4b1-3 (against 4a's R-lower). A driver's step into a lower module
  of form 1.** The world's update and the map's unload call the pose
  cache (`func_8008B850`, `func_8008B768`), whose port needs the cache
  and the pose buffers, two state objects of the world. Planned: two step
  methods of `EngineWorld` (`age_pose_buffers`, `release_pose_buffers`);
  the frame throttle and the frame pacing are called directly through
  new accessors. Options: (a) so; (b) a service trait for
  `bt_render::animation`. Recommended and assumed: (a).
- **Q-4b1-4. The environment markers' table `D_8011A8A0` is not defined
  in the C.** 4b's R-hook asks for an enum and a conversion "taken from
  the C that defines the table"; this table and the byte `D_8011A904`
  are in the build's data only. Planned: `environment_hooks(entry)` is
  code, written from the functions the table's entries name (symbols, not
  values); the five node ids and the byte's first value are ROM content,
  loaded (R-1.10). Options: (a) so; (b) the hooks' assignment loaded too
  (a table of hook numbers that the loader derives from the entries'
  addresses). Recommended and assumed: (a).
- **Q-4b1-5 (against 4b §5.4). Results returned although a conversion
  that can stop lies between their stores.** `func_800BD708`
  (`cube_range`) stores the low corner of an axis before it converts the
  high one, into the caller's arrays; `func_800AAAE0`
  (`last_hit_colours`) stores each byte after its own conversion. The
  oracle compares the caller's arrays at a stop. Options: (a)
  out-parameters (O6, D9) and stopping inputs (O9); (b) by value, the
  specification kept away from the stop. Recommended: (a) for
  `cube_range` (as `clamped_coordinates`, `spatial_grid.md` X1, where no
  earlier plan fixes the form); (b) for the colours, with the state's
  floats in 0 to 255 (the one writer converts bytes). Assumed: 4b's
  signatures for both.
- **Q-4b1-6. Narrowed domains (O5; the author's decision each).** Typed
  parameters where the original takes any `int` and the callers found
  pass a subset: `MapLayer` for a layer (callers: 0 and 1);
  `PartSelectors::set`'s part 1 to 59; `WorldState` for
  `set_world_state` (callers: 2 and 3); `change_map`'s mode as `i16`
  (callers: 3, 5 and the mode's halfword); asset ids as `u16`
  (`ModelWorld`'s committed type); the sky layer 0 and 1; return points'
  maps and entrances as halfwords; group, volume and set indices of the
  zone bounds inside their arrays (the port panics outside); the trigger
  byte below 32 in `collect_trigger_kinds`; `coordinates_of` with
  non-zero strides; `segment_bounds` as an entry without stopping inputs.
  Recommended: accept all (with Q-4c-9's exception where it applies).
- **Q-4b1-7 (against 4d §5.2.1, `MeshFxWorld`).** From the C of
  `func_800BE7F8`, `func_800BF7E0`, `func_800BF4DC`: (1)
  `_vpmodule_entrypoint_3`'s third argument is the layer's current
  vertex set (4d: `out: u32`); (2) the `owner` of
  `set_mesh_effects_enabled` and its two siblings is the layer's mesh
  groups (4d: `i32`); (3) `_vpmodule_entrypoint_2` (a frame of a layer's
  vertex effects) is missing: planned as `update_vertex_effects`.
  Assumed: the signatures of `scene_map.rs`.
- **Q-4b1-8 (against 4b §3.2). `D_80128458` is state, not scratch.** The
  trigger walk (`func_800CDFD0`) reads the list entry by entry while it
  calls handlers; a handler that warps looks for nearby nodes through the
  prop search, which calls `func_800BDD24` again and refills the list.
  Options: (a) `Spatial::nearby_node_cubes` and a walk by index that
  reads the state each step (the original's behaviour); (b) a `Vec` per
  call (the walk goes on over its own list). Recommended and assumed: (a).
- **Q-4b1-9. Names that rest on callers or on little evidence** (as 4b's
  Q-4b-7; no option, for the author's notice): `GameCore::carried_over`,
  `mode_after_load`, `keep_level`; `WarpRequest::reload_level`,
  `reset_game`; `refresh_sections`, `sections_lost_player`,
  `SectionCheck`'s variants (`_gcmapsects_entrypoint_8`, `_24`);
  `read_cube_extras`, `finish_cubes` (`_gccubeDll_entrypoint_4`, `_5`);
  `finish_zone_bounds` (`_gcboundDll_entrypoint_8`); `note_map_loaded`
  (`func_80015768`); the `DrawLayer` constants; `camera_path_of_selector`,
  `camera_path_node_id`; `set_up_reflection`, `draw_reflection`. The
  owner of each callee may rename.
  **Settled (2026-11-18, P3-05):** the leaf owner read entry point 8 (each
  group's circle and each volume's squared radius, then the runs moved
  down in the pool); 4b-1 takes L7's reading and keeps `finish_zone_bounds`.
- **Q-4b1-10. The home of `CollisionList`.** The typed view of a model's
  collision list (ROM content) is needed by `world::spatial`; `VertexList`
  lives in `bt_assets::model`. Options: (a)
  `world::spatial::collision_list` (in this crate, ported with the unit);
  (b) `bt_assets::model`, beside `VertexList` (the lower crate changes).
  Recommended: (b), written by the unit's porter as a fragment for the
  coordinator. Assumed: (a).
- **Q-4b1-11 (against 4b T15, T16). The two `radius` fields are squared
  radii** (every test compares them with `distance_squared_xz`).
  Recommended: rename to `radius_squared`. Assumed: 4b's names, the doc
  says it.
- **Q-4b1-12 (against 4d F14 and 4a group 2).** (1) The last argument of
  `_gcsectionskip_entrypoint_1` (`use_map_exit`) is the marker that
  touched the exit (also a player's, which has no actor): `MarkerId`, not
  `Option<ActorIndex>`. (2) Its fourth argument is the node's byte +0x0B,
  4a group 2's `NodeProp::reserved` ("no reader found", its Q-g2-21):
  recommended name `exit_condition`. (3) Named by their reader here:
  `NodeLinks` bit 7 (`is_diamond`), `NodeKind` 3, 4, 5
  (`ENTER_TRIGGER`, `TOUCH_TRIGGER`, `MAP_EXIT`); they are added to 4a
  group 2's types by the triggers' porter. Assumed: as written here.
- **Q-4b1-13. Bugs of the original (category G; each a DEVIATIONS row).**
  (1) `func_800A05DC` warps to uninitialised values when there is no
  return point: the port panics; reachability unknown. (2)
  `func_800A76F4` asks the level of map 0, because it reads the request's
  map after clearing it (reached whenever flag 0x647 was set): the call
  is made with `MapId::NONE`, what the map table answers is 4d's
  (ARCHITECTURE §4.20). (3) The trigger tables are indexed unchecked (80
  entries, two of them empty in the second): the port panics. (4)
  `func_8009EC88` walks past the four return points when the count is
  above 4: the port panics. (5) `func_800BF744` / `func_800BFCD0` write
  the count for part 0 and past the block above 59: the port panics
  (Q-4b1-6). (6) A query that covers more than 100 cells leaves the rest
  out (reproduced). Recommended: accept; the author decides (1).
- **Q-4b1-14 (against 5b-1 `walker.md` and 5a-1).** `func_800EB860` and
  `func_800EB874` are not "assembly only": they set and clear the filter
  of the nearest-prop search (`spatial_grid.md` F34, F35); 5b-1's
  `begin_reward_spawn(actor)` / `end_reward_spawn()` become
  `GridWorld::set_prop_filter(Some(filter), actor)` /
  `clear_prop_filter()`, the filter being combat's `func_80108EF4`.
  `func_8009EC88` (5a-1: `set_return_point(map, entrance, from_map,
  kind)`) is `replace_return_point(old, new) -> bool` (`transit.md` F10).
- **Q-4b1-15 (against 4b F22, `nearest_prop`).** The search's result for
  the node kind is a node prop; `Option<(CubeRef, CubePropRef)>` cannot
  hold it. Recommended: `Option<FoundProp>` (`spatial_grid.md` T8).
- **Q-4b1-16 (the mapping).** Proposed targets: `func_800AB980`,
  `func_800AB9D0`, `func_800ABB34`, `func_800ABC0C` to
  `none::replaced_by_std` (the chunk list is a `Vec`); `func_80098890`
  (the block's size) dropped with the block layout; `func_800CBA68`,
  `func_800CBAC8`, `func_800CBB18` merged with the leaf's entry points 3
  to 5 (4d ports them; the aliases go there).
- **Q-4b1-17. The map's and the sky's two vertex sets are kept**
  (ARCHITECTURE §5 lists the double buffering as not ported): the flip is
  a state byte and two stub calls the oracle compares, and the mesh
  effects write the set that is not shown. Options: (a) keep; (b) one
  set, the flip dropped with a deviation of the call log. Recommended and
  assumed: (a).
- **Q-4b1-18 (R-1.10). `D_80125B00` and `D_801259B0`** are the float
  literal of a square root of two that the decompilation defines as
  read-only objects to match the literal pool. Planned as code constants
  (PORTING_GUIDE §8: a float literal is code). If the author reads them
  as initialised data they are R-1.10a candidates.
  **Answered (2026-11-18, §E):** R-1.10a, approved by the author: both are
  `core::f32::consts::SQRT_2`, registered in `ROM_CONTENT_EXCEPTIONS.md`;
  each unit's oracle test confirms the bit pattern.

### 0.4 The stand-ins, as compiled (`workers/p4b/g1/src/standins.rs`)

The methods marked NEW are what this group adds to other modules' traits
by R-up; every unit plan refers to this file.

```rust
//! STAND-INS for what other plans declare and the snapshot does not have yet:
//! 4a group 2's props, 4c's player traits, 4d's records, the lower crates'
//! service traits (with the methods group 4b-1 adds by R-up, marked NEW).
//! Nothing here is the group's own design except the methods marked NEW.

use bt_core::collections::RunHandle;
use bt_core::math::vec3::{IntVec3, ShortVec3, Vec3};
use bt_render::gfx::display_list::DisplayList;
use bt_render::model::settings::ModelPointsHandle;

pub use crate::iface::types::{ActorId, CameraRef, CollisionProvider, GameFlag, ModelSectionRef, NodePropRef, PlayerSlot, VertexBufferRef};
pub use bt_game_core::actors::framework::array::ActorIndex;
pub use bt_game_core::actors::framework::markers::MarkerId;
pub use bt_game_core::actors::framework::props::CubePropRef;
pub use bt_game_core::actors::framework::world::{ActorWorld, AssetRef, EngineWorld};

// ------------------------------------------------------------------ 4a group 2: props

/// 4a group 2 (`props.md` §4): the kind of a node prop (six bits).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NodeKind(pub u8);

/// 4a group 2: a node prop (0x14 bytes), with the views group 4b-1 reads.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct NodeProp {
    pub position: ShortVec3,
    pub shape: u16,
    pub id: u16,
    pub trigger: u8,
    pub reserved: u8,
    pub parameter: u32,
    pub links: u32,
}

impl NodeProp {
    pub fn trigger(&self) -> u8 { todo!() }
    pub fn kind(&self) -> NodeKind { todo!() }
    pub fn parameter(&self) -> u32 { todo!() }
    pub fn id(&self) -> u16 { todo!() }
    pub fn set_parameter(&mut self, parameter: u32) { todo!() }
    pub fn position_and_radius(&self) -> (IntVec3, u32) { todo!() }
    pub fn passes_on(&self) -> bool { todo!() }
}

/// 4a group 2: +0x0A of a cube prop.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CubePropFlags(pub u16);

impl CubePropFlags {
    pub fn is_marker(self) -> bool { todo!() }
    pub fn is_model(self) -> bool { todo!() }
    pub fn solid(self) -> bool { todo!() }
    pub fn enabled(self) -> bool { todo!() }
}

/// 4a group 2: a cube prop (0xC bytes).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CubeProp {
    pub head: u32,
    pub position: ShortVec3,
    pub flags: CubePropFlags,
}

impl CubeProp {
    pub fn marker(&self) -> Option<MarkerId> { todo!() }
}

/// 4a group 2: the two prop arrays (`Framework::props`).
#[derive(Clone, Debug, Default)]
pub struct CubeProps;

impl CubeProps {
    pub fn node(&self, node: NodePropRef) -> NodeProp { todo!() }
    pub fn update_node(&mut self, node: NodePropRef, change: impl FnOnce(&mut NodeProp)) { todo!() }
    pub fn prop(&self, prop: CubePropRef) -> CubeProp { todo!() }
    pub fn in_range(&self, range: RunHandle) -> impl Iterator<Item = CubePropRef> + use<> { (0..0u16).map(CubePropRef) }
    pub fn nodes_in_range(&self, range: RunHandle) -> impl Iterator<Item = NodePropRef> + use<> { (0..0u16).map(NodePropRef) }
}

/// 4a group 2 (`func_800E9DC4`, `func_800E9DCC`).
pub fn node_count(range: RunHandle) -> i32 { todo!() }
pub fn prop_count(range: RunHandle) -> i32 { todo!() }

/// Stands for `world.framework().props` (4a group 2's field of `Framework`).
pub trait PropsAccess: ActorWorld {
    fn cube_props(&self) -> &CubeProps;
    fn cube_props_mut(&mut self) -> &mut CubeProps;
}

// ------------------------------------------------------------------ 4a: the framework's service trait

/// 4b F40 (`FrameworkWorld`), with the methods group 4b-1 calls.
pub trait FrameworkWorld {
    /// `func_800E97C0` (4b F40).
    fn update_world_objects(&mut self);
    /// `func_800FFD10` (4b F40).
    fn release_stale_resources(&mut self, ten_at_most: bool);
    /// `func_800FFBEC` (stage F's `manager::finish_frame`).
    fn finish_frame(&mut self);
    /// `func_800A5C94` (4a group 2, F51).
    fn spawn_after_load(&mut self);
    /// `func_800A5CF0` (4a group 2, F53: `Population::set_spawn_after_load`; state of the framework).
    fn set_spawn_after_load(&mut self, value: i32);
    /// `func_800E96E0` (4a group 2, F94).
    fn reset_world_objects(&mut self);
    /// `func_8010A874` (4a group 3, C26): every visible actor into the draw lists.
    fn fill_draw_lists_with_actors(&mut self, list: &mut DisplayList);
    /// `func_800EC7D4` (stage F's `markers::draw_actor`).
    fn draw_actor(&mut self, marker: MarkerId, list: &mut DisplayList);
}

// ------------------------------------------------------------------ 4c: the player

/// 4c T: a transformation's id.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TransformationId(pub u8);
/// 4c T: the party's mode, the byte as it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PartyMode(pub u8);
/// 4c T: an interrupt.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InterruptId(pub u32);
/// 4c T: the answer to an interrupt.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct InterruptReply(pub i32);
/// 4c T: the player's integrator.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PlayerPhysicsMode(pub i32);

/// 4c §5.2.1 `PartyWorld`: the methods group 4b-1 calls.
pub trait PartyWorld {
    /// `func_800F8B88`.
    fn party_mode(&mut self) -> PartyMode;
    /// `func_8008E23C`.
    fn is_split_up(&mut self) -> bool;
    /// `func_8008DAA8`.
    fn is_controlled(&mut self, player: PlayerSlot) -> bool;
    /// `func_800F8DA8`.
    fn member_is_parked(&mut self, who: TransformationId) -> bool;
    /// `func_800F9110`.
    fn set_party_byte_fd(&mut self, value: i32);
    /// `func_800F8F3C`.
    fn place_parked_pair(&mut self);
    /// `func_800F89E4`.
    fn left_at(&mut self, who: TransformationId) -> (Vec3, i32);
    /// `func_800F8A80`.
    fn parked_entrance(&mut self, who: TransformationId) -> u8;
    /// `func_800F84FC`.
    fn update_players(&mut self);
    /// `func_800F5008`, `func_800F50D0`, `func_800F51CC`.
    fn draw_players(&mut self, list: &mut DisplayList);
    fn draw_players_last(&mut self, list: &mut DisplayList);
    fn draw_player_overlays(&mut self);
}

/// 4c §5.2.1 `PlayerWorld`, `StateMachineWorld`, `MovementWorld`, `VitalsWorld`.
pub trait PlayerWorld {
    /// `func_800A3274` (4c §5.2.3 row 5).
    fn transformation_of(&mut self, player: PlayerSlot) -> TransformationId;
    /// `func_80090038`.
    fn interrupt_58_at(&mut self, position: &ShortVec3, marker: MarkerId);
}
pub trait StateMachineWorld {
    /// `func_800F7B9C`.
    fn send_interrupt(&mut self, player: PlayerSlot, interrupt: InterruptId) -> InterruptReply;
}
pub trait MovementWorld {
    /// `func_8009C128`.
    fn player_own_position(&mut self, player: PlayerSlot) -> Vec3;
    /// `baphysics_set_type`.
    fn set_physics_mode(&mut self, player: PlayerSlot, mode: PlayerPhysicsMode);
}
pub trait VitalsWorld {
    /// `func_800CF264`.
    fn update_air(&mut self);
}

// ------------------------------------------------------------------ bt_game::session

/// 4b F39 `SessionWorld`, with the methods group 4b-1 adds (NEW).
pub trait SessionWorld {
    /// `func_800A8184` (4b F39).
    fn game_mode(&mut self) -> i16;
    /// `func_800A9C98` (4b F39).
    fn in_special_sequence(&mut self) -> bool;
    /// `func_800D3948` (4b F39).
    fn in_multiplayer(&mut self) -> bool;
    /// `func_800D395C` (4a group 2).
    fn in_replay_mode(&mut self) -> bool;
    /// NEW `func_800A759C`: switches the game's mode; `fade_in` is only tested.
    fn set_game_mode(&mut self, mode: i16, fade_in: i32);
    /// NEW `_gcgame_entrypoint_1`: shuts the game's subsystems down.
    fn free_game(&mut self);
    /// NEW `_gcgame_entrypoint_0`: sets the game's subsystems up; `with_fixups` is only tested.
    fn init_game(&mut self, with_fixups: bool);
    /// NEW `func_800A9CDC`: asks the special sequence to end (sets its byte if clear).
    fn end_special_sequence(&mut self);
    /// NEW `_gcfrontend_entrypoint_12`: goes back to the replay menu.
    fn return_to_replay_menu(&mut self);
}

// ------------------------------------------------------------------ 4d records

/// 4d (L6): a map layer's vertex effects.
#[derive(Clone, Debug, PartialEq)]
pub struct VertexEffects { pub _fields_of_the_owner: () }

// ------------------------------------------------------------------ lower crates (R-lower form 2)

/// A set of mesh groups of `bt_render::model::mesh_groups` (provisional: the
/// original's pointer, as 4a group 1's handles). NEW.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct MeshGroupsRef(pub u32);
/// A point-light grid of `bt_render::lighting::map_point_lights` (provisional). NEW.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct PointLightGridRef(pub u32);
/// A model's texture block as the draw settings take it (provisional). NEW.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct TextureBlockRef(pub u32);
/// A zone set of `bt_render::model::zones` (provisional). NEW.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ZoneSetRef(pub u32);

/// 4a group 1's `ModelRenderWorld` (`bt_render::model`): the methods group
/// 4b-1 calls; NEW marks what it adds.
pub trait ModelRenderWorld {
    /// `func_800DF428`.
    fn set_draw_distance(&mut self, distance: f32);
    /// `func_800DF440`.
    fn set_frustum_test(&mut self, on: bool);
    /// `func_800DF470`.
    fn set_distance_fade(&mut self, on: bool);
    /// `func_800DF738`.
    fn set_point_buffer(&mut self, points: Option<ModelPointsHandle>);
    /// `func_800DF744`.
    fn set_part_selector(&mut self, part: i32, value: i32);
    /// `func_800DF7E8`.
    fn set_anim_texture_slot(&mut self, slot: u8);
    /// `func_800DF818`.
    fn set_vertex_block(&mut self, vertices: Option<VertexBufferRef>);
    /// `func_800DF830`.
    fn set_render_mode(&mut self, mode: u32);
    /// `func_800DE448`. Position and rotation are optional here: the map's
    /// layers pass NULL for both (4a group 1's form takes references: Q-4b1-19).
    /// `offset` holds against 4c-5's pivot `Option<&Vec3>` until the plan
    /// check of 4c-5 reads the call in the C (APPLY_DECISIONS #14).
    fn draw_model(&mut self, list: &mut DisplayList, position: Option<&Vec3>, rotation: Option<&Vec3>, scale: f32, offset: Option<[f32; 2]>, model: Option<AssetRef>) -> bool;
    /// NEW `func_800DF83C`.
    fn set_zone_state(&mut self, zones: Option<ZoneSetRef>);
    /// NEW `func_800DF5D8`.
    fn set_env_colour(&mut self, red: u8, green: u8, blue: u8, alpha: i32);
    /// NEW `func_800DF7DC`.
    fn set_texture_block(&mut self, textures: Option<TextureBlockRef>);
    /// NEW `func_800DF4B0`.
    fn select_geometry_table(&mut self, table: bt_render::model::settings::GeometryTable);
    /// NEW `func_800DF3E0`.
    fn clear_part_selectors(&mut self);
    /// NEW `_glid_entrypoint_5` (4b §5.2.2: group 1 names the two).
    fn set_mesh_group_vertices(&mut self, groups: MeshGroupsRef, vertices: Option<VertexBufferRef>);
    /// NEW `_glid_entrypoint_6`.
    fn set_mesh_group_other_vertices(&mut self, groups: MeshGroupsRef, vertices: Option<VertexBufferRef>);
    /// NEW `func_800DBB5C` (empty in the game).
    fn reset_animated_textures(&mut self);
    /// NEW `func_800DBC68`.
    fn advance_animated_textures(&mut self);
    /// NEW `func_80100C74`.
    fn release_pending_vertex_instances(&mut self);
    /// NEW `func_800DBEFC` of a buffer the world holds: point `index`.
    fn model_point(&mut self, points: ModelPointsHandle, index: i32) -> Vec3;
}

/// 4a group 1's `SpriteWorld` (`bt_render::sprite`).
pub trait SpriteWorld {
    /// `func_800E249C`.
    fn set_sprite_draw_distance(&mut self, distance: i32);
    /// `func_800E24C0`.
    fn set_sprite_distance_fade(&mut self, on: bool);
    /// `func_800E24F8`.
    fn set_sprite_colour(&mut self, r: u8, g: u8, b: u8);
    /// `func_800E2588`.
    fn set_sprite_combine_mode(&mut self, mode: u32);
    /// `func_800E2AA4`.
    fn draw_billboard(&mut self, list: &mut DisplayList, sprite: Option<AssetRef>, frame: u32, flip: bool, position: &Vec3, scale: &Vec3);
    /// NEW `func_800E8A68`.
    fn advance_sprite_animations(&mut self);
}

/// Stage F's `ModelWorld` with 4a group 1's additions (`bt_assets`); NEW marks
/// what group 4b-1 adds (4b §5.2.2 asks it to name three).
pub trait ModelWorld {
    /// `func_800D674C` (committed).
    fn cached_asset(&mut self, id: u16) -> Option<AssetRef>;
    /// `func_800D731C` (4a group 1).
    fn texture_slot_of(&mut self, id: u16) -> u8;
    /// `func_800AF5A8` (4a group 1).
    fn sprite_format_flags(&mut self, sprite: Option<AssetRef>) -> u32;
    /// `func_800B2720`, `func_800B27A0` and the others (4a group 1).
    fn model_section(&mut self, model: AssetRef, section: bt_assets::model::Section) -> Option<ModelSectionRef>;
    /// `_dbvpl_entrypoint_0`. NEW: whether the vertex-effect section holds a record of an id.
    fn vertex_effect_record_exists(&mut self, section: ModelSectionRef, id: i32) -> bool;
    /// NEW `func_800BFC34`, `func_800BFC94` (`AssetCache::get`): the asset for a draw of this frame.
    fn asset_for_draw(&mut self, id: u16) -> Option<AssetRef>;
    /// NEW `func_800D58CC`: gives back the assets whose release was deferred.
    fn release_deferred_assets(&mut self);
    /// NEW `func_800D6E54`: the cache's collection by age (`pass` 1 is the frame's light pass).
    fn collect_unused_assets(&mut self, pass: i32);
    /// NEW `func_800D6C64`: empties the cache but for the resident assets.
    fn evict_assets(&mut self);
    /// NEW: the collision list behind a section, parsed (data, not a call).
    fn collision_list(&self, section: ModelSectionRef) -> &crate::spatial_collision_list::CollisionList;
    /// NEW: the vertex list behind a buffer (data, not a call).
    fn vertex_list(&self, vertices: VertexBufferRef) -> &bt_assets::model::VertexList;
}

/// 4b F30 `ViewWorld` (`bt_render::camera`), with group 4b-1's additions (NEW).
pub trait ViewWorld {
    /// `func_800E3980`.
    fn camera_position(&mut self) -> Vec3;
    /// `func_800E3A30`.
    fn camera_grid_position(&mut self) -> ShortVec3;
    /// NEW `func_800E3958`.
    fn camera_forward(&mut self) -> Vec3;
    /// NEW `func_800E3CB8`: near and far.
    fn clip_range(&mut self) -> (f32, f32);
    /// NEW `func_800E3C8C`.
    fn set_clip_range(&mut self, near: f32, far: f32);
    /// NEW `func_800E42C0`.
    fn view_scale(&mut self) -> f32;
    /// NEW `func_800E3D0C`.
    fn box_is_visible(&mut self, low: &Vec3, high: &Vec3) -> bool;
    /// NEW `func_800E44FC`.
    fn load_perspective(&mut self, list: &mut DisplayList);
    /// NEW `func_800E3BFC`, `func_800E3C58`, `func_800E3900`, `func_800E3CE8`.
    fn set_camera_position(&mut self, x: f32, y: f32, z: f32);
    fn set_camera_rotation(&mut self, pitch: f32, yaw: f32, roll: f32);
    fn advance_camera(&mut self, distance: f32);
    fn rebuild_camera(&mut self);
}

/// 4b §5.2.2 `ScreenEffectWorld` (`bt_render::effects`): NEW, named by group 4b-1.
pub trait ScreenEffectWorld {
    /// `func_800BCC58`.
    fn is_reflecting(&mut self) -> bool;
    /// `func_800C9510`.
    fn transition_covers_screen(&mut self) -> bool;
    /// `func_800C9610`.
    fn start_exit_transition(&mut self);
    /// `func_800C964C`.
    fn start_listed_transition(&mut self, entry: i32);
    /// `func_800D2A44`.
    fn emit_fog(&mut self, list: &mut DisplayList);
    /// `func_800BC8F8`, `func_800BC948` (not ported in the snapshot; names from ARCHITECTURE §4.5).
    fn set_up_reflection(&mut self, list: &mut DisplayList);
    fn draw_reflection(&mut self, list: &mut DisplayList);
    /// `D_80127EF4`: state, not a call.
    fn has_screen_flashes(&self) -> bool;
    /// `_sufade_entrypoint_1`.
    fn draw_screen_flashes(&mut self, list: &mut DisplayList);
}

/// 4a group 1's `ParticleWorld`, `SoundWorld`, `LightingWorld`; 4a group 3's
/// `MusicWorld`: the driver steps group 4b-1 adds (all NEW).
pub trait ParticleWorld {
    /// `func_800B7E38`, `func_800B592C`, `func_800B50F0`.
    fn update_weather(&mut self);
    fn update_shared_emitters(&mut self);
    fn update_emitters(&mut self);
    /// `func_800B525C`, `func_800B52EC`, `func_800B7BB0`.
    fn draw_emitters_second_pass(&mut self, list: &mut DisplayList);
    fn draw_emitters_first_pass(&mut self, list: &mut DisplayList);
    fn draw_weather(&mut self);
}
pub trait SoundWorld {
    /// `func_8010D7EC`, `func_800C2AB8`.
    fn free_finished_channels(&mut self);
    fn free_finished_sources(&mut self);
    /// `func_800C4308`.
    fn set_reverb_settings(&mut self, offset: f32, scale: f32);
}
pub trait LightingWorld {
    /// `D_80127EF0`: state, not a call.
    fn has_light_tweens(&self) -> bool;
    /// `_sulights_entrypoint_9`.
    fn update_light_tweens(&mut self);
    /// `func_800C8A08`.
    fn end_light_frame(&mut self);
    /// `_rtlight_entrypoint_2`.
    fn update_map_point_lights(&mut self, grid: PointLightGridRef, vertices: Option<VertexBufferRef>, section: Option<ModelSectionRef>, frames: i32);
}
pub trait MusicWorld {
    /// `func_800FB968`: a frame of the music.
    fn update_music(&mut self);
    /// `func_800FF000`, `func_800FF01C`.
    fn set_theme_volume_enabled(&mut self, on: bool);
    fn set_theme_volume(&mut self, volume: f32);
    /// `func_800FC9B4`.
    fn set_default_pair(&mut self, on: bool, value: f32);
    /// `func_800FE4E4`, `func_800FE8EC`.
    fn stop_theme(&mut self);
    fn switch_level_theme(&mut self, new_map: i32);
    /// `_cothemedll_entrypoint_0`.
    fn preload_level_theme(&mut self, map: i32);
}

/// The platform (`bt_platform`): NEW, two hardware steps of the map change.
pub trait PlatformWorld {
    /// `func_8001A2B0`: waits for the graphics task.
    fn wait_for_graphics(&mut self);
    /// `func_80015768`: sets the platform's byte `D_80078F62`.
    fn note_map_loaded(&mut self);
}

/// 4a group 1's additions to `EngineWorld` (state of the lower crates), with
/// group 4b-1's (NEW).
pub trait EngineWorldAdditions: EngineWorld {
    fn frame_time(&self) -> &bt_core::time::FrameTime;
    fn frame_counter(&self) -> &bt_core::time::FrameCounter;
    fn matrix_stack_mut(&mut self) -> &mut bt_core::math::matrix_stack::MatrixStack;
    /// NEW (`func_800C718C`).
    fn frame_throttle_mut(&mut self) -> &mut bt_core::time::FrameThrottle;
    /// NEW (`func_80015178`).
    fn frame_pacing_mut(&mut self) -> &mut bt_core::time::FramePacing;
    /// NEW `func_8008B850`, `func_8008B768`: steps of the pose cache (Q-4b1-3).
    fn age_pose_buffers(&mut self);
    fn release_pose_buffers(&mut self);
}

/// Up-calls into wave 5 from the trigger tables (4d §5.2.4: a trait named
/// after the callee's module, declared by the caller). NEW.
pub trait MinigameWorld {
    /// `_chpotogoldgame_entrypoint_2`.
    fn pot_o_gold_lamp_touched(&mut self, node: NodePropRef, marker: MarkerId);
}
pub trait EnvironmentsWorld {
    /// `_chprisonbits_entrypoint_5`.
    fn start_prison_dialog(&mut self, node: NodePropRef, marker: MarkerId);
}

// ---------------------------------------------------------------- the leaves' records (P4-04, 2026-11-18)

/// 4d L7 `scene_map_sections` T: the sections' state (`MapModel` +0x68..+0x83).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MapSections {
    pub fields_of_the_owner: (),
}
/// 4d L7 `sky`: the sky table.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SkyTable {
    pub fields_of_the_owner: (),
}
/// 4d L7 `lens_flare`: the flare table.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FlareTable {
    pub fields_of_the_owner: (),
}
/// 4d L7 `map_state_store` T9: what the maps of a level keep.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MapStateStore {
    pub fields_of_the_owner: (),
}
/// 4d L8 `goto` T1, T2; `entrances` T5; `chuffy`; `map_exits`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Warps {
    pub fields_of_the_owner: (),
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GotoTables {
    pub fields_of_the_owner: (),
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RestartTable {
    pub fields_of_the_owner: (),
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ChuffyTables {
    pub fields_of_the_owner: (),
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MapExitTables {
    pub fields_of_the_owner: (),
}
/// 4d L8 `player_control_zone`: the zone's tables.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ZoneTables {
    pub fields_of_the_owner: (),
}
/// Stage F's message (`bt_game_core::actors::framework::messages`).
pub use bt_game_core::actors::framework::messages::Message;
```

## 1. Summary

`world::manager` knows which map is loaded and what the world does in a
frame. It holds the world's block (state, map, map record, entrance, the
update and draw switches), the game's block (mode, the warp request,
shared with `session` and `world::transit`) and the level. It drives a
frame of the world (a fixed list of about forty steps), a map's load,
unload and the whole map change, and it runs the map's environment
markers: five nodes that set the music's and the sounds' levels and the
frame rate when a map has them.

The shape: plain getters and setters are methods on `WorldManager`; the
drivers are free functions over the world whose bodies are lists of
up-calls in the original's order (4b §5.3 step 9); the environment
markers are a small state struct, an enum of the seven hook functions and
a `match`.

## 2. Contract (ids C…)

| Id | Original (callers) | Reads / writes | Calls, in order | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `func_800EA05C` (about 100, all sub-waves) | r `core.map` | – | none | the halfword | none | – | – | – |
| C2 | `func_800EA068` (25) | r `core.map_record` | `record_has(record, options)` | none | [D] the callee's result register | none | any mask; the callers pass single bits | the record: table index for the stored address | – |
| C3 | `func_800EA090` (21) | r `core.entrance` | – | none | the halfword, sign-extended | none | – | – | – |
| C4 | `func_800EA09C` (5) | r `core.state` | – | none | the halfword | none | – | – | – |
| C5 | `func_800EA0A8` (1: `unload_map`) | – | `free_map_subsystems` | none | – | none | – | the block's address is the stub's argument | – |
| C6 | `func_800EA0CC` (1: `load_map`, third argument 0) | – | `preload_level_theme(map)` [D: K&R, the map stays in its register], `reset_animated_textures`, `load_map_model(map)`, `load_sky_textures(map)`, `init_map_subsystems(map, entrance, setup_mode)` | none | `setup_mode` passes through | none | `setup_mode` any `int` | as C5 | – |
| C7 | `func_800EA124` (none) | – | `check_world` | none | – | none | – | as C5 | – |
| C8 | `func_800EA148` (session: 2 and 3; lifecycle: 3) | – | `apply_world_state(state)` | none | – | none | narrowed to the halfword (Q-4b1-6) | as C5 | – |
| C9 | `func_800EA170` (session's update, the transition) | r `core.update_enabled`, `core.state`, `environment` | §6.1 | none | – | none | the six switches of §9 | the three "exists" words of other modules | what the steps do |
| C10 | `func_800EA334`, `func_800EA34C` (4 and 3: session, lifecycle, transition, dialog) | w `core.update_enabled`, `core.draw_enabled` | – | none | stores what it gets [O1] | the low halfword of the `int` | any `int`; the callers pass 0 and 1 | – | – |
| C11 | `func_800EA340`, `func_800EA358` (2 and 2) | r the two halfwords | – | none | the halfword | none | – | – | – |
| C12 | `func_800EA364` (1, wave 5) | r `core.previous_map` | – | none | the halfword, unsigned | none | – | – | – |
| C13 | `func_800A718C` (1: `load_map`) | – | `set_camera_position`, `set_camera_rotation`, `advance_camera`, `rebuild_camera` (the arguments are the function's literals) | none | – | none | – | – | – |
| C14 | `func_800A72A4` (2: `change_map`; session's start with three zeros) | r `level` | `map_level(map)` [D: K&R, called without arguments], `reset_world_objects`, `release_map(true)`; if a reload is due: `leave_level`, with `reset_game` `free_game` and `init_game(true)`, `enter_level(map, entrance)`; `prepare_map(map, entrance)`, `init_views(map, entrance)`, `init_world` (C6), `reset_default_view` (C13) | none | – | none | the two flags are only tested: 0 and other values; the level equal and different | – | – |
| C15 | `func_800A7380` (2: `change_map` with 1; session's end with 0) | – | `free_world` (C5), `free_views`, `free_finished_sources`, `update_music`, `wait_for_graphics`, `evict_assets`, `release_deferred_assets`, `release_pose_buffers`; with `flush` `release_deferred_assets` again | none | – | none | `flush` only tested | – | – |
| C16 | `func_800A76F4` (3, session's update) | r/w `game.warp` (five bytes), `game.carried_over`, `game.mode_after_load`; r `level`, `core.map` | `update_music`, `start_intro_sync(warp.map)`, `wait_for_graphics`; the request taken (H4); `set_game_mode(LOADING, 0)`; `set_spawn_after_load(0)`; H5: `replace_progress_flag(F1, false)`, then `map_level(MapId::NONE)` only if it answered `true`, then `progress_flag(F2)` only if the store is not ruled out yet; `store_map_state(map)` if it passes; `unload_map(true)`, `load_map(…)`, `set_spawn_after_load(1)`, `spawn_after_load`, `wait_for_intro_sync`, `set_game_mode(mode, transition)`, `note_map_loaded` | none | `mode`'s low byte goes to `mode_after_load`; the transition byte is passed as an `int` | `mode as u8` | modes 3, 5 and any halfword; the two flags in all four combinations; the level of map 0 equal and different | – | – |
| C17 | `func_800C71B0` (3, in the TU) | r `environment.found[entry]`, the node's nine-bit value | – (`remap_clamped` runs) | none (an integer to float) | – | none | the value 0 to 511, special 50 | the node as an object behind the entry's word | – |
| C18 | `func_800C7230`, `func_800C725C`, `func_800C7290` (the table) | as C17 | `set_theme_volume(scale)`; `set_reverb_settings(scale, 1.0)`; `set_default_pair(true, scale)`; each with its own default of C17 | none | – | none | as C17 | – | – |
| C19 | `func_800C72C0`, `func_800C72EC` (the table) | r/w `forget_armed`, w `found[entry]` | – | none | – | none | armed 0 and other values | – | – |
| C20 | `func_800C72E4` (the table) | – | – | none | – | none | – | – | – |
| C21 | `func_800C7310` (the table) | – | `soft_reset(0, 0)` | none | – | none | – | – | – |
| C22 | `func_800C7338` (1) | – | `prop_position_by_id_float(id)` | none | – | none | – | the stub's out vector is a local | – |
| C23 | `func_800C7364` (5, in `load_environment_markers`) | – | C22, always | none | – | none | chosen `None` and `Some`; found and not | – | – |
| C24 | `func_800C73A4` (lifecycle) | r `node_ids`, w `found` | `set_theme_volume_enabled(false)`, `set_default_pair(false, 0.0)`; per entry `first_prop_with_id(id, None)` and, found and with a load hook, the hook; five times C23; `FramePacing::set_min_retraces` (runs) | none | – | none | each entry found or not | `found`: node reference for the stored address | – |
| C25 | `func_800C7494` (1: C9) | r `frame_hooks_enabled`, `found` | the frame hooks of the found entries | none | – | none | enabled 0 and other values | – | – |
| C26 | `func_800C7500` (lifecycle) | r `found` | the leave hooks of the found entries, then `set_reverb_settings(0.0, 1.0)` | none | – | none | – | – | – |
| C27 | `func_800C7574` (lifecycle) | w `frame_hooks_enabled` | – | none | – | none | next state 2 and others | – | – |

F1 is the game flag 0x647, F2 the flag 0x650; neither has a name in the
decompilation's header. They are added to `impl GameFlag` as
`SKIP_MAP_STATE_STORE_ONCE` and `MAP_STATE_STORE_OFF` (named after what
`change_map` does with them; 4b §5.5's rule) [preferred].

Exceptions to O6 and O7: none.

## 3. State (ids T…)

| Original | Class | Becomes |
|---|---|---|
| `D_80132DC0` (0x10 bytes) | game state | `WorldManager::core: WorldCore` (T5) |
| `D_8012762C` | game state (the leaf `level` writes it) | `WorldManager::level` |
| `D_80127630` (0x20 bytes; only `core2/1E80A70.c` names it) | game state, three views | `WorldManager::game: GameCore` (T9); `session`'s and `world::transit`'s functions reach it through `ManagerWorld::game` / `game_mut` |
| `D_8011A8A0` (five entries of 0x14 bytes) | initialised data and state in one object | the node ids: ROM content, `EnvironmentMarkers::node_ids`, loaded by `bt_game`; the three function pointers: R-hook, `environment_hooks` (F21); the word +0x04 of each entry: state, `found` |
| `D_8011A904` | game state whose first value is initialised data | `EnvironmentMarkers::forget_armed`, loaded with the ids |
| `D_8012AAF0` | game state (starts 0) | `EnvironmentMarkers::frame_hooks_enabled` |
| `D_80127EF0`, `D_80127EF4`, `D_80127EF8` | other modules' state (lazily made lists), read as "exists" | state methods `has_light_tweens`, `has_screen_flashes`, `has_map_mesh_effects` |
| the frame's buffers (`func_800A7180`) | `bt_render::gfx` | the display list is an argument of the draw (plan `scene_draw.md`) |

Dropped (D-20, R-3.6): `func_801101C0` (the camera's component sizes,
4b), `func_80081724` (overlay tidy), `func_800A71E0`'s loop after its
first call, and in the update `func_800FFBE4`, `func_800BFCC4` (empty),
`func_8001B50C`, `func_800ABA9C`, `func_80100534`, `func_800D154C`
(defragmentation and heap ageing).

## 4. and 5. Types and functions (ids T…, F…, H…)

The compiled declarations (`workers/p4b/g1/src/manager.rs`):

```rust
//! `world::manager` (plan `manager.md`): the ids, the world's block, the
//! game's block, the drivers of a frame and of a map change, the map's
//! environment markers. Port files: `world/manager.rs` (ids, state, traits,
//! T1-T9, F1-F16), `world/manager/map_change.rs` (F17-F20),
//! `world/manager/environment_markers.rs` (T10-T12, F21-F32).

use crate::iface::traits::{CameraWorld, CutsceneWorld, DialogWorld, MeshFxWorld, PathWorld, ProgressWorld, TimerWorld, UiWorld};
use crate::scene_map::SceneWorld;
use crate::spatial_grid::GridWorld;
use crate::standins::*;
use crate::transit::TransitWorld;

// ---------------------------------------------------------------- ids (4b T1-T6) [fixed]

/// T1 [fixed, 4b]. A map (`map_e`). [O2]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct MapId(pub u16);

impl MapId {
    /// No map: what a warp request holds when nothing is asked for.
    pub const NONE: MapId = MapId(0);
}

/// T2 [fixed, 4b]. A level (`D_8012762C`). [O2]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct LevelId(pub u8);

/// T3 [fixed, 4b; `LOADING` preferred]. What the world does in a frame. [O2]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct WorldState(pub i16);

impl WorldState {
    /// The actors are not updated.
    pub const HELD: Self = Self(1);
    /// The game is played.
    pub const PLAYING: Self = Self(2);
    /// A map is set up or left (the lifecycle stores it; the loading mode asks for it).
    pub const LOADING: Self = Self(3);
}

/// T4 [fixed, 4b]. Options of a map in the map table. [O2, R-bit]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct MapOptions(pub u32);

impl MapOptions {
    /// The frame's draw lists take every actor, without the walk over the
    /// cubes (`func_800BD594`). [fixed: group 1 decides on the bit]
    pub const DRAWS_ALL_ACTORS: Self = Self(0x200);
    /// Bit 0 [P, P1-05: Q-4dT1-15]: the map melts the snowball (T1's name).
    pub const MELTS_SNOW: Self = Self(0x1);
    /// Bit 5 [P, L7 `map_table.md`]: a split-screen map (T2's `VERSUS`
    /// for the same bit dropped: APPLY_DECISIONS #26).
    pub const SPLIT_SCREEN: Self = Self(0x20);
    /// Bit 6 [P, P1-05: Q-4dT2-2]: a multiplayer arena (T2's name; T3's
    /// `SUBMARINE_ARENA` proposal for the same bit uses it).
    pub const DEATHMATCH: Self = Self(0x40);
    /// Bit 7 [P, L7 `map_model.md`]: the map has environment zones.
    pub const ZONES: Self = Self(0x80);
    /// Bit 10 [P, P1-05: Q-4dT2-2]: the clockwork's short fuse (T2's name).
    pub const SHORT_FUSE: Self = Self(0x400);
    /// Bit 11 [P, P1-05: Q-4dT2-2]: a minigame map (T2's name).
    pub const MINIGAME: Self = Self(0x800);
    /// Bit 14 [P, P1-05: Q-4dT2-2]: the players' attacks hit each other
    /// (T2's name).
    pub const PLAYERS_HIT_PLAYERS: Self = Self(0x4000);
}

/// T6 [fixed, 4b]. A record of the map table. [O14]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct MapRecordRef(pub u16);

// ---------------------------------------------------------------- state

/// T5 [fixed, 4b; the two placeholders named]. `D_80132DC0` (0x10 bytes).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct WorldCore {
    /// +0x00.
    pub state: WorldState,
    /// +0x02.
    pub map: MapId,
    /// +0x04 [O14].
    pub map_record: Option<MapRecordRef>,
    /// +0x08: the entrance the map was entered by (the lifecycle stores the
    /// low halfword of what `init_world` gets).
    pub entrance: i16,
    /// +0x0A [O1: the setter stores the low halfword of its argument].
    pub update_enabled: i16,
    /// +0x0C [O1, as +0x0A].
    pub draw_enabled: i16,
    /// +0x0E: the map before this one (the lifecycle copies `map` here).
    pub previous_map: MapId,
}

/// T7 [fixed]. The kind of warp the game is asked to make (`D_80127630`
/// +0x12): the setter stores the low byte of its argument, the game's
/// update switches on it. [O2]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct WarpKind(pub u8);

impl WarpKind {
    pub const NONE: Self = Self(0);
    /// Load the map and play.
    pub const PLAY: Self = Self(1);
    /// Load the map and stay in the game's mode.
    pub const KEEP_MODE: Self = Self(2);
    /// Load the map for a special sequence.
    pub const SPECIAL_SEQUENCE: Self = Self(3);
}

/// T8 [fixed, 4b T32; `kind` and the four flags named]. The warp request
/// (`D_80127630` +0x10..+0x18); `world::transit`'s part of [`GameCore`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct WarpRequest {
    /// +0x10.
    pub map: MapId,
    /// +0x12 [O2] (4b's `pending`: Q-4b1-1).
    pub kind: WarpKind,
    /// +0x13.
    pub entrance: u8,
    /// +0x14: the screen transition of the warp, 0 for none.
    pub transition: u8,
    /// +0x15 [O1: copied from `reload_level_next`, which holds 0 or 1; read as a number by `change_map`].
    pub reload_level: u8,
    /// +0x16 [O1 form: every writer stores 0 or 1; `change_map` passes the byte on as a test].
    pub reset_game: u8,
    /// +0x17: the entry of the transition list (`request_listed_transition`).
    pub transition_entry: u8,
    /// +0x18: makes the next same-game warp reload the level (set by Chuffy).
    pub reload_level_next: u8,
}

/// T9 [fixed, 4b T31; the fields group 1's functions touch are named]. The
/// game's block `D_80127630` (0x20 bytes).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GameCore {
    /// +0x00: saved before a map change and restored after it; no other
    /// reader in group 1 (name: Q-4b1-9).
    pub carried_over: i16,
    /// +0x02 [O2].
    pub mode: i16,
    /// +0x04: `session`'s.
    pub unknown_04: i16,
    /// +0x06 [O1: the two setters store 1 and 0, the getter returns the
    /// halfword]: the next change of map neither leaves nor enters a level.
    pub keep_level: i16,
    /// +0x08..+0x0F: `session`'s (the game's timer, the pause delay).
    pub unknown_08: [u8; 8],
    /// +0x10..+0x18.
    pub warp: WarpRequest,
    /// +0x19: `session`'s.
    pub unknown_19: u8,
    /// +0x1A: a queued change of mode: the mode plus one, 0 for none [O4:
    /// stored as the low byte of the sum, so the raw byte is kept].
    pub queued_mode: u8,
    /// +0x1B: the queued change's second argument.
    pub queued_mode_fade_in: u8,
    /// +0x1C: the mode the game goes to after the running map change; 2 otherwise.
    pub mode_after_load: u8,
    /// +0x1D..+0x1F: `session`'s.
    pub unknown_1d: [u8; 3],
}

impl GameCore {
    /// The modes group 1 tests (`session` owns the value space).
    pub const MODE_LOADING: i16 = 2;
    pub const MODE_PAUSED: i16 = 4;
}

/// S1 [fixed, 4b]. The state of `world::manager`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct WorldManager {
    /// `D_80132DC0`.
    pub core: WorldCore,
    /// `D_8012762C` (the leaf `level` writes it).
    pub level: LevelId,
    /// `D_80127630`.
    pub game: GameCore,
    /// `D_8011A8A0`'s run-time part, `D_8011A904`, `D_8012AAF0`.
    pub environment: EnvironmentMarkers,
    /// NEW [P4-04: Q-4dL7-7; R-field]: what the maps of a level keep
    /// (`D_80127194`), 4d L7's `MapStateStore`.
    pub map_states: MapStateStore,
}

/// F1 [fixed, 4b]. The state trait.
pub trait ManagerState {
    fn manager(&self) -> &WorldManager;
    fn manager_mut(&mut self) -> &mut WorldManager;
}

/// F2 [fixed: the first ten are 4b's F20; the rest added by R-up]. What the
/// rest of the core asks of `world::manager` and its leaves.
pub trait ManagerWorld {
    // 4b F20
    /// `func_800EA05C`.
    fn current_map(&mut self) -> MapId;
    /// `func_800EA068`.
    fn map_has(&mut self, options: MapOptions) -> bool;
    /// `func_800EA09C`.
    fn world_state(&mut self) -> WorldState;
    /// `func_800EA34C`.
    fn set_draw_enabled(&mut self, enabled: i32);
    /// `D_8012762C`: state, not a call.
    fn current_level(&self) -> LevelId;
    /// `_gclevel_entrypoint_4`.
    fn level_feature(&mut self, mask: i32) -> i32;
    /// `_gcsectionDll_entrypoint_2`.
    fn map_record(&mut self, map: MapId) -> Option<MapRecordRef>;
    /// `_gcsectionDll_entrypoint_3`.
    fn record_has(&mut self, record: Option<MapRecordRef>, options: MapOptions) -> bool;
    /// `_gcsectionDll_entrypoint_4`.
    fn map_level(&mut self, map: MapId) -> LevelId;
    /// `_cosectionstor_entrypoint_4`.
    fn restore_map_state(&mut self, map: MapId);
    // the root's functions that other modules call (R-up)
    /// `func_800EA090` (5a-1's name).
    fn map_entrance(&mut self) -> i16;
    /// `func_800EA364`.
    fn previous_map(&mut self) -> MapId;
    /// `func_800EA334`.
    fn set_update_enabled(&mut self, enabled: i32);
    /// `func_800EA340`: the halfword as it is.
    fn update_enabled(&mut self) -> i16;
    /// `func_800EA358`: the halfword as it is.
    fn draw_enabled(&mut self) -> i16;
    /// `D_80132DCC`: state, not a call (the scene's draw pass reads the word itself).
    fn draw_switch(&self) -> i16;
    /// `func_800EA148`.
    fn set_world_state(&mut self, state: WorldState);
    /// `func_800EA170`.
    fn update_world(&mut self) -> bool;
    /// `func_800A72A4`, `func_800A7380`, `func_800A76F4` (`session` calls them).
    fn load_map(&mut self, map: MapId, entrance: i32, reload_level: bool, reset_game: bool);
    fn unload_map(&mut self, flush: bool);
    fn change_map(&mut self, mode: i16);
    /// `func_800C73A4`, `func_800C7500`, `func_800C7574` (the leaf `lifecycle` calls them).
    fn load_environment_markers(&mut self);
    fn leave_environment_markers(&mut self);
    fn environment_state_changed(&mut self, next: WorldState);
    /// `D_80127630`: state, not a call. `world::transit` and `session` read
    /// and write their parts of the block through it (Q-4b-5).
    fn game(&self) -> &GameCore;
    fn game_mut(&mut self) -> &mut GameCore;
    // the leaves' functions the root calls (R-leaf; named here by R-up)
    /// `_gsworldDll_entrypoint_1`: frees the map's subsystems, in the lifecycle's order.
    fn free_map_subsystems(&mut self);
    /// `_gsworldDll_entrypoint_2`: sets the map's subsystems up; stores the map, its record and the entrance.
    fn init_map_subsystems(&mut self, map: MapId, entrance: i32, setup_mode: i32);
    /// `_gsworldDll_entrypoint_3`: tells the subsystems of the change, then stores the state.
    fn apply_world_state(&mut self, state: WorldState);
    /// `_cosectionstor_entrypoint_3`.
    fn store_map_state(&mut self, map: MapId);
    /// `_gclevel_entrypoint_0`, `_gclevel_entrypoint_1`.
    fn enter_level(&mut self, map: MapId, entrance: i32);
    fn leave_level(&mut self);
    /// `_gcsectionDll_entrypoint_0`, `_gcsectionDll_entrypoint_1`.
    /// The entrance is not read (P2-31: Q-4dL7-13): the map only.
    fn prepare_map(&mut self, map: MapId);
    /// NEW [P4-04: Q-4dL7-17]: L7 `level::set_level_from_map` (the map's level
    /// into `WorldManager::level`).
    fn set_level_from_map(&mut self, map: MapId) -> LevelId;
    /// NEW [P4-04: Q-4dL7-8]: `_gcsectionDll_entrypoint_5`, whether the map
    /// table knows the map.
    fn map_known(&mut self, map: MapId) -> bool;
    fn release_map(&mut self, save_settings: bool);
}

// ---------------------------------------------------------------- the world's block (F3-F16)

impl WorldManager {
    /// F3 [fixed]. The map of the world's block.
    #[doc(alias = "func_800EA05C")]
    pub fn current_map(&self) -> MapId { todo!() }

    /// F5 [fixed]. The entrance the map was entered by, the halfword as it is.
    #[doc(alias = "func_800EA090")]
    pub fn map_entrance(&self) -> i16 { todo!() }

    /// F6 [fixed]. The world's state.
    #[doc(alias = "func_800EA09C")]
    pub fn world_state(&self) -> WorldState { todo!() }

    /// F12 [fixed]. Stores the low halfword [O1].
    #[doc(alias = "func_800EA334")]
    pub fn set_update_enabled(&mut self, enabled: i32) { todo!() }

    /// F13 [fixed]. The halfword as it is.
    #[doc(alias = "func_800EA340")]
    pub fn update_enabled(&self) -> i16 { todo!() }

    /// F14 [fixed]. Stores the low halfword [O1].
    #[doc(alias = "func_800EA34C")]
    pub fn set_draw_enabled(&mut self, enabled: i32) { todo!() }

    /// F15 [fixed]. The halfword as it is.
    #[doc(alias = "func_800EA358")]
    pub fn draw_enabled(&self) -> i16 { todo!() }

    /// F16 [fixed]. The map before this one. One caller, in wave 5.
    #[doc(alias = "func_800EA364")]
    pub fn previous_map(&self) -> MapId { todo!() }
}

/// F4 [fixed, 4b]. Whether the current map's record has the options: the
/// map table's test with the record of the world's block. [D]: the original
/// has no `return`; the callee's result stays in the result register.
#[doc(alias = "func_800EA068")]
pub fn map_has<W: ManagerState + ManagerWorld>(world: &mut W, options: MapOptions) -> bool { todo!() }

/// F7 [fixed]. Frees the map's subsystems (the lifecycle's step with the world's block).
#[doc(alias = "func_800EA0A8")]
pub fn free_world<W: ManagerWorld>(world: &mut W) { todo!() }

/// F8 [fixed]. Sets a map up: the level theme's preload, the animated
/// textures' reset, the map model's and the sky's load, then the
/// lifecycle's set-up, in this order. `setup_mode` goes to the lifecycle
/// as it comes (its one caller passes 0).
#[doc(alias = "func_800EA0CC")]
pub fn init_world<W>(world: &mut W, map: MapId, entrance: i32, setup_mode: i32)
where
    W: ManagerWorld + MusicWorld + ModelRenderWorld + SceneWorld,
{ todo!() }

/// F9 [fixed]. The lifecycle's stripped assertion; no `ManagerWorld` method
/// (P2-30: Q-4dL7-2, the mapping gives it to `none::matching_artifact`). No caller in the game (decomp `dd255b2`).
#[doc(alias = "func_800EA124")]
pub fn check_world<W: ManagerWorld>(world: &mut W) { todo!() }

/// F10 [fixed]. Changes the world's state through the lifecycle, which
/// tells the subsystems and stores it.
#[doc(alias = "func_800EA148")]
pub fn set_world_state<W: ManagerWorld>(world: &mut W, state: WorldState) { todo!() }

/// What [`update_world`] reaches: one bound for the driver.
pub trait WorldUpdate:
    ManagerState + ManagerWorld + EngineWorldAdditions + PropsAccess + GridWorld + TransitWorld
    + PathWorld + UiWorld + SessionWorld + ParticleWorld + MeshFxWorld + MapMeshEffects + FrameworkWorld
    + SoundWorld + PartyWorld + SceneWorld + CameraWorld + VitalsWorld + TimerWorld + ProgressWorld
    + LightingWorld + ModelWorld + ModelRenderWorld + SpriteWorld + DialogWorld + MusicWorld
{
}

/// NEW in `MeshFxWorld` (stand-in trait here): the two the driver needs beyond 4b F37.
pub trait MapMeshEffects {
    /// `D_80127EF8`: state, not a call.
    fn has_map_mesh_effects(&self) -> bool;
    /// `_idworld_entrypoint_5` (4d's name).
    fn update_map_mesh_effects(&mut self);
}

/// F11 [fixed]. A frame of the world: the steps of §6.1 in the original's
/// order; always `true`.
#[doc(alias = "func_800EA170")]
pub fn update_world<W: WorldUpdate>(world: &mut W) -> bool { todo!() }

/// H1 [preferred]. The steps of [`update_world`] that run only while the
/// update is enabled, up to the timers and counters.
fn update_simulation<W: WorldUpdate>(world: &mut W) { todo!() }

/// H2 [preferred]. The rest of an enabled frame: from the map tint to the lights' end of frame.
fn update_presentation<W: WorldUpdate>(world: &mut W) { todo!() }

// ---------------------------------------------------------------- the map change (F17-F20)

/// F17 [fixed]. Puts the view at the default place of a fresh map: the
/// origin, turned and moved back along its axis, then rebuilt.
#[doc(alias = "func_800A718C")]
pub fn reset_default_view<W: ViewWorld>(world: &mut W) { todo!() }

/// What the map change reaches.
pub trait MapChange:
    ManagerState + ManagerWorld + FrameworkWorld + SessionWorld + CameraWorld + MusicWorld + ModelRenderWorld
    + SceneWorld + ViewWorld + SoundWorld + PlatformWorld + ModelWorld + EngineWorldAdditions
    + CutsceneWorld + IntroSync + ProgressWorld
{
}

/// NEW in `CutsceneWorld` (the leaf `intro_sync`; stand-in trait here).
pub trait IntroSync {
    /// `_glintrosyncDll_entrypoint_0`: starts the clock of a map's scripted
    /// timing (L2's signature, P2-102: the argument is the target map).
    fn start_intro_sync(&mut self, map: MapId);
    /// `_glintrosyncDll_entrypoint_1`: waits until real time has caught up with the script.
    fn wait_for_intro_sync(&mut self);
}

/// F18 [fixed]. Loads a map: the level is left and entered again when it
/// changes or when asked (`reload_level`, `reset_game`; with `reset_game`
/// the game's subsystems are shut down and set up between the two); then
/// the map's buffers, the views, the world's set-up and the default view.
#[doc(alias = "func_800A72A4")]
pub fn load_map<W: MapChange>(world: &mut W, map: MapId, entrance: i32, reload_level: bool, reset_game: bool) { todo!() }

/// F19 [fixed]. Unloads the current map; with `flush` the deferred assets
/// are released a second time (what is left of the original's tidy loop).
#[doc(alias = "func_800A7380")]
pub fn unload_map<W: MapChange>(world: &mut W, flush: bool) { todo!() }

/// F20 [fixed]. Carries out the warp request: takes it out of the game's
/// block, goes to the loading mode, stores the old map's state unless a
/// flag forbids it, unloads, loads, and goes to `mode`.
#[doc(alias = "func_800A76F4")]
pub fn change_map<W: MapChange>(world: &mut W, mode: i16) { todo!() }

/// H3 [preferred]. The warp request as `change_map` takes it out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct TakenWarp { map: MapId, entrance: u8, transition: u8, reload_level: u8, reset_game: u8 }

/// H4 [preferred]. Copies the five bytes of the request out and clears them (the kind, `transition_entry` and `reload_level_next` stay).
fn take_warp(game: &mut GameCore) -> TakenWarp { todo!() }

/// H5 [preferred]. Whether the old map's state is stored: the one-shot
/// flag is replaced by `false` first, the level of the (already cleared)
/// request map is asked only if the flag was set, the second flag only if
/// the first test let the store pass.
fn should_store_map_state<W: MapChange>(world: &mut W) -> bool { todo!() }

// ---------------------------------------------------------------- environment markers (T10-T12, F21-F32)

/// T10 [fixed]. The entries of `D_8011A8A0`.
pub const ENVIRONMENT_MARKER_COUNT: usize = 5;

/// T11 [fixed, R-hook]. What an environment marker's hook does: the seven
/// functions the table names.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum EnvironmentHook {
    /// `func_800C7230`.
    MusicVolume,
    /// `func_800C725C`.
    Reverb,
    /// `func_800C7290`.
    TrackVolume,
    /// `func_800C72C0`, `func_800C72EC` (the same code twice).
    ForgetOnce,
    /// `func_800C72E4`: empty.
    #[doc(alias = "func_800C72E4")]
    Nothing,
    /// `func_800C7310`.
    SoftReset,
}

/// The three hooks of a table entry.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct EnvironmentHooks {
    pub on_load: Option<EnvironmentHook>,
    pub on_frame: Option<EnvironmentHook>,
    pub on_leave: Option<EnvironmentHook>,
}

/// F21 [fixed form; R-hook]. The hooks of a table entry: the conversion of
/// the table `D_8011A8A0` (Q-4b1-4).
pub fn environment_hooks(entry: usize) -> EnvironmentHooks { todo!() }

/// T12 [fixed]. The environment markers' state.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct EnvironmentMarkers {
    /// ROM content (`D_8011A8A0`, the halfword of each entry): the node ids
    /// searched for at a map's load; loaded at start-up by `bt_game`.
    pub node_ids: [i16; ENVIRONMENT_MARKER_COUNT],
    /// `D_8011A8A0` +0x04 of each entry: the node the map's search found [O14].
    pub found: [Option<NodePropRef>; ENVIRONMENT_MARKER_COUNT],
    /// `D_8011A904` [O1: tested and cleared]: lets `ForgetOnce` run once.
    /// Its first value is ROM content.
    pub forget_armed: u8,
    /// `D_8012AAF0` [O1 form: the one writer stores 0 or 1]: the frame hooks run.
    pub frame_hooks_enabled: u8,
}

impl EnvironmentMarkers {
    /// F32 [fixed]. The frame hooks run only while the world plays. The
    /// original's first parameter (the state before) is not used and not ported.
    #[doc(alias = "func_800C7574")]
    pub fn world_state_changed(&mut self, next: WorldState) { todo!() }
}

/// The bound of the hooks.
pub trait EnvironmentWorld: ManagerState + PropsAccess + MusicWorld + SoundWorld + TransitWorld + GridWorld + EngineWorldAdditions {}

/// F22 [fixed]. The scale an entry's node asks for: its nine-bit value
/// (`NodeProp`'s radius view, 0 to 100 in the maps) mapped from 50..100 to
/// 0..1 and clamped; the default for exactly 50. Panics without a found node.
#[doc(alias = "func_800C71B0")]
pub fn marker_scale<W: EnvironmentWorld>(world: &W, entry: usize, default_scale: f32) -> f32 { todo!() }

/// F23 [fixed]. Runs a hook for an entry: the `match` over [`EnvironmentHook`].
pub fn run_environment_hook<W: EnvironmentWorld>(world: &mut W, hook: EnvironmentHook, entry: usize) { todo!() }

/// F24 [fixed]. `MusicVolume`: the theme's volume from the node.
#[doc(alias = "func_800C7230")]
pub fn set_music_volume_from_marker<W: EnvironmentWorld>(world: &mut W, entry: usize) { todo!() }

/// F25 [fixed]. `Reverb`: the sound effects' reverb offset from the node, scale 1.
#[doc(alias = "func_800C725C")]
pub fn set_reverb_from_marker<W: EnvironmentWorld>(world: &mut W, entry: usize) { todo!() }

/// F26 [fixed]. `TrackVolume`: the music's default pair on, with the node's scale.
#[doc(alias = "func_800C7290")]
pub fn set_track_volume_from_marker<W: EnvironmentWorld>(world: &mut W, entry: usize) { todo!() }

/// F27 [fixed]. `ForgetOnce`: while armed, disarms and forgets the entry's node.
#[doc(alias = "func_800C72C0")]
#[doc(alias = "func_800C72EC")]
pub fn forget_marker_once(markers: &mut EnvironmentMarkers, entry: usize) { todo!() }

/// F28 [fixed]. `SoftReset`: the leaf `goto`'s soft reset with two zeros.
#[doc(alias = "func_800C7310")]
pub fn soft_reset_from_marker<W: EnvironmentWorld>(world: &mut W, entry: usize) { todo!() }

/// F29 [fixed]. Whether the map has a node of an id (the prop search's position query).
#[doc(alias = "func_800C7338")]
pub fn map_has_node<W: GridWorld>(world: &mut W, node_id: i32) -> bool { todo!() }

/// F30 [fixed; O6: returned]. One vote for the frame-rate divisor: asks
/// for the node (always), and takes `divisor` if the map has it and none
/// is chosen yet.
#[doc(alias = "func_800C7364")]
pub fn vote_frame_divisor<W: GridWorld>(world: &mut W, node_id: i32, divisor: i32, chosen: Option<i32>) -> Option<i32> { todo!() }

/// F31a [fixed]. A map's load: the theme volume and the default pair off,
/// each entry's node searched for and its load hook run, then the frame
/// pacing from the five votes (2 without a vote).
#[doc(alias = "func_800C73A4")]
pub fn load_environment_markers<W: EnvironmentWorld>(world: &mut W) { todo!() }

/// F31b [fixed]. A frame: the frame hooks of the found entries, while enabled.
#[doc(alias = "func_800C7494")]
pub fn update_environment_markers<W: EnvironmentWorld>(world: &mut W) { todo!() }

/// F31c [fixed]. A map's end: the leave hooks of the found entries, then the reverb back to offset 0, scale 1.
#[doc(alias = "func_800C7500")]
pub fn leave_environment_markers<W: EnvironmentWorld>(world: &mut W) { todo!() }
```

`ManagerWorld` as compiled has 4b's ten methods and the group's
additions; 4d's F10 adds `level_is_open` for its leaf. 4d's unnamed
callee `func_800EA334` (its §5.2.4) is `set_update_enabled`.

Catalogue entries (`mapping/types.toml`): `MapId` exists (the enum
becomes the newtype's constants); new: `LevelId`, `WorldState`,
`MapOptions`, `MapRecordRef`, `WorldCore` (origin `D_80132DC0`, alias
`GSWorldData49`), `GameCore` (origin `D_80127630`, aliases `LocalState`,
`D_80127630_unk`, `G_A7A6C` of `core2/1E80A70.c`), `WarpRequest`,
`WarpKind`, `WorldManager`, `EnvironmentMarkers` (origin `D_8011A8A0`,
aliases `S_C71B0`, `E_C71B0`), `EnvironmentHook`, `EnvironmentHooks`.

Every function of the mapping, once: the 30 items F3 to F32 above, and
`func_800C72E4` (the variant `EnvironmentHook::Nothing`), `func_800C72EC`
(merged into F27: the same code as `func_800C72C0`). None deferred, none
dropped.

## 6. The cut

- `world/manager.rs`: the ids, the state, the two traits, F3 to F16
  (what the world's block is and what a frame does).
- `world/manager/map_change.rs`: F17 to F20 (one job: from one map to the
  next).
- `world/manager/environment_markers.rs`: T10 to T12, F21 to F32.

### 6.1 The steps of `update_world` (F11), fixed

Always: `FrameThrottle::advance` (through `frame_throttle_mut`),
`advance_path_clock`, `update_counter_slots`, and unless the game's mode
is `MODE_PAUSED` `update_weather`. Then nothing more while
`update_enabled` is 0.

H1, in this order: `update_mesh_bounce_before_actors`; with map mesh
effects `update_map_mesh_effects`; `update_world_objects`;
`free_finished_channels`; `update_mesh_bounce_after_actors`;
`update_players`; `update_map_sections`; `update_shared_emitters`;
`age_pose_buffers`; `update_shakes`; `update_cameras`; `update_air`;
`update_timers`; `update_counters`; while the world's state is `PLAYING`
`update_health_display` and `update_play_time`.

H2, in this order: `update_map_tint`; with light tweens
`update_light_tweens`; `collect_unused_assets(1)`; `advance_sky`;
`update_emitters`; `advance_animated_textures`;
`advance_sprite_animations`; `end_dialog_line`; `update_dialog`;
`release_stale_resources(true)`; `update_environment_markers` (F31b, a
direct call); `release_pending_vertex_instances`; `finish_frame`;
`update_map_lighting`; `end_light_frame`.

The result is `true` on every path.

## 7. Idioms

- F11, F18 to F20 are lists of calls: no local state, no loop. The two
  helpers of F11 exist only to keep each function short.
- F20: the test before the store of the map's state is three nested
  conditions with side effects in a fixed order (H5); written as early
  returns, not as one boolean expression.
- F31a: the five votes are a loop over five pairs of literals (node id,
  divisor) in the original's order; the first vote that finds its node
  decides, but all five ask (the stub log has five calls).
- F22: the original reads the entry's node through two pointers; the
  port reads `found[entry]` and the node through `CubeProps::node`.
- The table's walks (F31a to F31c) visit the entries 0 to 4, ascending.

## 8. Names (ids N…)

| Original | Name |
|---|---|
| `D_80132DC0` and its fields | `WorldCore`: `state`, `map`, `map_record`, `entrance`, `update_enabled`, `draw_enabled`, `previous_map` |
| `D_80127630` | `GameCore` (N31: the warp request is the **warp**) |
| `func_800A72A4`, `func_800A7380`, `func_800A76F4` | `load_map`, `unload_map`, `change_map` |
| `func_800EA0A8`, `func_800EA0CC`, `func_800EA148`, `func_800EA170` | `free_world`, `init_world`, `set_world_state`, `update_world` (N3: world) |
| `gs/worldDll` entry points 1 to 4 | `free_map_subsystems`, `init_map_subsystems`, `apply_world_state`, `check_world` |
| `gc/sectionDll` 0, 1; `gc/level` 0, 1; `co/sectionstor` 3 | `prepare_map`, `release_map`; `enter_level`, `leave_level`; `store_map_state` |
| `D_8011A8A0` | the **environment markers** (4b §3.2's word); an **entry**; its **hooks** |
| the seven functions of the table | `EnvironmentHook::{MusicVolume, Reverb, TrackVolume, ForgetOnce, Nothing, SoftReset}` |
| the nodes 0x7B to 0x7F's effect | the **frame divisor** (the frames' pacing in retraces) |

Vocabulary: map, level, world (4b N1 to N3); map record and map options
(N4); warp, entrance (N31).

## 9. For the specification and the adapter

- **State:** `D_80132DC0` as seven words by T5's offsets; `D_80127630`
  as a block of T9's fields (the placeholders as bytes); `D_8012762C`;
  of `D_8011A8A0` only the five words +0x04 of the entries (scalar state
  words at the symbol plus an offset, each NULL or a reference to a node
  object the test places); `D_8011A904`, `D_8012AAF0` as bytes; the three
  "exists" words as `u32` with the specials 0 and a non-zero value.
- **The hooks under the oracle:** the table's ids and function pointers
  are not state words: they keep the build's values, and the functions
  they name run for real (they are in the TU). So the port's
  `environment_hooks` and its `node_ids` (given to the adapter as `rom`
  words) are compared against the build's table.
- **Drivers** (C9, C14 to C16): every callee a stub; the comparison is
  the call log. Specials: `update_enabled` 0 and 1; `core.state` 1, 2,
  3; the mode 3 and 4; the three "exists" words; for C14 the two flags
  and the level's answer; for C16 the four combinations of the two game
  flags' answers (`random_bool`) and `map_level`'s answer equal to and
  different from `level`.
- **Stubs that return a test** draw `random_bool` (O13): `record_has`,
  `replace_progress_flag`, `progress_flag`. `map_level` returns a byte.
- **C17:** the node object's halfword +0x06 with the nine top bits 0 to
  100 and the specials 49, 50, 51.
- **C24:** `first_prop_with_id`'s stub hands out one node object per id
  (I18, keyed) or NULL; `prop_position_by_id_float` draws `random_bool`
  per call; the frame pacing's state word is compared (`func_80015178`
  runs under `allow`).
- **Not expressible today:** nothing found.
- **Unit tests only:** `environment_hooks` for an entry beyond 4 (it
  panics); `GameCore`'s and `WorldCore`'s defaults.

## 10. Considered and rejected

- **`bool` for `update_enabled`, `draw_enabled`, `keep_level`, the
  request's four flag bytes:** the setters store their argument or a byte
  that is passed on as a number (O1).
- **An enum for the warp's kind or the game's mode:** the setter stores
  any byte; the mode is `session`'s (O2).
- **`Option<i16>` for the queued mode:** the byte is the sum's low byte;
  mode 255 would read as none (O4).
- **`update_world` returning nothing:** the session's update tests the
  result.
- **The environment hooks as `fn` values in state** (R-hook's second
  row): the table is initialised data that names functions (the first
  row); nothing stores a hook at run time.
- **One trait method `environment_marker_hook(entry, moment)`** for the
  lifecycle's three calls: three original functions, three methods.
- **A direct call of `world::scene`'s and `world::transit`'s functions**
  from the drivers: R-reach (another module of the core).
- **The warp request as a field of `Transit`:** Q-4b-5 puts the whole
  block into `world::manager`.

- **`ManagerWorld::check_world`** (the method for
  `_gsworldDll_entrypoint_4`): dropped; F9 stays a free function (P2-30).
- **`prepare_map(map, entrance)`:** the entrance is not read;
  `prepare_map(map)` (P2-31).

## 11. Open questions

Q-4b1-1, Q-4b1-3, Q-4b1-4, Q-4b1-6, Q-4b1-9 and Q-4b1-13 (2) of §0.3
concern this unit. None of its own beyond them.

## 12. Checks

- [x] The C of all 32 functions was read in full; each appears once.
- [x] The contract table is complete; stop points and wraps are filled.
- [x] Threshold comparisons: none with a band (equality tests on small
      integers; the specials are in §9).
- [x] Pointers into tables: the map record (O14, 4b T6), the found nodes
      (O14).
- [x] Closed sets, flags, sentinels cite O1, O2 or O4 (T3 to T12).
- [x] No `&mut` output.
- [x] No duplicate type: grepped `mapping/types.toml` and the crates for
      `WorldCore`, `GameCore`, `WarpRequest`, `MapId`, `LevelId`,
      `EnvironmentMarker`; used: `FrameThrottle`, `FramePacing`,
      `remap_clamped` (`bt_core`).
- [x] Functions over 80 lines: none (the longest C function has 57).
- [x] Repeated blocks: the table's three walks share F23.
- [x] No positional name; the glossary covers the symbols; the names of
      Q-4b1-9 rest on little evidence.
- [x] Initialised data: the table's ids and the armed byte, as ROM
      content (Q-4b1-4); no values in the plan.
- [x] No function body, no formula, no quoted C.
- [x] Ids, fixed and preferred, rejected forms: yes.
- [x] The declarations compile (`cargo check`, `workers/p4b/g1`).
- [ ] Not checked: the assembly for the [D] rows (C2, C6, C14); the
      callers in wave 5 beyond their counts; the names of the stand-in
      traits' NEW methods against the group plans of 4b's other groups
      (not written yet).
