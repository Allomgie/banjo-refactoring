//! `subsystems::camera::node_db`: the camera-node database's leaf (TUs `ca/dbfunc.c`, `ca/dbmgrDll.c`, `ca/dbio.c`).
//!
//! The database itself is the root's [`NodeDatabase`] (`Cameras::nodes`, wave 4b); this unit creates and frees it, inserts nodes
//! with the per-kind defaults, reads the map's node section and gives the typed field view of the current node's record.
//!
//! Ported here: all 63 originals of the three TUs.
//! - `dbfunc`: the 36 entry points are the typed getters and setters ([`node_position`] to [`set_node_sway_amount`]; a getter
//!   answers `None` where the original answers 0 and leaves the caller's out-value alone, a setter answers `false`); the 17
//!   private locators, one per field, are the one table [`field_offset`].
//! - `dbmgrDll`: [`create_database`], [`free_database`], [`set_defaults`], [`insert_node`] and the storage steps of the root's
//!   record as the extension trait [`NodeStorage`].
//! - `dbio`: [`read_node_records`] and [`load_camera_nodes`].
//!
//! Where the original's globals went:
//! - The records stay the root's bytes per kind (`NodeDatabase::kind_data`, the stride per kind from the root's
//!   [`NodeStrides`](super::nodes::NodeStrides), ROM content). Every field is a big-endian word (a halfword for the next node)
//!   at the offset [`field_offset`] gives; the padding between fields stays as written.
//! - `D_80800630` (the zero vector the defaults copy) is ROM content: [`CameraNodeDefaults`], read through
//!   [`NodeViewWorld::node_defaults`]; no value is in this crate.
//!
//! Equivalence decisions:
//! - **The database's slack.** The creation allocates room for `slot_count + 2` entries and the reset clears the first
//!   `slot_count + 1` of them; the last entry keeps what the allocation held, which the port makes a default entry (\[A\]: the
//!   heap's content is not read by any caller).
//! - **\[D\] The defaults' vector is reused.** The original keeps one local vector for the defaults. For the kinds that copy
//!   the camera's pose (1, 2, 3, 5) the position, then the rotation, are read into it, so the *target* default of kinds 1 and 3
//!   is the camera's rotation (defined behaviour, reproduced). For the other kinds the vector stays the ROM's zero vector.
//! - **\[G\] The loader's end.** An unknown tag stays unread in the original, which then loops forever; the port panics
//!   ("node loader: unknown tag", DEVIATIONS row, glitch candidate: the section comes from map data). A kind tag (2) before
//!   any node tag (1) reads an undefined local in the original; the port panics ("node loader: kind before node", row V9).
//! - **\[G\] Out-of-range domains.** A kind beyond the record table, a negative slot count or a record size that does not fit
//!   panic with the messages of the functions below; the original reads or writes beside the block.
//! - **A resize from zero** makes one record, whatever the new count (the count is 1 at the only call).
//! - **Wraps.** The index byte of a node is incremented as a byte (`wrapping_add`: 256 records of a kind wrap to 0).

use std::ops::Range;

use bt_assets::level::stream::Reader;
use bt_core::math::vec3::Vec3;

use crate::subsystems::camera::nodes::{
    DEFAULT_NODE_SLOT_COUNT, NodeDatabase, NodeEntry, create_node_database_from,
    free_node_database, set_node_kind,
};
use crate::subsystems::camera::{CameraState, CameraWorld, NodeFlags};

/// The kinds of node (the database's kind byte, 1 to 8; \[O2: map data, any other byte is "no such kind"\]). The names are the
/// readers' uses.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CameraNodeKind(pub u8);

impl CameraNodeKind {
    pub const FIXED_POSITION: Self = Self(1);
    pub const PLACE: Self = Self(2);
    pub const DOLLY: Self = Self(3);
    pub const SETTINGS: Self = Self(4);
    pub const POSITION_SPLINE: Self = Self(5);
    pub const RELATIVE_SPLINE: Self = Self(6);
    pub const SPIRAL: Self = Self(7);
    pub const TIMED_SPLINE: Self = Self(8);
}

/// The flag bits of a record's flag word (\[O2: map data, any bit; the named ones have readers\]).
impl NodeFlags {
    /// The fixed-position and dolly modes resolve the camera against the walls.
    pub const RESOLVE_COLLISIONS: Self = Self(0x1);
    /// The fixed-position mode keeps the node's height; set by the kind-1 defaults.
    pub const FIXED_HEIGHT: Self = Self(0x2);
    /// The volume applies in the states that ask.
    pub const STATE_GATED: Self = Self(0x4);
    /// The node camera's cut key.
    pub const CUT: Self = Self(0x8);
    /// The settings volume keeps the zoom to restore it.
    pub const SAVE_ZOOM: Self = Self(0x10);
    /// The settings volume's own byte (the control block's `unk_5`).
    pub const CONTROL_BYTE: Self = Self(0x20);
    pub const NO_SLOPE: Self = Self(0x40);
    pub const NO_AVOIDANCE: Self = Self(0x80);
    /// The timed spline's key flags.
    pub const ENDS_SECTION: Self = Self(0x100);
    pub const STARTS_SECTION: Self = Self(0x200);
    pub const BRANCH: Self = Self(0x400);
}

/// The fields of a record; each kind has some of them, each at its own offset ([`field_offset`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CameraNodeField {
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

impl CameraNodeField {
    /// The field's size in bytes: a vector, a pair of floats, a halfword, or a word.
    const fn size(self) -> usize {
        match self {
            Self::Position | Self::Rotation | Self::Target => 12,
            Self::Spring | Self::AlternateSpring => 8,
            Self::NextNode => 2,
            _ => 4,
        }
    }
}

/// ROM content (R-1.10): the zero vector `D_80800630` that the defaults copy (one vector of the overlay's data), loaded with the
/// leaves' tables.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CameraNodeDefaults {
    pub vector: Vec3,
}

/// The calls the node defaults make outside their unit: the current view's pose and the overlay's data. One method per original
/// callee; the concrete world forwards each to the function named in its doc (the plan's stand-in `CurrentViewWorld`).
pub trait NodeViewWorld {
    /// The current view's position (`func_800E3980`, the original of `ViewWorld::camera_position`).
    fn current_view_position(&mut self) -> Vec3;
    /// The current view's rotation in degrees (`func_800E3A58`).
    fn current_view_rotation(&mut self) -> Vec3;
    /// The overlay's data `D_80800630` (ROM content).
    fn node_defaults(&mut self) -> CameraNodeDefaults;
}

/// The world of the node section's loader: the root's state and its up-calls (the database's life and a node's kind), and the
/// defaults' view.
pub trait NodeDbWorld: CameraState + CameraWorld + NodeViewWorld {}
impl<W: CameraState + CameraWorld + NodeViewWorld> NodeDbWorld for W {}

