//! The washing machine's idle (`bs/washer.c`, state 0x32), with the transitions to the walk, the
//! jump, the shot and the first person.

use super::{
    IDLE_ANIMATION, IDLE_HUM, SHOT_BUTTON, WasherBounds, enter_washer_session, ground_next_state,
    leave_washer_session, play_loop_smooth, row, set_turning, update_washer_session,
    washer_interrupt,
};
use crate::actors::player::input::stick::StickZone;
use crate::actors::player::state_machine::drone::DroneRequest;
use crate::actors::player::{
    PlayerAnimUpdateMode, PlayerPhysicsMode, PlayerSlot, PlayerStateId, StateHook, StateScript,
    TurnMode, YawUpdateMode,
};

/// The idle's exit (`func_8080142C_bswasher`; the session's leave gets no argument).
#[doc(alias = "func_8080142C_bswasher")]
pub fn idle_exit<W: WasherBounds>(world: &mut W, player: PlayerSlot) {
    leave_washer_session(world, player);
    world.stop_blink(player);
}

/// The idle's enter (`func_80801454_bswasher`; declared `int` without a `return`: nothing): the
/// idle's animation looped, standing still, blinking.
#[doc(alias = "func_80801454_bswasher")]
pub fn idle_enter<W: WasherBounds>(world: &mut W, player: PlayerSlot) {
    enter_washer_session(world, player);
    play_loop_smooth(world, player, IDLE_ANIMATION, 3.9);
    world.set_modes(
        player,
        PlayerAnimUpdateMode::NORMAL,
        YawUpdateMode(3),
        TurnMode(1),
        PlayerPhysicsMode(2),
    );
    set_turning(world, player);
    world.player_mut(player).physics.set_target_speed(0.0);
    world.start_idle_blink(player);
}

/// The idle's update (`func_808014C8_bswasher`): twice in the animation a hum; a slide, a fall,
/// the stick's walk, the ground's choices (first person, jump, the flags') and the shot win in
/// this order.
#[doc(alias = "func_808014C8_bswasher")]
pub fn idle_update<W: WasherBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    world.align_to_floor(player);
    let animation = &world.player(player).animation;
    if animation.is_at(0.1487) || animation.is_at(0.2737) {
        world.play_voice_random(player, IDLE_HUM, 0.9, 1.1, 3000, 4000);
    }
    if world.player(player).slip_requested() {
        next = world.request_drone(player, DroneRequest::Slide);
    }
    if world.player(player).is_falling_far() {
        next = PlayerStateId::WASHER_FALL;
    }
    if world.player(player).stick.zone() != StickZone::Dead {
        next = PlayerStateId::WASHER_WALK;
    }
    let asked = ground_next_state(world, player, next);
    next = world.state_from_flags(player, asked);
    if world.button_pressed(player, SHOT_BUTTON) {
        next = PlayerStateId::WASHER_SHOOT;
    }
    update_washer_session(world, player);
    world.set_state(player, next);
}

/// The idle's row of the state table (`bswasher_entrypoint_9`).
#[doc(alias = "bswasher_entrypoint_9")]
pub fn idle_hook<W: WasherBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(script, idle_exit, idle_enter, idle_update, washer_interrupt)
}
