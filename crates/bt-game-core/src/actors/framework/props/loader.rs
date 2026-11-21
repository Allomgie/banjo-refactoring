//! The map loader's functions for the props (`gc/cubeDll.c` calls them):
//! `insert_node`, `insert_prop`, the placed actors' spawn and the world
//! objects' set-up and update. Wave 4a, group 2 (`props.md`, F106 to F109,
//! F94 to F97). Filled by that unit.
//!
//! **The rest, part `props_overlays_b`, adds** the functions of
//! `overlays/gs/propsDll.c` (the plan's F80, F81 and F106 to F109):
//!
//! | Original | Port |
//! |---|---|
//! | `gspropsDll_entrypoint_0` | [`CubeProps::spawn_nodes`] |
//! | `gspropsDll_entrypoint_1` | [`spawn_placed_actors`] |
//! | `func_808004E0_gspropsDll` | [`NodeProp::is_plain`] |
//! | `func_80800524_gspropsDll` | [`CubeProps::partition_plain_nodes`], [`sort_plain_nodes_first`] |
//! | `gspropsDll_entrypoint_3` | [`insert_node`] |
//! | `gspropsDll_entrypoint_4` | [`insert_prop`] |
//!
//! `gspropsDll_entrypoint_2` (the zone bounds' registration) is 4b's.
//!
//! - **\[E\]** `gspropsDll_entrypoint_0` collects the pointers of a cube's
//!   spawn nodes into a list the caller owns (a table of 500 pointers and a
//!   count); the port gives the nodes as an iterator and the caller collects
//!   (R-4.11). The original's test of the cube (not NULL, count not 0) is the
//!   iterator being empty for a count of 0.
//! - **\[E\]** `func_80800524_gspropsDll` moves each plain node down past the
//!   special nodes before it by exchanging neighbours, whole elements at a
//!   time (`aligned4_memcpy` through a scratch of five words, the plan's T34;
//!   the port reads and writes the two nodes). The result is a stable
//!   partition; the port keeps the two loops, as the plan asks (§7).
//! - **\[E\]** The list of `gspropsDll_entrypoint_1` is sorted by an exchange
//!   sort that is **not stable**: an element carried forward stops at an
//!   equal one, and the order of equal ids is the spawn order. A library sort
//!   would give another order. The port keeps the two loops.
//! - **\[E\]** `gspropsDll_entrypoint_1` passes the node pointer to the spawn
//!   as the spawn argument; the port passes the node's index plus one
//!   ([`SpawnArgument::from_placement`]). Its fifth argument (the bits 20 to
//!   10 of the links word, the node's next link) is not read by
//!   `func_80108DC0`.
//! - **\[A\]** A cube's range with a count has a start (the pool's functions
//!   never leave one without), as in `props/storage.rs`.
//!
//! **No caller in the game** for the first and the second function except
//! `gc/cubeDll.c`'s (the mapping's note on the loader); the port's callers are
//! 4b's.

use super::cube_prop::CubeProp;
use super::node::{NodeKind, NodeProp, NodePropRef};
use super::storage::{CubeProps, PropRange, new_node, new_plain_prop};
use crate::actors::framework::kind::{ActorId, SpawnArgument};
use crate::actors::framework::spawn::spawn_on_path;
use crate::actors::framework::world::{ActorWorld, CubeRef, EngineWorld, PathWorld, SpatialWorld};
use bt_core::math::vec3::{IntVec3, short_to_int};

impl NodeProp {
    /// Whether the node is a plain one, which a cube keeps before its special
    /// nodes: its kind is not 6 to 12 (`func_808004E0_gspropsDll`).
    #[doc(alias = "func_808004E0_gspropsDll")]
    pub fn is_plain(&self) -> bool {
        self.shape.kind().is_plain()
    }
}

impl CubeProps {
    /// The nodes of a cube's range that spawn an actor (kind
    /// [`NodeKind::ACTOR`]), in the order of the array
    /// (`gspropsDll_entrypoint_0`).
    ///
    /// # Panics
    ///
    /// If the array of node props does not exist.
    #[doc(alias = "gspropsDll_entrypoint_0")]
    pub fn spawn_nodes(&self, range: PropRange) -> impl Iterator<Item = NodePropRef> + '_ {
        self.nodes_in_range(range)
            .filter(|node| self.node(*node).shape.kind() == NodeKind::ACTOR)
    }

    /// Moves a cube's plain nodes before its special nodes, keeping the
    /// order within each group, and returns the number of plain nodes
    /// (`func_80800524_gspropsDll` without the store of the count).
    ///
    /// Each plain node is moved down, one exchange at a time, past the special
    /// nodes in front of it. The count is the original's byte: a range of more
    /// than 255 plain nodes wraps it.
    ///
    /// # Panics
    ///
    /// If the array of node props does not exist, or the range has a count but
    /// no start.
    #[doc(alias = "func_80800524_gspropsDll")]
    pub fn partition_plain_nodes(&mut self, range: PropRange) -> u8 {
        let mut plain = 0u32;
        for i in 0..i32::from(range.count) {
            if !self.node_in(range, i).is_plain() {
                continue;
            }
            plain = plain.wrapping_add(1);
            let mut j = i;
            while j > 0
                && self.node_in(range, j).is_plain()
                && !self.node_in(range, j - 1).is_plain()
            {
                self.exchange_nodes(range, j - 1, j);
                j -= 1;
            }
        }
        plain as u8
    }

    /// The node at an index of a range that holds it.
    fn node_in(&self, range: PropRange, index: i32) -> NodeProp {
        let node = self
            .node_at(range, index)
            .expect("an index inside the cube's range");
        self.node(node)
    }

    /// Exchanges two nodes of a range, whole elements.
    fn exchange_nodes(&mut self, range: PropRange, first: i32, second: i32) {
        let a = self
            .node_at(range, first)
            .expect("an index inside the range");
        let b = self
            .node_at(range, second)
            .expect("an index inside the range");
        let (value_a, value_b) = (self.node(a), self.node(b));
        self.set_node(a, &value_b);
        self.set_node(b, &value_a);
    }
}

