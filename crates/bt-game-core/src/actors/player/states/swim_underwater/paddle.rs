//! The paddle (`bsbswim_entrypoint_1`): the slow stroke, with the stroke's sound.

use super::*;
use bt_input::mapping::ControllerButton;

const PADDLE_ANIMATION: i32 = 0x3F;

/// The paddle's enter hook (`func_8080039C_bsbswim`): the stroke's animation, from the fast
/// stroke's point when coming from it, else from the middle; the modes, the session, the decay, the
/// approach rate, the breath's mode 2.
#[doc(alias = "func_8080039C_bsbswim")]
pub fn enter<W: DiveBounds>(world: &mut W, player: PlayerSlot) {
    let settings = world.animation_settings();
    let this = world.player_mut(player);
    let start = if this.state.previous() == ids::DIVE_FAST {
        this.animation.controller().animation_timer()
    } else {
        0.5
    };
    this.animation
        .play_loop_smooth_from(&settings, PADDLE_ANIMATION, 1.0, start);
    set_swim_modes(world, player);
    enter_dive_session(world, player);
    world.set_swim_decay(player, 300.0);
    world.player_mut(player).physics.set_approach_rate(1.0);
    world.set_breath_mode(player, 2);
}

/// The paddle's update hook (`func_80800440_bsbswim`): the stroke's sound and push, the animation's
/// speed by its points, the stroke the buttons ask for at the stroke's end, the talon torpedo,
/// swimming high, out of water.
#[doc(alias = "func_80800440_bsbswim")]
pub fn update<W: DiveBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    steer_swim(world, player);
    if at(world, player, 0.1) {
        world.play_voice_random_pitch(player, 0x3FD, 1.2, 1.4);
        world.raise_swim_speed(player, 600.0);
    }
    if at(world, player, 0.4626) {
        world
            .player_mut(player)
            .animation
            .controller_mut()
            .set_duration(1.0);
    }
    if at(world, player, 0.2766) {
        world
            .player_mut(player)
            .animation
            .controller_mut()
            .set_duration(3.0);
    }
    match stroke_of(world, player) {
        SwimStroke::Paddle => {}
        SwimStroke::None => {
            if at(world, player, 0.4625) {
                next = PlayerStateId::DIVE_IDLE;
            }
        }
        SwimStroke::Glide => next = ids::DIVE_GLIDE,
        SwimStroke::Fast => next = ids::DIVE_FAST,
    }
    if at(world, player, 0.4625) && !world.button_held(player, ControllerButton::B) {
        if world.button_held(player, ControllerButton::A) {
            next = ids::DIVE_GLIDE;
        } else {
            next = PlayerStateId::DIVE_IDLE;
        }
    }
    let next = stroke_ends(world, player, next);
    world.set_state(player, next);
}

/// The paddle's table (`D_80801E70_bsbswim`, `bsbswim_entrypoint_1`).
#[doc(alias = "bsbswim_entrypoint_1")]
#[must_use]
pub fn hook<W: DiveBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        stroke_exit::<W>,
        enter::<W>,
        update::<W>,
        answer_interrupt_hook::<W>,
    )
}