/// The panic message of a world without a database.
const NO_DATABASE: &str = "camera node database missing";
/// The panic message of a current node whose kind has no data.
const NO_DATA: &str = "camera node data missing";

// ===================================================================== dbfunc: the field view

/// The byte offset of a field in a kind's record; `None` when the kind lacks it (the locator's 0). One function for the seventeen
/// locators `func_80800000_cadbfunc` to `func_80800F3C_cadbfunc`, the field as parameter.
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
pub fn field_offset(kind: CameraNodeKind, field: CameraNodeField) -> Option<usize> {
    use CameraNodeField as F;
    use CameraNodeKind as K;
    let offset = match (field, kind) {
        (
            F::Position,
            K::FIXED_POSITION
            | K::PLACE
            | K::DOLLY
            | K::POSITION_SPLINE
            | K::RELATIVE_SPLINE
            | K::TIMED_SPLINE,
        ) => 0x0,
        (F::Rotation, K::PLACE | K::POSITION_SPLINE | K::RELATIVE_SPLINE | K::TIMED_SPLINE) => 0xC,
        (F::Target, K::FIXED_POSITION) => 0x1C,
        (F::Target, K::DOLLY) => 0x24,
        (F::Spring, K::FIXED_POSITION | K::DOLLY) => 0xC,
        (F::AlternateSpring, K::FIXED_POSITION | K::DOLLY) => 0x14,
        (F::Speed, K::POSITION_SPLINE) => 0x18,
        (F::Speed, K::RELATIVE_SPLINE) => 0x1C,
        (F::FieldOfView, K::POSITION_SPLINE | K::TIMED_SPLINE) => 0x1C,
        (F::FieldOfView, K::RELATIVE_SPLINE) => 0x20,
        (F::Zoom, K::POSITION_SPLINE | K::TIMED_SPLINE) => 0x20,
        (F::Zoom, K::RELATIVE_SPLINE) => 0x24,
        (F::NextNode, K::POSITION_SPLINE) => 0x28,
        (F::NextNode, K::RELATIVE_SPLINE) => 0x30,
        (F::NextNode, K::TIMED_SPLINE) => 0x2C,
        (F::NearDistance, K::DOLLY) => 0x1C,
        (F::NearDistance, K::RELATIVE_SPLINE) => 0x18,
        (F::FarDistance, K::DOLLY) => 0x20,
        (F::PitchRange, K::SETTINGS) => 0x0,
        (F::Number, K::SETTINGS) => 0x8,
        (F::Number, K::RELATIVE_SPLINE) => 0x2C,
        (F::Number, K::SPIRAL) => 0x0,
        (F::Number, K::TIMED_SPLINE) => 0x28,
        (F::ZoomLevel, K::SETTINGS) => 0xC,
        (F::Flags, K::SETTINGS) => 0x4,
        (F::Flags, K::DOLLY) => 0x30,
        (F::Flags, K::FIXED_POSITION | K::RELATIVE_SPLINE) => 0x28,
        (F::Flags, K::POSITION_SPLINE | K::TIMED_SPLINE) => 0x24,
        (F::RollFactor, K::SETTINGS) => 0x10,
        (F::SwayAmount, K::SETTINGS) => 0x14,
        _ => return None,
    };
    Some(offset)
}

/// The world's node database.
fn database<W: CameraState>(world: &W) -> &NodeDatabase {
    world.cameras().nodes.as_deref().expect(NO_DATABASE)
}

/// Where a field of the current record lies: the index of the kind's data and the byte range in it.
///
/// # Panics
///
/// "camera node database missing" without a database; "no current camera node" (row V5) while no node is current; "no current
/// camera record" for a current node without a record.
fn locate<W: CameraState>(world: &W, field: CameraNodeField) -> Option<(usize, Range<usize>)> {
    let database = database(world);
    let kind = database.current_kind();
    let offset = field_offset(CameraNodeKind(kind), field)?;
    let record = database.current_data().expect("no current camera record");
    let stride = world.cameras().node_strides.stride(i32::from(kind));
    let stride = usize::try_from(stride).expect("camera node stride negative");
    let start = usize::from(record.index) * stride + offset;
    Some((usize::from(kind) - 1, start..start + field.size()))
}

/// The current record's bytes of a field (the root's current kind and data); `None` when the kind lacks it.
///
/// # Panics
///
/// "camera node database missing" and "no current camera node" as the getters, and "camera node data missing" for a kind without data; a field beyond the kind's stride panics as a slice does.
pub fn current_field<W: CameraState>(world: &W, field: CameraNodeField) -> Option<&[u8]> {
    let (kind, range) = locate(world, field)?;
    let data = database(world).kind_data[kind].as_deref().expect(NO_DATA);
    Some(&data[range])
}

/// [`current_field`], writable.
pub fn current_field_mut<W: CameraState>(
    world: &mut W,
    field: CameraNodeField,
) -> Option<&mut [u8]> {
    let (kind, range) = locate(world, field)?;
    let database = world.cameras_mut().nodes.as_deref_mut().expect(NO_DATABASE);
    let data = database.kind_data[kind].as_deref_mut().expect(NO_DATA);
    Some(&mut data[range])
}

/// The words of a field.
fn read_words<const N: usize, W: CameraState>(
    world: &W,
    field: CameraNodeField,
) -> Option<[u32; N]> {
    let bytes = current_field(world, field)?;
    let mut words = [0; N];
    for (word, chunk) in words.iter_mut().zip(bytes.chunks_exact(4)) {
        *word = u32::from_be_bytes(chunk.try_into().expect("a chunk of four bytes"));
    }
    Some(words)
}

/// Stores words into a field; whether the kind has it.
fn write_words<W: CameraState>(world: &mut W, field: CameraNodeField, words: &[u32]) -> bool {
    let Some(bytes) = current_field_mut(world, field) else {
        return false;
    };
    for (chunk, word) in bytes.chunks_exact_mut(4).zip(words) {
        chunk.copy_from_slice(&word.to_be_bytes());
    }
    true
}

fn read_float<W: CameraState>(world: &W, field: CameraNodeField) -> Option<f32> {
    read_words::<1, W>(world, field).map(|[word]| f32::from_bits(word))
}

fn write_float<W: CameraState>(world: &mut W, field: CameraNodeField, value: f32) -> bool {
    write_words(world, field, &[value.to_bits()])
}

fn read_int<W: CameraState>(world: &W, field: CameraNodeField) -> Option<i32> {
    read_words::<1, W>(world, field).map(|[word]| word as i32)
}

fn write_int<W: CameraState>(world: &mut W, field: CameraNodeField, value: i32) -> bool {
    write_words(world, field, &[value as u32])
}

