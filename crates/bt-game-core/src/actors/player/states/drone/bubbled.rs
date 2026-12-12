//! `actors::player::states::drone::bubbled` (TU `bs/drone/bubbled.c`): the drone's modes
//! "bubbled" (rows 11) and "bubbled again" (row 12) (the plan `plans/4d/s1/drone_walks.md`, C14
//! and C15).
//!
//! The player is trapped in a bubble an actor holds; struggling speeds the animation up; the
//! captor is told when the player leaves.
//!
//! Equivalence decisions:
//! - The bubble's two floats are the drone block's own fields (`Drone::bubble_struggle`,
//!   `Drone::bubble_duration`, +0x40 and +0x44), the captor its `captor` (+0x48).
//! - Message 0x2C, sent to the captor, is [`Message::OWNER_GONE`] (the framework's name of the
//!   value, which the plan proposed as `LEFT_BUBBLE`). The original passes the player as a
//!   fourth argument the callee does not take: the port drops it. The reply is dropped too.
//! - `func_80800000_bsdronebubbled` reads the captor without testing it; its only caller (the
//!   exit hook) tests it first, so [`release_captor`] requires one.
//! - The interrupt's `HIT_FROM_MARKER` (0x21) and the default arm call the same function: one
//!   arm.
//! - `bsdronebubbled_entrypoint_0` calls `func_80800000_bsdronebubbled` without arguments: the
//!   player in the register is the hook's own.
//! - Everything the modes ask of other owners' code is a method of
//!   [`DroneWalkServices`](crate::actors::player::states::drone::DroneWalkServices).

use super::{DroneWalkBounds, drone_answer_interrupt};
use crate::actors::framework::messages::Message;
use crate::actors::player::state_machine::form_data::AnimationTable;
use crate::actors::player::{
    InterruptId, InterruptReply, PlayerAnimUpdateMode, PlayerPhysicsMode, PlayerSlot, TurnMode,
    YawUpdateMode,
};
use bt_core::math::scalar::{lerp, min_f32};
use bt_core::time::countdown_step;

/// How much a struggle adds to the struggle value, and its most.
const STRUGGLE_STEP: f32 = 0.2;
const STRUGGLE_MAX: f32 = 1.0;
/// How fast the struggle value decays (per second).
const STRUGGLE_DECAY: f32 = 5.0 / 6.0;
/// The animation's duration at the full struggle, over its duration at none.
const STRUGGLE_SPEED_UP: f32 = 1.0 / 3.0;
/// The bubbled-again animation runs at twice the duration.
const AGAIN_SLOW_DOWN: f32 = 2.0;

/// Tells the captor the player left and forgets it (`func_80800000_bsdronebubbled`).
///
/// # Panics
///
/// If the drone block has no captor.
#[doc(alias = "func_80800000_bsdronebubbled")]
pub fn release_captor<W: DroneWalkBounds>(world: &mut W, player: PlayerSlot) {
    let captor = world
        .player_mut(player)
        .drone
        .captor
        .take()
        .expect("a bubbled player is released with its captor set");
    world.send_to_marker(captor, Message::OWNER_GONE, player.0);
}

/// The exit hook of the bubbled mode: a captor is told the player left
/// (`bsdronebubbled_entrypoint_0`).
#[doc(alias = "bsdronebubbled_entrypoint_0")]
pub fn drone_bubbled_exit<W: DroneWalkBounds>(world: &mut W, player: PlayerSlot) {
    if world.player(player).drone.captor.is_some() {
        release_captor(world, player);
    }
}

/// The enter hook of the bubbled mode: the animation plays, the struggle starts at none
/// (`bsdronebubbled_entrypoint_1`).
#[doc(alias = "bsdronebubbled_entrypoint_1")]
pub fn drone_bubbled_enter<W: DroneWalkBounds>(world: &mut W, player: PlayerSlot) {
    let bubbled = world.state_animation(player, AnimationTable::Bubbled);
    world.play_loop_smooth(player, i32::from(bubbled.animation), bubbled.duration);
    let drone = &mut world.player_mut(player).drone;
    drone.bubble_duration = bubbled.duration;
    drone.bubble_struggle = 0.0;
    world.set_modes(
        player,
        PlayerAnimUpdateMode(1),
        YawUpdateMode(1),
        TurnMode(3),
        PlayerPhysicsMode(7),
    );
    world.play_step_sound(player);
}

