use bt_game_core::actors::player::api::main_player;

use crate::world::World;

/// `func_80090128`. Rule (D-2): the original answers `int` 0 or 1, the trait asks for a `bool`: non-zero is true.
pub(in crate::world) fn main_player_present(world: &mut World) -> bool {
    main_player::main_player_present(world) != 0
}
