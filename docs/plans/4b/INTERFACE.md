# Interface plan: wave 4b, the world and subsystem core of `bt_game_core` (decomp `dd255b2`)

> **PROGRESS NOTE (keep current; a resumed run starts here)**
>
> - **State (2026-11-15):** complete as a first version; all sections
>   written, the declarations of §3 to §5 compile in the scratch crate
>   (`workers/p4b/scratch`, `cargo check` clean against the snapshot
>   `af49620`). Seven open questions, Q-4b-1 to Q-4b-7; Q-4b-1 (how core
>   modules reach each other) decides the form of every group plan and
>   should be answered first.
> - **Read in full:** `porter/briefs/interface_4b.md`,
>   `porter/planner_brief.md`, `wave4/FABLE_PLANNING.md`,
>   `wave4/plans/4a/INTERFACE.md`; of `wave4/STAGE_F_RECORD.md` A3, A7, §4,
>   §8 to §11; the snapshot's `actors/framework/world.rs` and `props.rs`;
>   the 4a groups' trait sections (`g1/animation.md` §5.1, §5.2,
>   `g2/spawn_respawn.md` §5.4, `g2/autospawn_snapshot.md` §5.3's table,
>   `g3/damage_targets.md` §0 to §0.4) and the three scratch trait files
>   behind them (`workers/p4a/g1/src/world.rs`, `g2/src/world.rs`,
>   `g3/src/world_ext.rs`); `inputs/shared_4b.txt`; `wave4/WAVE4_PLAN.md`
>   §3, §4 and the first 60 lines of `wave4/order_d4.txt`.
> - **Read of the mapping:** the entries of all 85 TU parts of 4b
>   (`summary`, `rust_notes`, `open_questions`, each cut at 600 to 900
>   characters) and, cut at 500, of the 41 overlay TUs that 4b and 4a call in or below these modules. Not read:
>   `evidence` and `asm_review` of any entry.
> - **Read of the C, in full:** `core2/1EC3810.c`, `1E96E60.c`,
>   `1E97EF0.c`, `1EA5180.c`, `1EA0210.c`, `1EA5130.c`, `1EAEB40.c`,
>   `1EB2130.c`, `1E7E9A0.c`, `1E7EAB0.c`, `1E7EDB0.c`, `1E7EE40.c`,
>   `1E6A480.c`, `1EB2B30.c`, `overlays/ba/dialog.c` (15 TUs, about 4,500
>   lines); and every function of sections A and B of the input list (124
>   functions, their bodies; six long ones only their first 40 to 70 lines:
>   `func_800AB0BC`, `func_800AC978`, `func_800A1450`, `func_800FA2C0`,
>   `func_800C0A34`, `func_800C6DA0`). **Not read:** the other functions of
>   the 4b TUs (about 880 of 1,063), among them all of the dynamic camera
>   (`1EE9AB0` to `1EEF790` but three functions), `1EE4270`, `1EADCF0`,
>   `1EA6B20`, `1EC6180`, `1ED3900`, `1EABAC0` and `1E7D460`; every overlay
>   body but one function of `gc/mapsects.c`.
> - **Scripts in `workers/p4b/scratch/`** (reusable): `m4b.py
>   list|show|any|fns` (mapping entries of the 4b modules and of any TU),
>   `calls4b.py mods|into|from|who` (who calls what from the 4b modules, by
>   module), `f.sh <maxlines> <path>:<function>…` (one function of the C),
>   `who.sh <function>…` (the C files that mention a function), `alias.sh
>   <function>…` (the Rust item with that `doc(alias)` in the snapshot),
>   `r.sh <name> <command…>` (run into `out/<name>`). The dumps of the read
>   functions are in `out/b1.txt` to `b5.txt`.
> - **Next:** the author's answers to Q-4b-1 to Q-4b-7; then the four
>   group planners, each with this plan as fixed input.
> - **Answers applied (2026-11-18):** the catalog's entries on this plan:
>   P2-37 (T21's `Asker`), P3-21 (the timers' expiry id: `Timers` not
>   generic, §3.1, §3.4, S9), P2-09 (F26's `set_bounce_angle`,
>   `bounce_is_fresh`), P2-28 (F32's `hide_counter`), P4-05 (T27's
>   `GOLIATH`, F28's R-up list). The entries on 4b-1's modules are
>   applied in 4b-1's plans. Open: none here;
>   the record is `wave4/APPLY_A.md`.

## 1. Summary

Wave 4b ports 17 modules, 85 TU parts, 1,063 functions, planned by four
groups (world, motion, camera, game services). This plan fixes what more
than one group touches, what 4a already calls in these modules, and what
the later sub-waves will receive:

- **One state struct and one state trait per module** (§3): `Spatial`
  behind `SpatialState`, `Scene` behind `SceneState`, and so on; a
  module's functions are methods on its state where they need nothing
  else, free functions over `&mut W` where they call out. No function
  touches another 4b module's state.
- **A module boundary is a trait boundary** (R-reach, §5.1): a function of
  one core module calls another core module through that module's
  **service trait** (`SpatialWorld`, `CollisionWorld`, ...), whichever of
  the two is ported first. The service traits are the ones 4a's plans
  already call; this plan gives each one method list (§5.2) and says what
  changes for 4a (§5.2.3). This widens D-27's "calls down the order go to
  the module directly" and is **Q-4b-1**.
- **32 shared types** with ids (§4), and ten records without: the ids of the map, the level and the game's
  flags; the cube, the grid and `CubeRef`; the collision triangle and the
  hit of a query; the zone groups and volumes; `DrawLayer`; the carry
  slots and surface attachments; the timers' slot; the camera's handle.
- **124 shared functions** (§5.4), each with the trait method its callers
  use and a contract from its C.
- **The player's blocks that 4b's modules own** (R-component, §3.3): the
  4b function takes the block beside the world and the player's slot; 4c's
  `Player` holds the block.
- **The vocabulary** (§8): map, level, map record, map section, cube,
  zone bounds (territory, region, sound area), volume, blocker, draw
  layer, pane, view, camera, path, timer, counter.

The shape in one paragraph: each module owns a plain state struct that
the concrete `World` holds as a field and hands out through the module's
state trait; ids into other modules' state are typed values (`CubeRef`,
`MapId`, `GameFlag`, `PathId`, `CameraRef`) that only the owner can
resolve; everything a module wants from another is a method of the other
module's service trait, which the oracle stubs and the `World` forwards to
the ported function.

## 2. What is fixed before this plan

- **Stage F and 4a** (`plans/4a/INTERFACE.md` with §13 to §15): the
  framework's types (`ActorIndex`, `MarkerId`, `Marker`, `CubeProp`,
  `CubePropRef`, the flag newtypes, the component ids), `ActorWorld`, the
  rules R-up, R-bit, R-flag-type, R-lower, R-kinds, R-generic, and the
  pattern of its §5.3. They hold for 4b unless this plan says otherwise.
- **The author's decisions F1 to F3 and F7** (`FABLE_PLANNING.md` §5): the
  functions of `world::manager` and `subsystems::physics` that 4a's plan
  had given to 4a are 4b's (§5.4); `DrawLayer` is `world::scene`'s (T18);
  a marker's handlers are a `MarkerHandlers<W>` value handed out by
  `HandlerWorld::marker_handlers` (where 4b calls a marker's handler, in
  the cube queries of `subsystems::collision`, it copies the value out and
  calls the hook with the world, §5.3 step 5).
- **What 4a calls in 4b** (F7): fixed in what it asks for. §5.2 gives each
  callee one method; §5.2.3 lists the 25 places where a 4a plan's method
  changes its name, its trait or its signature.
- **The order** (`wave4/WAVE4_PLAN.md` §4): 4b is ported in two layers of
  parallel units, B1 (`manager`, `progress`, `scene`, `spatial`,
  `collision`, `physics`, `paths`, `timers`) and B2 (`camera`, `ui`,
  `dialog`, `cutscene`, `effects`, `cheats`, `transit`, `mesh_fx`,
  `triggers`). Under R-reach no plan depends on this order.

## 3. State: where 4b's state lives and how a unit reaches it

Declared in `workers/p4b/scratch/src/state.rs` and `traits.rs`; compiled.

### 3.1 The pattern — fixed

For every module `m` of the 17:

1. **One state struct** holds the module's globals (R-4.1), with public
   fields (O11). It is declared in the module's root file
   (`world/spatial.rs`, or `world/spatial/state.rs` once the module is a
   directory) and is a field of the concrete `World`.
2. **One state trait** `<M>State` with the accessor pair `m()` /
   `m_mut()` (the noun takes `&self`, the `_mut` twin `&mut self`: Q-4a-1).
   Only the module's own functions name it as a bound. An adapter builds
   the state as it builds any other.
3. **Functions:** a function that reads or writes only the module's state
   is a method on the state struct or on the part of it that it touches
   (`CubeGrid::cube`, `GameFlags::get`). A function that calls another
   module, a hook or a lower service is a free function
   `fn name<W: <M>State + …>(world: &mut W, …)`; its bounds name what it
   reaches.
4. **Hooks held in state** (R-generic of 4a): a module whose state holds a
   function of the game (`Collision<W>`: the marker-hit hook; `Dialog<W>`:
   the hooks of who started the dialog) has a state struct generic over
   the world and a state trait with `Self` as the parameter
   (`CollisionState: Sized { fn collision(&self) -> &Collision<Self> }`).
   The timers' expiry hook is an id instead (`TimerExpiry`, 4b-2's T5;
   P3-21, §E Q-5a1-9 (b)): `Timers` is not generic, and `bt_game` maps
   the id to its function (`TimerExpiryWorld::run_timer_expiry`).
   The hook is copied or taken out of the state before it is called with
   the world (§5.3 steps 5 and 6).
