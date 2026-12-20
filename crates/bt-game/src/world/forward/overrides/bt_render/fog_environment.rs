use crate::world::World;
use bt_game_core::actors::player::PlayerSlot;

/// `func_800EA05C`. Rule: MapId unwraps to u16; u16 widens to i32.
pub(in crate::world) fn current_map(world: &mut World) -> i32 {
    i32::from(world.manager.current_map().0)
}

/// `func_800F6BE4`. Rule: PlayerSlot wraps i32.
pub(in crate::world) fn player_in_use(world: &mut World, player: i32) -> bool {
    world.players.in_use(PlayerSlot(player))
}
