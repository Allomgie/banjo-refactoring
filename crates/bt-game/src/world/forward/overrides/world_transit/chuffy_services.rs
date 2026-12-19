use bt_game_core::actors::framework::ActorIndex;
use bt_game_core::actors::framework::animation::playback::{self, AnimationIndex};
use bt_game_core::actors::framework::draw;
use bt_game_core::actors::player::ControlLock;
use bt_game_core::actors::player::api::main_player;
use bt_game_core::world::scene::DrawLayerMask;

use crate::world::World;

/// `func_8010A828`. Rule (D-3): the original's classes are an `int` mask of the eight draw layers; the port's mask is the byte.
pub(in crate::world) fn set_target_classes(world: &mut World, actor: ActorIndex, classes: u32) {
    draw::set_target_classes(&mut world.framework, actor, DrawLayerMask(classes as u8));
}

/// `func_80102424`. Rule (D-4): the original's state is an `int` the animation index takes as it is (C's conversion to unsigned).
pub(in crate::world) fn set_actor_state(world: &mut World, actor: ActorIndex, state: i32) {
    playback::play_animation(world, actor, AnimationIndex(state as u32));
}

/// `func_80090708`. Rule (D-5): the lock is the original's `int` kept in the port's byte (`ControlLock` has four values).
pub(in crate::world) fn set_main_player_control_lock(world: &mut World, lock: i32) {
    main_player::set_main_player_control_lock(world, ControlLock(lock as u8));
}
