//! The two prop arrays (`D_80132DB0`, `D_80132DB4`): wave 4a, group 2
//! (`props.md` T30). **Step K0-D declares [`CubeProps`]**; **step K0-g2 adds
//! the reading of a node prop ([`CubeProps::node`]) and `func_800E9E88`
//! ([`CubeProps::in_range`])**; **step K1 gives it the alias of `func_800E9EB4`,
//! the end of the same range**; **the rest, part A (`props_core_a`), adds**
//! the set-up and tear-down of the arrays ([`CubeProps::init`],
//! [`CubeProps::free`]: `func_800E9728`, `func_800E9774`), the typed access
//! (F70), the pushes ([`CubeProps::push_prop`], [`CubeProps::push_plain_prop`],
//! [`CubeProps::push_marker_prop`], [`CubeProps::push_node`], [`CubeProps::push_default_node`]:
//! `func_800E9804`, `func_800E98C0`, `func_800E99E0`, `func_800E9898`,
//! `func_800E9A24`), the removal of a prop ([`CubeProps::take_prop`],
//! `func_800E9AC0`) and the re-pointing of the markers
//! ([`CubeProps::repoint_markers`], `func_800E9CF4`, which the pushes and the
//! removal call; the second part's own entry for it is a comparison against
//! the original, the function is here because the unit's callers need it),
//! and the cube-level functions that reach a cube's ranges through
//! [`SpatialWorld`] ([`new_marker_prop`], [`new_plain_prop`], [`new_node`],
//! [`remove_prop`], [`remove_node`]). **The rest, part B (`props_core_b`), adds**
//! the second half of `core2/1EC2FD0.c`: the node at an index of a cube
//! ([`CubeProps::node_at`], `func_800E9BF4`), the cube's node props
//! ([`CubeProps::nodes_in_range`], `func_800E9D68` and `func_800E9D90`: the
//! begin and the end of the range are one iterator), the counts
//! ([`node_count`], [`prop_count`], [`plain_node_count`]: `func_800E9DC4`,
//! `func_800E9DCC`, `func_800E9DD4`), the release of a cube's props
//! ([`free_cube_props`], `func_800E9C44`), the clearing of a cube
//! ([`reset_cube`], `func_800E9E4C`) and the removal of a node by its
//! placement number ([`remove_node_by_placement`], `func_800E9EE8`).
//!
//! - **\[E\]** `func_800E9DF8` (the defragmentation of both arrays, and the
//!   re-pointing of the cubes when the cube props moved) has no port: the
//!   heap's defragmentation is not observable by the port (PORTING_GUIDE
//!   6.6, D-20), and the re-pointing falls under X10. No other function of the
//!   original reads the raw storage, so nothing can tell the difference.
//! - **\[E\]** `func_800E9E4C` takes a second parameter that it does not read;
//!   the port has none.
//! - **\[E\]** `func_800E9E4C` clears the two ranges (`func_800B4290`, the
//!   prop range first) and does not free their elements; it is the cube's
//!   reset when the whole arrays are gone, `func_800E9C44` the one that frees.
//!
//! - **X10 (D-20).** The original compares the array's address before and
//!   after an insertion or a removal; if the heap moved the block it
//!   rewrites the back-pointers of every cube's markers (`func_800BE4C4`).
//!   A reference that is an element index does not change when the storage
//!   moves, so the port has no counterpart to that branch. It keeps the
//!   other: when the range's start moved (an insertion) or did not move up
//!   by exactly one (a removal), the markers of the cube's props are
//!   re-pointed. **\[A\]** Before the call every marker prop's marker points
//!   back at it; then both branches of the original leave the same
//!   references as the port.
//! - **The pool's heap block.** [`RunPool`] grows and shrinks in place; the
//!   block the original frees and allocates is not a thing of the port (D-20),
//!   so what a shrinking cuts off ([`RunPool::remove_element`]'s result) is
//!   dropped.
//! - **\[E\]** The index of a prop in its range is the reference minus the
//!   range's start (the original divides the pointer difference by the element
//!   size).
//!
//! - **\[A\]** A cube's range with a first element (start not 0) holds at
//!   least one prop. The original's `func_800E9E88` gives the address of the
//!   range's first element whenever the start is not 0, and `func_800E9EB4`
//!   (the step K1's) the address behind its last; the port's iterator is
//!   empty for a count of 0. They differ only for a range that starts at an
//!   element and has none, which the pool's functions never leave: a removal
//!   of the last element and a free empty the handle.
//! - **\[E\]** The arrays are `Option<RunPool>`; the original reads the pool
//!   pointer without a test, so a range asked of an absent array is a read
//!   through NULL and the port panics.

use super::cube_prop::{CubeProp, CubePropRef};
use super::node::{NodeParameter, NodeProp, NodePropRef, NodeShape};
use super::tables::PropTables;
use crate::actors::framework::markers::Markers;
use crate::actors::framework::world::{
    ActorWorld, CubeRef, EngineWorld, Framework, PropChange, SpatialWorld,
};
use bt_core::collections::{RunHandle, RunPool};
use bt_core::math::float::truncate_to_i32;
use bt_core::math::rng::Rng;

/// The size of a node prop in the original's arrays.
pub const NODE_PROP_SIZE: i32 = 0x14;

/// The size of a cube prop in the original's arrays.
pub const CUBE_PROP_SIZE: i32 = 0xC;

/// The room both pools start with; they grow ([`RunPool`]).
pub const PROP_POOL_INITIAL: i32 = 10;

