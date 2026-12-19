use bt_game_core::actors::player::lifecycle::handover;

use crate::world::World;

/// `func_8009E9A0`.
pub(in crate::world) fn player_level_entered(world: &mut World) {
    handover::level_entered(world);
}
