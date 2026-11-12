//! The geometry commands of a model: the node walker and its handlers.
//!
//! Ported from `core2/1EB5E70.c` (decomp `dd255b2`): the 36 functions from
//! `func_800DC580` to `func_800DE2A4` (the two helpers that place a point, the
//! handlers of the 25 commands in the three tables of handlers, and the walker
//! that runs a chain of nodes). The draw entry that sets up a draw and starts
//! the walker (`func_800DE448`, `func_800DE498`, `func_800DF944`) is not ported
//! yet (`mapping/deferred.toml`).
//!
//! # What the original does
//!
//! A model asset holds a tree of **nodes** next to its display lists and
//! vertices. A node is a command number (a word), the byte offset of the next
//! node of its chain (a word, 0 for the end), and a body that depends on the
//! command. The walker ([`NodeWalker::walk`], `func_800DE2A4`) runs a chain:
//! it calls the handler that the table of the draw selects for the node's
//! command, then moves to the next node. A handler either writes display-list
//! commands (it calls a display list of the model's block, with the matrix of
//! the stack on top as the model-view matrix), or decides which children to
//! run (a level-of-detail node, a node that tests the view frustum, a node
//! that a part selector chooses), or places a point of the model in the model
//! point buffer, or runs a callback of the draw. The matrices it pushes on the
//! matrix stack are those of the model's bones and the billboards.
//!
//! The draw selects one of three **tables** ([`GeometryTable`]): the model's
//! own coordinates ([`GeometryTable::Local`]), the model's coordinates scaled
//! by the draw's scale ([`GeometryTable::Scaled`]) and scaled and moved to the
//! draw's position ([`GeometryTable::ScaledAndMoved`]). The tables differ in
//! how a node's points are placed; the two scaled tables skip the commands
//! that need the bones or the callbacks of the draw (the bone nodes, the lists
//! with callbacks), and the third also skips the zone node.
//!
//! # Rust shape
//!
//! | Original | Rust |
//! |---|---|
//! | the three tables `D_8012306C`, `D_801230D0`, `D_80123134` | `NodeWalker::dispatch` (private): a `match` on the table and [`GeometryCommand`] |
//! | the `buffers` argument (`RenderBuffers`: the list cursor and the matrix cursor) | [`NodeWalker::list`] and [`NodeWalker::pool`] |
//! | a node pointer | [`ModelAddress`], read through [`ModelMemory`] |
//! | `D_8012C948` and the other render-context words | [`DrawSettings::context`] |
//! | `D_8012C820` | [`GeometryView::mode_lists`] |
//! | `D_8012CE58` | [`GeometryView::model_matrix`] |
//! | `D_8012CE98` | [`GeometryView::camera_position`] |
//! | `D_8012CEA8`, `D_8012CEAC` | [`GeometryView::camera_pitch`], [`GeometryView::camera_yaw`] |
//! | `D_8012CEC4` | [`GeometryView::render_callback`] |
//! | `D_8012CA38`, `D_8012C850`, `D_8012C844`, `D_8012C848` | [`DrawSettings`] fields |
//!
//! The words of the view are written by the draw entry before it starts the
//! walker and are not changed by a handler. They are a value the walker is
//! given, [`GeometryView`].
//!
//! ## Ported items
//!
//! | Original | Rust |
//! |---|---|
//! | `func_800DC580` | [`scaled_point`] |
//! | `func_800DC5BC` | [`scaled_and_moved_point`] |
//! | `func_800DC61C`, `func_800DC628` | [`NodeWalker::skip_node`] |
//! | `func_800DC634`, `func_800DC740`, `func_800DC84C` | [`NodeWalker::billboard_local`], [`NodeWalker::billboard_scaled`], [`NodeWalker::billboard_scaled_and_moved`] |
//! | `func_800DC958`, `func_800DCB58`, `func_800DCD10` | [`NodeWalker::sort_local`], [`NodeWalker::sort_scaled`], [`NodeWalker::sort_scaled_and_moved`] |
//! | `func_800DCEC8` | [`NodeWalker::call_mode_list`] |
//! | `func_800DCF48` | [`NodeWalker::bone_node`] |
//! | `func_800DD024`, `func_800DD1C0` | [`NodeWalker::call_display_list`], [`NodeWalker::call_display_list_second_field`] |
//! | `func_800DD07C` | [`NodeWalker::call_display_lists`] |
//! | `func_800DD19C` | [`NodeWalker::jump_to_node`] |
//! | `func_800DD214`, `func_800DD2E8`, `func_800DD37C` | [`NodeWalker::level_of_detail_local`], [`NodeWalker::level_of_detail_scaled`], [`NodeWalker::level_of_detail_scaled_and_moved`] |
//! | `func_800DD410`, `func_800DD4AC`, `func_800DD504` | [`NodeWalker::store_point_local`], [`NodeWalker::store_point_scaled`], [`NodeWalker::store_point_scaled_and_moved`] |
//! | `func_800DD56C` | [`NodeWalker::select_children`] |
//! | `func_800DD65C` | [`NodeWalker::call_display_list_with_callbacks`] |
//! | `func_800DD728`, `func_800DD998` | [`NodeWalker::call_display_lists_with_callbacks`], [`NodeWalker::call_display_lists_with_callbacks_matrix_first`] |
//! | `func_800DDB38` | [`NodeWalker::call_display_lists_matrix_first`] |
//! | `func_800DDC28`, `func_800DDD14` | [`NodeWalker::box_cull_scaled`], [`NodeWalker::box_cull_scaled_and_moved`] |
//! | `func_800DDDC4`, `func_800DDF14`, `func_800DDFA0` | [`NodeWalker::sphere_cull_local`], [`NodeWalker::sphere_cull_scaled`], [`NodeWalker::sphere_cull_scaled_and_moved`] |
//! | `func_800DE03C` | [`NodeWalker::zone_node`] |
//! | `func_800DE0D8` | [`NodeWalker::bone_callbacks`] |
//! | `func_800DE1C4` | [`NodeWalker::matrix_callbacks`] |
//! | `func_800DE2A4` | [`NodeWalker::walk`] |
//!
//! # Equivalence decisions
//!
//! - **Memory.** The nodes are bytes of the model asset, read by address
//!   through [`ModelMemory`] with the offsets of the original's structs; the
//!   walker never uses an address as a number. The environment that owns the
//!   model data implements the trait.
//! - **The buffers.** `RenderBuffers` is the display-list cursor and the
//!   matrix cursor. The cursor of the list becomes [`NodeWalker::list`]. A
//!   handler writes the top of the matrix stack into the matrix pool with
//!   [`MatrixPool::write_stack_top`] (`mlMtxApply`) where the original does,
//!   and the original's later advance of the cursor by a matrix is the pool's
//!   own: the handlers that write one matrix and use it in several commands
//!   (`call_display_lists`, `call_display_lists_with_callbacks`,
//!   `call_display_lists_matrix_first` and the like) advance the cursor once,
//!   after the last command, and nothing writes into the pool in between.
//! - **The matrix commands.** `0xDA380002` is a matrix command that pushes
//!   the RSP's model-view stack and loads the matrix ([`Command::Matrix`] with
//!   [`MatrixOperation::Load`] and the push flag), and `0xD8380002` with a
//!   word of 0x40 pops one matrix ([`Command::PopMatrix`]). The handlers that
//!   call several lists load the same matrix before each list but the first
//!   (`call_display_lists`, `call_display_lists_with_callbacks`) or after each
//!   list (the `matrix_first` variants), and none of them pops it.
//! - **Pointers into the model's display-list block** are
//!   [`Address::ModelData`] (the original's `osVirtualToPhysical` of the
//!   pointer): block + 8 + 8 times the index, as the block starts with two
//!   words before its commands.
//! - **The table of display lists the mode node calls** is
//!   [`Address::StaticAt`] with the base chosen by the draw
//!   ([`GeometryView::mode_lists`]).
//! - **Triplicates.** Where the original has the handler of a command once
//!   per table, the copies are three Rust functions that differ in how the
//!   points are placed, which a private helper does; the copies of the first
//!   table's level-of-detail and sort nodes also have a branch of their own
//!   (the level selector, the bone flag), so they are not one function with a
//!   parameter. The two empty handlers `func_800DC61C` and `func_800DC628` are
//!   one function.
//! - **Callbacks.** The render callback `D_8012CEC4` and the sphere-map pass
//!   of the lighting callbacks (`func_8010F070`) are the environment's
//!   ([`GeometryEnvironment::run_render_callback`],
//!   [`GeometryEnvironment::transform_vertex_normals`]); they receive the stack
//!   and which of its matrices the original passes (the top, or the one below
//!   it), since the original hands them the matrix pointer. The original reads
//!   `func_80018BB4` (the matrix below the top) even when it does not use the
//!   result; the port resolves it only when a callback is called.
//! - **The overlay entries.** `_dbzone_entrypoint_0` and
//!   `_glzone_entrypoint_3` of the zone node are the environment's
//!   ([`GeometryEnvironment::any_zone_inside`],
//!   [`GeometryEnvironment::mark_zone_active`]).
//! - **Scratch globals.** The handlers keep their intermediate vectors and the
//!   last "facing" value in globals of the TU (`D_8012CED0` to `D_8012CF80`,
//!   `D_8012CEC8`, `D_8012CEFC`, `D_8012CF2C`). Nothing reads them before a
//!   handler writes them again (a search of the decomp for the symbols shows
//!   no other reader) \[A\]; the port keeps the intermediates in locals and
//!   does not store them.
//! - **Out-of-range inputs.** A command number outside the 25 of a table
//!   panics (the original reads past the table). A node that needs the display
//!   list block, the bone matrices or the mode lists panics where the draw
//!   entry has not set them (the original reads through a NULL or uses the
//!   address 0x80000068); the draw entry sets them before it starts the walker
//!   \[A\]. Selector indices are bounds-checked by
//!   [`DrawSettings::part_selector`].
//! - **Unverified by the oracle:** the paths that call the render callback
//!   `D_8012CEC4` (it is a function pointer of the case's globals, and the
//!   runner cannot call one); those paths are implemented from the original
//!   and covered by the unit tests only.