/// The radius a new node prop gets (its shape's bits 15 to 7).
const NEW_NODE_RADIUS: u16 = 50;

/// The range of a cube's props in one of the two arrays (T7; the cube
/// holds it, `world::spatial`'s `node_range` and `prop_range`).
pub type PropRange = RunHandle;

/// The two prop arrays and the tables of the prop overlays: a field of
/// `Framework` (`props`).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CubeProps {
    /// The array of node props (`D_80132DB0`); `None` before the set-up and
    /// after the tear-down (the original's NULL pointer).
    pub nodes: Option<RunPool>,
    /// The array of cube props (`D_80132DB4`); `None` as `nodes`.
    pub props: Option<RunPool>,
    /// The overlays' tables (ROM content).
    pub tables: PropTables,
}

impl CubeProps {
    /// The node prop at an element of the array of node props.
    ///
    /// # Panics
    ///
    /// If the array does not exist, or the reference names no element of it.
    pub fn node(&self, node: NodePropRef) -> NodeProp {
        let pool = self.nodes.as_ref().expect("the node prop array exists");
        let at = element_at(pool, i32::from(node.0), NODE_PROP_SIZE, "a node prop");
        let bytes = &pool.elements[at..at + NODE_PROP_SIZE as usize];
        NodeProp::from_bytes(bytes.try_into().expect("a node prop is 0x14 bytes"))
    }

    /// Makes the two arrays: ten elements each, the node props' of
    /// 0x14 bytes and the cube props' of 0xC (the pools' `new`).
    #[doc(alias = "func_800E9728")]
    pub fn init(&mut self) {
        self.nodes = Some(RunPool::new(NODE_PROP_SIZE, PROP_POOL_INITIAL));
        self.props = Some(RunPool::new(CUBE_PROP_SIZE, PROP_POOL_INITIAL));
    }

    /// Frees the two arrays, the node props' first, and leaves them absent
    /// (the original's NULL).
    ///
    /// # Panics
    ///
    /// If an array does not exist (the original frees through NULL).
    #[doc(alias = "func_800E9774")]
    pub fn free(&mut self) {
        self.nodes
            .take()
            .expect("the node prop array exists")
            .free();
        self.props
            .take()
            .expect("the cube prop array exists")
            .free();
    }

    /// The cube prop at an element of the array of cube props.
    ///
    /// # Panics
    ///
    /// If the array does not exist, or the reference names no element of it.
    pub fn prop(&self, prop: CubePropRef) -> CubeProp {
        let bytes = self.prop_bytes(prop);
        CubeProp::from_bytes(bytes.try_into().expect("a cube prop is 0xC bytes"))
    }

    /// Stores a cube prop into an element of the array.
    ///
    /// # Panics
    ///
    /// As [`prop`](Self::prop).
    pub fn set_prop(&mut self, prop: CubePropRef, value: &CubeProp) {
        self.prop_bytes_mut(prop).copy_from_slice(&value.to_bytes());
    }

    /// Changes a cube prop of the array in place.
    ///
    /// # Panics
    ///
    /// As [`prop`](Self::prop).
    pub fn update_prop(&mut self, prop: CubePropRef, change: impl FnOnce(&mut CubeProp)) {
        let mut value = self.prop(prop);
        change(&mut value);
        self.set_prop(prop, &value);
    }

    /// Stores a node prop into an element of the array of node props.
    ///
    /// # Panics
    ///
    /// As [`node`](Self::node).
    pub fn set_node(&mut self, node: NodePropRef, value: &NodeProp) {
        self.node_bytes_mut(node).copy_from_slice(&value.to_bytes());
    }

    /// Changes a node prop of the array in place.
    ///
    /// # Panics
    ///
    /// As [`node`](Self::node).
    pub fn update_node(&mut self, node: NodePropRef, change: impl FnOnce(&mut NodeProp)) {
        let mut value = self.node(node);
        change(&mut value);
        self.set_node(node, &value);
    }

    fn prop_bytes(&self, prop: CubePropRef) -> &[u8] {
        let pool = self.props.as_ref().expect("the cube prop array exists");
        let at = element_at(pool, i32::from(prop.0), CUBE_PROP_SIZE, "a cube prop");
        &pool.elements[at..at + CUBE_PROP_SIZE as usize]
    }

    fn prop_bytes_mut(&mut self, prop: CubePropRef) -> &mut [u8] {
        let pool = self.props.as_mut().expect("the cube prop array exists");
        let at = element_at(pool, i32::from(prop.0), CUBE_PROP_SIZE, "a cube prop");
        &mut pool.elements[at..at + CUBE_PROP_SIZE as usize]
    }

    fn node_bytes_mut(&mut self, node: NodePropRef) -> &mut [u8] {
        let pool = self.nodes.as_mut().expect("the node prop array exists");
        let at = element_at(pool, i32::from(node.0), NODE_PROP_SIZE, "a node prop");
        &mut pool.elements[at..at + NODE_PROP_SIZE as usize]
    }

    /// Pushes a new cube prop onto a cube's range and hands it out. The new
    /// prop's marker bit is cleared (the other bits are what the element
    /// held); if the range's start changed, the markers of the cube's props
    /// are re-pointed (see the module's X10).
    ///
    /// # Panics
    ///
    /// If the array of cube props does not exist.
    #[doc(alias = "func_800E9804")]
    pub fn push_prop(&mut self, markers: &mut Markers, range: &mut PropRange) -> CubePropRef {
        let old_start = range.start;
        let pool = self.props.as_mut().expect("the cube prop array exists");
        let index = pool.push_element(range);
        let prop = CubePropRef(u16::try_from(index).expect("an element index of the pool"));
        self.update_prop(prop, |p| p.flags.set_is_marker(false));
        if range.start != old_start {
            self.repoint_markers(markers, *range);
        }
        prop
    }

