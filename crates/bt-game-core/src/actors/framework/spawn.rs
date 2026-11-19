//! The constructor of an actor and every spawn (`core2/1EE1510.c`): wave 4a,
//! group 2 (`spawn_respawn.md`, §6.1: `construct_actor`, the spawns by actor
//! id, the lighting options and the deferred spawn and messages). The kind's
//! spawn hook type and the spawn argument are in [`kind`](super::kind).
//!
//! **Step K0-g2 ports** `func_80108CF4` ([`linked_end_node`]); the rest is
//! the unit's rest.
//!
//! - **\[E\]** The original returns a pointer to the node prop (NULL for
//!   none); the port returns its reference into the array of node props
//!   ([`NodePropRef`], O14) and reads the node through
//!   [`CubeProps::node`](super::props::CubeProps::node). Both searches of the
//!   chain are the world's `SpatialWorld::node_by_placement`
//!   (`_gccubesearch_entrypoint_17` without a cube output).
//! - **\[A\]** A chain of nodes ends: the nodes' `next` links do not run in
//!   a circle through nodes that pass the chain on. The original would loop
//!   for ever, and so does the port.

use super::props::NodePropRef;
use super::world::{ActorWorld, SpatialWorld};

/// Follows the chain of node props from the node of a placement number to the
/// node it ends in: the first node is followed whether or not it passes the
/// chain on; each later one only if it does; the chain also ends at a node
/// without a next link. The end is returned if it is not the first node, does
/// not pass the chain on, and exists (a link may name no node); otherwise
/// `None`.
///
/// # Panics
///
/// If a node the search finds is not in the array of node props.
#[doc(alias = "func_80108CF4")]
pub fn linked_end_node<W: ActorWorld + SpatialWorld>(
    world: &mut W,
    placement: u32,
) -> Option<NodePropRef> {
    let mut node = world.node_by_placement(placement);
    let mut first = true;
    while let Some(reference) = node {
        let current = world.framework().props.node(reference);
        let next = current.links.next();
        if !(first || current.shape.passes_on()) || next == 0 {
            break;
        }
        node = world.node_by_placement(next);
        first = false;
    }
    let reference = node?;
    if first || world.framework().props.node(reference).shape.passes_on() {
        None
    } else {
        Some(reference)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::actors::framework::kind::{ActorInfo, KindRef};
    use crate::actors::framework::props::{NodeLinks, NodeProp, PropRange};
    use crate::actors::framework::world::{CubeRef, Framework};
    use crate::world::spatial::{SurfaceFlags, TriangleHit};
    use bt_core::collections::RunPool;
    use bt_core::math::vec3::{IntVec3, Vec3};

    /// A world whose node props are the elements 1.. of the array and whose
    /// placement number `n` names the node `n` (0 names none).
    struct NodeWorld {
        framework: Framework,
        existing: Vec<u32>,
        asked: Vec<u32>,
    }

    impl NodeWorld {
        /// `nodes[i]` is the node of number `i + 1`: whether it passes the
        /// chain on, and its next number.
        fn new(nodes: &[(bool, u32)]) -> NodeWorld {
            let mut pool = RunPool::new(0x14, nodes.len() as i32);
            for (i, &(passes_on, next)) in nodes.iter().enumerate() {
                let mut node = NodeProp::default();
                node.shape.set_passes_on(passes_on);
                node.links = NodeLinks(next << 10);
                let at = pool.element_offset(i as i32 + 1) as usize;
                pool.elements[at..at + 0x14].copy_from_slice(&node.to_bytes());
            }
            let mut framework = Framework::default();
            framework.props.nodes = Some(pool);
            NodeWorld {
                framework,
                existing: (1..=nodes.len() as u32).collect(),
                asked: Vec::new(),
            }
        }
    }

    impl ActorWorld for NodeWorld {
        unreached_actor_world!("the unit tests of spawn");
        fn framework(&self) -> &Framework {
            &self.framework
        }
        fn framework_mut(&mut self) -> &mut Framework {
            &mut self.framework
        }
        fn kind_info(&mut self, _: KindRef) -> &ActorInfo<Self> {
            unreachable!("no kind is asked")
        }
    }

    impl SpatialWorld for NodeWorld {
        fn node_by_placement(&mut self, placement: u32) -> Option<NodePropRef> {
            self.asked.push(placement);
            self.existing
                .contains(&placement)
                .then_some(NodePropRef(placement as u16))
        }
        fn cube_id(&mut self, _: CubeRef) -> i32 {
            unreachable!()
        }
        fn cube_by_id(&mut self, _: i32) -> CubeRef {
            unreachable!()
        }
        fn cube_at(&mut self, _: &IntVec3) -> CubeRef {
            unreachable!()
        }
        fn cube_id_at(&mut self, _: &IntVec3) -> i32 {
            unreachable!()
        }
        fn outside_cube(&mut self) -> CubeRef {
            unreachable!()
        }
        fn map_segment_hit(
            &mut self,
            _: &Vec3,
            _: &mut Vec3,
            _: &mut Vec3,
            _: SurfaceFlags,
        ) -> Option<TriangleHit> {
            unreachable!()
        }
        fn territory_volume_at(&mut self, _: &Vec3, _: i32, _: i32) -> i32 {
            unreachable!()
        }
        fn territory_group_at(&mut self, _: &Vec3) -> i32 {
            unreachable!()
        }
        fn last_hit_vertices(&mut self) -> [Vec3; 3] {
            unreachable!()
        }
        fn last_hit_colours(&mut self) -> [[u8; 4]; 3] {
            unreachable!()
        }
        fn cubes_around(&mut self, _: &Vec3) -> Vec<CubeRef> {
            unreachable!()
        }
        fn cubes_around_and_outside(&mut self, _: &Vec3) -> Vec<CubeRef> {
            unreachable!()
        }
        fn node_range(&self, _: CubeRef) -> PropRange {
            unreachable!()
        }
        fn node_range_mut(&mut self, _: CubeRef) -> &mut PropRange {
            unreachable!()
        }
        fn prop_range(&self, _: CubeRef) -> PropRange {
            unreachable!()
        }
        fn prop_range_mut(&mut self, _: CubeRef) -> &mut PropRange {
            unreachable!()
        }
        fn plain_node_count_mut(&mut self, _: CubeRef) -> &mut u8 {
            unreachable!()
        }
        fn node_and_cube_by_placement(&mut self, _: u32) -> Option<(NodePropRef, CubeRef)> {
            unreachable!()
        }
    }

    #[test]
    fn a_placement_without_a_node_has_no_end() {
        let mut world = NodeWorld::new(&[(false, 0)]);
        assert_eq!(linked_end_node(&mut world, 7), None);
        assert_eq!(world.asked, [7]);
    }

    #[test]
    fn the_first_node_alone_is_no_end() {
        // The only node does not pass the chain on and links nowhere.
        let mut world = NodeWorld::new(&[(false, 0)]);
        assert_eq!(linked_end_node(&mut world, 1), None);
        // It passes the chain on and links nowhere.
        let mut world = NodeWorld::new(&[(true, 0)]);
        assert_eq!(linked_end_node(&mut world, 1), None);
        assert_eq!(world.asked, [1]);
    }

    #[test]
    fn the_first_node_is_followed_whether_or_not_it_passes_the_chain_on() {
        for passes_on in [false, true] {
            // Node 1 links to 2, which ends the chain.
            let mut world = NodeWorld::new(&[(passes_on, 2), (false, 0)]);
            assert_eq!(linked_end_node(&mut world, 1), Some(NodePropRef(2)));
            assert_eq!(world.asked, [1, 2]);
        }
    }

    #[test]
    fn a_later_node_is_followed_only_if_it_passes_the_chain_on() {
        // 1 -> 2 -> 3, and 2 passes on: the end is 3.
        let mut world = NodeWorld::new(&[(false, 2), (true, 3), (false, 0)]);
        assert_eq!(linked_end_node(&mut world, 1), Some(NodePropRef(3)));
        assert_eq!(world.asked, [1, 2, 3]);
        // 2 does not pass the chain on: the end is 2, and 3 is not asked.
        let mut world = NodeWorld::new(&[(false, 2), (false, 3), (false, 0)]);
        assert_eq!(linked_end_node(&mut world, 1), Some(NodePropRef(2)));
        assert_eq!(world.asked, [1, 2]);
    }

    #[test]
    fn a_chain_that_ends_in_a_node_that_passes_on_has_no_end() {
        let mut world = NodeWorld::new(&[(false, 2), (true, 0)]);
        assert_eq!(linked_end_node(&mut world, 1), None);
        assert_eq!(world.asked, [1, 2]);
    }

    #[test]
    fn a_link_to_a_missing_node_has_no_end() {
        let mut world = NodeWorld::new(&[(false, 9)]);
        assert_eq!(linked_end_node(&mut world, 1), None);
        assert_eq!(world.asked, [1, 9]);
        let mut world = NodeWorld::new(&[(false, 2), (true, 9)]);
        assert_eq!(linked_end_node(&mut world, 1), None);
        assert_eq!(world.asked, [1, 2, 9]);
    }

    #[test]
    fn the_link_is_the_eleven_bits_20_to_10_of_the_links_word() {
        let mut world = NodeWorld::new(&[(false, 2), (false, 0)]);
        // Bits around the link: the placement number above and the options
        // below do not make a link.
        let mut node = world.framework.props.node(NodePropRef(2));
        node.links = NodeLinks(0xFFE0_03FF);
        let at = world
            .framework
            .props
            .nodes
            .as_ref()
            .unwrap()
            .element_offset(2) as usize;
        world.framework.props.nodes.as_mut().unwrap().elements[at..at + 0x14]
            .copy_from_slice(&node.to_bytes());
        assert_eq!(linked_end_node(&mut world, 1), Some(NodePropRef(2)));
        assert_eq!(world.asked, [1, 2]);
    }

    #[test]
    #[should_panic(expected = "the node prop array exists")]
    fn a_node_found_without_an_array_is_a_read_through_null() {
        let mut world = NodeWorld::new(&[(false, 0)]);
        world.framework.props.nodes = None;
        let _ = linked_end_node(&mut world, 1);
    }
}
