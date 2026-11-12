//! The buffers of a frame: the display list, the matrices and the vertices
//! the game writes while it draws, in two sets that take turns.
//!
//! Ported from the last part of `core1/1E31B40.c` (decomp `dd255b2`): the
//! six functions of that file the mapping gives to this module, and
//! `func_800A7180` of `core2/1E80A70.c`, which hands out the buffers in
//! use. The rest of `core1/1E31B40.c` is the depth image and the messages
//! to the scheduler (`bt_platform`).
//!
//! # What the original does
//!
//! The game builds a frame in three buffers: the display list, a buffer of
//! fixed-point matrices and a buffer of vertices that commands of the list
//! point to. The RSP works through them while the game already builds the
//! next frame, so there are two sets, and every frame takes the other one
//! (`func_8001A4B8`). The frame driver keeps three cursors into the set in
//! use (`D_80127658`, which `func_800A7180` returns) and puts them back to
//! the buffers' starts with every swap.
//!
//! The buffers are blocks of the heap of fixed sizes, allocated once. A
//! map can ask for a larger display list and, depending on the number of
//! players, larger matrix buffers (`func_8001A578`); while those exist they
//! take the place of the standard ones. The vertex buffer has one size.
//!
//! | Original | Rust |
//! |---|---|
//! | `func_8001A324` | [`FrameArenas::free`] |
//! | `func_8001A3A0` | [`FrameArenas::start`], with [`FrameArenas::allocate`] |
//! | `func_8001A4B8` | [`FrameArenas::swap`] |
//! | `func_8001A570` | empty in the original; nothing to port |
//! | `func_8001A578` | [`FrameArenas::allocate_map_buffers`] |
//! | `func_8001A63C` | [`FrameArenas::free_map_buffers`] |
//! | `func_800A7180` (`core2/1E80A70.c`) | [`FrameArenas::current`] |
//!
//! | Original global | Rust |
//! |---|---|
//! | `D_8007BCD0`, `D_8007BCD4` (display lists), `D_8007BCD8`, `D_8007BCDC` (matrices), `D_8007BCE0`, `D_8007BCE4` (vertices) | [`FrameArenas::standard`] |
//! | `D_8007BCE8`, `D_8007BCEC` | [`FrameArenas::map_display_lists`] |
//! | `D_8007BCF0`, `D_8007BCF4` | [`FrameArenas::map_matrices`] |
//! | `D_8007BEDA` | [`FrameArenas::current_set`] |
//! | `D_80127658` (three cursors, of `core2/1E80A70.c`) | the fill of the buffers of [`FrameArenas::current`] |
//!
//! Nothing is deferred.
//!
//! # Equivalence decisions
//!
//! - **Ownership.** The heap blocks are owned values (D-20): a
//!   [`DisplayList`] and two [`Arena`]s per set. Allocating creates them,
//!   freeing drops them. The vertex buffer holds the 16-byte vertices of
//!   the model assets ([`N64Vertex`]).
//! - **Capacities** (R-4.11). The original's sizes are kept as named
//!   constants, in elements instead of bytes, and every buffer has its
//!   capacity. The original checks nothing: a frame that writes more than
//!   its buffers hold overwrites the heap behind them. The port panics at
//!   the first element that does not fit ([`DisplayList::push`],
//!   [`Arena::push`]); the limit is not raised.
//! - **The cursors.** A buffer knows how much of it is written, so the
//!   three cursors of `D_80127658` are no state of their own. A swap, after
//!   which the original stores the buffers' starts into the cursors,
//!   empties the buffers it hands out.
//! - **A swap without buffers.** Before the allocation the original hands
//!   out NULL pointers, and the game would stop at the first command it
//!   writes. The port panics in the swap. The main loop allocates before
//!   the first frame.
//! - **The set in use** is 0 or 1 (`D_8007BEDA`): the allocation sets 0,
//!   and a swap takes one minus it.
//! - **`func_8001A324`** clears the first of the six pointers only and
//!   tests only that one; the port has the six buffers or none.
//! - **`func_8001A578`** asks the game whether its mode is 3
//!   (`func_800D3948`, `bt_game::session`) before anything else and does
//!   nothing otherwise; the port takes the answer as an argument. It
//!   multiplies the sizes in 32 bits; the port does not wrap, since a size
//!   that wraps is none the heap could serve (the callers pass 0 to 4
//!   players). It also allocates over buffers that exist, which the
//!   original then loses and the port drops.
//! - **`func_8001A3A0`** is declared to return an `int` and returns
//!   nothing.
//!
//! # Functions without a caller
//!
//! [`FrameArenas::free`] (`func_8001A324`).

use bt_assets::model::N64Vertex;

