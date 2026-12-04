//! `actors::transformations::mumbo::states::ow` (TU `bs/mum.c`): Mumbo's two knock-backs, the weak
//! one (0xEA, "ow") and the strong one (0xEC, "bump"): the knock-back's hooks with Mumbo's session
//! around them (G4: the exits are the same code, the enters differ in the mode, the updates in
//! the eyes).

use super::common::{MumboBounds, enter_mumbo_session, leave_mumbo_session, row};
use crate::actors::player::{PlayerSlot, PlayerStateId, StateHook, StateScript};
use crate::actors::transformations::detonator::states::answer_interrupt_later_hook;

/// The knock-back's animation and where it ends.
const KNOCK_ANIMATION: (i32, f32) = (0xB7, 0.5569);
/// The knock-back modes of the weak and the strong state.
const OW_MODE: i32 = 1;
const BUMP_MODE: i32 = 2;
/// Where the animation opens the eyes.
const EYES_OPEN_AT: f32 = 0.5;

/// The knock-backs' exit (`func_80800BC4_bsmum` and `bsmum_entrypoint_8`, the same code): the
/// knock-back's end, then the session's.
#[doc(alias = "func_80800BC4_bsmum")]
#[doc(alias = "bsmum_entrypoint_8")]
#[doc(alias = "_bsmum_entrypoint_8")]
pub fn ow_exit<W: MumboBounds>(world: &mut W, player: PlayerSlot) {
    world.end_knockback(player);
    leave_mumbo_session(world, player);
}

/// The enter of both knock-backs, with the mode of each: the session, the knock-back and its
/// animation.
fn ow_enter_with<W: MumboBounds>(world: &mut W, player: PlayerSlot, mode: i32) {
    enter_mumbo_session(world, player);
    world.start_knockback(player, mode);
    world.play_knockback_animation(player, KNOCK_ANIMATION.0, KNOCK_ANIMATION.1);
}

/// The weak knock-back's enter (`func_80800BEC_bsmum`).
#[doc(alias = "func_80800BEC_bsmum")]
pub fn ow_enter<W: MumboBounds>(world: &mut W, player: PlayerSlot) {
    ow_enter_with(world, player, OW_MODE);
}

/// The strong knock-back's enter (`bsmum_entrypoint_9`).
#[doc(alias = "bsmum_entrypoint_9")]
#[doc(alias = "_bsmum_entrypoint_9")]
pub fn bump_enter<W: MumboBounds>(world: &mut W, player: PlayerSlot) {
    ow_enter_with(world, player, BUMP_MODE);
}

/// The state both knock-backs go on to: the idle when the knock-back is done, the swim's entry
/// when in the water and not rising (the water wins).
fn knockback_next_state<W: MumboBounds>(world: &mut W, player: PlayerSlot) -> PlayerStateId {
    let mut next = PlayerStateId::NONE;
    if world.knockback_done(player) {
        next = PlayerStateId::MUMBO_IDLE;
    }
    let block = world.player(player);
    if block.in_water() != 0 && block.physics.vertical_velocity() <= 0.0 {
        next = PlayerStateId::MUMBO_SWIM_ENTRY;
    }
    next
}

/// The weak knock-back's update (`func_80800C2C_bsmum`): the eyes open half way through.
#[doc(alias = "func_80800C2C_bsmum")]
pub fn ow_update<W: MumboBounds>(world: &mut W, player: PlayerSlot) {
    if world.player(player).animation.is_at(EYES_OPEN_AT) {
        world.open_eyes(player);
    }
    let next = knockback_next_state(world, player);
    world.set_state(player, next);
}

/// The strong knock-back's update (`bsmum_entrypoint_10`).
#[doc(alias = "bsmum_entrypoint_10")]
#[doc(alias = "_bsmum_entrypoint_10")]
pub fn bump_update<W: MumboBounds>(world: &mut W, player: PlayerSlot) {
    let next = knockback_next_state(world, player);
    world.set_state(player, next);
}

/// The weak knock-back's row of the state table (`bsmum_entrypoint_7`).
#[doc(alias = "bsmum_entrypoint_7")]
#[doc(alias = "_bsmum_entrypoint_7")]
pub fn ow_hook<W: MumboBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        ow_exit,
        ow_enter,
        ow_update,
        answer_interrupt_later_hook,
    )
}

/// The strong knock-back's row of the state table (`bsmum_entrypoint_11`).
#[doc(alias = "bsmum_entrypoint_11")]
#[doc(alias = "_bsmum_entrypoint_11")]
pub fn bump_hook<W: MumboBounds>(script: StateScript) -> Option<StateHook<W>> {
    row(
        script,
        ow_exit,
        bump_enter,
        bump_update,
        answer_interrupt_later_hook,
    )
}
