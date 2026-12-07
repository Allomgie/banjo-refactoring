//! The snowball's spin-out (`bs/snowball.c`, state 0x181): the hit's spin with a burst of snow,
//! then the idle.
use super::{
    IDLE_ANIMATION, SnowballBounds, enter_snowball_session, leave_snowball_session, row,
    set_spinning, update_snowball_session,
};
use crate::actors::player::{PlayerSlot, PlayerStateId, StateHook, StateScript};
use crate::actors::transformations::detonator::states::answer_interrupt_later_hook;
use crate::actors::transformations::snowball::component::spawn_snowball_debris;

/// The spin's duration and its turns; the first person's flag is 0.
const SPIN_DURATION: f32 = 1.8;
const SPIN_TURNS: i32 = 3;
/// The step of the spin-out that ends it.
const SPIN_DONE: i32 = 2;

/// The spin-out's exit (`func_80800B44_bssnowball`; `_baspin_entrypoint_1()` gets the player):
/// the spin ends and the spinning flag is cleared.
#[doc(alias = "func_80800B44_bssnowball")]
pub fn spin_out_exit<W: SnowballBounds>(world: &mut W, player: PlayerSlot) {
    world.end_spin_out(player);
    set_spinning(&mut world.player_mut(player).scratch, false);
    leave_snowball_session(world, player);
}

/// The spin-out's enter (`func_80800B70_bssnowball`): the spinning flag is set after the
/// session's enter cleared it, the snow bursts and the spin starts.
#[doc(alias = "func_80800B70_bssnowball")]
pub fn spin_out_enter<W: SnowballBounds>(world: &mut W, player: PlayerSlot) {
    enter_snowball_session(world, player);
    set_spinning(&mut world.player_mut(player).scratch, true);
    spawn_snowball_debris(world, player);
    world.start_spin_out(player, IDLE_ANIMATION, SPIN_DURATION, SPIN_TURNS, 0);
}

/// The spin-out's update (`func_80800BBC_bssnowball`; declared `int` without a `return`:
/// nothing): the session's frame; when the spin ends, the idle.
#[doc(alias = "func_80800BBC_bssnowball")]
pub fn spin_out_update<W: SnowballBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    update_snowball_session(world, player);
    if world.spin_out_step(player) == SPIN_DONE {
        next = PlayerStateId::SNOWBALL_IDLE;
    }
    world.set_state(player, next);
}

/// The spin-out's row of the state table (`bssnowball_entrypoint_8`).
#[doc(alias = "bssnowball_entrypoint_8")]
pub fn spin_out_hook<W: SnowballBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        spin_out_exit,
        spin_out_enter,
        spin_out_update,
        answer_interrupt_later_hook,
    )
}