    /// Pushes a new cube prop for a model or a sprite: enabled, not solid,
    /// without a frame, a model bit or a mirror flag, and a random phase
    /// (the random float times 32, truncated: 0 to 31).
    #[doc(alias = "func_800E98C0")]
    pub fn push_plain_prop(
        &mut self,
        markers: &mut Markers,
        range: &mut PropRange,
        rng: &mut Rng,
    ) -> CubePropRef {
        let prop = self.push_prop(markers, range);
        let phase = truncate_to_i32(rng.next_unit() * 32.0);
        self.update_prop(prop, |p| {
            p.flags.reset_for_new(false);
            p.clear_sprite_mirror();
            p.flags.set_phase(phase as u32);
        });
        prop
    }

    /// Pushes a new cube prop for a marker: enabled, not solid, with the
    /// marker bit set. The caller fills the rest in.
    #[doc(alias = "func_800E99E0")]
    pub fn push_marker_prop(
        &mut self,
        markers: &mut Markers,
        range: &mut PropRange,
    ) -> CubePropRef {
        let prop = self.push_prop(markers, range);
        self.update_prop(prop, |p| p.flags.reset_for_new(true));
        prop
    }

    /// Pushes a new node prop onto a cube's node range and hands it out;
    /// the element is what the array held.
    ///
    /// # Panics
    ///
    /// If the array of node props does not exist.
    #[doc(alias = "func_800E9898")]
    pub fn push_node(&mut self, range: &mut PropRange) -> NodePropRef {
        let pool = self.nodes.as_mut().expect("the node prop array exists");
        let index = pool.push_element(range);
        NodePropRef(u16::try_from(index).expect("an element index of the pool"))
    }

    /// Pushes a new node prop with the defaults: a radius of 50 and kind 0
    /// (the shape), a cleared id, trigger, reserved byte and parameter, and
    /// the options of a new node ([`super::node::NodeLinks::reset_options`]); the position
    /// and the links' upper bits are what the element held.
    #[doc(alias = "func_800E9A24")]
    pub fn push_default_node(&mut self, range: &mut PropRange) -> NodePropRef {
        let node = self.push_node(range);
        self.update_node(node, |n| {
            n.reserved = 0;
            n.shape = NodeShape(NEW_NODE_RADIUS << 7);
            n.trigger = 0;
            n.id = 0;
            n.parameter = NodeParameter(0);
            n.links.reset_options();
        });
        node
    }

    /// Removes a prop from a cube's range and returns whether it was a
    /// model (its bit 1, read before the removal). The markers of the cube's
    /// props are re-pointed unless the range's start moved up by exactly
    /// one (see the module's X10).
    ///
    /// # Panics
    ///
    /// If the array of cube props does not exist.
    #[doc(alias = "func_800E9AC0")]
    pub fn take_prop(
        &mut self,
        markers: &mut Markers,
        range: &mut PropRange,
        prop: CubePropRef,
    ) -> bool {
        let was_model = self.prop(prop).flags.is_model();
        let index = i32::from(prop.0) - i32::from(range.start);
        let old_start = i32::from(range.start);
        let pool = self.props.as_mut().expect("the cube prop array exists");
        let _cut_off = pool.remove_element(range, index);
        if old_start + 1 != i32::from(range.start) {
            self.repoint_markers(markers, *range);
        }
        was_model
    }

    /// Frees the markers of a range's marker props, then gives the prop range
    /// and the node range back to their arrays and empties both handles (the
    /// body of `func_800E9C44`; the cube's count of plain nodes is the
    /// caller's). A range without a start has nothing to free.
    ///
    /// # Panics
    ///
    /// If an array does not exist, or a marker's prop names no marker.
    fn free_ranges(
        &mut self,
        markers: &mut Markers,
        props_range: &mut PropRange,
        nodes_range: &mut PropRange,
    ) {
        for prop in self.in_range(*props_range) {
            let value = self.prop(prop);
            if value.flags.is_marker() {
                let marker = value
                    .marker()
                    .expect("a marker's prop names its marker (the original frees it)");
                markers.release(marker);
            }
        }
        let props = self.props.as_mut().expect("the cube prop array exists");
        let _cut_off = props.free_handle(props_range);
        let nodes = self.nodes.as_mut().expect("the node prop array exists");
        let _cut_off = nodes.free_handle(nodes_range);
    }

    /// Writes each marker's prop again for the props of a range that are a
    /// marker's: the marker the prop names points back at the prop. Does
    /// nothing for a range without props.
    ///
    /// # Panics
    ///
    /// If a marker's prop names no marker (the original writes through a null
    /// pointer).
    #[doc(alias = "func_800E9CF4")]
    pub fn repoint_markers(&self, markers: &mut Markers, range: PropRange) {
        if range.count == 0 {
            return;
        }
        for prop in self.in_range(range) {
            let value = self.prop(prop);
            if value.flags.is_marker() {
                let marker = value
                    .marker()
                    .expect("a marker's prop names its marker (the original writes through it)");
                markers.get_mut(marker).prop = Some(prop);
            }
        }
    }

