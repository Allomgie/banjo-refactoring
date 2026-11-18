# Plan: bt_game::subsystems::camera::node_db (from overlays/ca/dbfunc.c, overlays/ca/dbmgrDll.c, overlays/ca/dbio.c, decomp dd255b2)

Group L1, unit 5 of 8. Progress note and group questions: `modes.md`.

## 1. Summary

The camera-node database holds, per map, numbered slots ("nodes"), each
with a kind (1 to 8) and an index into that kind's records: volumes
(fixed position, place, dolly, settings, spiral) and spline nodes
(position, relative, timed). The root (4b-3) owns the database
(`Cameras::nodes`, `NodeDatabase`) and selects the current node; this
leaf creates and frees it, inserts nodes with per-kind defaults, reads a
map's node section from the setup file, and gives each field of the
current record a getter and a setter.

Shape: free functions over the root's state (R-leaf). The records stay
the root's bytes per kind (4b-3 T3, strides from ROM); the field view is
one offset table (`field_offset`, the seventeen locators merged, R-4.8)
and typed getters/setters that read and write big-endian words at those
offsets. The storage steps on the root's record are an extension trait
of the leaf (`NodeStorage`).

## 2. Contract (ids C)

| Id | Original (callers) | Reads / writes | Calls | Stop points | Raw values | Wraps | Argument domain | Adapter | Not observable |
|---|---|---|---|---|---|---|---|---|---|
| C1 | the seventeen locators (C2) | – | root `current_kind`, `current_data` | the root's V5 (no current node) | – | none | kinds 1 to 8; any other: none | the record's address from the kind's bytes, the index and the stride | – |
| C2 | `cadbfunc_entrypoint_0` to `_35` (modes, pod's sub-cameras, root `apply_camera_volume`, `ch/flysaucer`, `ch/gameselect`, `ch/quiz` (wave 5); setters: C4, C5 only) | the current record's field | C1 | as C1 | `_16`/`_17` an `s16`; `_22`, `_24`, `_26`, `_30`, `_34` whole words; `_28` sets/clears any mask; `_29` 0/1 | none | masks: literals; values: map data | the 0/1 result and the out-value: `Option` | the out-value of a missing field (the caller's) |
| C3 | `cadbmgrDll_entrypoint_0`, `_1` (root `create_node_database_from`, `free_node_database`) | w the header: counts, data none, slot count; then the root's reset | root `NodeDatabase::reset` | none | slot count as given | none | slot count: tag 0x14 or the default (map data, 1 to 0xFF in practice) | the header's address; the node table's slack (count + 2 entries) | – |
| C4 | `func_808000F4` (C5) | w every field the kind has | root `kind_of`, `select`; `camera_position`, `camera_rotation` (kinds 1, 2, 3, 5); the setters | V4 of the root (a slot beyond the table) | – | none | – | – | – |
| C5 | `cadbmgrDll_entrypoint_2` (root `set_node_kind`) | r/w the node table, counts, records | F44, F43, F45, C4 | none | entries as bytes (`u8` index) | the index byte `+1` (`wrapping_add` at 0xFF: 256 records of a kind) | kind, slot: map data | – | – |
| C6 | `func_808003D8`, `func_808004C4`, `func_80800528`, `func_808005AC` (C5) | counts, records, current node −1, current data none | root `NodeStrides::stride` | none | – | none | – | a resize from 0 makes one record (the C allocates one stride, whatever the count: count is 1 there) | the handle table (D-20) |
| C7 | `func_80800000_cadbio`, `cadbio_entrypoint_0` (root R-leaf `load_camera_nodes`, the world's lifecycle) | the database through C3 and the setters | `Reader::next_tag_is`, `expect_u32`, `expect_u32s`, `expect_u16`; root `free_node_database`, `create_node_database_from`, `set_node_kind`; the setters | **V9: tag 2 before any tag 1 reads the undefined kind** | floats as the words' bits; tag 0xA the halfword as `i16` | `as i16` | the map's setup data | – | the setters' results (ignored) |

**Exceptions.** O6: the getters return `Option` (the C's found flag and
its out-pointer); F39 (create) stores the new database into the root
(D7: the C writes through the root's pointer). O7: none.

## 3. State

| Original | Class | Becomes |
|---|---|---|
| the database header and per-kind blocks | game state (the root's) | `NodeDatabase` (4b-3 T3) with the demands of Q-4dL1-35 |
| `D_80800630` | initialised data | `NodeDefaults` (T4), ROM content in the leaves' tables |
| the handles of the kinds' blocks | mechanism | `Option<Vec<u8>>` (4b-3, D-20) |

## 4. Types and 5. Functions

```rust
//! Unit 5 (`node_db.md`): `bt_game::subsystems::camera::node_db`, the
//! camera-node database's leaf (`overlays/ca/dbfunc.c`, `dbmgrDll.c`,
//! `dbio.c`). The database itself is the root's `NodeDatabase` (4b-3 T3);
//! this unit creates it, inserts nodes, reads the map's node section and
//! gives the typed field view of the current node's record.

use crate::g3::camera::{CameraState, CameraWorld};
use crate::g3::standins::ViewWorld;
use crate::g3::views::NodeDatabase;
use crate::outside::CurrentViewWorld;
use bt_assets::level::stream::Reader;
use bt_core::math::vec3::Vec3;

/// T1. The kinds of node (the database's kind byte, 1 to 8) [O2: map data;
/// the names are the readers' uses].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NodeKind(pub u8);

impl NodeKind {
    pub const FIXED_POSITION: Self = Self(1);
    pub const PLACE: Self = Self(2);
    pub const DOLLY: Self = Self(3);
    pub const SETTINGS: Self = Self(4);
    pub const POSITION_SPLINE: Self = Self(5);
    pub const RELATIVE_SPLINE: Self = Self(6);
    pub const SPIRAL: Self = Self(7);
    pub const TIMED_SPLINE: Self = Self(8);
}

/// T2. The flag word of a record (the `flags` field) [O2: map data; any
/// bit; the named ones have readers].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct NodeFlags(pub u32);

impl NodeFlags {
    /// The fixed-position and dolly modes resolve the camera against the
    /// walls (root `resolve_frame`).
    pub const RESOLVE_COLLISIONS: Self = Self(0x1);
    /// The fixed-position mode keeps the node's height; set by the kind-1
    /// defaults.
    pub const FIXED_HEIGHT: Self = Self(0x2);
    /// The root's camera volume: the volume applies in the states that ask.
    pub const STATE_GATED: Self = Self(0x4);
    /// The node camera's cut key.
    pub const CUT: Self = Self(0x8);
    /// The root's settings volume: keep the zoom to restore it.
    pub const SAVE_ZOOM: Self = Self(0x10);
    /// The root's settings volume: its own byte (`unk_5` of the control
    /// block), the slope and the avoidance switches.
    pub const CONTROL_BYTE: Self = Self(0x20);
    pub const NO_SLOPE: Self = Self(0x40);
    pub const NO_AVOIDANCE: Self = Self(0x80);
    /// The timed spline's key flags (L8 `KeyFlags`).
    pub const ENDS_SECTION: Self = Self(0x100);
    pub const STARTS_SECTION: Self = Self(0x200);
    pub const BRANCH: Self = Self(0x400);
}

/// T3. The fields of a record; each kind has some of them at its own
/// offset (the seventeen locators of `dbfunc` are one table, R-4.8).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NodeField {
    Position,
    Rotation,
    Target,
    Spring,
    AlternateSpring,
    Speed,
    FieldOfView,
    Zoom,
    NextNode,
    NearDistance,
    FarDistance,
    PitchRange,
    Number,
    ZoomLevel,
    Flags,
    RollFactor,
    SwayAmount,
}

/// T4. ROM content (R-1.10): the zero vector `D_80800630` the defaults
/// copy (one `Vec3` of the overlay's data), loaded with the leaves' tables.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct NodeDefaults {
    pub vector: Vec3,
}

/// The world of the node functions.
pub trait NodeDbWorld: CameraState + CameraWorld + ViewWorld + CurrentViewWorld {}
impl<W: CameraState + CameraWorld + ViewWorld + CurrentViewWorld> NodeDbWorld for W {}

// ===================================================================== dbfunc: the field view

/// F1. The byte offset of a field in a kind's record; `None` when the kind
/// lacks it (the C's 0). [Merged: the seventeen `func_808xxxxx_cadbfunc`
/// locators, one function with the field as parameter; the per-kind
/// offsets are one `const` table, named once.]
#[doc(alias = "func_80800000_cadbfunc")]
#[doc(alias = "func_80800120_cadbfunc")]
#[doc(alias = "func_80800224_cadbfunc")]
#[doc(alias = "func_808002F8_cadbfunc")]
#[doc(alias = "func_808003EC_cadbfunc")]
#[doc(alias = "func_808004E0_cadbfunc")]
#[doc(alias = "func_808005B8_cadbfunc")]
#[doc(alias = "func_808006A8_cadbfunc")]
#[doc(alias = "func_80800798_cadbfunc")]
#[doc(alias = "func_80800888_cadbfunc")]
#[doc(alias = "func_80800960_cadbfunc")]
#[doc(alias = "func_80800A1C_cadbfunc")]
#[doc(alias = "func_80800AD8_cadbfunc")]
#[doc(alias = "func_80800BE0_cadbfunc")]
#[doc(alias = "func_80800C9C_cadbfunc")]
#[doc(alias = "func_80800E80_cadbfunc")]
#[doc(alias = "func_80800F3C_cadbfunc")]
pub fn field_offset(kind: u8, field: NodeField) -> Option<usize> { todo!() }

/// F2. The current record's bytes of a field (the root's current kind and
/// data, 4b-3 F41/F42); `None` when the kind lacks it.
pub fn current_field<W: CameraState>(world: &W, field: NodeField) -> Option<&[u8]> { todo!() }
pub fn current_field_mut<W: CameraState>(world: &mut W, field: NodeField) -> Option<&mut [u8]> { todo!() }

/// F3 to F38: the getters (`None`: the kind lacks the field, the C's 0 and
/// the untouched out-value, O6) and the setters (false likewise).
#[doc(alias = "cadbfunc_entrypoint_0")]
pub fn node_position<W: CameraState>(world: &W) -> Option<Vec3> { todo!() }
#[doc(alias = "cadbfunc_entrypoint_1")]
pub fn set_node_position<W: CameraState>(world: &mut W, position: &Vec3) -> bool { todo!() }
#[doc(alias = "cadbfunc_entrypoint_2")]
pub fn node_rotation<W: CameraState>(world: &W) -> Option<Vec3> { todo!() }
#[doc(alias = "cadbfunc_entrypoint_3")]
pub fn set_node_rotation<W: CameraState>(world: &mut W, rotation: &Vec3) -> bool { todo!() }
#[doc(alias = "cadbfunc_entrypoint_4")]
pub fn node_target<W: CameraState>(world: &W) -> Option<Vec3> { todo!() }
#[doc(alias = "cadbfunc_entrypoint_5")]
pub fn set_node_target<W: CameraState>(world: &mut W, target: &Vec3) -> bool { todo!() }
#[doc(alias = "cadbfunc_entrypoint_6")]
pub fn node_spring<W: CameraState>(world: &W) -> Option<(f32, f32)> { todo!() }
#[doc(alias = "cadbfunc_entrypoint_7")]
pub fn set_node_spring<W: CameraState>(world: &mut W, stiffness: f32, damping: f32) -> bool { todo!() }
#[doc(alias = "cadbfunc_entrypoint_8")]
pub fn node_alternate_spring<W: CameraState>(world: &W) -> Option<(f32, f32)> { todo!() }
#[doc(alias = "cadbfunc_entrypoint_9")]
pub fn set_node_alternate_spring<W: CameraState>(world: &mut W, first: f32, second: f32) -> bool { todo!() }
#[doc(alias = "cadbfunc_entrypoint_10")]
pub fn node_speed<W: CameraState>(world: &W) -> Option<f32> { todo!() }
#[doc(alias = "cadbfunc_entrypoint_11")]
pub fn set_node_speed<W: CameraState>(world: &mut W, speed: f32) -> bool { todo!() }
#[doc(alias = "cadbfunc_entrypoint_12")]
pub fn node_field_of_view<W: CameraState>(world: &W) -> Option<f32> { todo!() }
#[doc(alias = "cadbfunc_entrypoint_13")]
pub fn set_node_field_of_view<W: CameraState>(world: &mut W, fov: f32) -> bool { todo!() }
#[doc(alias = "cadbfunc_entrypoint_14")]
pub fn node_zoom<W: CameraState>(world: &W) -> Option<f32> { todo!() }
#[doc(alias = "cadbfunc_entrypoint_15")]
pub fn set_node_zoom<W: CameraState>(world: &mut W, zoom: f32) -> bool { todo!() }
#[doc(alias = "cadbfunc_entrypoint_16")]
pub fn next_node<W: CameraState>(world: &W) -> Option<i16> { todo!() }
#[doc(alias = "cadbfunc_entrypoint_17")]
pub fn set_next_node<W: CameraState>(world: &mut W, node: i16) -> bool { todo!() }
#[doc(alias = "cadbfunc_entrypoint_18")]
pub fn node_near_distance<W: CameraState>(world: &W) -> Option<f32> { todo!() }
#[doc(alias = "cadbfunc_entrypoint_19")]
pub fn set_node_near_distance<W: CameraState>(world: &mut W, distance: f32) -> bool { todo!() }
#[doc(alias = "cadbfunc_entrypoint_20")]
pub fn node_far_distance<W: CameraState>(world: &W) -> Option<f32> { todo!() }
#[doc(alias = "cadbfunc_entrypoint_21")]
pub fn set_node_far_distance<W: CameraState>(world: &mut W, distance: f32) -> bool { todo!() }
/// [D: the locator's kind-4 path has no `return`; the record's address
/// passes in `$v0`, asm checked.]
#[doc(alias = "cadbfunc_entrypoint_22")]
pub fn node_pitch_range<W: CameraState>(world: &W) -> Option<i32> { todo!() }
#[doc(alias = "cadbfunc_entrypoint_23")]
pub fn set_node_pitch_range<W: CameraState>(world: &mut W, range: i32) -> bool { todo!() }
#[doc(alias = "cadbfunc_entrypoint_24")]
pub fn node_number<W: CameraState>(world: &W) -> Option<i32> { todo!() }
#[doc(alias = "cadbfunc_entrypoint_25")]
pub fn set_node_number<W: CameraState>(world: &mut W, number: i32) -> bool { todo!() }
#[doc(alias = "cadbfunc_entrypoint_26")]
pub fn node_zoom_level<W: CameraState>(world: &W) -> Option<i32> { todo!() }
#[doc(alias = "cadbfunc_entrypoint_27")]
pub fn set_node_zoom_level<W: CameraState>(world: &mut W, level: i32) -> bool { todo!() }
#[doc(alias = "cadbfunc_entrypoint_28")]
pub fn set_node_flag<W: CameraState>(world: &mut W, mask: NodeFlags, on: bool) -> bool { todo!() }
#[doc(alias = "cadbfunc_entrypoint_29")]
pub fn node_has_flags<W: CameraState>(world: &W, mask: NodeFlags) -> Option<bool> { todo!() }
#[doc(alias = "cadbfunc_entrypoint_30")]
pub fn node_flags<W: CameraState>(world: &W) -> Option<NodeFlags> { todo!() }
#[doc(alias = "cadbfunc_entrypoint_31")]
pub fn set_node_flags<W: CameraState>(world: &mut W, flags: NodeFlags) -> bool { todo!() }
#[doc(alias = "cadbfunc_entrypoint_32")]
pub fn node_roll_factor<W: CameraState>(world: &W) -> Option<f32> { todo!() }
#[doc(alias = "cadbfunc_entrypoint_33")]
pub fn set_node_roll_factor<W: CameraState>(world: &mut W, factor: f32) -> bool { todo!() }
#[doc(alias = "cadbfunc_entrypoint_34")]
pub fn node_sway_amount<W: CameraState>(world: &W) -> Option<i32> { todo!() }
#[doc(alias = "cadbfunc_entrypoint_35")]
pub fn set_node_sway_amount<W: CameraState>(world: &mut W, amount: i32) -> bool { todo!() }

// ===================================================================== dbmgrDll: storage

/// F39. Creates the database with room for `slot_count` nodes, stores it
/// in the root (`Cameras::nodes`) and resets it (root F36). [O6 exception
/// D7: the C writes the block through the root's pointer.]
#[doc(alias = "cadbmgrDll_entrypoint_0")]
pub fn create_database<W: NodeDbWorld>(world: &mut W, slot_count: i32) { todo!() }
/// F40. Resets and drops the database [D: declared `int`, no `return`;
/// no reader].
#[doc(alias = "cadbmgrDll_entrypoint_1")]
pub fn free_database<W: NodeDbWorld>(world: &mut W) { todo!() }
/// F41. The defaults of the node in `slot` (the current view's pose for
/// kinds 1, 2, 3, 5; the defaults' vector otherwise; the per-kind extras).
#[doc(alias = "func_808000F4_cadbmgrDll")]
pub fn set_defaults<W: NodeDbWorld>(world: &mut W, slot: i32) { todo!() }
/// F42. Inserts a node of `kind` at `slot`: false when the slot has a
/// kind; else re-indexes, grows the kind's records, shifts, defaults.
#[doc(alias = "cadbmgrDll_entrypoint_2")]
pub fn insert_node<W: NodeDbWorld>(world: &mut W, kind: i32, slot: i32) -> bool { todo!() }

/// F43 to F46: the storage steps on the root's record (an extension trait
/// of the leaf, so that the root's type keeps its plan).
pub trait NodeStorage {
    /// F43. A kind's records resized to `count` (0 drops them); the current
    /// node forgotten. [D: declared `s32`, returns 1; no reader.]
    #[doc(alias = "func_808003D8_cadbmgrDll")]
    fn resize_kind(&mut self, kind: i32, count: i32, stride: i32);
    /// F44. The index the new node of `kind` at `slot` gets.
    #[doc(alias = "func_808004C4_cadbmgrDll")]
    fn insertion_index(&self, kind: i32, slot: i32) -> i32;
    /// F45. The records of `kind` from `index` on moved up by one. [D:
    /// declared `int`, no `return`.]
    #[doc(alias = "func_80800528_cadbmgrDll")]
    fn shift_records_up(&mut self, kind: i32, index: i32, stride: i32);
    /// F46. One record copied within a kind.
    #[doc(alias = "func_808005AC_cadbmgrDll")]
    fn copy_record(&mut self, kind: i32, from: i32, to: i32, stride: i32);
}

impl NodeStorage for NodeDatabase {
    fn resize_kind(&mut self, kind: i32, count: i32, stride: i32) { todo!() }
    fn insertion_index(&self, kind: i32, slot: i32) -> i32 { todo!() }
    fn shift_records_up(&mut self, kind: i32, index: i32, stride: i32) { todo!() }
    fn copy_record(&mut self, kind: i32, from: i32, to: i32, stride: i32) { todo!() }
}

// ===================================================================== dbio: the map's node section

/// F47. The records of the section, tag by tag, until the end tag. A
/// kind's index before any kind tag reads an undefined local (row V9).
#[doc(alias = "func_80800000_cadbio")]
pub fn read_node_records<W: NodeDbWorld>(world: &mut W, file: &mut Reader) { todo!() }
/// F48. The section (R-leaf `CameraWorld::load_camera_nodes`): frees the
/// database, creates it with the section's slot count (tag 0x14, else the
/// default), reads the records.
#[doc(alias = "cadbio_entrypoint_0")]
pub fn load_camera_nodes<W: NodeDbWorld>(world: &mut W, file: &mut Reader) { todo!() }
```

| Id | Original(s) | Rust item | Kind | Contract row | fixed/preferred |
|---|---|---|---|---|---|
| F1 | the seventeen locators (`func_80800000`, `_80800120`, `_80800224`, `_808002F8`, `_808003EC`, `_808004E0`, `_808005B8`, `_808006A8`, `_80800798`, `_80800888`, `_80800960`, `_80800A1C`, `_80800AD8`, `_80800BE0`, `_80800C9C`, `_80800E80`, `_80800F3C`; `_cadbfunc`) | `field_offset` | merged (one function with the field as parameter; one offset table) | C1 | fixed |
| F2 | – | `current_field`, `current_field_mut` | helper | C1 | preferred |
| F3 to F38 | `cadbfunc_entrypoint_0` to `_35` | `node_position` … `set_node_sway_amount` (one each, in order) | ported | C2 | fixed |
| F39, F40 | `cadbmgrDll_entrypoint_0`, `_1` | `create_database`, `free_database` | ported (R-leaf) | C3 | fixed |
| F41 | `func_808000F4_cadbmgrDll` | `set_defaults` | ported | C4 | fixed |
| F42 | `cadbmgrDll_entrypoint_2` | `insert_node` | ported (R-leaf) | C5 | fixed |
| F43 to F46 | `func_808003D8`, `func_808004C4`, `func_80800528`, `func_808005AC` (`_cadbmgrDll`) | `NodeStorage::resize_kind`, `insertion_index`, `shift_records_up`, `copy_record` | ported | C6 | fixed |
| F47, F48 | `func_80800000_cadbio`, `cadbio_entrypoint_0` | `read_node_records`, `load_camera_nodes` | ported (R-leaf) | C7 | fixed |

63 functions: 46 ported one to one, 17 merged into F1. Environment:
`NodeDbWorld` (root `CameraState`, `CameraWorld`, `ViewWorld`; the
stand-in `CurrentViewWorld`); `bt_assets::level::stream::Reader`.

## 6. The cut

One file. The offset table is a `const` per kind and field next to F1;
F3 to F38 share two private helpers (read/write a word, a halfword, a
vector at an offset). F47 is a chain of tag tests: a private table of
(tag, setter) is rejected (the tags differ in reader and arity, and the
C's order of tests is the behaviour); the chain stays, one line each.

## 7. Idioms

- **I1 (fixed). Missing fields.** A setter on a kind without the field
  does nothing and returns false; the defaults (F41) call all of them, as
  the C, and only the kind's fields change.
- **I2 (fixed). Bytes, big-endian.** The records are the root's bytes;
  every read and write is a big-endian word at the table's offset, so the
  adapter copies records as they are and padding stays as written (O10).

## 8. Names

| Id | Original | Rust |
|---|---|---|
| N1 | kinds 1 to 8 | `NodeKind` (by the readers: fixed position, place, dolly, settings, position spline, relative spline, spiral, timed spline) |
| N2 | `_0`/`_1` … `_34`/`_35` | `node_position`, `node_rotation`, `node_target`, `node_spring` (the dynamic camera's spring: stiffness, damping), `node_alternate_spring` (a second pair: read and stored by the modes, never used), `node_speed`, `node_field_of_view`, `node_zoom`, `next_node`, `node_near_distance`, `node_far_distance`, `node_pitch_range` (settings: `set_preset`'s range), `node_number` (a settings preset, a placement id, a spiral's count, a key time), `node_zoom_level`, `set_node_flag`, `node_has_flags`, `node_flags`, `node_roll_factor`, `node_sway_amount` |
| N3 | flag bits | `NodeFlags` |
| N4 | 4b-3's `node_word(entry)`, `node_bit(mask)`, `node_float(entry)` | the typed getters above (Q-4dL1-36) |

## 9. For the specification and the adapter

- **Layouts:** the per-kind offsets of the seventeen fields as the C's
  locators (the adapter takes them from `field_offset`); the header:
  counts +0x00, handles +0x20, current node +0x30, current data +0x34,
  slot count +0x38, node table +0x3C (two bytes per slot).
- **Raw values:** flag words with high bits; `next_node` −1 and 0x7FFF;
  the index byte at 0xFF before an insert of the same kind.
- **Thresholds:** in F44 `slot < i` (slot equal to, one below, one above
  an entry of the kind); in F45 `index < count − 1` (equal and one off).
- **Stubs, in order:** the root's `current_kind`/`current_data` (each
  kind 0 to 9), `select`, `kind_of`, `reset`, `stride`; `camera_position`,
  `camera_rotation`; the reader's tag tests in the C's order.
- **Panics (DEVIATIONS rows):** V9 "node loader: index before kind" (the
  C passes an undefined local; map data always has the kind first —
  glitch candidate only by a broken file).
- **Unit tests only:** inserting three nodes of one kind at slots 5, 2,
  9 and the record order that results.

## 10. Considered and rejected

- Typed records per kind (`Vec<FixedPositionNode>` …): rejected, the
  root's `NodeDatabase` (4b-3 T3, fixed there) holds bytes with ROM
  strides, and the strides may exceed the fields (padding the modes never
  read); the author kept bytes (P2-126, Q-4dL1-37).
- Seventeen locator functions: rejected, one table (R-4.8).

## 11. Open questions

- **Q-4dL1-35 (demand on 4b-3, answers Q-4b3-8).** `kind_words` are the
  record counts per kind (`record_counts`); +0x38 is the slot count the
  creation stores (not `last_node`): `slot_count`, and the reset clears
  `slot_count + 1` entries inside the allocation's slack, so `nodes`
  holds `slot_count + 2` entries. The section's tag 0x14 (the mapping's
  "asset id", default 0x7D) is this slot count: `create_node_database_from
  (asset)` takes `slot_count`. Recommendation: as written.
  **Settled (2026-11-18, P3-07):** settled by this unit: `record_counts`
  per kind and `slot_count` at +0x38; 4b-3 applies the change (P4-06).
- **Q-4dL1-36 (demand on 4b-3).** Replace the R-leaf proposals
  `node_word(entry)`, `node_bit(mask)`, `node_float(entry)`,
  `node_position()`, `node_rotation()` by the typed getters of F3 to F38
  (returning `Option`); `set_up_node_database(asset) -> i32` by
  `create_database(slot_count)`, `free_node_leaf()` by `free_database()`,
  `change_node_kind(node, kind)` by `insert_node(kind, slot) -> bool`.
  **Answered (2026-11-18, P4-06):** as written; 4b-3's plan takes the
  typed getters and the three renamed R-leaf calls (applied by the 4b-3
  plan's editor).
- **Q-4dL1-37 (author).** Typed records instead of bytes (a demand that
  would change 4b-3 T3). Recommendation: keep bytes (no padding rule
  needed; the adapter copies).
  **Answered (2026-11-18, P2-126):** keep bytes, as the planner; 4b-3 T3
  is unchanged.

## 12. Checks

- [x] C of all 63 functions read in full; each once in the table.
- [x] Contract complete; stop points (root's V4/V5, V9), wraps (C5, C7).
- [x] Thresholds with bands (§9).
- [x] Record refs are 4b-3's `NodeDataRef` (O14).
- [x] Closed sets and flags: `NodeKind`, `NodeFlags` (O2).
- [x] O6 exceptions stated.
- [x] Grep: 4b-3's `NodeDatabase`, `NodeDataRef`, `NodeStrides` reused;
      `Reader` from `bt_assets`.
- [x] No values of `D_80800630` or the defaults' literals in the plan.
- [x] Declarations compile.
- Not checked: wave 5's three readers beyond their entry numbers.
