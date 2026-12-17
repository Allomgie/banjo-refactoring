//! `actors::player::states::drone::fall_die` (TU `bs/drone/falldie.c`): the drone's mode "fall to
//! death" (the plan `plans/4d/s1/drone.md`, C7).
//!
//! The player fell out of the world: its fall animation plays, the camera is fixed on it and the
//! world's bounds are no longer checked; when the death's music has ended the death is triggered.
//!
//! Equivalence decisions:
//! - The stage is word 0 of the player's scratch ([`FallStage`]); the update's `switch` has the
//!   stages 1 and 2 only, so any other word does nothing (O2).
//! - [`set_fall_stage`] triggers the death *before* it stores the stage 2, as the original.
//! - The animation's range is the profile's two floats: equal ends play once from the start,
//!   others loop the subrange; each is one service (the controller's calls in the original's
//!   order).
//! - `bsdronefalldie_entrypoint_2` swallows the interrupt 0x91 and gives every other code the
//!   deferring answer.

use super::{DroneModeBounds, drone_answer_interrupt_later};
use crate::actors::player::collision::CollisionMode;
use crate::actors::player::state_machine::form_data::death_track;
use crate::actors::player::{
    InterruptId, PlayerAnimUpdateMode, PlayerPhysicsMode, PlayerSlot, TurnMode, YawUpdateMode,
};

/// The scratch word of the stage.
const STAGE_WORD: usize = 0;
/// The interrupt that is swallowed.
const CODE_91: InterruptId = InterruptId(0x91);
/// The collision mode the exit gives back and the one the fall runs in.
const NORMAL_COLLISION: CollisionMode = CollisionMode(1);
const FALL_COLLISION: CollisionMode = CollisionMode(6);
/// The camera's mode of the fall.
const FALL_CAMERA: i32 = 5;

/// T12. The stage of the fall to death (word 0 of the scratch) \[O2: the update's `switch` tests 1
/// and 2 only\].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FallStage(pub i32);

impl FallStage {
    /// Nothing runs yet.
    pub const START: Self = Self(0);
    /// The player falls; the death's music is asked for.
    pub const FALLING: Self = Self(1);
    /// The death was triggered.
    pub const DEAD: Self = Self(2);
}

/// The stage the scratch holds.
fn fall_stage<W: DroneModeBounds>(world: &W, player: PlayerSlot) -> FallStage {
    FallStage(world.player(player).drone_scratch.word(STAGE_WORD) as i32)
}

/// Stores a stage in the scratch.
fn store_fall_stage<W: DroneModeBounds>(world: &mut W, player: PlayerSlot, stage: FallStage) {
    world
        .player_mut(player)
        .drone_scratch
        .set_word(STAGE_WORD, stage.0 as u32);
}

/// Sets the stage; the stage 2 triggers the death first (`func_80800000_bsdronefalldie`).
#[doc(alias = "func_80800000_bsdronefalldie")]
pub fn set_fall_stage<W: DroneModeBounds>(world: &mut W, player: PlayerSlot, stage: FallStage) {
    if stage == FallStage::DEAD {
        world.trigger_death(player);
    }
    store_fall_stage(world, player, stage);
}

/// The exit hook: the collision and the shadow are given back (`bsdronefalldie_entrypoint_0`).
#[doc(alias = "bsdronefalldie_entrypoint_0")]
pub fn drone_fall_die_exit<W: DroneModeBounds>(world: &mut W, player: PlayerSlot) {
    world.set_collision_mode(player, NORMAL_COLLISION);
    world.set_shadow_enabled(player, 1);
}

/// Plays the fall animation of the form's profile: once from the start when the range is empty,
/// else looping over the range.
fn play_fall<W: DroneModeBounds>(world: &mut W, player: PlayerSlot) {
    let profile = world.fall_die_profile(player);
    let [duration, range_start, range_end] = profile.values;
    let animation = i32::from(profile.animation);
    if range_start == range_end {
        world.play_range_once(player, animation, duration, range_start, range_end);
    } else {
        world.play_range_loop(player, animation, duration, range_start, range_end);
    }
}

/// The enter hook: the death is announced, the fall plays, the camera and the bounds are set and
/// the stage falling starts (`bsdronefalldie_entrypoint_1`).
#[doc(alias = "bsdronefalldie_entrypoint_1")]
pub fn drone_fall_die_enter<W: DroneModeBounds>(world: &mut W, player: PlayerSlot) {
    world.announce_death(player);
    play_fall(world, player);
    world.set_modes(
        player,
        PlayerAnimUpdateMode(1),
        YawUpdateMode(1),
        TurnMode(3),
        PlayerPhysicsMode(2),
    );
    world.set_collision_mode(player, FALL_COLLISION);
    world.play_death_music(player);
    world.set_state_camera(player, FALL_CAMERA);
    world.set_bounds_check(player, 0);
    world.set_shadow_enabled(player, 0);
    store_fall_stage(world, player, FallStage::START);
    set_fall_stage(world, player, FallStage::FALLING);
}

/// The interrupt hook: 0x91 is swallowed, everything else waits (`bsdronefalldie_entrypoint_2`).
#[doc(alias = "bsdronefalldie_entrypoint_2")]
pub fn drone_fall_die_interrupt<W: DroneModeBounds>(world: &mut W, player: PlayerSlot) {
    if world.interrupt_code(player) != CODE_91 {
        drone_answer_interrupt_later(world, player);
    }
}

