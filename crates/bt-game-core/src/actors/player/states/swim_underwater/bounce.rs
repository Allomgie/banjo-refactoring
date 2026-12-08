//! The bounce (`bsbswim_entrypoint_6`): the knockback off a wall.

use super::*;

const BOUNCE_ANIMATION: i32 = 0xF;
/// The animation's range end (`0x3F15119D`).
const BOUNCE_RANGE_END: f32 = f32::from_bits(0x3F15_119D);

/// The bounce's exit hook (`func_80800DFC_bsbswim`): the knockback ended, the collision's mode 3,
/// the session's end.
#[doc(alias = "func_80800DFC_bsbswim")]
pub fn exit<W: DiveBounds>(world: &mut W, player: PlayerSlot) {
    world.end_knockback(player);
    world.set_collision_mode(player, CollisionMode(3));
    leave_dive_session(world, player);
}

/// The bounce's enter hook (`func_80800E30_bsbswim`): the session, the collision's mode 1, the
/// knockback of mode 2 and its animation.
#[doc(alias = "func_80800E30_bsbswim")]
pub fn enter<W: DiveBounds>(world: &mut W, player: PlayerSlot) {
    enter_dive_session(world, player);
    world.set_collision_mode(player, CollisionMode(1));
    world.start_knockback(player, 2);
    world.play_knockback_animation(player, BOUNCE_ANIMATION, BOUNCE_RANGE_END);
}

/// The bounce's update hook (`func_80800E7C_bsbswim`): the idle when the knockback is done.
#[doc(alias = "func_80800E7C_bsbswim")]
pub fn update<W: DiveBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    if world.knockback_done(player) {
        next = PlayerStateId::DIVE_IDLE;
    }
    world.set_state(player, next);
}

/// The bounce's table (`D_80801EC0_bsbswim`, `bsbswim_entrypoint_6`).
#[doc(alias = "bsbswim_entrypoint_6")]
#[must_use]
pub fn hook<W: DiveBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        exit::<W>,
        enter::<W>,
        update::<W>,
        answer_interrupt_later_hook::<W>,
    )
}
