//! `actors::player::states::throw` (TU `bs/throw.c`, overlay `bsthrow`): Banjo-Kazooie's throw (state
//! 0x5B): holds the item, turns to the throw's target, releases the item at 35 % of the animation and, on
//! the way back to the stand, arms two state timers.
//!
//! Equivalence decisions:
//! - The scratch word 0 (+0x15C) is "the item is released", a view (`throw_released`).
//! - The enter calls the controller getter without the player in the C; the player is still in the
//!   register.
//! - The yaw to the target is `yaw_towards_point`'s answer, 0.0 where the original stores 0.0 (the
//!   target above the player: `None`).
//! - The thrown actor's lifecycle bit (`unk64_22`, bit 22 of the flag word at +0x64) is set through
//!   [`CarryServices::mark_thrown`]: 4a's `LifecycleFlags::set_thrown` is not on main (plan Q-4dS2-13).
//! - The floats the C passes as bit patterns through `int` parameters (`0x3E0F5C29`, `0x3E8F5C29`) are
//!   the floats 0.14 and 0.28.
//! - The state table (`D_808002F0_bsthrow`) is the getter [`throw_hook`].

use super::beak_barge::AttackServices;
use super::carry::{CarryServices, DROP_CARRIED};
use super::kazooie::hook_of;
use crate::actors::player::movement::physics::set_physics_mode;
use crate::actors::player::state_machine::StateScratch;
use crate::actors::player::{
    InterruptId, InterruptReply, PlayerAnimUpdateMode, PlayerPhysicsMode, PlayerSlot,
    PlayerStateId, PlayerStateTimerId, PlayersState, StateHook, StateScript, TurnMode,
    YawUpdateMode,
};
use bt_core::math::angle::yaw_towards_point;
use bt_render::animation::controller::PlaybackType;

/// The bound of the throw's functions.
pub trait ThrowBounds: PlayersState + AttackServices + CarryServices {}

impl<W> ThrowBounds for W where W: PlayersState + AttackServices + CarryServices {}

/// The item is released (word 0, +0x15C).
fn throw_released(scratch: &StateScratch) -> u32 {
    scratch.words[0]
}

/// The throw animation (`ASSET_11B`).
const THROW_ANIMATION: i16 = 0x11B;
/// The standing state (1), the state the throw ends in.
const STAND_STATE: PlayerStateId = PlayerStateId(1);
/// The timers the throw arms on the way to the stand (timers 0 and 1).
const FIRST_TIMER: PlayerStateTimerId = PlayerStateTimerId(0);
const SECOND_TIMER: PlayerStateTimerId = PlayerStateTimerId(1);
/// The interrupts the throw ignores (the codes 21, 28, 29, 30 and 37).
const IGNORED_INTERRUPTS: [InterruptId; 5] = [
    InterruptId(21),
    InterruptId(28),
    InterruptId(29),
    InterruptId(30),
    InterruptId(37),
];

/// The throw's enter hook (`bsthrow_entrypoint_0`).
#[doc(alias = "bsthrow_entrypoint_0")]
pub fn throw_enter<W: ThrowBounds>(world: &mut W, player: PlayerSlot) {
    let settings = world.animation_settings();
    let this = world.player_mut(player);
    let controller = this.animation.controller_mut();
    controller.reset(&settings);
    controller.set_animation_index(THROW_ANIMATION);
    controller.set_duration(1.0);
    controller.set_playback_type(PlaybackType::Once);
    controller.start();
    this.animation.set_update_mode(PlayerAnimUpdateMode::NORMAL);
    this.yaw.set_update_mode(YawUpdateMode(1));
    this.turn_control.set_mode(TurnMode(3));
    set_physics_mode(world, player, PlayerPhysicsMode(3));
    let this = world.player_mut(player);
    this.physics.set_target_speed(0.0);
    this.physics.set_velocity(None);
    this.scratch.words[0] = 0;
}

/// The throw's update hook (`bsthrow_entrypoint_1`): the item stays in the hands until it is released,
/// the player turns to the target, and the item is released at 35 % of the animation.
#[doc(alias = "bsthrow_entrypoint_1")]
pub fn throw_update<W: ThrowBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    let held = world.player(player).carry.held();
    if throw_released(&world.player(player).scratch) == 0
        && let Some(held) = held
    {
        world.hold_marker(player, held);
    }
    let position = world.position(player);
    let target = world.throw_target(player);
    let yaw = yaw_towards_point(&position, &target).unwrap_or(0.0);
    world.player_mut(player).yaw.set_ideal(yaw);
    if world.player(player).animation.is_at(0.35)
        && let Some(held) = held
    {
        world.player_mut(player).scratch.words[0] = 1;
        world.mark_thrown(held);
    }
    if world.player(player).animation.is_stopped() {
        next = STAND_STATE;
    }
    world.set_state(player, next);
}

