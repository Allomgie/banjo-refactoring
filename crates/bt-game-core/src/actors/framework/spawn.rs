//! The constructor of an actor and every spawn (`core2/1EE1510.c`): wave 4a,
//! group 2 (`spawn_respawn.md`, §6.1: `construct_actor`, the spawns by actor
//! id, the lighting options and the deferred spawn and messages). The kind's
//! spawn hook type and the spawn argument are in [`kind`](super::kind).
//!
//! **Step K0-g2 ports** `func_80108CF4` ([`linked_end_node`]); step K1 ports
//! `func_80108C90` ([`spawn`]), `func_80108454` ([`spawn_at`]),
//! `func_80108474` ([`spawn_at_point`]), `func_801084B0`
//! ([`spawn_at_actor`]), `func_80108DC0` ([`spawn_on_path`]),
//! `func_80108658` ([`set_lighting_options`]), `func_80108944`
//! ([`copy_lighting_options`]) and `chbaddiesetup_entrypoint_8`
//! ([`spawn_at_words`]); the constructor and the other spawns are the rest's.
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

use super::array::ActorIndex;
use super::kind::{ActorId, KindFlags, SpawnArgument};
use super::kit::fade::set_tint;
use super::props::{NodeProp, NodePropRef};
use super::world::{ActorWorld, PathWorld, PendingFramework, SpatialWorld};
use bt_core::math::float::truncate_to_i32;
use bt_core::math::vec3::{IntVec3, Vec3, float_to_int, short_to_int};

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

/// Spawns an actor by its actor id: asks the registry for the kind, then
/// the kind's spawn hook makes the actor at the position with the yaw and the
/// argument. `None` for an id without a kind, and the hook's answer
/// otherwise.
///
/// # Panics
///
/// If the kind has no spawn hook (the original calls through the NULL
/// pointer).
#[doc(alias = "func_80108C90")]
pub fn spawn<W: ActorWorld>(
    world: &mut W,
    actor_id: ActorId,
    position: &IntVec3,
    yaw: i32,
    argument: SpawnArgument,
) -> Option<ActorIndex> {
    let kind = world.kind_of(actor_id)?;
    let hook = world
        .kind_info(kind)
        .spawn
        .expect("a kind that is spawned has a spawn hook");
    hook(world, position, yaw, kind, argument)
}

/// Spawns an actor at a position of whole units, with a yaw and no argument
/// ([`spawn`]).
#[doc(alias = "func_80108454")]
pub fn spawn_at<W: ActorWorld>(
    world: &mut W,
    actor_id: ActorId,
    position: &IntVec3,
    yaw: i32,
) -> Option<ActorIndex> {
    spawn(world, actor_id, position, yaw, SpawnArgument::NONE)
}

/// Spawns an actor at a point (truncated to whole units), with a yaw and no
/// argument ([`spawn`]).
///
/// # Panics
///
/// If a component of the point does not fit an `i32` (the console stops
/// there, before the spawn).
#[doc(alias = "func_80108474")]
pub fn spawn_at_point<W: ActorWorld>(
    world: &mut W,
    actor_id: ActorId,
    position: &Vec3,
    yaw: i32,
) -> Option<ActorIndex> {
    let mut whole = IntVec3::default();
    float_to_int(&mut whole, position);
    spawn(world, actor_id, &whole, yaw, SpawnArgument::NONE)
}

/// Spawns an actor where another actor is, with its yaw (truncated): the
/// position's conversion, then the yaw's, then the spawn.
///
/// # Panics
///
/// If the position or the yaw does not fit an `i32` (the console stops
/// there, before the spawn).
#[doc(alias = "func_801084B0")]
pub fn spawn_at_actor<W: ActorWorld>(
    world: &mut W,
    actor_id: ActorId,
    actor: ActorIndex,
) -> Option<ActorIndex> {
    let this = world.actors().get(actor);
    let (position, rotation) = (this.position, this.rotation.y);
    let mut whole = IntVec3::default();
    float_to_int(&mut whole, &position);
    let yaw = truncate_to_i32(rotation);
    spawn(world, actor_id, &whole, yaw, SpawnArgument::NONE)
}

/// The hook of a deferred spawn by words: the actor id and the position in
/// whole units as the integers of the words, spawned with yaw 0
/// ([`spawn_at`]).
///
/// # Panics
///
/// If there are fewer than four words (the original reads the stack).
#[doc(alias = "chbaddiesetup_entrypoint_8")]
pub fn spawn_at_words<W: ActorWorld>(world: &mut W, words: &[u32]) {
    let [id, x, y, z, ..] = *words else {
        panic!(
            "a deferred spawn by words has four words, not {}",
            words.len()
        );
    };
    let position = IntVec3 {
        x: x as i32,
        y: y as i32,
        z: z as i32,
    };
    spawn_at(world, ActorId(id as u16), &position, 0);
}

