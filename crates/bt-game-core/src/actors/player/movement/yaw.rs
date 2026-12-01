//! The yaw (`Yaw`).
//!
//! Declared by wave 4c's step K0-D; the plan `4c/g4/movement_pose.md` fills it in step by step.
//! Step K0-b (core, level 0) ported the accessors and the three setters (`yaw_get`, `yaw_getIdeal`, `yaw_set`,
//! `yaw_setIdeal`, `yaw_applyIdeal`, `yaw_setUpdateType`, `yaw_setVelocityBounded`). Wave 4c's rest
//! ports the two follows (`__yaw_update_limited`, `__yaw_update_limitless`), the reset (`yaw_init`),
//! the update by mode (`yaw_update`), the unbounded speed (`yaw_setVelocityUnbounded`) and the timed
//! turn (`yaw_rotateTimed`). Every follow takes the frame's time step as an argument: the original
//! reads it from the engine (`func_800D8FF8`), the caller passes `world.frame_time().delta()`.

use crate::actors::player::YawUpdateMode;
use bt_core::math::scalar::{abs_f32, clamp_f32, smaller_magnitude};
use bt_core::math::trig::{normalize_degrees, normalize_degrees_signed};

/// The yaw's default limit (degrees per second) and rate, and the unbounded speed, after a reset.
const DEFAULT_LIMIT: f32 = 700.0;
const DEFAULT_RATE: f32 = 7.5;
const DEFAULT_UNBOUNDED_SPEED: f32 = 360.0;
/// The limited follow's speed never drops below this magnitude (degrees per second) while it moves.
const MINIMUM_SPEED: f32 = 3.0;
const HALF_TURN: f32 = 180.0;
const FULL_TURN: f32 = 360.0;

impl YawUpdateMode {
    /// No update.
    pub const NONE: Self = Self(0);
    /// The limited follow with the fixed limit and rate.
    pub const DEFAULT: Self = Self(1);
    /// The follow at a constant speed.
    pub const UNBOUNDED: Self = Self(2);
    /// The limited follow with the block's limit and rate.
    pub const BOUNDED: Self = Self(3);
}

// ---- movement_pose
/// T1. +0xF8 (`BaYaw`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Yaw {
    pub angle: f32,
    pub ideal: f32,
    pub last_speed: f32,
    pub mode: YawUpdateMode,
    pub unbounded_speed: f32,
    pub bounded_limit: f32,
    pub bounded_rate: f32,
}

impl Yaw {
    /// The facing, in degrees.
    #[doc(alias = "yaw_get")]
    #[doc(alias = "func_800F5F24")]
    pub fn get(&self) -> f32 {
        self.angle
    }

    /// The facing the yaw follows.
    #[doc(alias = "yaw_getIdeal")]
    #[doc(alias = "func_800F5F50")]
    pub fn ideal(&self) -> f32 {
        self.ideal
    }

    /// Sets the facing, normalised into degrees (the original's `func_800136E4`).
    #[doc(alias = "yaw_set")]
    pub fn set(&mut self, angle: f32) {
        self.angle = normalize_degrees(angle);
    }

    /// Sets the facing the yaw follows, normalised.
    #[doc(alias = "yaw_setIdeal")]
    pub fn set_ideal(&mut self, angle: f32) {
        self.ideal = normalize_degrees(angle);
    }

    /// Makes the facing the ideal at once (no normalising: the ideal is one already).
    #[doc(alias = "yaw_applyIdeal")]
    pub fn apply_ideal(&mut self) {
        self.angle = self.ideal;
    }

    /// Chooses how the yaw follows its ideal (any value is stored; one the update does not know does nothing).
    #[doc(alias = "yaw_setUpdateType")]
    pub fn set_update_mode(&mut self, mode: YawUpdateMode) {
        self.mode = mode;
    }

    /// The limit (degrees per second) and the rate (the share of the difference per second) of the
    /// bounded follow.
    #[doc(alias = "yaw_setVelocityBounded")]
    pub fn set_bounded_speed(&mut self, limit: f32, rate: f32) {
        self.bounded_limit = limit;
        self.bounded_rate = rate;
    }

    /// Resets the block (`yaw_init`): the facing and the ideal are 0, the limited follow gets its
    /// default limit and rate, the unbounded one its default speed, and the mode is the default one.
    #[doc(alias = "yaw_init")]
    pub fn reset(&mut self) {
        self.angle = 0.0;
        self.ideal = 0.0;
        self.set_bounded_speed(DEFAULT_LIMIT, DEFAULT_RATE);
        self.set_unbounded_speed(DEFAULT_UNBOUNDED_SPEED);
        // The original stores mode 0 first and the default mode right after: not observable.
        self.set_update_mode(YawUpdateMode::DEFAULT);
    }

    /// The speed (degrees per second) of the follow at a constant speed.
    #[doc(alias = "yaw_setVelocityUnbounded")]
    pub fn set_unbounded_speed(&mut self, speed: f32) {
        self.unbounded_speed = speed;
    }

