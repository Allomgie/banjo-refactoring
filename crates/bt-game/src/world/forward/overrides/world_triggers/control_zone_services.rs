use bt_game_core::actors::framework::ActorIndex;
use bt_game_core::actors::framework::animation::playback::{self, AnimationIndex};
use bt_game_core::actors::framework::player_sense;
use bt_game_core::actors::player::PlayerSlot;
use bt_game_core::actors::player::api::main_player;
use bt_game_core::actors::player::api::queries;
use bt_game_core::actors::player::collision::queries as surface;

use crate::world::World;

/// `func_80090128`. Rule (D-2): the original answers `int` 0 or 1, the trait asks for a `bool`: non-zero is true.
pub(in crate::world) fn main_player_present(world: &mut World) -> bool {
    main_player::main_player_present(world) != 0
}

/// `func_800F6438`. Rule (D-2): as above, for a slot.
pub(in crate::world) fn is_present(world: &mut World, player: PlayerSlot) -> bool {
    queries::is_present(world, player) != 0
}

/// `func_80101FDC`. Rule (D-4): the state is the animation index (C's `int` to unsigned).
pub(in crate::world) fn start_state(world: &mut World, actor: ActorIndex, state: i32) {
    playback::start_animation(world, actor, AnimationIndex(state as u32));
}

/// `func_800F56AC`. Rule (D-8): the surface kind is the original's `int`.
pub(in crate::world) fn medium_of(world: &mut World, player: PlayerSlot) -> i32 {
    surface::surface_kind(world, player).0
}

/// `func_8010CD28`.
pub(in crate::world) fn yaw_to_player(world: &mut World, actor: ActorIndex) -> f32 {
    player_sense::yaw_to_player(&world.framework, actor)
}
