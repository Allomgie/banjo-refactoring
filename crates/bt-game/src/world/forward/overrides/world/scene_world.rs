use crate::world::World;

/// `func_800BEC1C`: whether the map has environment zones, the original's non-null check of the zone set.
pub(in crate::world) fn map_has_zones(world: &mut World) -> bool {
    world.scene.map.zones().is_some()
}
