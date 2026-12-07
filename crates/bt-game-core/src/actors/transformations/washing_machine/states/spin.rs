//! The washing machine's spin-out (`bs/washer.c`, state 0x3E): the hit's spin, then the idle.

use super::{
    BOUNCE_ANIMATION, WasherBounds, enter_washer_session, leave_washer_session, row,
    update_washer_session,
};
use crate::actors::player::{PlayerSlot, PlayerStateId, StateHook, StateScript};
use crate::actors::transformations::detonator::states::answer_interrupt_later_hook;

/// The spin's duration and its turns; the first person's flag is 0.
const SPIN_DURATION: f32 = 1.8;
const SPIN_TURNS: i32 = 2;
/// The step of the spin-out that ends it.
const SPIN_DONE: i32 = 2;

/// The spin-out's exit (`func_808011B4_bswasher`; `_baspin_entrypoint_1()` gets the player).
#[doc(alias = "func_808011B4_bswasher")]
pub fn spin_out_exit<W: WasherBounds>(world: &mut W, player: PlayerSlot) {
    world.end_spin_out(player);
    leave_washer_session(world, player);
}

/// The spin-out's enter (`func_808011DC_bswasher`): the spin of two turns over 1.8 seconds.
#[doc(alias = "func_808011DC_bswasher")]
pub fn spin_out_enter<W: WasherBounds>(world: &mut W, player: PlayerSlot) {
    enter_washer_session(world, player);
    world.start_spin_out(player, BOUNCE_ANIMATION, SPIN_DURATION, SPIN_TURNS, 0);
}

/// The spin-out's update (`func_80801218_bswasher`; declared `int` without a `return`: nothing):
/// when it ends, the idle.
#[doc(alias = "func_80801218_bswasher")]
pub fn spin_out_update<W: WasherBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    update_washer_session(world, player);
    if world.player(player).collision.just_landed() {
        world.settle_steps(player);
    }
    if world.spin_out_step(player) == SPIN_DONE {
        next = PlayerStateId::WASHER_IDLE;
    }
    world.set_state(player, next);
}

/// The spin-out's row of the state table (`bswasher_entrypoint_6`).
#[doc(alias = "bswasher_entrypoint_6")]
pub fn spin_out_hook<W: WasherBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        spin_out_exit,
        spin_out_enter,
        spin_out_update,
        answer_interrupt_later_hook,
    )
}
