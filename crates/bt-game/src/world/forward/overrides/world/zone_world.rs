use crate::world::World;
use bt_core::math::vec3::Vec3;
use bt_game_core::world::spatial::*;

/// `world::spatial::zones::reset_zone_bounds`.
pub(in crate::world) fn reset_zone_bounds(world: &mut World) {
    bt_game_core::world::spatial::zones::reset_zone_bounds(world)
}

/// `world::spatial::zones::sort_zone_volumes`.
pub(in crate::world) fn sort_zone_volumes(world: &mut World) {
    bt_game_core::world::spatial::zones::sort_zone_volumes(world)
}

/// `world::spatial::zones::merge_zone_groups`.
pub(in crate::world) fn merge_zone_groups(world: &mut World) {
    bt_game_core::world::spatial::zones::merge_zone_groups(world)
}

/// `world::spatial::zones::finish_zone_bounds`.
pub(in crate::world) fn finish_zone_bounds(world: &mut World) {
    bt_game_core::world::spatial::zones::finish_zone_bounds(world)
}

/// `ZoneBounds::sound_area_set`.
pub(in crate::world) fn sound_area_set(world: &mut World, group: i32) -> i32 {
    world.spatial.zones.sound_area_set(group)
}

/// `ZoneBounds::sound_area_has_reverb`.
pub(in crate::world) fn sound_area_has_reverb(world: &mut World, group: i32) -> bool {
    world.spatial.zones.sound_area_has_reverb(group)
}

/// `ZoneBounds::in_sound_area`.
pub(in crate::world) fn in_sound_area(
    world: &mut World,
    position: &Vec3,
    cursor: &mut ZoneCursor,
) -> bool {
    world.spatial.zones.in_sound_area(position, cursor)
}

/// `world::spatial::zone_bounds::allocate_zone_bounds`.
pub(in crate::world) fn allocate_zone_bounds(world: &mut World) {
    bt_game_core::world::spatial::zone_bounds::allocate_zone_bounds(world)
}

/// `world::spatial::zone_bounds::release_zone_bounds`.
pub(in crate::world) fn release_zone_bounds(world: &mut World) {
    bt_game_core::world::spatial::zone_bounds::release_zone_bounds(world)
}

/// `world::spatial::zone_bounds::merge_overlapping_groups`.
pub(in crate::world) fn merge_overlapping_groups(world: &mut World) {
    bt_game_core::world::spatial::zone_bounds::merge_overlapping_groups(world)
}

/// `world::spatial::zone_bounds::close_zone_groups`.
pub(in crate::world) fn close_zone_groups(world: &mut World) {
    bt_game_core::world::spatial::zone_bounds::close_zone_groups(world)
}

/// `func_800CB9AC`: the zone bounds' part of a map's end.
pub(in crate::world) fn end_zone_bounds(world: &mut World) {
    world.spatial.zones.end_map();
}
