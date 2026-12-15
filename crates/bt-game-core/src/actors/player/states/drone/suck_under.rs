//! `actors::player::states::drone::suck_under` (TU `bs/drone/suckunder.c`): the drone's mode
//! "suck under" (the plan `plans/4d/s1/drone.md`, C5).
//!
//! The player is pulled down at a constant velocity while a form's animation plays, for the time
//! of timer 10; only four interrupts are answered at once.
//!
//! Equivalence decisions:
//! - `bsdronesuckunder_entrypoint_0` is the thin hook [`super::drone_release_position`] (an alias
//!   of it).
//! - The timer is the player's own step timer; the frame's time is asked only while the timer
//!   runs, as the original's decrement reads it only then.

use super::{DroneModeBounds, drone_answer_interrupt, drone_answer_interrupt_later};
use crate::actors::player::state_machine::form_data::AnimationTable;
use crate::actors::player::{
    InterruptId, PlayerAnimUpdateMode, PlayerPhysicsMode, PlayerSlot, StepTimerId, TurnMode,
    YawUpdateMode,
};
use bt_core::math::vec3::Vec3;

/// The timer of the pull (the original's timer 10).
const SUCK_TIME: StepTimerId = StepTimerId(10);
/// The time the pull lasts.
const SUCK_DURATION: f32 = 0.3;
/// The velocity the player is pulled down with.
const PULL_VELOCITY: f32 = -333.3333;

/// The interrupts that get the default answer at once.
const CODE_26: InterruptId = InterruptId(0x26);
const CODE_51: InterruptId = InterruptId(0x51);
const CODE_52: InterruptId = InterruptId(0x52);
const CODE_6A: InterruptId = InterruptId(0x6A);

/// Pulls the player down (`func_80800000_bsdronesuckunder`).
#[doc(alias = "func_80800000_bsdronesuckunder")]
pub fn pull_under<W: DroneModeBounds>(world: &mut W, player: PlayerSlot) {
    world.set_velocity(player, Some(Vec3::new(0.0, PULL_VELOCITY, 0.0)));
}

/// The enter hook: the bitten animation, the pull's time and the first pull
/// (`bsdronesuckunder_entrypoint_1`).
#[doc(alias = "bsdronesuckunder_entrypoint_1")]
pub fn drone_suck_under_enter<W: DroneModeBounds>(world: &mut W, player: PlayerSlot) {
    let bitten = world.state_animation(player, AnimationTable::Bitten);
    world.play_loop_smooth(player, i32::from(bitten.animation), bitten.duration);
    world.set_modes(
        player,
        PlayerAnimUpdateMode(1),
        YawUpdateMode(1),
        TurnMode(3),
        PlayerPhysicsMode(8),
    );
    world
        .player_mut(player)
        .step_timers
        .set(SUCK_TIME, SUCK_DURATION);
    world.set_keep_position(player, 1);
    pull_under(world, player);
}

/// The interrupt hook: four codes get the default answer, the rest waits
/// (`bsdronesuckunder_entrypoint_2`).
#[doc(alias = "bsdronesuckunder_entrypoint_2")]
pub fn drone_suck_under_interrupt<W: DroneModeBounds>(world: &mut W, player: PlayerSlot) {
    match world.interrupt_code(player) {
        CODE_26 | CODE_51 | CODE_52 | CODE_6A => drone_answer_interrupt(world, player),
        _ => drone_answer_interrupt_later(world, player),
    }
}

/// The update hook: the pull goes on while the time lasts, then the player is let go
/// (`bsdronesuckunder_entrypoint_3`).
#[doc(alias = "bsdronesuckunder_entrypoint_3")]
pub fn drone_suck_under_update<W: DroneModeBounds>(world: &mut W, player: PlayerSlot) {
    let delta = if world.player(player).step_timers.is_running(SUCK_TIME) {
        world.frame_delta()
    } else {
        0.0
    };
    let timers = &mut world.player_mut(player).step_timers;
    timers.count_down(SUCK_TIME, delta);
    if timers.is_running(SUCK_TIME) {
        pull_under(world, player);
    } else {
        world.set_velocity(player, None);
    }
}

#[cfg(test)]
mod tests {
    use super::super::mode_probe::{ModeProbe, SLOT};
    use super::*;

    #[test]
    fn the_pull_is_a_constant_velocity_downwards() {
        let mut probe = ModeProbe::new();
        pull_under(&mut probe, SLOT);
        assert_eq!(probe.velocity, Some(Some(Vec3::new(0.0, -333.3333, 0.0))));
    }

    #[test]
    fn the_enter_sets_the_animation_the_time_and_the_first_pull() {
        let mut probe = ModeProbe::new();
        probe.set("animation", 9);
        probe.set_float("duration", 2.0);
        drone_suck_under_enter(&mut probe, SLOT);
        assert_eq!(
            probe.log,
            [
                "state_animation(Bitten,)",
                "play_loop_smooth(9, 2.0)",
                "set_modes(PlayerAnimUpdateMode(1), YawUpdateMode(1), TurnMode(3), PlayerPhysicsMode(8))",
                "set_keep_position(1,)",
                "set_velocity(Some(Vec3 { x: 0.0, y: -333.3333, z: 0.0 }),)"
            ]
        );
        assert_eq!(probe.me().step_timers.get(StepTimerId(10)), 0.3);
    }

    #[test]
    fn the_four_codes_get_the_answer_and_the_rest_waits() {
        for code in 0..=0xFF {
            let mut probe = ModeProbe::new();
            probe.set("interrupt_code", code);
            drone_suck_under_interrupt(&mut probe, SLOT);
            let answer = if [0x26, 0x51, 0x52, 0x6A].contains(&code) {
                "answer_interrupt"
            } else {
                "answer_interrupt_later"
            };
            assert_eq!(probe.log, ["interrupt_code", answer], "code {code:#x}");
        }
    }

    #[test]
    fn the_update_counts_the_time_down_and_pulls_while_it_lasts() {
        let mut probe = ModeProbe::new();
        probe.me().step_timers.set(StepTimerId(10), 0.3);
        probe.set_float("frame_delta", 0.1);
        drone_suck_under_update(&mut probe, SLOT);
        assert_eq!(probe.me().step_timers.get(StepTimerId(10)), 0.3 - 0.1);
        assert_eq!(probe.log[0], "frame_delta");
        assert_eq!(probe.velocity, Some(Some(Vec3::new(0.0, -333.3333, 0.0))));
    }

    #[test]
    fn the_update_stops_the_player_when_the_time_has_run_out() {
        let mut probe = ModeProbe::new();
        probe.me().step_timers.set(StepTimerId(10), 0.05);
        probe.set_float("frame_delta", 0.1);
        drone_suck_under_update(&mut probe, SLOT);
        assert_eq!(probe.me().step_timers.get(StepTimerId(10)), 0.0);
        assert_eq!(probe.velocity, Some(None));
    }

    #[test]
    fn a_timer_that_is_zero_already_stops_the_player_without_asking_the_time() {
        let mut probe = ModeProbe::new();
        drone_suck_under_update(&mut probe, SLOT);
        assert!(probe.calls("frame_delta").is_empty());
        assert_eq!(probe.velocity, Some(None));
    }
}