fn read_pair<W: CameraState>(world: &W, field: CameraNodeField) -> Option<(f32, f32)> {
    read_words::<2, W>(world, field)
        .map(|[first, second]| (f32::from_bits(first), f32::from_bits(second)))
}

fn write_pair<W: CameraState>(
    world: &mut W,
    field: CameraNodeField,
    first: f32,
    second: f32,
) -> bool {
    write_words(world, field, &[first.to_bits(), second.to_bits()])
}

fn read_vector<W: CameraState>(world: &W, field: CameraNodeField) -> Option<Vec3> {
    read_words::<3, W>(world, field).map(|[x, y, z]| Vec3 {
        x: f32::from_bits(x),
        y: f32::from_bits(y),
        z: f32::from_bits(z),
    })
}

fn write_vector<W: CameraState>(world: &mut W, field: CameraNodeField, vector: &Vec3) -> bool {
    write_words(
        world,
        field,
        &[vector.x.to_bits(), vector.y.to_bits(), vector.z.to_bits()],
    )
}

/// The current node's position (`None`: its kind has none).
#[doc(alias = "cadbfunc_entrypoint_0")]
pub fn node_position<W: CameraState>(world: &W) -> Option<Vec3> {
    read_vector(world, CameraNodeField::Position)
}

#[doc(alias = "cadbfunc_entrypoint_1")]
pub fn set_node_position<W: CameraState>(world: &mut W, position: &Vec3) -> bool {
    write_vector(world, CameraNodeField::Position, position)
}

#[doc(alias = "cadbfunc_entrypoint_2")]
pub fn node_rotation<W: CameraState>(world: &W) -> Option<Vec3> {
    read_vector(world, CameraNodeField::Rotation)
}

#[doc(alias = "cadbfunc_entrypoint_3")]
pub fn set_node_rotation<W: CameraState>(world: &mut W, rotation: &Vec3) -> bool {
    write_vector(world, CameraNodeField::Rotation, rotation)
}

#[doc(alias = "cadbfunc_entrypoint_4")]
pub fn node_target<W: CameraState>(world: &W) -> Option<Vec3> {
    read_vector(world, CameraNodeField::Target)
}

#[doc(alias = "cadbfunc_entrypoint_5")]
pub fn set_node_target<W: CameraState>(world: &mut W, target: &Vec3) -> bool {
    write_vector(world, CameraNodeField::Target, target)
}

/// The dynamic camera's spring: stiffness and damping.
#[doc(alias = "cadbfunc_entrypoint_6")]
pub fn node_spring<W: CameraState>(world: &W) -> Option<(f32, f32)> {
    read_pair(world, CameraNodeField::Spring)
}

#[doc(alias = "cadbfunc_entrypoint_7")]
pub fn set_node_spring<W: CameraState>(world: &mut W, stiffness: f32, damping: f32) -> bool {
    write_pair(world, CameraNodeField::Spring, stiffness, damping)
}

/// A second pair next to the spring: read and stored by the modes, never used.
#[doc(alias = "cadbfunc_entrypoint_8")]
pub fn node_alternate_spring<W: CameraState>(world: &W) -> Option<(f32, f32)> {
    read_pair(world, CameraNodeField::AlternateSpring)
}

#[doc(alias = "cadbfunc_entrypoint_9")]
pub fn set_node_alternate_spring<W: CameraState>(world: &mut W, first: f32, second: f32) -> bool {
    write_pair(world, CameraNodeField::AlternateSpring, first, second)
}

#[doc(alias = "cadbfunc_entrypoint_10")]
pub fn node_speed<W: CameraState>(world: &W) -> Option<f32> {
    read_float(world, CameraNodeField::Speed)
}

#[doc(alias = "cadbfunc_entrypoint_11")]
pub fn set_node_speed<W: CameraState>(world: &mut W, speed: f32) -> bool {
    write_float(world, CameraNodeField::Speed, speed)
}

#[doc(alias = "cadbfunc_entrypoint_12")]
pub fn node_field_of_view<W: CameraState>(world: &W) -> Option<f32> {
    read_float(world, CameraNodeField::FieldOfView)
}

#[doc(alias = "cadbfunc_entrypoint_13")]
pub fn set_node_field_of_view<W: CameraState>(world: &mut W, field_of_view: f32) -> bool {
    write_float(world, CameraNodeField::FieldOfView, field_of_view)
}

#[doc(alias = "cadbfunc_entrypoint_14")]
pub fn node_zoom<W: CameraState>(world: &W) -> Option<f32> {
    read_float(world, CameraNodeField::Zoom)
}

#[doc(alias = "cadbfunc_entrypoint_15")]
pub fn set_node_zoom<W: CameraState>(world: &mut W, zoom: f32) -> bool {
    write_float(world, CameraNodeField::Zoom, zoom)
}

/// The node a spline continues with (a halfword).
#[doc(alias = "cadbfunc_entrypoint_16")]
pub fn next_node<W: CameraState>(world: &W) -> Option<i16> {
    let (kind, range) = locate(world, CameraNodeField::NextNode)?;
    let data = database(world).kind_data[kind].as_deref().expect(NO_DATA);
    Some(i16::from_be_bytes(
        data[range].try_into().expect("a halfword"),
    ))
}

#[doc(alias = "cadbfunc_entrypoint_17")]
pub fn set_next_node<W: CameraState>(world: &mut W, node: i16) -> bool {
    let Some(bytes) = current_field_mut(world, CameraNodeField::NextNode) else {
        return false;
    };
    bytes.copy_from_slice(&node.to_be_bytes());
    true
}

#[doc(alias = "cadbfunc_entrypoint_18")]
pub fn node_near_distance<W: CameraState>(world: &W) -> Option<f32> {
    read_float(world, CameraNodeField::NearDistance)
}

#[doc(alias = "cadbfunc_entrypoint_19")]
pub fn set_node_near_distance<W: CameraState>(world: &mut W, distance: f32) -> bool {
    write_float(world, CameraNodeField::NearDistance, distance)
}

#[doc(alias = "cadbfunc_entrypoint_20")]
pub fn node_far_distance<W: CameraState>(world: &W) -> Option<f32> {
    read_float(world, CameraNodeField::FarDistance)
}

#[doc(alias = "cadbfunc_entrypoint_21")]
pub fn set_node_far_distance<W: CameraState>(world: &mut W, distance: f32) -> bool {
    write_float(world, CameraNodeField::FarDistance, distance)
}

/// A settings node's pitch range. \[D: the locator's kind-4 path has no `return`; the record's address passes in `$v0`.\]
#[doc(alias = "cadbfunc_entrypoint_22")]
pub fn node_pitch_range<W: CameraState>(world: &W) -> Option<i32> {
    read_int(world, CameraNodeField::PitchRange)
}

