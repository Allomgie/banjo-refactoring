use crate::world::World;
use bt_core::math::vec3::Vec3;
use bt_game_core::actors::framework::world::AssetRef;
use bt_game_core::actors::player::PlayerSlot;
use bt_game_core::world::spatial::floor_query::FloorTriangle;
use bt_game_core::world::spatial::world_bounds::WorldBoundsCheck;
use bt_game_core::world::spatial::*;

/// `world::spatial::map_sections::section_segment_hit`.
pub(in crate::world) fn section_segment_hit(
    world: &mut World,
    section: i32,
    from: &Vec3,
    to: &mut Vec3,
    normal: &mut Vec3,
    skip: SurfaceFlags,
) -> Option<TriangleHit> {
    bt_game_core::world::spatial::map_sections::section_segment_hit(
        world, section, from, to, normal, skip,
    )
}

/// `world::spatial::segment_query::model_segment_hit`.
pub(in crate::world) fn model_segment_hit(
    world: &mut World,
    model: &PlacedModel<'_>,
    from: &Vec3,
    to: &mut Vec3,
    normal: &mut Vec3,
    skip: SurfaceFlags,
) -> Option<TriangleHit> {
    bt_game_core::world::spatial::segment_query::model_segment_hit(
        world, model, from, to, normal, skip,
    )
}

/// `world::spatial::sphere_query::model_sweep_hit`.
#[allow(clippy::too_many_arguments)] // the trait's signature (`GeometryWorld` allows it for the same reason)
pub(in crate::world) fn model_sweep_hit(
    world: &mut World,
    model: &PlacedModel<'_>,
    from: &Vec3,
    to: &mut Vec3,
    radius: f32,
    normal: &mut Vec3,
    steps: i32,
    skip: SurfaceFlags,
) -> Option<TriangleHit> {
    bt_game_core::world::spatial::sphere_query::model_sweep_hit(
        world, model, from, to, radius, normal, steps, skip,
    )
}

/// `world::spatial::sphere_query::model_sphere_hit`.
pub(in crate::world) fn model_sphere_hit(
    world: &mut World,
    model: &PlacedModel<'_>,
    centre: &mut Vec3,
    radius: f32,
    normal: &mut Vec3,
    skip: SurfaceFlags,
) -> Option<TriangleHit> {
    bt_game_core::world::spatial::sphere_query::model_sphere_hit(
        world, model, centre, radius, normal, skip,
    )
}

/// `world::spatial::map_query::map_hit_model`.
pub(in crate::world) fn map_hit_model(world: &mut World) -> Option<AssetRef> {
    bt_game_core::world::spatial::map_query::map_hit_model(world)
}

/// `world::spatial::map_query::set_map_hit_model`.
pub(in crate::world) fn set_map_hit_model(world: &mut World, model: Option<AssetRef>) {
    bt_game_core::world::spatial::map_query::set_map_hit_model(world, model)
}

/// `world::spatial::map_query::gather_map_floor_triangles`.
pub(in crate::world) fn gather_map_floor_triangles(
    world: &mut World,
    from: &Vec3,
    to: &Vec3,
    found: &mut Vec<FloorTriangle>,
    limit: i32,
    min_normal_y: f32,
) -> i32 {
    bt_game_core::world::spatial::map_query::gather_map_floor_triangles(
        world,
        from,
        to,
        found,
        limit,
        min_normal_y,
    )
}

/// `world::spatial::map_query::map_path_is_clear`.
pub(in crate::world) fn map_path_is_clear(
    world: &mut World,
    from: &Vec3,
    to: &Vec3,
    direction: &Vec3,
    normal_y_limit: f32,
) -> bool {
    bt_game_core::world::spatial::map_query::map_path_is_clear(
        world,
        from,
        to,
        direction,
        normal_y_limit,
    )
}

/// `world::spatial::world_bounds::init_world_bounds`.
pub(in crate::world) fn init_world_bounds(world: &mut World, check: &mut WorldBoundsCheck) {
    bt_game_core::world::spatial::world_bounds::init_world_bounds(world, check)
}

/// `world::spatial::world_bounds::check_world_bounds`.
pub(in crate::world) fn check_world_bounds(
    world: &mut World,
    player: PlayerSlot,
    check: &mut WorldBoundsCheck,
) {
    bt_game_core::world::spatial::world_bounds::check_world_bounds(world, player, check)
}

/// `world::spatial::map_sections::sections_sweep_hit`.
pub(in crate::world) fn sections_sweep_hit(
    world: &mut World,
    from: &Vec3,
    to: &mut Vec3,
    radius: f32,
    normal: &mut Vec3,
    steps: i32,
    skip: SurfaceFlags,
) -> Option<TriangleHit> {
    bt_game_core::world::spatial::map_sections::sections_sweep_hit(
        world, from, to, radius, normal, steps, skip,
    )
}

/// `world::spatial::map_sections::sections_sphere_hit`.
pub(in crate::world) fn sections_sphere_hit(
    world: &mut World,
    centre: &mut Vec3,
    radius: f32,
    normal: &mut Vec3,
    skip: SurfaceFlags,
) -> Option<TriangleHit> {
    bt_game_core::world::spatial::map_sections::sections_sphere_hit(
        world, centre, radius, normal, skip,
    )
}

/// `world::spatial::map_sections::gather_section_floor_triangles`.
pub(in crate::world) fn gather_section_floor_triangles(
    world: &mut World,
    from: &Vec3,
    to: &Vec3,
    found: &mut Vec<FloorTriangle>,
    limit: i32,
    min_normal_y: f32,
) -> i32 {
    bt_game_core::world::spatial::map_sections::gather_section_floor_triangles(
        world,
        from,
        to,
        found,
        limit,
        min_normal_y,
    )
}

/// `world::spatial::map_sections::sections_path_is_clear`.
pub(in crate::world) fn sections_path_is_clear(
    world: &mut World,
    from: &Vec3,
    to: &Vec3,
    direction: &Vec3,
    normal_y_limit: f32,
) -> bool {
    bt_game_core::world::spatial::map_sections::sections_path_is_clear(
        world,
        from,
        to,
        direction,
        normal_y_limit,
    )
}
