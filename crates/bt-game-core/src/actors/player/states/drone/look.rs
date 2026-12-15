//! `actors::player::states::drone::look` (TU `bs/drone/look.c`): the drone's mode "look" (the plan
//! `plans/4d/s1/drone.md`, C3).
//!
//! The game forces the first person: the player plays the form's look animation, stands still and
//! enters the first person; the mode ends when the first person does.
//!
//! Equivalence decisions:
//! - `bsdronelook_entrypoint_4` is the thin hook [`super::drone_answer_interrupt`] (an alias of it).
//! - [`clamp_look_pitch`] is pure: any `f32` is valid, NaN and the infinities included, and the
//!   result is the original's `max`/`min` pair applied as it is (`bt_core`'s `max_f32` and `min_f32`).
//! - The calls `_bafpctrl_entrypoint_4()`, `_bafpctrl_entrypoint_13`, `_6` and the first-person
//!   camera calls are one service each ([`super::DroneModeServices`]); the original passes the player in
//!   a register the callee does not use in one place (`_bafpctrl_entrypoint_4()` in the exit and
//!   the update), so it is always the player's own mode that is asked.

use super::DroneModeBounds;
use crate::actors::player::state_machine::form_data::AnimationTable;
use crate::actors::player::{
    FirstPersonMode, PlayerAnimUpdateMode, PlayerPhysicsMode, PlayerSlot, PlayerStateId,
    TransformationId, TurnMode, YawUpdateMode,
};
use bt_core::math::scalar::{max_f32, min_f32};

/// The first-person control's mode "available" (the player may enter the first person).
const FIRST_PERSON_AVAILABLE: FirstPersonMode = FirstPersonMode(2);
/// The first-person control's mode "active".
const FIRST_PERSON_ACTIVE: FirstPersonMode = FirstPersonMode(3);

/// The first-person options the transformations that look through a head of their own set
/// (the original's literals 4 and 1).
const LOOK_OPTION: i32 = 4;
const LOOK_OPTION_VALUE: i32 = 1;

/// The pitch above which the look wraps to the upward range, and the limits of the three ranges
/// (degrees): the look up (292 and on), down (-65) and the horizon (70).
const WRAPPED_PITCH: f32 = 180.0;
const LOOK_UP_LIMIT: f32 = 292.0;
const LOOK_DOWN_LIMIT: f32 = -65.0;
const LOOK_FORWARD_LIMIT: f32 = 70.0;

/// Whether the transformation looks with a head of its own: the first person is then given the
/// option (the original's `switch` over ten transformations).
fn has_look_option(transformation: TransformationId) -> bool {
    matches!(
        transformation,
        TransformationId::SNOWBALL
            | TransformationId::STONY
            | TransformationId::BANJO
            | TransformationId::MUMBO
            | TransformationId::GOLDEN_GOLIATH
            | TransformationId::DETONATOR
            | TransformationId::VAN
            | TransformationId::CLOCKWORK_KAZOOIE
            | TransformationId::TREX_SMALL
            | TransformationId::TREX_LARGE
    )
}

/// The exit hook: an available first person is allowed again; an allowed one is left
/// (`bsdronelook_entrypoint_0`).
#[doc(alias = "bsdronelook_entrypoint_0")]
pub fn drone_look_exit<W: DroneModeBounds>(world: &mut W, player: PlayerSlot) {
    if world.first_person_mode(player) == FIRST_PERSON_AVAILABLE {
        world.allow_first_person(player, 1);
    }
    if world.first_person_allowed(player) {
        world.leave_first_person_camera(player);
        world.leave_first_person(player);
    }
}