/// The interrupt hook of the bubbled mode: the bubble's own codes, the rest gets the default
/// answer (`bsdronebubbled_entrypoint_2`).
#[doc(alias = "bsdronebubbled_entrypoint_2")]
pub fn drone_bubbled_interrupt<W: DroneWalkBounds>(world: &mut W, player: PlayerSlot) {
    match world.interrupt_code(player) {
        InterruptId::BUBBLED => world.set_reply(player, InterruptReply::IGNORED),
        InterruptId::BUBBLE_POPPED => {
            let state = world.resting_state(player);
            world.set_state(player, state);
        }
        InterruptId::BUBBLE_STRUGGLE => {
            let drone = &mut world.player_mut(player).drone;
            drone.bubble_struggle = min_f32(STRUGGLE_MAX, drone.bubble_struggle + STRUGGLE_STEP);
        }
        _ => drone_answer_interrupt(world, player),
    }
}

/// The update hook of the bubbled mode: the struggle decays and the animation's duration follows
/// it (`bsdronebubbled_entrypoint_3`).
#[doc(alias = "bsdronebubbled_entrypoint_3")]
pub fn drone_bubbled_update<W: DroneWalkBounds>(world: &mut W, player: PlayerSlot) {
    let base = world.player(player).drone.bubble_duration;
    let delta = world.frame_delta();
    countdown_step(
        &mut world.player_mut(player).drone.bubble_struggle,
        delta * STRUGGLE_DECAY,
    );
    let struggle = world.player(player).drone.bubble_struggle;
    let duration = lerp(struggle, base, base * STRUGGLE_SPEED_UP);
    world.set_animation_duration(player, duration);
}

/// The enter hook of the bubbled-again mode: the animation at twice the duration
/// (`bsdronebubbled_entrypoint_5`).
#[doc(alias = "bsdronebubbled_entrypoint_5")]
pub fn drone_bubbled_again_enter<W: DroneWalkBounds>(world: &mut W, player: PlayerSlot) {
    let bubbled = world.state_animation(player, AnimationTable::Bubbled);
    let duration = bubbled.duration * AGAIN_SLOW_DOWN;
    world.play_loop_smooth(player, i32::from(bubbled.animation), duration);
    world.set_modes(
        player,
        PlayerAnimUpdateMode(1),
        YawUpdateMode(1),
        TurnMode(3),
        PlayerPhysicsMode(7),
    );
}

#[cfg(test)]
mod tests {
    use super::super::walk_probe::{SLOT, WalkProbe};
    use super::*;
    use crate::actors::framework::markers::MarkerId;
    use crate::actors::player::PlayersState;

    #[test]
    fn the_captor_is_told_and_forgotten() {
        let mut probe = WalkProbe::new();
        probe.me().drone.captor = Some(MarkerId(9));
        release_captor(&mut probe, SLOT);
        assert_eq!(probe.log, ["send_to_marker(MarkerId(9), Message(44), 1)"]);
        assert_eq!(probe.player(SLOT).drone.captor, None);
    }

    #[test]
    #[should_panic(expected = "captor set")]
    fn releasing_without_a_captor_panics() {
        release_captor(&mut WalkProbe::new(), SLOT);
    }

    #[test]
    fn the_exit_releases_a_captor_only_when_there_is_one() {
        let mut probe = WalkProbe::new();
        drone_bubbled_exit(&mut probe, SLOT);
        assert!(probe.log.is_empty());
        probe.me().drone.captor = Some(MarkerId(0));
        drone_bubbled_exit(&mut probe, SLOT);
        assert_eq!(probe.calls("send_to_marker").len(), 1);
        assert_eq!(probe.player(SLOT).drone.captor, None);
    }