    /// Follows the ideal as the mode says (`yaw_update`); `delta` is the frame's time step.
    #[doc(alias = "yaw_update")]
    pub fn update(&mut self, delta: f32) {
        match self.mode {
            YawUpdateMode::DEFAULT => self.follow_limited(DEFAULT_LIMIT, DEFAULT_RATE, delta),
            YawUpdateMode::UNBOUNDED => self.follow_unbounded(self.unbounded_speed, delta),
            YawUpdateMode::BOUNDED => {
                self.follow_limited(self.bounded_limit, self.bounded_rate, delta);
            }
            // `NONE` and every value the original's switch has no case for: nothing happens.
            _ => {}
        }
    }

    /// Turns towards the ideal by the shortest arc at a speed that is the difference times `rate`,
    /// kept between 3 and `limit` degrees per second (`__yaw_update_limited`); the speed is kept in
    /// `last_speed`, the step is no farther than the difference.
    ///
    /// # Panics
    ///
    /// As [`normalize_degrees_signed`] and [`normalize_degrees`] for an angle too large to truncate.
    #[doc(alias = "__yaw_update_limited")]
    fn follow_limited(&mut self, limit: f32, rate: f32, delta: f32) {
        let difference = normalize_degrees_signed(self.ideal - self.angle);
        let mut speed = difference * rate;
        if speed != 0.0 {
            speed = if speed < 0.0 {
                clamp_f32(speed, -limit, -MINIMUM_SPEED)
            } else {
                clamp_f32(speed, MINIMUM_SPEED, limit)
            };
        }
        self.last_speed = speed;
        self.angle += smaller_magnitude(speed * delta, difference);
        self.angle = normalize_degrees(self.angle);
    }

    /// Turns towards the ideal at a constant `speed` (degrees per second) along the shortest arc
    /// (`__yaw_update_limitless`). The difference and the angle are wrapped by one turn only, not
    /// normalised.
    #[doc(alias = "__yaw_update_limitless")]
    fn follow_unbounded(&mut self, speed: f32, delta: f32) {
        let speed = speed * delta;
        let mut difference = self.ideal - self.angle;
        if abs_f32(difference) > HALF_TURN {
            difference += if difference < 0.0 {
                FULL_TURN
            } else {
                -FULL_TURN
            };
        }
        let step = if abs_f32(difference) > HALF_TURN {
            speed
        } else if difference < 0.0 {
            -speed
        } else {
            speed
        };
        if abs_f32(step) <= abs_f32(difference) {
            self.angle += step;
        } else {
            self.angle = self.ideal;
        }
        if self.angle < FULL_TURN {
            if self.angle < 0.0 {
                self.angle += FULL_TURN;
            }
        } else {
            self.angle -= FULL_TURN;
        }
    }

    /// Sets the unbounded speed so that the turn to the ideal takes `time` seconds
    /// (`yaw_rotateTimed`).
    ///
    /// A `time` of 0 with the facing at the ideal divides 0 by 0, which stops the console; here the
    /// speed is NaN (category A).
    #[doc(alias = "yaw_rotateTimed")]
    pub fn turn_within(&mut self, time: f32) {
        let mut difference = self.ideal - self.angle;
        if HALF_TURN < abs_f32(difference) {
            difference += if difference < 0.0 {
                FULL_TURN
            } else {
                -FULL_TURN
            };
        }
        self.unbounded_speed = abs_f32(difference / time);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_reset_gives_the_defaults_and_the_default_mode() {
        let mut yaw = Yaw {
            angle: 90.0,
            ideal: 45.0,
            mode: YawUpdateMode(7),
            ..Yaw::default()
        };
        yaw.reset();
        assert_eq!((yaw.angle, yaw.ideal), (0.0, 0.0));
        assert_eq!((yaw.bounded_limit, yaw.bounded_rate), (700.0, 7.5));
        assert_eq!(yaw.unbounded_speed, 360.0);
        assert_eq!(yaw.mode, YawUpdateMode::DEFAULT);
    }

    #[test]
    fn a_mode_without_a_case_does_not_move_the_yaw() {
        for mode in [YawUpdateMode::NONE, YawUpdateMode(4), YawUpdateMode(-1)] {
            let mut yaw = Yaw {
                ideal: 90.0,
                mode,
                ..Yaw::default()
            };
            yaw.update(1.0 / 60.0);
            assert_eq!(yaw.angle, 0.0);
        }
    }

    #[test]
    fn the_unbounded_follow_arrives_at_the_ideal() {
        let mut yaw = Yaw {
            ideal: 10.0,
            mode: YawUpdateMode::UNBOUNDED,
            unbounded_speed: 360.0,
            ..Yaw::default()
        };
        yaw.update(1.0);
        assert_eq!(yaw.angle, 10.0);
    }
}
