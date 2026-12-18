//! `actors::player::states::kazooie::crouch` (TU `bs/kaz/crouch.c`, overlay `bskazcrouch`):
//! Kazooie alone crouching (Z held, state 0xDD). A copy of the pair's crouch with her own
//! animations, her session and her move table; the animation helpers (`func_80800000` to
//! `func_808000FC`) and the slide, the fidget and the turn are the pair's shared helpers with the
//! rider [`Rider::Kazooie`](super::super::crouch::Rider) (plan F1 to F7), so this module holds her
//! enter, update and exit hooks, her move table ([`kazooie_crouch_next_state`]) and her row of the
//! state table.
//!
//! Equivalence decisions:
//! - Her update reads the velocity through three locals laid out as one vector: x and z are the
//!   pair's (the verification checks it against the original).
//! - Her decision tail asks the steep slide where the pair asks the slip, has no far fall, and
//!   goes to the swimming 0x15D in water; her idle goes on only when the start timer has run out.

use super::super::crouch::{CrouchBounds, Rider, enter_crouch, ids, update_crouch};
use super::hook_of;
use super::{KazooieServices, pressed, released};
use crate::actors::player::input::Intent;
use crate::actors::player::states::answers::StateAnswers;
use crate::actors::player::{PlayerSlot, PlayerStateId, StateHook, StateScript};
use bt_input::mapping::ControllerButton;

/// The ability of the wing whack out of the crouch (`func_800C6E38(0x28)`).
const ABILITY_WING_WHACK: crate::actors::player::AbilityId = crate::actors::player::AbilityId(0x28);

/// `bskazcrouch_entrypoint_1`. Kazooie's crouch's enter hook: her session first, then the pair's
/// enter with her animation.
#[doc(alias = "bskazcrouch_entrypoint_1")]
#[doc(alias = "_bskazcrouch_entrypoint_1")]
pub fn kazooie_crouch_enter<W: CrouchBounds>(world: &mut W, player: PlayerSlot) {
    enter_crouch(world, player, Rider::Kazooie);
}

/// `bskazcrouch_entrypoint_2`. Kazooie's crouch's update hook.
#[doc(alias = "bskazcrouch_entrypoint_2")]
#[doc(alias = "_bskazcrouch_entrypoint_2")]
pub fn kazooie_crouch_update<W: CrouchBounds>(world: &mut W, player: PlayerSlot) {
    update_crouch(world, player, Rider::Kazooie);
}

/// `bskazcrouch_entrypoint_3`. Kazooie's crouch's exit hook: her session's exit.
#[doc(alias = "bskazcrouch_entrypoint_3")]
#[doc(alias = "_bskazcrouch_entrypoint_3")]
pub fn kazooie_crouch_exit<W: CrouchBounds>(world: &mut W, player: PlayerSlot) {
    world.leave_kazooie_session(player);
}

/// `bskazcrouch_entrypoint_0`. The state Kazooie's crouch goes on to: Z released goes to her idle
/// (A may ask her jump); with Z held B asks the wing whack when the ability is learned, A her
/// jump, and the two egg moves, the last that applies winning. `next` is the state so far.
#[doc(alias = "bskazcrouch_entrypoint_0")]
#[doc(alias = "_bskazcrouch_entrypoint_0")]
pub fn kazooie_crouch_next_state<W: CrouchBounds>(
    world: &mut W,
    player: PlayerSlot,
    mut next: PlayerStateId,
) -> PlayerStateId {
    if released(world, player, ControllerButton::Z) {
        next = ids::KAZOOIE_IDLE;
        if pressed(world, player, ControllerButton::A) {
            next = world.kazooie_jump_state(player);
        }
    } else {
        if pressed(world, player, ControllerButton::B)
            && KazooieServices::ability_learned(world, ABILITY_WING_WHACK)
        {
            next = ids::KAZOOIE_WING_WHACK;
        }
        if pressed(world, player, ControllerButton::A) {
            next = world.kazooie_jump_state(player);
        }
        if world.wants_move(player, Intent::PoopEgg) && world.can_fire_egg(player) {
            next = ids::KAZOOIE_EGG_REAR;
        }
        if world.wants_move(player, Intent::ShootEgg) && world.can_fire_egg(player) {
            next = ids::KAZOOIE_EGG_BEAK;
        }
    }
    next
}

/// The interrupt entry of Kazooie's crouch row (`func_80099B94`, 4c's).
pub fn kazooie_crouch_interrupt<W: CrouchBounds>(world: &mut W, player: PlayerSlot) {
    StateAnswers::answer_interrupt(world, player);
}

/// Kazooie's crouch's row of the state table (`D_808007C0_bskazcrouch`): the exit, the enter, the
/// update and the interrupt hook of a script.
#[doc(alias = "bskazcrouch_entrypoint_4")]
#[doc(alias = "_bskazcrouch_entrypoint_4")]
#[must_use]
pub fn kazooie_crouch_hook<W: CrouchBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        kazooie_crouch_exit::<W>,
        kazooie_crouch_enter::<W>,
        kazooie_crouch_update::<W>,
        kazooie_crouch_interrupt::<W>,
    )
}