    /// The props of a cube's range, in ascending order: the elements from
    /// the range's start, as many as its count; none for the empty handle
    /// (start 0). The first is `func_800E9E88`'s result, and the iterator ends
    /// where `func_800E9EB4` points (the step K1's).
    ///
    /// # Panics
    ///
    /// If the array of cube props does not exist.
    #[doc(alias = "func_800E9E88")]
    #[doc(alias = "func_800E9EB4")]
    pub fn in_range(&self, range: PropRange) -> impl Iterator<Item = CubePropRef> + use<> {
        assert!(self.props.is_some(), "the cube prop array exists");
        let (start, count) = if range.start == 0 {
            (0, 0)
        } else {
            (i32::from(range.start), i32::from(range.count))
        };
        (0..count).map(move |k| CubePropRef((start + k) as u16))
    }

    /// The node props of a cube's range, in ascending order: the elements from
    /// the range's start, as many as its count; none for the empty handle
    /// (start 0). The first is `func_800E9D68`'s result (the array's pointer
    /// and the range's start), and the iterator ends where `func_800E9D90`
    /// points (the same address plus the count times the node's size).
    ///
    /// # Panics
    ///
    /// If the array of node props does not exist.
    #[doc(alias = "func_800E9D68")]
    #[doc(alias = "func_800E9D90")]
    pub fn nodes_in_range(&self, range: PropRange) -> impl Iterator<Item = NodePropRef> + use<> {
        assert!(self.nodes.is_some(), "the node prop array exists");
        let (start, count) = if range.start == 0 {
            (0, 0)
        } else {
            (i32::from(range.start), i32::from(range.count))
        };
        (0..count).map(move |k| NodePropRef((start + k) as u16))
    }

    /// The node prop at an index of a cube's range, or `None` for an index
    /// below 0 or from the range's count on.
    ///
    /// # Panics
    ///
    /// For an index inside the range, if the array of node props does not
    /// exist, or the range has a count but no start (the original then
    /// answers an address that is no node's; the pool's functions never leave
    /// such a range).
    #[doc(alias = "func_800E9BF4")]
    pub fn node_at(&self, range: PropRange, index: i32) -> Option<NodePropRef> {
        if index < 0 || index >= i32::from(range.count) {
            return None;
        }
        let pool = self.nodes.as_ref().expect("the node prop array exists");
        let first = pool
            .first_element(range)
            .expect("a cube's range with nodes has a start (the original answers a stray address)");
        Some(NodePropRef(
            u16::try_from(first + index).expect("an element index of the pool"),
        ))
    }
}

/// The byte offset of an element in a pool's storage.
///
/// # Panics
///
/// If the element lies outside the storage: a read or a write beside the
/// block (`what` names the kind of prop in the message).
fn element_at(pool: &RunPool, index: i32, size: i32, what: &str) -> usize {
    let outside = || -> ! { panic!("{what} reference names an element of the array") };
    let at = usize::try_from(pool.element_offset(index)).unwrap_or_else(|_| outside());
    if at + size as usize > pool.elements.len() {
        outside();
    }
    at
}

/// Makes a cube prop for a marker in the cube (the original's
/// `func_800E99E0` with the cube): [`CubeProps::push_marker_prop`] on the
/// cube's prop range.
///
/// The marker functions (`markers::add_to_cube`) call it. The world is told
/// first ([`GridWorld::prop_range_change`](crate::world::spatial::GridWorld::prop_range_change); the original has no such
/// call).
#[doc(alias = "func_800E99E0")]
pub fn new_marker_prop<W: ActorWorld + SpatialWorld>(world: &mut W, cube: CubeRef) -> CubePropRef {
    world.prop_range_change(cube, PropChange::Push);
    let mut range = world.prop_range(cube);
    let Framework { markers, props, .. } = world.framework_mut();
    let prop = props.push_marker_prop(markers, &mut range);
    *world.prop_range_mut(cube) = range;
    prop
}

/// Makes a cube prop for a model or a sprite in the cube (the original's
/// `func_800E98C0` with the cube): [`CubeProps::push_plain_prop`] on the
/// cube's prop range, with the game's random numbers.
#[doc(alias = "func_800E98C0")]
pub fn new_plain_prop<W: ActorWorld + SpatialWorld + EngineWorld>(
    world: &mut W,
    cube: CubeRef,
) -> CubePropRef {
    let mut range = world.prop_range(cube);
    let mut rng = std::mem::take(world.rng_mut());
    let Framework { markers, props, .. } = world.framework_mut();
    let prop = props.push_plain_prop(markers, &mut range, &mut rng);
    *world.rng_mut() = rng;
    *world.prop_range_mut(cube) = range;
    prop
}

/// Makes a node prop with the defaults in the cube (the original's
/// `func_800E9A24`): [`CubeProps::push_default_node`] on the cube's node
/// range.
#[doc(alias = "func_800E9A24")]
pub fn new_node<W: ActorWorld + SpatialWorld>(world: &mut W, cube: CubeRef) -> NodePropRef {
    let mut range = world.node_range(cube);
    let node = world.framework_mut().props.push_default_node(&mut range);
    *world.node_range_mut(cube) = range;
    node
}

/// Removes a cube prop from the cube (the original's `func_800E9AC0`);
/// returns whether it was a model.
///
/// The marker functions (`markers::move_between_cubes` and `free`) call it.
/// The world is told first, as [`new_marker_prop`] does.
#[doc(alias = "func_800E9AC0")]
pub fn remove_prop<W: ActorWorld + SpatialWorld>(
    world: &mut W,
    cube: CubeRef,
    prop: CubePropRef,
) -> bool {
    world.prop_range_change(cube, PropChange::Take(prop));
    let mut range = world.prop_range(cube);
    let Framework { markers, props, .. } = world.framework_mut();
    let was_model = props.take_prop(markers, &mut range, prop);
    *world.prop_range_mut(cube) = range;
    was_model
}

