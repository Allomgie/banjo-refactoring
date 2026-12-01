//! The turn control (`TurnControl`).
//!
//! Declared by wave 4c's step K0-D; the plan `4c/g4/movement_pose.md` fills it in step by step.
//! Step K0-b (core, level 0) ported the turn mode setter (`func_8009D2D8`). Wave 4c's rest ports the
//! threshold setter and the mode getter (`func_8009CFD8`, `func_8009D2E4`), the reset
//! (`func_8009CF98`), the steering by the stick's X axis (`func_8009CFE8`) and the update by mode
//! (`func_8009D088`). The update takes the frame's time step as an argument (the yaw's follow reads
//! it from the engine in the original); a concrete world passes `world.frame_time().delta()`.

use crate::actors::player::input::PlayerInputWorld;
use crate::actors::player::{Player, PlayerSlot, PlayersState, TurnMode};
use bt_core::math::angle::signed_angle_difference;
use bt_core::math::scalar::{abs_f32, remap_clamped_mirrored};
use bt_render::animation::AnimationEvaluator;

/// The stick's X axis below this magnitude does not steer.
const STEER_DEAD_ZONE: f32 = 0.03;
/// The steering adds 1 to 6 degrees per frame to the ideal yaw, by the stick's X axis.
const STEER_MINIMUM: f32 = 1.0;
const STEER_MAXIMUM: f32 = 6.0;
const HALF_TURN: f32 = 180.0;

impl TurnMode {
    /// The turn control does nothing, not even the yaw's update.
    pub const OFF: Self = Self(0);
    /// The ideal yaw is the stick's angle while the stick is pushed.
    pub const FACE_STICK: Self = Self(1);
    /// The same as [`TurnMode::OFF`].
    pub const STILL: Self = Self(2);
    /// Only the yaw follows its ideal.
    pub const FOLLOW: Self = Self(3);
    /// The ideal yaw is the stick's angle, and the yaw snaps to it, while the stick is pushed.
    pub const SNAP_TO_STICK: Self = Self(4);
    /// The ideal yaw is the stick's angle turned half a turn while the stick is pushed.
    pub const FACE_AWAY_FROM_STICK: Self = Self(5);
    /// The stick's X axis steers the ideal yaw.
    pub const STEER: Self = Self(6);
    /// The ideal yaw is the stick's angle while the stick is pushed and the angle is at least the
    /// threshold away from the ideal.
    pub const FACE_STICK_PAST_THRESHOLD: Self = Self(7);
    /// The ideal yaw is the stick's angle while the stick is pushed, else the yaw itself.
    pub const FACE_STICK_OR_HOLD: Self = Self(8);
    /// The same as [`TurnMode::FOLLOW`].
    pub const FOLLOW_ALSO: Self = Self(9);
}

/// T4. +0xFC.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct TurnControl {
    pub mode: TurnMode,
    pub threshold: f32,
}

impl TurnControl {
    /// Chooses how the stick turns the player (any value is stored; the update does nothing for one it
    /// does not know).
    #[doc(alias = "func_8009D2D8")]
    pub fn set_mode(&mut self, mode: TurnMode) {
        self.mode = mode;
    }

    /// How the stick turns the player.
    #[doc(alias = "func_8009D2E4")]
    pub fn mode(&self) -> TurnMode {
        self.mode
    }

    /// The angle (degrees) the ideal yaw must be away from the stick's angle for the mode
    /// [`TurnMode::FACE_STICK_PAST_THRESHOLD`] to follow the stick.
    #[doc(alias = "func_8009CFD8")]
    pub fn set_threshold(&mut self, degrees: f32) {
        self.threshold = degrees;
    }
}

impl<W: AnimationEvaluator> Player<W> {
    /// Resets the yaw, then the turn control: no threshold, and the mode [`TurnMode::FACE_STICK`]
    /// (`func_8009CF98`; the original stores the mode 0 first: not observable).
    #[doc(alias = "func_8009CF98")]
    pub fn reset_turning(&mut self) {
        self.yaw.reset();
        self.turn_control.set_threshold(0.0);
        self.turn_control.set_mode(TurnMode::FACE_STICK);
    }

    /// Turns the ideal yaw by the stick's X axis: from 1 to 6 degrees to the right or left, nothing
    /// within the dead zone (`func_8009CFE8`).
    #[doc(alias = "func_8009CFE8")]
    pub fn steer_ideal_by_stick(&mut self) {
        let x = self.stick.x();
        let turn = if STEER_DEAD_ZONE < abs_f32(x) {
            remap_clamped_mirrored(x, 0.0, 1.0, STEER_MINIMUM, STEER_MAXIMUM)
        } else {
            0.0
        };
        self.yaw.set_ideal(self.yaw.ideal() + turn);
    }
}

/// Whether the player's stick is pushed.
fn stick_pushed<W: PlayersState>(world: &W, player: PlayerSlot) -> bool {
    world.player(player).stick.distance() != 0.0
}

/// The player's yaw follows the stick as the turn control's mode says (`func_8009D088`); `delta` is the
/// frame's time step. A mode of 0 or 2, and any value without a case, does nothing at all.
#[doc(alias = "func_8009D088")]
pub fn update_turning<W: PlayersState + PlayerInputWorld>(
    world: &mut W,
    player: PlayerSlot,
    delta: f32,
) {
    let mode = world.player(player).turn_control.mode;
    match mode {
        TurnMode::FACE_STICK => {
            if stick_pushed(world, player) {
                let angle = world.stick_angle_in_view(player);
                world.player_mut(player).yaw.set_ideal(angle);
            }
        }
        TurnMode::FACE_AWAY_FROM_STICK => {
            if stick_pushed(world, player) {
                let angle = world.stick_angle_in_view(player);
                world.player_mut(player).yaw.set_ideal(angle + HALF_TURN);
            }
        }
        TurnMode::FOLLOW | TurnMode::FOLLOW_ALSO => {}
        TurnMode::STEER => world.player_mut(player).steer_ideal_by_stick(),
        TurnMode::SNAP_TO_STICK => {
            if stick_pushed(world, player) {
                let angle = world.stick_angle_in_view(player);
                let yaw = &mut world.player_mut(player).yaw;
                yaw.set_ideal(angle);
                yaw.set(yaw.ideal());
            }
        }
        TurnMode::FACE_STICK_PAST_THRESHOLD => {
            if stick_pushed(world, player) {
                let angle = world.stick_angle_in_view(player);
                let block = world.player(player);
                let away = abs_f32(signed_angle_difference(block.yaw.ideal(), angle));
                if block.turn_control.threshold <= away {
                    let angle = world.stick_angle_in_view(player);
                    world.player_mut(player).yaw.set_ideal(angle);
                }
            }
        }
        TurnMode::FACE_STICK_OR_HOLD => {
            if stick_pushed(world, player) {
                let angle = world.stick_angle_in_view(player);
                world.player_mut(player).yaw.set_ideal(angle);
            } else {
                let yaw = &mut world.player_mut(player).yaw;
                yaw.set_ideal(yaw.get());
            }
        }
        // OFF, STILL and every other value: the original's switch has no case for them (and no
        // default), so not even the yaw's update runs.
        _ => return,
    }
    world.player_mut(player).yaw.update(delta);
}
