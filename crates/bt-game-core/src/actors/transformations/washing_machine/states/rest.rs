//! The washing machine's rest (`bs/washer.c`, state 0x92): the control lock, delegating to the
//! family's rest.

use super::{
    WasherBounds, enter_washer_session, leave_washer_session, row, update_washer_session,
    washer_interrupt,
};
use crate::actors::player::states::rest::{
    RestBounds, enter_rest, leave_rest, state_after_rest, update_rest,
};
use crate::actors::player::{PlayerSlot, PlayerStateId, StateHook, StateScript};
use crate::actors::transformations::detonator::states::DetonatorStates;

/// The rest's exit (`func_8080137C_bswasher`; `_bsrest_entrypoint_14()` gets the player).
#[doc(alias = "func_8080137C_bswasher")]
pub fn rest_exit<W: WasherBounds + RestBounds>(world: &mut W, player: PlayerSlot) {
    leave_rest(world, player);
    leave_washer_session(world, player);
}

/// The rest's enter (`func_808013A4_bswasher`).
#[doc(alias = "func_808013A4_bswasher")]
pub fn rest_enter<W: WasherBounds + RestBounds>(world: &mut W, player: PlayerSlot) {
    enter_washer_session(world, player);
    enter_rest(world, player);
}

/// The rest's update (`func_808013CC_bswasher`; declared `s32` without a `return`: nothing).
#[doc(alias = "func_808013CC_bswasher")]
pub fn rest_update<W: WasherBounds + RestBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    if update_rest(world, player) {
        next = state_after_rest(world, player);
    }
    update_washer_session(world, player);
    DetonatorStates::set_state(world, player, next);
}

/// The rest's row of the state table (`bswasher_entrypoint_8`).
#[doc(alias = "bswasher_entrypoint_8")]
pub fn rest_hook<W: WasherBounds + RestBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(script, rest_exit, rest_enter, rest_update, washer_interrupt)
}
