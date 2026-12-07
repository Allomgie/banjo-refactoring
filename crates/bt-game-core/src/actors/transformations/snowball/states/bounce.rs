//! The snowball's bounce (`bs/snowball.c`, state 0x184): the hurt bounce.
use super::{
    IDLE_ANIMATION, SnowballBounds, apply_stick_speed, enter_snowball_session,
    leave_snowball_session, row, snowball_interrupt,
};
use crate::actors::player::{PlayerSlot, PlayerStateId, StateHook, StateScript};

/// The animation's range end and timer of the bounce, the floats the original passes as bit
/// patterns through an `int` (G3).
const BOUNCE_RANGE_END: f32 = 0.5128;
const BOUNCE_TIMER: f32 = 0.1026;
/// The knock's mode.
const BOUNCE_MODE: i32 = 2;

/// The bounce's exit (`func_80800C18_bssnowball`; `_babounce_entrypoint_3()` gets the player).
#[doc(alias = "func_80800C18_bssnowball")]
pub fn bounce_exit<W: SnowballBounds>(world: &mut W, player: PlayerSlot) {
    world.end_knockback(player);
    leave_snowball_session(world, player);
}

/// The bounce's enter (`func_80800C40_bssnowball`; declared `int` without a `return`: nothing):
/// the knock of mode 2, the animation and its timer.
#[doc(alias = "func_80800C40_bssnowball")]
pub fn bounce_enter<W: SnowballBounds>(world: &mut W, player: PlayerSlot) {
    enter_snowball_session(world, player);
    world.start_knockback(player, BOUNCE_MODE);
    world.play_knockback_animation(player, IDLE_ANIMATION, BOUNCE_RANGE_END);
    world
        .player_mut(player)
        .animation
        .controller_mut()
        .set_animation_timer(BOUNCE_TIMER);
}

/// The bounce's update (`func_80800C98_bssnowball`; declared `s32` without a `return`: nothing):
/// in the air the stick sets the speed (no boost); when the knock is done, the idle. The
/// session's update does not run (reproduced).
#[doc(alias = "func_80800C98_bssnowball")]
pub fn bounce_update<W: SnowballBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    if world.knocked_into_air(player) {
        apply_stick_speed(world, player, false);
    }
    if world.knockback_done(player) {
        next = PlayerStateId::SNOWBALL_IDLE;
    }
    world.set_state(player, next);
}

/// The bounce's row of the state table (`bssnowball_entrypoint_9`).
#[doc(alias = "bssnowball_entrypoint_9")]
pub fn bounce_hook<W: SnowballBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        bounce_exit,
        bounce_enter,
        bounce_update,
        snowball_interrupt,
    )
}
