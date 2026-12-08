//! The dive from the surface (`bsbswim_entrypoint_7`): the pair's own; the first use of the move
//! is recorded.

use super::*;
use crate::actors::player::AbilityId;

const DIVE_ANIMATION: i32 = 0x3C;
/// The ability the dive records (0x3F).
const DIVE_ABILITY: AbilityId = AbilityId(0x3F);
const DIVE_VOICE: i32 = 0x3FD;

/// The dive's enter hook (`func_80800EC8_bsbswim`): the move recorded, the animation, the modes,
/// the bounded turn, no target velocity, the session, the speed, the decay, the pitch's rate, the
/// squawk, the descent's phase.
#[doc(alias = "func_80800EC8_bsbswim")]
pub fn enter<W: DiveBounds>(world: &mut W, player: PlayerSlot) {
    world.use_ability(DIVE_ABILITY);
    let settings = world.animation_settings();
    world
        .player_mut(player)
        .animation
        .play_once_smooth(&settings, DIVE_ANIMATION, 1.5);
    set_swim_modes(world, player);
    let this = world.player_mut(player);
    this.yaw.set_bounded_speed(500.0, 5.0);
    this.physics.set_target_velocity(None);
    enter_dive_session(world, player);
    world.raise_swim_speed(player, 0.0);
    world.set_swim_decay(player, 600.0);
    world.player_mut(player).pitch.set_rate(200.0, 2.5);
    world.play_squawk(player);
    scratch::set_dive_phase(&mut world.player_mut(player).scratch, 0);
}

/// The dive's update hook (`func_80800F64_bsbswim`): the descent and the swim
/// ([`surface_dive_step`]), the sound at a point, out of water.
#[doc(alias = "func_80800F64_bsbswim")]
pub fn update<W: DiveBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = surface_dive_step(world, player, &SurfaceDive::PAIR);
    if at(world, player, 0.6) {
        world.play_voice(player, DIVE_VOICE, 1.0);
    }
    if !world.in_water(player) {
        next = ids::OUT_OF_WATER;
    }
    world.set_state(player, next);
}

/// The dive's table (`D_80801ED0_bsbswim`, `bsbswim_entrypoint_7`).
#[doc(alias = "bsbswim_entrypoint_7")]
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
