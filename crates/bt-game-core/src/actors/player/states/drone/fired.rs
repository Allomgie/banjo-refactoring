//! `actors::player::states::drone::fired` (TU `bs/drone/fired.c`): the drone's mode "fired" (the
//! plan `plans/4d/s1/drone.md`, C4).
//!
//! The player is launched on a knockback away from its facing, with a yelp of its form; the mode
//! ends in the form's falling state when the knockback has landed.
//!
//! Equivalence decisions:
//! - `bsdronefired_entrypoint_2` is the thin hook [`super::drone_answer_interrupt_later`] (an alias
//!   of it).
//! - The facing the player turns to is turned half a turn and applied at once
//!   (`yaw_setIdeal(yaw_getIdeal() + 180)`, `yaw_applyIdeal`): three services.
//! - A transformation without a yelp (every one but Banjo-Kazooie, Banjo, Kazooie and Mumbo)
//!   ends the enter hook after the yaw, as the original's `switch` returns.

use super::DroneModeBounds;
use crate::actors::player::state_machine::form_data::AnimationTable;
use crate::actors::player::{PlayerSlot, TransformationId};

/// The knockback's mode (the original's literal 2).
const FIRED_KNOCKBACK: i32 = 2;
/// Half a turn in degrees.
const HALF_TURN: f32 = 180.0;
/// The yelp's volume.
const YELP_VOLUME: i32 = 0x6D60;

/// The yelp of a transformation; `None` for the ones that make none.
fn yelp_of(transformation: TransformationId) -> Option<i32> {
    match transformation {
        TransformationId::BANJO_KAZOOIE | TransformationId::BANJO => Some(0x420),
        TransformationId::KAZOOIE => Some(0x598),
        TransformationId::MUMBO => Some(0x5A3),
        _ => None,
    }
}

/// The exit hook: the knockback ends (`bsdronefired_entrypoint_0`).
#[doc(alias = "bsdronefired_entrypoint_0")]
pub fn drone_fired_exit<W: DroneModeBounds>(world: &mut W, player: PlayerSlot) {
    world.end_knockback(player);
}

/// The enter hook: the form's fired animation, the knockback, the turn away and the yelp
/// (`bsdronefired_entrypoint_1`).
#[doc(alias = "bsdronefired_entrypoint_1")]
pub fn drone_fired_enter<W: DroneModeBounds>(world: &mut W, player: PlayerSlot) {
    let fired = world.state_animation(player, AnimationTable::Fired);
    world.play_loop_smooth(player, i32::from(fired.animation), fired.duration);
    world.start_knockback(player, FIRED_KNOCKBACK);
    let ideal = world.ideal_yaw(player);
    world.set_ideal_yaw(player, ideal + HALF_TURN);
    world.apply_ideal_yaw(player);
    let transformation = world.transformation(player);
    if let Some(yelp) = yelp_of(transformation) {
        let pitch = world.step_pitch_offset(player) + 1.0;
        world.play_voice_with_volume(player, yelp, pitch, YELP_VOLUME);
    }
}

/// The update hook: once the knockback has landed the player falls (`bsdronefired_entrypoint_3`).
#[doc(alias = "bsdronefired_entrypoint_3")]
pub fn drone_fired_update<W: DroneModeBounds>(world: &mut W, player: PlayerSlot) {
    if world.knockback_landed(player) {
        let falling = world.falling_state(player);
        world.set_state(player, falling);
    }
}

#[cfg(test)]
mod tests {
    use super::super::mode_probe::{ModeProbe, SLOT};
    use super::*;

    #[test]
    fn the_exit_ends_the_knockback() {
        let mut probe = ModeProbe::new();
        drone_fired_exit(&mut probe, SLOT);
        assert_eq!(probe.log, ["end_knockback"]);
    }

    #[test]
    fn the_enter_plays_the_fired_animation_and_starts_the_knockback_before_the_turn() {
        let mut probe = ModeProbe::new();
        probe.set("animation", 7);
        probe.set_float("duration", 0.75);
        probe.set_float("ideal_yaw", 30.0);
        drone_fired_enter(&mut probe, SLOT);
        assert_eq!(
            probe.log,
            [
                "state_animation(Fired,)",
                "play_loop_smooth(7, 0.75)",
                "start_knockback(2,)",
                "ideal_yaw",
                "set_ideal_yaw(210.0,)",
                "apply_ideal_yaw",
                "transformation"
            ]
        );
    }

    #[test]
    fn each_yelping_transformation_has_its_sound() {
        for (transformation, sound) in [(1, 0x420), (10, 0x420), (11, 0x598), (13, 0x5A3)] {
            let mut probe = ModeProbe::new();
            probe.set("transformation", transformation);
            probe.set_float("step_pitch_offset", 0.25);
            drone_fired_enter(&mut probe, SLOT);
            assert_eq!(
                probe.calls("play_voice_with_volume"),
                [format!("play_voice_with_volume({sound}, 1.25, 28000)")],
                "transformation {transformation}"
            );
            assert_eq!(probe.calls("step_pitch_offset").len(), 1);
        }
    }

    #[test]
    fn the_other_transformations_make_no_sound() {
        for transformation in (0..=0x14).filter(|t| ![1, 10, 11, 13].contains(t)) {
            let mut probe = ModeProbe::new();
            probe.set("transformation", transformation);
            drone_fired_enter(&mut probe, SLOT);
            assert!(probe.calls("play_voice_with_volume").is_empty());
            assert!(probe.calls("step_pitch_offset").is_empty());
        }
    }

    #[test]
    fn the_update_falls_once_the_knockback_has_landed() {
        let mut probe = ModeProbe::new();
        probe.set("knockback_landed", 1);
        probe.set("falling_state", 0x33);
        drone_fired_update(&mut probe, SLOT);
        assert_eq!(
            probe.log,
            [
                "knockback_landed",
                "falling_state",
                "set_state(PlayerStateId(51),)"
            ]
        );
        let mut probe = ModeProbe::new();
        drone_fired_update(&mut probe, SLOT);
        assert_eq!(probe.log, ["knockback_landed"]);
    }
}