#[doc(alias = "cadbfunc_entrypoint_23")]
pub fn set_node_pitch_range<W: CameraState>(world: &mut W, range: i32) -> bool {
    write_int(world, CameraNodeField::PitchRange, range)
}

/// A settings preset, a placement id, a spiral's count or a key time.
#[doc(alias = "cadbfunc_entrypoint_24")]
pub fn node_number<W: CameraState>(world: &W) -> Option<i32> {
    read_int(world, CameraNodeField::Number)
}

#[doc(alias = "cadbfunc_entrypoint_25")]
pub fn set_node_number<W: CameraState>(world: &mut W, number: i32) -> bool {
    write_int(world, CameraNodeField::Number, number)
}

#[doc(alias = "cadbfunc_entrypoint_26")]
pub fn node_zoom_level<W: CameraState>(world: &W) -> Option<i32> {
    read_int(world, CameraNodeField::ZoomLevel)
}

#[doc(alias = "cadbfunc_entrypoint_27")]
pub fn set_node_zoom_level<W: CameraState>(world: &mut W, level: i32) -> bool {
    write_int(world, CameraNodeField::ZoomLevel, level)
}

/// Sets (`on`) or clears the mask's bits in the flag word.
#[doc(alias = "cadbfunc_entrypoint_28")]
pub fn set_node_flag<W: CameraState>(world: &mut W, mask: NodeFlags, on: bool) -> bool {
    let Some([flags]) = read_words::<1, W>(world, CameraNodeField::Flags) else {
        return false;
    };
    let flags = if on { flags | mask.0 } else { flags & !mask.0 };
    write_words(world, CameraNodeField::Flags, &[flags])
}

/// Whether any bit of the mask is set in the flag word.
#[doc(alias = "cadbfunc_entrypoint_29")]
pub fn node_has_flags<W: CameraState>(world: &W, mask: NodeFlags) -> Option<bool> {
    node_flags(world).map(|flags| flags.0 & mask.0 != 0)
}

#[doc(alias = "cadbfunc_entrypoint_30")]
pub fn node_flags<W: CameraState>(world: &W) -> Option<NodeFlags> {
    read_words::<1, W>(world, CameraNodeField::Flags).map(|[flags]| NodeFlags(flags))
}

#[doc(alias = "cadbfunc_entrypoint_31")]
pub fn set_node_flags<W: CameraState>(world: &mut W, flags: NodeFlags) -> bool {
    write_words(world, CameraNodeField::Flags, &[flags.0])
}

#[doc(alias = "cadbfunc_entrypoint_32")]
pub fn node_roll_factor<W: CameraState>(world: &W) -> Option<f32> {
    read_float(world, CameraNodeField::RollFactor)
}

#[doc(alias = "cadbfunc_entrypoint_33")]
pub fn set_node_roll_factor<W: CameraState>(world: &mut W, factor: f32) -> bool {
    write_float(world, CameraNodeField::RollFactor, factor)
}

#[doc(alias = "cadbfunc_entrypoint_34")]
pub fn node_sway_amount<W: CameraState>(world: &W) -> Option<i32> {
    read_int(world, CameraNodeField::SwayAmount)
}

#[doc(alias = "cadbfunc_entrypoint_35")]
pub fn set_node_sway_amount<W: CameraState>(world: &mut W, amount: i32) -> bool {
    write_int(world, CameraNodeField::SwayAmount, amount)
}

// ===================================================================== dbmgrDll: storage

/// Creates the database with room for `slot_count` nodes, stores it in the root (`Cameras::nodes`) and resets it. \[O6 exception
/// D7: the original writes the block through the root's pointer.\]
///
/// # Panics
///
/// "camera node slot count out of range" for a count below -2 (the allocation would be negative).
#[doc(alias = "cadbmgrDll_entrypoint_0")]
pub fn create_database<W: CameraState>(world: &mut W, slot_count: i32) {
    let entries =
        usize::try_from(i64::from(slot_count) + 2).expect("camera node slot count out of range");
    let mut database = NodeDatabase {
        slot_count,
        nodes: vec![NodeEntry::default(); entries],
        ..NodeDatabase::default()
    };
    database.reset();
    world.cameras_mut().nodes = Some(Box::new(database));
}

/// Resets and drops the database. \[D: declared `int`, no `return`; no reader.\]
#[doc(alias = "cadbmgrDll_entrypoint_1")]
pub fn free_database<W: CameraState>(world: &mut W) {
    let cameras = world.cameras_mut();
    if let Some(database) = cameras.nodes.as_deref_mut() {
        database.reset();
    }
    cameras.nodes = None;
}

/// The defaults of the node in `slot`, with the camera's pose of the current view read through `pose` (called for the kinds that
/// copy it only).
fn defaults_with<W: CameraState>(
    world: &mut W,
    slot: i32,
    mut vector: Vec3,
    pose: impl FnOnce(&mut W) -> (Vec3, Vec3),
) {
    let database = world.cameras_mut().nodes.as_deref_mut().expect(NO_DATABASE);
    let kind = CameraNodeKind(database.kind_of(slot));
    database.select(slot);
    let copies_pose = matches!(
        kind,
        CameraNodeKind::FIXED_POSITION
            | CameraNodeKind::PLACE
            | CameraNodeKind::DOLLY
            | CameraNodeKind::POSITION_SPLINE
    );
    if copies_pose {
        let (position, rotation) = pose(world);
        set_node_position(world, &position);
        set_node_rotation(world, &rotation);
        // The original reuses one local vector: the target below is the rotation.
        vector = rotation;
    } else {
        set_node_position(world, &vector);
        set_node_rotation(world, &vector);
    }
    set_node_target(world, &vector);
    set_node_spring(world, 1.75, 3.75);
    set_node_alternate_spring(world, 2.75, 12.0);
    set_node_speed(world, 150.0);
    set_node_field_of_view(world, 40.0);
    set_node_zoom(world, 1.0);
    set_next_node(world, -1);
    set_node_near_distance(world, 1000.0);
    set_node_far_distance(world, 1000.0);
    set_node_number(world, 0);
    set_node_zoom_level(world, 0);
    set_node_pitch_range(world, 0);
    set_node_flags(world, NodeFlags(0));
    set_node_roll_factor(world, 0.0);
    set_node_sway_amount(world, 0);
    match kind {
        CameraNodeKind::SETTINGS => {
            set_node_zoom_level(world, 0);
            set_node_pitch_range(world, 10);
        }
        CameraNodeKind::FIXED_POSITION => {
            set_node_flag(world, NodeFlags::FIXED_HEIGHT, true);
        }
        CameraNodeKind::SPIRAL => {
            set_node_number(world, 1);
        }
        _ => {}
    }
}