/// The enter hook: the form's look animation, no movement, and the first person is entered unless
/// it is active (`bsdronelook_entrypoint_1`).
#[doc(alias = "bsdronelook_entrypoint_1")]
pub fn drone_look_enter<W: DroneModeBounds>(world: &mut W, player: PlayerSlot) {
    let look = world.state_animation(player, AnimationTable::Look);
    world.play_loop_smooth(player, i32::from(look.animation), look.duration);
    world.set_modes(
        player,
        PlayerAnimUpdateMode(1),
        YawUpdateMode(1),
        TurnMode(3),
        PlayerPhysicsMode(2),
    );
    world.set_target_speed(player, 0.0);
    world.set_velocity(player, None);
    if world.first_person_mode(player) != FIRST_PERSON_ACTIVE {
        world.enter_first_person_camera(player);
        let transformation = world.transformation(player);
        if has_look_option(transformation) {
            world.set_first_person_options(player, LOOK_OPTION, LOOK_OPTION_VALUE);
        }
        world.set_first_person_mode(player, FIRST_PERSON_ACTIVE);
    }
}

/// A first-person pitch held inside the look's limits (`bsdronelook_entrypoint_2`): above 180 the
/// pitch is at least 292, below -65 at least -65, else at most 70.
#[doc(alias = "bsdronelook_entrypoint_2")]
#[must_use]
pub fn clamp_look_pitch(pitch: f32) -> f32 {
    if pitch > WRAPPED_PITCH {
        return max_f32(LOOK_UP_LIMIT, pitch);
    }
    if pitch < LOOK_DOWN_LIMIT {
        return max_f32(LOOK_DOWN_LIMIT, pitch);
    }
    min_f32(LOOK_FORWARD_LIMIT, pitch)
}

/// The update hook: with the first person over, the player rests (`bsdronelook_entrypoint_3`).
#[doc(alias = "bsdronelook_entrypoint_3")]
pub fn drone_look_update<W: DroneModeBounds>(world: &mut W, player: PlayerSlot) {
    let mut next_state = PlayerStateId::NONE;
    if world.first_person_mode(player) != FIRST_PERSON_ACTIVE
        && !world.first_person_by_interrupt(player)
    {
        next_state = world.resting_state(player);
    }
    world.set_state(player, next_state);
}

#[cfg(test)]
mod tests {
    use super::super::mode_probe::{ModeProbe, SLOT};
    use super::*;
    use crate::actors::player::StateHook;

    #[test]
    fn the_exit_allows_an_available_first_person_and_leaves_an_allowed_one() {
        let mut probe = ModeProbe::new();
        probe.set("first_person_mode", 2);
        probe.set("first_person_allowed", 1);
        drone_look_exit(&mut probe, SLOT);
        assert_eq!(
            probe.log,
            [
                "first_person_mode",
                "allow_first_person(1,)",
                "first_person_allowed",
                "leave_first_person_camera",
                "leave_first_person"
            ]
        );
    }

    #[test]
    fn the_exit_does_nothing_for_other_modes_and_when_not_allowed() {
        for mode in [0, 1, 3, 4] {
            let mut probe = ModeProbe::new();
            probe.set("first_person_mode", mode);
            drone_look_exit(&mut probe, SLOT);
            assert_eq!(probe.log, ["first_person_mode", "first_person_allowed"]);
        }
    }

    #[test]
    fn the_enter_plays_the_look_animation_and_stands_still() {
        let mut probe = ModeProbe::new();
        probe.set("animation", 0x123);
        probe.set_float("duration", 1.5);
        probe.set("first_person_mode", 3);
        drone_look_enter(&mut probe, SLOT);
        assert_eq!(
            probe.log,
            [
                "state_animation(Look,)",
                "play_loop_smooth(291, 1.5)",
                "set_modes(PlayerAnimUpdateMode(1), YawUpdateMode(1), TurnMode(3), PlayerPhysicsMode(2))",
                "set_target_speed(0.0,)",
                "set_velocity(None,)",
                "first_person_mode"
            ]
        );
        assert_eq!(probe.velocity, Some(None));
    }