/// Keeps a cube's node props sorted, the plain nodes (kinds outside 6 to 12)
/// first, and stores their count as the cube's plain count
/// (`func_80800524_gspropsDll`): [`CubeProps::partition_plain_nodes`] on the
/// cube's node range.
///
/// # Panics
///
/// As [`CubeProps::partition_plain_nodes`].
#[doc(alias = "func_80800524_gspropsDll")]
pub fn sort_plain_nodes_first<W: ActorWorld + SpatialWorld>(world: &mut W, cube: CubeRef) {
    let range = world.node_range(cube);
    let plain = world.framework_mut().props.partition_plain_nodes(range);
    *world.plain_node_count_mut(cube) = plain;
}

/// Inserts a loaded node prop into the cube its position lies in: a new node
/// is made there ([`new_node`]), overwritten with the loaded one, marked as
/// the end of its chain if it does not pass the chain on, and the cube's
/// nodes are sorted again ([`sort_plain_nodes_first`])
/// (`gspropsDll_entrypoint_3`).
///
/// # Panics
///
/// As [`sort_plain_nodes_first`].
#[doc(alias = "gspropsDll_entrypoint_3")]
pub fn insert_node<W: ActorWorld + SpatialWorld>(world: &mut W, loaded: &NodeProp) {
    let mut position = IntVec3::default();
    short_to_int(&mut position, &loaded.position);
    let cube = world.cube_at(&position);
    let node = new_node(world, cube);
    let mut stored = *loaded;
    if !stored.shape.passes_on() {
        stored.links.set_is_end(true);
    }
    world.framework_mut().props.set_node(node, &stored);
    sort_plain_nodes_first(world, cube);
}

/// Inserts a loaded cube prop into the cube its position lies in: a new prop
/// is made there ([`new_plain_prop`], which draws a random number for the
/// phase), overwritten with the loaded one and enabled; a model's prop is not
/// marked as replaced (`gspropsDll_entrypoint_4`).
///
/// # Panics
///
/// As [`new_plain_prop`].
#[doc(alias = "gspropsDll_entrypoint_4")]
pub fn insert_prop<W: ActorWorld + SpatialWorld + EngineWorld>(world: &mut W, loaded: &CubeProp) {
    let mut position = IntVec3::default();
    short_to_int(&mut position, &loaded.position);
    let cube = world.cube_at(&position);
    let prop = new_plain_prop(world, cube);
    let mut stored = *loaded;
    stored.flags.set_enabled(true);
    if stored.flags.is_model() {
        stored.flags.set_replaced(false);
    }
    world.framework_mut().props.set_prop(prop, &stored);
}

