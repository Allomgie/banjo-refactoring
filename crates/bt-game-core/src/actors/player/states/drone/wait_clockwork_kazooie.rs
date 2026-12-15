//! `actors::player::states::drone::wait_clockwork_kazooie` (TU `bs/drone/waitbabykaz.c`): the
//! drone's mode "wait for the clockwork Kazooie" (the plan `plans/4d/s1/drone.md`, C6).
//!
//! Banjo-Kazooie stand idle while the clockwork Kazooie is played: the hits are forwarded to the
//! clockwork's player, and the mode ends when no player is the clockwork.
//!
//! Equivalence decisions:
//! - `bsdronewaitbabykaz_entrypoint_0` is the thin hook [`super::drone_do_nothing`] (an alias of
//!   it).
//! - The clockwork's slot is one service (the roster's look-up); the original's test is one
//!   comparison with -1 (`PlayerSlot::NONE`), as the plan's O4.
//! - The interrupt has three answers: the codes of the hits answer, forward the interrupt to the
//!   clockwork and reply 2; 0x15, 0x1C, 0x1D and 0x1E answer nothing; every other code, 0x6B
//!   included (the original answers it and falls to the `break`), gets the default answer.

use super::{DroneModeBounds, drone_answer_interrupt};
use crate::actors::player::state_machine::form_data::AnimationTable;
use crate::actors::player::{
    InterruptId, InterruptReply, PlayerAnimUpdateMode, PlayerPhysicsMode, PlayerSlot,
    PlayerStateId, TurnMode, YawUpdateMode,
};

/// The interrupt the clockwork's player gets for a hit.
const CODE_87: InterruptId = InterruptId(0x87);

/// Whether the code is one of the hits that are forwarded to the clockwork.
fn is_forwarded_hit(code: InterruptId) -> bool {
    matches!(
        code.0,
        0x20 | 0x21 | 0x24 | 0x2D | 0x2E | 0x2F | 0x4E | 0x51 | 0x52 | 0x59 | 0x5A | 0x5B | 0x5C
    )
}

/// Whether the code gets no answer at all.
fn is_unanswered(code: InterruptId) -> bool {
    matches!(code.0, 0x15 | 0x1C | 0x1D | 0x1E)
}

/// The enter hook: the form's look animation (`bsdronewaitbabykaz_entrypoint_1`).
#[doc(alias = "bsdronewaitbabykaz_entrypoint_1")]
pub fn drone_wait_clockwork_enter<W: DroneModeBounds>(world: &mut W, player: PlayerSlot) {
    let look = world.state_animation(player, AnimationTable::Look);
    world.play_loop_smooth(player, i32::from(look.animation), look.duration);
    world.set_modes(
        player,
        PlayerAnimUpdateMode(1),
        YawUpdateMode(1),
        TurnMode(3),
        PlayerPhysicsMode(2),
    );
}

/// The interrupt hook (`bsdronewaitbabykaz_entrypoint_2`).
#[doc(alias = "bsdronewaitbabykaz_entrypoint_2")]
pub fn drone_wait_clockwork_interrupt<W: DroneModeBounds>(world: &mut W, player: PlayerSlot) {
    let code = world.interrupt_code(player);
    if is_forwarded_hit(code) {
        drone_answer_interrupt(world, player);
        let clockwork = world.clockwork_slot();
        if clockwork != PlayerSlot::NONE {
            world.send_interrupt(clockwork, CODE_87);
        }
        world.set_reply(player, InterruptReply::ACCEPTED);
    } else if !is_unanswered(code) {
        drone_answer_interrupt(world, player);
    }
}

/// The update hook: with no clockwork player left the form rests
/// (`bsdronewaitbabykaz_entrypoint_3`).
#[doc(alias = "bsdronewaitbabykaz_entrypoint_3")]
pub fn drone_wait_clockwork_update<W: DroneModeBounds>(world: &mut W, player: PlayerSlot) {
    let mut next_state = PlayerStateId::NONE;
    let clockwork = world.clockwork_slot();
    if clockwork == PlayerSlot::NONE {
        next_state = world.resting_state(player);
    }
    world.set_state(player, next_state);
}

