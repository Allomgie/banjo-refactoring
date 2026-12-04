//! `actors::transformations::mumbo::states::drone` (TU `bs/mum.c`): Mumbo's drone state (0xF5):
//! the shared drone's hooks with Mumbo's session around them.

use super::common::{
    MumboBounds, enter_mumbo_session, leave_mumbo_session, mumbo_drone_interrupt, row,
};
use crate::actors::player::{PlayerSlot, StateHook, StateScript};

/// The drone's exit (`func_80800560_bsmum`): the drone's exit, then the session's.
#[doc(alias = "func_80800560_bsmum")]
pub fn drone_exit<W: MumboBounds>(world: &mut W, player: PlayerSlot) {
    world.drone_exit(player);
    leave_mumbo_session(world, player);
}

/// The drone's enter (`func_80800588_bsmum`): the session, then the drone's enter.
#[doc(alias = "func_80800588_bsmum")]
pub fn drone_enter<W: MumboBounds>(world: &mut W, player: PlayerSlot) {
    enter_mumbo_session(world, player);
    world.drone_enter(player);
}

/// The drone's update (`func_808005B0_bsmum`): the drone's.
#[doc(alias = "func_808005B0_bsmum")]
pub fn drone_update<W: MumboBounds>(world: &mut W, player: PlayerSlot) {
    world.drone_update(player);
}

/// The drone's row of the state table (`bsmum_entrypoint_4`).
#[doc(alias = "bsmum_entrypoint_4")]
#[doc(alias = "_bsmum_entrypoint_4")]
pub fn drone_hook<W: MumboBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        drone_exit,
        drone_enter,
        drone_update,
        mumbo_drone_interrupt,
    )
}