use bt_core::math::matrix::Mat4;
use bt_core::math::matrix_stack::MatrixStack;
use bt_core::math::vec3::{self, Vec3};

use crate::camera::current::{MatrixPool, MatrixSlot};
use crate::gfx::display_list::{Address, Command, DisplayList, StaticData};
use crate::gfx::modes::{MatrixOperation, MatrixTarget};
use crate::model::settings::{
    BoneMatricesHandle, DrawHook, DrawSettings, GeometryTable, ModelAddress, ModelPointsHandle,
    RenderContext,
};

/// Reads the bytes of the model asset that the nodes are in.
///
/// The environment that owns the model data implements it; the offsets are
/// those of the original's node structs. Reads are big-endian.
pub trait ModelMemory {
    /// The signed byte at `address`.
    fn read_i8(&self, address: ModelAddress) -> i8;
    /// The unsigned byte at `address`.
    fn read_u8(&self, address: ModelAddress) -> u8;
    /// The signed halfword at `address`.
    fn read_i16(&self, address: ModelAddress) -> i16;
    /// The signed word at `address`.
    fn read_i32(&self, address: ModelAddress) -> i32;
    /// The float at `address`.
    fn read_f32(&self, address: ModelAddress) -> f32;
}

/// Which matrix of the stack the original hands to a callback.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StackMatrix {
    /// The top matrix (`mlMtx_get_stack_pointer`).
    Top,
    /// The matrix below the top (`func_80018BB4`).
    Previous,
}

/// What the geometry handlers ask of the rest of the game, besides the
/// bytes of the model ([`ModelMemory`]). The methods stand for functions of
/// other modules, called where the original calls them; their documents name
/// the originals.
pub trait GeometryEnvironment: ModelMemory {
    /// The matrix of a bone of the pose container (the original's
    /// `func_800ADE2C`, `BoneMatrixList::matrix` of the runtime part of
    /// `bt_render::model`). Bone -1 is the base matrix.
    fn bone_matrix(&mut self, bones: BoneMatricesHandle, bone: i32) -> Mat4;

    /// Stores a point in the model point buffer of the draw (the original's
    /// `func_800DC028`, `ModelPoints::set`).
    fn store_model_point(&mut self, buffer: ModelPointsHandle, index: i32, point: &Vec3);

    /// Whether the sphere may be visible (the original's `func_800E3E8C`,
    /// `bt_render::camera::current::sphere_is_visible`).
    fn sphere_is_visible(&mut self, center: &Vec3, radius: f32) -> bool;

    /// Whether the box may be visible (the original's `func_800E3D0C`,
    /// `bt_render::camera::current::box_is_visible`).
    fn box_is_visible(&mut self, min: &Vec3, max: &Vec3) -> bool;

    /// Whether any of the `count` zones that the bytes at `ids` list is
    /// flagged inside, in the zone list at `zones` (the original's
    /// `_dbzone_entrypoint_0`, a function of the `db` overlay).
    fn any_zone_inside(
        &mut self,
        zones: Option<ModelAddress>,
        ids: ModelAddress,
        count: u8,
    ) -> bool;

    /// Marks a zone active in the zone state of the draw (the original's
    /// `_glzone_entrypoint_3`, a function of the `gl` overlay).
    fn mark_zone_active(&mut self, zone_state: i32, zone: u8);

    /// The sphere-map pass of the lighting callbacks over `count` vertices
    /// from `offset` on, which advances `offset` by `count` (the original's
    /// `func_8010F070`, `core2/1EE8860.c`, not ported yet).
    fn transform_vertex_normals(
        &mut self,
        stack: &mut MatrixStack,
        matrix: StackMatrix,
        offset: &mut i32,
        count: i16,
    );

    /// Calls the render callback of the draw (the original's `D_8012CEC4`),
    /// with a matrix of the stack, a value that it may change and the node's
    /// argument.
    fn run_render_callback(
        &mut self,
        hook: DrawHook,
        stack: &mut MatrixStack,
        matrix: StackMatrix,
        value: &mut i32,
        argument: i16,
    );
}

/// The table of display lists that the mode node calls into, by the geometry
/// flag of the model that selects it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModeLists {
    /// Geometry flag 2 (`D_80122DF0`).
    Flag2,
    /// Geometry flag 128 (`D_80122EB0`).
    Flag128,
    /// Geometry flag 256 (`D_80122F70`).
    Flag256,
}

impl ModeLists {
    /// The static data of the table.
    pub const fn data(self) -> StaticData {
        match self {
            ModeLists::Flag2 => StaticData::ModelModeListsFlag2,
            ModeLists::Flag128 => StaticData::ModelModeListsFlag128,
            ModeLists::Flag256 => StaticData::ModelModeListsFlag256,
        }
    }
}

/// What the draw entry sets up for the walker and no handler changes: the
/// model's matrix and the camera, the table of mode lists and the render
/// callback.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct GeometryView {
    /// The model matrix: a copy of the top of the matrix stack when the draw
    /// has applied its position, rotation and scale (`D_8012CE58`). The
    /// bones' matrices are multiplied onto it.
    pub model_matrix: Mat4,
    /// The camera's position (`D_8012CE98`).
    pub camera_position: Vec3,
    /// The camera's pitch, in degrees (`D_8012CEA8`).
    pub camera_pitch: f32,
    /// The camera's yaw, in degrees (`D_8012CEAC`).
    pub camera_yaw: f32,
    /// The table of display lists of the mode node, if the model's geometry
    /// flags choose one (`D_8012C820`; 0 is `None`).
    pub mode_lists: Option<ModeLists>,
    /// The render callback of the draw, if the draw has one (`D_8012CEC4`).
    pub render_callback: Option<DrawHook>,
}

/// The commands of a node, by their number in the tables.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GeometryCommand {
    /// 0: a node that faces the camera.
    Billboard,
    /// 1: two children, drawn in an order that depends on the camera's side.
    Sort,
    /// 2: a bone's matrix around a child.
    Bone,
    /// 3: calls a display list of the model.
    CallDisplayList,
    /// 4: unused.
    Unused4,
    /// 5: calls several display lists, each after the first with the matrix.
    CallDisplayLists,
    /// 6: jumps to a node.
    Jump,
    /// 7: calls a display list of the model, its index in the second field.
    CallDisplayListSecondField,
    /// 8: a child shown within a distance range or at a chosen level.
    LevelOfDetail,
    /// 9: unused.
    Unused9,
    /// 10: stores a point in the model point buffer.
    StorePoint,
    /// 11: unused.
    Unused11,
    /// 12: children chosen by a part selector.
    Select,
    /// 13: a child drawn if its box may be visible.
    BoxCull,
    /// 14: a child drawn if its sphere may be visible.
    SphereCull,
    /// 15: a child drawn if a zone is inside or not.
    Zone,
    /// 16: calls a display list of the render mode's table.
    ModeList,
    /// 17: calls a display list with the callbacks of the draw.
    CallDisplayListWithCallbacks,
    /// 18: calls several display lists with the callbacks.
    CallDisplayListsWithCallbacks,
    /// 19: unused.
    Unused19,
    /// 20: unused.
    Unused20,
    /// 21: runs the render callback with the matrix of each of several bones.
    BoneCallbacks,
    /// 22: calls several display lists, each followed by the matrix.
    CallDisplayListsMatrixFirst,
    /// 23: runs the callbacks with the top matrix and the one below it.
    MatrixCallbacks,
    /// 24: calls several display lists with the callbacks, each followed by
    /// the matrix.
    CallDisplayListsWithCallbacksMatrixFirst,
}

impl GeometryCommand {
    /// The command a number names; `None` outside 0 to 24.
    pub const fn from_number(number: i32) -> Option<GeometryCommand> {
        Some(match number {
            0 => GeometryCommand::Billboard,
            1 => GeometryCommand::Sort,
            2 => GeometryCommand::Bone,
            3 => GeometryCommand::CallDisplayList,
            4 => GeometryCommand::Unused4,
            5 => GeometryCommand::CallDisplayLists,
            6 => GeometryCommand::Jump,
            7 => GeometryCommand::CallDisplayListSecondField,
            8 => GeometryCommand::LevelOfDetail,
            9 => GeometryCommand::Unused9,
            10 => GeometryCommand::StorePoint,
            11 => GeometryCommand::Unused11,
            12 => GeometryCommand::Select,
            13 => GeometryCommand::BoxCull,
            14 => GeometryCommand::SphereCull,
            15 => GeometryCommand::Zone,
            16 => GeometryCommand::ModeList,
            17 => GeometryCommand::CallDisplayListWithCallbacks,
            18 => GeometryCommand::CallDisplayListsWithCallbacks,
            19 => GeometryCommand::Unused19,
            20 => GeometryCommand::Unused20,
            21 => GeometryCommand::BoneCallbacks,
            22 => GeometryCommand::CallDisplayListsMatrixFirst,
            23 => GeometryCommand::MatrixCallbacks,
            24 => GeometryCommand::CallDisplayListsWithCallbacksMatrixFirst,
            _ => return None,
        })
    }
}

