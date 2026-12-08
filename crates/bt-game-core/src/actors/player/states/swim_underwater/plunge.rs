//! The plunge (`bsbswim_entrypoint_10`): into the water from a fall; the vertical speed comes from
//! the fall's height, then it slows.

use super::*;
use bt_core::math::scalar::{abs_f32, max_f32, remap_clamped};
use bt_render::animation::controller::PlaybackType;

const STOPPED_ANIMATION: i16 = 0xEA;
const LOOP_ANIMATION: i16 = 0x57;

/// The plunge's enter hook (`func_80801538_bsbswim`): the session, the jiggy dance cancelled, the
/// height above the water (at least 600 after the submarine's state), the animation by the height
/// (stopped from a high fall, else looping), the vertical speed from the height, the modes, the
/// physics mode 6.
#[doc(alias = "func_80801538_bsbswim")]
pub fn enter<W: DiveBounds>(world: &mut W, player: PlayerSlot) {
    let settings = world.animation_settings();
    enter_dive_session(world, player);
    world.cancel_held_jiggy_dance(player);
    let mut height = world.height_above_water(player);
    if world.player(player).state.previous() == ids::SUBMARINE_PLUNGE {
        height = max_f32(height, 600.0);
    }
    let controller = world.player_mut(player).animation.controller_mut();
    controller.reset(&settings);
    if height > 80.0 {
        controller.set_animation_index(STOPPED_ANIMATION);
        controller.set_playback_type(PlaybackType::Stopped);
        controller.set_duration(1.2);
        controller.set_start(0.8204);
    } else {
        controller.set_animation_index(LOOP_ANIMATION);
        controller.set_playback_type(PlaybackType::Loop);
        controller.set_duration(1.2);
        controller.set_start(0.6412);
    }
    controller.start();
    let speed = remap_clamped(height, 40.0, 1000.0, -300.0, -1200.0);
    let this = world.player_mut(player);
    this.plunge_speed = speed;
    this.physics.set_vertical_velocity(speed);
    set_swim_modes(world, player);
    world.set_physics_type(player, PlayerPhysicsMode(6));
}

/// The plunge's update hook (`func_808016B8_bsbswim`): the small bubbles, the speed slowed by a
/// tenth (at least 50) while it is down, the swim's state when stable or no longer sinking, out of
/// water.
#[doc(alias = "func_808016B8_bsbswim")]
pub fn update<W: DiveBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    spawn_bubbles_above(world, player, 20.0, &BubbleBox::SMALL);
    let this = world.player_mut(player);
    if this.plunge_speed < 0.0 {
        this.plunge_speed += max_f32(abs_f32(this.plunge_speed) * 0.1, 50.0);
        let speed = this.plunge_speed;
        this.physics.set_vertical_velocity(speed);
    }
    if world.is_stable(player) {
        next = PlayerStateId::SWIM;
    }
    if !world.in_water(player) {
        next = ids::OUT_OF_WATER;
    }
    if world.player(player).physics.vertical_velocity() >= 0.0 {
        next = PlayerStateId::SWIM;
    }
    world.set_state(player, next);
}

/// The plunge's table (`D_80801F00_bsbswim`, `bsbswim_entrypoint_10`).
#[doc(alias = "bsbswim_entrypoint_10")]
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
