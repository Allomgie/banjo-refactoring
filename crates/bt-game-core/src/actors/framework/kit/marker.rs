//! `su/baddie/marker.c` (the node props of an id): wave 4a, group 3
//! (`search_links.md`, row C18).
//!
//! The original's "markers" are the map's node props (the plan's N8): the
//! two entry points search the node props with an id (at most
//! [`SEARCH_LIMIT`]) and give each one's position, selector, yaw and scale.
//! The module keeps the mapping's name `kit::marker` (Q-g3-27, assumed).
//!
//! - [`props_of_id`] is `subaddiemarker_entrypoint_0`;
//! - [`props_of_id_and_selector`] is `subaddiemarker_entrypoint_1`, which keeps
//!   the props whose selector equals its argument.
//!
//! **Original global to field.** `B_808001E0_subaddiemarker`, the 40 pointers
//! the search fills before each read, is the `Vec` the search returns.
//!
//! **Equivalence decisions.**
//!
//! - The first and the last parameter of the originals (an actor and a count
//!   of the C's prototype) are not read; the port has neither.
//! - A found node prop is [`FoundProp`] (0x18 bytes in the original's output
//!   array): the position in whole units as floats, the selector (the node's
//!   shape halfword shifted right by 7), the yaw (the parameter's high nine
//!   bits as a float) and the scale ([`NodeProp::scale`]).
//! - The list is returned (O6); the original's count is its length.

use crate::actors::framework::props::NodeProp;
use crate::actors::framework::world::{ActorWorld, SpatialWorld};
use bt_core::math::vec3::{Vec3, short_to_float};

/// The most node props a search collects.
pub const SEARCH_LIMIT: usize = 40;

/// One found node prop (0x18 bytes of the original's output).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FoundProp {
    /// Where the node is (+0x00), in whole units as floats.
    pub position: Vec3,
    /// The node's selector (+0x0C): bits 15 to 7 of its shape halfword.
    pub selector: i32,
    /// The node's yaw (+0x10): the high nine bits of its parameter word.
    pub yaw: f32,
    /// The scale of the actor the node spawns (+0x14).
    pub scale: f32,
}

impl FoundProp {
    /// The record of a node prop.
    #[doc(alias = "MarkerSearchResult")]
    pub fn from_node(node: &NodeProp) -> FoundProp {
        let scale = node.scale();
        let yaw = node.parameter.high() as f32;
        let selector = node.shape.radius() as i32;
        let mut position = Vec3::default();
        short_to_float(&mut position, &node.position);
        FoundProp {
            position,
            selector,
            yaw,
            scale,
        }
    }
}

/// The node props with an id, at most [`SEARCH_LIMIT`].
///
/// # Panics
///
/// If the node prop array does not exist or a found reference names no
/// element of it.
#[doc(alias = "subaddiemarker_entrypoint_0")]
pub fn props_of_id<W>(world: &mut W, id: i32) -> Vec<FoundProp>
where
    W: ActorWorld + SpatialWorld,
{
    world
        .props_with_id(id, SEARCH_LIMIT)
        .into_iter()
        .map(|node| FoundProp::from_node(&world.framework().props.node(node)))
        .collect()
}

/// The node props with an id and a selector, among the first
/// [`SEARCH_LIMIT`] of the id.
///
/// # Panics
///
/// As [`props_of_id`].
#[doc(alias = "subaddiemarker_entrypoint_1")]
pub fn props_of_id_and_selector<W>(world: &mut W, id: i32, selector: i32) -> Vec<FoundProp>
where
    W: ActorWorld + SpatialWorld,
{
    props_of_id(world, id)
        .into_iter()
        .filter(|prop| prop.selector == selector)
        .collect()
}