/// The draw's scale applied to a point: the model's coordinates scaled.
#[doc(alias = "func_800DC580")]
pub fn scaled_point(context: &RenderContext, source: &Vec3) -> Vec3 {
    Vec3::new(
        source.x * context.scale,
        source.y * context.scale,
        source.z * context.scale,
    )
}

/// The draw's scale and position applied to a point: the model's coordinates
/// scaled and moved to the draw's position.
#[doc(alias = "func_800DC5BC")]
pub fn scaled_and_moved_point(context: &RenderContext, source: &Vec3) -> Vec3 {
    Vec3::new(
        source.x * context.scale + context.position.x,
        source.y * context.scale + context.position.y,
        source.z * context.scale + context.position.z,
    )
}

/// The layouts of the nodes (the original's node structs): the offsets of
/// their fields from the node's start, and the bits of their flags. The
/// offset of a child is from the start of the node that holds it.
mod layout {
    /// The command number (a word).
    pub const COMMAND: i32 = 0;
    /// The offset of the next node (a word; 0 ends the chain).
    pub const NEXT: i32 = 4;
    /// The flag of the callback nodes that runs the sphere-map lighting
    /// pass.
    pub const LIGHTING_PASS: i16 = 1;

    /// Commands 3 and 7.
    pub mod call {
        /// The display list of command 3 (a halfword index).
        pub const LIST: i32 = 8;
        /// The display list of command 7 (a halfword index).
        pub const SECOND_LIST: i32 = 10;
    }

    /// Command 6.
    pub mod jump {
        /// The offset of the node to run (a word).
        pub const TARGET: i32 = 8;
    }

    /// Command 16.
    pub mod mode_list {
        /// The list of the table: 1 or 2, any other number for none (a word).
        pub const LIST: i32 = 8;
    }

    /// Command 2.
    pub mod bone {
        /// The offset of the child (an unsigned byte; 0 for none).
        pub const CHILD: i32 = 8;
        /// The bone (a signed byte).
        pub const BONE: i32 = 9;
    }

    /// Command 0.
    pub mod billboard {
        /// The offset of the child (a halfword; 0 for none).
        pub const CHILD: i32 = 8;
        /// Not 0 if the node turns by the camera's yaw only (a halfword).
        pub const YAW_ONLY: i32 = 0xA;
        /// The center (three floats).
        pub const CENTER: i32 = 0xC;
    }

    /// Command 1.
    pub mod sort {
        /// The first point (three floats).
        pub const FIRST_POINT: i32 = 8;
        /// The second point (three floats).
        pub const SECOND_POINT: i32 = 0x14;
        /// The bone of the points (a signed byte).
        pub const BONE: i32 = 0x20;
        /// The flags (a byte).
        pub const FLAGS: i32 = 0x21;
        /// The offset of the first child (a halfword; 0 for none).
        pub const FIRST_CHILD: i32 = 0x22;
        /// The offset of the second child (a word; 0 for none).
        pub const SECOND_CHILD: i32 = 0x24;
        /// Flag: only the child of the camera's side runs.
        pub const ONE_CHILD: u8 = 1;
        /// Flag: the points are on the bone.
        pub const ON_BONE: u8 = 2;
    }

    /// Commands 5, 18, 22 and 24.
    pub mod lists {
        /// The display lists (halfword indices, up to a 0).
        pub const LISTS: i32 = 8;
        /// The arguments of the callbacks with the matrix below the top, one
        /// halfword per list.
        pub const PREVIOUS_ARGUMENTS: i32 = 0x14;
        /// The arguments of the callbacks with the top matrix, one halfword
        /// per list.
        pub const TOP_ARGUMENTS: i32 = 0x20;
        /// The value of the callbacks (a halfword).
        pub const VALUE: i32 = 0x2C;
        /// The flags of the callbacks (a halfword).
        pub const FLAGS: i32 = 0x2E;
    }

    /// Command 17.
    pub mod list_with_callbacks {
        /// The display list (a halfword index).
        pub const LIST: i32 = 8;
        /// The value of the callbacks (a halfword).
        pub const VALUE: i32 = 0xA;
        /// The argument of the callbacks (a halfword).
        pub const ARGUMENT: i32 = 0xC;
        /// The flags of the callbacks (a halfword).
        pub const FLAGS: i32 = 0xE;
    }

    /// Command 21.
    pub mod bone_callbacks {
        /// The number of entries (a halfword).
        pub const COUNT: i32 = 8;
        /// The value of the callbacks (a halfword).
        pub const VALUE: i32 = 0xA;
        /// The entries: a halfword bone and a halfword argument each.
        pub const ENTRIES: i32 = 0xC;
        /// The size of an entry.
        pub const ENTRY_SIZE: i32 = 4;
        /// The bone of an entry.
        pub const ENTRY_BONE: i32 = 0;
        /// The argument of an entry.
        pub const ENTRY_ARGUMENT: i32 = 2;
    }

    /// Command 23.
    pub mod matrix_callbacks {
        /// The value of the callbacks (a halfword).
        pub const VALUE: i32 = 8;
        /// The argument of the callbacks with the top matrix (a halfword).
        pub const TOP_ARGUMENT: i32 = 0xA;
        /// The argument of the callbacks with the matrix below the top (a
        /// halfword).
        pub const PREVIOUS_ARGUMENT: i32 = 0xC;
        /// The flags of the callbacks (a halfword).
        pub const FLAGS: i32 = 0xE;
    }

    /// Command 8.
    pub mod level_of_detail {
        /// The maximum distance (a float).
        pub const MAXIMUM: i32 = 8;
        /// The minimum distance (a float).
        pub const MINIMUM: i32 = 0xC;
        /// The point whose distance counts (three floats).
        pub const POINT: i32 = 0x10;
        /// The offset of the child (a word; 0 for none).
        pub const CHILD: i32 = 0x1C;
    }

    /// Command 10.
    pub mod point {
        /// The index in the point buffer (a halfword).
        pub const INDEX: i32 = 8;
        /// The bone (a halfword).
        pub const BONE: i32 = 0xA;
        /// The point (three floats).
        pub const POINT: i32 = 0xC;
    }

    /// Command 12.
    pub mod select {
        /// The number of children (a halfword).
        pub const COUNT: i32 = 8;
        /// The index of the part selector (a halfword).
        pub const SELECTOR: i32 = 0xA;
        /// The offsets of the children (words).
        pub const CHILDREN: i32 = 0xC;
    }

    /// Command 13.
    pub mod box_cull {
        /// The minimum corner (three halfwords).
        pub const MIN: i32 = 8;
        /// The maximum corner (three halfwords).
        pub const MAX: i32 = 0xE;
        /// The offset of the child (a halfword; 0 for none).
        pub const CHILD: i32 = 0x14;
    }

    /// Command 14.
    pub mod sphere {
        /// The center (three halfwords).
        pub const CENTER: i32 = 8;
        /// The radius (a halfword).
        pub const RADIUS: i32 = 0xE;
        /// The offset of the child (a halfword; 0 for none).
        pub const CHILD: i32 = 0x10;
        /// The bone (a halfword; -1 for none).
        pub const BONE: i32 = 0x12;
    }

    /// Command 15.
    pub mod zone {
        /// The offset of the child (a halfword).
        pub const CHILD: i32 = 8;
        /// The number of zones (a byte).
        pub const COUNT: i32 = 0xA;
        /// The flags (a byte).
        pub const FLAGS: i32 = 0xB;
        /// The zone to mark active (a byte; 0 for none).
        pub const MARK: i32 = 0xC;
        /// The zones (bytes).
        pub const ZONES: i32 = 0xD;
        /// Flag: the child runs when every zone is outside.
        pub const WHEN_OUTSIDE: u8 = 1;
        /// Flag: the child runs when a zone is inside.
        pub const WHEN_INSIDE: u8 = 2;
    }
}

use layout::{
    LIGHTING_PASS, billboard, bone, bone_callbacks, box_cull, call, jump, level_of_detail,
    list_with_callbacks, lists, matrix_callbacks, mode_list, point, select, sort, sphere, zone,
};

/// Runs the nodes of a model: the state of one run of the geometry commands.
pub struct NodeWalker<'a, E: GeometryEnvironment, P: MatrixPool> {
    /// The settings of the draw: the render context, the table, the part
    /// selectors, the level-of-detail selector, the point buffer and the zone
    /// state.
    pub settings: &'a mut DrawSettings,
    /// What the draw entry has set up.
    pub view: &'a GeometryView,
    /// The matrix stack.
    pub stack: &'a mut MatrixStack,
    /// The display list the commands are appended to (the cursor of the
    /// original's `RenderBuffers`).
    pub list: &'a mut DisplayList,
    /// The frame's matrix pool (the matrix cursor of `RenderBuffers`).
    pub pool: &'a mut P,
    /// The rest of the game.
    pub env: &'a mut E,
}

