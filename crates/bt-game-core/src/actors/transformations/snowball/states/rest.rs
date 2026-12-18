//! The snowball's rest (`bs/snowball.c`, state 0x185): the control lock, delegating to the
//! family's rest.
use super::{
    SnowballBounds, enter_snowball_session, leave_snowball_session, row, snowball_interrupt,
    update_snowball_session,
};
use crate::actors::player::states::rest::{
    RestBounds, enter_rest, leave_rest, state_after_rest, update_rest,
};
use crate::actors::player::{PlayerSlot, PlayerStateId, StateHook, StateScript};
use crate::actors::transformations::detonator::states::DetonatorStates;

/// The rest's exit (`func_80800D00_bssnowball`; `_bsrest_entrypoint_14()` gets the player).
#[doc(alias = "func_80800D00_bssnowball")]
pub fn rest_exit<W: SnowballBounds + RestBounds>(world: &mut W, player: PlayerSlot) {
    leave_rest(world, player);
    leave_snowball_session(world, player);
}

/// The rest's enter (`func_80800D28_bssnowball`).
#[doc(alias = "func_80800D28_bssnowball")]
pub fn rest_enter<W: SnowballBounds + RestBounds>(world: &mut W, player: PlayerSlot) {
    enter_snowball_session(world, player);
    enter_rest(world, player);
}

/// The rest's update (`func_80800D50_bssnowball`).
#[doc(alias = "func_80800D50_bssnowball")]
pub fn rest_update<W: SnowballBounds + RestBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    if update_rest(world, player) {
        next = state_after_rest(world, player);
    }
    update_snowball_session(world, player);
    DetonatorStates::set_state(world, player, next);
}

/// The rest's row of the state table (`bssnowball_entrypoint_10`).
#[doc(alias = "bssnowball_entrypoint_10")]
pub fn rest_hook<W: SnowballBounds + RestBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        rest_exit,
        rest_enter,
        rest_update,
        snowball_interrupt,
    )
}
