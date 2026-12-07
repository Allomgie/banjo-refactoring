//! `actors::player::states::kazooie::ow` (TU `bs/kaz/ow.c`): Kazooie alone hurt by a knockback:
//! the light (state 0x100) and the heavy (0x13A) bounce, with the hurt animation, the eyes opening,
//! the steering while she flies and the way back to the idle or into the water.
//!
//! Equivalence decisions:
//! - The original has two copies of the exit and of the update (equal), and two enters that differ
//!   in the knockback's mode and its two durations. The exits and the updates are one function each
//!   ([`kazooie_ow_exit`], [`kazooie_ow_update`]; each carries both original names); the enters
//!   are two entries over one helper (`enter_ow`, plan F15).
//! - The state tables (`D_808002D0_bskazow`, `D_808002E0_bskazow`) are the getters
//!   [`kazooie_ow_hook`] and [`kazooie_ow_heavy_hook`]; their interrupt hook is the table's
//!   `func_80099AA8`, the service
//!   `answer_interrupt_later` itself.

use super::die::KazooieMovesBounds;
use super::walk::apply_kazooie_walk_speed;
use super::{enter_kazooie_state, hook_of, ids, leave_kazooie_state};
use crate::actors::player::{PlayerSlot, PlayerStateId, StateHook, StateScript};

/// The hurt animation (`ASSET_C9`).
const OW_ANIMATION: i32 = 0xC9;

/// The exit of both knockbacks (`func_80800000_bskazow`, `func_8080015C_bskazow`, F14; C11).
#[doc(alias = "func_80800000_bskazow")]
#[doc(alias = "func_8080015C_bskazow")]
pub fn kazooie_ow_exit<W: KazooieMovesBounds>(world: &mut W, player: PlayerSlot) {
    world.end_knockback(player);
    leave_kazooie_state(world, player);
}

/// The enter of both knockbacks (F15): the knockback of `mode`, the hurt animation from 0.4692 with
/// the two durations, the animation's timer at 0.1792.
fn enter_ow<W: KazooieMovesBounds>(world: &mut W, player: PlayerSlot, heavy: bool) {
    enter_kazooie_state(world, player);
    let (mode, duration, landing_duration) = if heavy { (2, 2.5, 1.8) } else { (1, 2.1, 1.2) };
    world.start_knockback(player, mode);
    world.play_knockback_animation_with(player, OW_ANIMATION, 0.4692, duration, landing_duration);
    world
        .player_mut(player)
        .animation
        .controller_mut()
        .set_animation_timer(0.1792);
}

/// The light knockback's enter hook (`func_80800028_bskazow`, F15; C11).
#[doc(alias = "func_80800028_bskazow")]
pub fn kazooie_ow_enter<W: KazooieMovesBounds>(world: &mut W, player: PlayerSlot) {
    enter_ow(world, player, false);
}

/// The heavy knockback's enter hook (`func_80800184_bskazow`, F15; C11).
#[doc(alias = "func_80800184_bskazow")]
pub fn kazooie_ow_heavy_enter<W: KazooieMovesBounds>(world: &mut W, player: PlayerSlot) {
    enter_ow(world, player, true);
}

/// The update of both knockbacks (`func_80800098_bskazow`, `func_808001F0_bskazow`, F16; C11): the
/// eyes open at 0.3, the player steers while she is thrown, the idle when the knockback is done,
/// the water's fall when she is in water and not rising.
#[doc(alias = "func_80800098_bskazow")]
#[doc(alias = "func_808001F0_bskazow")]
pub fn kazooie_ow_update<W: KazooieMovesBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    if world.player(player).animation.is_at(0.3) {
        world.open_eyes(player);
    }
    if world.knocked_into_air(player) {
        apply_kazooie_walk_speed(world, player);
    }
    if world.knockback_done(player) {
        next = ids::KAZOOIE_IDLE;
    }
    if world.in_water(player) && world.player(player).physics.vertical_velocity() <= 0.0 {
        next = ids::FALL_INTO_WATER;
    }
    world.set_state(player, next);
}

/// The light knockback's state table (`D_808002D0_bskazow`, `bskazow_entrypoint_0`).
#[doc(alias = "bskazow_entrypoint_0")]
#[must_use]
pub fn kazooie_ow_hook<W: KazooieMovesBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        kazooie_ow_exit::<W>,
        kazooie_ow_enter::<W>,
        kazooie_ow_update::<W>,
        W::answer_interrupt_later,
    )
}

/// The heavy knockback's state table (`D_808002E0_bskazow`, `bskazow_entrypoint_1`).
#[doc(alias = "bskazow_entrypoint_1")]
#[must_use]
pub fn kazooie_ow_heavy_hook<W: KazooieMovesBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        kazooie_ow_exit::<W>,
        kazooie_ow_heavy_enter::<W>,
        kazooie_ow_update::<W>,
        W::answer_interrupt_later,
    )
}
