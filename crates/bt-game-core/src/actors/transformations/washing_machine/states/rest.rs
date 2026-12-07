//! The washing machine's rest (`bs/washer.c`, state 0x92): the control lock, delegating to the
//! family's rest.

use super::{
    WasherBounds, enter_washer_session, leave_washer_session, row, update_washer_session,
    washer_interrupt,
};
use crate::actors::player::{PlayerSlot, PlayerStateId, StateHook, StateScript};

/// The rest's exit (`func_8080137C_bswasher`; `_bsrest_entrypoint_14()` gets the player).
#[doc(alias = "func_8080137C_bswasher")]
pub fn rest_exit<W: WasherBounds>(world: &mut W, player: PlayerSlot) {
    world.leave_rest(player);
    leave_washer_session(world, player);
}

/// The rest's enter (`func_808013A4_bswasher`).
#[doc(alias = "func_808013A4_bswasher")]
pub fn rest_enter<W: WasherBounds>(world: &mut W, player: PlayerSlot) {
    enter_washer_session(world, player);
    world.enter_rest(player);
}

/// The rest's update (`func_808013CC_bswasher`; declared `s32` without a `return`: nothing).
#[doc(alias = "func_808013CC_bswasher")]
pub fn rest_update<W: WasherBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    if world.update_rest(player) {
        next = world.state_after_rest(player);
    }
    update_washer_session(world, player);
    world.set_state(player, next);
}

/// The rest's row of the state table (`bswasher_entrypoint_8`).
#[doc(alias = "bswasher_entrypoint_8")]
pub fn rest_hook<W: WasherBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(script, rest_exit, rest_enter, rest_update, washer_interrupt)
}
