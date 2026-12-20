use crate::world::World;
use bt_assets::level::stream::Reader;
use bt_core::math::vec3::{IntVec3, Vec3};
use bt_game_core::actors::framework::props::{NodePropRef, PropRange};
use bt_game_core::actors::framework::world::PropChange;
use bt_game_core::world::spatial::grid::GridLayout;
use bt_game_core::world::spatial::nearest_prop::{FoundProp, PropFilter, SearchKind};
use bt_game_core::world::spatial::*;

/// `world::spatial::prop_search::nearest_prop_position_by_id_flat`.
pub(in crate::world) fn nearest_prop_position_by_id_flat(
    world: &mut World,
    id: i32,
    reference: &Vec3,
) -> Option<Vec3> {
    bt_game_core::world::spatial::prop_search::nearest_prop_position_by_id_flat(
        world, id, reference,
    )
}

/// `world::spatial::prop_search::prop_with_value`.
pub(in crate::world) fn prop_with_value(
    world: &mut World,
    value: u32,
) -> Option<(NodePropRef, CubeRef)> {
    bt_game_core::world::spatial::prop_search::prop_with_value(world, value)
}

/// `world::spatial::grid::init_cube_grid`.
pub(in crate::world) fn init_cube_grid(world: &mut World) {
    bt_game_core::world::spatial::grid::init_cube_grid(world)
}

/// `world::spatial::grid::free_cube_grid`.
pub(in crate::world) fn free_cube_grid(world: &mut World) {
    bt_game_core::world::spatial::grid::free_cube_grid(world)
}

/// `world::spatial::grid::read_cubes`.
pub(in crate::world) fn read_cubes(world: &mut World, setup: &mut Reader) {
    bt_game_core::world::spatial::grid::read_cubes(world, setup)
}

/// `world::spatial::grid::read_cube_extras`.
pub(in crate::world) fn read_cube_extras(world: &mut World, setup: &mut Reader) {
    bt_game_core::world::spatial::grid::read_cube_extras(world, setup)
}

/// `world::spatial::grid::count_layer_nodes`.
pub(in crate::world) fn count_layer_nodes(world: &mut World) {
    bt_game_core::world::spatial::grid::count_layer_nodes(world)
}

/// `world::spatial::nearest_prop::consider_cube_for_search`.
pub(in crate::world) fn consider_cube_for_search(world: &mut World, cube: CubeRef) {
    bt_game_core::world::spatial::nearest_prop::consider_cube_for_search(world, cube)
}

/// `world::spatial::cube_grid::free_cube_grid_storage`.
pub(in crate::world) fn free_cube_grid_storage(world: &mut World) {
    bt_game_core::world::spatial::cube_grid::free_cube_grid_storage(world)
}

/// `world::spatial::cube_grid::finish_cubes`.
pub(in crate::world) fn finish_cubes(world: &mut World) {
    bt_game_core::world::spatial::cube_grid::finish_cubes(world)
}

/// `world::spatial::cube_grid::collect_zones_in_cubes`.
pub(in crate::world) fn collect_zones_in_cubes(world: &mut World) {
    bt_game_core::world::spatial::cube_grid::collect_zones_in_cubes(world)
}

/// The range of a cube's node props (the cube's first two halfwords).
pub(in crate::world) fn node_range(world: &World, cube: CubeRef) -> PropRange {
    world.spatial.grid.cube(cube).nodes
}

/// The range of a cube's node props, to change.
pub(in crate::world) fn node_range_mut(world: &mut World, cube: CubeRef) -> &mut PropRange {
    &mut world.spatial.grid.cube_mut(cube).nodes
}

/// The range of a cube's props (the cube's last two halfwords).
pub(in crate::world) fn prop_range(world: &World, cube: CubeRef) -> PropRange {
    world.spatial.grid.cube(cube).props
}

/// The range of a cube's props, to change.
pub(in crate::world) fn prop_range_mut(world: &mut World, cube: CubeRef) -> &mut PropRange {
    &mut world.spatial.grid.cube_mut(cube).props
}

/// D-4a-12: a seam for the oracle adapters, which log the pool's changes; the game itself keeps no record.
pub(in crate::world) fn prop_range_change(_world: &mut World, _cube: CubeRef, _change: PropChange) {
}

/// `func_800BE52C`, `func_800BE554`, `func_800BE58C`: the grid's shape (state).
pub(in crate::world) fn grid_layout(world: &World) -> GridLayout {
    let grid = &world.spatial.grid;
    GridLayout {
        min: grid.min,
        max: grid.max,
        dimensions: grid.dimensions,
        strides: grid.strides,
        cube_count: grid.cube_count,
    }
}

/// `D_80128458`: the cubes around the last position that have nodes (state).
pub(in crate::world) fn nearby_node_cube(world: &World, index: usize) -> Option<CubeRef> {
    world.spatial.nearby_node_cubes.get(index).copied()
}

/// `func_800EB860`.
pub(in crate::world) fn set_prop_filter(
    world: &mut World,
    filter: Option<PropFilter<World>>,
    argument: i32,
) {
    world.spatial.search.set_filter(filter, argument);
}

/// `func_800EB874`.
pub(in crate::world) fn clear_prop_filter(world: &mut World) {
    world.spatial.search.clear_filter();
}

/// `func_800EB880`.
pub(in crate::world) fn begin_nearest_prop_search(
    world: &mut World,
    origin: &IntVec3,
    kind: SearchKind,
    radius: u32,
) {
    world.spatial.search.begin(origin, kind, radius);
}

/// `func_800EBB30`.
pub(in crate::world) fn nearest_prop_found(world: &mut World) -> Option<FoundProp> {
    world.spatial.search.found()
}

/// `world::spatial::cube_grid::read_cube_extra_section`.
pub(in crate::world) fn read_cube_extra_section(world: &mut World, setup: &mut Reader) {
    bt_game_core::world::spatial::cube_grid::read_cube_extra_section(world, setup);
}

/// `func_800D2E4C`: frees the layers' node counts.
pub(in crate::world) fn free_layer_counts(world: &mut World) {
    world.spatial.free_layer_counts();
}

/// `func_800D2E90`: whether a layer has node props.
pub(in crate::world) fn layer_has_nodes(world: &mut World, layer: i32) -> bool {
    world.spatial.layer_has_nodes(layer)
}
