//! The locked state (`bsbswim_entrypoint_9`): held by a control lock, back to the idle when it
//! is released.

use super::*;
use crate::actors::player::ControlLock;

/// The locked state's enter hook (`func_80801428_bsbswim`): the tread's animation, the modes, no
/// velocity, no swim speed, the session, facing the lock's target, no first person.
#[doc(alias = "func_80801428_bsbswim")]
pub fn enter<W: DiveBounds>(world: &mut W, player: PlayerSlot) {
    let settings = world.animation_settings();
    world
        .player_mut(player)
        .animation
        .play_loop_smooth(&settings, idle::TREAD_ANIMATION, 2.0);
    set_swim_modes(world, player);
    world.player_mut(player).physics.set_target_velocity(None);
    world.set_swim_speed(player, 0.0);
    world.player_mut(player).physics.set_velocity(None);
    enter_dive_session(world, player);
    world.face_control_lock_target(player);
    world.swim_first_person(player, false);
}

/// The locked state's update hook (`func_808014A0_bsbswim`): facing the lock's target, the rest's
/// state out of water, the idle when no lock is left.
#[doc(alias = "func_808014A0_bsbswim")]
pub fn update<W: DiveBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    world.face_control_lock_target(player);
    if !world.in_water(player) {
        next = PlayerStateId::REST_LISTENING;
    }
    if world.control_lock_top(player) == ControlLock::NONE {
        next = PlayerStateId::DIVE_IDLE;
    }
    world.set_state(player, next);
}

/// The locked state's exit hook (`func_808014F8_bsbswim`): the first person's mode back, the
/// session's end.
#[doc(alias = "func_808014F8_bsbswim")]
pub fn exit<W: DiveBounds>(world: &mut W, player: PlayerSlot) {
    world.swim_first_person(player, true);
    leave_dive_session(world, player);
}

/// The locked state's table (`D_80801EF0_bsbswim`, `bsbswim_entrypoint_9`).
#[doc(alias = "bsbswim_entrypoint_9")]
#[must_use]
pub fn hook<W: DiveBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        exit::<W>,
        enter::<W>,
        update::<W>,
        answer_interrupt_hook::<W>,
    )
}
