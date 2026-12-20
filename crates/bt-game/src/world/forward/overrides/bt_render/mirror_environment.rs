use crate::world::World;

/// `func_800EA05C`. Rule: MapId unwraps to u16; u16 widens to i32.
pub(in crate::world) fn current_map(world: &mut World) -> i32 {
    i32::from(world.manager.current_map().0)
}
