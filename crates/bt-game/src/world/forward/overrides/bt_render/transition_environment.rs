use crate::world::World;

/// `func_800EA05C`. Rule: MapId unwraps to u16; u16 widens to i32.
pub(in crate::world) fn current_map(world: &mut World) -> i32 {
    i32::from(world.manager.current_map().0)
}

/// `func_80090684`. Rule: bool to i32.
pub(in crate::world) fn set_player_control_locked(world: &mut World, locked: bool) {
    bt_game_core::actors::player::api::main_player::main_player_set_held(world, i32::from(locked));
}

/// `func_800EA334`. Rule: bool to i32.
pub(in crate::world) fn set_world_update_enabled(world: &mut World, enabled: bool) {
    world.manager.set_update_enabled(i32::from(enabled));
}

/// `func_800EA34C`. Rule: bool to i32.
pub(in crate::world) fn set_world_draw_enabled(world: &mut World, enabled: bool) {
    world.manager.set_draw_enabled(i32::from(enabled));
}