/// The defaults of the node in `slot`: the current view's pose for the kinds 1, 2, 3 and 5 (the defaults' vector otherwise), then
/// the per-kind extras. Only the kind's own fields change.
#[doc(alias = "func_808000F4_cadbmgrDll")]
pub fn set_defaults<W: CameraState + NodeViewWorld>(world: &mut W, slot: i32) {
    let vector = world.node_defaults().vector;
    defaults_with(world, slot, vector, |world| {
        (world.current_view_position(), world.current_view_rotation())
    });
}

/// Inserts a node of `kind` at `slot`: `false` when the slot has a kind; else re-indexes the kind's later nodes, grows the kind's
/// records by one, shifts the later records up and sets the defaults.
///
/// # Panics
///
/// "camera node kind out of range" for a kind beyond the record table; as [`NodeDatabase::kind_of`] for a slot beyond the node
/// table.
#[doc(alias = "cadbmgrDll_entrypoint_2")]
pub fn insert_node<W: CameraState + NodeViewWorld>(world: &mut W, kind: i32, slot: i32) -> bool {
    insert_with(world, kind, slot, set_defaults)
}

fn insert_with<W: CameraState>(
    world: &mut W,
    kind: i32,
    slot: i32,
    defaults: impl FnOnce(&mut W, i32),
) -> bool {
    let cameras = world.cameras_mut();
    let database = cameras.nodes.as_deref_mut().expect(NO_DATABASE);
    if database.has_kind(slot) {
        return false;
    }
    let index = database.insertion_index(kind, slot);
    for entry in database
        .nodes
        .iter_mut()
        .take(usize::try_from(database.slot_count).unwrap_or(0))
    {
        if i32::from(entry.kind) == kind && i32::from(entry.index) >= index {
            entry.index = entry.index.wrapping_add(1);
        }
    }
    // The original stores the bytes of the arguments.
    database.nodes[slot as usize] = NodeEntry {
        kind: kind as u8,
        index: index as u8,
    };
    let stride = cameras.node_strides.stride(kind);
    let count = database.record_counts[kind_index(kind)].wrapping_add(1);
    database.resize_kind(kind, count, stride);
    if database.record_counts[kind_index(kind)] - 1 > index {
        database.shift_records_up(kind, index, stride);
    }
    defaults(world, slot);
    true
}

/// The index of a kind in the per-kind tables.
///
/// # Panics
///
/// "camera node kind out of range" for a kind outside 1 to 8.
fn kind_index(kind: i32) -> usize {
    usize::try_from(kind - 1)
        .ok()
        .filter(|&index| index < super::nodes::NODE_KIND_COUNT)
        .expect("camera node kind out of range")
}

/// The storage steps on the root's record (an extension trait of the leaf, so that the root's type keeps its plan).
pub trait NodeStorage {
    /// A kind's records resized to `count` (0 drops them); the current node forgotten. A resize from no records makes one record
    /// of `stride` bytes whatever the count. \[D: declared `s32`, returns 1; no reader.\]
    ///
    /// # Panics
    ///
    /// "camera node kind out of range"; "camera node data missing" for a kind with a count but no data; "camera node record size
    /// out of range" for a size that is negative or does not fit.
    #[doc(alias = "func_808003D8_cadbmgrDll")]
    fn resize_kind(&mut self, kind: i32, count: i32, stride: i32);
    /// The index the new node of `kind` at `slot` gets: the kind's record count, or the lowest index of a node of the kind in a
    /// later slot, whichever is lower.
    #[doc(alias = "func_808004C4_cadbmgrDll")]
    fn insertion_index(&self, kind: i32, slot: i32) -> i32;
    /// The records of `kind` from `index` on moved up by one (the last record first). \[D: declared `int`, no `return`.\]
    #[doc(alias = "func_80800528_cadbmgrDll")]
    fn shift_records_up(&mut self, kind: i32, index: i32, stride: i32);
    /// One record copied within a kind.
    #[doc(alias = "func_808005AC_cadbmgrDll")]
    fn copy_record(&mut self, kind: i32, from: i32, to: i32, stride: i32);
}

impl NodeStorage for NodeDatabase {
    fn resize_kind(&mut self, kind: i32, count: i32, stride: i32) {
        let index = kind_index(kind);
        if count != 0 {
            if self.record_counts[index] != 0 {
                let size = stride
                    .checked_mul(count)
                    .and_then(|size| usize::try_from(size).ok());
                let size = size.expect("camera node record size out of range");
                self.kind_data[index]
                    .as_mut()
                    .expect(NO_DATA)
                    .resize(size, 0);
            } else {
                let size = usize::try_from(stride).expect("camera node record size out of range");
                self.kind_data[index] = Some(vec![0; size]);
            }
        } else if self.record_counts[index] != 0 {
            self.kind_data[index] = None;
        }
        self.record_counts[index] = count;
        self.forget_current_node();
    }

    fn insertion_index(&self, kind: i32, slot: i32) -> i32 {
        let mut index = self.record_counts[kind_index(kind)];
        for node in (0..self.slot_count).rev() {
            let entry = self.nodes[node as usize];
            if i32::from(entry.kind) == kind && slot < node {
                index = index.min(i32::from(entry.index));
            }
        }
        index
    }

    fn shift_records_up(&mut self, kind: i32, index: i32, stride: i32) {
        let mut to = self.record_counts[kind_index(kind)].wrapping_sub(1);
        while index < to {
            let from = to - 1;
            self.copy_record(kind, from, to, stride);
            to = from;
        }
    }

    fn copy_record(&mut self, kind: i32, from: i32, to: i32, stride: i32) {
        let stride = usize::try_from(stride).expect("camera node record size out of range");
        let from = usize::try_from(from).expect("camera node record out of range") * stride;
        let to = usize::try_from(to).expect("camera node record out of range") * stride;
        let data = self.kind_data[kind_index(kind)].as_mut().expect(NO_DATA);
        data.copy_within(from..from + stride, to);
    }
}

// ===================================================================== dbio: the map's node section

