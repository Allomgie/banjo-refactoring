//! The washing machine's walk (`bs/washer.c`, state 0x33): a looping sound pitched by the speed.

use super::{
    JUMP_BUTTON, SHOT_BUTTON, WALK_ANIMATION, WasherBounds, apply_stick_speed,
    enter_washer_session, leave_washer_session, play_loop_smooth, row, set_turning,
    set_walk_source, sounds, update_washer_session, walk_source, washer_interrupt,
};
use crate::actors::player::input::stick::StickZone;
use crate::actors::player::state_machine::drone::DroneRequest;
use crate::actors::player::{
    PlayerAnimUpdateMode, PlayerPhysicsMode, PlayerSlot, PlayerStateId, StateHook, StateScript,
    TurnMode, YawUpdateMode,
};
use bt_core::math::scalar::remap_clamped;

/// Stops the walk's sound and forgets its source (`func_80800F1C_bswasher`, K&R).
#[doc(alias = "func_80800F1C_bswasher")]
pub fn stop_walk_sound<W: WasherBounds>(world: &mut W, player: PlayerSlot) {
    if let Some(source) = walk_source(&world.player(player).scratch) {
        world.finish_source(source);
        set_walk_source(&mut world.player_mut(player).scratch, None);
    }
}

/// Starts the walk's sound (`func_80800F54_bswasher`).
#[doc(alias = "func_80800F54_bswasher")]
pub fn start_walk_sound<W: WasherBounds>(world: &mut W, player: PlayerSlot) {
    let source = world.start_source(player, None, sounds::WALK_SOUND);
    set_walk_source(
        &mut world.player_mut(player).scratch,
        (!source.is_none()).then_some(source),
    );
}

/// Puts the walk's sound at the player and pitches it by the speed (`func_80800F88_bswasher`,
/// K&R).
#[doc(alias = "func_80800F88_bswasher")]
pub fn follow_walk_sound<W: WasherBounds>(world: &mut W, player: PlayerSlot) {
    if let Some(source) = walk_source(&world.player(player).scratch) {
        let block = world.player(player);
        let speed = block.physics.horizontal_speed();
        let position = block.position.get();
        world.set_source_position(source, &position);
        let pitch = remap_clamped(speed, 0.0, 900.0, 0.9, 1.2);
        world.set_source_pitch(source, pitch);
    }
}

/// The walk's exit (`func_8080100C_bswasher`).
#[doc(alias = "func_8080100C_bswasher")]
pub fn walk_exit<W: WasherBounds>(world: &mut W, player: PlayerSlot) {
    stop_walk_sound(world, player);
    leave_washer_session(world, player);
}

/// The walk's enter (`func_80801034_bswasher`): the walk's animation looped, its duration scaled
/// by the speed (0.3 to 1.5 over 30 to 900), the sound.
#[doc(alias = "func_80801034_bswasher")]
pub fn walk_enter<W: WasherBounds>(world: &mut W, player: PlayerSlot) {
    enter_washer_session(world, player);
    play_loop_smooth(world, player, WALK_ANIMATION, 1.0);
    world.set_modes(
        player,
        PlayerAnimUpdateMode::SCALE_TO_HORIZONTAL_SPEED,
        YawUpdateMode(3),
        TurnMode(1),
        PlayerPhysicsMode(0xE),
    );
    let block = world.player_mut(player);
    block.animation.set_duration_range(0.3, 1.5);
    block.animation.set_speed_range(30.0, 900.0, 0.7, 0.3);
    block.animation.set_duration_scale(1.0);
    set_turning(world, player);
    start_walk_sound(world, player);
}

/// The walk's update (`func_808010DC_bswasher`): the stick sets the speed; the dead zone stops
/// (the idle); a fall, the jump, the shot and a slide ask for their states, the last asked wins.
#[doc(alias = "func_808010DC_bswasher")]
pub fn walk_update<W: WasherBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    follow_walk_sound(world, player);
    world.align_to_floor(player);
    apply_stick_speed(world, player);
    if world.player(player).stick.zone() == StickZone::Dead {
        next = PlayerStateId::WASHER_IDLE;
    }
    if world.player(player).is_falling_far() {
        next = PlayerStateId::WASHER_FALL;
    }
    if world.button_pressed(player, JUMP_BUTTON) {
        next = PlayerStateId::WASHER_JUMP;
    }
    if world.button_pressed(player, SHOT_BUTTON) {
        next = PlayerStateId::WASHER_SHOOT;
    }
    if world.player(player).slip_requested() {
        next = world.request_drone(player, DroneRequest::Slide);
    }
    update_washer_session(world, player);
    world.set_state(player, next);
}

/// The walk's row of the state table (`bswasher_entrypoint_5`).
#[doc(alias = "bswasher_entrypoint_5")]
pub fn walk_hook<W: WasherBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(script, walk_exit, walk_enter, walk_update, washer_interrupt)
}