#[cfg(test)]
mod tests {
    use super::super::mode_probe::{ModeProbe, SLOT};
    use super::*;

    /// A probe where player 2 is the clockwork Kazooie.
    fn probe_with_clockwork() -> ModeProbe {
        let mut probe = ModeProbe::new();
        probe.set("clockwork_slot", 2);
        probe
    }

    #[test]
    fn the_enter_plays_the_look_animation() {
        let mut probe = ModeProbe::new();
        probe.set("animation", 5);
        probe.set_float("duration", 1.0);
        drone_wait_clockwork_enter(&mut probe, SLOT);
        assert_eq!(
            probe.log,
            [
                "state_animation(Look,)",
                "play_loop_smooth(5, 1.0)",
                "set_modes(PlayerAnimUpdateMode(1), YawUpdateMode(1), TurnMode(3), PlayerPhysicsMode(2))"
            ]
        );
    }

    #[test]
    fn a_hit_is_answered_forwarded_and_replied() {
        for code in [0x20, 0x21, 0x24, 0x2D, 0x2E, 0x2F, 0x4E]
            .into_iter()
            .chain([0x51, 0x52, 0x59, 0x5A, 0x5B, 0x5C])
        {
            let mut probe = probe_with_clockwork();
            probe.set("interrupt_code", code);
            drone_wait_clockwork_interrupt(&mut probe, SLOT);
            assert_eq!(
                probe.log,
                [
                    "interrupt_code".to_string(),
                    "answer_interrupt".to_string(),
                    "clockwork_slot".to_string(),
                    "send_interrupt(PlayerSlot(2), InterruptId(135))".to_string(),
                    "set_reply(InterruptReply(2),)".to_string()
                ],
                "code {code:#x}"
            );
        }
    }

    #[test]
    fn a_hit_without_a_clockwork_is_answered_and_replied_but_not_forwarded() {
        let mut probe = ModeProbe::new();
        probe.set("interrupt_code", 0x20);
        drone_wait_clockwork_interrupt(&mut probe, SLOT);
        assert_eq!(
            probe.log,
            [
                "interrupt_code",
                "answer_interrupt",
                "clockwork_slot",
                "set_reply(InterruptReply(2),)"
            ]
        );
    }

    #[test]
    fn four_codes_get_no_answer() {
        for code in [0x15, 0x1C, 0x1D, 0x1E] {
            let mut probe = probe_with_clockwork();
            probe.set("interrupt_code", code);
            drone_wait_clockwork_interrupt(&mut probe, SLOT);
            assert_eq!(probe.log, ["interrupt_code"], "code {code:#x}");
        }
    }

    #[test]
    fn every_other_code_gets_the_default_answer() {
        for code in (0..=0xFF).filter(|c| {
            ![0x20, 0x21, 0x24, 0x2D, 0x2E, 0x2F, 0x4E, 0x51, 0x52]
                .iter()
                .chain(&[0x59, 0x5A, 0x5B, 0x5C, 0x15, 0x1C, 0x1D, 0x1E])
                .any(|x| x == c)
        }) {
            let mut probe = probe_with_clockwork();
            probe.set("interrupt_code", code);
            drone_wait_clockwork_interrupt(&mut probe, SLOT);
            assert_eq!(
                probe.log,
                ["interrupt_code", "answer_interrupt"],
                "code {code:#x}"
            );
        }
    }

    #[test]
    fn the_update_rests_when_no_player_is_the_clockwork() {
        let mut probe = ModeProbe::new();
        probe.set("resting_state", 0x44);
        drone_wait_clockwork_update(&mut probe, SLOT);
        assert_eq!(
            probe.log,
            [
                "clockwork_slot",
                "resting_state",
                "set_state(PlayerStateId(68),)"
            ]
        );
    }

    #[test]
    fn the_update_changes_nothing_while_the_clockwork_plays() {
        let mut probe = probe_with_clockwork();
        probe.set("resting_state", 0x44);
        drone_wait_clockwork_update(&mut probe, SLOT);
        assert_eq!(
            probe.log,
            ["clockwork_slot", "set_state(PlayerStateId(0),)"]
        );
    }
}
