//! The spin (`bsbswim_entrypoint_5`): the model's spin after a hit.

use super::*;

const SPIN_ANIMATION: i32 = 0xB9;

/// The spin's exit hook (`func_80800D30_bsbswim`): the spin ended, the session's end.
#[doc(alias = "func_80800D30_bsbswim")]
pub fn exit<W: DiveBounds>(world: &mut W, player: PlayerSlot) {
    world.end_spin_out(player);
    leave_dive_session(world, player);
}

/// The spin's enter hook (`func_80800D58_bsbswim`): the session, the spin of three turns.
#[doc(alias = "func_80800D58_bsbswim")]
pub fn enter<W: DiveBounds>(world: &mut W, player: PlayerSlot) {
    enter_dive_session(world, player);
    world.start_spin_out(player, SPIN_ANIMATION, 0.7, 3, 1);
}

/// The spin's update hook (`func_80800D98_bsbswim`): the bubble trail, the idle when the spin's
/// step is 2.
#[doc(alias = "func_80800D98_bsbswim")]
pub fn update<W: DiveBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    world.bubble_trail_default(player, 40.0, false);
    if world.spin_out_step(player) == 2 {
        next = PlayerStateId::DIVE_IDLE;
    }
    world.set_state(player, next);
}

/// The spin's table (`D_80801EB0_bsbswim`, `bsbswim_entrypoint_5`).
#[doc(alias = "bsbswim_entrypoint_5")]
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
