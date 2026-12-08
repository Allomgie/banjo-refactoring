//! The glide (`bsbswim_entrypoint_3`): drifting on the last stroke.

use super::*;

const GLIDE_ANIMATION: i32 = 0x71;
const GLIDE_VOLUME: i32 = 0x2710;

/// The glide's enter hook (`func_8080090C_bsbswim`): the drift's animation, the modes, the
/// session, the speed, the decay, the approach rate, the breath's mode 2.
#[doc(alias = "func_8080090C_bsbswim")]
pub fn enter<W: DiveBounds>(world: &mut W, player: PlayerSlot) {
    let settings = world.animation_settings();
    world
        .player_mut(player)
        .animation
        .play_loop_smooth(&settings, GLIDE_ANIMATION, 0.75);
    set_swim_modes(world, player);
    enter_dive_session(world, player);
    world.raise_swim_speed(player, 250.0);
    world.set_swim_decay(player, 600.0);
    world.player_mut(player).physics.set_approach_rate(2.0);
    world.set_breath_mode(player, 2);
}

/// The glide's update hook (`func_8080097C_bsbswim`): the push, the speed, the two sounds of the
/// drift, the stroke the buttons ask for, the talon torpedo, swimming high, out of water.
#[doc(alias = "func_8080097C_bsbswim")]
pub fn update<W: DiveBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    steer_swim(world, player);
    world.raise_swim_speed(player, 250.0);
    if at(world, player, 0.17) {
        world.play_voice_with_volume(player, 0x3FD, 1.9, GLIDE_VOLUME);
    }
    if at(world, player, 0.67) {
        world.play_voice_with_volume(player, 0x3FD, 1.7, GLIDE_VOLUME);
    }
    match stroke_of(world, player) {
        SwimStroke::Glide => {}
        SwimStroke::None => {
            if at(world, player, 0.4791) {
                next = PlayerStateId::DIVE_IDLE;
            }
        }
        SwimStroke::Paddle => next = ids::DIVE_PADDLE,
        SwimStroke::Fast => next = ids::DIVE_FAST,
    }
    let next = stroke_ends(world, player, next);
    world.set_state(player, next);
}

/// The glide's table (`D_80801E90_bsbswim`, `bsbswim_entrypoint_3`).
#[doc(alias = "bsbswim_entrypoint_3")]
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