/// The update hook: while the stage is falling the death's music is waited for; once it has
/// ended the stage is dead (`bsdronefalldie_entrypoint_3`).
#[doc(alias = "bsdronefalldie_entrypoint_3")]
pub fn drone_fall_die_update<W: DroneModeBounds>(world: &mut W, player: PlayerSlot) {
    if fall_stage(world, player) == FallStage::FALLING && !world.track_is_playing(death_track()) {
        set_fall_stage(world, player, FallStage::DEAD);
    }
}

#[cfg(test)]
mod tests {
    use super::super::mode_probe::{ModeProbe, SLOT};
    use super::*;

    fn stage(probe: &mut ModeProbe) -> u32 {
        probe.me().drone_scratch.word(0)
    }

    #[test]
    fn the_stage_two_triggers_the_death_before_it_stores() {
        let mut probe = ModeProbe::new();
        set_fall_stage(&mut probe, SLOT, FallStage::DEAD);
        assert_eq!(probe.log, ["trigger_death"]);
        assert_eq!(stage(&mut probe), 2);
    }

    #[test]
    fn the_other_stages_are_only_stored() {
        for value in [0, 1, 3, -1] {
            let mut probe = ModeProbe::new();
            set_fall_stage(&mut probe, SLOT, FallStage(value));
            assert!(probe.log.is_empty());
            assert_eq!(stage(&mut probe), value as u32);
        }
    }

    #[test]
    fn the_exit_gives_collision_and_shadow_back() {
        let mut probe = ModeProbe::new();
        drone_fall_die_exit(&mut probe, SLOT);
        assert_eq!(
            probe.log,
            [
                "set_collision_mode(CollisionMode(1),)",
                "set_shadow_enabled(1,)"
            ]
        );
    }

    #[test]
    fn the_enter_announces_sets_the_modes_and_starts_the_falling_stage() {
        let mut probe = ModeProbe::new();
        probe.set("animation", 12);
        probe.set_float("duration", 2.0);
        probe.set_float("range_start", 0.25);
        probe.set_float("range_end", 0.75);
        drone_fall_die_enter(&mut probe, SLOT);
        assert_eq!(
            probe.log,
            [
                "announce_death",
                "fall_die_profile",
                "play_range_loop(12, 2.0, 0.25, 0.75)",
                "set_modes(PlayerAnimUpdateMode(1), YawUpdateMode(1), TurnMode(3), PlayerPhysicsMode(2))",
                "set_collision_mode(CollisionMode(6),)",
                "play_death_music",
                "set_state_camera(5,)",
                "set_bounds_check(0,)",
                "set_shadow_enabled(0,)"
            ]
        );
        assert_eq!(stage(&mut probe), 1);
    }

    #[test]
    fn an_empty_range_plays_the_animation_once_from_the_start() {
        let mut probe = ModeProbe::new();
        probe.set("animation", 12);
        probe.set_float("duration", 2.0);
        probe.set_float("range_start", 0.5);
        probe.set_float("range_end", 0.5);
        drone_fall_die_enter(&mut probe, SLOT);
        assert_eq!(
            probe.calls("play_range"),
            ["play_range_once(12, 2.0, 0.5, 0.5)"]
        );
    }

    #[test]
    fn a_range_loops_the_subrange() {
        let mut probe = ModeProbe::new();
        probe.set("animation", 12);
        probe.set_float("duration", 2.0);
        probe.set_float("range_start", 0.25);
        probe.set_float("range_end", 0.75);
        drone_fall_die_enter(&mut probe, SLOT);
        assert_eq!(
            probe.calls("play_range"),
            ["play_range_loop(12, 2.0, 0.25, 0.75)"]
        );
    }

    #[test]
    fn only_the_code_91_is_swallowed() {
        for code in 0..=0xFF {
            let mut probe = ModeProbe::new();
            probe.set("interrupt_code", code);
            drone_fall_die_interrupt(&mut probe, SLOT);
            if code == 0x91 {
                assert_eq!(probe.log, ["interrupt_code"]);
            } else {
                assert_eq!(probe.log, ["interrupt_code", "answer_interrupt_later"]);
            }
        }
    }

    #[test]
    fn the_update_waits_for_the_track_while_falling() {
        let mut probe = ModeProbe::new();
        probe.me().drone_scratch.set_word(0, 1);
        probe.set("track_is_playing", 1);
        drone_fall_die_update(&mut probe, SLOT);
        assert_eq!(probe.log, [format!("track_is_playing({},)", death_track())]);
        assert_eq!(stage(&mut probe), 1);
    }

    #[test]
    fn the_update_triggers_the_death_when_the_track_has_ended() {
        let mut probe = ModeProbe::new();
        probe.me().drone_scratch.set_word(0, 1);
        drone_fall_die_update(&mut probe, SLOT);
        assert_eq!(
            probe.log,
            [
                format!("track_is_playing({},)", death_track()),
                "trigger_death".to_string()
            ]
        );
        assert_eq!(stage(&mut probe), 2);
    }

    #[test]
    fn every_other_stage_does_nothing() {
        for value in [0, 2, 3, 0xFFFF_FFFF] {
            let mut probe = ModeProbe::new();
            probe.me().drone_scratch.set_word(0, value);
            drone_fall_die_update(&mut probe, SLOT);
            assert!(probe.log.is_empty());
            assert_eq!(stage(&mut probe), value);
        }
    }
}