/// Removes a node prop from the cube (the original's `func_800E9B74`).
///
/// A node below the cube's count of plain nodes takes one off that count
/// (two calls of `func_800BE5C4`, as the original: one to read the count,
/// one to decrement it).
///
/// # Panics
///
/// If the array of node props does not exist.
#[doc(alias = "func_800E9B74")]
pub fn remove_node<W: ActorWorld + SpatialWorld>(world: &mut W, cube: CubeRef, node: NodePropRef) {
    let mut range = world.node_range(cube);
    let index = i32::from(node.0) - i32::from(range.start);
    if index < i32::from(*world.plain_node_count_mut(cube)) {
        let count = world.plain_node_count_mut(cube);
        *count = count.wrapping_sub(1);
    }
    let pool = world
        .framework_mut()
        .props
        .nodes
        .as_mut()
        .expect("the node prop array exists");
    let _cut_off = pool.remove_element(&mut range, index);
    *world.node_range_mut(cube) = range;
}

/// The count of node props in a cube's range (`func_800E9DC4`, the halfword
/// at +2 of the cube, sign-extended).
#[doc(alias = "func_800E9DC4")]
pub fn node_count(range: PropRange) -> i32 {
    i32::from(range.count)
}

/// The count of cube props in a cube's range (`func_800E9DCC`, the halfword
/// at +6 of the cube, sign-extended).
#[doc(alias = "func_800E9DCC")]
pub fn prop_count(range: PropRange) -> i32 {
    i32::from(range.count)
}

/// The count of plain node props of a cube (`func_800E9DD4`; one call of
/// `func_800BE5C4`): the cube keeps its plain nodes first.
#[doc(alias = "func_800E9DD4")]
pub fn plain_node_count<W: SpatialWorld>(world: &mut W, cube: CubeRef) -> u8 {
    *world.plain_node_count_mut(cube)
}

/// Releases a cube's props and nodes (the original's `func_800E9C44`): frees
/// the marker of every prop of the cube that is a marker's, gives both ranges
/// back to their arrays (the props first), and sets the cube's count of plain
/// nodes to 0.
///
/// # Panics
///
/// If an array does not exist, or a marker's prop names no marker (the
/// original frees through its first word).
#[doc(alias = "func_800E9C44")]
pub fn free_cube_props<W: ActorWorld + SpatialWorld>(world: &mut W, cube: CubeRef) {
    let mut props_range = world.prop_range(cube);
    let mut nodes_range = world.node_range(cube);
    let Framework { markers, props, .. } = world.framework_mut();
    props.free_ranges(markers, &mut props_range, &mut nodes_range);
    *world.prop_range_mut(cube) = props_range;
    *world.node_range_mut(cube) = nodes_range;
    *world.plain_node_count_mut(cube) = 0;
}

/// Clears a cube's two ranges without freeing their elements, and its count
/// of plain nodes (the original's `func_800E9E4C`, whose second parameter it
/// does not read).
#[doc(alias = "func_800E9E4C")]
pub fn reset_cube<W: SpatialWorld>(world: &mut W, cube: CubeRef) {
    world.prop_range_mut(cube).clear();
    world.node_range_mut(cube).clear();
    *world.plain_node_count_mut(cube) = 0;
}

