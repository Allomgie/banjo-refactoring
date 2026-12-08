//! The drone (`bsbswim_entrypoint_11`): the first-person look under water.

use super::*;

/// The drone's enter hook (`func_8080182C_bsbswim`): the session, the drone's, the pitch and the
/// roll level.
#[doc(alias = "func_8080182C_bsbswim")]
pub fn enter<W: DiveBounds>(world: &mut W, player: PlayerSlot) {
    enter_dive_session(world, player);
    world.drone_enter(player);
    let this = world.player_mut(player);
    this.pitch.set_ideal(0.0);
    this.roll.set_ideal(0.0);
}

/// The drone's update hook (`func_8080186C_bsbswim`): the drone's look on land ends it, the
/// drone's frame.
#[doc(alias = "func_8080186C_bsbswim")]
pub fn update<W: DiveBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    if world.looks_on_land(player) {
        next = ids::DRONE_LOOK;
    }
    world.drone_update(player);
    world.set_state(player, next);
}

/// The drone's exit hook (`func_808018B0_bsbswim`): the drone's, the session's end.
#[doc(alias = "func_808018B0_bsbswim")]
pub fn exit<W: DiveBounds>(world: &mut W, player: PlayerSlot) {
    world.drone_exit(player);
    leave_dive_session(world, player);
}

/// The drone's interrupt hook (the table's `_bsdrone_entrypoint_3`).
pub fn interrupt<W: DiveBounds>(world: &mut W, player: PlayerSlot) {
    world.drone_interrupt(player);
}

/// The drone's table (`D_80801F10_bsbswim`, `bsbswim_entrypoint_11`).
#[doc(alias = "bsbswim_entrypoint_11")]
#[must_use]
pub fn hook<W: DiveBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(script, exit::<W>, enter::<W>, update::<W>, interrupt::<W>)
}
