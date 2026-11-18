# Plan: `actors::framework::props` and `prop_lighter` (from `core2/1EC2FD0.c`, `gs/propctrl.c`, `gs/proplookup.c`, `gs/propmarker.c` (entry point 3), `gs/propsDll.c` (without entry point 2), `ch/proplighter.c`, decomp `dd255b2`)

The group's progress note, vocabulary, assumed names of the other groups
and open questions (`Q-g2-n`) are in `spawn_respawn.md` (§8, §11); this
plan adds its own questions as `Q-g2-2x`.

## 1. Summary

The unit owns the two arrays that hold every prop of the cube grid: the
node props (0x14 bytes: what the map's set-up placed, among them the
nodes actors are spawned from) and the cube props (0xC bytes: a marker's
entry, a model or a sprite). A cube holds a range into each. The unit
inserts and removes props, keeps the markers' references right when a
range moves, gives typed views of both records, loads a cube's props,
spawns the placed actors, and holds one small kind, the prop lighter,
which turns a model prop into an actor.

Shape: `CubeProps` (a field of `Framework`) wraps two
`bt_core::collections::RunPool`s, which exist and keep the original's
element order, free runs and growth. A prop is referred to by its element
index (`NodePropRef`, `CubePropRef`), a cube's range is the pool's
`RunHandle` (`PropRange`). The records are plain structs with a codec
(`from_bytes` / `to_bytes`) used only inside `CubeProps`; packed words
stay newtypes with views (O3). Functions that only touch the arrays, the
markers and a range are methods of `CubeProps`; functions that take the
original's cube reach its ranges through `SpatialWorld` (the cube is
4b's).

## 2. Contract (ids C…)

Stop points: none in any row, except `prop_lighter::first_update` (C83).
Wraps: only where a row names one. `E9xxx` stands for `func_800E9xxx`.

### 2.1 `core2/1EC2FD0.c` (25)

| Id | Original | Reads / writes | Calls | Raw values / wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|
| C60 | `E96E0`, the game's reset | – | `func_800EA3A0`, `func_800EBB6C` (both empty) | – | – | – | everything |
| C61 | `E9708`, the grid's clearing | the carry slots | `func_800EA370` | – | – | – | – |
| C62 | `E9728`, `E9774`, the world's set-up and tear-down | both arrays | `func_800EA390` / `EA398` (empty), `func_800EB70C` / `EB750`, the pools' new / free | – | – | the two pools as heap blocks | – |
| C63 | `E97C0` | – | `func_800EA09C`; unless 1: `func_800EA45C`, `func_800A5CFC`, `func_800EA51C` | the state compared with 1 | state 0, 1, 2 | – | – |
| C64 | `E9804`, C65 and C66 only | the cube's prop range, the new prop's marker bit, the markers of the cube's props | the pool's push; then `func_800BE4C4` if the array moved, else C72 if the range's start moved | – | ranges that grow in place, move, and make the pool grow | the range as the cube's halfwords 2 and 3; marker references as indices (§9) | the re-pointing of the other cubes (X10) |
| C65 | `E98C0`, the loader (C81) | the new prop: bits 0, 1, 2, 3, 5 of the flags cleared, bit 4 set, bits 15..11 cleared, the phase; the head's bit 1 cleared | C64, `func_800DC0C0` | the phase: the random float times 32, truncated (0 to 31: cannot stop) | – | the RNG's state | – |
| C66 | `E99E0` [D], the marker's cube entry (C4b) | the new prop: marker bit set, bits 3 and 2 cleared, bit 4 set | C64 | – | – | – | – |
| C67 | `E9898` [D], `E9A24` | the cube's node range; the new node's defaults | the pool's push | – | – | – | – |
| C68 | `E9AC0`, C4b (move and free of a marker) | the cube's prop range, the markers of the cube's props | C74's begin, the pool's remove; then `func_800BE4C4` if the array moved, else C72 unless the start moved up by exactly one | the prop's index: the pointer difference divided by 12 | props at the range's start, middle and end; a range of one | as C64 | as C64 |
| C69 | `E9B74`, C76 only | the cube's node range, its plain count | C73's begin, `func_800BE5C4` (once for the test, once more for the decrement), the pool's remove | the plain count: a byte, decremented without a test (**wrap** at 0 cannot occur: the test is `index < count`) | nodes below and above the plain count | – | – |
| C70 | `E9BF4`, the loader and `gc/cubesearch` | – | C73's begin | the index as it comes; outside the range: none | index -1, 0, count - 1, count | – | – |
| C71 | `E9C44`, `E9E4C`, `gc/cubeDll` | both ranges, the plain count; C71a: the markers' slots | C71a: C74, `func_800EBE24` per marker prop, the pool's free of both ranges, `func_800BE5C4`; C71b: the two ranges cleared, `func_800BE5C4` | – | cubes with and without props | – | – |
| C72 | `E9CF4`, C64, C68 and `func_800BE4C4` | the `prop` of every marker a prop of the range names | C74 | the marker bit tested as `& 1` | ranges with marker props, model props and both | – | – |
| C73 | `E9D68` [D], `E9D90` | – | the pool's first element | – | empty and non-empty ranges | begin and end as references into the pool | – |
| C74 | `E9E88` [D], `E9EB4` | – | as C73 | – | – | – | – |
| C75 | `E9DC4`, `E9DCC`, `E9DD4` | – | DD4: `func_800BE5C4` | the counts sign-extended from 16 bits; the plain count a byte | – | – | – |
| C76 | `E9EE8`, `gl/spline` | as C69 | `gccubesearch_17` (with the cube output), C69 | – | found and not found | – | – |
| C77 | `E9DF8` | – | defragmentation | – | – | – | dropped |