use super::display_list::DisplayList;
use super::matrix::FixedPointMatrix;
use super::screen::Screen;
use super::split_screen::ViewEnvironment;

/// The commands of the microcode a standard display list holds (30400
/// bytes).
pub const DISPLAY_LIST_CAPACITY: usize = 3800;
/// The matrices a standard matrix buffer holds (76800 bytes).
pub const MATRIX_CAPACITY: usize = 1200;
/// The vertices the vertex buffer holds (6880 bytes).
pub const VERTEX_CAPACITY: usize = 430;
/// The commands a map's display list holds when the map has no scale.
pub const MAP_DISPLAY_LIST_CAPACITY: usize = 5000;
/// The commands a map's display list holds per unit of its scale.
pub const MAP_DISPLAY_LIST_CAPACITY_PER_UNIT: usize = 0xE00;
/// The matrices a map's matrix buffer holds per unit of its scale.
pub const MAP_MATRIX_CAPACITY_PER_UNIT: usize = 0x1DB;

/// A buffer of the frame with a fixed capacity: elements are appended and
/// the whole buffer is emptied for the next frame.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Arena<T> {
    items: Vec<T>,
    capacity: usize,
}

impl<T> Arena<T> {
    /// An empty buffer with room for `capacity` elements.
    pub const fn with_capacity(capacity: usize) -> Arena<T> {
        Arena {
            items: Vec::new(),
            capacity,
        }
    }

    /// Appends an element and returns its index, which is its place in the
    /// original's buffer in elements.
    ///
    /// # Panics
    ///
    /// If the buffer is full. The original writes past its buffer there.
    pub fn push(&mut self, item: T) -> usize {
        assert!(
            self.items.len() < self.capacity,
            "the frame buffer is full ({} elements)",
            self.capacity
        );
        self.items.push(item);
        self.items.len() - 1
    }

    /// Empties the buffer. The capacity stays.
    pub fn clear(&mut self) {
        self.items.clear();
    }

    /// The elements, first written first.
    pub fn items(&self) -> &[T] {
        &self.items
    }

    /// The number of elements.
    pub fn len(&self) -> usize {
        self.items.len()
    }

    /// Whether the buffer has no element.
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    /// The room in elements.
    pub const fn capacity(&self) -> usize {
        self.capacity
    }
}

/// One set of the standard buffers.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FrameBufferSet {
    /// The display list.
    pub display_list: DisplayList,
    /// The matrices.
    pub matrices: Arena<FixedPointMatrix>,
    /// The vertices (libultra's `Vtx`, the type of the model assets'
    /// vertex lists). No function of this module writes one.
    pub vertices: Arena<N64Vertex>,
}

impl FrameBufferSet {
    /// An empty set of the standard sizes.
    pub const fn new() -> FrameBufferSet {
        FrameBufferSet {
            display_list: DisplayList::with_capacity(DISPLAY_LIST_CAPACITY),
            matrices: Arena::with_capacity(MATRIX_CAPACITY),
            vertices: Arena::with_capacity(VERTEX_CAPACITY),
        }
    }
}

impl Default for FrameBufferSet {
    fn default() -> FrameBufferSet {
        FrameBufferSet::new()
    }
}

/// The three buffers a frame is built in.
#[derive(Debug, PartialEq, Eq)]
pub struct FrameBuffers<'a> {
    /// The display list.
    pub display_list: &'a mut DisplayList,
    /// The matrices that commands of the list point to.
    pub matrices: &'a mut Arena<FixedPointMatrix>,
    /// The vertices that commands of the list point to.
    pub vertices: &'a mut Arena<N64Vertex>,
}

/// Which of the two sets of standard buffers the frame uses
/// (`D_8007BEDA`, an `s16` that is 0 or 1).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum FrameSet {
    /// Set 0.
    #[default]
    First,
    /// Set 1.
    Second,
}

impl FrameSet {
    /// The set of the original's index 0 or 1.
    pub const fn from_index(index: usize) -> Option<FrameSet> {
        match index {
            0 => Some(FrameSet::First),
            1 => Some(FrameSet::Second),
            _ => None,
        }
    }

    /// The original's index.
    pub const fn index(self) -> usize {
        match self {
            FrameSet::First => 0,
            FrameSet::Second => 1,
        }
    }

    /// The other set: the original's `1 - set`.
    pub const fn other(self) -> FrameSet {
        match self {
            FrameSet::First => FrameSet::Second,
            FrameSet::Second => FrameSet::First,
        }
    }
}

