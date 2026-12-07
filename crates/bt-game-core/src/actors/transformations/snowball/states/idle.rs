//! The snowball's idle (`bs/snowball.c`, state 0x17D), with the transitions to the roll, the
//! jump, the fall and the first person.
use super::{
    IDLE_ANIMATION, SnowballBounds, apply_stick_speed, enter_snowball_session, ground_next_state,
    leave_snowball_session, play_loop_smooth, row, set_turning, snowball_interrupt,
    update_snowball_session,
};
use crate::actors::player::{
    PlayerAnimUpdateMode, PlayerPhysicsMode, PlayerSlot, PlayerStateId, StateHook, StateScript,
    TurnMode, YawUpdateMode,
};

/// The idle's exit (`func_80800DB0_bssnowball`; `func_80090A2C()` gets the player): the blink
/// stops, then the session's leave.
#[doc(alias = "func_80800DB0_bssnowball")]
pub fn idle_exit<W: SnowballBounds>(world: &mut W, player: PlayerSlot) {
    world.stop_blink(player);
    leave_snowball_session(world, player);
}

/// The idle's enter (`func_80800DD8_bssnowball`; declared `int` without a `return`: nothing):
/// the idle's animation looped, standing still, blinking.
#[doc(alias = "func_80800DD8_bssnowball")]
pub fn idle_enter<W: SnowballBounds>(world: &mut W, player: PlayerSlot) {
    enter_snowball_session(world, player);
    play_loop_smooth(world, player, IDLE_ANIMATION, 1.2);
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

/// The idle's update (`func_80800E4C_bssnowball`): the stick's speed, the fall, the roll when the
/// stick asks for speed, the ground's choices (first person, jump, the flags').
#[doc(alias = "func_80800E4C_bssnowball")]
pub fn idle_update<W: SnowballBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    apply_stick_speed(world, player, true);
    world.align_to_floor(player);
    if world.player(player).is_falling_far() {
        next = PlayerStateId::SNOWBALL_FALL;
    }
    if world.player(player).physics.target_speed() > 0.0 {
        next = PlayerStateId::SNOWBALL_ROLL;
    }
    let asked = ground_next_state(world, player, next);
    next = world.state_from_flags(player, asked);
    update_snowball_session(world, player);
    world.set_state(player, next);
}

/// The idle's row of the state table (`bssnowball_entrypoint_11`; the table has three trailing
/// zero words, unread).
#[doc(alias = "bssnowball_entrypoint_11")]
pub fn idle_hook<W: SnowballBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        idle_exit,
        idle_enter,
        idle_update,
        snowball_interrupt,
    )
}
