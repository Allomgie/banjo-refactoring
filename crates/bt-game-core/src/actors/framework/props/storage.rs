//! The two prop arrays (`D_80132DB0`, `D_80132DB4`): wave 4a, group 2
//! (`props.md` T30). **Step K0-D declares [`CubeProps`]**; **step K0-g2 adds
//! the reading of a node prop ([`CubeProps::node`]) and `func_800E9E88`
//! ([`CubeProps::in_range`])**; **step K1 gives it the alias of `func_800E9EB4`,
//! the end of the same range**; `init`, `free`, the other readers and
//! writers and the pushes are the unit's rest.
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

use super::cube_prop::CubePropRef;
use super::node::{NodeProp, NodePropRef};
use super::tables::PropTables;
use bt_core::collections::{RunHandle, RunPool};

/// The size of a node prop in the original's arrays.
pub const NODE_PROP_SIZE: i32 = 0x14;

/// The size of a cube prop in the original's arrays.
pub const CUBE_PROP_SIZE: i32 = 0xC;

/// The room both pools start with; they grow ([`RunPool`]).
pub const PROP_POOL_INITIAL: i32 = 10;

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
        let at = usize::try_from(pool.element_offset(i32::from(node.0)))
            .expect("a node prop reference names an element of the array");
        let bytes = pool
            .elements
            .get(at..at + NODE_PROP_SIZE as usize)
            .expect("a node prop reference names an element of the array");
        NodeProp::from_bytes(bytes.try_into().expect("a node prop is 0x14 bytes"))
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
}
