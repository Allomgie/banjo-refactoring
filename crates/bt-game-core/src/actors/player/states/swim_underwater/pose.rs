//! The pose (`bsbswim_entrypoint_14`): a one-shot animation, back to the idle when it ends or on
//! swim input.

use super::*;

const POSE_ANIMATION: i32 = 0x136;

/// The pose's enter hook (`func_80801C64_bsbswim`): the session, the animation, the modes, no
/// velocity, the pitch and the roll level, the expression 1.
#[doc(alias = "func_80801C64_bsbswim")]
pub fn enter<W: DiveBounds>(world: &mut W, player: PlayerSlot) {
    enter_dive_session(world, player);
    let settings = world.animation_settings();
    world
        .player_mut(player)
        .animation
        .play_once(&settings, POSE_ANIMATION, 0.6);
    set_swim_modes(world, player);
    let this = world.player_mut(player);
    this.physics.set_target_velocity(None);
    this.physics.set_velocity(None);
    this.pitch.set_ideal(0.0);
    this.roll.set_ideal(0.0);
    world.set_expression(player, 1);
}

/// The pose's update hook (`func_80801CE4_bsbswim`): the idle when the animation has stopped or a
/// stroke is asked for.
#[doc(alias = "func_80801CE4_bsbswim")]
pub fn update<W: DiveBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    if world.player(player).animation.is_stopped() || stroke_of(world, player) != SwimStroke::None {
        next = PlayerStateId::DIVE_IDLE;
    }
    world.set_state(player, next);
}

/// The pose's table (`D_80801F98_bsbswim`, `bsbswim_entrypoint_14`; two empty words follow the
/// four hooks).
#[doc(alias = "bsbswim_entrypoint_14")]
#[must_use]
pub fn hook<W: DiveBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        session_exit::<W>,
        enter::<W>,
        update::<W>,
        answer_interrupt_hook::<W>,
    )
}