/// Spawns the actors the given spawn nodes place: the list is sorted by the
/// nodes' actor ids (an exchange sort, not stable), then each node's actor is
/// spawned on its path ([`spawn_on_path`]: the node's id, position, yaw (the
/// parameter's upper nine bits) and placement number, with the node as the
/// spawn argument), and an actor that was made gets the node's radius as its
/// placement value, its overlay marked resident, and the node's scale
/// (`gspropsDll_entrypoint_1`).
///
/// The node is read again through its reference after the spawn, as the
/// original reads it through its pointer.
///
/// # Panics
///
/// As [`spawn_on_path`], and if a node is no element of the array of node
/// props.
#[doc(alias = "gspropsDll_entrypoint_1")]
pub fn spawn_placed_actors<W: ActorWorld + PathWorld + SpatialWorld>(
    world: &mut W,
    nodes: &mut [NodePropRef],
) {
    let id_of = |world: &W, node: NodePropRef| world.framework().props.node(node).id;
    for i in 0..nodes.len() {
        for j in 0..i {
            if id_of(world, nodes[i]) < id_of(world, nodes[j]) {
                nodes.swap(i, j);
            }
        }
    }
    for &node in nodes.iter() {
        let loaded = world.framework().props.node(node);
        let mut position = IntVec3::default();
        short_to_int(&mut position, &loaded.position);
        let spawned = spawn_on_path(
            world,
            ActorId(loaded.id),
            &position,
            loaded.parameter.high() as i32,
            loaded.links.placement(),
            SpawnArgument::from_placement(node),
        );
        if let Some(actor) = spawned {
            let placed = world.framework().props.node(node);
            let this = world.actors_mut().get_mut(actor);
            this.behaviour.set_placement_value(placed.shape.radius());
            this.presentation.set_overlay_resident(true);
            this.set_scale(placed.scale());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::actors::framework::props::node::{NodeLinks, NodeParameter, NodeShape};
    use bt_core::collections::RunPool;

    /// An array of node props with the given kinds in one range; the node's
    /// id records its place so that the order can be told.
    fn cube_with(kinds: &[u8]) -> (CubeProps, PropRange) {
        let mut props = CubeProps {
            nodes: Some(RunPool::new(0x14, 10)),
            ..CubeProps::default()
        };
        let mut range = PropRange::default();
        for (place, kind) in kinds.iter().enumerate() {
            let node = props.nodes.as_mut().unwrap().push_element(&mut range);
            let mut value = NodeProp {
                id: place as u16,
                ..NodeProp::default()
            };
            value.shape.set_kind(NodeKind(*kind));
            props.set_node(NodePropRef(node as u16), &value);
        }
        (props, range)
    }

    fn ids_of(props: &CubeProps, range: PropRange) -> Vec<u16> {
        props
            .nodes_in_range(range)
            .map(|node| props.node(node).id)
            .collect()
    }

    #[test]
    fn a_node_is_plain_outside_the_kinds_6_to_12() {
        for kind in 0..64u8 {
            let mut node = NodeProp::default();
            node.shape.set_kind(NodeKind(kind));
            assert_eq!(node.is_plain(), !(6..=12).contains(&kind), "{kind}");
        }
    }

    #[test]
    fn the_spawn_nodes_are_the_nodes_of_kind_6_in_order() {
        let (props, range) = cube_with(&[6, 0, 6, 7, 12, 6, 5]);
        let spawn: Vec<u16> = props.spawn_nodes(range).map(|n| props.node(n).id).collect();
        assert_eq!(spawn, [0, 2, 5]);
        assert_eq!(props.spawn_nodes(PropRange::default()).count(), 0);
    }

    #[test]
    fn the_plain_nodes_move_before_the_special_nodes_keeping_their_order() {
        let (mut props, range) = cube_with(&[6, 0, 7, 1, 12, 2, 3, 9]);
        assert_eq!(props.partition_plain_nodes(range), 4);
        assert_eq!(ids_of(&props, range), [1, 3, 5, 6, 0, 2, 4, 7]);
        // Already sorted: nothing moves.
        assert_eq!(props.partition_plain_nodes(range), 4);
        assert_eq!(ids_of(&props, range), [1, 3, 5, 6, 0, 2, 4, 7]);
    }

    #[test]
    fn an_exchange_moves_whole_elements() {
        let (mut props, range) = cube_with(&[6, 0]);
        let (first, second) = (range.start as u16, range.start as u16 + 1);
        let mut marked = props.node(NodePropRef(second));
        marked.parameter = NodeParameter(0xDEAD_BEEF);
        marked.links = NodeLinks(0x1234_5678);
        marked.trigger = 9;
        marked.reserved = 7;
        marked.shape = NodeShape(marked.shape.0 | 0xFF80 | 1);
        props.set_node(NodePropRef(second), &marked);
        props.partition_plain_nodes(range);
        assert_eq!(props.node(NodePropRef(first)), marked);
    }

    #[test]
    fn the_count_of_plain_nodes_is_a_byte() {
        let mut props = CubeProps {
            nodes: Some(RunPool::new(0x14, 10)),
            ..CubeProps::default()
        };
        let mut range = PropRange::default();
        for _ in 0..300 {
            props.nodes.as_mut().unwrap().push_element(&mut range);
        }
        assert_eq!(props.partition_plain_nodes(range), (300 % 256) as u8);
    }

    #[test]
    fn the_count_of_plain_nodes_is_exact_up_to_a_byte() {
        for (nodes, counted) in [(255, 255), (256, 0), (257, 1)] {
            let mut props = CubeProps {
                nodes: Some(RunPool::new(0x14, 10)),
                ..CubeProps::default()
            };
            let mut range = PropRange::default();
            for _ in 0..nodes {
                props.nodes.as_mut().unwrap().push_element(&mut range);
            }
            assert_eq!(props.partition_plain_nodes(range), counted, "{nodes} nodes");
        }
    }

    #[test]
    fn an_empty_range_has_no_plain_nodes() {
        let (mut props, _) = cube_with(&[]);
        assert_eq!(props.partition_plain_nodes(PropRange::default()), 0);
    }
}
