//! `actors::player::states::rebound` (TU `bs/rebound.c`, overlay `bsrebound`): Banjo-Kazooie's
//! rebound (state 0x56), the stronger knockback of the bounce of 4c-4 from bouncing off
//! something, ending in the stand, the tumbling fall or the fall. Its services are `ow`'s
//! ([`BounceServices`](super::ow::BounceServices)).
//!
//! Equivalence decisions:
//! - `ow`'s and the rebound's exits are two functions of two families; the getter of one does
//!   not name the other's function (the plan's §10).
//! - The state table (`D_80800120_bsrebound`) is the getter [`rebound_hook`]; its interrupt
//!   entry is `func_80099AA8` ([`StateAnswers::answer_interrupt_later`]).

use super::answers::StateAnswers;
use super::kazooie::hook_of;
use super::ow::BounceBounds;
use crate::actors::player::{PlayerSlot, PlayerStateId, StateHook, StateScript};

/// The rebound's animation (`ASSET_0F`).
const REBOUND_ANIMATION: i32 = 0x0F;

/// The states: the stand, the fall and the tumbling fall.
pub const STAND_STATE: PlayerStateId = PlayerStateId(0x01);
const FALL_STATE: PlayerStateId = PlayerStateId(0x2F);
const FALL_DAMAGE_STATE: PlayerStateId = PlayerStateId(0x3D);

/// The rebound's enter hook (`func_80800000_bsrebound`, F12, C14): the heavy knockback and its
/// animation.
#[doc(alias = "func_80800000_bsrebound")]
pub fn rebound_enter<W: BounceBounds>(world: &mut W, player: PlayerSlot) {
    world.start_knockback(player, 2);
    world.play_knockback_animation(player, REBOUND_ANIMATION, 0.5823);
}

/// The rebound's update hook (`func_80800038_bsrebound`): the player steers while thrown, the
/// stand when the knockback is over; in its second phase the damage ahead ends in the tumbling
/// fall, and a stopped animation with the player falling far in the fall.
#[doc(alias = "func_80800038_bsrebound")]
pub fn rebound_update<W: BounceBounds>(world: &mut W, player: PlayerSlot) {
    let mut next = PlayerStateId::NONE;
    if world.knocked_into_air(player) {
        world.apply_walk_speed(player);
    }
    if world.knockback_done(player) {
        next = STAND_STATE;
    }
    if world.knockback_phase(player) == 2 {
        if world.will_take_fall_damage(player) {
            next = FALL_DAMAGE_STATE;
        }
        if world.player(player).animation.controller().is_stopped() && world.is_falling_far(player)
        {
            next = FALL_STATE;
        }
    }
    world.set_state(player, next);
}

/// The rebound's exit hook (`func_808000EC_bsrebound`): the knockback ends.
#[doc(alias = "func_808000EC_bsrebound")]
pub fn rebound_exit<W: BounceBounds>(world: &mut W, player: PlayerSlot) {
    world.end_knockback(player);
}

/// The rebound's state table (`D_80800120_bsrebound`, `bsrebound_entrypoint_0`).
#[doc(alias = "bsrebound_entrypoint_0")]
#[must_use]
pub fn rebound_hook<W: BounceBounds>(script: StateScript) -> StateHook<W> {
    hook_of(
        script,
        rebound_exit::<W>,
        rebound_enter::<W>,
        rebound_update::<W>,
        <W as StateAnswers>::answer_interrupt_later,
    )
}

#[cfg(test)]
mod tests {
    use super::super::jump::probe::{clear_answers, set_answer};
    use super::*;
    use crate::actors::player::states::beak_barge::probe::{AttackProbe, SLOT};

    fn fresh() -> AttackProbe {
        clear_answers();
        AttackProbe::new()
    }

    #[test]
    fn the_enter_starts_the_heavy_knockback_with_its_animation() {
        let mut probe = fresh();
        rebound_enter(&mut probe, SLOT);
        assert_eq!(
            probe.log,
            [
                format!("start_knockback{:?}", (2,)),
                format!("play_knockback_animation{:?}", (0x0F, 0.5823_f32)),
            ]
        );
    }

    #[test]
    fn the_update_stands_when_the_knockback_is_over_and_falls_far_from_a_stopped_animation() {
        let mut probe = fresh();
        set_answer("knockback_done", 1);
        rebound_update(&mut probe, SLOT);
        assert_eq!(probe.calls("set_state"), ["set_state(PlayerStateId(1),)"]);
        let mut probe = fresh();
        set_answer("knockback_phase", 2);
        set_answer("is_falling_far", 1);
        probe
            .me()
            .animation
            .controller_mut()
            .set_playback_type(bt_render::animation::controller::PlaybackType::Stopped);
        rebound_update(&mut probe, SLOT);
        assert_eq!(probe.calls("is_falling_far").len(), 1);
    }

    #[test]
    fn the_exit_ends_the_knockback() {
        let mut probe = fresh();
        rebound_exit(&mut probe, SLOT);
        assert_eq!(probe.log, ["end_knockback"]);
    }

    #[test]
    fn the_hook_hands_out_the_four_functions_of_the_state() {
        type P = AttackProbe;
        let is = |script: StateScript, expected: StateHook<P>| {
            std::ptr::fn_addr_eq(rebound_hook::<P>(script), expected)
        };
        assert!(is(StateScript::Exit, rebound_exit::<P>));
        assert!(is(StateScript::Enter, rebound_enter::<P>));
        assert!(is(StateScript::Update, rebound_update::<P>));
        assert!(is(
            StateScript::Interrupt,
            <P as StateAnswers>::answer_interrupt_later
        ));
    }
}
