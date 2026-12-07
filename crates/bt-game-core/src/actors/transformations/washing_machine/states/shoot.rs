//! The washing machine's laundry shot (`bs/washer.c`, state 0x38), the third-person one.

use super::{
    SHOT_ANIMATION, SHOT_BUTTON, SHOT_SOUND, SHOT_VOICE, SHOT_VOLUME, WasherBounds,
    enter_washer_session, leave_washer_session, play_once_smooth, row, set_turning,
    washer_interrupt,
};
use crate::actors::player::input::stick::StickZone;
use crate::actors::player::{
    PlayerAnimUpdateMode, PlayerPhysicsMode, PlayerSlot, PlayerStateId, StateHook, StateScript,
    TurnMode, YawUpdateMode,
};
use crate::actors::transformations::washing_machine::component::shoot_laundry;

/// The animation time at which the laundry leaves, and after which the player may act again.
const SHOT_MARK: f32 = 0.1309;
const SHOT_FREE: f32 = 0.8;
/// How much of the target speed the shot keeps: the factor over the frame time.
const SPEED_KEPT: f32 = 0.028;

/// The shot's exit (`func_80801B10_bswasher`; the session's leave gets no argument).
#[doc(alias = "func_80801B10_bswasher")]
pub fn shoot_exit<W: WasherBounds>(world: &mut W, player: PlayerSlot) {
    leave_washer_session(world, player);
}

/// The shot's enter (`func_80801B30_bswasher`; declared `int` without a `return`: nothing): the
/// shot's animation played once, the yaw held.
#[doc(alias = "func_80801B30_bswasher")]
pub fn shoot_enter<W: WasherBounds>(world: &mut W, player: PlayerSlot) {
    enter_washer_session(world, player);
    play_once_smooth(world, player, SHOT_ANIMATION, 0.8);
    world.set_modes(
        player,
        PlayerAnimUpdateMode::NORMAL,
        YawUpdateMode(3),
        TurnMode(2),
        PlayerPhysicsMode(2),
    );
    set_turning(world, player);
    let yaw = &mut world.player_mut(player).yaw;
    let held = yaw.get();
    yaw.set_ideal(held);
}

/// The shot's update (`func_80801BA4_bswasher`): the target speed is scaled down; at the mark the
/// laundry leaves with its two sounds and the turn mode 1; when the animation has stopped the
/// idle; after 0.8 the walk (stick) or a new shot (Z).
#[doc(alias = "func_80801BA4_bswasher")]
pub fn shoot_update<W: WasherBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    let speed = world.player(player).physics.target_speed();
    let scale = SPEED_KEPT / world.frame_time().delta();
    world
        .player_mut(player)
        .physics
        .set_target_speed(scale * speed);
    if world.player(player).animation.is_at(SHOT_MARK) {
        world.play_sound_random_pitch(player, SHOT_SOUND, 1.05, 1.15, SHOT_VOLUME);
        world.play_sound_random_pitch(player, SHOT_VOICE, 0.85, 0.95, SHOT_VOLUME);
        shoot_laundry(world, player);
        world.player_mut(player).turn_control.set_mode(TurnMode(1));
    }
    if world.player(player).animation.is_stopped() {
        next = PlayerStateId::WASHER_IDLE;
    }
    if world.player(player).animation.timer() > SHOT_FREE {
        if world.player(player).stick.zone() != StickZone::Dead {
            next = PlayerStateId::WASHER_WALK;
        }
        if world.button_pressed(player, SHOT_BUTTON) {
            next = PlayerStateId::WASHER_SHOOT;
        }
    }
    world.set_state(player, next);
}

/// The shot's row of the state table (`bswasher_entrypoint_11`; the original's table has three
/// trailing zero words beyond the four entries, which nothing reads).
#[doc(alias = "bswasher_entrypoint_11")]
pub fn shoot_hook<W: WasherBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        shoot_exit,
        shoot_enter,
        shoot_update,
        washer_interrupt,
    )
}
