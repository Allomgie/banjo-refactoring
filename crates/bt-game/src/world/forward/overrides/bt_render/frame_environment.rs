use crate::world::World;

/// `func_800A8184`. Rule: i16 to bool: non-zero is true.
pub(in crate::world) fn game_is_paused(world: &mut World) -> bool {
    crate::session::game_mode(world) != 0
}

/// `func_800EA358`. Rule: i16 to bool: non-zero is true.
pub(in crate::world) fn world_is_drawn(world: &mut World) -> bool {
    world.manager.draw_enabled() != 0
}