    #[test]
    fn the_enter_plays_the_animation_and_starts_without_a_struggle() {
        let mut probe = WalkProbe::new();
        probe.set("animation", 70);
        probe.set_float("duration", 1.25);
        probe.me().drone.bubble_struggle = 0.9;
        drone_bubbled_enter(&mut probe, SLOT);
        assert_eq!(
            probe.log,
            [
                "state_animation(Bubbled,)",
                "play_loop_smooth(70, 1.25)",
                "set_modes(PlayerAnimUpdateMode(1), YawUpdateMode(1), TurnMode(3), PlayerPhysicsMode(7))",
                "play_step_sound",
            ]
        );
        assert_eq!(probe.player(SLOT).drone.bubble_duration, 1.25);
        assert_eq!(probe.player(SLOT).drone.bubble_struggle, 0.0);
    }

    #[test]
    fn the_bubbled_interrupts_are_answered_by_code() {
        let run = |code: i32, struggle: f32| {
            let mut probe = WalkProbe::new();
            probe.set("interrupt_code", i64::from(code));
            probe.set("resting_state", 12);
            probe.me().drone.bubble_struggle = struggle;
            drone_bubbled_interrupt(&mut probe, SLOT);
            (probe.log.clone(), probe.player(SLOT).drone.bubble_struggle)
        };
        assert_eq!(
            run(0x6F, 0.5).0,
            ["interrupt_code", "set_reply(InterruptReply(1),)"]
        );
        assert_eq!(
            run(0x70, 0.5).0,
            [
                "interrupt_code",
                "resting_state",
                "set_state(PlayerStateId(12),)"
            ]
        );
        let (log, struggle) = run(0x7B, 0.5);
        assert_eq!(log, ["interrupt_code"]);
        assert_eq!(struggle, 0.5 + 0.2);
        assert_eq!(run(0x7B, 0.9).1, 1.0);
        assert_eq!(run(0x7B, 1.0).1, 1.0);
        for code in [0x21, 0x6E, 0x71, 0x7C, 0] {
            let (log, struggle) = run(code, 0.5);
            assert_eq!(log, ["interrupt_code", "answer_interrupt"], "{code:#x}");
            assert_eq!(struggle, 0.5);
        }
    }

    #[test]
    fn the_struggle_decays_and_shortens_the_animation() {
        let mut probe = WalkProbe::new();
        probe.set_float("frame_delta", 0.6);
        {
            let drone = &mut probe.me().drone;
            drone.bubble_duration = 3.0;
            drone.bubble_struggle = 1.0;
        }
        drone_bubbled_update(&mut probe, SLOT);
        let struggle = probe.player(SLOT).drone.bubble_struggle;
        assert!((struggle - 0.5).abs() < 1.0e-6, "{struggle}");
        // lerp(0.5, 3.0, 1.0) = 2.0
        assert_eq!(probe.log.len(), 2);
        assert_eq!(probe.log[0], "frame_delta");
        assert!(
            probe.log[1].starts_with("set_animation_duration(2.0"),
            "{:?}",
            probe.log
        );
    }

    #[test]
    fn the_struggle_stops_at_zero_and_keeps_the_full_duration() {
        let mut probe = WalkProbe::new();
        {
            let drone = &mut probe.me().drone;
            drone.bubble_duration = 3.0;
            drone.bubble_struggle = 0.01;
        }
        drone_bubbled_update(&mut probe, SLOT);
        assert_eq!(probe.player(SLOT).drone.bubble_struggle, 0.0);
        assert_eq!(
            probe.calls("set_animation_duration"),
            ["set_animation_duration(3.0,)"]
        );
    }

    #[test]
    fn the_again_enter_plays_at_twice_the_duration() {
        let mut probe = WalkProbe::new();
        probe.set("animation", 70);
        probe.set_float("duration", 1.25);
        drone_bubbled_again_enter(&mut probe, SLOT);
        assert_eq!(
            probe.log,
            [
                "state_animation(Bubbled,)",
                "play_loop_smooth(70, 2.5)",
                "set_modes(PlayerAnimUpdateMode(1), YawUpdateMode(1), TurnMode(3), PlayerPhysicsMode(7))",
            ]
        );
    }
}