5. **Nothing of the module's state is reached from outside the module**
   but through the module's service trait (R-reach, §5.1). Two modules of
   one group follow the same rule (`pattern.rs`, `record_carrier`: the
   cube query of `collision` writes a carry slot of `physics` through
   physics's function).

| Id | Module | State struct | State trait (accessors) | Service trait |
|---|---|---|---|---|
| S1 | `world::manager` | `WorldManager` | `ManagerState` (`manager`) | `ManagerWorld` |
| S2 | `world::scene` | `Scene` | `SceneState` (`scene`) | `SceneWorld` |
| S3 | `world::spatial` | `Spatial` | `SpatialState` (`spatial`) | `SpatialWorld` |
| S4 | `world::transit` | `Transit` | `TransitState` (`transit`) | `TransitWorld` |
| S5 | `world::triggers` | `Triggers` | `TriggerState` (`triggers`) | `TriggerWorld` |
| S6 | `subsystems::collision` | `Collision<W>` | `CollisionState` (`collision`) | `CollisionWorld` |
| S7 | `subsystems::physics` | `Physics` | `PhysicsState` (`physics`) | `PhysicsWorld` |
| S8 | `subsystems::paths` | `Paths` | `PathState` (`paths`) | `PathWorld` |
| S9 | `subsystems::timers` | `Timers` (P3-21: not generic) | `TimerState` (`timers`) | `TimerWorld` |
| S10 | `subsystems::camera` | `Cameras` | `CameraState` (`cameras`) | `CameraWorld` |
| S11 | `subsystems::progress` | `Progress` | `ProgressState` (`progress`) | `ProgressWorld` |
| S12 | `subsystems::ui` | `Hud` | `UiState` (`hud`) | `UiWorld` |
| S13 | `subsystems::dialog` | `Dialog<W>` | `DialogState` (`dialog`) | `DialogWorld` |
| S14 | `subsystems::cutscene` | `Cutscenes` | `CutsceneState` (`cutscenes`) | `CutsceneWorld` |
| S15 | `subsystems::effects` | `Effects` | `EffectsState` (`effects`) | `EffectsWorld` |
| S16 | `world::mesh_fx` | `MeshFx` | `MeshFxState` (`mesh_fx`) | `MeshFxWorld` |
| – | `subsystems::cheats` | none found (the cheat table is ROM content; group 4 confirms) | – | `CheatWorld` |

A group that finds further globals adds them as fields of its module's
struct (as T13 of 4a), never as a second state behind its own accessor.
Whether a state struct is generic is the owner's finding from its hooks;
the three above are fixed.

### 3.2 State inventory: what this plan places — fixed (the owner, the home, the fields other groups read)

| Original | What | Home | Owner |
|---|---|---|---|
| `D_80132DC0` (0x10 bytes) | the world's block: state, map, the map's record, the update and draw switches | `WorldManager::core: WorldCore` (T5) | 1 |
| `D_8012762C`, `D_8012762D` | the level (`gc/level.c` writes it, a leaf of the module) | `WorldManager::level` | 1 (4d completes) |
| `D_80127630` (0x20 bytes) | the game's mode, the warp request, the game's timer: one block with three overlapping views in `core2/1E80A70.c`, used by `session`, `world::manager` and `world::transit` | `WorldManager::game: GameCore` (T31); the warp request `WarpRequest` (T32) is `transit`'s part of it | 1; Q-4b-5 |
| `D_8011A8A0` and `D_8012AAF0` | the map's environment markers (five entries of found cube and three hooks) | `WorldManager`; the hooks by R-hook (§3.4) | 1 |
| `D_801285B0` (the map's models, about 0x1B4 bytes) | two layers, the map sections' part, the tint, the bounds, the last hit's model | `Scene` (the owner declares `MapModel` with `[MapLayerRecord; 2]`); `world::spatial`'s queries of the map (`func_800BEF00` and the others of `1E97EF0`) read the two layers' collision data: they are functions of `world::spatial` by the mapping and reach the layers through `SceneWorld` methods the group names (one group plans both) | 1 |
| `D_80132E80`, `D_80132E9C` | the seven draw lists and the layer drawn now | `Scene::draw_lists`, `Scene::current_layer` | 1 |
| `D_80128770` (sky), `D_8012AA20` (the map tint's fade) | | `Scene` | 1 |
| `D_80128410` (0x48 bytes), `D_80128454` | the cube grid, the per-cube plain counts | `Spatial::grid: CubeGrid` (T10) | 1 |
| `D_80128458`, `D_801284C8`, `D_80128538` | static result lists of the neighbourhood queries | scratch: the queries return a `Vec<CubeRef>` [A: each caller walks the list before the next query; group 1 checks `func_800BDD24`'s caller] | 1 |
| `D_8012AE80`, `D_8012AE98`, `D_8012AF60` | the zone bounds: three lists of groups, the sets' switches, the volume pool | `Spatial::zones: ZoneBounds` (T14 to T17) | 1 |
| `D_80127938`, `D_8012795C` | the vertices and colours of the triangle the last query hit | `Spatial::last_hit: LastHit` | 1 |
| `D_801277A0`, `D_80127990`, `D_8012798C` | the cell list, the 64-entry cache and the candidate chunks of a query | scratch of one query (locals, a `Vec`); the chunk list's ageing is dropped (D-20) | 1 |
| `D_80132EA0` | the nearest-prop search's state | `Spatial` (the search is started, fed per cube and read by three calls of `gc/cubesearch`, 4d: it stays state) | 1 |
| `D_8012B360` | the prop counts per grid layer | `Spatial` | 1 |
| `D_80127040` +0x10 | the stack of return points | `Transit::return_points` | 1 |
| `D_8012B020` | the trigger kinds the map has | `Triggers::kinds_present` | 1 |
| `D_8011B680`, `D_8011B7C0` | the two tables of trigger handlers | R-hook: an enum with `match` in `world::triggers` | 1 |
| `D_8012AA40` (8 providers, the end, the hit's owner) | the collision providers | `Collision::providers: Vec<CollisionProvider>` (T22), `Collision::hit_owner` | 2 |
| `D_8012AE70` | who asks the collision | `Collision::querier: CollisionQuerier` (T21) | 2 |
| `D_80132DD0`, the first two words | the hook called when a query hits a marker, and its argument | `Collision::on_marker_hit` | 2 |
| `D_80132DD8` to `D_80132E78` | the eight carry slots (the same block's tail) | `Physics::carry: [CarrySlot; 8]` (T24) | 2 |
| `D_8012C020` | the pool of surface attachments, blocks of four | `Physics::attachments` (T23); the id is 4a's `SurfaceAttachmentId` | 2 |
| `D_80136EC0` | the pool of path followers (0x48 bytes) | `Paths::followers`; the id is stage F's `PathFollowerId` | 2 |
| `D_8012BE70` (about 0x1AC bytes), `D_8012C014` | the path registry and its focus entries | `Paths` | 2 |
| `D_8012B030` (9 × 0x20 bytes and two sound bytes) | the game timers | `Timers::slots` | 2 |
| `D_801276D0` | the view slots: per player slot a quadrant, a pane, a view and a camera | `Cameras` (the owner declares the slot; a camera is named by `CameraRef`, T26) | 3 |
| `D_8012CF90` (10 × 0x7C bytes) | the camera shakes | `Cameras` | 3 |
| `D_80119540` | the camera node database | `Cameras` | 3 |
| `D_80137340`, `D_80137372` | the sizes of the dynamic camera's components | dropped with the block layout (D-20): the components are fields | 3 |
| `D_8011B990`, `D_8012C770`, `D_8012C780`, `D_8012C78C` | the six blocks of game flags | `Progress::flags: GameFlags` | 4 |
| `D_8012C7A0` | the play time per level | `Progress` | 4 |
| `D_8012B430` to `D_8012B432` | the expression the dialog asks of its speaker | `Dialog` (three fields, S13) | 4 |
| `D_801288B0` | the dialog's block | `Dialog` | 4 |
| `D_80127090`, `D_8011AFB0`, `D_8012B2C0`, `D_80123880` | the health display's bytes, the counters, the slot map, the counter slots | `Hud` | 4 |
| `D_80136ED0`, `D_80136ED4` | the pool of an actor's mesh effects (id: stage F's `MeshFxId`), the list of the effect that runs | `MeshFx` | 4 |
| `D_80135483` | the number of bounce effects (P4-07: Q-4dL6-4) | `MeshFx::bounce_count` | 4 |

### 3.3 R-component: the player's blocks that 4b's modules own — fixed

Three TU parts of 4b work on a block of the player (`PlayerState` holds a
pointer to each; ARCHITECTURE §4.1 makes them fields of `Player`):

| Player offset | Bytes | Module | Type (declared by) | TU |
|---|---|---|---|---|
| +0x2C | 0x1C | `subsystems::camera` | `RegionTracker` (group 3) | `core2/1E6A480.c` |
| +0x38 | 0x40 | `subsystems::camera` | group 3 names it (the player's camera control: zoom, mode) | `core2/1E7D460.c` |
| +0xBC | 0x1C | `world::spatial` | `WorldBoundsCheck` (group 1) | `core2/1E72180.c` |

- The 4b function takes the block beside the world and the player's slot:
  `fn name<W: …>(world: &mut W, player: PlayerSlot, block: &mut Block, …)`
  (`pattern.rs`, `track_region`). 4c's `Player` holds the block as a
  field; 4c's caller copies it out, calls and stores it back (the kit's
  rule of 4a §4.6), since the function may reach the player through the
  world.
- Everything else of the player is a `PlayerWorld` up-call keyed by the
  slot. Where the original passes the `PlayerState` on to a function of the
  player (`func_8009C128(player, …)`), the method takes the slot and the
  adapter passes the slot's player object.
- The adapter maps the block from the pointer the player holds.
- A further block that a group finds (the functions of `1E78BF0` take the
  player, too) follows the same rule; the group states it in its plan.

### 3.4 R-hook: function pointers in 4b — fixed

| The original keeps | Examples | In Rust |
|---|---|---|
| a table of its initialised data that names functions | the trigger handlers (`D_8011B680`, `D_8011B7C0`), the camera's mode table (`D_801247A0`) and component table (`D_80124950`), the physics steps (`D_80124714`), the mesh effects' kinds (`D_80124440`), the environment markers' hooks (`D_8011A8A0`) | an enum of the named entries and a `match` in the owning module (R-4.3); an arm that leaves the module calls the other module's service trait. The table itself is not copied (R-1.10): which index is which entry is the enum's conversion, taken from the C that defines the table |
| a function stored at run time by a caller | the collision's marker-hit hook, a dialog's three hooks, the nearest-prop search's filter, the timed calls of `bt_core::time` | a `fn` value generic over the world, in the form stage F fixed for kinds (`Option<fn(&mut W, …)>`), held in generic state (§3.1 point 4); the oracle sees it as a callback stub (I19). A timer's expiry hook and argument are the exception (P3-21): an id, `TimerExpiry`, that a kind compares and `bt_game` maps to the function; the adapter maps the hook's address to the id |
| a closed set of registrations | the collision providers: two in the whole game (`core2/1E97EF0.c` registers the map, `gc/cubeDll` the cube props) | an enum (`CollisionProvider`, T22, O2) |

## 4. Types (ids T…)

All declarations are in `workers/p4b/scratch/src/types.rs` and `state.rs`
and compile. "Owner" is the group whose unit declares and ports the item;
the others, 4a and the later sub-waves use it. Fields named
`unknown_<offset>` are placeholders (L1): the table says who names them.

### 4.1 The ids — fixed

| Id | Type | Original | Home | Owner | Used by | Rule |
|---|---|---|---|---|---|---|
| T1 | `MapId(pub u16)` | `map_e` (`include/maps.h`); `D_80132DC2`; the catalogue's `MapId` | `world::manager` | 1 | all, 4a | O2: a newtype with constants named after the header; the callers compare and pass it on |
| T2 | `LevelId(pub u8)` | `D_8012762C` | `world::manager` | 1 | 2, 4, 4a (`current_level`) | O2: the play time tests a range of it |
| T3 | `WorldState(pub i16)` | `D_80132DC0`, the first halfword | `world::manager` | 1 | 2, 4, 4a | O2: `HELD` (1: the actors are not updated) and `PLAYING` (2); other values pass |
| T4 | `MapOptions(pub u32)` | the mask `_gcsectionDll_entrypoint_3` tests | `world::manager` | 1 (the leaf `map_table` is 4d's) | 3, 4a | O2: a bit set; R-bit names the bits (§5.5) |
| T6 | `MapRecordRef(pub u16)` | the map's record in the map table (`D_80132DC4`; the result of `_gcsectionDll_entrypoint_2`) | `world::manager` | 1 | 3 | O14: the table and an index |
| T7 | `GameFlag(pub u16)` | `flag_e` (`include/gameflags.h`); the catalogue's `GameFlag` | `subsystems::progress` | 4 | all, 4a | O2; O5: the original takes an `int`, Q-4b-6 |
| T8 | `CubeRef(pub i32)` | a pointer to a cube; the cube's id | `world::spatial` | 1 | 2, 3, 4a (stage F's provisional `CubeRef(u32)`) | O4: one "outside" (`OUTSIDE`, id -1); `from_id` takes every negative id as outside, as `func_800BDB9C` |
| T18 | `DrawLayer(pub u8)` | the index of a draw list, 0 to 6 | `world::scene` | 1 | 4a (F2) | O2; `COUNT` is 7 |
| T19 | `DrawLayerMask(pub u8)` | bits 8 to 1 of the marker's word +0x28 | `world::scene` | 1 | 4a (the marker's view returns it) | O3 |
| T20 | `MapLayer` (enum: `Opaque`, `Translucent`) | the index of a map model record | `world::scene` | 1 | – | O2: closed, the callers pass 0 and 1; group 1 confirms from `gc/mapDll` |
| T25 | `PathId(pub i32)` | the index of a path, -1 for none | `subsystems::paths` | 2 | 4a (group 2's `find_path_*`, `path_parameter`) | O4 |
| T26 | `CameraRef(pub u8)` | a pointer to a camera's controller | `subsystems::camera` | 3 | 4a (group 3's `camera_of`, `fix_camera`), 4c | O14: the view slot that holds the camera; the slot is the player's slot |
| T27 | `TimerSlot(pub i32)` | the index of a timer, 0 to 8 | `subsystems::timers` | 2 | 4, 4c, 4d T3 | O2; `AIR` (1), `GOLIATH` (2; P4-05, Q-4dT3-9) |
| T28 | `DialogId(pub u32)` | the first word `func_800C0534` takes | `subsystems::dialog` | 4 | 4a | O2 |
| T29 | `Cheat(pub i32)` | the row of the cheat table | `subsystems::cheats` | 4 | 2, 4a | O2 |
| T30 | `HudItem(pub u32)` | an item's number, 0xC0 and up | `subsystems::ui` | 4 | 2 | O2 |

Ids of 4a that 4b's pools are keyed by, used as they are: `MeshFxId`,
`PathFollowerId` (stage F's `components.rs`), `SurfaceAttachmentId`
(group 1 of 4a), `PlayerSlot` (group 3 of 4a, `actors::player`),
`NodePropRef`, `CubePropRef`, `PropRange` = `bt_core::collections::RunHandle`
(group 2 of 4a).

### 4.2 The cube grid — fixed

```rust
/// T9. A cube (8 bytes): the ranges of its node props and of its props.
pub struct Cube { pub nodes: RunHandle /* +0, +2 */, pub props: RunHandle /* +4, +6 */ }

/// T10. `D_80128410` (0x48 bytes) and its two arrays.
pub struct CubeGrid {
    pub cubes: Option<Vec<Cube>>,   // +0x00; x fastest, then y, then z
    pub min: IntVec3,               // +0x04
    pub max: IntVec3,               // +0x10
    pub strides: [i32; 2],          // +0x1C: of y and of z, in cubes
    pub cube_count: i32,            // +0x24
    pub dimensions: IntVec3,        // +0x28
    pub outside: Cube,              // +0x34
    pub cube_size: i16,             // +0x3C
    pub outside_plain_nodes: u8,    // +0x3E
    pub inverse_cube_size: f32,     // +0x40
    pub plain_nodes: Vec<u8>,       // +0x44: one count per cube
}
```

- A cube is reached by `CubeRef`; no pointer to a cube exists. The marker's
  halfword +0x1C is the id (`CubeRef::id`). The adapter derives a cube's
  address from the id (the array's start plus eight times the id; the
  field +0x34 for `OUTSIDE`).
- 4a's props reach a cube's ranges through `SpatialWorld::node_range` and
  `prop_range` (and their `_mut` twins) and its plain count through
  `plain_node_count_mut` (`func_800BE5C4`), as group 2 of 4a planned.
- The cube's two halfwords of each range are a `RunHandle` of 4a's
  `CubeProps` pools: the grid holds the handles, the framework the pools.

### 4.3 Collision geometry and the hit of a query — fixed

```rust
/// T11. The flags of a triangle, and the mask of flags a query skips.
/// 4b-1 names the bits (P2-29): `TWO_SIDED`, `WATER`, `ALL_MATERIALS`,
/// `BOUNCY`, `WATER_SURFACE`, `CAMERA_IGNORED`, `CAMERA_SKIPPED`, `HOT`
/// (`4b/g1/spatial_collision_list.md` T1); `CollisionTriangle::current_id`
/// reads bits 30..27 (P2-81).
pub struct SurfaceFlags(pub u32);
/// T12. A triangle of a model's collision list (0xC bytes).
pub struct CollisionTriangle { pub vertices: [u16; 3], pub unknown_06: i16, pub flags: SurfaceFlags }
/// T13. What a query hit.
pub struct TriangleHit { pub index: u32, pub triangle: CollisionTriangle }
```

- Every query of the original returns a pointer to the triangle it hit, or
  NULL. In Rust it returns `Option<TriangleHit>`: a copy of the triangle
  and its index in its collision list (O14; O6: the result is returned).
  The adapter derives the address from the list of the model that was hit
  and the index. The callers read the flags, the carry code reads the
  vertex indices (`func_800D8B80`), and the camera's clip planes and
  `func_800FB508` copy the record: none writes through the pointer.
- A query's in-out arguments stay as the original has them: `to: &mut
  Vec3` is the segment's end and becomes the hit point, `normal: &mut
  Vec3` receives the normal (O6: the original passes both on to the
  provider, whose stub the oracle compares as object references, D7).
- `unknown_06` is named by group 1 (owner of T12) from the readers it
  finds; a group that reads it first raises a question against this plan.
- **The collision list and the vertex list of a model** are data of
  `bt_assets::model` (the list's header, cells and triangles are ROM
  content). `world::spatial`'s queries take them by 4a group 1's
  provisional handles (`ModelSectionRef` for the list, `VertexBufferRef`
  for the vertices) in a `PlacedModel<'a>` (the list, the vertices, the
  position, the rotation, the scale; owner 1). `subsystems::collision`'s
  `PosedModel<'a>` (a model's hit volumes as an actor shows it; 4a group
  3's type) is owned by group 2, which completes it (the fifth argument of
  `func_800B1F8C` is missing in group 3's form).

### 4.4 Zone bounds — fixed

```rust
/// T14. The three lists of `D_8012AE80`.
pub enum ZoneList { Territories = 0, Regions = 1, SoundAreas = 2 }
/// T15. A cylinder (0x18 bytes).
pub struct ZoneVolume {
    pub centre: Vec3,        // +0x00
    pub whole_radius: i16,   // +0x0C
    pub half_height: i16,    // +0x0E
    pub radius: f32,         // +0x10
    pub flags: u32,          // +0x14 [O3]: bits 19..17 the kind (regions, sound areas), bit 16 the wall probe (territories)
}
/// T16. A group (0x1C bytes).
pub struct ZoneGroup {
    pub packed: u32,         // +0x00 [O3]: bits 31..9 the number of volumes, bit 8 the switch, bits 7..0 the number of blockers
    pub centre: Vec3,        // +0x04
    pub radius: f32,         // +0x10
    pub set: i32,            // +0x14
    pub volumes: RunHandle,  // +0x18: the volumes, then the blockers, in the volume pool
}
/// T17. The group and volume a caller was last found in, -1 for none.
pub struct ZoneCursor { pub group: i32, pub volume: i32 }
```

- 4a group 3's `TerritoryVolume` (`kit::route`, three fields) is
  `ZoneVolume`; the six territory getters hand out copies.
- `ZoneCursor` stays an in-out argument (`&mut`): it is the caller's state
  between queries (the player's `RegionTracker` holds one), and the
  original writes both words on every path (O6 does not apply: no result
  is replaced).
- Group 1 names the views of `packed` and `flags` (R-bit: it decides on
  them); `territory_volume_has_walls` is the one view another group reads.

### 4.5 The world's blocks — fixed (T5, T31, T32)

`WorldCore` (T5, `D_80132DC0`): `state: WorldState` (+0x00), `map: MapId`
(+0x02), `map_record: Option<MapRecordRef>` (+0x04), `unknown_08: i16`
(named by group 1; `func_800EA090` hands it out to the player's set-up,
`ch/warppad` and others), `update_enabled: i16` (+0x0A), `draw_enabled:
i16` (+0x0C; both O1: the setters store the low halfword of an `int`),
`unknown_0e: u16` (group 1).

`GameCore` (T31, `D_80127630`, 0x20 bytes) and `WarpRequest` (T32, its
+0x10 to +0x18): declared by group 1 in `world::manager`. Named here:
`mode: i16` (+0x02), `warp.map: MapId` (+0x10), `warp.pending: u8`
(+0x12), `warp.entrance: u8` (+0x13), `warp.transition: u8` (+0x14).
Placeholders: `unknown_00` and `unknown_19` (+0x19 to +0x1F) are named by
`bt_game::session` when it is ported; `unknown_04` (+0x04 to +0x0F: a lock
halfword at +0x06, the game's timer at +0x08) and the rest of the warp
request by group 1's transit unit. Q-4b-5 asks who owns the block.

### 4.6 Shared records — fixed (names and owners)

| Id | Type | Original | Owner | Used by |
|---|---|---|---|---|
| T21 | `CollisionQuerier { mode: i16, asker: Asker }` (O2 for `mode`: the setter stores what it gets; 1 is a player, whose slot `asker` then holds); `Asker { None, Player(PlayerSlot), Actor(ActorIndex) }` (P2-37, O14: the mode tells the two readings apart; an `i32` until wave 5 was the planner's choice) | `D_8012AE70`; `func_800CB840`, `func_800CB854`, `func_800CB870` | 2 | 4c (the player's physics sets it), wave 5 |
| T22 | `CollisionProvider` (enum: `Map`, `CubeProps`) | the four functions of a provider | 2 | 1 (registers the map) |
| T23 | `SurfaceAttachment { weights: [f32; 2], point: Vec3, vertices: [i16; 3], active: bool }` (0x1C bytes; O1: every writer stores 0 or 1 and the one reader tests it) | `core2/1EB2130.c` | 2 | – (4a holds the block's id) |
| T24 | `CarrySlot { contact: Vec3, carrier: Option<MarkerId>, triangle: Option<TriangleHit> }` (0x14 bytes; the third word is the hit the query returned: O14) | `D_80132DD8` | 2 | – |
| – | `Timer` (0x20 bytes): `time`, `enable_count: i8` (a count: the timer runs while it is above 0), `paused: u8`, `held: u8` (O1: the setters store their argument), `on_expiry: Option<(TimerExpiry, i32)>` (P3-21: an id, 4b-2's T5) | `D_8012B030` | 2 | 4 (`hold_timer`), 4c (the air meter is timer 1) |
| – | `DialogHooks<W>` (three optional hooks, `Copy`: the close hook, the second and the third function `func_800C0534` takes; group 4 names the last two from `gc/dialog/exec`) | arguments 5 to 7 of `func_800C0534` | 4 | 4a (`start_dialog`), 4c |
| – | `DrawEntry { prop: CubePropRef, distance_squared: i32 }` (8 bytes) | the elements of `D_80132E80`'s lists | 1 | – |
| – | `GameFlags { word: u32, blocks: [Option<Vec<u8>>; 3], global: [u8; 12], extra: [u8; 6] }` | the six flag blocks | 4 | – (others ask through `ProgressWorld`) |
| – | `RegionTracker`, `WorldBoundsCheck` | the player's blocks (§3.3) | 3, 1 | 4c holds them |

Catalogue entries (`mapping/types.toml`): the enums `MapId` and `GameFlag`
exist and get the Rust type; every other type of this section is new
(grepped: none of `Cube`, `CubeGrid`, `CollisionTriangle`, `ZoneGroup`,
`ZoneVolume`, `DrawLayer`, `CarrySlot`, `WorldCore`, `GameCore` has an
entry; the TU-local views named in §3.2's originals become their aliases).

## 5. Functions and world traits (ids F…)

### 5.1 R-reach: how a 4b function reaches the rest — fixed (Q-4b-1)

| The callee is | Reached by |
|---|---|
| in the same module | a direct call |
| in another module of the game core (4b, or later: 4c, 4d), whichever is ported first | the callee module's **service trait** (an up-call method, stubbed by the oracle) |
| in a leaf of a core module (`world::spatial::prop_search`, `subsystems::camera::modes::…`) | the root module's service trait (R-up of 4a: the module of the name decides) |
| `actors::framework` (4a): its state (`Actors`, `Markers`, `CubeProps`, the flag views, a function whose only bound is `ActorWorld`: the messages, the array, the markers' readers) | directly, through `ActorWorld` (D-27; the actors and markers are the ids every module passes around) |
| `actors::framework`: a function with further bounds (it makes up-calls of its own: resources, models, the frame's entry points, the kit) | the service trait `FrameworkWorld` (F40) |
| `bt_game::session`, `collectibles`, `subsystems::combat`, `subsystems::minigame` | their service traits (`SessionWorld`, `CollectiblesWorld`, `CombatWorld`, `MinigameWorld`, as 4a) |
| a lower crate | R-lower of 4a (direct for `bt_core`; the service traits `ModelWorld`, `SoundWorld`, `ParticleWorld`, `GfxWorld`, `MusicWorld`, `LightingWorld`, `ModelRenderWorld`, `SpriteWorld` and, new, `ViewWorld` for the rest; `EngineWorld` for the lower crates' state) |
| a kind, a hook, a handler | the hook value (R-kinds, R-hook) |

Why the service trait also for a module that is ported earlier:

1. **The units of 4b are ported in parallel layers**; a call into a module
   of the same layer is a stub in any case. With "direct when ported
   earlier" the form of a call would depend on the layer of the callee.
2. **The oracle compares the call log at the stub** (R-7.4). A direct call
   makes the unit's test run the callee and stub the callee's callees: the
   camera's tests would need the map's collision data, the world's update
   would run the whole actor loop. With a service trait a unit's adapter
   builds the unit's own state and stubs what the unit calls.
3. **The state stays the module's**: no unit names another module's
   struct, so the groups cannot disagree about it.
4. Cost: the concrete `World` forwards each method to the ported function
   (one line each); the integration of two modules is not seen by a unit's
   oracle test, only by the game's own runs.

- **R-up (as 4a, with one addition):** a group adds a method to a service
  trait for each callee it needs; before it does, it greps this plan, the
  4a plans and the other groups' plans for the original's name. A method
  this plan fixes (§5.2) is not renamed; a missing one is added by the
  group that first needs it, and a second group that needs the same callee
  uses that name (a question against this plan if the two plans are
  written at the same time and differ).
- **One method per callee.** Where a caller makes two calls of which the
  first only fetches what the second works on, one method stands for both
  (the precedent of `PathWorld::path_focus`); the method's row says so and
  the adapter logs both stubs.
- **State, not a call:** a method that stands for a read of a global
  (`ManagerWorld::current_level`, `SpatialWorld::prop_range`) takes
  `&self`, is documented as "state, not a call" and is not logged.

### 5.2 The traits — fixed (the methods listed; R-up adds the rest)

Declared in `workers/p4b/scratch/src/traits.rs`; compiled. Each service
trait lives in the root file of the module it calls into (Q-4b-2), has no
supertrait and no `doc(alias)`; every method takes `&mut self` unless it
is state. The state traits are §3.1's.

#### 5.2.1 Service traits into 4b's modules

The method lists, with the original each stands for. "c" marks a method
stage F committed. The contracts are in §5.4.

**F20 `ManagerWorld`** (10): `current_map` (`func_800EA05C`), `map_has`
(`func_800EA068`), `world_state` (`func_800EA09C`), `set_draw_enabled`
(`func_800EA34C`), `current_level` (state: `D_8012762C`), `level_feature`
(`_gclevel_entrypoint_4`), `map_record` (`_gcsectionDll_entrypoint_2`),
`record_has` (`_gcsectionDll_entrypoint_3`), `map_level`
(`_gcsectionDll_entrypoint_4`), `restore_map_state`
(`_cosectionstor_entrypoint_4`).

**F21 `SceneWorld`** (13): `map_has_zones` (c, `func_800BEC1C`),
`environment_zone_at` (`func_800BEC28` and `_glzone_entrypoint_5`),
`environment_zone_flag` (`func_800BEC1C` and `_glzone_entrypoint_4`),
`map_light_state` (`func_800BF8E4`), `far_distance` (`func_800D2F20`),
`map_floor_level` (`func_800BECCC`), `play_bounds` (`func_800BED18`),
`section_value_at` (`func_800BEAAC`), `init_draw_lists`
(`func_800EB70C`), `free_draw_lists` (`func_800EB750`), `clear_draw_lists`
(`func_800EB800`), `add_to_draw_list` (`func_800EB3D0`),
`map_has_lens_flare` (`_chlensflare_entrypoint_0`).

**F22 `SpatialWorld`** (49; Q-4b-4 asks whether it is split):

- the cube grid: `cube_id` (c, `func_800BD948`), `cube_by_id` (c,
  `func_800BDB9C`), `cube_at` (c, `func_800BDBC4`), `cube_id_at` (c,
  `func_800BD97C`), `outside_cube` (c, `func_800BDC44`), `cube_size`
  (`func_800BDC5C`), `cube_at_coordinates` (`func_800BDAD4`), `cube_range`
  (`func_800BD708`), `cubes_around` (`func_800BE3F8`),
  `cubes_around_and_outside` (`func_800BE444`), `node_range`,
  `node_range_mut`, `prop_range`, `prop_range_mut` (state),
  `plain_node_count_mut` (`func_800BE5C4`), `register_cube_zones`
  (`func_800BDD00`), `spawn_placed_actors` (`func_800BDCB8`),
  `finish_cube_setup` (`func_800BDCDC`);
- the prop search (`gc/cubesearch`, 4d): `node_by_placement`,
  `node_and_cube_by_placement` (entry point 17), `props_with_id` (9),
  `props_with_ids` (7), `first_prop_with_id` (14), `nearest_prop` (16);
- the map's geometry: `map_segment_hit` (`func_800BEF00`), `map_sweep_hit`
  (`func_800BF0E0`), `map_ray_hit` (`func_800BF340`),
  `ground_height_below` (`func_800BED50`), `last_hit_vertices`
  (`func_800AAD28`), `last_hit_colours` (`func_800AAAE0`),
  `model_segment_hit` (`func_800AB868`), `model_sweep_hit`
  (`func_800AC848`), `model_sphere_hit` (`func_800AD1AC`),
  `section_holds_point` (`_gcmapsects_entrypoint_5`; was `section_loaded`,
  P2-34), `section_at` (4),
  `section_segment_hit` (`func_800BF704` and entry point 25);
- the zone bounds: `init_zone_bounds` (`func_800CB9B4`),
  `free_zone_bounds` (`func_800CB9D8`), `territory_volume_at`
  (`func_800CC338`), `territory_group_at` (`func_800CBC3C`),
  `territory_group_count` (`func_800CC5E8`), `territory_volume_count`
  (`func_800CC5F4`), `territory_blocker_count` (`func_800CC61C`),
  `territory_volume` (`func_800CC63C`), `territory_blocker`
  (`func_800CC684`), `territory_volume_has_walls` (`func_800CC6CC`),
  `in_region` (`func_800CCDF4`), `region_set` (`func_800CBBC0`),
  `set_region_set_enabled` (`func_800CBB70`).

**F23 `TransitWorld`** (0): no caller outside its group found; R-up.

**F24 `TriggerWorld`** (1): `touch_triggers` (c, `func_800CDFD0`).

**F25 `CollisionWorld`** (7): `segment_hit` (`func_800C6A7C`),
`sphere_hit` (`func_800C6C94`), `segment_hit_with_margin`
(`func_800FAB50`), `short_sweep_hit` (`func_800FB3C0`),
`floor_height_between` (`func_800C696C`), `sphere_hits_model`
(`func_800B1F8C`), `register_provider` (`func_800C6A28`).

**F26 `PhysicsWorld`** (11): `acquire_surface_attachment`
(`func_800D88F8`), `release_surface_attachment` (`func_800D8954`),
`init_carry` (`func_800EA390`), `free_carry` (`func_800EA398`),
`clear_carry_slots` (`func_800EA370`), `record_carried_players`
(`func_800EA45C`), `move_carried_players` (`func_800EA51C`),
`slide_out_of_circle` (`func_8010BFA4`), `set_bounce_angle`
(`_chbounce_entrypoint_2`; P2-09: it writes the spawn angle),
`spawn_with_bounce` (6), `update_bounce` (8; stage F's
`PendingFramework::update_bounce` moves here), `bounce_is_fresh` (P2-09,
L9's `bounce`). L9 adds the rest of its calls by R-up (`set_bounce_yaw`,
`start_bounce`, `spawn_bounce`, `spawn_bounce_as`, `bounce_velocity_mut`).

**F27 `PathWorld`** (11): `init_path_followers` (c, `func_80105410`),
`free_path_followers` (c, `func_80105438`), `path_focus` (c,
`func_80105494` and the follower's focus bits), `release_path_focus` (c,
`func_800D8808`), `release_path_follower` (c, `func_80105634`),
`acquire_path_follower` (`func_8010556C`), `follow_path`
(`func_80105834`), `path_parameter` (`func_800D7520` and
`func_800C82CC`), `find_path_through` (`_glsplinefind_entrypoint_4`),
`find_path_at` (2), `advance_path_clock` (`func_800D8744`). Group 2 of
4a's `set_follower_path`, `path_follower_state` and
`restore_path_follower` are added by R-up with `PathId` and the record of
group 2 of 4b.

**F28 `TimerWorld`** (2): `update_timers` (`func_800CE628`), `hold_timer`
(`func_800CE864`). By R-up (P4-05, Q-4dT3-9): `enable_timer`,
`start_timer`, `timer_display`, `timer_running`, `timer_expired` (4b-2's
F11, F12, F19 to F21); `bt_game` implements `run_timer_expiry`
(P3-21).

**F29 `CameraWorld`** (12): `init_views` (`func_800A8D70`), `free_views`
(`func_800A8F68`), `update_cameras` (`func_800A8E9C`),
`draw_camera_effects` (`func_800A8EF0`), `update_shakes`
(`func_800E1804`), `reset_main_camera` (`func_800A51C0`),
`fix_main_camera` (`func_800A54F8`), `release_main_camera`
(`func_800A5524`), `fix_camera` (`_ncfixposrot_entrypoint_8`),
`snap_player_camera` (`_plcamera_entrypoint_8`), `enter_camera_path`
(`func_800A5550`), `leave_camera_path` (`func_800A5598`).

**F31 `ProgressWorld`** (5): `progress_flag` (`func_800DA298`),
`set_progress_flag` (`func_800DA544`), `clear_progress_flag`
(`func_800DA524`), `replace_progress_flag` (`func_800DA9E4`),
`update_play_time` (`func_800DAE9C`).

**F32 `UiWorld`** (7): `update_health_display` (`func_800A1450`),
`update_counters` (`func_800D2574`), `update_counter_slots`
(`func_800FA2C0`), `show_counter` (`func_800D2498`), `hide_counter`
(`func_800D284C`; P2-28: it slides the counter out), `intro_text_seen` (`_gcintrotext_entrypoint_1`),
`spawn_intro_text` (`_chintrotext_entrypoint_2`).

**F33 `DialogWorld: Sized`** (7): `start_dialog` (`func_800C0534`),
`dialog_active` (`func_800C0638`), `update_dialog` (`func_800C0438`),
`dialog_speaker` (`func_800D52F4`), `dialog_expression`
(`func_800D52A4`), `dialog_line_started` (`func_800D5298`),
`end_dialog_line` (`func_800D5270`).

**F34 `CutsceneWorld`** (6): `in_cutscene` (c, `func_800DB9B0`),
`cutscene_playing` (`_glcutDll_entrypoint_1`), `cutscene_map` (8),
`cutscene_id` (18), `cutscene_runs` (19), `ending_cutscene_runs` (20).

**F35 `EffectsWorld`** (0): no shared callee in the module itself (4a's
calls go to its leaves); R-up.

**F36 `CheatWorld`** (1): `cheat_active` (`func_800D3E40`).

**F37 `MeshFxWorld`** (7): `init_mesh_fx` (c, `func_80105C20`),
`free_mesh_fx` (c, `func_80105C48`), `update_mesh_fx` (c,
`func_801061D8`), `acquire_mesh_fx` (`func_80105DFC`), `release_mesh_fx`
(`func_80106138`), `update_mesh_bounce_before_actors` (`func_800EE718`),
`update_mesh_bounce_after_actors` (`func_800EE748`).

#### 5.2.2 Service traits by which 4b reaches other modules

**F30 `ViewWorld`** (3; `bt_render::camera`, R-lower form 2; Q-4b-3):
`camera_position` (`func_800E3980`; stage F committed it in
`CameraWorld`), `camera_grid_position` (`func_800E3A30`), `camera_yaw`
(`func_800E3A80`). The view the frame draws or updates now. The scene's
culling and the camera's own calls on a view (`bt_render::camera`'s other
functions) are added here by groups 1 and 3.

**F38 `PlayerWorld`** (4c ports the callees): the 4b TUs call 103 distinct
functions of `actors::player` (`calls4b.py into bt_game::actors::player`);
that list is 4c's input (F7). Fixed here are the 11 that two 4b groups
share: `main_player` (`func_800F54E4`), `slot_count` (`func_800F5898`),
`is_present` (`func_800F6438`), `player_position_of` (`func_800F5A00`)
(these four are 4a group 3's names), `slot_in_use` (`func_800F6BE4`),
`player_own_position` (`func_8009C128`: the same position, asked with the
player's object, §3.3), `interrupt_player` (`func_800F7B9C`),
`party_mode` (`func_800F8B88`: the byte as it is), `character_is_parked`
(`func_800F8DA8`), `player_transformation` (`func_800A3274`, without C:
the group that first calls it confirms from the assembly), `camera_of`
(`func_800F5EF8`; 4a group 3's method, the result is `Option<CameraRef>`).

**F39 `SessionWorld`** (`bt_game::session`): fixed here the four that two
groups share: `game_mode` (`func_800A8184`: the halfword as it is),
`in_special_sequence` (`func_800A9C98`; group 2 of 4a's name),
`in_multiplayer` (`func_800D3948`), `player_count`
(`_gcstatusDll_entrypoint_11`).

**F40 `FrameworkWorld`** (new; `actors::framework`, R-reach): 4b calls
about 60 functions of the framework (`calls4b.py into
bt_game::actors::framework`); about half of them are state or have
`ActorWorld` as their only bound and are called directly. Fixed here are
the five that two groups share: `cached_model_of` (`func_80103AA0`),
`vertices_for` (`func_80103CDC`), `model_centre` (`func_80103DFC`),
`marker_bounds` (`func_800EC75C`), `release_stale_resources`
(`func_800FFD10`). Each method has the signature of the 4a function
without the world. The others (`acquire_resources`, `model_of`,
`update_world_objects`, `finish_frame`, the population's three functions,
`turn_towards_and_animate`, `store_floor_hit`, `sphere_centre`,
`vertices_of`, the kit's entry points) are added by the one group that
calls them.

Lower crates two groups share (all ported; §C of the input list):
`bt_core::math` and `bt_core::time` directly (`EngineWorld` for the frame
time, the frame counter, the random numbers, the matrix stack, as 4a);
`bt_assets::cache` and `bt_assets::model` through `ModelWorld` (4a's
names: `cached_asset`, `end_asset_use`, and group 1 of 4a's
`model_section`, `model_vertices`; the three callees 4a has not named,
`func_800BFC34`, `func_800D58CC`, `func_800D6E54`, are named by group 1 of
4b, which calls each first in `world::manager`); `bt_audio::sfx` through
`SoundWorld` (`play_source`, `finish_source`), `bt_audio::music` through
`MusicWorld` (group 2 of 4b names `func_800FC6B0`);
`bt_render::model::mesh_groups` (`_glid_entrypoint_5`, `_6`) through
`ModelRenderWorld` (group 1 names the two methods, group 4 uses them);
`bt_render::effects` (`func_800BCC58`, `func_800C9510`) through a new
`EffectWorld`-style trait of the lower module that group 1 names
(`ScreenEffectWorld` is the name fixed here, so that it is not taken for
`subsystems::effects`' `EffectsWorld`).

#### 5.2.3 What changes for 4a

Where a 4a plan and this plan differ, this plan holds for the method (the
module is 4b's); the 4a plans are corrected with their full plan check.

| # | In the 4a plans | Becomes | Why |
|---|---|---|---|
| 1 | the service traits are declared in `actors/framework/world.rs` | each in the root file of the module it calls into; `world.rs` re-exports the committed ones until 4a's porting moves the imports | they hold the callee's types, and 4b's modules call them too (Q-4b-2) |
| 2 | `SceneWorld` takes `world::scene` and `world::manager` | `ManagerWorld` gets `current_map`, `world_state`, `current_level`, `level_feature`, `map_record`, `map_level`, `restore_map_state` and the map's flag | R-up: one trait per callee module |
| 3 | `section_flag(section, flag) -> bool` (§5.1), `section_flag(flag: i32)` (§5.4, `func_800EA068`) | `ManagerWorld::map_has(options: MapOptions) -> bool` | the "section" of `gc/sectionDll` is the map's record in the map table; "section" is the map section (N4, N5 of §8) |
| 4 | `WorldCore::map() -> MapId`, `WorldCore::state() -> i16` as fields of group 3's `Framework::world_core` | `ManagerWorld::current_map`, `world_state() -> WorldState`; `WorldCore` is `world::manager`'s (T5) | F1 |
| 5 | `current_level(&mut self) -> u8`, `map_record(map) -> i32`, `map_level(map) -> i32`, `restore_map_state(map: i32)`, `cutscene_map() -> i32` | `current_level(&self) -> LevelId` (state), `map_record(MapId) -> Option<MapRecordRef>`, `map_level(MapId) -> LevelId`, `restore_map_state(MapId)`, `cutscene_map() -> MapId` | the typed ids |
| 6 | `CameraWorld::camera_position` (committed), `camera_grid_position`, `camera_yaw` | `ViewWorld`, same methods | the callees are `bt_render::camera`'s (Q-4b-3) |
| 7 | `PlayerWorld::camera_of(slot) -> u32`, `CameraWorld::fix_camera(camera: u32, place)` | `camera_of(slot) -> Option<CameraRef>`, `fix_camera(camera: Option<CameraRef>, place)` | T26 |
| 8 | `SpatialWorld::far_distance` (group 1) | `SceneWorld::far_distance` | `func_800D2F20` is mapped to `world::scene` |
| 9 | `SpatialWorld::floor_below(from, to, normal, filter: u32) -> Option<FloorHit>`; `FloorHit { collision_flags }` (group 1) | `SpatialWorld::map_segment_hit(from, to, normal, skip: SurfaceFlags) -> Option<TriangleHit>`; `FloorHit` goes, the flags are `hit.triangle.flags` | the cast is the map's segment query, not only a floor's; the hit is T13 |
| 10 | `CollisionWorld::cast_ray` (group 1), `segment_hits_geometry(from, to: &Vec3, hit: &mut Vec3, mask) -> bool` (group 3) | `CollisionWorld::segment_hit(from, to: &mut Vec3, normal: &mut Vec3, skip: SurfaceFlags) -> Option<TriangleHit>` | one callee (`func_800C6A7C`); the C writes the hit point into the end and the normal into the third argument |
| 11 | `floor_height_between(position, above, below, filter, height: &mut f32) -> bool` | `-> Option<f32>` | O6: no stop point between the two results |
| 12 | `zone_volume_at(position, group, volume)` (groups 1 and 3) | `territory_volume_at(position, group, first_try: i32) -> i32` | N20: list 0 is the territories; the name matches the six territory getters |
| 13 | `TerritoryVolume` (group 3, `kit::route`) | `world::spatial::ZoneVolume` (T15) | the struct is the zone bounds' |
| 14 | `props_with_id` and the others return `Vec<NodeProp>` (group 3); `nearest_prop(id, found: &mut [Option<NodePropRef>]) -> i32`, `props_near` (group 2) | `props_with_id(id, limit) -> Vec<NodePropRef>`, `props_with_ids`, `first_prop_with_id -> Option<NodePropRef>`, `nearest_prop(position, kind, radius) -> Option<(CubeRef, CubePropRef)>` | §15's names; O14: the search hands out places in the node array, the caller reads the node through group 2 of 4a's `CubeProps::node` |
| 15 | `section_floor_below(…) -> Option<u32>` | `section_segment_hit(…) -> Option<TriangleHit>` | as row 9 |
| 16 | `cube_props(cube) -> Vec<CubePropRef>` (group 3's stand-in) | `SpatialWorld::prop_range(cube)` and group 2 of 4a's `CubeProps::in_range` | the cube holds the range, the framework the props |
| 17 | `CubeRef(pub u32)` (stage F, provisional) | `CubeRef(pub i32)` with `OUTSIDE`, `from_id`, `id` | T8 |
| 18 | `add_to_draw_list(prop, layer: usize, reference)`; `TargetClass` | `layer: DrawLayer`; the marker's view of bits 8 to 1 returns `DrawLayerMask`; `set_target_class` becomes `set_draw_layer` | F2 |
| 19 | `set_progress_flag(flag, on)` (group 2); `ProgressFlag(i32)` (group 3's stand-in) | `set_progress_flag(flag)`, `clear_progress_flag(flag)`; `GameFlag` | two callees (`func_800DA544`, `func_800DA524`); T7 |
| 20 | `clear_carry_slots(framework)`, `record_carried_players`, `move_carried_players` as functions of 4a; the two empty functions as entry points of 4a | `PhysicsWorld` methods, and `init_carry`, `free_carry` for the two empty functions (the original calls them, so the log has them) | F1 |
| 21 | `start_dialog(dialog: u32, options, camera_target, owner, argument: i16)` (group 3) | `start_dialog(dialog: DialogId, options, camera_target, owner, hooks: DialogHooks<Self>, argument)`; `kit::talk` passes no hooks | the callee takes three functions (the player's dialog passes them) |
| 22 | `sphere_hits_model(model, centre, radius, hit_point: &mut Vec3, filter) -> i32` | the fourth argument is `normal` (the callee sets it to the up vector on a hit); `PosedModel` is `subsystems::collision`'s | from the C of `func_800B1F8C` |
| 23 | `cheat_active(cheat: i32)` | `cheat_active(cheat: Cheat)` | T29 |
| 24 | `TimerWorld::call_after(delay, hook)` (group 2, `func_800C9DAC`) | not a method of a 4b trait: the callee is `bt_core::time`'s timed queue (ported, R-lower: direct, the queue through `EngineWorld`) | the mapping; for 4a's plan check |
| 25 | – | `FrameworkWorld` (F40) is new beside 4a's functions, which do not change; `Marker::player() -> PlayerSlot` (§5.5) is a new view on stage F's marker | R-reach; two 4b groups read the bits |

### 5.3 The pattern: how a unit reaches its state, the framework and the others — fixed

Compiled in `workers/p4b/scratch/src/pattern.rs`. `cube_segment_hit` is
the hardest case found (`func_800EA628`: the module's own state, the
framework's state, a hook held in state, a marker's handler, and up-calls
into three modules inside a loop over another module's range).

1. **Another module's state is a value.** `let range =
   world.prop_range(cube);` copies the cube's range; nothing of the world
   is borrowed.
2. **A loop keeps an index**, never a borrow or an iterator over the
   world, across a call that takes the world. The bounds of the loop are
   read before it, as the original reads its end pointer once.
3. **Read into locals:** the framework's state through
   `world.actors()`, `world.markers()`, `world.framework()`; the module's
   own through `world.collision()`. The shared borrow ends before step 4.
4. **Up-calls take the whole world**; after a hook, a handler or a message
   the actor is looked up again (decision A2 of stage F).
5. **A hook held in state is copied out, then called:**
   `if let Some((hook, argument)) = world.collision().on_marker_hit {
   hook(world, marker, argument); }`.
6. **A hook that the call may replace is taken out first** (`update_timers`:
   the original clears the timer's hook before it calls it, so that the
   hook can set a new one): `timer.on_expiry.take()`, then the call, then
   the store that follows in the original.
7. **A write to the module's state** goes through `world.<m>_mut()`, after
   the up-calls of the step; a write to another module's state goes
   through that module's function (`record_carrier`), also inside one
   group.
8. **Stores before a stop point** (O6, O9): as 4a's §5.3 step 7.
9. **A driver** (the world's update `func_800EA170`, the draw pass
   `func_800E9F20`, the map's load and unload) is a list of up-calls in
   the original's order (`update_world`); its only state is the switch it
   tests. Its oracle test is the call log.
10. **A block of the player** is an argument (§3.3, `track_region`).

### 5.4 Shared functions — fixed (the method its callers use, the contract)

Every 4b function that a second 4b group or 4a calls: 124 (the 123 of
sections A and B of the input list, and `func_800C6A28`, which the list
shows without a definition). The owner ports the function as a method on its
state or a free function (§3.1) with the `doc(alias)`; the concrete
`World` forwards the trait method to it; the callers plan against the
trait method. **[D]**: an `int` function without a `return`, a K&R
function that passes on an argument it does not declare, or a result the
C leaves unclear: the owner confirms from the assembly (Q-4a-14) and the
signature stands as written. "Callers": the 4b groups (1 to 4) and 4a.
`skip` is the mask of triangle flags a query ignores.

**Group 1, `world::manager`**

| Original | Method | Contract | Callers |
|---|---|---|---|
| `func_800EA05C` | `current_map(&mut self) -> MapId` | the map of the world's block | 1, 3, 4, 4a |
| `func_800EA068` **[D]** | `map_has(&mut self, options: MapOptions) -> bool` | the map table's test (`record_has`) of the current map's record; the original returns the callee's result register | 1, 3, 4a |
| `func_800EA09C` | `world_state(&mut self) -> WorldState` | the first halfword of the world's block | 1, 2, 4a |
| `func_800EA34C` | `set_draw_enabled(&mut self, enabled: i32)` | stores the low halfword (O1: `i32`, not `bool`; the draw pass tests it against 0) | 1, 4 |

**Group 1, `world::scene`**

| Original | Method | Contract | Callers |
|---|---|---|---|
| `func_800BEC1C` | `map_has_zones(&mut self) -> bool` (committed) | whether the map has a zone set (the word at +0x17C of the map's block is not 0); the same getter is the first call of `environment_zone_flag` | 4a |
| `func_800BEC28` | first call of `environment_zone_at(&mut self, position: &Vec3, previous: u8) -> u8` | the zone model of layer 0, which `_glzone_entrypoint_5` (`bt_render::model::zones`, ported) searches for the point's zone, keeping the previous one while it holds the point | 4a |
| `func_800BF704` | first call of `SpatialWorld::section_segment_hit` | hands out the map's block for `_gcmapsects_entrypoint_25`; no method of its own | 4a |
| `func_800BF8E4` | `map_light_state(&mut self) -> i32` | 0, 1 or 2, worked out once per map from the two layers' light and vertex-colour data and kept (-1 means not yet) | 4a |
| `func_800D2F20` | `far_distance(&mut self) -> i32` | four times the cube's edge (`SpatialWorld::cube_size`) | 4a |
| `func_800BECCC` | `map_floor_level(&mut self) -> f32` | the y of the low corner of the map's bounds, converted to float | 2 |
| `func_800BED18` | `play_bounds(&mut self) -> (IntVec3, IntVec3)` | the low and the high corner of the map block's second box (+0x198, +0x1A4), which the world-bounds check and the camera's clip planes start from; group 1 names the box after `gc/mapDll`'s set-up | 1, 3 |
| `func_800BEAAC` **[D]** | `section_value_at(&mut self, point: &Vec3, value: &mut f32) -> i32` | 0 without map sections; else the map sections' search of the point (`_gcmapsects_entrypoint_6`), which writes a float; the owner names both results (the player's physics and the underwater camera call it) | 3 |
| `func_800EB70C` | `init_draw_lists(&mut self)` | all seven lists absent, the current layer -1 | 4a |
| `func_800EB750` | `free_draw_lists(&mut self)` | frees every list that exists | 4a |
| `func_800EB800` | `clear_draw_lists(&mut self)` | empties every list that exists | 4a |
| `func_800EB3D0` | `add_to_draw_list(&mut self, prop: CubePropRef, layer: DrawLayer, reference: &ShortVec3)` | makes the layer's list on first use (five entries); inserts the prop by its squared whole-unit distance to the reference, the farthest first, a new entry before those of the same distance or nearer | 4a |

**Group 1, `world::spatial`**

| Original | Method | Contract | Callers |
|---|---|---|---|
| `func_800BD948` | `cube_id(&mut self, cube: CubeRef) -> i32` (committed) | -1 for the outside cube, else the index | 4a |
| `func_800BDB9C` | `cube_by_id(&mut self, id: i32) -> CubeRef` (committed) | the outside cube for every negative id | 4a |
| `func_800BD97C` | `cube_id_at(&mut self, position: &IntVec3) -> i32` (committed) | the cube coordinates of the whole-unit position (a float multiplication and a conversion per axis: it can stop; one less for a negative coordinate); -1 outside the grid | 4a |
| `func_800BDBC4` **[D]** | `cube_at(&mut self, position: &IntVec3) -> CubeRef` (committed) | `cube_by_id` of `cube_id_at`; K&R: the position passes through | 4a |
| `func_800BDC44` | `outside_cube(&mut self) -> CubeRef` (committed) | `CubeRef::OUTSIDE` | 2, 4a |
| `func_800BDC5C` | `cube_size(&mut self) -> i32` | the cube's edge in units | 4a |
| `func_800BDAD4` | `cube_at_coordinates(&mut self, coordinates: &IntVec3) -> CubeRef` | the cube of cube coordinates; the outside cube beyond the grid | 2 |
| `func_800BD708` | `cube_range(&mut self, from: &Vec3, to: &Vec3, margin: f32) -> (IntVec3, IntVec3)` | the lowest and highest cube coordinates of the box around both points grown by the margin, clamped to the grid (conversions that can stop); returned (O6: both results are written before any other store) | 2 |
| `func_800BE3F8` | `cubes_around(&mut self, position: &Vec3) -> Vec<CubeRef>` | the cubes with props among the 27 around the position, x fastest | 2, 4a |
| `func_800BE444` | `cubes_around_and_outside(&mut self, position: &Vec3) -> Vec<CubeRef>` | as above, then the outside cube if it has props | 2, 3, 4a |
| `func_800BE5C4` | `plain_node_count_mut(&mut self, cube: CubeRef) -> &mut u8` | the cube's count of plain node props (the grid's own byte for the outside cube) | 4a |
| `func_800BE4C4` | none | re-points the markers of every cube's props after the prop array moved. With `CubePropRef` an index nothing is to re-point (group 2 of 4a, X10); group 1 ports it only if that fails | 4a |
| `func_800BDCB8`, `func_800BDCDC`, `func_800BDD00` | `spawn_placed_actors`, `finish_cube_setup`, `register_cube_zones` (`&mut self`) | wrappers of `gc/cubeDll`'s entry points 0, 5 and 6 with the grid; group 2 of 4a's names, which the 4d planner of `cube_grid` confirms | 4a |
| `func_800BEF00` | `map_segment_hit(&mut self, from: &Vec3, to: &mut Vec3, normal: &mut Vec3, skip: SurfaceFlags) -> Option<TriangleHit>` | the segment against the map sections, the opaque layer and the translucent layer; a hit of the translucent layer wins, and with that layer's collision on and all five material bits in the mask the opaque layer is not asked; on a hit `to` is the hit point, `normal` the unit normal, and the map remembers the hit layer's model | 1, 2, 3, 4a |
| `func_800BF0E0` | `map_sweep_hit(&mut self, from: &Vec3, to: &mut Vec3, radius: f32, normal: &mut Vec3, steps: i32, skip: SurfaceFlags) -> Option<TriangleHit>` | a sphere moved along the segment, against the sections, then the opaque, then the translucent layer; `to` becomes the last free position found by `steps` bisections | 1, 2 |
| `func_800BF340` **[D]** | `map_ray_hit(&mut self, from: &Vec3, towards: &mut Vec3, normal: &mut Vec3, skip: SurfaceFlags, length: f32) -> Option<TriangleHit>` | `map_segment_hit` with the end moved outwards by `length`; on a hit the point moved back by it is written to `towards`. The last parameter is declared an integer and used as a length: the owner confirms its type | 2 |
| `func_800BED50` **[D]** | `ground_height_below(&mut self, position: &Vec3) -> f32` | the floor probe (`func_800BE600`) with the mask of all materials: a cast from 200 above to 2,000 below, then up to 25 longer casts with randomly shifted ends (it draws random numbers); 0 without a hit. Declared without a result | 2 |
| `func_800AAD28` | `last_hit_vertices(&mut self) -> [Vec3; 3]` | the three vertices of the triangle the last query hit | 2, 3, 4a |
| `func_800AAAE0` | `last_hit_colours(&mut self) -> [[u8; 4]; 3]` | its three vertex colours, each float converted to a byte | 4a |
| `func_800AB868`, `func_800AC848`, `func_800AD1AC` | `model_segment_hit`, `model_sweep_hit`, `model_sphere_hit` (`&mut self, model: &PlacedModel<'_>, …`), each `-> Option<TriangleHit>` | the segment, sweep and sphere query against one model where it stands: the query is moved into the model's space (the matrix stack of `bt_core`), and on a hit the end (the centre), the last hit's vertices and the normal are moved back. The sphere query writes its centre | 2 |
| `func_800CB9B4`, `func_800CB9D8` | `init_zone_bounds`, `free_zone_bounds` | wrappers of `gc/boundDll`'s entry points 1 and 2 | 4a |
| `func_800CC338` | `territory_volume_at(&mut self, position: &Vec3, group: i32, first_try: i32) -> i32` | -1 if a blocker of the group holds the point; else `first_try` if that volume holds it; else the first volume that does; else -1 | 2, 4a |
| `func_800CBC3C` | `territory_group_at(&mut self, position: &Vec3) -> i32` | the first territory group with a volume that holds the point; -1 | 4a |
| `func_800CC5F4`, `func_800CC61C` | `territory_volume_count(&mut self, group: i32) -> u32`, `territory_blocker_count(&mut self, group: i32) -> u8` | the two counts of the group's packed word | 4a |
| `func_800CC63C`, `func_800CC684` | `territory_volume(&mut self, group: i32, volume: i32) -> ZoneVolume`, `territory_blocker(&mut self, group: i32, blocker: i32) -> ZoneVolume` | a copy of the volume (the original hands out its address; no caller found that writes through it: the owner checks) | 4a |
| `func_800CC6CC` **[D]** | `territory_volume_has_walls(&mut self, group: i32, volume: i32) -> bool` | bit 16 of the volume's flags; declared without parameters | 2, 4a |
| `func_800CCDF4` | `in_region(&mut self, position: &Vec3, cursor: &mut ZoneCursor, height: i32, kinds: i32) -> bool` | whether a region's volume of the kinds holds the point, trying the cursor's group and volume first and searching again on a miss; the cursor is written on every path | 3 |
| `func_800CBBC0` | `region_set(&mut self, group: i32) -> i32` | the set of a region group | 3 |
| `func_800CBB70` | `set_region_set_enabled(&mut self, set: i32, enabled: i32)` | stores the low byte in the sets' table (O1) | 3 |

**Group 1, `world::triggers`**

| Original | Method | Contract | Callers |
|---|---|---|---|
| `func_800CDFD0` | `touch_triggers(&mut self, marker: MarkerId)` (committed) | if the marker's kind has a trigger kind that the map has: for each trigger node of that kind in the cubes around the marker whose square or diamond holds it, the dispatch `func_800D5318` | 4a |

**Group 2, `subsystems::collision`**

| Original | Method | Contract | Callers |
|---|---|---|---|
| `func_800C6A7C` | `segment_hit(&mut self, from: &Vec3, to: &mut Vec3, normal: &mut Vec3, skip: SurfaceFlags) -> Option<TriangleHit>` | every provider's segment query in the order of registration, each with the `to` the one before left; the last hit is returned and its provider's owner kept (`hit_owner`), cleared at the start | 2, 3, 4a |
| `func_800C6C94` **[D]** | `sphere_hit(&mut self, centre: &mut Vec3, radius: f32, normal: &mut Vec3, skip: SurfaceFlags) -> Option<TriangleHit>` | as above with the providers' sphere query; the owner confirms that no provider writes the centre (the model query of `world::spatial` does) | 2, 3 |
| `func_800FAB50` | `segment_hit_with_margin(&mut self, from: &Vec3, to: &mut Vec3, normal: &mut Vec3, skip: SurfaceFlags, margin: f32) -> Option<TriangleHit>` | `segment_hit` with the end moved outwards by the margin; on a hit `to` is the hit point moved back by it; `to` is untouched on a miss | 2, 3 |
| `func_800FB3C0` | `short_sweep_hit(&mut self, from: &Vec3, to: &mut Vec3, radius: f32, normal: &mut Vec3, steps: i32, skip: SurfaceFlags) -> Option<TriangleHit>` | `None` when the two points are farther apart than the radius; else the providers' sweep (`func_800C6B78`) | 3 |
| `func_800C696C` | `floor_height_between(&mut self, position: &Vec3, above: f32, below: f32, skip: SurfaceFlags) -> Option<f32>` | `segment_hit` from `above` over the position to `below` under it (both added to y); the hit point's y | 4a |
| `func_800B1F8C` | `sphere_hits_model(&mut self, model: &PosedModel<'_>, centre: &Vec3, radius: f32, normal: &mut Vec3, hits: u32) -> i32` | the sphere against the model's hit volumes (spheres, then boxes, then cylinders; in bone space with a skeleton); the hit volume's id, 0 for none; on a hit `normal` is the up vector | 4a |
| `func_800C6A28` | `register_provider(&mut self, provider: CollisionProvider)` | appends a provider (R-4.11: the original has room for eight and does not test) | 1 |

**Group 2, `subsystems::physics`**

| Original | Method | Contract | Callers |
|---|---|---|---|
| `func_800D88F8` | `acquire_surface_attachment(&mut self) -> Option<SurfaceAttachmentId>` | a new block of four attachments, all inactive | 4a |
| `func_800D8954` | `release_surface_attachment(&mut self, attachment: SurfaceAttachmentId)` | gives the block back | 4a |
| `func_800EA390`, `func_800EA398` | `init_carry(&mut self)`, `free_carry(&mut self)` | do nothing | 4a |
| `func_800EA370`, `func_800EA3A0` | `clear_carry_slots(&mut self)` (one item with both aliases: the first only calls the second) | zeroes the contact, the carrier and the triangle of all eight slots | 1, 2, 4a |
| `func_800EA45C` | `record_carried_players(&mut self)` | for each slot with a carrier: the player's position (`player_position_of`, asked and not used), then the attachment of the contact on the carrier's triangle (`func_800D8B80` with the carrier's actor's transform and vertices) | 4a |
| `func_800EA51C` | `move_carried_players(&mut self)` | for each slot with a carrier: the point rebuilt from the moved triangle (`func_800D89C8`); if it holds, the player is moved there, 10 lower (`PlayerWorld::move_to`); the carrier is cleared | 4a |
| `func_8010BFA4` | `slide_out_of_circle(&mut self, position: &mut Vec3, previous: &Vec3, centre: &Vec3, radius: f32) -> bool` | without a horizontal move: the position becomes the previous one, `false`; else the position is put on the circle (2 outside it) opposite the previous position and moved along the tangent by the move's length times the sine of the angle to it, at the previous height; `true` | 4a |
| `func_800D88C0` | none | defragmentation: not ported (D-20); the caller (`world::transit`'s tidy) drops the call | 1 |

`func_800D89C8` and `func_800D8B80` (the two nine-argument functions) are
now called only inside `subsystems::physics`: group 2 plans them.

**Group 2, `subsystems::paths`**

| Original | Method | Contract | Callers |
|---|---|---|---|
| `func_80105410`, `func_80105438` | `init_path_followers`, `free_path_followers` (committed) | make the pool (eight to start) and free it | 4a |
| `func_80105494` | `path_focus(&mut self, actor: ActorIndex) -> u32` (committed) | the focus entry (bits 8 to 6 of the word +0x24) of the actor's follower; 0 without one | 4a |
| `func_800D8808` | `release_path_focus(&mut self, focus: u32)` (committed) | clears the in-use bit of the focus entry; nothing for 0 | 4a |
| `func_80105634` | `release_path_follower(&mut self, actor: ActorIndex)` (committed) | frees the follower, clears the actor's follower id and behaviour bit 4 | 4a |
| `func_8010556C` | `acquire_path_follower(&mut self, actor: ActorIndex)` | a new follower, zeroed: no path, speed 100, the three-bit field at +0x28 all set, one bit from `func_800E6A00`; its id goes into the actor | 4a |
| `func_80105834` | `follow_path(&mut self, actor: ActorIndex)` | a frame of the actor's follower (`func_801054D4`): advance along the path, and a physics step when the follower's top bit is set | 4a |
| `func_800D7520` | first call of `path_parameter(&mut self, path: PathId, point: &Vec3) -> f32` | the path of an id (`None` for -1), which `func_800C82CC` (`bt_core::math::spline_path`) searches for the point's parameter | 4a |
| `func_800D8744` | `advance_path_clock(&mut self)` | keeps the clock's last value and adds 60 times the frame's time (the intro's own time while it runs) | 1 |
| `func_800D8674` | none | defragmentation: not ported | 1 |

**Group 2, `subsystems::timers`**

| Original | Method | Contract | Callers |
|---|---|---|---|
| `func_800CE628` | `update_timers(&mut self)` | only while the world plays: each running timer that its gate allows counts down by the frame's time; at 0 its hook is taken out and called with the slot and the argument, then the timer stops; display and sound follow | 1 |
| `func_800CE864` **[D]** | `hold_timer(&mut self, timer: TimerSlot)` | sets the timer's hold byte to 1; declared without parameters | 4 |

**Group 3, `subsystems::camera`**

| Original | Method | Contract | Callers |
|---|---|---|---|
| `func_800A8D70` | `init_views(&mut self, map: MapId, entrance: i32)` | the number of panes (the players' number if the map's record allows a split screen, else 1), a pane each, all eight view slots empty; `entrance` is not used | 1 |
| `func_800A8F68` | `free_views(&mut self)` | releases the eight slots, then the panes from the last | 1 |
| `func_800A8E9C` | `update_cameras(&mut self)` | a frame of every slot's camera | 1 |
| `func_800A8EF0` | `draw_camera_effects(&mut self, list: &mut DisplayList, pane: i32)` | the draw of every camera whose slot shows in the pane | 1 |
| `func_800E1804` | `update_shakes(&mut self)` | a frame of the ten camera shakes | 1 |
| `func_800A51C0` | `reset_main_camera(&mut self)` | `pl/camera`'s entry point 0 for the main player | 4 |
| `func_800A54F8`, `func_800A5524` | `fix_main_camera(&mut self, place: i32)`, `release_main_camera(&mut self)` | `nc/fixposrot`'s entry points 8 and 9 for the main player's camera | 4 |
| `func_800A5550`, `func_800A5598` | `enter_camera_path(&mut self, node: NodePropRef, marker: MarkerId)`, `leave_camera_path(…)` | the path camera's entry points 5 and 6 for the camera of the player whose marker it is (`Marker::player`); group 3 names the two after `nc/ba/spline` | 1 |
| `func_800A5654`, `func_800A95C4` | none | defragmentation of the node database and of the view slots: not ported | 1 |
| `func_801101C0` | none | the sizes of the dynamic camera's components: dropped with the block layout (D-20); `world::manager`'s map load drops the call | 1 |

**Group 4**

| Original | Method | Contract | Callers |
|---|---|---|---|
| `func_800DA298` | `ProgressWorld::progress_flag(&mut self, flag: GameFlag) -> bool` | the flag's bit in the block its number lies in; `false` outside all six ranges | 1, 2, 3, 4, 4a |
| `func_800DA544` | `set_progress_flag(&mut self, flag: GameFlag)` | sets it; a change of a flag of the global block also sets the "global flags changed" flag | 2, 4, 4a |
| `func_800DA524` | `clear_progress_flag(&mut self, flag: GameFlag)` | clears it, with the same side effect | 2, 4, 4a |
| `func_800DA9E4` | `replace_progress_flag(&mut self, flag: GameFlag, on: bool) -> bool` | the old value; then the store (the argument is only tested: O1) | 1 |
| `func_800DAE9C` | `update_play_time(&mut self)` | outside a pause and with the player present: adds the frame's time to the level's play time, capped | 1 |
| `func_800D3E40` **[D]** | `CheatWorld::cheat_active(&mut self, cheat: Cheat) -> bool` | the progress flag in the cheat's "active" column; no `return` in the C | 2, 4, 4a |
| `func_800DB9B0` | `CutsceneWorld::in_cutscene(&mut self) -> bool` (committed) | the progress flag "cutscene storage active" | 2, 4, 4a |
| `func_800C0534` | `DialogWorld::start_dialog(&mut self, dialog: DialogId, options: u32, camera_target: Option<&Vec3>, owner: Option<MarkerId>, hooks: DialogHooks<Self>, argument: i16) -> u32` (the target `None` where the caller passes none, P2-57) | 0 while the dialog system is off; else what the dialog's interpreter answers (`gc/dialog/exec` entry point 0) | 4a |
| `func_800C0638` | `dialog_active(&mut self) -> bool` | whether a dialog's id is set | 4a |
| `func_800C0438` | `update_dialog(&mut self)` | a frame of the dialog's boxes; in play, starts a queued dialog or runs the interpreter | 1 |
| `func_800D52F4`, `func_800D52A4`, `func_800D5298` | `dialog_speaker(&mut self) -> i32`, `dialog_expression(&mut self) -> i32`, `dialog_line_started(&mut self) -> bool` | the speaker's halfword; the expression plus one, 0 for none; the line-started byte (the byte as a test: group 4 checks O1 against the one setter) | 4a |
| `func_800D5270` | `end_dialog_line(&mut self)` | clears the line-started byte | 1 |
| `func_800A1450` | `UiWorld::update_health_display(&mut self)` | a frame of the health display's requests | 1 |
| `func_800D2574`, `func_800FA2C0` | `update_counters(&mut self)`, `update_counter_slots(&mut self)` | roll each shown counter towards its value; count the slots' hide timers down and move them | 1 |
| `func_800D2498` | `show_counter(&mut self, item: HudItem, value: u32, extra: u32)` | sets the item's value (also as the shown value) and extra, then shows it | 2, 4 |
| `func_800D284C` | `hide_counter(&mut self, item: HudItem) -> bool` (P2-28; was `counter_shown`) | slides the item's counter out; whether it did (the item has a slot and the slot is shown) | 2, 4 |
| `func_80105C20`, `func_80105C48` | `MeshFxWorld::init_mesh_fx`, `free_mesh_fx` (committed) | make the pool; release every live instance | 4a |
| `func_80105DFC` | `acquire_mesh_fx(&mut self, actor: ActorIndex)` | if the actor has none: an instance for its model's mesh groups, one effect per mesh id; none, and the id 0, without mesh groups | 4a |
| `func_80106138` | `release_mesh_fx(&mut self, actor: ActorIndex)` | ends every effect of the actor's instance and frees it | 4a |
| `func_801061D8` | `update_mesh_fx(&mut self, actor: ActorIndex)` (committed) | with the model in the cache: binds the instance to the actor's vertex buffers and, if the actor was drawn and is not blocked, runs each effect | 4a |
| `func_800EE718`, `func_800EE748` | `update_mesh_bounce_before_actors`, `update_mesh_bounce_after_actors` | while the mesh bounce runs: its entry points 6 and 7 | 1 |
| `func_800C075C`, `func_800C08C0`, `func_800FA608` | none | defragmentation of the dialog's, the pause menu's and the counters' handles: not ported | 1 |

Functions of leaves that 4a calls through 4b's traits (4d ports them; the
methods are fixed in §5.2): the cube search's entry points 7, 9, 14, 16
and 17, the map sections' 4, 5 and 25, the map table's 2, 3 and 4, the
level's 4, the map state store's 4, the cutscene director's 1, 8, 18, 19
and 20, the path finder's 2 and 4, the bounce's 2, 6 and 8, the fixed
camera's 8, the player camera's 8, the intro text's 1.

### 5.5 Flag words and bit fields two groups share — fixed (who names; the readers found)

R-bit and R-flag-type of 4a hold. Bits are counted from the word's bit 0.

| Word | Bits | Named by | Readers found |
|---|---|---|---|
| `SurfaceFlags` (a triangle's +0x08, a query's mask) | 12..8, the material | 2 (`func_800C84B0` decides on it: the surface kind) | 1 (the map query treats a mask of all five as "the translucent layer only"), 4a (the floor probes pass it) |
| | 16, two-sided | 1 (the query flips the normal) | – |
| | 17 | 2 (`func_800C84B0`: its own surface kind) | 3 (the underwater camera's cast) |
| | 17 and 5 together: water | 1 (the collision list counts them) | 4c (the ground tracker), 3 |
| | the camera's masks (three constants of bits 23, 22, 18, 17, 5) | each bit by the group that decides on it; group 3 composes its masks from the named bits and names the unnamed ones | 3 |
| `CubePropFlags` (4a group 2's, +0x0A of a cube prop) | 0 marker, 1 model, 4 enabled | 4a group 2 (named) | 1 (the draw collect, the nearest-prop search), 2 (the cube queries) |
| | 3 (`solid`, 4a group 2) | 4a group 2 | 2 **sets** it for a model prop with collision geometry; 1 reads it for the draw layer of a prop without a marker (layer 1 if set). Both use group 2's view; if the scene's use means something else, a question against 4a's table |
| Marker +0x18 (halfword) | 0, has an actor | stage F | 2 (the cube queries) |
| Marker +0x1A (halfword) | 15..5: the player's slot of a player's marker | `Marker::player() -> PlayerSlot`, fixed here; declared by the first 4b unit that reads it; 4c, which writes it, confirms | 3 (the path camera), 4 (the player's dialog) |
| Marker +0x24 | 31..22, the marker's kind | stage F (`MarkerPacked`) | 1 (the triggers) |
| Marker +0x28 | 9, `collidable` | stage F / 4a group 3 | 2 (the handler dispatch of `1EC3810`, 4a's part) |
| | 8..1, `DrawLayerMask` | 1 (T19) | 4a |
| Actor lifecycle +0x64 | 17, `pending_delete` | stage F | 2 (the cube queries skip such actors) |
| Actor territory +0x70 | 24, 3 | stage F, 4a group 1 | 4 (`update_mesh_fx`: the second vertex buffer; the reset) |
| Actor behaviour +0x74 | 4, `alternative_update` (Q-4a-10: three readers) | stage F | 2 **clears** it when a path follower is released (a fourth user: it uses stage F's setter) |
| | 22 | 4 (`update_mesh_fx` decides: the effects do not run) | – |
| Actor activity +0x7C | 12, drawn this frame | 4a group 1 | 4 (`update_mesh_fx`) |
| `MapOptions` | the bit that says the actors are drawn without the cube walk | 1 | – |
| | the bit that allows the split screen | 3 | – |
| | the others (the health display's, ...) | the group that decides on each; the table is 4d's | – |
| `WorldState` | 1, 2 | 1 (T3) | 2 (timers), 4a |
| `GameCore::mode` | 2 to 5 | `bt_game::session`; until then group 1 names the constants it tests | 4 (`!= 4`, `== 3 or 5`) |
| `ZoneGroup::packed`, `ZoneVolume::flags` | T16, T15 | 1 | 4a (`territory_volume_has_walls`) |
| `GameFlag` constants | the flags a unit tests | each group, in one `impl GameFlag` block in `subsystems::progress`, after a grep for the value (as N33 of 4a for messages); named after the header where it has a name | all |

## 8. Names (ids N…) — fixed

One word per concept across the four groups; 4a's §8 holds, and where 4b
meets a word of 4a the row says so.

| Id | Concept | Word | Not |
|---|---|---|---|
| N1 | one loadable place of the game (`map_e`) | **map** (`MapId`) | level, scene, section, world |
| N2 | the group of maps of one world of the game (`D_8012762C`) | **level** (`LevelId`) | world, section |
| N3 | everything the game simulates and draws while a map is loaded (`D_80132DC0`, `core2/1EC3810.c`) | **world** (`WorldCore`, `WorldState`) | scene, level |
| N4 | a map's row in the map table (`gc/sectionDll`) | **map record**; its bit set the **map options** | section, map info |
| N5 | a part of a map's model that is loaded on its own (`gc/mapsects`) | **map section** (short: section) | sector, chunk, zone |
| N6 | one of the two models of a map | **layer** (`MapLayer`: opaque, translucent) | record, model (alone) |
| N7 | a cell of the prop grid | **cube**; the whole is the **grid**; the cell for what lies outside it is the **outside cube** | cell, chunk, sentinel, global cube |
| N8 | a cell of a model's collision list | **cell** | cube, geo |
| N9 | a cube's part of a prop array | **range** (4a group 2's N50) | list, run |
| N10 | the three lists of groups of cylinders of a map (`core2/1EA5180.c`) | **zone bounds**; a **group** holds **volumes** and **blockers** | zone (alone), bound, cylinder |
| N11 | list 0 of the zone bounds | **territory** (4a's N20) | route, zone |
| N12 | list 1: groups with a set and a switch, which the camera's tracker follows | **region**; its number is the **set** | zone, camera zone, area |
| N13 | list 2: the groups the sound sources and the zone music ask | **sound area** | zone, ambient zone |
| N14 | the map model's zone a point lies in (`gl/zone`) | **environment zone** (4a's N21) | zone (alone) |
| N15 | a triangle of collision geometry | **triangle**; its bits are **surface flags**; what a query returns is a **hit** | face, poly, tri |
| N16 | the three questions the collision answers | **segment** (two points), **sweep** (a sphere along a segment), **sphere** (a sphere at rest) | ray, line, capsule, vertical test |
| N17 | the mask of flags a query ignores | **skip** (the parameter's name) | filter, mask, flags |
| N18 | what answers a collision query | **provider** | handler, source |
| N19 | who asks the collision now (`D_8012AE70`) | **querier** | context, token |
| N20 | one of the seven lists a frame's props are drawn from | **draw layer** (`DrawLayer`; 4a's N25 as §15 corrects it) | target class, pass, list |
| N21 | a rectangle of the screen that shows one player | **pane** (`bt_render::gfx::split_screen`'s word) | viewport (for the rectangle), quadrant (the position only) |
| N22 | the projection of what a pane shows (`bt_render::camera`) | **view** | camera (for the projection) |
| N23 | what moves a view each frame: the controller with its dynamic camera, its modes and its components | **camera** (`CameraRef`); one per **view slot**, which is the player's slot | view, controller (alone) |
| N24 | a camera's way of working (`D_801247A0`) | **camera mode**; a part of the dynamic camera (target, yaw, pitch, ...) is a **component** | type, state |
| N25 | a spline of the map's path set | **path** (`PathId`); a point of it is a **node** only in "path node" | spline (for the object), route |
| N26 | an actor's record of where it is on a path | **path follower** (4a's word) | motion, spline state |
| N27 | one of the nine countdowns of the game | **timer** (`TimerSlot`); stopping it for a while is **hold**, a caller's pause is **pause** | meter, counter |
| N28 | a number the display shows for an item | **counter** (`HudItem`); its place on the screen is a **counter slot** | infobar, hud item (for the slot) |
| N29 | a bit of the game's progress | **flag** (`GameFlag`; 4a's "progress flag" in method names) | bit, switch |
| N30 | a node prop that sets something off when a marker enters its area | **trigger**; what it does is its **handler** | volume, zone |
| N31 | a request to load another map | **warp** (`WarpRequest`); the place a map is entered at is the **entrance**; a stored place to go back to is a **return point** | exit (for the entrance), goto, transition (which is the screen effect) |
| N32 | a point held on a triangle of a moving mesh | **surface attachment** (4a's word); a player standing on a moving actor is **carried**, the actor is the **carrier** | platform, attach point |
| N33 | an effect on the vertices of a mesh group | **mesh effect** (4a's word for `glid`); an actor's set of them is an **instance** | id effect, vertex effect |
| N34 | a module's trait of accessors / of what others ask of it | **state trait** / **service trait** | environment, world trait (for either alone) |

Abbreviations of the original are written out (R-5.3): `gc`, `gs`, `gl`,
`nc`, `pl`, `sc`, `co`, `id` prefixes disappear; `mapsects` → map
sections; `cubesearch` → prop search; `bound` → zone bounds; `infobar` →
counter; `fixposrot` → fixed camera.

## 9. For the specification and the adapter

- **A unit's state** is its module's struct, built from the globals of
  §3.2; a state trait's accessor is not logged.
- **A service method is one stub** at the original's address (two where
  the row says so); a method that returns `bool` draws `"random_bool"`
  (O13); a method documented as state is filled from the case's memory
  and not logged.
- **`TriangleHit`:** the adapter derives the returned pointer from the
  collision list of the case and the index; for a stubbed query it reads
  the triangle the stub's pointer names.
- **`CubeRef`:** an input cube is an id; the adapter passes the address of
  the grid's cube (a grid of two or three cubes in the state, as group 2
  of 4a plans).
- **Hooks in state** (`Timers`, `Collision`, `Dialog`) are callback stubs
  (I19); the adapter compares the hook's address and its argument.
- **A player's block** (§3.3) is mapped from the pointer in the case's
  player object.
- **Drivers** (§5.3 step 9): every callee a stub, compared by the call
  log; specials: each switch the driver tests, on and off.
- **Stop points known from the shared functions:** the conversions of
  `cube_id_at`, `cube_range`, `cubes_around` (a position times the inverse
  cube size); the float-to-byte conversion of `last_hit_colours`. The
  owners name the stopping inputs (O9).
- **Not expressible today, to report if a group confirms it:** a stubbed
  provider of `segment_hit` that changes `to` between two providers needs
  stub outputs written into an argument object (the harness has outputs
  for stubs; the group checks that it covers in-out vectors).

## 10. Considered and rejected

- **Direct calls into a 4b module that is ported earlier** (D-27 as
  written): the form of a call would depend on the porting layer, and a
  unit's oracle test would run other modules whole. R-reach; Q-4b-1.
- **One `World` trait per group** (`WorldGroupWorld`, `MotionWorld`): a
  group is a planning unit, not a boundary of the code (as 4a).
- **One state struct for all of 4b** (a `CoreState` as 4a's `Framework`):
  the 17 modules are separate modules with their own tests; a unit's
  adapter would build fields it never reads.
- **A pointer or `&Cube` handed out by `SpatialWorld`:** the grid can be
  rebuilt and the oracle compares the id the marker stores; `CubeRef` is
  the id (O14).
- **`enum CubeRef { Grid(u32), Outside }`:** the marker stores the id as a
  halfword and `cube_by_id` takes every negative id; a newtype over the id
  keeps both (O4).
- **A `bool` for `update_enabled`, `draw_enabled`, the timer's `paused`
  and `held`, the regions' switches:** the setters store their argument
  (O1).
- **An enum for `WorldState`, the game's mode, `Cheat`, `HudItem`,
  `TimerSlot`:** the values pass through tables and comparisons with
  other paths (O2).
- **The hit of a query as the triangle alone** (a copy without its
  index): the carry slot keeps the hit and the oracle compares it as a
  pointer into the list (O14).
- **`FloorHit { collision_flags }`** (group 1 of 4a): one of three readers
  of the hit needs the vertex indices.
- **Results of a query all returned** (`-> Option<(TriangleHit, Vec3,
  Vec3)>`): the end and the normal are passed on to the providers, whose
  stubs the oracle compares as objects (O6, D7).
- **The collision providers as a trait object list** (the mapping's note):
  the set is closed, two registrations (O2, R-4.3).
- **The carry slots in the framework** (4a's first plan): F1.
- **`CameraWorld` for both the subsystem and `bt_render::camera`:** two
  callee modules in one trait; R-up and R-lower each give the module its
  own (Q-4b-3).
- **A second name for list 1 per group** ("camera zone" in the camera,
  "player zone" in the world group): N12.
- **`SceneWorld::current_map`** (4a's merged trait): the callee is
  `world::manager`'s.

## 11. Open questions (ids Q-4b-…)

- **Q-4b-1. How a core module reaches another core module (R-reach,
  §5.1).** Blocks: the bounds and the oracle design of every 4b unit.
  D-27 says "calls down the order go to the module directly"; 4a met only
  calls up the order. Options: (a) R-reach: always the callee's service
  trait between core modules; the framework's state and its
  `ActorWorld`-only functions directly, its other functions through
  `FrameworkWorld`; (b) D-27 as written: a direct call when the callee is
  ported earlier (the framework always; inside 4b by the layers B1 and
  B2), the service trait otherwise; the caller inherits the callee's
  bounds and the oracle runs the callee with its callees as stubs.
  Recommended: (a): the units of a layer are parallel in any case, a unit
  test stays a unit test, and no group names another module's state. Cost:
  the `World`'s forwarding methods, and `FrameworkWorld` as a new trait
  beside 4a's functions. Assumed meanwhile: (a). If (b) is chosen, the
  group plans change mechanically: a method call on a trait of a module
  ported earlier becomes a call of the function §5.4 names, with its
  bounds.
- **Q-4b-2. Where the service traits live.** Blocks: imports only.
  Options: (a) each in the root file of the module it calls into
  (`world/spatial.rs` holds `Spatial`, `SpatialState`, `SpatialWorld`);
  the traits into lower crates and `EngineWorld` stay in
  `actors/framework/world.rs` until 4a's plan check moves them to a
  neutral module (proposal: `bt_game_core::engine`); stage F's file
  re-exports the committed ones; (b) all in `actors/framework/world.rs`,
  which 4b's modules import; (c) one new module `bt_game_core::services`
  for all. Recommended: (a): a module's file shows what it owns and what
  others may ask of it. Assumed: (a).
- **Q-4b-3. `ViewWorld` beside `CameraWorld`.** Stage F committed
  `CameraWorld::camera_position` for `func_800E3980`, which is
  `bt_render::camera`'s (ported), and 4a's R-lower names the trait
  "`CameraWorld` takes `bt_render::camera`". In 4b `subsystems::camera`
  is a module of its own with a service trait. Options: (a) `ViewWorld`
  for `bt_render::camera` (the three methods of 4a move; a rename in
  committed code and in the adapters of stage F), `CameraWorld` for the
  subsystem; (b) one `CameraWorld` for both. Recommended: (a). Assumed:
  (a).
- **Q-4b-4. `SpatialWorld` has 49 methods.** An adapter that stubs one
  query implements the whole trait (the methods it does not call with a
  body that panics). Options: (a) one trait, as R-up says (the module of
  the name); (b) three traits by the module's parts: `GridWorld` (the
  cube grid and the prop search, 24), `GeometryWorld` (the map's and a
  model's geometry, the map sections, 12), `ZoneWorld` (the zone bounds,
  13); R-up gets the addition "a root module whose trait passes about 20
  methods is split by its leaves". Recommended: (b); it also fits the
  other large traits later (`PlayerWorld` is 4c's question). Assumed
  meanwhile: (a), so that the group plans have one list; the split is a
  rename of bounds.
- **Q-4b-5. Who owns `D_80127630`** (T31). The block holds the game's
  mode (`bt_game::session`, outside the core, ported later), the warp
  request (`world::transit`) and the fields the map load of
  `world::manager` saves and clears; `func_800A76F4` (`world::manager`)
  writes fields of all three. Options: (a) one struct `GameCore` in
  `world::manager` (the core), with the warp request as `transit`'s typed
  part; `session`'s functions take the concrete `World` and name their
  bytes then; `transit` and `manager` are one group, so one planner sees
  every access; (b) three structs in three modules, and stores across
  them as up-calls that the original does not make. Recommended: (a).
  Assumed: (a).
- **Q-4b-6. `GameFlag(pub u16)`** (Q-g2-4 of 4a asks the same). The
  original takes an `int` and answers "not set" for every value outside
  the six ranges, negative ones included; the tables hold halfwords and
  the callers compute small sums. Options: (a) `GameFlag(pub u16)`, the
  specification's domain narrowed to 0 to 0xFFFF (it still covers values
  outside every range); (b) `GameFlag(pub i32)`. Recommended: (a), the
  catalogue's representation. Narrowing a specification is the author's
  decision (O5). Assumed: (a).
- **Q-4b-7. The names this plan gives without their callee's body:**
  `play_bounds` (`func_800BED18`), `section_value_at`
  (`func_800BEAAC`), `enter_camera_path` / `leave_camera_path`
  (`func_800A5550`, `func_800A5598`), `region` and `sound area` for the
  zone bounds' lists 1 and 2 (from their callers: the camera's tracker and
  two actor kinds; the sound sources and the zone music), `party_mode` and
  `character_is_parked` (4c's functions). Each is fixed as a name so that
  the groups agree; the owner (or 4c) may raise a question against it
  with the meaning it finds. No option to choose; listed so that the
  author knows which names rest on callers only.

## 12. Checks

- [x] Stage F's record (A3, A7, §4, §8 to §11), the 4a interface plan
      with §13 to §15 and the 4a groups' trait sections were read.
- [ ] The C of every type and function of the input list's sections A and
      B was read: **yes for the functions** (124; six long ones in part,
      progress note); the functions that declare or allocate a shared
      struct: read for the cube grid, the zone bounds, the carry slots,
      the surface attachments, the draw lists, the collision providers,
      the view slots' set-up; **not read:** the set-up of the map's models
      and of the zone bounds (`gc/mapDll`, `gc/boundDll`, 4d), the path
      registry's and the timers' init functions, the dialog's block, the
      counters' tables, the dynamic camera.
- [x] Every function a second 4b group or 4a calls has a method and a
      contract (§5.4); every callee outside 4b that two groups share has a
      trait and, where it is a game module's, a method (§5.2.2).
- [x] No type or constant duplicates one that exists: grepped the crates
      for `MapId`, `LevelId`, `GameFlag`, `CubeRef`, `Cube`, `Triangle`,
      `CollisionList`, `SurfaceFlags`, `DrawLayer`, `PlayerSlot`,
      `ViewHandle`, `RunHandle`, `RunPool`, `FreeListPool`, `TimedQueue`,
      `FrameTime`, `View`, `ViewSlots`, `ZoneState`, and
      `mapping/types.toml` for the names of §4 (found: the enums `MapId`
      and `GameFlag`, `CubeProp`, `CubePropFlags`, `MapSectionRecord`).
      Used: `RunHandle`, `RunPool`, `FreeListPool`, `IntVec3`,
      `ShortVec3`, `Vec3`, `DisplayList`, stage F's ids. Not checked:
      whether `bt_render::gfx::split_screen`'s `PLAYER_PANE_COUNT` and its
      view handles should type `Cameras`' slots (group 3).
- [x] One representation per concept: §8; the two "sections" (N4, N5), the
      three zone lists (N11 to N13) and the camera's two words (N22, N23)
      are settled.
- [x] Every pointer into a table cites O14 (`CubeRef`, `TriangleHit`,
      `MapRecordRef`, `CameraRef`, the node props of the search).
- [x] Sentinels and flags cite O1, O2 or O4 (§4.1, §4.5, §4.6); where the
      writers were not read, the row says that the owner checks.
- [x] Every `&mut` output of a fixed signature cites O6 (the queries' end
      and normal; `ZoneCursor`; `section_value_at`, [D]).
- [x] No function body, no formula, no quoted C, no value of initialised
      data. (The offsets, masks and counts named are of the code, not of
      data tables.)
- [x] Decisions have ids or rule names and are marked fixed; rejected
      forms are in §10; open questions have options and a recommendation.
- [x] The declarations of §3.1, §3.3, §4 and §5.2 and the pattern of §5.3
      compile in `workers/p4b/scratch` (`cargo check`, against the
      snapshot `af49620`). Stand-ins there for what 4a planned and has not
      committed: `PlayerSlot`, `NodePropRef`, `ActorId`,
      `SurfaceAttachmentId`, `VertexBufferRef`, `ModelSectionRef`.
- [ ] Not checked: the bit numbers of §5.5 and §4.4 against the assembly
      (they are from the decompilation's views); the results of the nine
      [D] rows; the callers of the shared functions outside 4a and 4b
      (4c, 4d, wave 5), except by `who.sh` for 30 of them; whether a
      caller writes through the volume `territory_volume` hands out; the
      4a plans' contract tables for the methods of §5.2.3 beyond their
      trait sections.

## 13. The author's answers (2026-11-15)

Q-4b-1 to Q-4b-6 accepted as recommended; Q-4b-7 noted:

- **Q-4b-1:** R-reach as written: core modules reach each other always
  through the callee's service trait, whichever is ported first (a
  widening of D-27); the lower crates by 4a's R-lower.
- **Q-4b-2:** a service trait lives in the root file of the callee's
  module; `actors/framework/world.rs` re-exports the traits stage F
  committed.
- **Q-4b-3:** `ViewWorld` (`bt_render::camera`) beside `CameraWorld`; the
  committed stage F method moves to it.
- **Q-4b-4:** `SpatialWorld` splits into `GridWorld`, `GeometryWorld` and
  `ZoneWorld`; the group planners of 4b give each method its trait.
- **Q-4b-5:** one `GameCore` in `world::manager`, the warp request as
  transit's part.
- **Q-4b-6:** `GameFlag(u16)`, the specification narrowed (with Q-g2-4).

## 14. The port order (2026-11-18) — fixed

Added by the planning session, as §17 of the 4a plan, after the porting
session found that the plans fix what is built but not in which order it
can be built and tested.

**Why.** A unit is done when its oracle test is green, and the oracle runs
every direct call of the unit for real. Under R-reach (§5.1, Q-4b-1) a 4b
function calls directly only inside its own module: a call into another
module goes through that module's service trait, which the oracle stubs
(§9). So only calls between two plans of one module set an order.
- Of the 324 pairs of a caller and a callee in two different plans, 182
  lie inside one module. No function uses a function of another module as
  a value (a hook stored or passed), except the two camera callbacks that
  `cutscene` queues; its plan queues its own adapters over `CameraWorld`
  instead (F131), so these do not count either.
- Five modules have more than one plan: `subsystems::camera` (the seven
  plans of group 3), `world::spatial` (four), `subsystems::collision`
  (three), `world::scene` and `subsystems::physics` (two each). At the
  level of units the order has no start in one place only: six camera
  plans (`collision`, `components`, `controller`, `dynamic`,
  `player_control`, `views`) call each other in one cycle. Elsewhere one
  plan calls another: `scene_draw` calls `scene_map`, `spatial_map` calls
  `spatial_collision_list`, `collision_resolve` and `collision_volumes`
  call 4b-2's `collision`, and `controller` calls `shakes`. `physics` and
  `physics_steps` do not call each other.
- At the level of functions there is no cycle. The functions that another
  plan of their module calls (111), with all their callees in that module,
  make up a **core of 187 functions**: 160 of the camera (`components` 47,
  `dynamic` 42, `controller` 40, `collision` 14, `views` 6,
  `player_control` 6, `shakes` 5) and 27 of groups 1 and 2
  (`spatial_collision_list` 14, 4b-2's `collision` 7, `scene_map` 6). Its
  levels run from 0 to 8 (93, 38, 17, 9, 7, 7, 8, 5 and 3 functions). No
  core function calls a core function of another group.
- Once the core is on main, each plan's rest calls only its own functions,
  the core, 4a and stage F, and the service traits. The 30 rests are
  independent of each other; 16 of them neither call a core function nor
  have one of their own.
- Counted as 4a's §17 counts (every mention, across modules too), 21 of
  the 30 plans would form one cycle and the core would be 332 functions on
  ten levels, with one pair in `progress` (`func_800DA3B8`,
  `func_800DA544`). Under R-reach those calls are stubs, so that count
  does not bind. The pair lies inside `progress` and goes with its rest.
- The layers B1 and B2 of §2 (from `WAVE4_PLAN.md` §4) are replaced by
  this section.

**The steps.**
1. **K0, the foundation, in two steps:**
   - **K0-D, the declarations (one porter, first):** what the core and more
     than one unit need, as the sections above fix it:
     - §3: the 16 state structs and state traits, with the fields the
       group plans add (§3.1, last paragraph);
     - §4: T1 to T32 and the ten records without ids;
     - §5.2: the service traits, each in the root file of the callee's
       module (Q-4b-2), with the methods listed there and those the plans
       add by R-up; `ViewWorld` beside `CameraWorld` (Q-4b-3); `GridWorld`,
       `GeometryWorld` and `ZoneWorld` (Q-4b-4); and where 4a's porting has
       not yet done so, the move of the committed traits that §5.2.3
       lists;
     - §5.5: the shared flag views (`Marker::player()`) and F40
       `FrameworkWorld`;
     - the records that the plans of one module share, such as the
       camera's `Camera` (T4 of 4b-3 `controller`);
     - every other addition the plans make to a module's root file: the
       submodule lines for the plans' files and the module's state and
       trait items;
     - the bridge (see "The bridge" below).

     A unit's own declarations (its query traits, its own records and
     enums) stay with its step. The declarations of this plan alone are
     about 1,100 lines (`workers/p4b/scratch`: types, state and traits),
     which is why they are a step of their own here.
   - **K0's functions (two leaf porters, in parallel, after K0-D is on
     main):** the 93 core functions of level 0, which call no other core
     function (table K0 below). **K0-camera** ports the 76 of group 3,
     **K0-world** the 17 of groups 1 and 2 (`scene_map` 3,
     `spatial_collision_list` 7, 4b-2's `collision` 7). Neither calls the
     other.
2. **K1, the upper core, in two steps (one porter each):**
   - **K1a (after K0 is on main):** the 38 functions of level 1 (table
     K1a). They call only K0, so they need no order among themselves.
   - **K1b (after K1a is on main):** the 56 functions of levels 2 to 8
     (table K1b), in level order: a function comes after all its callees
     in the core, and the number in brackets is its level.

   Why two steps: K1 has as many functions as 4a's K1 (94 against 95 by
   the same run), but 1.4 times its code (24,644 against 17,876 bytes, by
   the symbol sizes of the compiled original). Level 1 holds most of it
   (14,428 bytes), so the cut after level 1 gives two steps that are each
   smaller than 4a's K1 (K1b: 10,216 bytes). If the porting session prefers
   one step as in 4a, the two tables join without change.
3. **The rests (one plan to one porter, hand-off §6):** each plan's
   remaining functions. A rest can start once (a) every core function it
   calls is on main and (b) the core steps that port functions of its own
   plan are on main (they write the plan's file):
   - 16 rests call no core function and have no core function of their
     own; they need only K0-D: `manager`, `spatial_grid`, `spatial_zones`,
     `transit`, `triggers`, `paths`, `physics`, `physics_steps`, `timers`,
     `cheats`, `cutscene`, `dialog`, `effects`, `mesh_fx`, `progress`,
     `ui`;
   - three need K0: 4b-2's `collision`, `collision_resolve`,
     `collision_volumes`;
   - eleven need K1b: the seven camera plans, `scene_map`, `scene_draw`,
     `spatial_collision_list`, `spatial_map`.

   So the rests do not wait for the whole core. The proposed layers (at
   most 7 porters each, the core steps included; the bytes are those of the
   layer's rests):

   | Layer | Porters | Rests' size |
   |---|---|---|
   | L1 | K0-D | – |
   | L2 | K0-camera, K0-world; the rests of `paths`, `ui`, `progress`, `mesh_fx`, `transit` | 228 functions, 28,620 bytes |
   | L3 | K1a; the rests of `collision_volumes`, `physics_steps`, `spatial_zones`, `manager`, `dialog`, `effects` | 187 functions, 30,600 bytes |
   | L4 | K1b; the rests of `collision_resolve`, `physics`, `timers`, `cutscene`, `cheats`, `spatial_grid` | 149 functions, 20,460 bytes |
   | L5 | the rests of `views`, `player_control`, `dynamic`, `components`, `scene_draw`, `spatial_collision_list`, 4b-2's `collision` | 212 functions, 28,236 bytes |
   | L6 | the rests of `controller`, 4b-3's `collision`, `shakes`, `scene_map`, `spatial_map`, `triggers` | 98 functions, 11,344 bytes |

   Six layers in place of nine (K0-D, the two leaves, K1a, K1b, then five
   layers of rests). The porting session builds each layer from this
   table and shows it to the author with the go request (hand-off §6); it
   may move a rest to a later layer, never to an earlier one than (a) and
   (b) allow.

**Rules for the steps.**
- **Shared files:** a module's root file (§3.1: its state struct, state
  trait and service trait, Q-4b-2) is written by K0-D, with everything the
  plans add to it, so the steps that follow add only their plans' own
  files. Two rests of one module still go into different layers (the
  table keeps `spatial`, `collision`, `scene` and `physics` apart), since
  both add to their module's forwarding (next point). The camera's seven
  rests cannot be kept apart without two more layers; they share L5 and
  L6, and their forwarding lines are merged one rest after another.
- **The forwarding:** the concrete `World` forwards a service method to
  its function from the step that ports that function on (§5.1 point 4);
  until then the method's forwarding is the stand-in that K0-D gives it,
  as stage F's `PendingFramework` held 4a's methods. A unit's oracle test
  does not use the concrete `World` (its adapter stubs every service
  method), so the stand-ins do not change the order.
- **Reading:** a core porter reads the whole of each plan it ports from
  (the contract, types, idioms and adapter sections hold what the rows
  need) but ports only the listed functions. A rest porter ports its
  plan's remaining rows. Its plan's core functions are already on main
  and are not rewritten; a fault found in one goes into the report.
- **Finding a function:** the core functions are found in the plans by
  name, in the contract and function tables. Some appear only in a short
  form: an address tail (`D9240` is `func_800D9240`, `09538` is
  `func_80109538`), a range (`F133 to F136`), `_1`, `_2` after an entry
  point (its number), or the title's file list.
- **Adapters and specifications:** each step adds its functions to the
  plan's own adapter and specification file (the plan's §9, with this
  plan's §9), and the rest porter extends the same files. A core
  function's specification lists its callees in its module under `allow`,
  since they are on main; its calls into other modules stay stubs (R-reach).
- **The bridge (§2 of the 4a plan):** of stage F's `PendingFramework`, only
  `update_bounce` (`_chbounce_entrypoint_8`) concerns 4b. K0-D moves it to
  `PhysicsWorld` as an up-call (F26, §5.2), beside `set_bounce_angle` and
  `bounce_is_fresh` (P2-09); with it `PendingFramework` goes, if 4a has
  removed its other methods. The function itself is 4d L9's (`bounce`).
- **Code items** (`APPLY_A.md` §5.2), those whose first unit is in 4b,
  each with the step that ports its first user:
  - P2-19 (drop `camera::current`'s `ViewHandle`, keep the split screen's):
    K0-D, with the camera's records (`Camera::view`);
  - P2-20 (`UnderwaterView::camera` holds the slot; doc only): K1a, with
    `func_80115118` (`create_underwater`, level 1);
  - P2-15 (`MarkerPacked::path_steered`): the rest of `paths` (L2; F42,
    `func_8010588C`);
  - P4-03, Q-4b4-19 (the frame copy with `bt_platform`'s two frame
    buffers): the rest of `ui` (L2; `func_800C0F8C`, `func_800C0FD8`);
    until the lower crates have it, the plan reaches it through
    `FrameImageWorld`;
  - P3-24 (`ModelHitVolumes`): the rest of `collision_volumes` (L3; F1 to
    F8);
  - P4-02, Q-4b2-7 (`MarkerPacked`'s `struck_part` and
    `hit_test_selector`): the rest of `collision_volumes` (L3; C7,
    `func_801098D0`); 4b-2's `collision` (L5; C13, C15) uses it;
  - P2-14 (`SessionWorld::set_status_map`, `game_timer`): the rest of
    `views` (L5; `func_800A8D70`), unless `bt_game::session`'s owner adds
    it first;
  - P4-02, Q-4b4-18 (the marker bytes that `dialog`, `effects`,
    `cutscene`, `mesh_fx` and `progress` read): stage F's tail names them;
    no 4b step waits for it, as the query traits keep their (P) names
    meanwhile.
- **Not in this order:** `func_800A73F4` and `func_800A7840`
  (`bt_render`'s deferred frame draw) lie in 4b's files but belong to no
  4b plan (the mapping gives them to `bt_render`). The author's decision
  (2026-11-19): a `bt_render::gfx` follow-up after 4b's rests, planned
  apart; no 4b step waits for it.
- **Measures:** K0-D, K0-camera, K0-world, K1a and K1b each get a row of
  their own in `PORTING_MEASURES.md`. Each unit's row counts only its rest.

**How the core was found.** The run can be repeated with
`B/workers/w1/scripts/run7.sh` (the inputs below), then
`B/workers/w1/scripts/run7_reach.sh` (that is `PO_REACH=4b
port_order.py 4a 4b 4c 4d -v`, the tables and the figures). Both only
read the decomp, the plans, the mapping and `oracle_build/us`, and print
names and counts.
- **Owner:** a function belongs to the plan whose contract or function
  table names it, in the forms listed under "Finding a function".
  Otherwise it belongs to the plan whose title names its file; for a file
  split between crates, that holds only for the functions the mapping
  gives to that plan's module. The functions no rule assigns are decided
  one by one in `B/workers/w1/order/ownership_extra.tsv` (for 4b all
  belong elsewhere: the lower crates, `none::`, or `bt_game::session` in
  wave 5).
- **Dependency:** a mention of an owned function in a function body,
  calls and uses as a value alike, from the decomp's C and from the
  machine code of `oracle_build/us` (`asm_calls.py`: the calls and the
  function addresses loaded as constants; it also adds the functions the
  C parse cannot read). Under R-reach a mention counts only inside one
  module (the mapping's module); a use as a value counts across modules,
  except where a plan routes it through a service trait
  (`B/workers/w1/order/reach_trait_values.tsv`).
- **Earlier count:** run 7 without R-reach gives the 332 functions above;
  `WAVE4_PLAN.md` §4 had the layers B1 and B2. This section replaces both.

**Table K0** (93 functions, level 0; groups 1 and 2: K0-world, group 3: K0-camera):

| Plan | Originals |
|---|---|
| `g1/scene_map` (3) | `func_800BE9B0`, `func_800BF3E4`, `func_800BF774` |
| `g1/spatial_collision_list` (7) | `func_800AA3B4`, `func_800AA4D4`, `func_800AA7FC`, `func_800AAFEC`, `func_800ABB34`, `func_800ABC0C`, `func_800ABC58` |
| `g2/collision` (7) | `func_800C69FC`, `func_800C6A7C`, `func_800C6B78`, `func_800C6C94`, `func_800CB854`, `func_800EA600`, `func_800EA614` |
| `g3/collision` (7) | `func_80113410`, `func_8011349C`, `func_801134F0`, `func_801135D0`, `func_80113640`, `func_801138A0`, `func_8011396C` |
| `g3/components` (21) | `func_80112524`, `func_801125B8`, `func_801125D8`, `func_801125F4`, `func_80112D08`, `func_80112E50`, `func_80112E84`, `func_80114D98`, `func_80115428`, `func_80115460`, `func_8011546C`, `func_80115478`, `func_80115564`, `func_80115828`, `func_80115864`, `func_801158B0`, `func_80115E88`, `func_80115FB0`, `func_80116050`, `func_8011607C`, `func_801160DC` |
| `g3/controller` (22) | `func_8010FAE4`, `func_8010FE00`, `func_8010FE14`, `func_8010FF80`, `func_8010FFB0`, `func_8010FFD0`, `func_80110014`, `func_8011001C`, `func_80110060`, `func_80113FF0`, `func_8011413C`, `func_801143A4`, `func_80114444`, `func_80114BD4`, `func_80114C7C`, `func_80114C9C`, `func_80114CD4`, `func_80114CF4`, `func_80114E80`, `func_801150F0`, `func_801150F8`, `func_80115324` |
| `g3/dynamic` (17) | `func_80110280`, `func_801106A0`, `func_801106A8`, `func_80110720`, `func_80110770`, `func_80110790`, `func_801107B0`, `func_801107F0`, `func_80110840`, `func_80110898`, `func_80110B68`, `func_80110BF0`, `func_80110C2C`, `func_801112B0`, `func_801113B8`, `func_80111590`, `func_80111DB0` |
| `g3/player_control` (1) | `func_800A509C` |
| `g3/shakes` (3) | `func_800E1120`, `func_800E119C`, `func_800E1218` |
| `g3/views` (5) | `func_800A5854`, `func_800A93E4`, `func_800A93F8`, `func_800A940C`, `func_800A9420` |

**Table K1a** (38 functions, level 1):

| Plan | Originals (level) |
|---|---|
| `g1/scene_map` (1) | `func_800BE7F8` (1) |
| `g1/spatial_collision_list` (6) | `func_800AB0BC` (1), `func_800ABCE0` (1), `func_800AC100` (1), `func_800AC978` (1), `func_800AD2C8` (1), `func_800AD894` (1) |
| `g3/collision` (4) | `func_80112E98` (1), `func_8011337C` (1), `func_8011347C` (1), `func_80113688` (1) |
| `g3/components` (8) | `func_80112168` (1), `func_801121D8` (1), `func_80112648` (1), `func_80114DD8` (1), `func_8011539C` (1), `func_80115484` (1), `func_80115D08` (1), `func_80116218` (1) |
| `g3/controller` (6) | `func_8010FAEC` (1), `func_8010FFD8` (1), `func_80114184` (1), `func_8011458C` (1), `func_80115118` (1), `func_801151C4` (1) |
| `g3/dynamic` (10) | `func_801104F4` (1), `func_80110A24` (1), `func_80110D08` (1), `func_80110D28` (1), `func_80110D58` (1), `func_80110D80` (1), `func_80110FCC` (1), `func_80111B8C` (1), `func_80111F70` (1), `func_801120CC` (1) |
| `g3/player_control` (1) | `func_800A4C88` (1) |
| `g3/shakes` (1) | `func_800E1294` (1) |
| `g3/views` (1) | `func_800A5904` (1) |

**Table K1b** (56 functions, levels 2 to 8):

| Plan | Originals (level) |
|---|---|
| `g1/scene_map` (2) | `func_800BE9E4` (2), `func_800BEA24` (2) |
| `g1/spatial_collision_list` (1) | `func_800AC638` (2) |
| `g3/collision` (3) | `func_8011329C` (2), `func_801138F4` (3), `func_80113D30` (3) |
| `g3/components` (18) | `func_801121B8` (2), `func_80112204` (2), `func_80112250` (2), `func_80112354` (2), `func_80112550` (2), `func_801154A4` (2), `func_80116024` (2), `func_801123D4` (3), `func_801124D0` (3), `func_801127A8` (3), `func_801158CC` (3), `func_80112398` (4), `func_80112A84` (4), `func_80112D2C` (4), `func_80115A9C` (4), `func_80115D88` (4), `func_80112D90` (5), `func_80115DEC` (5) |
| `g3/controller` (12) | `func_80110068` (2), `func_8011447C` (3), `func_80114774` (4), `func_8011490C` (5), `func_8010F9C0` (6), `func_8010FC38` (6), `func_80110164` (6), `func_8010FB34` (7), `func_8010FBD4` (7), `func_8010FD08` (7), `func_8010FD88` (8), `func_8010FE34` (8) |
| `g3/dynamic` (15) | `func_80110CC0` (2), `func_80111018` (2), `func_80111348` (2), `func_80110C88` (3), `func_80110424` (5), `func_80110588` (5), `func_801108A0` (5), `func_80110970` (6), `func_80110F44` (6), `func_80111154` (6), `func_80111198` (6), `func_801111D0` (6), `func_80110928` (7), `func_80110E00` (7), `func_80110EFC` (8) |
| `g3/player_control` (4) | `func_800A4CA8` (2), `func_800A3BA8` (3), `func_800A3D78` (4), `func_800A4EFC` (5) |
| `g3/shakes` (1) | `func_800E1A58` (2) |