/// The throw's exit hook (`bsthrow_entrypoint_2`): the item is no longer released; on the way to the
/// stand the two timers are armed.
#[doc(alias = "bsthrow_entrypoint_2")]
pub fn throw_exit<W: ThrowBounds>(world: &mut W, player: PlayerSlot) {
    let this = world.player_mut(player);
    this.scratch.words[0] = 0;
    if this.state.next() == STAND_STATE {
        this.state_timers.set(FIRST_TIMER, 0.14);
        this.state_timers.set(SECOND_TIMER, 0.28);
    }
}

/// The throw's interrupt hook (`bsthrow_entrypoint_4`): a drop lets go of the item while it is not
/// released, the codes the throw ignores are answered as ignored, the rest as most states do.
#[doc(alias = "bsthrow_entrypoint_4")]
pub fn throw_interrupt<W: ThrowBounds>(world: &mut W, player: PlayerSlot) {
    let interrupt = world.player(player).state.interrupt();
    if interrupt == DROP_CARRIED {
        if throw_released(&world.player(player).scratch) == 0 {
            let item = world.carried_item(player);
            world.hold_item(player, item);
        } else {
            world
                .player_mut(player)
                .state
                .set_reply(InterruptReply::IGNORED);
        }
    } else if IGNORED_INTERRUPTS.contains(&interrupt) {
        world
            .player_mut(player)
            .state
            .set_reply(InterruptReply::IGNORED);
    } else {
        world.answer_interrupt(player);
    }
}

/// The throw's state table (`D_808002F0_bsthrow`, `bsthrow_entrypoint_3`).
#[doc(alias = "bsthrow_entrypoint_3")]
#[must_use]
pub fn throw_hook<W: ThrowBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        throw_exit::<W>,
        throw_enter::<W>,
        throw_update::<W>,
        throw_interrupt::<W>,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::actors::player::states::beak_barge::probe::{AttackProbe, SLOT};

    #[test]
    fn the_exit_arms_the_timers_only_on_the_way_to_the_stand() {
        let mut probe = AttackProbe::new();
        probe.me().scratch.words[0] = 1;
        probe.me().state.next = PlayerStateId(1);
        throw_exit(&mut probe, SLOT);
        assert_eq!(probe.me().scratch.words[0], 0);
        assert_eq!(probe.me().state_timers.get(FIRST_TIMER), 0.14);
        assert_eq!(probe.me().state_timers.get(SECOND_TIMER), 0.28);
        let mut probe = AttackProbe::new();
        probe.me().state.next = PlayerStateId(2);
        throw_exit(&mut probe, SLOT);
        assert_eq!(probe.me().state_timers.get(FIRST_TIMER), 0.0);
        assert_eq!(probe.me().state_timers.get(SECOND_TIMER), 0.0);
    }

    #[test]
    fn the_enter_clears_the_release() {
        let mut probe = AttackProbe::new();
        probe.me().scratch.words[0] = 1;
        throw_enter(&mut probe, SLOT);
        assert_eq!(probe.me().scratch.words[0], 0);
        assert_eq!(probe.me().physics.target_speed(), 0.0);
    }

    #[test]
    fn the_interrupt_codes_pick_their_answers() {
        for code in [21, 28, 29, 30, 37] {
            let mut probe = AttackProbe::new();
            probe.me().state.interrupt = code;
            throw_interrupt(&mut probe, SLOT);
            assert_eq!(probe.me().state.reply, InterruptReply::IGNORED);
            assert!(probe.log.is_empty());
        }
        let mut probe = AttackProbe::new();
        probe.me().state.interrupt = 18;
        throw_interrupt(&mut probe, SLOT);
        assert_eq!(probe.log, ["carried_item", "hold_item(0,)"]);
        let mut probe = AttackProbe::new();
        probe.me().state.interrupt = 18;
        probe.me().scratch.words[0] = 1;
        throw_interrupt(&mut probe, SLOT);
        assert_eq!(probe.me().state.reply, InterruptReply::IGNORED);
        assert!(probe.log.is_empty());
        for code in [0, 17, 19, 22, 38] {
            let mut probe = AttackProbe::new();
            probe.me().state.interrupt = code;
            throw_interrupt(&mut probe, SLOT);
            assert_eq!(probe.log, ["answer_interrupt"]);
        }
    }

    #[test]
    fn the_hook_hands_out_the_four_functions_of_the_state() {
        type P = AttackProbe;
        let is = |script: StateScript, expected: StateHook<P>| {
            std::ptr::fn_addr_eq(throw_hook::<P>(script), expected)
        };
        assert!(is(StateScript::Exit, throw_exit::<P>));
        assert!(is(StateScript::Enter, throw_enter::<P>));
        assert!(is(StateScript::Update, throw_update::<P>));
        assert!(is(StateScript::Interrupt, throw_interrupt::<P>));
    }
}
