use bt_game_core::collectibles::map_setup;
use bt_game_core::world::manager::MapId;

use crate::world::World;

/// `_gccollectDll_entrypoint_6`: the port's function stores the current map's collectibles, the map is the trait's own.
pub(in crate::world) fn store_map_collectibles(world: &mut World, _map: MapId, data: &mut Vec<u8>) {
    map_setup::store_map_collectibles(world, data);
}

/// `_gccollectDll_entrypoint_7`: as the store.
pub(in crate::world) fn restore_map_collectibles(
    world: &mut World,
    _map: MapId,
    data: &[u8],
) -> usize {
    map_setup::restore_map_collectibles(world, data)
}
