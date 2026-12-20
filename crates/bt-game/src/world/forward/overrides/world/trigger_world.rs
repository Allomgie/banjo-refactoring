use crate::world::World;
use bt_game_core::world::triggers::*;

/// `world::triggers::collect_trigger_kinds`.
pub(in crate::world) fn collect_trigger_kinds(world: &mut World) {
    bt_game_core::world::triggers::collect_trigger_kinds(world)
}

/// `func_800CE2DC`.
pub(in crate::world) fn init_trigger_kinds(world: &mut World) {
    world.triggers.init_kinds();
}

/// `func_800D5424`: the camera path of a selector; it reads no state, so the world is not passed on.
pub(in crate::world) fn camera_path_of_selector(_world: &mut World, selector: i32) -> i32 {
    bt_game_core::world::triggers::camera_path_of_selector(selector)
}

/// `func_800D542C`: as `camera_path_of_selector`.
pub(in crate::world) fn camera_path_node_id(_world: &mut World, path: i32) -> i32 {
    bt_game_core::world::triggers::camera_path_node_id(path)
}
