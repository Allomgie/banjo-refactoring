# Plan: `bt_game_core::world::triggers` (from `core2/1EA78C0.c`, `core2/1EAEB40.c`; decomp `dd255b2`)

Read `manager.md` §0 first.

## 1. Summary

A trigger is a plain node prop that sets something off when a marker of
the right kind is inside its area. The unit decides which markers can
set off which kind of trigger (a ROM table of seven rows), keeps a bit
per trigger kind that the map has, walks the trigger nodes in the cubes
around a marker that moved, tests the marker against each node's square
or diamond, and dispatches a touched node by its kind: to a handler that
runs when the marker enters, to a map exit, or to a handler that runs in
every frame of the touch. The handlers are two tables of 80 function
pointers in the original; they become two enums and two `match`es
(R-hook).

The shape: two small functions on the state, two free functions for the
walk and the dispatch, two enums for the handlers with their
conversions from a node's selector.

## 2. Contract (ids C…)

| Id | Original (callers) | Reads / writes | Calls, in order | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | `func_800CDFD0` (1: stage F's marker move, for markers with the trigger bit) | r the marker's kind (stage F's `MarkerPacked`, bits 31..22), `marker_kinds`, `kinds_present`, the cubes' node ranges, the nodes | C3; the map's bit (`BitFieldBuffer::get_bit`, runs); `prop_position` (stage F, runs); `find_cubes_with_nodes_around(position)`; per cube of the state's list (read again each step, Q-4b1-8): `plain_node_count_mut(cube)` (one call per cube), then per plain node of the kind inside the height span and the area: C6 | C2's, inside the walk: the stores before it are those of the handlers already run | the node's trigger byte compared with the kind as an `int` | none | a marker kind without a row; a kind the map lacks; nodes of another kind; the marker exactly on the area's four sides and the height's two ends (all strict: outside); diamond and square nodes | the list of cubes as the stub's object (a NULL-ended array of cube addresses) | – |
| C2 | `func_800CE1A8` (1: C1) | – | – | the conversion of the radius times the code's literal to an integer (it cannot stop for a nine-bit radius) | – | the sums and the doubling in 32 bits | the position on each of the four sides: one sum's ends are inside (inclusive), the other's outside (strict) | – | – |
| C3 | `func_800CE21C` (1: C1) | r `marker_kinds` | – | none | – | none | each row's marker kind; one beyond | the table as `rom` | – |
| C4 | `func_800CE2DC` (1: the leaf `cube_grid`) | w `kinds_present` | `BitFieldBuffer::reinit` (runs) | none | – | none | – | – | – |
| C5 | `func_800CE308` (1: the leaf `cube_grid`) | r every cube's plain count and nodes; w `kinds_present` | `BitFieldBuffer::fill`, `set_bit` (run); `grid_layout` (state); per cube `plain_node_count_mut(cube)` | none | the node's byte +0x0A as the bit's number | none | cubes without plain nodes (not looked at); nodes that pass on (left out); trigger bytes 0 to 6 (Q-4b1-6: below 32) | – | – |
| C6 | `func_800D5318` (1: C1) | r the node's kind, selector, stamp; w the node's stamp (enter kind only) | by kind. Enter: `FrameCounter::frames` (runs); unless the stamp plus one equals it, the enter handler of the selector (C7); the stamp set to the frame. Map exit: `use_map_exit(node, map, exit, condition, marker)`. Touch: the touch handler of the selector (C8). Other kinds: nothing | none | the map is the node's id plus a literal, as a `MapId` | the stamp plus one in 32 bits; the map's sum cut to 16 bits | each kind and one other; the stamp at frame - 1 (no call), frame, 0; selectors of every handler | the node as a reference; the handlers' callees as stubs | – |
| C7 | `D_8011B680` (the enter handlers; C6) | – | one of: nothing; `warp_to_code_chamber`, `warp_to_jade_snake_grove`, `warp_from_temple`, `empty_warp_trigger` (the leaf `goto`); `code_chamber_hit` (the leaf of `cheats`); `pot_o_gold_lamp_touched`, `start_prison_dialog` (wave 5) | none | – | none | – | – | – |
| C8 | `D_8011B7C0` (the touch handlers; C6) | – | one of: nothing; `leave_camera_path(node, marker)`, `enter_camera_path(node, marker)` (4b's `CameraWorld`); `interrupt_58_at(position, marker)` (4c's `PlayerWorld`, with the node's position) | none | – | none | – | – | – |
| C9 | `func_800D5300`, `func_800D530C` (the tables' "nothing") | – | – | none | – | none | – | – | – |
| C10 | `func_800D5424`, `func_800D542C` (1 each: the camera's spline mode) | – | – | none | – | a 32-bit difference and sum | – | – | – |

Exceptions to O6 and O7: none.

## 3. State (ids T…)

| Original | Class | Becomes |
|---|---|---|
| `D_8012B020` (two words: a bit count and one word of bits) | game state | `Triggers::kinds_present: BitFieldBuffer` (`bt_core::collections`, ported; 4b's sketch had bytes) |
| `D_8011AA10` (seven pairs of halfwords) | initialised data | `Triggers::marker_kinds: Vec<TriggerMarkerRow>`, loaded at start-up by `bt_game` |
| `D_8011B680`, `D_8011B7C0` (80 function pointers each, defined in the C of the TU) | tables of initialised data that name functions | `EnterTriggerHandler`, `TouchTriggerHandler` and their `of(selector)` (R-hook: which selector is which handler is the conversion's code, taken from the two tables in `core2/1EAEB40.c`) |
| `D_801259B0` | a float literal of the code (Q-4b1-18) | a private constant |
| `D_8012B430` to `D_8012B432` | `subsystems::dialog`'s (4b S13) | – |

## 4. and 5. Types and functions (ids T…, F…, H…)

The compiled declarations (`workers/p4b/g1/src/triggers.rs`):

```rust
//! `world::triggers` (plan `triggers.md`): which markers set triggers off,
//! the walk over the trigger nodes around a marker (`core2/1EA78C0.c`) and
//! the dispatch to the handlers (`core2/1EAEB40.c`). Port file:
//! `world/triggers.rs`.

use bt_core::collections::BitFieldBuffer;
use bt_core::math::vec3::IntVec3;

use crate::iface::traits::{CameraWorld, CheatWorld};
use crate::spatial_grid::{GridWorld, SpatialState};
use crate::standins::*;
use crate::transit::TransitWorld;

// ---------------------------------------------------------------- types and state

/// T1 [fixed]. A kind of trigger: the byte of a trigger node, the second
/// column of the marker table, a bit of the map's set. [O2]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct TriggerKind(pub u8);

/// T2 [fixed]. A row of `D_8011AA10` (ROM content): markers of a kind set off triggers of a kind.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TriggerMarkerRow {
    pub marker_kind: u16,
    pub trigger_kind: u16,
}

/// R-4.11: the map's set has one word of bits; the table has seven rows.
pub const TRIGGER_KIND_COUNT: i32 = 7;

/// S5 [fixed, 4b]. The state of `world::triggers`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Triggers {
    /// `D_8012B020`: the trigger kinds the map has (the bit count and one word of bits).
    pub kinds_present: BitFieldBuffer,
    /// `D_8011AA10` (ROM content, seven rows; loaded at start-up by `bt_game`).
    pub marker_kinds: Vec<TriggerMarkerRow>,
    /// NEW [P4-04: Q-4dL8-15; R-1.10, filled by the loader]: L8's player
    /// control zone's tables (the two points, the three sound scripts).
    pub zone_tables: ZoneTables,
}

/// F1 [fixed, 4b]. The state trait.
pub trait TriggerState {
    fn triggers(&self) -> &Triggers;
    fn triggers_mut(&mut self) -> &mut Triggers;
}

/// F2 [fixed: `touch_triggers` is 4b's F24; the rest added by R-up].
pub trait TriggerWorld {
    /// `func_800CDFD0` (committed).
    fn touch_triggers(&mut self, marker: MarkerId);
    /// `func_800CE2DC`, `func_800CE308` (the leaf `cube_grid` calls them).
    fn init_trigger_kinds(&mut self);
    fn collect_trigger_kinds(&mut self);
    /// `func_800D5424`, `func_800D542C` (the camera's spline mode calls them).
    fn camera_path_of_selector(&mut self, selector: i32) -> i32;
    fn camera_path_node_id(&mut self, path: i32) -> i32;
}

/// T3 [fixed, R-hook]. What a trigger does on entering (the table
/// `D_8011B680`, 80 entries): the functions the table names.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum EnterTriggerHandler {
    /// `func_800D5300`: empty.
    #[doc(alias = "func_800D5300")]
    Nothing,
    /// `_gcgoto_entrypoint_9`.
    WarpToCodeChamber,
    /// `_gcgoto_entrypoint_10`.
    WarpToJadeSnakeGrove,
    /// `_gcgoto_entrypoint_11`.
    WarpFromTemple,
    /// `_gcgoto_entrypoint_7` (empty in the game, but an entry point of the leaf).
    EmptyWarp,
    /// `_chcoderoombits_entrypoint_1`.
    CodeChamberHit,
    /// `_chpotogoldgame_entrypoint_2`.
    PotOGoldLamp,
    /// `_chprisonbits_entrypoint_5`.
    PrisonDialog,
}

impl EnterTriggerHandler {
    /// F8a [fixed form; R-hook]. The handler of a selector: the conversion
    /// of the table. `None` beyond the table's 80 entries.
    pub fn of(selector: u16) -> Option<Self> { todo!() }
}

/// T4 [fixed, R-hook]. What a trigger does while touched (`D_8011B7C0`, 80 entries, the last two empty).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TouchTriggerHandler {
    /// `func_800D530C`: empty.
    #[doc(alias = "func_800D530C")]
    Nothing,
    /// `func_800A5598`.
    LeaveCameraPath,
    /// `func_800A5550`.
    EnterCameraPath,
    /// `func_80090038`.
    InterruptPlayer,
}

impl TouchTriggerHandler {
    /// F8b [fixed form; R-hook]. `None` for the two entries without a
    /// function and beyond the table.
    pub fn of(selector: u16) -> Option<Self> { todo!() }
}

/// 4a group 2's `NodeKind`: the three kinds the dispatch decides on (R-bit:
/// named by their reader; additions to 4a's type).
pub trait TriggerNodeKinds {
    /// 3: a trigger that fires when a marker enters it (not while the marker was in it the frame before).
    const ENTER_TRIGGER: NodeKind = NodeKind(3);
    /// 4: a trigger that fires in every frame a marker is in it.
    const TOUCH_TRIGGER: NodeKind = NodeKind(4);
    /// 5: a map exit.
    const MAP_EXIT: NodeKind = NodeKind(5);
}
impl TriggerNodeKinds for NodeKind {}

/// An addition to 4a group 2's `NodeProp` (R-bit): bit 7 of the links word.
pub trait TriggerNodeShape {
    /// The trigger's area is a square stood on a corner.
    fn is_diamond(&self) -> bool;
}
impl TriggerNodeShape for NodeProp {
    fn is_diamond(&self) -> bool { todo!() }
}

// ---------------------------------------------------------------- functions (F3-F11)

/// What the walk and the dispatch reach.
pub trait TriggerDispatch:
    TriggerState + SpatialState + GridWorld + PropsAccess + EngineWorldAdditions + TransitWorld + CameraWorld
    + CheatWorld + CodeChamber + MinigameWorld + EnvironmentsWorld + PlayerWorld
{
}

/// NEW in `CheatWorld` (the leaf `code_chamber`; stand-in trait here).
pub trait CodeChamber {
    /// `_chcoderoombits_entrypoint_1` (L4's `code_chamber_hit(world, hit)`;
    /// the original's first argument is unused and dropped: P4-04, Q-4dL4-23).
    fn code_chamber_hit(&mut self, hit: i32);
}

/// F3 [fixed, 4b]. Lets a marker set off the triggers it touches: nothing
/// for a marker kind without a trigger kind or a kind the map lacks; else
/// every plain node of that trigger kind in the cubes with nodes around
/// the marker whose height span and whose square or diamond hold the
/// marker goes to [`dispatch_trigger`], in the cubes' and the nodes' order.
#[doc(alias = "func_800CDFD0")]
pub fn touch_triggers<W: TriggerDispatch>(world: &mut W, marker: MarkerId) { todo!() }

/// H1 [preferred]. Whether a trigger node's area holds a whole-unit
/// position: strictly inside the height span, then the diamond or the
/// square test.
fn trigger_holds(node: &NodeProp, position: &IntVec3) -> bool { todo!() }

/// F4 [fixed]. The diamond test: the position against a square of half
/// diagonal `radius` stood on a corner (the scaled radius truncated; one
/// diagonal's sum test is inclusive, the other's strict).
#[doc(alias = "func_800CE1A8")]
pub fn in_diamond(position: &IntVec3, centre: &IntVec3, radius: i32) -> bool { todo!() }

impl Triggers {
    /// F5 [fixed; O4]. The trigger kind the markers of a kind set off:
    /// the first row with the marker kind; `None` without one.
    #[doc(alias = "func_800CE21C")]
    pub fn trigger_kind_of(&self, marker_kind: i32) -> Option<TriggerKind> { todo!() }

    /// F6 [fixed]. Sets the map's set up: seven bits, cleared.
    #[doc(alias = "func_800CE2DC")]
    pub fn init_kinds(&mut self) { todo!() }
}

/// F7 [fixed]. Makes the map's set anew: cleared, then every cube with
/// plain nodes gives the trigger byte of each of its nodes that does not pass on.
#[doc(alias = "func_800CE308")]
pub fn collect_trigger_kinds<W: TriggerState + SpatialState + PropsAccess>(world: &mut W) { todo!() }

/// F8 [fixed]. A marker touched a trigger node: by the node's kind, the
/// enter handler (not when the node's stamp says it was touched in the
/// frame before this one; the stamp is set to this frame either way), the
/// map exit, or the touch handler; nothing for other kinds. Panics for a
/// selector without a function (the original calls through the table unchecked).
#[doc(alias = "func_800D5318")]
pub fn dispatch_trigger<W: TriggerDispatch>(world: &mut W, node: NodePropRef, marker: MarkerId) { todo!() }

/// F9 [fixed]. The `match` over [`EnterTriggerHandler`].
pub fn run_enter_trigger<W: TriggerDispatch>(world: &mut W, handler: EnterTriggerHandler, node: NodePropRef, marker: MarkerId) { todo!() }

/// F10 [fixed]. The `match` over [`TouchTriggerHandler`].
pub fn run_touch_trigger<W: TriggerDispatch>(world: &mut W, handler: TouchTriggerHandler, node: NodePropRef, marker: MarkerId) { todo!() }

/// F11 [fixed]. The number of the camera path an entry trigger's selector
/// stands for (the selector less a literal: the place of the table's
/// camera-path entries), and the node id that belongs to a camera path's
/// number (the number plus a literal). Wrapping. Each has one caller, the
/// camera's spline mode. [D]: implicit `int`.
#[doc(alias = "func_800D5424")]
pub fn camera_path_of_selector(selector: i32) -> i32 { todo!() }
#[doc(alias = "func_800D542C")]
pub fn camera_path_node_id(path: i32) -> i32 { todo!() }
```

Catalogue entries: new `Triggers`, `TriggerKind`, `TriggerMarkerRow`,
`EnterTriggerHandler` (origin `D_8011B680`), `TouchTriggerHandler`
(origin `D_8011B7C0`).

Every function of the mapping, once: F3 to F8 and F11 (two functions)
are eight originals; `func_800D5300` and `func_800D530C` are the two
`Nothing` variants. F9 and F10 are the tables' `match`es. None deferred,
none dropped.

Additions to other plans' types (the triggers' porter writes them where
the type lives, R-bit; Q-4b1-12): `NodeKind::ENTER_TRIGGER`,
`TOUCH_TRIGGER`, `MAP_EXIT`; `NodeLinks::is_diamond` (bit 7) with
`NodeProp::is_diamond`; `NodeProp::reserved` read as the exit's
condition. NEW service methods (in `standins.rs` and `transit.rs`):
`TransitWorld::warp_to_code_chamber`, `warp_to_jade_snake_grove`,
`warp_from_temple`, `empty_warp_trigger`; `CheatWorld::code_chamber_hit`;
`MinigameWorld::pot_o_gold_lamp_touched`;
`EnvironmentsWorld::start_prison_dialog`.

## 6. The cut

One file, `world/triggers.rs` (about 150 lines of C): the state, the
traits, the walk, the dispatch, the two enums. The two `match`es (F9,
F10) are the "interpreter" of the unit: one place that decodes a
selector (`of`), one handler per variant, each a single up-call.

## 7. Idioms

- **F3's walk in the problem's terms:** for each cube with nodes around
  the marker, for each of the cube's plain nodes (the first
  `plain_node_count` nodes of its range, ascending) whose trigger byte
  is the kind: touched if the marker's height lies strictly inside the
  node's height span and the marker lies in the node's area. The list of
  cubes is `world::spatial`'s state and is read by index at every step;
  the node is read through its reference at every step (a handler takes
  the world and may move nodes or ask for the neighbourhood again).
- **The area:** a square of half side `radius` (all four sides strict),
  or for a diamond node F4.
- **F4** works in 32-bit integers after one conversion: the radius times
  the square root of two, truncated, is the diamond's half diagonal.
- **F8, the enter kind:** the node's parameter word is a stamp, the
  frame of the last touch. The handler runs unless the stamp is the
  frame before this one; the stamp is written after the handler, whether
  it ran or not. So a marker that stays inside sets the trigger off once.
- **A selector without a handler:** `of` answers `None` beyond the 80
  entries and for the two entries of the touch table that hold no
  function; F8 panics there with a message (PORTING_GUIDE §6.5; the
  original jumps through the table unchecked; Q-4b1-13).
- **F5** is a `find` over the table's rows.
- **F7:** the test "the cube has plain nodes" guards the walk over
  **all** of the cube's nodes, plain or not.

## 8. Names (ids N…)

| Original | Name |
|---|---|
| a node of kind 3, 4, 5 | an **enter trigger**, a **touch trigger**, a **map exit** (4b N30: trigger; what it does is its **handler**) |
| the node's byte +0x0A | its **trigger kind** (`TriggerKind`; 4a group 2's `trigger`) |
| the node's id for kinds 3 and 4 | the **selector** (of a handler) |
| the node's parameter for kind 3 | the **stamp** |
| `D_8012B020` | `kinds_present` |
| `D_8011AA10` | `marker_kinds` |
| `func_800CDFD0`, `CE1A8`, `CE21C`, `CE2DC`, `CE308`, `D5318` | `touch_triggers` (committed), `in_diamond`, `trigger_kind_of`, `init_kinds`, `collect_trigger_kinds`, `dispatch_trigger` |
| `func_800D5424`, `D542C` | `camera_path_of_selector`, `camera_path_node_id` (Q-4b1-9) |

## 9. For the specification and the adapter

- **State:** `D_8012B020` as two words (the count 7; the bits drawn);
  `D_8011AA10` as `rom`; the two handler tables keep the build's values
  (they are data of the image), so the port's two conversions are
  compared against them through C6.
- **C1:** `func_800BDD24` is a stub that hands out an array object of
  cube addresses (one or two cubes of a small grid in the state, NULL
  ended); `func_800E9D68`, `func_800E9DD4` and the node readers of
  `gs/propctrl` run (`allow`, with the overlay loaded) or, if the
  harness cannot load an overlay beside a core TU, are stubs with
  objects; the node array as an object with two to four nodes.
  `func_800D5318` runs (the TU's own). Specials: the marker's position
  at the node's position plus and minus the radius on each axis, and one
  unit inside.
- **C2:** radii 1, 100, 511; positions on the four sides exactly.
- **C6:** one entry per kind; for the enter kind the stamp `frame - 1`,
  `frame` and 0 with the frame counter as a state word; the selector
  drawn from the selectors of all handlers and two "nothing" selectors;
  every handler's callee a stub with its two arguments as references.
  The map exit's stub logs the five arguments.
- **Stubs with a result:** `use_map_exit` (ignored by the caller).
- **Unit tests only:** `of` for selectors 80 and above and for the two
  empty entries (`None`), and the dispatch's panic there;
  `trigger_kind_of` on an empty table.

## 10. Considered and rejected

- **The handlers as `fn` values in two arrays** (a copy of the tables):
  R-hook's first row and R-4.3: the sets are closed and initialised
  data.
- **One enum for both tables:** two kinds of trigger with different
  rules for when the handler runs; a selector means different handlers
  in the two.
- **A bare `u16` selector matched in the dispatch:** O2: the conversion
  says what the other values do.
- **`Option<fn>` for "nothing":** the tables name an empty function
  there; `Nothing` is a handler, `None` is "no function".
- **`kinds_present` as `[u8; 8]` or a `u32`:** the ported
  `BitFieldBuffer` is the original's object (REVIEW_CRITERIA §4.1).
- **`i32` with -1 for "no trigger kind":** one test for none (O4).
- **A `Vec<CubeRef>` returned by the neighbourhood query for the walk:**
  Q-4b1-8.
- **The frame's test as "fired this frame":** the original compares with
  the frame before; a node touched twice in one frame fires twice.

- **`code_chamber_hit(node, marker)`:** the original's first argument is
  unused; L4's `code_chamber_hit(hit)` (P4-04, Q-4dL4-23).

## 11. Open questions

Q-4b1-6, Q-4b1-8, Q-4b1-9, Q-4b1-12, Q-4b1-13 (3), Q-4b1-18 of
`manager.md` §0.3. None of its own.

## 12. Checks

- [x] The C of all 10 functions and of the two tables was read in full;
      each function appears once.
- [x] The contract table is complete.
- [x] Thresholds: the area's sides and the height's ends (§9), the
      stamp's comparison.
- [x] Pointers into tables: nodes and cubes by reference (O14); the
      handler tables by enum.
- [x] Sets and sentinels: O2 (the handlers, `NodeKind`), O4 (the
      trigger kind).
- [x] No `&mut` output.
- [x] No duplicate type: `BitFieldBuffer`, `NodeProp`, `NodeKind` used;
      grepped `Trigger`.
- [x] No function over 80 lines; three parameters at most with the world.
- [x] Interpreter: one decoding place per table, a handler per variant.
- [x] Initialised data: the marker table as ROM content; the handler
      tables as code by R-hook; no values or selectors in the plan.
- [x] The declarations compile.
- [ ] Not checked: whether the oracle can load `gs/propctrl` beside the
      core TU (§9); the meaning of `func_800D5424` and `func_800D542C`
      beyond their two callers; the handlers' bodies (other modules').
