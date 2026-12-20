use crate::world::World;

/// `func_800BEC1C`: the map's zone set; the set's number is the trait's `i32` (a zone set is a ROM address word, below 2^31).
pub(in crate::world) fn zone_set(world: &mut World) -> Option<i32> {
    world.scene.map.zones().map(|zones| {
        i32::try_from(zones.0).expect("map zones: the zone set's number is below 2^31")
    })
}