/// The buffers of the frames (catalogue entry `FrameArenas`): two sets that
/// take turns, and a map's larger display lists and matrix buffers while
/// they exist. It starts without buffers, as the original's memory does.
#[doc(alias = "D_8007BCD0")]
#[doc(alias = "D_8007BCE8")]
#[doc(alias = "D_8007BCF0")]
#[doc(alias = "D_8007BEDA")]
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FrameArenas {
    /// The two sets of standard buffers, once allocated.
    pub standard: Option<[FrameBufferSet; 2]>,
    /// The two larger display lists of a map, which replace the standard
    /// ones while they exist.
    pub map_display_lists: Option<[DisplayList; 2]>,
    /// The two larger matrix buffers of a map, which replace the standard
    /// ones while they exist.
    pub map_matrices: Option<[Arena<FixedPointMatrix>; 2]>,
    /// The set in use.
    pub current_set: FrameSet,
}

impl FrameArenas {
    /// No buffers, and set 0 in use.
    pub const fn new() -> FrameArenas {
        FrameArenas {
            standard: None,
            map_display_lists: None,
            map_matrices: None,
            current_set: FrameSet::First,
        }
    }

    /// Frees the standard buffers, if they exist, and the map's.
    ///
    /// No caller in the game (decomp `dd255b2`).
    #[doc(alias = "func_8001A324")]
    pub fn free(&mut self) {
        self.standard = None;
        self.free_map_buffers();
    }

    /// Allocates the two sets of standard buffers, unless they exist, and
    /// makes set 0 the one in use: the part of `func_8001A3A0` that
    /// concerns the buffers. (`func_8001A570`, which the original calls
    /// after the allocation, is empty.)
    #[doc(alias = "func_8001A570")]
    pub fn allocate(&mut self) {
        if self.standard.is_none() {
            self.standard = Some([FrameBufferSet::new(), FrameBufferSet::new()]);
        }
        self.current_set = FrameSet::First;
    }

    /// Allocates the standard buffers, unless they exist, makes set 0 the
    /// one in use, and makes the frame buffer in its full size the render
    /// target of `screen`.
    #[doc(alias = "func_8001A3A0")]
    pub fn start(&mut self, screen: &mut Screen, env: &mut impl ViewEnvironment) {
        self.allocate();
        screen.reset_render_target(env);
    }