/// The records of the section, tag by tag, until the end tag. The tags are tried in the original's order; the node tags set the
/// field of the current node (the results are ignored: a kind without the field ignores the tag).
///
/// # Panics
///
/// "node loader: kind before node" for a kind tag (2) before any node tag (1) (row V9: the original reads an undefined local);
/// "node loader: unknown tag" for a tag that no branch takes (the original loops forever).
#[doc(alias = "func_80800000_cadbio")]
pub fn read_node_records<W: NodeDbWorld>(world: &mut W, file: &mut Reader) {
    let mut node = None;
    let mut words = [0u32; 3];
    while !file.next_tag_is(0) {
        if let Some(value) = file.expect_u32(1) {
            node = Some(value as i32);
        } else if let Some(kind) = file.expect_u32(2) {
            set_node_kind(
                world,
                node.expect("node loader: kind before node"),
                kind as i32,
            );
        } else if file.expect_u32s(3, &mut words) {
            set_node_position(world, &vector_of(words));
        } else if file.expect_u32s(4, &mut words) {
            set_node_rotation(world, &vector_of(words));
        } else if file.expect_u32s(5, &mut words) {
            set_node_target(world, &vector_of(words));
        } else if file.expect_u32s(6, &mut words[..2]) {
            set_node_spring(world, f32::from_bits(words[0]), f32::from_bits(words[1]));
        } else if file.expect_u32s(7, &mut words[..2]) {
            set_node_alternate_spring(world, f32::from_bits(words[0]), f32::from_bits(words[1]));
        } else if file.expect_u32s(8, &mut words[..1]) {
            set_node_speed(world, f32::from_bits(words[0]));
        } else if file.expect_u32s(9, &mut words[..1]) {
            set_node_field_of_view(world, f32::from_bits(words[0]));
        } else if file.expect_u32s(0x11, &mut words[..1]) {
            set_node_zoom(world, f32::from_bits(words[0]));
        } else if let Some(node) = file.expect_u16(0xA) {
            set_next_node(world, node as i16);
        } else if let Some(distance) = file.expect_u32(0xB) {
            set_node_near_distance(world, f32::from_bits(distance));
        } else if let Some(distance) = file.expect_u32(0xC) {
            set_node_far_distance(world, f32::from_bits(distance));
        } else if let Some(flags) = file.expect_u32(0xD) {
            set_node_flags(world, NodeFlags(flags));
        } else if let Some(range) = file.expect_u32(0xE) {
            set_node_pitch_range(world, range as i32);
        } else if let Some(number) = file.expect_u32(0xF) {
            set_node_number(world, number as i32);
        } else if let Some(level) = file.expect_u32(0x10) {
            set_node_zoom_level(world, level as i32);
        } else if file.expect_u32s(0x12, &mut words[..1]) {
            set_node_roll_factor(world, f32::from_bits(words[0]));
        } else if let Some(amount) = file.expect_u32(0x13) {
            set_node_sway_amount(world, amount as i32);
        } else {
            panic!("node loader: unknown tag");
        }
    }
}

fn vector_of(words: [u32; 3]) -> Vec3 {
    Vec3 {
        x: f32::from_bits(words[0]),
        y: f32::from_bits(words[1]),
        z: f32::from_bits(words[2]),
    }
}