impl<E: GeometryEnvironment, P: MatrixPool> NodeWalker<'_, E, P> {
    // ---- reading nodes ----

    fn vec3_at(&self, address: ModelAddress) -> Vec3 {
        Vec3::new(
            self.env.read_f32(address),
            self.env.read_f32(address.offset(4)),
            self.env.read_f32(address.offset(8)),
        )
    }

    /// A vector of three halfwords, as floats.
    fn halfword_vec3_at(&self, address: ModelAddress) -> Vec3 {
        Vec3::new(
            f32::from(self.env.read_i16(address)),
            f32::from(self.env.read_i16(address.offset(2))),
            f32::from(self.env.read_i16(address.offset(4))),
        )
    }

    /// Runs the child whose offset is the halfword at `at`, unless the
    /// offset is 0.
    fn walk_halfword_child(&mut self, node: ModelAddress, at: i32) {
        let offset = i32::from(self.env.read_i16(node.offset(at)));
        if offset != 0 {
            self.walk(node.offset(offset));
        }
    }

    /// Runs the child whose offset is the word at `at`, unless the offset is
    /// 0.
    fn walk_word_child(&mut self, node: ModelAddress, at: i32) {
        let offset = self.env.read_i32(node.offset(at));
        if offset != 0 {
            self.walk(node.offset(offset));
        }
    }

    // ---- the draw's blocks ----

    /// The display-list block of the model.
    fn gfx_block(&self) -> ModelAddress {
        self.settings
            .context
            .gfx_block
            .expect("the draw entry sets the model's display-list block before the nodes run")
    }

    /// The address of display list `index` of the model's block: the block
    /// starts with two words before its commands.
    fn model_list(&self, index: i32) -> Address {
        Address::ModelData {
            word: self
                .gfx_block()
                .offset(8)
                .offset(index.wrapping_mul(8))
                .word(),
        }
    }

    fn call_list(&mut self, index: i32) {
        let address = self.model_list(index);
        self.list.push(Command::CallList(address));
    }

    /// Display list `entry` of a node of several lists.
    fn list_index(&self, node: ModelAddress, entry: i32) -> i32 {
        i32::from(self.env.read_i16(node.offset(lists::LISTS + 2 * entry)))
    }

    /// The bone matrices of the draw.
    fn bones(&self) -> Option<BoneMatricesHandle> {
        self.settings.context.bone_matrices
    }

    /// Pushes the matrix of a bone, applied to the model matrix, on the
    /// stack.
    fn push_bone_matrix(&mut self, bones: BoneMatricesHandle, bone: i32) {
        let matrix = self.env.bone_matrix(bones, bone);
        self.stack.push_product(&self.view.model_matrix, &matrix);
    }

    /// Writes the stack's top into the matrix pool.
    fn write_top(&mut self) -> MatrixSlot {
        self.pool.write_stack_top(self.stack)
    }

    /// The command that makes the matrix the model-view matrix.
    fn load_matrix(&mut self, slot: MatrixSlot) {
        self.list.push(Command::Matrix {
            matrix: slot.address(),
            target: MatrixTarget::ModelView,
            operation: MatrixOperation::Load,
            push: true,
        });
    }

    fn pop_matrix(&mut self) {
        self.list.push(Command::PopMatrix { count: 1 });
    }

    /// A point of the node, placed as the table says: transformed by the
    /// stack's top (the model's table), scaled, or scaled and moved.
    fn place(&self, table: GeometryTable, point: &Vec3) -> Vec3 {
        match table {
            GeometryTable::Local => {
                let mut placed = Vec3::ZERO;
                self.stack.transform_point(&mut placed, point);
                placed
            }
            GeometryTable::Scaled => scaled_point(&self.settings.context, point),
            GeometryTable::ScaledAndMoved => scaled_and_moved_point(&self.settings.context, point),
        }
    }

    /// A point in the model's coordinates transformed by the stack's top,
    /// with the matrix of `bone` pushed for it if the draw has bone matrices.
    fn place_on_bone(&mut self, bone: i32, point: &Vec3) -> Vec3 {
        let bones = self.bones();
        if let Some(bones) = bones {
            self.push_bone_matrix(bones, bone);
        }
        let placed = self.place(GeometryTable::Local, point);
        if bones.is_some() {
            self.stack.pop();
        }
        placed
    }

    // ---- the walker ----

    /// Runs the chain of nodes that starts at `node`: each node's handler,
    /// then the node its offset names, until an offset of 0.
    #[doc(alias = "func_800DE2A4")]
    pub fn walk(&mut self, node: ModelAddress) {
        let mut node = node;
        loop {
            let number = self.env.read_i32(node.offset(layout::COMMAND));
            self.dispatch(self.settings.geometry_table, number, node);
            let next = self.env.read_i32(node.offset(layout::NEXT));
            if next == 0 {
                break;
            }
            node = node.offset(next);
        }
    }

    /// Runs the handler that `table` holds for command `number`.
    ///
    /// # Panics
    ///
    /// If `number` is not a command of the table (0 to 24): the original
    /// reads past the table.
    fn dispatch(&mut self, table: GeometryTable, number: i32, node: ModelAddress) {
        use GeometryCommand as C;
        use GeometryTable::{Local, Scaled, ScaledAndMoved};
        let command = GeometryCommand::from_number(number)
            .unwrap_or_else(|| panic!("geometry command {number} is not in the table"));
        match (command, table) {
            (C::Billboard, Local) => self.billboard_local(node),
            (C::Billboard, Scaled) => self.billboard_scaled(node),
            (C::Billboard, ScaledAndMoved) => self.billboard_scaled_and_moved(node),
            (C::Sort, Local) => self.sort_local(node),
            (C::Sort, Scaled) => self.sort_scaled(node),
            (C::Sort, ScaledAndMoved) => self.sort_scaled_and_moved(node),
            (C::Bone, Local) => self.bone_node(node),
            (C::CallDisplayList, _) => self.call_display_list(node),
            (C::CallDisplayLists, Local) => self.call_display_lists(node),
            (C::Jump, _) => self.jump_to_node(node),
            (C::CallDisplayListSecondField, _) => self.call_display_list_second_field(node),
            (C::LevelOfDetail, Local) => self.level_of_detail_local(node),
            (C::LevelOfDetail, Scaled) => self.level_of_detail_scaled(node),
            (C::LevelOfDetail, ScaledAndMoved) => self.level_of_detail_scaled_and_moved(node),
            (C::StorePoint, Local) => self.store_point_local(node),
            (C::StorePoint, Scaled) => self.store_point_scaled(node),
            (C::StorePoint, ScaledAndMoved) => self.store_point_scaled_and_moved(node),
            (C::Select, _) => self.select_children(node),
            (C::BoxCull, Local | Scaled) => self.box_cull_scaled(node),
            (C::BoxCull, ScaledAndMoved) => self.box_cull_scaled_and_moved(node),
            (C::SphereCull, Local) => self.sphere_cull_local(node),
            (C::SphereCull, Scaled) => self.sphere_cull_scaled(node),
            (C::SphereCull, ScaledAndMoved) => self.sphere_cull_scaled_and_moved(node),
            (C::Zone, Local | Scaled) => self.zone_node(node),
            (C::ModeList, _) => self.call_mode_list(node),
            (C::CallDisplayListWithCallbacks, _) => self.call_display_list_with_callbacks(node),
            (C::CallDisplayListsWithCallbacks, Local) => {
                self.call_display_lists_with_callbacks(node);
            }
            (C::BoneCallbacks, Local) => self.bone_callbacks(node),
            (C::CallDisplayListsMatrixFirst, Local) => {
                self.call_display_lists_matrix_first(node);
            }
            (C::MatrixCallbacks, Local) => self.matrix_callbacks(node),
            (C::CallDisplayListsWithCallbacksMatrixFirst, Local) => {
                self.call_display_lists_with_callbacks_matrix_first(node);
            }
            // The commands without a handler in any table, and the commands
            // the scaled tables skip.
            (
                C::Unused4
                | C::Unused9
                | C::Unused11
                | C::Unused19
                | C::Unused20
                | C::Bone
                | C::CallDisplayLists
                | C::Zone
                | C::CallDisplayListsWithCallbacks
                | C::BoneCallbacks
                | C::CallDisplayListsMatrixFirst
                | C::MatrixCallbacks
                | C::CallDisplayListsWithCallbacksMatrixFirst,
                _,
            ) => self.skip_node(node),
        }
    }

    // ---- nodes that do nothing, jump or call ----

    /// A node without effect: the commands the table does not use and the
    /// ones that its scaled variants skip.
    #[doc(alias = "func_800DC61C")]
    #[doc(alias = "func_800DC628")]
    pub fn skip_node(&mut self, _node: ModelAddress) {}

    /// Runs the node at the offset the node holds in its first field.
    #[doc(alias = "func_800DD19C")]
    pub fn jump_to_node(&mut self, node: ModelAddress) {
        let offset = self.env.read_i32(node.offset(jump::TARGET));
        self.walk(node.offset(offset));
    }

    /// Calls display list `index` of the model, the index being the halfword
    /// at +8.
    #[doc(alias = "func_800DD024")]
    pub fn call_display_list(&mut self, node: ModelAddress) {
        let index = i32::from(self.env.read_i16(node.offset(call::LIST)));
        self.call_list(index);
    }

    /// Calls display list `index` of the model, the index being the halfword
    /// at +10 (command 7).
    #[doc(alias = "func_800DD1C0")]
    pub fn call_display_list_second_field(&mut self, node: ModelAddress) {
        let index = i32::from(self.env.read_i16(node.offset(call::SECOND_LIST)));
        self.call_list(index);
    }

    /// Calls the display list of the render mode's table that the node
    /// names: 1 is the list at +0x68, 2 the list at the start; any other
    /// number writes nothing.
    ///
    /// # Panics
    ///
    /// If the node names a list and the draw has no table of mode lists
    /// ([`GeometryView::mode_lists`]): the original then calls 0x80000068 or
    /// 0x80000000.
    #[doc(alias = "func_800DCEC8")]
    pub fn call_mode_list(&mut self, node: ModelAddress) {
        let offset = match self.env.read_i32(node.offset(mode_list::LIST)) {
            1 => 0x68,
            2 => 0,
            _ => return,
        };
        let lists = self
            .view
            .mode_lists
            .expect("the draw sets the table of mode lists before a mode node runs");
        self.list.push(Command::CallList(Address::StaticAt {
            data: lists.data(),
            offset,
        }));
    }

    // ---- bones ----

    /// A bone node: the bone's matrix (if the draw has bone matrices) around
    /// the child, whose offset is the byte at +8; the bone is the signed byte
    /// at +9.
    #[doc(alias = "func_800DCF48")]
    pub fn bone_node(&mut self, node: ModelAddress) {
        let bones = self.bones();
        if let Some(bones) = bones {
            let bone = i32::from(self.env.read_i8(node.offset(bone::BONE)));
            self.push_bone_matrix(bones, bone);
            let slot = self.write_top();
            self.load_matrix(slot);
        }
        let offset = i32::from(self.env.read_u8(node.offset(bone::CHILD)));
        if offset != 0 {
            self.walk(node.offset(offset));
        }
        if bones.is_some() {
            self.stack.pop();
            self.pop_matrix();
        }
    }

    // ---- billboards ----

    fn billboard(&mut self, node: ModelAddress, table: GeometryTable) {
        let child_offset = i32::from(self.env.read_i16(node.offset(billboard::CHILD)));
        if child_offset != 0 {
            let center = self.vec3_at(node.offset(billboard::CENTER));
            let placed = self.place(table, &center);
            self.stack.push_translation(placed.x, placed.y, placed.z);
            self.stack.rotate_yaw(self.view.camera_yaw);
            if self.env.read_i16(node.offset(billboard::YAW_ONLY)) == 0 {
                self.stack.rotate_pitch(self.view.camera_pitch);
            }
            self.stack.scale_uniform(self.settings.context.scale);
            self.stack.translate(-center.x, -center.y, -center.z);
            let slot = self.write_top();
            self.load_matrix(slot);
            self.walk(node.offset(child_offset));
            self.stack.pop();
            self.pop_matrix();
        }
    }

    /// A billboard node, its center in the model's coordinates: faces the
    /// camera, around the child whose offset is the halfword at +8 (0 for no
    /// child).
    #[doc(alias = "func_800DC634")]
    pub fn billboard_local(&mut self, node: ModelAddress) {
        self.billboard(node, GeometryTable::Local);
    }

    /// A billboard node, its center scaled.
    #[doc(alias = "func_800DC740")]
    pub fn billboard_scaled(&mut self, node: ModelAddress) {
        self.billboard(node, GeometryTable::Scaled);
    }

    /// A billboard node, its center scaled and moved.
    #[doc(alias = "func_800DC84C")]
    pub fn billboard_scaled_and_moved(&mut self, node: ModelAddress) {
        self.billboard(node, GeometryTable::ScaledAndMoved);
    }

    // ---- sort ----

    /// The two points of a sort node, placed as the table says.
    fn sort_points(&self, node: ModelAddress, table: GeometryTable) -> (Vec3, Vec3) {
        let first = self.vec3_at(node.offset(sort::FIRST_POINT));
        let first = self.place(table, &first);
        let second = self.vec3_at(node.offset(sort::SECOND_POINT));
        let second = self.place(table, &second);
        (first, second)
    }

    /// Runs the two children of a sort node in the order the camera's side
    /// gives, from the node's two points as placed.
    fn sort_children(&mut self, node: ModelAddress, first: Vec3, second: Vec3) {
        let mut direction = Vec3::ZERO;
        vec3::subtract(&mut direction, &second, &first);
        let mut toward_camera = first;
        vec3::subtract_assign(&mut toward_camera, &self.view.camera_position);
        let facing = -(direction.x * toward_camera.x
            + direction.y * toward_camera.y
            + direction.z * toward_camera.z);
        let flags = self.env.read_u8(node.offset(sort::FLAGS));
        // A NaN `facing` is neither side: one child runs none, two children
        // run second first.
        if flags & sort::ONE_CHILD != 0 {
            if facing >= 0.0 {
                self.walk_word_child(node, sort::SECOND_CHILD);
            } else if facing < 0.0 {
                self.walk_halfword_child(node, sort::FIRST_CHILD);
            }
        } else if facing >= 0.0 {
            self.walk_halfword_child(node, sort::FIRST_CHILD);
            self.walk_word_child(node, sort::SECOND_CHILD);
        } else {
            self.walk_word_child(node, sort::SECOND_CHILD);
            self.walk_halfword_child(node, sort::FIRST_CHILD);
        }
    }

    /// A sort node in the model's coordinates: draws its two children (the
    /// halfword offset at +0x22 and the word offset at +0x24) in an order
    /// that depends on which side of the plane through the first point, with
    /// the direction to the second as normal, the camera is on. If the bone
    /// flag (bit 1 of the byte at +0x21) is set, the points are those of the
    /// bone at +0x20.
    ///
    /// # Panics
    ///
    /// If the bone flag is set and the draw has no bone matrices.
    #[doc(alias = "func_800DC958")]
    pub fn sort_local(&mut self, node: ModelAddress) {
        let on_bone = self.env.read_u8(node.offset(sort::FLAGS)) & sort::ON_BONE != 0;
        if on_bone {
            let bones = self
                .bones()
                .expect("a sort node with the bone flag needs the draw's bone matrices");
            let bone = i32::from(self.env.read_i8(node.offset(sort::BONE)));
            self.push_bone_matrix(bones, bone);
        }
        let (first, second) = self.sort_points(node, GeometryTable::Local);
        if on_bone {
            self.stack.pop();
        }
        self.sort_children(node, first, second);
    }

    /// A sort node with its points scaled.
    #[doc(alias = "func_800DCB58")]
    pub fn sort_scaled(&mut self, node: ModelAddress) {
        let (first, second) = self.sort_points(node, GeometryTable::Scaled);
        self.sort_children(node, first, second);
    }

    /// A sort node with its points scaled and moved.
    #[doc(alias = "func_800DCD10")]
    pub fn sort_scaled_and_moved(&mut self, node: ModelAddress) {
        let (first, second) = self.sort_points(node, GeometryTable::ScaledAndMoved);
        self.sort_children(node, first, second);
    }

    // ---- several display lists ----

    /// Runs a node's callbacks with the stack's top matrix and the matrix
    /// below it, each for an argument that is not 0: the sphere-map lighting
    /// pass (if `lighting`) with `value_copy`, then the render callback (if
    /// the draw has one) with `value`.
    fn run_callbacks(
        &mut self,
        top_argument: i16,
        previous_argument: i16,
        lighting: bool,
        value: &mut i32,
        value_copy: &mut i32,
    ) {
        let matrices = [
            (StackMatrix::Top, top_argument),
            (StackMatrix::Previous, previous_argument),
        ];
        if lighting {
            for (matrix, argument) in matrices {
                if argument != 0 {
                    self.env
                        .transform_vertex_normals(self.stack, matrix, value_copy, argument);
                }
            }
        }
        if let Some(hook) = self.view.render_callback {
            for (matrix, argument) in matrices {
                if argument != 0 {
                    self.env
                        .run_render_callback(hook, self.stack, matrix, value, argument);
                }
            }
        }
    }

    /// Runs the callbacks of list `entry` of a node of several lists with
    /// callbacks: its two arguments, and the flags of the node.
    fn run_entry_callbacks(
        &mut self,
        node: ModelAddress,
        entry: i32,
        value: &mut i32,
        value_copy: &mut i32,
    ) {
        let top_argument = self
            .env
            .read_i16(node.offset(lists::TOP_ARGUMENTS + 2 * entry));
        let previous_argument = self
            .env
            .read_i16(node.offset(lists::PREVIOUS_ARGUMENTS + 2 * entry));
        let flags = self.env.read_i16(node.offset(lists::FLAGS));
        self.run_callbacks(
            top_argument,
            previous_argument,
            flags & LIGHTING_PASS != 0,
            value,
            value_copy,
        );
    }

    /// Calls the display lists the halfwords from +8 on name, up to a 0: the
    /// first without a matrix, each of the others after the matrix of the
    /// stack's top.
    #[doc(alias = "func_800DD07C")]
    pub fn call_display_lists(&mut self, node: ModelAddress) {
        let first = self.list_index(node, 0);
        self.call_list(first);
        let slot = self.write_top();
        for entry in 1.. {
            let index = self.list_index(node, entry);
            if index == 0 {
                break;
            }
            self.load_matrix(slot);
            self.call_list(index);
        }
    }

    /// As [`NodeWalker::call_display_lists`], with the callbacks of the node
    /// (the sphere-map pass for the entries that the flags at +0x2E select,
    /// then the render callback) run before each list.
    #[doc(alias = "func_800DD728")]
    pub fn call_display_lists_with_callbacks(&mut self, node: ModelAddress) {
        let mut value = i32::from(self.env.read_i16(node.offset(lists::VALUE)));
        let mut value_copy = value;
        let slot = self.write_top();
        self.run_entry_callbacks(node, 0, &mut value, &mut value_copy);
        let first = self.list_index(node, 0);
        self.call_list(first);
        for entry in 1.. {
            let index = self.list_index(node, entry);
            if index == 0 {
                break;
            }
            self.run_entry_callbacks(node, entry, &mut value, &mut value_copy);
            self.load_matrix(slot);
            self.call_list(index);
        }
    }

    /// Calls the display lists the halfwords from +8 on name, at least one,
    /// up to a 0, each followed by the matrix of the stack's top, with the
    /// node's callbacks run before each list.
    #[doc(alias = "func_800DD998")]
    pub fn call_display_lists_with_callbacks_matrix_first(&mut self, node: ModelAddress) {
        let mut value = i32::from(self.env.read_i16(node.offset(lists::VALUE)));
        let mut value_copy = value;
        let slot = self.write_top();
        for entry in 0.. {
            self.run_entry_callbacks(node, entry, &mut value, &mut value_copy);
            let index = self.list_index(node, entry);
            self.call_list(index);
            self.load_matrix(slot);
            if self.list_index(node, entry + 1) == 0 {
                break;
            }
        }
    }

    /// Calls the display lists the halfwords from +8 on name, at least one,
    /// up to a 0, each followed by the matrix of the stack's top.
    #[doc(alias = "func_800DDB38")]
    pub fn call_display_lists_matrix_first(&mut self, node: ModelAddress) {
        let slot = self.write_top();
        for entry in 0.. {
            let index = self.list_index(node, entry);
            self.call_list(index);
            self.load_matrix(slot);
            if self.list_index(node, entry + 1) == 0 {
                break;
            }
        }
    }

    /// Calls display list `index` (the halfword at +8) with the node's
    /// callbacks: the sphere-map pass if the flags at +0xE select it, and the
    /// render callback, each with the top matrix, the argument at +0xC and
    /// the value at +0xA.
    #[doc(alias = "func_800DD65C")]
    pub fn call_display_list_with_callbacks(&mut self, node: ModelAddress) {
        let mut value = i32::from(self.env.read_i16(node.offset(list_with_callbacks::VALUE)));
        let argument = self
            .env
            .read_i16(node.offset(list_with_callbacks::ARGUMENT));
        let flags = self.env.read_i16(node.offset(list_with_callbacks::FLAGS));
        if flags & LIGHTING_PASS != 0 {
            let mut value_copy = value;
            self.env.transform_vertex_normals(
                self.stack,
                StackMatrix::Top,
                &mut value_copy,
                argument,
            );
        }
        if let Some(hook) = self.view.render_callback {
            self.env
                .run_render_callback(hook, self.stack, StackMatrix::Top, &mut value, argument);
        }
        let index = i32::from(self.env.read_i16(node.offset(list_with_callbacks::LIST)));
        self.call_list(index);
    }

    // ---- callbacks without a display list ----

    /// Runs the render callback for each of the bones the node lists (the
    /// count at +8, then pairs of bone and argument from +0xC), with the
    /// bone's matrix on the stack; the value is the halfword at +0xA. Does
    /// nothing if the draw has no render callback.
    ///
    /// # Panics
    ///
    /// If the draw has a render callback and no bone matrices.
    #[doc(alias = "func_800DE0D8")]
    pub fn bone_callbacks(&mut self, node: ModelAddress) {
        let mut value = i32::from(self.env.read_i16(node.offset(bone_callbacks::VALUE)));
        let Some(hook) = self.view.render_callback else {
            return;
        };
        let count = i32::from(self.env.read_i16(node.offset(bone_callbacks::COUNT)));
        for i in 0..count {
            let entry = node.offset(bone_callbacks::ENTRIES + bone_callbacks::ENTRY_SIZE * i);
            let bone = i32::from(self.env.read_i16(entry.offset(bone_callbacks::ENTRY_BONE)));
            let argument = self
                .env
                .read_i16(entry.offset(bone_callbacks::ENTRY_ARGUMENT));
            let bones = self
                .bones()
                .expect("a bone callback node needs the draw's bone matrices");
            self.push_bone_matrix(bones, bone);
            self.env
                .run_render_callback(hook, self.stack, StackMatrix::Top, &mut value, argument);
            self.stack.pop();
        }
    }

    /// Runs the node's callbacks with the stack's top matrix (argument at
    /// +0xA) and the matrix below it (argument at +0xC): the sphere-map pass
    /// if the flags at +0xE select it, and the render callback. The value is
    /// the halfword at +8.
    #[doc(alias = "func_800DE1C4")]
    pub fn matrix_callbacks(&mut self, node: ModelAddress) {
        let mut value = i32::from(self.env.read_i16(node.offset(matrix_callbacks::VALUE)));
        let top_argument = self
            .env
            .read_i16(node.offset(matrix_callbacks::TOP_ARGUMENT));
        let previous_argument = self
            .env
            .read_i16(node.offset(matrix_callbacks::PREVIOUS_ARGUMENT));
        let flags = self.env.read_i16(node.offset(matrix_callbacks::FLAGS));
        let mut value_copy = value;
        self.run_callbacks(
            top_argument,
            previous_argument,
            flags & LIGHTING_PASS != 0,
            &mut value,
            &mut value_copy,
        );
    }

    // ---- level of detail ----

    /// Whether the squared distance of the placed point to the camera is
    /// above the square of the minimum (the float at +0xC) and not above the
    /// square of the maximum (the float at +8).
    fn within_distance(&self, node: ModelAddress, point: &Vec3) -> bool {
        let distance_squared = vec3::distance_squared(point, &self.view.camera_position);
        let minimum = self.env.read_f32(node.offset(level_of_detail::MINIMUM));
        if minimum * minimum < distance_squared {
            let maximum = self.env.read_f32(node.offset(level_of_detail::MAXIMUM));
            distance_squared <= maximum * maximum
        } else {
            false
        }
    }

    /// A level-of-detail node in the model's coordinates: runs its child
    /// (the word offset at +0x1C, 0 for none) when the draw's level selector
    /// ([`DrawSettings::lod_selector`]) counts the node as the chosen level,
    /// or, if the selector is 0, when the node's point (at +0x10) lies
    /// within the node's distance range of the camera.
    #[doc(alias = "func_800DD214")]
    pub fn level_of_detail_local(&mut self, node: ModelAddress) {
        let offset = self.env.read_i32(node.offset(level_of_detail::CHILD));
        if offset == 0 {
            return;
        }
        let selector = &mut self.settings.lod_selector;
        if selector.level != 0 {
            selector.seen = selector.seen.wrapping_add(1);
            if selector.level == selector.seen {
                self.walk(node.offset(offset));
            }
        } else {
            self.level_of_detail(node, GeometryTable::Local);
        }
    }

    fn level_of_detail(&mut self, node: ModelAddress, table: GeometryTable) {
        let offset = self.env.read_i32(node.offset(level_of_detail::CHILD));
        if offset != 0 {
            let point = self.vec3_at(node.offset(level_of_detail::POINT));
            let point = self.place(table, &point);
            if self.within_distance(node, &point) {
                self.walk(node.offset(offset));
            }
        }
    }

    /// A level-of-detail node with its point scaled (no level selector).
    #[doc(alias = "func_800DD2E8")]
    pub fn level_of_detail_scaled(&mut self, node: ModelAddress) {
        self.level_of_detail(node, GeometryTable::Scaled);
    }

    /// A level-of-detail node with its point scaled and moved (no level
    /// selector).
    #[doc(alias = "func_800DD37C")]
    pub fn level_of_detail_scaled_and_moved(&mut self, node: ModelAddress) {
        self.level_of_detail(node, GeometryTable::ScaledAndMoved);
    }

    // ---- model points ----

    fn store_point(&mut self, buffer: ModelPointsHandle, node: ModelAddress, placed: &Vec3) {
        let index = i32::from(self.env.read_i16(node.offset(point::INDEX)));
        self.env.store_model_point(buffer, index, placed);
    }

    /// A point node in the model's coordinates: stores the point at +0xC,
    /// transformed by the bone matrix at +0xA if the draw has bone matrices
    /// and by the stack's top, as point `index` (the halfword at +8) of the
    /// draw's point buffer. Does nothing if the draw has no point buffer.
    #[doc(alias = "func_800DD410")]
    pub fn store_point_local(&mut self, node: ModelAddress) {
        let Some(buffer) = self.settings.point_buffer else {
            return;
        };
        let source = self.vec3_at(node.offset(point::POINT));
        let bone = i32::from(self.env.read_i16(node.offset(point::BONE)));
        let placed = self.place_on_bone(bone, &source);
        self.store_point(buffer, node, &placed);
    }

    /// A point node with its point scaled.
    #[doc(alias = "func_800DD4AC")]
    pub fn store_point_scaled(&mut self, node: ModelAddress) {
        self.store_placed_point(node, GeometryTable::Scaled);
    }

    /// A point node with its point scaled and moved.
    #[doc(alias = "func_800DD504")]
    pub fn store_point_scaled_and_moved(&mut self, node: ModelAddress) {
        self.store_placed_point(node, GeometryTable::ScaledAndMoved);
    }

    fn store_placed_point(&mut self, node: ModelAddress, table: GeometryTable) {
        let Some(buffer) = self.settings.point_buffer else {
            return;
        };
        let source = self.vec3_at(node.offset(point::POINT));
        let placed = self.place(table, &source);
        self.store_point(buffer, node, &placed);
    }

    // ---- selection ----

    /// A select node: the part selector the halfword at +0xA names chooses
    /// among the node's children (the word offsets from +0xC on, their count
    /// the halfword at +8). A positive selector runs that child (counting
    /// from 1) if it is within the count; a negative one is a bit mask of the
    /// children to run, lowest bit first; 0, or a node whose selector index
    /// is 0, runs none.
    ///
    /// # Panics
    ///
    /// If the selector index is outside the 60 selectors.
    #[doc(alias = "func_800DD56C")]
    pub fn select_children(&mut self, node: ModelAddress) {
        let selector_index = i32::from(self.env.read_i16(node.offset(select::SELECTOR)));
        let selector = self.settings.part_selector(selector_index);
        if selector_index == 0 || selector == 0 {
            return;
        }
        let count = i32::from(self.env.read_i16(node.offset(select::COUNT)));
        let child = |i: i32| node.offset(select::CHILDREN + 4 * i);
        if selector > 0 {
            if selector <= count {
                let offset = self.env.read_i32(child(selector - 1));
                self.walk(node.offset(offset));
            }
        } else {
            let mut mask = selector.wrapping_neg();
            for i in 0..count {
                if mask & 1 != 0 {
                    let offset = self.env.read_i32(child(i));
                    self.walk(node.offset(offset));
                }
                mask >>= 1;
            }
        }
    }

    // ---- culling ----

    /// Runs the child of a box node if the box of its two corners, placed as
    /// the table says, may be visible.
    fn box_cull(&mut self, node: ModelAddress, table: GeometryTable) {
        let offset = i32::from(self.env.read_i16(node.offset(box_cull::CHILD)));
        if offset != 0 {
            let min = self.place(table, &self.halfword_vec3_at(node.offset(box_cull::MIN)));
            let max = self.place(table, &self.halfword_vec3_at(node.offset(box_cull::MAX)));
            if self.env.box_is_visible(&min, &max) {
                self.walk(node.offset(offset));
            }
        }
    }

    /// A box node with its corners scaled (the model's and the scaled
    /// tables): runs the child (the halfword offset at +0x14, 0 for none) if
    /// the box of the two corners of halfwords (from +8 and from +0xE) may be
    /// visible.
    #[doc(alias = "func_800DDC28")]
    pub fn box_cull_scaled(&mut self, node: ModelAddress) {
        self.box_cull(node, GeometryTable::Scaled);
    }

    /// A box node with its corners scaled and moved.
    #[doc(alias = "func_800DDD14")]
    pub fn box_cull_scaled_and_moved(&mut self, node: ModelAddress) {
        self.box_cull(node, GeometryTable::ScaledAndMoved);
    }

    /// The radius of a sphere node, scaled.
    fn sphere_radius(&self, node: ModelAddress) -> f32 {
        f32::from(self.env.read_i16(node.offset(sphere::RADIUS))) * self.settings.context.scale
    }

    /// Runs the child of a sphere node (the halfword offset at +0x10, 0 for
    /// none) if the sphere may be visible: the visibility is asked first.
    fn sphere_child(&mut self, node: ModelAddress, center: &Vec3, radius: f32) {
        if self.env.sphere_is_visible(center, radius) {
            self.walk_halfword_child(node, sphere::CHILD);
        }
    }

    /// A sphere node with its center placed as the table says.
    fn sphere_cull(&mut self, node: ModelAddress, table: GeometryTable) {
        let center = self.place(table, &self.halfword_vec3_at(node.offset(sphere::CENTER)));
        let radius = self.sphere_radius(node);
        self.sphere_child(node, &center, radius);
    }

    /// A sphere node in the model's coordinates (the center a halfword vector
    /// at +8, the radius the halfword at +0xE): with bone -1 (the halfword at
    /// +0x12) the center is scaled; with a bone, the center is transformed by
    /// the bone's matrix (if the draw has bone matrices) and the stack's top.
    #[doc(alias = "func_800DDDC4")]
    pub fn sphere_cull_local(&mut self, node: ModelAddress) {
        let bone = i32::from(self.env.read_i16(node.offset(sphere::BONE)));
        if bone == -1 {
            self.sphere_cull(node, GeometryTable::Scaled);
        } else {
            let radius = self.sphere_radius(node);
            let source = self.halfword_vec3_at(node.offset(sphere::CENTER));
            let center = self.place_on_bone(bone, &source);
            self.sphere_child(node, &center, radius);
        }
    }

    /// A sphere node with its center scaled.
    #[doc(alias = "func_800DDF14")]
    pub fn sphere_cull_scaled(&mut self, node: ModelAddress) {
        self.sphere_cull(node, GeometryTable::Scaled);
    }

    /// A sphere node with its center scaled and moved.
    #[doc(alias = "func_800DDFA0")]
    pub fn sphere_cull_scaled_and_moved(&mut self, node: ModelAddress) {
        self.sphere_cull(node, GeometryTable::ScaledAndMoved);
    }

    // ---- zones ----

    /// A zone node: runs the child (the halfword offset at +8) if the zones
    /// the node lists (the count at +0xA, the zone numbers from +0xD) are all
    /// outside and bit 0 of the byte at +0xB is set, or any is inside and
    /// bit 1 is set. If the draw has a zone state, the zone at +0xC (if not
    /// 0) is marked active first.
    #[doc(alias = "func_800DE03C")]
    pub fn zone_node(&mut self, node: ModelAddress) {
        let count = self.env.read_u8(node.offset(zone::COUNT));
        let inside = self.env.any_zone_inside(
            self.settings.context.zone_block,
            node.offset(zone::ZONES),
            count,
        );
        let flags = self.env.read_u8(node.offset(zone::FLAGS));
        if (!inside && flags & zone::WHEN_OUTSIDE != 0)
            || (inside && flags & zone::WHEN_INSIDE != 0)
        {
            if let Some(state) = self.settings.zone_state {
                let marked = self.env.read_u8(node.offset(zone::MARK));
                if marked != 0 {
                    self.env.mark_zone_active(state.get(), marked);
                }
            }
            let offset = i32::from(self.env.read_i16(node.offset(zone::CHILD)));
            self.walk(node.offset(offset));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::settings::DrawSettings;
    use std::collections::BTreeMap;

    /// A model memory of words, at addresses that are keys.
    #[derive(Default)]
    struct TestEnv {
        bytes: BTreeMap<u32, u8>,
        visible: bool,
        stored: Vec<(i32, Vec3)>,
        marked: Vec<(i32, u8)>,
        events: Vec<String>,
    }

    impl TestEnv {
        fn put(&mut self, address: u32, bytes: &[u8]) {
            for (i, byte) in bytes.iter().enumerate() {
                self.bytes.insert(address + i as u32, *byte);
            }
        }

        fn word(&mut self, address: u32, value: i32) {
            self.put(address, &value.to_be_bytes());
        }

        fn half(&mut self, address: u32, value: i16) {
            self.put(address, &value.to_be_bytes());
        }

        fn at(&self, address: ModelAddress, size: u32) -> u32 {
            (0..size).fold(0, |acc, i| {
                (acc << 8) | u32::from(*self.bytes.get(&(address.0 + i)).unwrap_or(&0))
            })
        }
    }

    impl ModelMemory for TestEnv {
        fn read_i8(&self, address: ModelAddress) -> i8 {
            self.at(address, 1) as u8 as i8
        }
        fn read_u8(&self, address: ModelAddress) -> u8 {
            self.at(address, 1) as u8
        }
        fn read_i16(&self, address: ModelAddress) -> i16 {
            self.at(address, 2) as u16 as i16
        }
        fn read_i32(&self, address: ModelAddress) -> i32 {
            self.at(address, 4) as i32
        }
        fn read_f32(&self, address: ModelAddress) -> f32 {
            f32::from_bits(self.at(address, 4))
        }
    }

    impl GeometryEnvironment for TestEnv {
        fn bone_matrix(&mut self, _bones: BoneMatricesHandle, _bone: i32) -> Mat4 {
            Mat4::default()
        }
        fn store_model_point(&mut self, _buffer: ModelPointsHandle, index: i32, point: &Vec3) {
            self.stored.push((index, *point));
        }
        fn sphere_is_visible(&mut self, _center: &Vec3, _radius: f32) -> bool {
            self.visible
        }
        fn box_is_visible(&mut self, _min: &Vec3, _max: &Vec3) -> bool {
            self.visible
        }
        fn any_zone_inside(
            &mut self,
            _zones: Option<ModelAddress>,
            _ids: ModelAddress,
            _count: u8,
        ) -> bool {
            self.visible
        }
        fn mark_zone_active(&mut self, zone_state: i32, zone: u8) {
            self.marked.push((zone_state, zone));
        }
        fn transform_vertex_normals(
            &mut self,
            _stack: &mut MatrixStack,
            matrix: StackMatrix,
            offset: &mut i32,
            count: i16,
        ) {
            self.events
                .push(format!("normals {matrix:?} {} {count}", *offset));
            *offset += i32::from(count);
        }
        fn run_render_callback(
            &mut self,
            hook: DrawHook,
            _stack: &mut MatrixStack,
            matrix: StackMatrix,
            value: &mut i32,
            argument: i16,
        ) {
            self.events.push(format!(
                "render {} {matrix:?} {} {argument}",
                hook.word(),
                *value
            ));
        }
    }

    #[derive(Default)]
    struct TestPool {
        written: u32,
    }

    impl MatrixPool for TestPool {
        fn write_orthographic(
            &mut self,
            _left: f32,
            _right: f32,
            _bottom: f32,
            _top: f32,
            _near: f32,
            _far: f32,
            _scale: f32,
        ) -> MatrixSlot {
            unreachable!()
        }
        fn write_identity(&mut self) -> MatrixSlot {
            unreachable!()
        }
        fn write_stack_top(&mut self, _stack: &MatrixStack) -> MatrixSlot {
            self.written += 1;
            MatrixSlot((self.written - 1) * 64)
        }
        fn stack_top_exceeds_fixed_point(&mut self, _stack: &MatrixStack) -> bool {
            unreachable!()
        }
    }

    fn run(
        env: &mut TestEnv,
        settings: &mut DrawSettings,
        f: impl FnOnce(&mut NodeWalker<TestEnv, TestPool>),
    ) -> DisplayList {
        let view = GeometryView::default();
        let mut stack = MatrixStack::new();
        let mut list = DisplayList::new();
        let mut pool = TestPool::default();
        f(&mut NodeWalker {
            settings,
            view: &view,
            stack: &mut stack,
            list: &mut list,
            pool: &mut pool,
            env,
        });
        list
    }

    fn settings() -> DrawSettings {
        let mut settings = DrawSettings::default();
        settings.context.gfx_block = Some(ModelAddress(0x1000));
        settings.context.scale = 1.0;
        settings
    }

    fn run_with_view(
        env: &mut TestEnv,
        settings: &mut DrawSettings,
        view: &GeometryView,
        f: impl FnOnce(&mut NodeWalker<TestEnv, TestPool>),
    ) -> (DisplayList, MatrixStack) {
        let mut stack = MatrixStack::new();
        let mut list = DisplayList::new();
        let mut pool = TestPool::default();
        f(&mut NodeWalker {
            settings,
            view,
            stack: &mut stack,
            list: &mut list,
            pool: &mut pool,
            env,
        });
        (list, stack)
    }

    fn view_with_callback() -> GeometryView {
        GeometryView {
            render_callback: DrawHook::from_word(7),
            ..GeometryView::default()
        }
    }

    #[test]
    fn a_call_with_callbacks_runs_the_lighting_pass_before_the_render_callback() {
        let mut env = TestEnv::default();
        // Command 17: list 2, value 3, argument 4, flags 1.
        env.word(0x100, 17);
        env.half(0x108, 2);
        env.half(0x10A, 3);
        env.half(0x10C, 4);
        env.half(0x10E, 1);
        let mut settings = settings();
        let view = view_with_callback();
        let (list, _) = run_with_view(&mut env, &mut settings, &view, |w| {
            w.walk(ModelAddress(0x100));
        });
        // The lighting pass works on a copy of the value: the render callback gets 3.
        assert_eq!(env.events, ["normals Top 3 4", "render 7 Top 3 4"]);
        assert_eq!(list.len(), 1);
    }

    #[test]
    fn the_bone_callbacks_run_once_per_bone_with_the_value_they_share() {
        let mut env = TestEnv::default();
        // Command 21: two bones (1 with argument 5, 2 with argument 6), value 9.
        env.word(0x100, 21);
        env.half(0x108, 2);
        env.half(0x10A, 9);
        env.half(0x10C, 1);
        env.half(0x10E, 5);
        env.half(0x110, 2);
        env.half(0x112, 6);
        let mut settings = settings();
        settings.context.bone_matrices = Some(BoneMatricesHandle(1));
        let view = view_with_callback();
        let (list, stack) = run_with_view(&mut env, &mut settings, &view, |w| {
            w.walk(ModelAddress(0x100));
        });
        assert_eq!(env.events, ["render 7 Top 9 5", "render 7 Top 9 6"]);
        assert!(list.is_empty());
        assert_eq!(stack.top_index(), 0);
        // Without the callback the node does nothing.
        env.events.clear();
        run(&mut env, &mut settings, |w| w.walk(ModelAddress(0x100)));
        assert!(env.events.is_empty());
    }

    #[test]
    fn the_matrix_callbacks_pass_the_top_matrix_and_the_one_below() {
        let mut env = TestEnv::default();
        // Command 23: value 8, arguments 3 (top) and 4 (previous), flags 1.
        env.word(0x100, 23);
        env.half(0x108, 8);
        env.half(0x10A, 3);
        env.half(0x10C, 4);
        env.half(0x10E, 1);
        let mut settings = settings();
        let view = view_with_callback();
        run_with_view(&mut env, &mut settings, &view, |w| {
            w.walk(ModelAddress(0x100));
        });
        assert_eq!(
            env.events,
            [
                "normals Top 8 3",
                "normals Previous 11 4",
                "render 7 Top 8 3",
                "render 7 Previous 8 4",
            ]
        );
    }

    #[test]
    fn several_lists_with_callbacks_load_the_matrix_before_each_but_the_first() {
        let mut env = TestEnv::default();
        // Command 18: lists 1 and 2, the top argument of both 5, flags 0.
        env.word(0x100, 18);
        env.half(0x108, 1);
        env.half(0x10A, 2);
        env.half(0x120, 5);
        env.half(0x122, 5);
        let mut settings = settings();
        let view = view_with_callback();
        let (list, _) = run_with_view(&mut env, &mut settings, &view, |w| {
            w.walk(ModelAddress(0x100));
        });
        assert_eq!(env.events, ["render 7 Top 0 5", "render 7 Top 0 5"]);
        assert_eq!(list.len(), 3);
        assert!(matches!(list.commands()[1], Command::Matrix { .. }));
    }

    #[test]
    fn a_chain_runs_until_the_offset_is_zero() {
        let mut env = TestEnv::default();
        // Two nodes calling display lists 2 and 3 (the commands 3), 16 bytes apart.
        env.word(0x100, 3);
        env.word(0x104, 16);
        env.half(0x108, 2);
        env.word(0x110, 3);
        env.word(0x114, 0);
        env.half(0x118, 3);
        let mut settings = settings();
        let list = run(&mut env, &mut settings, |w| w.walk(ModelAddress(0x100)));
        assert_eq!(
            list.commands(),
            &[
                Command::CallList(Address::ModelData {
                    word: 0x1000 + 8 + 16
                }),
                Command::CallList(Address::ModelData {
                    word: 0x1000 + 8 + 24
                }),
            ]
        );
    }

    #[test]
    #[should_panic(expected = "not in the table")]
    fn a_command_beyond_the_table_panics() {
        let mut env = TestEnv::default();
        env.word(0x100, 25);
        let mut settings = settings();
        run(&mut env, &mut settings, |w| w.walk(ModelAddress(0x100)));
    }

    #[test]
    fn a_select_node_runs_the_chosen_children() {
        let mut env = TestEnv::default();
        // Select node: two children at +0x20 and +0x30, selector 1.
        env.word(0x100, 12);
        env.half(0x108, 2);
        env.half(0x10A, 1);
        env.word(0x10C, 0x20);
        env.word(0x110, 0x30);
        for (child, list) in [(0x120, 5), (0x130, 6)] {
            env.word(child, 3);
            env.half(child + 8, list);
        }
        let mut settings = settings();
        settings.part_selectors[1] = 2;
        let list = run(&mut env, &mut settings, |w| w.walk(ModelAddress(0x100)));
        assert_eq!(
            list.commands(),
            &[Command::CallList(Address::ModelData {
                word: 0x1000 + 8 + 48
            })]
        );
        // A negative selector is a mask of children, lowest bit first.
        settings.part_selectors[1] = -3;
        let list = run(&mut env, &mut settings, |w| w.walk(ModelAddress(0x100)));
        assert_eq!(list.len(), 2);
    }

    #[test]
    fn a_level_selector_counts_the_nodes_it_passes() {
        let mut env = TestEnv::default();
        env.word(0x100, 8);
        env.word(0x11C, 0x20);
        env.word(0x120, 3);
        env.half(0x128, 1);
        let mut settings = settings();
        settings.set_lod_level(2);
        let list = run(&mut env, &mut settings, |w| w.walk(ModelAddress(0x100)));
        assert!(list.is_empty());
        assert_eq!(settings.lod_selector.seen, 1);
        let list = run(&mut env, &mut settings, |w| w.walk(ModelAddress(0x100)));
        assert_eq!(list.len(), 1);
        assert_eq!(settings.lod_selector.seen, 2);
    }

    #[test]
    fn a_zone_node_marks_its_zone_when_it_runs_the_child() {
        let mut env = TestEnv::default();
        env.word(0x100, 15);
        env.half(0x108, 0x20);
        env.put(0x10A, &[1, 3, 7]);
        env.word(0x120, 3);
        env.half(0x128, 1);
        env.visible = true;
        let mut settings = settings();
        settings.set_zone_state(0x77);
        let list = run(&mut env, &mut settings, |w| w.walk(ModelAddress(0x100)));
        assert_eq!(list.len(), 1);
        assert_eq!(env.marked, vec![(0x77, 7)]);
    }
}