    #[test]
    fn the_enter_enters_the_first_person_with_the_option_of_ten_transformations() {
        for transformation in 0..=0x14u8 {
            let mut probe = ModeProbe::new();
            probe.set("first_person_mode", 1);
            probe.set("transformation", i64::from(transformation));
            drone_look_enter(&mut probe, SLOT);
            let option = probe.calls("set_first_person_options");
            let listed = matches!(transformation, 2 | 8 | 10 | 13..=19);
            assert_eq!(
                option,
                if listed {
                    vec!["set_first_person_options(4, 1)"]
                } else {
                    vec![]
                },
                "transformation {transformation}"
            );
            assert_eq!(probe.calls("enter_first_person_camera").len(), 1);
            assert_eq!(
                probe.calls("set_first_person_mode"),
                ["set_first_person_mode(FirstPersonMode(3),)"]
            );
        }
    }

    #[test]
    fn the_enter_leaves_an_active_first_person_alone() {
        let mut probe = ModeProbe::new();
        probe.set("first_person_mode", 3);
        drone_look_enter(&mut probe, SLOT);
        assert!(probe.calls("enter_first_person_camera").is_empty());
        assert!(probe.calls("transformation").is_empty());
        assert!(probe.calls("set_first_person").is_empty());
    }

    #[test]
    fn the_pitch_is_held_inside_the_three_ranges() {
        for (pitch, expected) in [
            (0.0, 0.0),
            (69.0, 69.0),
            (70.0, 70.0),
            (100.0, 70.0),
            (180.0, 70.0),
            (180.5, 292.0),
            (200.0, 292.0),
            (291.0, 292.0),
            (292.0, 292.0),
            (300.0, 300.0),
            (-65.0, -65.0),
            (-64.0, -64.0),
            (-65.5, -65.0),
            (-70.0, -65.0),
            (-300.0, -65.0),
        ] {
            assert_eq!(clamp_look_pitch(pitch), expected, "pitch {pitch}");
        }
    }

    #[test]
    fn the_pitch_clamp_takes_the_infinities_and_nan_as_the_original_does() {
        assert_eq!(clamp_look_pitch(f32::INFINITY), f32::INFINITY);
        assert_eq!(clamp_look_pitch(f32::NEG_INFINITY), -65.0);
        assert_eq!(
            clamp_look_pitch(f32::NAN).to_bits(),
            min_f32(70.0, f32::NAN).to_bits()
        );
    }

    #[test]
    fn the_update_rests_once_the_first_person_is_over() {
        let mut probe = ModeProbe::new();
        probe.set("first_person_mode", 1);
        probe.set("resting_state", 0x40);
        drone_look_update(&mut probe, SLOT);
        assert_eq!(
            probe.log,
            [
                "first_person_mode",
                "first_person_by_interrupt",
                "resting_state",
                "set_state(PlayerStateId(64),)"
            ]
        );
    }

    #[test]
    fn the_update_changes_nothing_while_the_first_person_is_active_or_asked_for() {
        let mut probe = ModeProbe::new();
        probe.set("first_person_mode", 3);
        probe.set("resting_state", 0x40);
        drone_look_update(&mut probe, SLOT);
        assert_eq!(
            probe.log,
            ["first_person_mode", "set_state(PlayerStateId(0),)"]
        );
        let mut probe = ModeProbe::new();
        probe.set("first_person_mode", 2);
        probe.set("first_person_by_interrupt", 1);
        probe.set("resting_state", 0x40);
        drone_look_update(&mut probe, SLOT);
        assert_eq!(
            probe.log,
            [
                "first_person_mode",
                "first_person_by_interrupt",
                "set_state(PlayerStateId(0),)"
            ]
        );
    }

    #[test]
    fn the_hooks_are_four_functions_of_their_own() {
        let hooks: [StateHook<ModeProbe>; 3] = [
            drone_look_exit::<ModeProbe>,
            drone_look_enter::<ModeProbe>,
            drone_look_update::<ModeProbe>,
        ];
        for (i, a) in hooks.iter().enumerate() {
            for (j, b) in hooks.iter().enumerate() {
                assert_eq!(std::ptr::fn_addr_eq(*a, *b), i == j);
            }
        }
    }
}
