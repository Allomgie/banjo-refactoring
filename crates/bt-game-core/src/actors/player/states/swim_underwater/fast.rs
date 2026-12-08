//! The fast stroke (`bsbswim_entrypoint_2`): the stroke with a trail of bubbles.

use super::*;
use scratch::{set_stroke_ready, stroke_ready};

const FAST_ANIMATION: i32 = 0xEB;

/// The fast stroke's enter hook (`func_80800634_bsbswim`): the stroke's animation, from the
/// paddle's point when coming from it; the modes, the session, the decay, the approach rate, the
/// breath's mode 2; the other strokes may not take over yet.
#[doc(alias = "func_80800634_bsbswim")]
pub fn enter<W: DiveBounds>(world: &mut W, player: PlayerSlot) {
    let settings = world.animation_settings();
    let this = world.player_mut(player);
    let start = if this.state.previous() == ids::DIVE_PADDLE {
        this.animation.controller().animation_timer()
    } else {
        0.5
    };
    this.animation
        .play_loop_smooth_from(&settings, FAST_ANIMATION, 1.0, start);
    set_swim_modes(world, player);
    enter_dive_session(world, player);
    world.set_swim_decay(player, 600.0);
    let this = world.player_mut(player);
    this.physics.set_approach_rate(1.0);
    set_stroke_ready(&mut this.scratch, 0);
    world.set_breath_mode(player, 2);
}

/// The fast stroke's update hook (`func_808006DC_bsbswim`): the push, the bubbles every other
/// frame, the sound and the speed at the stroke's point, the other strokes once the first part of
/// the stroke has passed, the talon torpedo, swimming high, out of water.
#[doc(alias = "func_808006DC_bsbswim")]
pub fn update<W: DiveBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    steer_swim(world, player);
    if at(world, player, 0.3) {
        set_stroke_ready(&mut world.player_mut(player).scratch, 1);
    }
    if world.frame_masked(1) == 0 {
        spawn_bubbles_above(world, player, 40.0, &BubbleBox::RISING);
    }
    if at(world, player, 0.08) {
        world.play_voice_random_pitch(player, 0x3FD, 1.2, 1.4);
        world.raise_swim_speed(player, 900.0);
    } else {
        world.raise_swim_speed(player, 500.0);
    }
    let ready = stroke_ready(&world.player(player).scratch) != 0;
    match stroke_of(world, player) {
        SwimStroke::None => {
            if at(world, player, 0.4791) {
                next = PlayerStateId::DIVE_IDLE;
            }
        }
        SwimStroke::Glide => {
            if ready {
                next = ids::DIVE_GLIDE;
            }
        }
        SwimStroke::Paddle => {
            if ready {
                next = ids::DIVE_PADDLE;
            }
        }
        SwimStroke::Fast => {}
    }
    let next = stroke_ends(world, player, next);
    world.set_state(player, next);
}

/// The fast stroke's table (`D_80801E80_bsbswim`, `bsbswim_entrypoint_2`).
#[doc(alias = "bsbswim_entrypoint_2")]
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