/// The map's node section (`CameraWorld::load_camera_nodes`): frees the database, creates it with the section's slot count (tag
/// 0x14, else [`DEFAULT_NODE_SLOT_COUNT`]) and reads the records.
#[doc(alias = "cadbio_entrypoint_0")]
pub fn load_camera_nodes<W: NodeDbWorld>(world: &mut W, file: &mut Reader) {
    free_node_database(world);
    let slot_count = file
        .expect_u32(0x14)
        .map_or(DEFAULT_NODE_SLOT_COUNT, |count| count as i32);
    create_node_database_from(world, slot_count);
    while !file.next_tag_is(0) {
        read_node_records(world, file);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::subsystems::camera::Cameras;
    use crate::subsystems::camera::nodes::NodeStrides;

    const ALL_FIELDS: [CameraNodeField; 17] = [
        CameraNodeField::Position,
        CameraNodeField::Rotation,
        CameraNodeField::Target,
        CameraNodeField::Spring,
        CameraNodeField::AlternateSpring,
        CameraNodeField::Speed,
        CameraNodeField::FieldOfView,
        CameraNodeField::Zoom,
        CameraNodeField::NextNode,
        CameraNodeField::NearDistance,
        CameraNodeField::FarDistance,
        CameraNodeField::PitchRange,
        CameraNodeField::Number,
        CameraNodeField::ZoomLevel,
        CameraNodeField::Flags,
        CameraNodeField::RollFactor,
        CameraNodeField::SwayAmount,
    ];

    /// The test strides: a made-up record size per kind (the real ones are ROM content), roomy enough for every field.
    const STRIDE: i32 = 0x40;

    #[derive(Default)]
    struct Views {
        cameras: Cameras,
        /// The test's stand-in for the overlay's defaults table (any vector: the real one is ROM content).
        table: Vec3,
    }

    impl NodeViewWorld for Views {
        fn current_view_position(&mut self) -> Vec3 {
            Vec3 {
                x: 1.0,
                y: 2.0,
                z: 3.0,
            }
        }
        fn current_view_rotation(&mut self) -> Vec3 {
            Vec3 {
                x: 4.0,
                y: 5.0,
                z: 6.0,
            }
        }
        fn node_defaults(&mut self) -> CameraNodeDefaults {
            CameraNodeDefaults { vector: self.table }
        }
    }

    impl CameraState for Views {
        fn cameras(&self) -> &Cameras {
            &self.cameras
        }
        fn cameras_mut(&mut self) -> &mut Cameras {
            &mut self.cameras
        }
    }

    /// A world with a database of `slots` slots and a stride for every kind.
    fn world(slots: i32) -> Views {
        let mut views = Views::default();
        views.cameras.node_strides = NodeStrides(vec![STRIDE; 9]);
        let mut database = NodeDatabase {
            slot_count: slots,
            nodes: vec![NodeEntry::default(); slots as usize + 2],
            ..NodeDatabase::default()
        };
        database.reset();
        views.cameras.nodes = Some(Box::new(database));
        views
    }

    /// Inserts a node without defaults.
    fn insert(world: &mut Views, kind: u8, slot: i32) -> bool {
        insert_with(world, i32::from(kind), slot, |_, _| {})
    }

    /// A world whose current node is a fresh node of `kind`.
    fn world_at(kind: u8) -> Views {
        let mut views = world(8);
        assert!(insert(&mut views, kind, 3));
        views.cameras.nodes.as_mut().unwrap().select(3);
        views
    }

    #[test]
    fn the_defaults_take_the_overlays_vector_or_the_views_pose_by_kind() {
        let table = Vec3 {
            x: 7.5,
            y: 8.5,
            z: 9.5,
        };
        for kind in 1..=8u8 {
            let mut views = world(8);
            views.table = table;
            assert!(insert_with(&mut views, i32::from(kind), 3, |_, _| {}));
            set_defaults(&mut views, 3);
            let has = |field| field_offset(CameraNodeKind(kind), field).is_some();
            let (position, rotation, target) = (
                node_position(&views),
                node_rotation(&views),
                node_target(&views),
            );
            if matches!(kind, 1 | 2 | 3 | 5) {
                assert_eq!(
                    position,
                    Some(Vec3 {
                        x: 1.0,
                        y: 2.0,
                        z: 3.0
                    }),
                    "kind {kind}"
                );
                if has(CameraNodeField::Rotation) {
                    assert_eq!(
                        rotation,
                        Some(Vec3 {
                            x: 4.0,
                            y: 5.0,
                            z: 6.0
                        }),
                        "kind {kind}"
                    );
                }
                if has(CameraNodeField::Target) {
                    assert_eq!(
                        target,
                        Some(Vec3 {
                            x: 4.0,
                            y: 5.0,
                            z: 6.0
                        }),
                        "kind {kind}"
                    );
                }
            } else {
                for (field, got) in [
                    (CameraNodeField::Position, position),
                    (CameraNodeField::Rotation, rotation),
                    (CameraNodeField::Target, target),
                ] {
                    assert_eq!(got, has(field).then_some(table), "kind {kind} {field:?}");
                }
            }
        }
    }

    fn database_of(views: &Views) -> &NodeDatabase {
        views.cameras.nodes.as_deref().unwrap()
    }

    fn vector(x: f32, y: f32, z: f32) -> Vec3 {
        Vec3 { x, y, z }
    }

    #[test]
    fn the_fields_of_a_kind_do_not_overlap() {
        for kind in 1..=8 {
            let mut ranges: Vec<_> = ALL_FIELDS
                .iter()
                .filter_map(|&field| {
                    field_offset(CameraNodeKind(kind), field).map(|at| at..at + field.size())
                })
                .collect();
            ranges.sort_by_key(|range| range.start);
            for pair in ranges.windows(2) {
                assert!(pair[0].end <= pair[1].start, "kind {kind}: {pair:?}");
            }
            assert!(
                ranges
                    .last()
                    .is_some_and(|range| range.end <= STRIDE as usize)
            );
        }
    }

    #[test]
    fn a_kind_outside_one_to_eight_has_no_field() {
        for kind in [0, 9, 255] {
            for field in ALL_FIELDS {
                assert_eq!(field_offset(CameraNodeKind(kind), field), None);
            }
        }
    }

    #[test]
    fn every_field_belongs_to_some_kind() {
        for field in ALL_FIELDS {
            assert!((1..=8).any(|kind| field_offset(CameraNodeKind(kind), field).is_some()));
        }
    }

    #[test]
    fn a_field_reads_back_what_was_stored_big_endian() {
        let mut views = world_at(1);
        assert!(set_node_position(&mut views, &vector(1.0, -2.5, 3.0)));
        assert_eq!(node_position(&views), Some(vector(1.0, -2.5, 3.0)));
        assert_eq!(
            current_field(&views, CameraNodeField::Position).unwrap()[..4],
            1.0_f32.to_bits().to_be_bytes()
        );
        assert!(set_node_spring(&mut views, 1.5, 2.5));
        assert_eq!(node_spring(&views), Some((1.5, 2.5)));
        assert!(set_node_flags(&mut views, NodeFlags(0x8000_0001)));
        assert_eq!(node_flags(&views), Some(NodeFlags(0x8000_0001)));
    }

    #[test]
    fn a_halfword_field_stores_two_bytes_only() {
        let mut views = world_at(5);
        let at = field_offset(CameraNodeKind::POSITION_SPLINE, CameraNodeField::NextNode).unwrap();
        assert!(set_next_node(&mut views, -2));
        assert_eq!(next_node(&views), Some(-2));
        let record = database_of(&views).kind_data[4].as_deref().unwrap();
        assert_eq!(record[at..at + 4], [0xFF, 0xFE, 0, 0]);
    }

    #[test]
    fn a_kind_without_the_field_answers_none_and_stores_nothing() {
        let mut views = world_at(4);
        assert_eq!(node_position(&views), None);
        assert!(!set_node_position(&mut views, &vector(1.0, 1.0, 1.0)));
        assert_eq!(node_target(&views), None);
        assert!(!set_next_node(&mut views, 1));
        assert!(
            database_of(&views).kind_data[3]
                .as_deref()
                .unwrap()
                .iter()
                .all(|&byte| byte == 0)
        );
    }

    #[test]
    fn the_flag_setter_sets_and_clears_the_mask_only() {
        let mut views = world_at(4);
        assert!(set_node_flags(&mut views, NodeFlags(0b0101)));
        assert!(set_node_flag(&mut views, NodeFlags(0b0110), true));
        assert_eq!(node_flags(&views), Some(NodeFlags(0b0111)));
        assert!(set_node_flag(&mut views, NodeFlags(0b0011), false));
        assert_eq!(node_flags(&views), Some(NodeFlags(0b0100)));
        assert_eq!(node_has_flags(&views, NodeFlags(0b0110)), Some(true));
        assert_eq!(node_has_flags(&views, NodeFlags(0b0011)), Some(false));
        assert!(!set_node_flag(&mut world_at(2), NodeFlags(1), true));
        assert_eq!(node_has_flags(&world_at(7), NodeFlags(1)), None);
    }

    #[test]
    #[should_panic(expected = "no current camera node")]
    fn a_getter_without_a_current_node_panics() {
        node_position(&world(4));
    }

    #[test]
    #[should_panic(expected = "camera node database missing")]
    fn a_getter_without_a_database_panics() {
        node_position(&Views::default());
    }

    #[test]
    fn nodes_inserted_at_slots_5_2_9_get_indices_by_slot_order() {
        let mut views = world(12);
        for slot in [5, 2, 9] {
            assert!(insert(&mut views, 1, slot));
        }
        let database = database_of(&views);
        let index = |slot: usize| database.nodes[slot];
        assert_eq!((index(2).kind, index(2).index), (1, 0));
        assert_eq!((index(5).kind, index(5).index), (1, 1));
        assert_eq!((index(9).kind, index(9).index), (1, 2));
        assert_eq!(database.record_counts[0], 3);
        assert_eq!(
            database.kind_data[0].as_ref().map(Vec::len),
            Some(3 * STRIDE as usize)
        );
    }

    #[test]
    fn an_insert_shifts_the_later_records_up() {
        let mut views = world(12);
        assert!(insert(&mut views, 1, 9));
        views.cameras.nodes.as_mut().unwrap().select(9);
        assert!(set_node_flags(&mut views, NodeFlags(0x99)));
        assert!(insert(&mut views, 1, 2));
        let database = database_of(&views);
        // The first record of the kind is the new node's; the old one moved to index 1.
        assert_eq!(database.nodes[2].index, 0);
        assert_eq!(database.nodes[9].index, 1);
        let at = field_offset(CameraNodeKind::FIXED_POSITION, CameraNodeField::Flags).unwrap();
        let data = database.kind_data[0].as_deref().unwrap();
        assert_eq!(data[STRIDE as usize + at + 3], 0x99);
    }

    #[test]
    fn an_insert_into_a_slot_with_a_kind_does_nothing() {
        let mut views = world(8);
        assert!(insert(&mut views, 2, 4));
        let before = database_of(&views).clone();
        assert!(!insert(&mut views, 3, 4));
        assert_eq!(*database_of(&views), before);
    }

    #[test]
    fn the_index_byte_wraps_at_256_records() {
        let mut views = world(12);
        assert!(insert(&mut views, 1, 9));
        views.cameras.nodes.as_mut().unwrap().nodes[9].index = 0xFF;
        assert!(insert(&mut views, 1, 2));
        assert_eq!(database_of(&views).nodes[9].index, 0);
    }

    #[test]
    #[should_panic(expected = "camera node kind out of range")]
    fn a_kind_beyond_the_tables_panics() {
        insert(&mut world(4), 9, 1);
    }

    #[test]
    fn the_insertion_index_is_the_lowest_later_index_or_the_count() {
        let mut database = NodeDatabase {
            slot_count: 6,
            nodes: vec![NodeEntry::default(); 8],
            ..NodeDatabase::default()
        };
        database.record_counts[0] = 3;
        database.nodes[4] = NodeEntry { kind: 1, index: 2 };
        database.nodes[6] = NodeEntry { kind: 1, index: 1 };
        database.nodes[5] = NodeEntry { kind: 2, index: 0 };
        assert_eq!(database.insertion_index(1, 3), 2);
        // A node at or before the slot does not count; slot 5: only the entry beyond it does, and slot_count bounds the scan.
        assert_eq!(database.insertion_index(1, 4), 3);
        assert_eq!(database.insertion_index(1, 5), 3);
        assert_eq!(database.insertion_index(1, 0), 2);
    }

    #[test]
    fn a_resize_from_nothing_makes_one_record_and_to_zero_drops_them() {
        let mut database = NodeDatabase {
            current_node: 3,
            ..NodeDatabase::default()
        };
        database.resize_kind(2, 5, 8);
        assert_eq!(database.kind_data[1].as_ref().map(Vec::len), Some(8));
        assert_eq!(
            (
                database.record_counts[1],
                database.current_node,
                database.current_data
            ),
            (5, -1, None)
        );
        database.resize_kind(2, 6, 8);
        assert_eq!(database.kind_data[1].as_ref().map(Vec::len), Some(48));
        database.resize_kind(2, 0, 8);
        assert_eq!(
            (database.kind_data[1].as_ref(), database.record_counts[1]),
            (None, 0)
        );
        database.resize_kind(2, 0, 8);
        assert_eq!(database.kind_data[1], None);
    }

    #[test]
    fn the_shift_moves_every_record_from_the_index_up_by_one() {
        let mut database = NodeDatabase::default();
        database.record_counts[0] = 4;
        database.kind_data[0] = Some(vec![10, 11, 20, 21, 30, 31, 40, 41]);
        database.shift_records_up(1, 1, 2);
        assert_eq!(
            database.kind_data[0].as_deref(),
            Some(&[10, 11, 20, 21, 20, 21, 30, 31][..])
        );
        database.shift_records_up(1, 3, 2);
        assert_eq!(
            database.kind_data[0].as_deref(),
            Some(&[10, 11, 20, 21, 20, 21, 30, 31][..])
        );
    }

    #[test]
    fn a_record_copy_moves_one_stride() {
        let mut database = NodeDatabase::default();
        database.kind_data[2] = Some(vec![1, 2, 3, 4, 5, 6]);
        database.copy_record(3, 0, 2, 2);
        assert_eq!(
            database.kind_data[2].as_deref(),
            Some(&[1, 2, 3, 4, 1, 2][..])
        );
    }

    #[test]
    fn the_defaults_copy_the_pose_for_kinds_1_2_3_5_and_the_target_is_the_rotation() {
        let position = vector(1.0, 2.0, 3.0);
        let rotation = vector(4.0, 5.0, 6.0);
        for (kind, has_target) in [(1, true), (3, true), (2, false), (5, false)] {
            let mut views = world_at(kind);
            defaults_with(&mut views, 3, Vec3::default(), |_| (position, rotation));
            assert_eq!(node_position(&views), Some(position), "kind {kind}");
            assert_eq!(
                node_target(&views),
                has_target.then_some(rotation),
                "kind {kind}"
            );
        }
    }

    #[test]
    fn the_defaults_of_the_other_kinds_use_the_defaults_vector_and_never_ask_the_view() {
        let zero = vector(0.5, 0.25, 0.125);
        for kind in [4, 6, 7, 8] {
            let mut views = world_at(kind);
            defaults_with(&mut views, 3, zero, |_| panic!("the view is not asked"));
            if kind != 4 && kind != 7 {
                assert_eq!(node_position(&views), Some(zero), "kind {kind}");
            }
        }
        let mut views = world_at(6);
        defaults_with(&mut views, 3, zero, |_| unreachable!());
        assert_eq!(node_rotation(&views), Some(zero));
    }

    #[test]
    fn the_defaults_of_each_kind_set_its_own_fields() {
        let mut views = world_at(4);
        defaults_with(&mut views, 3, Vec3::default(), |_| unreachable!());
        assert_eq!(node_pitch_range(&views), Some(10));
        assert_eq!(node_zoom_level(&views), Some(0));
        assert_eq!(node_flags(&views), Some(NodeFlags(0)));
        assert_eq!(node_roll_factor(&views), Some(0.0));
        assert_eq!(node_sway_amount(&views), Some(0));
        assert_eq!(node_number(&views), Some(0));
        let mut views = world_at(7);
        defaults_with(&mut views, 3, Vec3::default(), |_| unreachable!());
        assert_eq!(node_number(&views), Some(1));
        let mut views = world_at(1);
        defaults_with(&mut views, 3, Vec3::default(), |_| {
            (Vec3::default(), Vec3::default())
        });
        assert_eq!(node_spring(&views), Some((1.75, 3.75)));
        assert_eq!(node_alternate_spring(&views), Some((2.75, 12.0)));
        assert_eq!(node_flags(&views), Some(NodeFlags::FIXED_HEIGHT));
        let mut views = world_at(5);
        defaults_with(&mut views, 3, Vec3::default(), |_| {
            (Vec3::default(), Vec3::default())
        });
        assert_eq!(node_speed(&views), Some(150.0));
        assert_eq!(node_field_of_view(&views), Some(40.0));
        assert_eq!(node_zoom(&views), Some(1.0));
        assert_eq!(next_node(&views), Some(-1));
        let mut views = world_at(3);
        defaults_with(&mut views, 3, Vec3::default(), |_| {
            (Vec3::default(), Vec3::default())
        });
        assert_eq!(node_near_distance(&views), Some(1000.0));
        assert_eq!(node_far_distance(&views), Some(1000.0));
    }
}