/// Removes the node prop with a placement number from the cube it lies in
/// (the original's `func_800E9EE8`); nothing if no node has the number.
///
/// # Panics
///
/// If the array of node props does not exist (for a node that is found).
#[doc(alias = "func_800E9EE8")]
pub fn remove_node_by_placement<W: ActorWorld + SpatialWorld>(world: &mut W, placement: u32) {
    if let Some((node, cube)) = world.node_and_cube_by_placement(placement) {
        remove_node(world, cube, node);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_arrays_start_absent() {
        let props = CubeProps::default();
        assert!(props.nodes.is_none() && props.props.is_none());
        assert_eq!(
            (NODE_PROP_SIZE, CUBE_PROP_SIZE, PROP_POOL_INITIAL),
            (0x14, 0xC, 10)
        );
    }

    use super::super::node::NodeLinks;
    use bt_core::math::vec3::ShortVec3;

    fn array_with(count: i32) -> RunPool {
        RunPool::new(NODE_PROP_SIZE, count)
    }

    #[test]
    fn a_node_is_read_from_its_element() {
        let mut props = CubeProps::default();
        let mut pool = array_with(4);
        let node = NodeProp {
            id: 0x2A5,
            links: NodeLinks(0x1234_5678),
            ..NodeProp::default()
        };
        let at = pool.element_offset(3) as usize;
        pool.elements[at..at + 0x14].copy_from_slice(&node.to_bytes());
        props.nodes = Some(pool);
        assert_eq!(props.node(NodePropRef(3)), node);
        assert_eq!(props.node(NodePropRef(2)).id, 0, "another element");
    }

    #[test]
    #[should_panic(expected = "the node prop array exists")]
    fn a_node_of_an_absent_array_is_a_read_through_null() {
        let _ = CubeProps::default().node(NodePropRef(1));
    }

    #[test]
    #[should_panic(expected = "the node prop array exists")]
    fn a_node_is_never_read_from_the_array_of_cube_props() {
        let props = CubeProps {
            props: Some(array_with(2)),
            ..CubeProps::default()
        };
        let _ = props.node(NodePropRef(1));
    }

    #[test]
    #[should_panic(expected = "a node prop reference names an element of the array")]
    fn a_node_past_the_array_is_a_read_beside_the_block() {
        let props = CubeProps {
            nodes: Some(array_with(2)),
            ..CubeProps::default()
        };
        let _ = props.node(NodePropRef(3));
    }

    #[test]
    fn the_props_of_a_range_run_from_its_start() {
        let props = CubeProps {
            props: Some(RunPool::new(CUBE_PROP_SIZE, 10)),
            ..CubeProps::default()
        };
        let refs = |start, count| {
            props
                .in_range(PropRange { start, count })
                .map(|r| r.0)
                .collect::<Vec<_>>()
        };
        assert_eq!(refs(1, 1), [1]);
        assert_eq!(refs(4, 3), [4, 5, 6]);
        assert_eq!(refs(0, 0), Vec::<u16>::new(), "the empty handle");
        assert_eq!(refs(0, 5), Vec::<u16>::new(), "no start, no props");
        assert_eq!(refs(7, 0), Vec::<u16>::new(), "no count, no props");
        assert_eq!(refs(7, -1), Vec::<u16>::new(), "a negative count");
        assert_eq!(refs(32767, 2), [32767, 32768], "past the signed halfword");
    }

    #[test]
    #[should_panic(expected = "the cube prop array exists")]
    fn the_props_of_an_absent_array_are_a_read_through_null() {
        let _ = CubeProps::default().in_range(PropRange { start: 1, count: 1 });
    }

    use crate::actors::framework::markers::MarkerId;

    /// Arrays of ten elements each, as `init` makes them.
    fn made() -> CubeProps {
        let mut props = CubeProps::default();
        props.init();
        props
    }

    #[test]
    fn the_arrays_are_made_and_freed_as_a_pair() {
        let mut props = made();
        let (nodes, cube_props) = (props.nodes.clone().unwrap(), props.props.clone().unwrap());
        assert_eq!(
            (
                nodes.element_size,
                nodes.capacity,
                cube_props.element_size,
                cube_props.capacity
            ),
            (0x14, 11, 0xC, 11)
        );
        props.free();
        assert!(props.nodes.is_none() && props.props.is_none());
    }

    #[test]
    #[should_panic(expected = "the node prop array exists")]
    fn freeing_absent_arrays_is_a_free_through_null() {
        CubeProps::default().free();
    }

    /// Pushes `n` marker props and returns the range.
    fn pushed(props: &mut CubeProps, markers: &mut Markers, n: usize) -> PropRange {
        let mut range = PropRange::default();
        for _ in 0..n {
            props.push_marker_prop(markers, &mut range);
        }
        range
    }

    #[test]
    fn a_pushed_prop_has_no_marker_bit_and_is_handed_out() {
        let mut props = made();
        let mut markers = Markers::default();
        let mut range = PropRange::default();
        let pool = props.props.as_mut().unwrap();
        let at = pool.element_offset(1) as usize;
        pool.elements[at + 0xB] = 0xFF;
        let prop = props.push_prop(&mut markers, &mut range);
        assert_eq!(
            (prop, range),
            (CubePropRef(1), PropRange { start: 1, count: 1 })
        );
        assert_eq!(props.prop(prop).flags.0, 0xFE, "only bit 0 is cleared");
    }

    #[test]
    fn a_marker_s_prop_is_enabled_and_not_solid() {
        let mut props = made();
        let mut markers = Markers::default();
        let pool = props.props.as_mut().unwrap();
        for byte in &mut pool.elements[12 + 4..12 + 12] {
            *byte = 0xFF;
        }
        let mut range = PropRange::default();
        let prop = props.push_marker_prop(&mut markers, &mut range);
        assert_eq!(prop, CubePropRef(1));
        let flags = props.prop(prop).flags;
        assert!(flags.is_marker() && flags.enabled() && !flags.solid());
        assert_eq!(flags.0, !(1u16 << 3) & !(1 << 2));
    }

    #[test]
    fn a_plain_prop_gets_a_phase_from_the_random_float() {
        let mut props = made();
        let mut markers = Markers::default();
        let mut range = PropRange::default();
        let mut rng = Rng::new();
        let mut expected = rng.clone();
        let prop = props.push_plain_prop(&mut markers, &mut range, &mut rng);
        let phase = u16::try_from(truncate_to_i32(expected.next_unit() * 32.0)).unwrap();
        assert_eq!(rng, expected, "one random float");
        let value = props.prop(prop);
        assert_eq!(value.flags.phase(), phase);
        assert_eq!(value.flags.0, 1 << 4 | phase << 6);
        assert!(!value.sprite_mirrored());
    }

    #[test]
    fn a_plain_prop_clears_the_model_bit_the_frame_and_the_mirror_flag() {
        let mut props = made();
        let mut markers = Markers::default();
        let pool = props.props.as_mut().unwrap();
        pool.elements[12..24].fill(0xFF);
        let mut range = PropRange::default();
        let prop = props.push_plain_prop(&mut markers, &mut range, &mut Rng::new());
        let value = props.prop(prop);
        assert_eq!(value.head, !2u32, "the mirror flag, bit 1");
        assert_eq!(value.flags.frame(), 0);
        assert!(!value.flags.is_model() && !value.flags.is_marker() && value.flags.enabled());
        assert!(value.flags.replaced(), "bit 5 stays");
    }

    #[test]
    fn a_range_that_moves_repoints_its_markers() {
        let mut props = made();
        let mut markers = Markers::default();
        // Two props, then another range in the way: the third push moves.
        let mut range = pushed(&mut props, &mut markers, 2);
        let mut other = PropRange::default();
        props.push_prop(&mut markers, &mut other);
        for (n, prop) in props.in_range(range).enumerate() {
            props.update_prop(prop, |p| {
                p.flags.set_is_marker(true);
                p.set_marker(Some(MarkerId(10 + n as u8)));
            });
        }
        let end = range.start + range.count;
        assert_eq!(other.start, end, "the other range is right behind");
        let before = range;
        let prop = props.push_prop(&mut markers, &mut range);
        assert_ne!(range.start, before.start, "the run moved");
        assert_eq!(prop.0 as i16, range.start + 2);
        for n in 0..2 {
            let id = MarkerId(10 + n);
            let expected = CubePropRef((range.start + i16::from(n)) as u16);
            assert_eq!(markers.get(id).prop, Some(expected), "marker {n}");
        }
    }

    #[test]
    fn a_range_that_grows_in_place_leaves_the_markers() {
        let mut props = made();
        let mut markers = Markers::default();
        let mut range = pushed(&mut props, &mut markers, 1);
        let first = CubePropRef(range.start as u16);
        props.update_prop(first, |p| {
            p.flags.set_is_marker(true);
            p.set_marker(Some(MarkerId(3)));
        });
        let start = range.start;
        props.push_prop(&mut markers, &mut range);
        assert_eq!((range.start, range.count), (start, 2));
        assert_eq!(markers.get(MarkerId(3)).prop, None, "not touched");
    }

    #[test]
    fn a_node_is_pushed_with_the_defaults_and_keeps_what_the_element_held() {
        let mut props = made();
        let pool = props.nodes.as_mut().unwrap();
        pool.elements[0x14..0x28].fill(0xFF);
        let mut range = PropRange::default();
        let node = props.push_default_node(&mut range);
        assert_eq!(
            (node, range),
            (NodePropRef(1), PropRange { start: 1, count: 1 })
        );
        let value = props.node(node);
        assert_eq!(value.position, ShortVec3::new(-1, -1, -1), "stays");
        assert_eq!(value.shape, NodeShape(50 << 7));
        assert_eq!((value.id, value.trigger, value.reserved), (0, 0, 0));
        assert_eq!(value.parameter, NodeParameter(0));
        assert_eq!(value.links.0, 0xFFFF_FC00 | 0x100, "the upper bits stay");
        let mut again = PropRange::default();
        let plain = props.push_node(&mut again);
        assert_eq!(plain, NodePropRef(2));
        assert_eq!(
            props.node(plain).shape,
            NodeShape(0),
            "no defaults without the default push"
        );
    }

    #[test]
    fn a_taken_prop_reports_its_model_bit_and_repoints_unless_the_start_moved_up() {
        let mut props = made();
        let mut markers = Markers::default();
        let mut range = pushed(&mut props, &mut markers, 3);
        let refs: Vec<CubePropRef> = props.in_range(range).collect();
        for (n, &prop) in refs.iter().enumerate() {
            props.update_prop(prop, |p| {
                p.flags.set_is_model(n == 1);
                p.flags.set_is_marker(true);
                p.set_marker(Some(MarkerId(n as u8)));
            });
        }
        // The middle one: later elements move down, the start stays.
        let start = range.start;
        assert!(props.take_prop(&mut markers, &mut range, refs[1]));
        assert_eq!((range.start, range.count), (start, 2));
        assert_eq!(markers.get(MarkerId(0)).prop, Some(refs[0]));
        assert_eq!(
            markers.get(MarkerId(2)).prop,
            Some(refs[1]),
            "moved down by one"
        );
        // The first one, with a free run before the range: the start moves up.
        let mut markers = Markers::default();
        let mut props = made();
        let mut other = pushed(&mut props, &mut markers, 1);
        let mut range = pushed(&mut props, &mut markers, 2);
        let refs: Vec<CubePropRef> = props.in_range(range).collect();
        for (n, &prop) in refs.iter().enumerate() {
            props.update_prop(prop, |p| p.set_marker(Some(MarkerId(n as u8))));
        }
        let first = props.in_range(other).next().unwrap();
        props.take_prop(&mut markers, &mut other, first);
        let start = range.start;
        assert!(!props.take_prop(&mut markers, &mut range, refs[0]));
        assert_eq!(range.start, start + 1, "moved up by one");
        assert_eq!(markers.get(MarkerId(1)).prop, None, "no re-pointing then");
    }

    #[test]
    fn markers_are_repointed_for_marker_props_only() {
        let mut props = made();
        let mut markers = Markers::default();
        let range = pushed(&mut props, &mut markers, 3);
        let refs: Vec<CubePropRef> = props.in_range(range).collect();
        props.update_prop(refs[0], |p| p.set_marker(Some(MarkerId(7))));
        props.update_prop(refs[1], |p| {
            p.set_marker(Some(MarkerId(8)));
            p.flags.set_is_marker(false);
        });
        props.update_prop(refs[2], |p| p.set_marker(Some(MarkerId(9))));
        props.repoint_markers(&mut markers, range);
        assert_eq!(markers.get(MarkerId(7)).prop, Some(refs[0]));
        assert_eq!(markers.get(MarkerId(8)).prop, None);
        assert_eq!(markers.get(MarkerId(9)).prop, Some(refs[2]));
        let mut none = Markers::default();
        props.repoint_markers(&mut none, PropRange { start: 1, count: 0 });
        assert_eq!(none, Markers::default(), "a count of 0 is nothing");
    }

    #[test]
    #[should_panic(expected = "a cube prop reference names an element of the array")]
    fn a_prop_past_the_array_is_a_read_beside_the_block() {
        let _ = made().prop(CubePropRef(11));
    }

    #[test]
    fn the_nodes_of_a_range_run_from_its_start() {
        let props = made();
        let refs = |start, count| {
            props
                .nodes_in_range(PropRange { start, count })
                .map(|r| r.0)
                .collect::<Vec<_>>()
        };
        assert_eq!(refs(1, 1), [1]);
        assert_eq!(refs(4, 3), [4, 5, 6]);
        assert_eq!(refs(0, 0), Vec::<u16>::new(), "the empty handle");
        assert_eq!(refs(0, 5), Vec::<u16>::new(), "no start, no nodes");
        assert_eq!(refs(7, 0), Vec::<u16>::new(), "no count, no nodes");
        assert_eq!(refs(7, -1), Vec::<u16>::new(), "a negative count");
    }

    #[test]
    #[should_panic(expected = "the node prop array exists")]
    fn the_nodes_of_an_absent_array_are_a_read_through_null() {
        let _ = CubeProps::default().nodes_in_range(PropRange { start: 1, count: 1 });
    }

    #[test]
    fn a_node_at_an_index_is_none_outside_the_range() {
        let props = made();
        let range = PropRange { start: 3, count: 4 };
        let at = |index| props.node_at(range, index).map(|n| n.0);
        assert_eq!(at(-1), None);
        assert_eq!(at(0), Some(3));
        assert_eq!(at(3), Some(6));
        assert_eq!(at(4), None, "the count itself is outside");
        assert_eq!(at(i32::MIN), None);
        assert_eq!(at(i32::MAX), None);
        let empty = PropRange::default();
        assert_eq!(props.node_at(empty, 0), None, "an empty range");
        // Outside the range the array is not asked for.
        assert_eq!(CubeProps::default().node_at(range, 4), None);
    }

    #[test]
    #[should_panic(expected = "the node prop array exists")]
    fn a_node_at_an_index_of_an_absent_array_is_a_read_through_null() {
        let _ = CubeProps::default().node_at(PropRange { start: 1, count: 1 }, 0);
    }

    #[test]
    #[should_panic(expected = "a cube's range with nodes has a start")]
    fn a_node_of_a_range_without_a_start_is_a_stray_address() {
        let _ = made().node_at(PropRange { start: 0, count: 2 }, 1);
    }

    #[test]
    fn the_counts_are_the_ranges_halfwords_sign_extended() {
        let range = PropRange {
            start: 5,
            count: -2,
        };
        assert_eq!((node_count(range), prop_count(range)), (-2, -2));
        let range = PropRange {
            start: 0,
            count: i16::MAX,
        };
        assert_eq!(node_count(range), 32767);
    }

    #[test]
    fn a_cube_gives_its_markers_and_both_ranges_back() {
        let mut props = made();
        let mut markers = Markers::default();
        let mut props_range = PropRange::default();
        let mut nodes_range = PropRange::default();
        for n in 0..3u8 {
            let prop = props.push_marker_prop(&mut markers, &mut props_range);
            props.update_prop(prop, |p| {
                p.set_marker(Some(MarkerId(10 + n)));
                // The middle prop is a model's, not a marker's.
                p.flags.set_is_marker(n != 1);
            });
            props.push_node(&mut nodes_range);
        }
        for id in 10..13 {
            markers.used_mut()[1] |= 0x80 >> (id - 8);
            markers.get_mut(MarkerId(id)).stamp.0 = 0xFFFF;
        }
        props.free_ranges(&mut markers, &mut props_range, &mut nodes_range);
        assert_eq!(markers.get(MarkerId(10)).stamp.0, 1, "released");
        assert_eq!(markers.get(MarkerId(11)).stamp.0, 0xFFFF, "not a marker's");
        assert_eq!(markers.get(MarkerId(12)).stamp.0, 1, "released");
        assert_eq!(markers.used()[1], 0x80 >> 3, "only the model's slot stays");
        assert_eq!(
            (props_range, nodes_range),
            (PropRange::default(), PropRange::default())
        );
        assert_eq!(
            (props.props.unwrap().capacity, props.nodes.unwrap().capacity),
            (1, 1),
            "the arrays gave their free tails back"
        );
    }

    #[test]
    fn a_cube_without_props_still_gives_its_nodes_back() {
        let mut props = made();
        let mut markers = Markers::default();
        let mut nodes_range = PropRange::default();
        props.push_node(&mut nodes_range);
        let mut props_range = PropRange::default();
        props.free_ranges(&mut markers, &mut props_range, &mut nodes_range);
        assert_eq!(nodes_range, PropRange::default());
        assert_eq!(props.nodes.unwrap().capacity, 1);
        assert_eq!(markers, Markers::default());
    }

    #[test]
    #[should_panic(expected = "a marker's prop names its marker (the original frees it)")]
    fn a_marker_s_prop_without_a_marker_frees_through_null() {
        let mut props = made();
        let mut markers = Markers::default();
        let mut props_range = PropRange::default();
        let prop = props.push_marker_prop(&mut markers, &mut props_range);
        props.update_prop(prop, |p| p.set_marker(None));
        props.free_ranges(&mut markers, &mut props_range, &mut PropRange::default());
    }
}
