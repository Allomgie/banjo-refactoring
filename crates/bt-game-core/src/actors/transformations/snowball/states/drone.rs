//! The snowball's drone (`bs/snowball.c`, state 0x183): the first person's aim, the drone's own
//! functions between the session's.
use super::{
    SnowballBounds, enter_snowball_session, leave_snowball_session, row, update_snowball_session,
};
use crate::actors::player::{PlayerSlot, StateHook, StateScript};
use crate::actors::transformations::detonator::states::drone_interrupt_hook;

/// The drone's exit (`func_808004E0_bssnowball`): the drone's, then the session's.
#[doc(alias = "func_808004E0_bssnowball")]
pub fn drone_exit<W: SnowballBounds>(world: &mut W, player: PlayerSlot) {
    world.drone_exit(player);
    leave_snowball_session(world, player);
}

/// The drone's enter (`func_80800508_bssnowball`): the session's, then the drone's.
#[doc(alias = "func_80800508_bssnowball")]
pub fn drone_enter<W: SnowballBounds>(world: &mut W, player: PlayerSlot) {
    enter_snowball_session(world, player);
    world.drone_enter(player);
}

/// The drone's update (`func_80800530_bssnowball`): the drone's, then the session's.
#[doc(alias = "func_80800530_bssnowball")]
pub fn drone_update<W: SnowballBounds>(world: &mut W, player: PlayerSlot) {
    world.drone_update(player);
    update_snowball_session(world, player);
}

/// The drone's row of the state table (`bssnowball_entrypoint_4`).
#[doc(alias = "bssnowball_entrypoint_4")]
pub fn drone_hook<W: SnowballBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        drone_exit,
        drone_enter,
        drone_update,
        drone_interrupt_hook,
    )
}
