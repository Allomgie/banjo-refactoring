//! `actors::transformations::mumbo::states::rest` (TU `bs/mum.c`): Mumbo's rest state (0xF6): the
//! shared rest's hooks with Mumbo's session around them.

use super::common::{MumboBounds, enter_mumbo_session, leave_mumbo_session, mumbo_interrupt, row};
use crate::actors::player::{PlayerSlot, PlayerStateId, StateHook, StateScript};

/// The rest's exit (`func_80800DC0_bsmum`): the rest's end, then the session's.
#[doc(alias = "func_80800DC0_bsmum")]
pub fn rest_exit<W: MumboBounds>(world: &mut W, player: PlayerSlot) {
    world.leave_rest(player);
    leave_mumbo_session(world, player);
}

/// The rest's enter (`func_80800DE8_bsmum`): the session, then the rest's start.
#[doc(alias = "func_80800DE8_bsmum")]
pub fn rest_enter<W: MumboBounds>(world: &mut W, player: PlayerSlot) {
    enter_mumbo_session(world, player);
    world.enter_rest(player);
}

/// The rest's update (`func_80800E10_bsmum`): when the rest is over, the state it hands on to.
#[doc(alias = "func_80800E10_bsmum")]
pub fn rest_update<W: MumboBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    if world.update_rest(player) {
        next = world.state_after_rest(player);
    }
    world.set_state(player, next);
}

/// The rest's row of the state table (`bsmum_entrypoint_12`).
#[doc(alias = "bsmum_entrypoint_12")]
#[doc(alias = "_bsmum_entrypoint_12")]
pub fn rest_hook<W: MumboBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(script, rest_exit, rest_enter, rest_update, mumbo_interrupt)
}
