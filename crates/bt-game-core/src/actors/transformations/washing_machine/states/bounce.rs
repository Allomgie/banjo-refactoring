//! The washing machine's bounce (`bs/washer.c`, state 0x8E): the hurt bounce.

use super::{
    BOUNCE_ANIMATION, WasherBounds, apply_stick_speed, enter_washer_session, leave_washer_session,
    row, washer_interrupt,
};
use crate::actors::player::{PlayerSlot, PlayerStateId, StateHook, StateScript};

/// The animation's range end and timer of the bounce, the floats the original passes as bit
/// patterns through an `int` (G3).
const BOUNCE_RANGE_END: f32 = 0.5128;
const BOUNCE_TIMER: f32 = 0.1026;
/// The knock's mode.
const BOUNCE_MODE: i32 = 2;

/// The bounce's exit (`func_80801294_bswasher`; `_babounce_entrypoint_3()` gets the player).
#[doc(alias = "func_80801294_bswasher")]
pub fn bounce_exit<W: WasherBounds>(world: &mut W, player: PlayerSlot) {
    world.end_knockback(player);
    leave_washer_session(world, player);
}

/// The bounce's enter (`func_808012BC_bswasher`): the knock of mode 2, the animation and its
/// timer.
#[doc(alias = "func_808012BC_bswasher")]
pub fn bounce_enter<W: WasherBounds>(world: &mut W, player: PlayerSlot) {
    enter_washer_session(world, player);
    world.start_knockback(player, BOUNCE_MODE);
    world.play_knockback_animation(player, BOUNCE_ANIMATION, BOUNCE_RANGE_END);
    world
        .player_mut(player)
        .animation
        .controller_mut()
        .set_animation_timer(BOUNCE_TIMER);
}

/// The bounce's update (`func_80801314_bswasher`; declared `int` without a `return`: nothing): in
/// the air the stick sets the speed; when it is done, the idle. The session's update does not run
/// (reproduced).
#[doc(alias = "func_80801314_bswasher")]
pub fn bounce_update<W: WasherBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    if world.knocked_into_air(player) {
        apply_stick_speed(world, player);
    }
    if world.knockback_done(player) {
        next = PlayerStateId::WASHER_IDLE;
    }
    world.set_state(player, next);
}

/// The bounce's row of the state table (`bswasher_entrypoint_7`).
#[doc(alias = "bswasher_entrypoint_7")]
pub fn bounce_hook<W: WasherBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        bounce_exit,
        bounce_enter,
        bounce_update,
        washer_interrupt,
    )
}