    /// Starts a frame: takes the other set, empties its buffers and hands
    /// them out. A map's display list or matrix buffer takes the place of
    /// the standard one.
    ///
    /// # Panics
    ///
    /// If the standard buffers are not allocated. The original hands out
    /// NULL pointers there.
    #[doc(alias = "func_8001A4B8")]
    pub fn swap(&mut self) -> FrameBuffers<'_> {
        self.current_set = self.current_set.other();
        let buffers = self.current();
        buffers.display_list.clear();
        buffers.matrices.clear();
        buffers.vertices.clear();
        buffers
    }

    /// The buffers of the frame that is being built, with what was written
    /// so far.
    ///
    /// # Panics
    ///
    /// If the standard buffers are not allocated.
    #[doc(alias = "func_800A7180")]
    pub fn current(&mut self) -> FrameBuffers<'_> {
        let set = self.current_set.index();
        let standard = &mut self
            .standard
            .as_mut()
            .expect("the frame buffers are not allocated")[set];
        let display_list = match &mut self.map_display_lists {
            Some(lists) => &mut lists[set],
            None => &mut standard.display_list,
        };
        let matrices = match &mut self.map_matrices {
            Some(matrices) => &mut matrices[set],
            None => &mut standard.matrices,
        };
        FrameBuffers {
            display_list,
            matrices,
            vertices: &mut standard.vertices,
        }
    }

    /// Allocates a map's larger buffers, if `enlarge` says so (the game
    /// passes whether its mode is 3): two display lists of
    /// [`MAP_DISPLAY_LIST_CAPACITY`] commands for a scale of 0; for another
    /// scale two display lists and two matrix buffers of that many times
    /// the capacities per unit. Buffers that exist are replaced.
    #[doc(alias = "func_8001A578")]
    pub fn allocate_map_buffers(&mut self, enlarge: bool, scale: u32) {
        if !enlarge {
            return;
        }
        let scale = scale as usize;
        let (commands, matrices) = if scale != 0 {
            (
                scale * MAP_DISPLAY_LIST_CAPACITY_PER_UNIT,
                scale * MAP_MATRIX_CAPACITY_PER_UNIT,
            )
        } else {
            (MAP_DISPLAY_LIST_CAPACITY, 0)
        };
        // The original tests the count of commands against 0 too, which
        // only its 32-bit wrap of the product could make true; here the
        // count is never 0.
        self.map_display_lists = Some([
            DisplayList::with_capacity(commands),
            DisplayList::with_capacity(commands),
        ]);
        if matrices != 0 {
            self.map_matrices = Some([
                Arena::with_capacity(matrices),
                Arena::with_capacity(matrices),
            ]);
        }
    }

    /// Frees a map's larger buffers, if they exist; the standard ones are
    /// in use again.
    #[doc(alias = "func_8001A63C")]
    pub fn free_map_buffers(&mut self) {
        self.map_display_lists = None;
        self.map_matrices = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gfx::display_list::Command;

    fn allocated() -> FrameArenas {
        let mut arenas = FrameArenas::new();
        arenas.allocate();
        arenas
    }

    #[test]
    fn the_standard_buffers_have_the_sizes_of_the_original() {
        let mut arenas = allocated();
        let buffers = arenas.swap();
        // 30400, 76800 and 6880 bytes of 8, 64 and 16 bytes per element.
        assert_eq!(buffers.display_list.capacity(), Some(30400 / 8));
        assert_eq!(buffers.matrices.capacity(), 0x12C00 / 64);
        assert_eq!(buffers.vertices.capacity(), 6880 / 16);
    }

    #[test]
    fn a_swap_takes_the_other_set_and_empties_it() {
        let mut arenas = allocated();
        assert_eq!(arenas.current_set, FrameSet::First);
        let first = arenas.swap();
        first.display_list.push(Command::PipeSync);
        assert_eq!(first.matrices.push(FixedPointMatrix::default()), 0);
        assert_eq!(first.matrices.push(FixedPointMatrix::default()), 1);
        first.vertices.push(N64Vertex {
            position: [0; 3],
            flags: 0,
            texture: [0; 2],
            color: [0; 4],
        });
        assert_eq!(arenas.current_set, FrameSet::Second);
        // The frame goes on in the same buffers.
        assert_eq!(arenas.current().display_list.len(), 1);
        let second = arenas.swap();
        assert!(second.display_list.is_empty());
        assert_eq!(arenas.current_set, FrameSet::First);
        // The first set still holds its frame for the RSP.
        let sets = arenas.standard.as_ref().unwrap();
        assert_eq!(sets[1].display_list.len(), 1);
        assert_eq!(sets[1].matrices.len(), 2);
        assert_eq!(sets[1].vertices.len(), 1);
        // The swap after that empties it.
        let third = arenas.swap();
        assert!(third.display_list.is_empty());
        assert!(third.matrices.is_empty());
        assert!(third.vertices.is_empty());
    }

    #[test]
    fn allocating_again_keeps_the_buffers_and_goes_back_to_set_0() {
        let mut arenas = allocated();
        arenas.swap().display_list.push(Command::PipeSync);
        arenas.allocate();
        assert_eq!(arenas.current_set, FrameSet::First);
        assert_eq!(arenas.standard.as_ref().unwrap()[1].display_list.len(), 1);
    }

    #[test]
    fn a_map_without_a_scale_gets_larger_display_lists_only() {
        let mut arenas = allocated();
        arenas.allocate_map_buffers(false, 2);
        assert_eq!(arenas.map_display_lists, None);
        arenas.allocate_map_buffers(true, 0);
        assert_eq!(arenas.map_matrices, None);
        let buffers = arenas.swap();
        assert_eq!(buffers.display_list.capacity(), Some(5000));
        assert_eq!(buffers.matrices.capacity(), MATRIX_CAPACITY);
        assert_eq!(buffers.vertices.capacity(), VERTEX_CAPACITY);
    }

    #[test]
    fn a_map_with_a_scale_gets_both_and_gives_them_back() {
        let mut arenas = allocated();
        arenas.allocate_map_buffers(true, 3);
        let buffers = arenas.swap();
        assert_eq!(buffers.display_list.capacity(), Some(3 * 0xE00));
        assert_eq!(buffers.matrices.capacity(), 3 * 0x1DB);
        buffers.display_list.push(Command::PipeSync);
        // The standard list of the set is untouched.
        assert!(arenas.standard.as_ref().unwrap()[1].display_list.is_empty());
        arenas.free_map_buffers();
        assert_eq!(arenas.map_display_lists, None);
        assert_eq!(arenas.map_matrices, None);
        assert_eq!(
            arenas.swap().display_list.capacity(),
            Some(DISPLAY_LIST_CAPACITY)
        );
        arenas.free();
        assert_eq!(arenas.standard, None);
    }

    #[test]
    #[should_panic(expected = "the frame buffers are not allocated")]
    fn a_swap_without_buffers_stops() {
        let _ = FrameArenas::new().swap();
    }

    #[test]
    #[should_panic(expected = "the frame buffer is full")]
    fn a_full_buffer_takes_no_element() {
        let mut arena = Arena::with_capacity(1);
        arena.push(1);
        arena.push(2);
    }
}
