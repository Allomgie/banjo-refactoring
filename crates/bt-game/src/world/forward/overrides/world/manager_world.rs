use crate::world::World;
use bt_game_core::world::manager::*;

/// `world::manager::map_has`.
pub(in crate::world) fn map_has(world: &mut World, options: MapOptions) -> bool {
    bt_game_core::world::manager::map_has(world, options)
}

/// `world::manager::map_change::load_map`.
pub(in crate::world) fn load_map(
    world: &mut World,
    map: MapId,
    entrance: i32,
    reload_level: bool,
    reset_game: bool,
) {
    bt_game_core::world::manager::map_change::load_map(
        world,
        map,
        entrance,
        reload_level,
        reset_game,
    )
}

/// `world::manager::map_change::unload_map`.
pub(in crate::world) fn unload_map(world: &mut World, flush: bool) {
    bt_game_core::world::manager::map_change::unload_map(world, flush)
}

/// `world::manager::map_change::change_map`.
pub(in crate::world) fn change_map(world: &mut World, mode: i16) {
    bt_game_core::world::manager::map_change::change_map(world, mode)
}

/// `world::manager::environment_markers::load_environment_markers`.
pub(in crate::world) fn load_environment_markers(world: &mut World) {
    bt_game_core::world::manager::environment_markers::load_environment_markers(world)
}

/// `world::manager::environment_markers::leave_environment_markers`.
pub(in crate::world) fn leave_environment_markers(world: &mut World) {
    bt_game_core::world::manager::environment_markers::leave_environment_markers(world)
}

/// `world::manager::level::enter_level`.
pub(in crate::world) fn enter_level(world: &mut World, map: MapId, entrance: i32) {
    bt_game_core::world::manager::level::enter_level(world, map, entrance)
}

/// `world::manager::level::leave_level`.
pub(in crate::world) fn leave_level(world: &mut World) {
    bt_game_core::world::manager::level::leave_level(world)
}

/// `world::manager::map_load::prepare_map`.
pub(in crate::world) fn prepare_map(world: &mut World, map: MapId) {
    bt_game_core::world::manager::map_load::prepare_map(world, map)
}

/// `world::manager::level::set_level_from_map`.
pub(in crate::world) fn set_level_from_map(world: &mut World, map: MapId) -> LevelId {
    bt_game_core::world::manager::level::set_level_from_map(world, map)
}

/// `world::manager::map_load::release_map`.
pub(in crate::world) fn release_map(world: &mut World, save_settings: bool) {
    bt_game_core::world::manager::map_load::release_map(world, save_settings)
}

/// `D_8012762C`: the level (state).
pub(in crate::world) fn current_level(world: &World) -> LevelId {
    world.manager.level
}

/// `func_800EA358`: the draw switch's halfword (`D_80132DCC`).
pub(in crate::world) fn draw_switch(world: &World) -> i16 {
    world.manager.draw_enabled()
}

/// `D_80127630`: the game block (state).
pub(in crate::world) fn game(world: &World) -> &GameCore {
    &world.manager.game
}

/// `D_80127630`: the game block, to change.
pub(in crate::world) fn game_mut(world: &mut World) -> &mut GameCore {
    &mut world.manager.game
}