### 2.2 The overlays (26)

| Id | Original | Reads / writes | Calls | Raw values | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|
| C78 | `gspropctrl_0` to `_6`, `_8`, `_12`, `_13` [D], `gspropmarker_3` | a node prop's fields; `_5` writes the parameter | – | each view returns its bits zero-extended; `_5` stores the word as it comes | every bit pattern | the node as 0x14 bytes | – |
| C79 | `gspropctrl_7`, no caller | the distance table | – | the index as it comes (outside the table: the original reads past it, the port panics) | 0 to 31 | the table from the build | – |
| C80 | `gspropctrl_9`, `_10`, `_11` | – | – | copies of three halfwords | – | – | – |
| C81 | `gsproplookup_0`, `_1` | the two tables | – | the first halfword's high 12 bits index the table; the entry is returned sign-extended | type indices inside the tables (90 and 62 entries) | the tables from the build | an index past a table (panic) |
| C82 | `gspropsDll_0` | – | C73 | – | cubes with 0 to n nodes of kind 6 and others | the output list as node references | – |
| C82a | `gspropsDll_1`, `gc/cubeDll` | the caller's list (sorted in place), each new actor's placement value, residency bit and scale | per node, in the sorted order: `func_80108DC0`, `gspropmarker_3`, `func_80102FDC` | the node's fields as their bit widths | lists with equal ids (the sort is not stable) | – | – |
| C82b | `func_808004E0`, `func_80800524` | the cube's nodes (reordered), its plain count | `func_800E9BF4`, `aligned4_memcpy`, `func_800BE5C4` | **wrap:** the count of plain nodes is stored as a byte | orders of plain and special nodes | – | – |
| C82c | `gspropsDll_3` | a new node in the cube of its position | `func_800EE8CC`, `func_800BDBC4`, C67, C82b | – | pass-on bit set and clear | – | – |
| C82d | `gspropsDll_4` | a new prop in the cube of its position | `func_800EE8CC`, `func_800BDBC4`, C65 | – | model bit set and clear | – | – |
| C83 | `func_8080000C_chproplighter` (the kind's first update) | the found prop's bits 5 and 4; the actor's position, pitch, yaw, model, scale, lighting, floor; or the delete mark | `func_800EE904`, `gccubesearch_16`; found: `func_800EE88C`, `func_800136E4` ×2, `gsproplookup_0`, `func_80103140`, `func_80102FDC`, `func_80103014`, `func_80108944`, `func_80105010`, `func_80104E78` (only if the first fails), `func_8010A63C`; not found: `func_800FFAB0` | the prop's rotation bytes doubled; the scale byte in percent | found and not found | the found prop as a `CubePropRef` | **stop point:** the position's conversion, first, before any store |
| C84 | `chproplighter_0`, `func_8080017C` | – | – | – | – | the descriptor (Q-g2-22) | the empty update |

### 2.3 Exceptions and rules

- **X10 (D-20, PORTING_GUIDE §6.6), the array that moves.** The original
  compares the array's address before and after an insertion or removal;
  if the heap moved the block, it rewrites the back-pointers of every
  cube's markers (`func_800BE4C4`, which calls C72 per cube). A reference
  that is an element index does not change when the storage moves, so the
  port has no counterpart to that branch. It keeps the other branch: when
  the range's start moved (insertion), or did not move up by exactly one
  (removal), the markers of that cube's props are re-pointed
  (`repoint_markers`). **[A]** Before the call every marker prop's marker
  points back at it; then both branches of the original leave the same
  references as the port. For the specification: `func_800BE4C4` runs for
  real under `allow` (the served heap always moves a reallocated block),
  with a grid of two or three cubes in the state.
- **X11 (O3).** A cube prop's first word is the marker for a marker's
  prop and a packed description otherwise; its flags' high byte is a
  frame and phase for sprites and markers and a scale for models. The
  words stay (`head: u32`, `CubePropFlags(u16)`), read through views
  named by kind. The marker bit can be written while the head still holds
  the other kind's bits (C64 clears it in a fresh element), so no enum.
- **X12 (O6).** `position_and_radius` returns the pair; nothing can stop
  between the stores. No `&mut` output in the unit.
- **X13 (O4).** A missing array has no test in the original (it reads
  through NULL): `Option<RunPool>` with a panic. An empty range has one
  test (start 0, `RunPool::first_element`): the iterators are empty.
- **X14 (O2).** `NodeKind(u8)` with `NodeKind::ACTOR` and `is_plain`; the
  other kinds are named by their readers in 4b.

## 3. State (ids T…)

| Id | Original | Class | Becomes |
|---|---|---|---|
| T30 | `D_80132DB0` (node props), `D_80132DB4` (cube props) | game state, NULL before init | `CubeProps::nodes`, `CubeProps::props`: `Option<RunPool>` |
| T31 | `D_80800140_gspropctrl` (32 halfwords), `D_80800040_gsproplookup` (90), `D_808000F4_gsproplookup` (62) | initialised data | `PropTables { distances, models, sprites }` in `CubeProps::tables`, loaded at start-up by the loader of `bt_game` |
| T32 | `D_808001A0_chproplighter` (the kind's descriptor) | initialised data and function pointers | `prop_lighter::info<W>()` (Q-g2-22) |
| T33 | the cube's two ranges and its plain count | `world::spatial`'s state (4b) | reached through `SpatialWorld` |
| T34 | `scratch[5]` of `func_80800524` | scratch | a local `NodeProp` |

## 4. Types (ids T…)

Compiled in `workers/p4a/g2/src/props.rs`.

```rust
pub const NODE_PROP_SIZE: i32 = 0x14;
pub const CUBE_PROP_SIZE: i32 = 0xC;
pub const PROP_POOL_INITIAL: i32 = 10;        // both pools; they grow (RunPool)
pub type PropRange = bt_core::collections::RunHandle;   // T7; Q-g2-20
pub struct NodePropRef(pub u16);              // element index in `nodes`
pub struct CubePropRef(pub u16);              // element index in `props` (stage F's type, completed)

pub struct NodeKind(pub u8);                  // ACTOR = 6; is_plain(): not 6..=12
pub struct NodeShape(pub u16);                // +0x06
pub struct NodeParameter(pub u32);            // +0x0C
pub struct NodeLinks(pub u32);                // +0x10
pub struct NodeProp {                         // 0x14 bytes
    pub position: ShortVec3,                  // +0x00
    pub shape: NodeShape,                     // +0x06
    pub id: u16,                              // +0x08 the actor id of a spawn node, a selector otherwise
    pub trigger: u8,                          // +0x0A
    pub reserved: u8,                         // +0x0B cleared in a new node; no reader found (Q-g2-21)
    pub parameter: NodeParameter,             // +0x0C
    pub links: NodeLinks,                     // +0x10
}
pub struct CubePropFlags(pub u16);            // +0x0A
pub struct CubeProp { pub head: u32, pub position: ShortVec3, pub flags: CubePropFlags }   // 0xC bytes
pub struct PropModelTable(pub Vec<i16>);
pub struct PropSpriteTable(pub Vec<i16>);
pub struct PropTables { pub distances: Vec<i16>, pub models: PropModelTable, pub sprites: PropSpriteTable }
pub struct CubeProps { pub nodes: Option<RunPool>, pub props: Option<RunPool>, pub tables: PropTables }
```

Views (each a method; setters keep the other bits):

| Type | Bits | View | Evidence |
|---|---|---|---|
| `NodeShape` | 15..7 | `radius() -> u32`, `set_radius` | `gspropctrl_1`, `_8`; the loader stores it as the actor's placement value |
| | 6..1 | `kind() -> NodeKind`, `set_kind` | `gspropctrl_2`, the loader |
| | 0 | `passes_on() -> bool`, `set_passes_on` | `func_80108CF4` follows the chain through such nodes; the loader tests it (Q-g2-21) |
| `NodeParameter` | 31..23 | `high() -> u32` | `gspropctrl_12`; the yaw of a spawn |
| | 22..0 | `low() -> u32` | `gspropctrl_13`; `NodeProp::scale`; L1's spline reads it as the path's open ends (`prop_ends`, P4-05) |
| `NodeLinks` | 31..21 | `placement() -> u32` | the constructor, `gccubesearch_17` |
| | 20..10 | `next() -> u32` | `func_80108CF4` |
| | 8 | `is_end() -> bool`, `set_is_end` | set in a new node and by the loader for a node that does not pass on; `gs/propmarker.c` reads it (Q-g2-21) |
| | 9 | `has_walls() -> bool` | P4-01 (Q-4dL7-60): L7's zone bounds (C32) |
| | 6 | `is_blocker() -> bool` | P4-01 (Q-4dL7-60): L7's zone bounds |
| | 5 | `is_large() -> bool` | P4-01 (Q-4dL7-60): L7's zone bounds |
| | 4 | `lit_by_floor() -> bool` | `func_80108658` |
| | 3..2 | `lighting_mode() -> u32` | `func_80108658` |
| | 1 | `sounds_3d() -> bool` | the constructor copies it to territory bit 0 |
| | 2..0 | `path_control() -> u32` | `gspropctrl_6` (with the trigger's bits 4..3) |
| | 1..0 | `zone_kind() -> u32` | P4-01 (Q-4dL7-60): L7's zone bounds read the low two bits as the zone's kind |
| | 9..0 | `reset_options()` | a new node: all cleared, bit 8 set |
| `CubePropFlags` | 0 | `is_marker()`, `set_is_marker` | every reader |
| | 1 | `is_model()`, `set_is_model` | stage F's view |
| | 3 | `solid()`, `set_solid` | the collision queries of `world_core` visit a marker's prop only with it and set it for a model with a collision mesh; group 3's three accessors read and write it |
| | 4 | `enabled()`, `set_enabled` | every walk over a cube's props tests it; the prop lighter clears it |
| | 5 | `replaced()`, `set_replaced` for a model prop (the prop lighter sets it; the loader clears it for models); for a marker's prop the same bit is the sprite's mirror flag: `marker_mirrored()`, `set_marker_mirrored(bool)` (P4-01, Q-4dL7-44) | X11 |
| | 10..6 | `phase() -> u16`, `set_phase(u32)` (stage F's `random`, renamed: the start offset of a sprite's animation) | `gs/propprop.c` |
| | 15..11 | `frame() -> u16`, `set_frame(u16)`, `clear_frame()` | cleared in a new prop; a sprite's frame (P4-01, P4-08: L7's `advance_sprite_prop` writes it, 4c-6 reads it) |
| | 15..8 | `model_scale_percent() -> u8` | the prop lighter, `world_core` (models only, X11) |
| | 7..0 | `set_low_byte(u8)` | group 1's `set_model` (Q-4a-13) |
| | – | `set_for_marker(is_model: bool, phase: i32)` (stage F's, kept), `reset_for_new(is_marker: bool)` (C65, C66) | |
| `CubeProp` | head | `marker() -> Option<MarkerId>`, `set_marker` (the slot plus one; 0 none), for a marker's prop | C4b |
| | head 31..20 | `type_index() -> u16` | `gsproplookup` |
| | head 15..8, 7..0 | `model_yaw() -> u8`, `model_pitch() -> u8` (half degrees) | the prop lighter |
| | head 1 | `sprite_mirrored() -> bool`, `set_sprite_mirrored(bool)`, `clear_sprite_mirror()` | C65; L7's `advance_sprite_prop` (P4-01, Q-4dL7-44) |
| | head 9 | `sprite_offset() -> bool` | L7's sprite frame's offset bit (+0x02 bit 1; P4-01, Q-4dL7-44) |

- **L7's and L1's reads (P4-01, P4-05; 2026-11-18).** L7's (P) names map
  onto these views: `second_enable` is `NodeLinks::is_end` (+0x12 bit 0 =
  bit 8 of +0x10), `value` is `placement()` (bits 31..21), `middle_value`
  is `next()` (bits 20..10), the radius is `NodeShape::radius()`, the
  height `NodeParameter::high()`; the cube's node run is F72, F73 and C75.
  L1's `prop_ends` is `NodeParameter::low()` (`gspropctrl_13`) and its
  `prop_selector` the field `id` (+0x08), both through `CubeProps::node`.
- `NodeProp::from_bytes(&[u8; 0x14]) -> NodeProp`, `to_bytes`, and the
  same pair for `CubeProp`, are the only places with offsets (R-4.8,
  REVIEW_CRITERIA §4.7). Big-endian, as the pool's links.
- Stage F's `CubeProp { marker, position, flags }` becomes `{ head,
  position, flags }`; its call sites (`markers.rs`: `add_to_cube`,
  `move_between_cubes`, `cached_radius`, `radius`) use `marker()` /
  `set_marker` and `CubeProps::prop` / `update_prop`.

Catalogue entries: `CubeProp` (exists; aliases `local_type`,
`Struct800E99E0`, `PropLightFlags1001`, `StoredPropCondition1408`),
`NodeProp` (origin `include/common.h:Prop`; aliases `LocalRecord`,
`GsProp62`, `GspFl`, `PropMarkerRecord`, `NodeE1510`, `NodePropE1510`,
`StoredPropRecord`, `PropState`), `CubeProps`, `PropTables`.

## 5. Functions (ids F…)

### 5.1 Methods of `CubeProps` (no world)

| Id | Original(s) | Rust item | Kind | Row | |
|---|---|---|---|---|---|
| F70 | – | `node(&self, NodePropRef) -> NodeProp`, `set_node(&mut self, NodePropRef, &NodeProp)`, `prop(&self, CubePropRef) -> CubeProp`, `set_prop`, `update_node(&mut self, NodePropRef, impl FnOnce(&mut NodeProp))`, `update_prop` | new: the typed access; replace `PendingFramework::cube_prop`, `cube_prop_mut` | – | fixed |
| F71 | `E9E88`, `E9EB4` | `in_range(&self, range: PropRange) -> impl Iterator<Item = CubePropRef>` | merged [D] (begin and end become one range, ascending) | C74 | fixed (interface plan) |
| F72 | `E9D68`, `E9D90` | `nodes_in_range(&self, range: PropRange) -> impl Iterator<Item = NodePropRef>` | merged [D] | C73 | fixed |
| F73 | `E9BF4` | `node_at(&self, range: PropRange, index: i32) -> Option<NodePropRef>` | ported | C70 | fixed |
| F74 | `E9804` | `push_prop(&mut self, markers: &mut Markers, range: &mut PropRange) -> CubePropRef` | ported | C64, X10 | fixed |
| F75 | `E98C0` | `push_plain_prop(&mut self, markers: &mut Markers, range: &mut PropRange, rng: &mut Rng) -> CubePropRef` | ported | C65 | fixed |
| F76 | `E99E0` | `push_marker_prop(&mut self, markers: &mut Markers, range: &mut PropRange) -> CubePropRef` | ported [D]: the callers use the prop | C66 | fixed |
| F77 | `E9898`, `E9A24` | `push_node(&mut self, range: &mut PropRange) -> NodePropRef` [D], `push_default_node(…) -> NodePropRef` | ported | C67 | fixed |
| F78 | `E9AC0` | `take_prop(&mut self, markers: &mut Markers, range: &mut PropRange, prop: CubePropRef) -> bool` (the prop's model bit) | ported | C68, X10 | fixed |
| F79 | `E9CF4` | `repoint_markers(&self, markers: &mut Markers, range: PropRange)` | ported | C72 | fixed |
| F80 | `func_80800524` (the reordering) | `partition_plain_nodes(&mut self, range: PropRange) -> u8` | split: the array's part | C82b | fixed |
| F81 | `gspropsDll_0` | `spawn_nodes(&self, range: PropRange) -> impl Iterator<Item = NodePropRef>` (the nodes of kind `ACTOR`, in order) | ported; the caller collects (its table of 500 is its own, R-4.11) | C82 | fixed |
| F82 | `E9728` (the arrays' part), `E9774` | `init(&mut self)`, `free(&mut self)` | split | C62 | fixed |

### 5.2 Free functions

| Id | Original(s) | Rust item | Kind | Row | |
|---|---|---|---|---|---|
| F83 | `E99E0` at a cube | `new_marker_prop<W>(world, cube: CubeRef) -> CubePropRef` | replaces `PendingFramework::new_cube_prop` | C66 | fixed |
| F84 | `E98C0` at a cube | `new_plain_prop<W>(world, cube: CubeRef) -> CubePropRef` (`+ EngineWorld`) | | C65 | fixed |
| F85 | `E9A24` at a cube | `new_node<W>(world, cube: CubeRef) -> NodePropRef` | | C67 | fixed |
| F86 | `E9AC0` at a cube | `remove_prop<W>(world, cube: CubeRef, prop: CubePropRef) -> bool` | replaces `remove_cube_prop` | C68 | fixed |
| F87 | `E9B74` | `remove_node<W>(world, cube: CubeRef, node: NodePropRef)` | ported | C69 | fixed |
| F88 | `E9EE8` | `remove_node_by_placement<W>(world, placement: u32)` | ported | C76 | fixed |
| F89 | `E9C44` | `free_cube_props<W>(world, cube: CubeRef)` | ported | C71 | fixed |
| F90 | `E9E4C` | `reset_cube<W: SpatialWorld>(world, cube: CubeRef)` (the unused second parameter is not ported) | ported | C71 | fixed |
| F91 | `E9DC4`, `E9DCC` | `node_count(range: PropRange) -> i32`, `prop_count(range: PropRange) -> i32` | ported | C75 | fixed |
| F92 | `E9DD4` | `plain_node_count<W: SpatialWorld>(world, cube: CubeRef) -> u8` | ported | C75 | fixed |
| F93 | `E9DF8` | – | dropped (defragmentation; its call of `func_800BE4C4` falls under X10) | C77 | fixed |
| F94 | `E96E0` | `reset_world_objects<W>(world)` | ported (calls group 3's empty entry point) | C60 | fixed |
| F95 | `E9708` | `forget_carried_players(framework: &mut Framework)` | ported (calls group 3's `clear_carry_slots`) | C61 | fixed |
| F96 | `E9728`, `E9774` | `init_world_objects<W>(world)`, `free_world_objects<W>(world)` (`+ SceneWorld`) | ported | C62 | fixed |
| F97 | `E97C0` | `update_world_objects<W>(world)` | ported | C63 | fixed (interface plan) |
| F98 | `gspropctrl_0`, `_2`, `_3`, `_4`, `_5`, `_6`, `_8` | `NodeProp::trigger(&self) -> u8`, `kind() -> NodeKind`, `parameter() -> u32`, `id() -> u16`, `set_parameter(&mut self, u32)`, `spline_control() -> u32`, `radius() -> u32` | ported | C78 | fixed |
| F99 | `gspropctrl_1` | `NodeProp::position_and_radius(&self) -> (IntVec3, u32)` | ported | C78, X12 | fixed |
| F100 | `gspropctrl_12`, `_13` | `NodeParameter::high`, `NodeParameter::low` | ported [D] (`_13` leaves the masked word in the result register) | C78 | fixed |
| F101 | `gspropctrl_7` | `node_distance(tables: &PropTables, index: i32) -> i32`; no caller in the game | ported | C79 | fixed |
| F102 | `gspropctrl_9`, `_11` | `bt_core::math::vec3::short_to_int`, `short_to_float` get the aliases | merged: the same computations as `func_800EE8CC`, `func_800EE88C` (PORTING_GUIDE §6.7) | C80 | fixed |
| F103 | `gspropctrl_10` | `copy_position(dst: &mut ShortVec3, src: &ShortVec3)` | ported (an entry point; Rust callers copy the value) | C80 | preferred |
| F104 | `gsproplookup_0`, `_1` | `prop_model(table: &PropModelTable, prop: &CubeProp) -> i32`, `prop_sprite(table: &PropSpriteTable, prop: &CubeProp) -> i32` | ported | C81 | fixed (Q-g2-23) |
| F105 | `gspropmarker_3` | `NodeProp::scale(&self) -> f32` | ported | C78 | fixed (interface plan) |
| F106 | `gspropsDll_1` | `spawn_placed_actors<W>(world, nodes: &mut [NodePropRef])` | ported | C82a | fixed |
| F107 | `func_808004E0` | `NodeProp::is_plain(&self) -> bool` (over `NodeKind::is_plain`) | ported | C82b | fixed |
| F108 | `func_80800524` | `sort_plain_nodes_first<W>(world, cube: CubeRef)` | split: F80 and the store of the count | C82b | fixed |
| F109 | `gspropsDll_3`, `_4` | `insert_node<W>(world, loaded: &NodeProp)`, `insert_prop<W>(world, loaded: &CubeProp)` | ported | C82c, C82d | fixed |
| F110 | `chproplighter_0` | `prop_lighter::info<W>() -> ActorInfo<W>` | ported (interface plan §5.2) | C84 | fixed |
| F111 | `func_8080000C` | `prop_lighter::first_update<W>(world, actor: ActorIndex)` | ported | C83 | fixed |
| F112 | `func_8080017C` | `prop_lighter::update<W>(world: &mut W, actor: ActorIndex)` (empty) | ported | C84 | fixed |

Contracts beyond the tables:

- F74: pushes an element, clears its marker bit, and re-points the
  range's markers if the range's start changed. F78: the mirror image,
  with the original's test (re-point unless the start moved up by one).
- F83 to F86 copy the cube's range out (`SpatialWorld::prop_range`), run
  the method on `Framework { markers, props, .. }`, and write the range
  back (`prop_range_mut`); compiled as a pattern in the scratch crate.
- F87: the node's index in the cube is its distance from the range's
  start; below the plain count the count is decremented (two calls of
  `plain_node_count_mut`, as the original calls `func_800BE5C4` twice).
- F106: sorts the list by the nodes' ids and spawns each node's actor
  with `spawn_on_path(world, id, position, parameter.high(),
  links.placement(), SpawnArgument::from_placement(node))`; a spawned
  actor gets the placement value (the node's radius), the residency bit
  and the node's scale. The node is read again through its reference
  after the spawn, as the original reads through its pointer.
- F111: on a hit within 500 units (prop kind 2): marks the prop replaced
  and not enabled, takes its position, yaw, pitch, model and scale,
  syncs the marker, copies the lighting options onto itself, probes the
  floor ahead and, failing that, below, and makes its prop solid. On a
  miss it marks itself for deletion.

### 5.3 `SpatialWorld`: the cube's ranges — fixed

```rust
fn node_range(&self, cube: CubeRef) -> PropRange;               // the cube's halfwords 0, 1
fn node_range_mut(&mut self, cube: CubeRef) -> &mut PropRange;
fn prop_range(&self, cube: CubeRef) -> PropRange;               // halfwords 2, 3
fn prop_range_mut(&mut self, cube: CubeRef) -> &mut PropRange;
fn plain_node_count_mut(&mut self, cube: CubeRef) -> &mut u8;   // func_800BE5C4, logged
```

The four range accessors are state accessors (D-27: a module's world
trait gives the state it reads), not logged; the cube is an object of the
case. `plain_node_count_mut` stands for one call of `func_800BE5C4` and
is logged.

## 6. The cut

- `props.rs` becomes `props/`: `mod.rs` (the world objects' set-up and
  update, F94 to F97, and the re-exports), `node.rs` (`NodeProp` and its
  views, F98 to F105 without the lookups), `cube_prop.rs` (`CubeProp`,
  `CubePropFlags`), `storage.rs` (`CubeProps` and F83 to F93),
  `tables.rs` (`PropTables`, F101, F104), `loader.rs` (F106 to F109).
  `prop_lighter.rs` stays beside it (the mapping's module).
- No function of the unit is longer than 40 lines.
- Repeated block: "copy the range out, call the method, write it back"
  (F83 to F86, F89): each function writes it out (three lines; a generic
  helper over a closure would need the two ranges and the borrow of
  `Framework` at once and reads worse). Preferred.

## 7. Idioms

- `func_80800524` moves each plain node down past the special nodes
  before it by exchanging neighbours. Keep the two loops and exchange
  whole elements; the result is a stable partition, but the plan does not
  ask for `sort_by_key` or `partition`, whose equality the gate would
  have to prove.
- `gspropsDll_1`'s sort is an exchange sort that is **not stable** (an
  element carried forward stops at an equal one). Keep the two loops; a
  library sort gives another order for equal ids, and the order is the
  spawn order.
- C73, C74 and every walk: an iterator over references in ascending
  order, as the original's pointer walk.
- `E9C44`'s first test (does the range have a first prop) is the
  iterator being empty; the node range is freed either way.
- F87: the index is `node.0 - start`, not a byte difference.

## 8. Names (ids N…)

| Id | Concept | Word |
|---|---|---|
| N50 | a cube's part of a prop array | **range** (`PropRange`) |
| N51 | node props of kinds outside 6 to 12, kept first in a cube | **plain** nodes; the others are **special** |
| N52 | cube prop bit 3 | **solid** |
| N53 | cube prop bit 4 | **enabled** |
| N54 | cube prop bits 10..6 | **phase** |
| N55 | a node of kind 6 | **spawn node**; as an actor's origin it is the **placement** (N9) |
| N56 | the first word of a cube prop | **head** |
| N57 | writing a marker's `prop` again after its prop moved | **re-point** |

Group 3's three accessors over bit 3 (`set_prop_flag`, `raise_prop_flag`,
`prop_flag` in the interface plan) are named after N52:
`make_prop_solid`, `make_prop_solid_if`, `prop_is_solid` (and
`func_8010A624`: `make_prop_passable`); group 3 decides.

## 9. For the specification and the adapter

- **State:** `D_80132DB0`, `D_80132DB4` as `RunPool`s on the served heap
  (the layout of `verification/specs/bt_core/collections` for the pool);
  a cube as an input object of four halfwords; the grid `D_80128410` with
  two or three cubes for the entries that can move the array (X10); the
  marker pool for the entries that re-point.
- **The adapter derives:** a `CubePropRef` / `NodePropRef` from a pointer
  into the pool (offset divided by the element size) and back; the head
  of a marker's prop (the marker's address) from the slot the port keeps
  there, for the props inside a cube's range with the marker bit; the
  elements outside every range are copied as bytes.
- **Field values:** all three words of a cube prop random with the marker
  bit drawn, and for a marker prop a head that names a marker of the case
  whose `prop` points back (X10's assumption); node props fully random.
- **Bands and specials:** ranges of 0, 1, 5 elements (the pool's own
  specification keeps runs to 5); a free run directly behind the range
  and none; a removal at index 0 with a free run before the range (the
  start moves up by one: no re-pointing) and without; plain count 0, 1,
  count; `node_at` at -1, 0, count - 1, count; node kinds 5, 6, 12, 13;
  a parameter's low part 0 (scale 1) and 1.
- **Stubs:** `func_800BE5C4` returns a byte object (I17) per cube;
  `func_800BDBC4` a cube object; `gccubesearch_16` writes the cube and the
  prop through its two out-parameters (I17 objects) and returns found or
  not; `func_800DC0C0` runs for real with the RNG's state.
- **Stopping input:** C83, an actor position of 3e9.
- **Unit tests only:** the codecs' round trip; a table index past the
  table; the sort's order for equal ids.

## 10. Considered and rejected

- **`enum Prop { Marker, Model, Sprite }`:** X11 (interface plan §10).
- **A `Vec<CubeProp>` per cube** (the mapping's note): the pool's element
  order and free runs decide which element a prop gets, the oracle
  compares the pool, and `RunPool` exists.
- **A typed `RunPool<T>`:** the free runs keep their links inside the
  elements, so the storage is bytes; the typed layer is the codec.
- **`&mut CubeProp` handed out** (stage F's `cube_prop_mut`): the storage
  is bytes; `update_prop` takes a closure instead.
- **An up-call for `func_800BE4C4`:** X10; it would exist only to be
  logged.
- **A struct `Cube` in the framework:** the cube is 4b's (interface plan
  §4.5); the ranges are reached through `SpatialWorld`.
- **`prop_model` over `&NodeProp`** (the interface plan's row): Q-g2-23.

## 11. Open questions

- **Q-g2-20 (against the interface plan, T7). `PropRange` exists as
  `bt_core::collections::RunHandle`** (start and count of a run of a
  `RunPool`, the cube's two halfwords). Options: (a) the alias `pub type
  PropRange = RunHandle`; (b) no alias, `RunHandle` everywhere.
  Recommendation: (a), the name says what the handle is for. Assumed: (a).
- **Q-g2-21 (author). Node bits without a firm meaning:** shape bit 0
  (`passes_on`: named from the chain walk; the loader and
  `gs/propmarker.c` treat it as an "enabled" bit), links bit 8 (`is_end`)
  and the byte at +0x0B (`reserved`). Recommendation: accept; 4b's
  `prop_search` reads the first two and may rename them.
- **Q-g2-22 (against the interface plan, §5.2). The data of a kind that
  lives in the framework** (the prop lighter here, the shadow in group
  1): the descriptor's numbers are the kind's initialised data (R-1.10).
  Options: (a) `info()` takes them from a table the loader fills; (b)
  literals in `info()` as for wave 5's kinds, if D-27 means that.
  Recommendation: decide once for both kinds and wave 5. Assumed: the
  plan fixes only the hooks (`first_update`, `update`, the spawn hook
  `construct_from_argument`, the alternative update and the draw hook
  from group 1 and 3).
- **Q-g2-23 (against the interface plan, §5.4). `prop_model`'s row** says
  `prop: &NodeProp` and a `u16` result. By the C the argument is a cube
  prop (every caller passes one; a node's first halfword is its x
  position) and the result is the table's `s16`, sign-extended.
  Recommendation: `prop_model(table, prop: &CubeProp) -> i32`. Assumed:
  that (the row's own contract, "its first halfword's high bits", holds
  only for a cube prop).
- **Q-g2-24 (author). Cube prop bits 5 and 2.** Bit 5 is `replaced` for
  a model and the mirror flag for a marker's sprite; bit 2 is cleared in
  every new prop and has no reader found, so it has no view.
  Recommendation: accept.

## 12. Checks

- [x] The C of every function was read in full; 51 functions appear once
      (25 + 14 + 2 + 1 + 6 + 3): merged 6 (two begin/end pairs, two
      copies into `bt_core`), split 2, dropped 1.
- [x] Stop points and wraps filled ("none" checked: the only float
      conversions are the phase, bounded, and the prop lighter's).
- [x] Specials for every comparison (§9).
- [x] References into the arrays cite O14 (`NodePropRef`,
      `CubePropRef`); the alias of X10 is named.
- [x] O1 to O4 cited (X11, X13, X14); the views return `bool` for one
      bit (R-flag-type).
- [x] No `&mut` output (X12).
- [x] Greps: `RunPool`, `RunHandle`, `FreeListPool` (`bt_core`),
      `CubeProp`, `Prop`, `RunHandle` in `mapping/types.toml`,
      `short_to_int`, `short_to_float`, `float_to_int`, `Rng::next_unit`.
- [x] One representation: a prop reference is an element index
      everywhere; a range is `PropRange`.
- [x] No long function; no signature above four parameters.
- [ ] Names: provisional ones in Q-g2-21, Q-g2-24.
- [x] Initialised data named as ROM content (T31, T32); no values.
- [x] No body, no formula, no quoted C.
- [x] Compiled (`workers/p4a/g2/src/props.rs`).
- [ ] Not checked: the [D] results against the assembly (F71, F72, F76,
      F77, F100: argued from the callers' use); whether a real heap
      leaves a marker's back-pointer stale in a way X10 would hide.
