//! The idle tread (`bsbswim_entrypoint_0`): the first of the fifteen states.

use super::*;
use bt_input::mapping::ControllerButton;
use bt_render::animation::controller::PlaybackType;

/// The animation of the tread (also the locked state's and the wait's).
pub(super) const TREAD_ANIMATION: i32 = 0x70;

/// The idle's enter hook (`func_808001C8_bsbswim`): the tread's animation restarted with its
/// durations, the modes, no target velocity, the session, the approach rate and the swim's decay;
/// the expression back to 0 when the pair is apart.
#[doc(alias = "func_808001C8_bsbswim")]
pub fn enter<W: DiveBounds>(world: &mut W, player: PlayerSlot) {
    let settings = world.animation_settings();
    let controller = world.player_mut(player).animation.controller_mut();
    controller.reset(&settings);
    controller.set_animation_index(TREAD_ANIMATION as i16);
    controller.set_duration(2.0);
    controller.set_transition_duration(0.5);
    controller.set_playback_type(PlaybackType::Loop);
    controller.start();
    set_swim_modes(world, player);
    world.player_mut(player).physics.set_target_velocity(None);
    enter_dive_session(world, player);
    world.player_mut(player).physics.set_approach_rate(0.4);
    world.set_swim_decay(player, 300.0);
    if world.pair_apart() {
        world.set_expression(player, 0);
    }
}

/// The idle's update hook (`func_80800288_bsbswim`): the stroke the buttons ask for (Banjo's paddle
/// when the pair is apart), the talon torpedo's intent, swimming high, out of water.
#[doc(alias = "func_80800288_bsbswim")]
pub fn update<W: DiveBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    steer_swim(world, player);
    if world.pair_apart() {
        if world.button_held(player, ControllerButton::A)
            || world.button_held(player, ControllerButton::B)
        {
            next = ids::BANJO_DIVE_PADDLE;
        }
    } else {
        match stroke_of(world, player) {
            SwimStroke::None => {}
            SwimStroke::Glide => next = ids::DIVE_GLIDE,
            SwimStroke::Paddle => next = ids::DIVE_PADDLE,
            SwimStroke::Fast => next = ids::DIVE_FAST,
        }
        if world.wants_talon_torpedo(player) {
            next = ids::DIVE_SPLIT_UP;
        }
    }
    if world.swimming_high(player) {
        next = PlayerStateId::SWIM;
    }
    if !world.in_water(player) {
        next = ids::OUT_OF_WATER;
    }
    world.set_state(player, next);
}

/// The idle's table (`D_80801E60_bsbswim`, `bsbswim_entrypoint_0`).
#[doc(alias = "bsbswim_entrypoint_0")]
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
