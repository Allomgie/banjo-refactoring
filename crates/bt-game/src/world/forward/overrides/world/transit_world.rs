use crate::world::World;
use bt_game_core::actors::framework::markers::MarkerId;
use bt_game_core::actors::framework::props::NodePropRef;
use bt_game_core::actors::player::TransformationId;
use bt_game_core::world::manager::{MapId, WarpKind};
use bt_game_core::world::transit::*;

/// `Transit::return_point`.
pub(in crate::world) fn return_point(world: &mut World) -> Option<ReturnPoint> {
    world.transit.return_point()
}

/// `Transit::push_return_point`.
pub(in crate::world) fn push_return_point(world: &mut World, point: ReturnPoint) {
    world.transit.push_return_point(point)
}

/// `Transit::pop_return_point`.
pub(in crate::world) fn pop_return_point(world: &mut World) {
    world.transit.pop_return_point()
}

/// `world::transit::restart::restart_as`.
pub(in crate::world) fn restart_as(world: &mut World, transformation: TransformationId) {
    bt_game_core::world::transit::restart::restart_as(world, transformation)
}

/// `world::transit::warp_request::request_warp_with_reset`.
pub(in crate::world) fn request_warp_with_reset(
    world: &mut World,
    map: MapId,
    entrance: i32,
    transition: i32,
) {
    bt_game_core::world::transit::warp_request::request_warp_with_reset(
        world, map, entrance, transition,
    )
}

/// `world::transit::warp_request::request_warp`.
pub(in crate::world) fn request_warp(
    world: &mut World,
    map: MapId,
    entrance: i32,
    transition: i32,
) {
    bt_game_core::world::transit::warp_request::request_warp(world, map, entrance, transition)
}

/// `world::transit::warp_request::target_warp_with_reset`.
pub(in crate::world) fn target_warp_with_reset(world: &mut World, map: MapId, entrance: i32) {
    bt_game_core::world::transit::warp_request::target_warp_with_reset(world, map, entrance)
}

/// `world::transit::warp_request::set_warp_transition`.
pub(in crate::world) fn set_warp_transition(world: &mut World, transition: i32) {
    bt_game_core::world::transit::warp_request::set_warp_transition(world, transition)
}

/// `GameCore::set_keep_level`.
pub(in crate::world) fn set_keep_level(world: &mut World) {
    world.manager.game.set_keep_level()
}

/// `GameCore::clear_keep_level`.
pub(in crate::world) fn clear_keep_level(world: &mut World) {
    world.manager.game.clear_keep_level()
}

/// `GameCore::keep_level`.
pub(in crate::world) fn keep_level(world: &mut World) -> i16 {
    world.manager.game.keep_level()
}

/// `world::transit::goto::warp_to_jade_snake_grove`.
pub(in crate::world) fn warp_to_jade_snake_grove(
    world: &mut World,
    node: NodePropRef,
    marker: MarkerId,
) {
    bt_game_core::world::transit::goto::warp_to_jade_snake_grove(world, node, marker)
}

/// `world::transit::goto::warp_from_temple`.
pub(in crate::world) fn warp_from_temple(world: &mut World, node: NodePropRef, marker: MarkerId) {
    bt_game_core::world::transit::goto::warp_from_temple(world, node, marker)
}

/// `func_800A7B18`: stores the warp's kind (the kind's byte widens to the setter's `u32`).
pub(in crate::world) fn set_warp_kind(world: &mut World, kind: WarpKind) {
    world.manager.game.warp.set_kind(u32::from(kind.0));
}

/// `world::transit::goto::empty_warp_trigger`: the game's empty trigger body, which takes neither the node nor the marker.
pub(in crate::world) fn empty_warp_trigger(
    _world: &mut World,
    node: NodePropRef,
    marker: MarkerId,
) {
    bt_game_core::world::transit::goto::empty_warp_trigger(node, marker);
}