/// Spawns an actor and puts it on the path through the placement of a node: the
/// path is the one from the position to the position of the node the
/// placement's chain ends at ([`linked_end_node`]), or the one through the
/// position without a node; with a path the actor gets a path follower, set to
/// the path and to the position's parameter along it, and its alternative
/// update. Returns what the spawn returned.
///
/// # Panics
///
/// As [`spawn`] and [`linked_end_node`].
#[doc(alias = "func_80108DC0")]
pub fn spawn_on_path<W: ActorWorld + PathWorld + SpatialWorld>(
    world: &mut W,
    actor_id: ActorId,
    position: &IntVec3,
    yaw: i32,
    placement: u32,
    argument: SpawnArgument,
) -> Option<ActorIndex> {
    let actor = spawn(world, actor_id, position, yaw, argument)?;
    let path = match linked_end_node(world, placement) {
        Some(node) => {
            let mut node_position = IntVec3::default();
            short_to_int(
                &mut node_position,
                &world.framework().props.node(node).position,
            );
            world.find_path_through(position, &node_position)
        }
        None => world.find_path_at(position),
    };
    if path >= 0 {
        world.acquire_path_follower(actor);
        let point = Vec3 {
            x: position.x as f32,
            y: position.y as f32,
            z: position.z as f32,
        };
        let parameter = world.path_parameter(path, &point);
        world.set_follower_path(actor, path, parameter);
        world
            .actors_mut()
            .get_mut(actor)
            .behaviour
            .set_alternative_update(true);
    }
    Some(actor)
}

/// Whether an actor has a single-buffered or double-buffered vertex
/// instance: the territory's bits 21 and 24.
fn has_instance_buffers(actor: &super::array::Actor) -> bool {
    actor.territory.has_single_buffer() || actor.territory.alternates()
}

/// Sets the actor's lighting from its kind's flags and its placement: clears
/// the tinted-instance bit, the lit-alternative bit, the lit-by-floor bit and
/// the light mode; each of the first word's two mode flags (0x10000000,
/// 0x20000000) adds 1 or 2 to the mode and gives the actor a single-buffered
/// instance if it has none; 0x2000 gives at least mode 1 and sets the
/// lit-by-floor bit; the second word's flags (each tested with both of its
/// bits) set the lit-alternative bit (0x80010000) and the tinted-instance bit
/// (0x80080000); a placement gives the mode and the lit-by-floor bit only when
/// none of the three first-word flags is set, and a single-buffered instance
/// if either is not 0. An actor with acquired resources and a mode not 0
/// releases its resources (the bridge method
/// `PendingFramework::release_resources`, which the coordinator's bridge
/// switch replaces by the ported `release_resources`).
#[doc(alias = "func_80108658")]
pub fn set_lighting_options<W: ActorWorld + PendingFramework>(
    world: &mut W,
    actor: ActorIndex,
    flags: KindFlags,
    placement: Option<&NodeProp>,
) {
    let this = world.actors_mut().get_mut(actor);
    this.components.set_instance_tinted(false);
    this.behaviour.set_lit_alternative(false);
    this.behaviour.0 &= !(1 << 6);
    this.presentation.set_light_mode(0);
    if flags.first & 0x1000_0000 != 0 {
        let mode = this.presentation.light_mode().wrapping_add(1);
        this.presentation.set_light_mode(mode);
        if !has_instance_buffers(this) {
            this.territory.set_single_buffered(true);
        }
    }
    if flags.first & 0x2000_0000 != 0 {
        let mode = this.presentation.light_mode().wrapping_add(2);
        this.presentation.set_light_mode(mode);
        if !has_instance_buffers(this) {
            this.territory.set_single_buffered(true);
        }
    }
    if flags.first & 0x2000 != 0 {
        if this.presentation.light_mode() == 0 {
            this.presentation.set_light_mode(1);
        }
        this.behaviour.0 |= 1 << 6;
    }
    if flags.second & 0x8001_0000 == 0x8001_0000 {
        this.behaviour.set_lit_alternative(true);
    }
    if flags.second & 0x8008_0000 == 0x8008_0000 {
        this.components.set_instance_tinted(true);
    }
    if let Some(node) = placement
        && flags.first & 0x3000_2000 == 0
    {
        this.presentation.set_light_mode(node.links.lighting_mode());
        let by_floor = u32::from(node.links.lit_by_floor());
        this.behaviour.0 = (this.behaviour.0 & !(1 << 6)) | by_floor << 6;
        if (this.presentation.light_mode() != 0 || this.behaviour.0 & 1 << 6 != 0)
            && !has_instance_buffers(this)
        {
            this.territory.set_single_buffered(true);
        }
    }
    let this = world.actors().get(actor);
    if this.presentation.light_mode() != 0 && this.territory.resources_acquired() {
        world.release_resources(actor);
    }
}

/// Gives an actor the lighting of another: the mode (as the first word's
/// flags: 1, 2 or 3 in the mode flags), the lit-by-floor bit (flag 0x2000),
/// the tinted-instance bit (flag 0x80080000 of the second word), and, if the
/// source is tinted (presentation bit 1), the destination is marked tinted and
/// gets the source's tint, before the lighting is set
/// ([`set_lighting_options`], with no placement).
#[doc(alias = "func_80108944")]
pub fn copy_lighting_options<W: ActorWorld + PendingFramework>(
    world: &mut W,
    to: ActorIndex,
    from: ActorIndex,
) {
    let source = world.actors().get(from);
    let mut first = match source.presentation.light_mode() {
        1 => 0x1000_0000,
        2 => 0x2000_0000,
        3 => 0x3000_0000,
        _ => 0,
    };
    if source.behaviour.0 & 1 << 6 != 0 {
        first |= 0x2000;
    }
    let tinted = source.presentation.is_tinted();
    let tint = source.tint_as();
    let second = if source.components.instance_is_tinted() {
        0x8008_0000
    } else {
        0
    };
    if tinted {
        world
            .actors_mut()
            .get_mut(to)
            .presentation
            .set_drawn_in_colour(true);
        set_tint(world, to, &tint);
    }
    set_lighting_options(world, to, KindFlags { first, second }, None);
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
        unreached_spatial_extras!("the spawn test world");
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
