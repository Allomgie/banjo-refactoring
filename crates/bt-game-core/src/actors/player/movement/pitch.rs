//! The pitch (`Pitch`).
//!
//! Declared by wave 4c's step K0-D; the plan `4c/g4/movement_pose.md` fills it in step by step.
//! Step K0-b (core, level 0) ported the accessors and the rate setter (`func_8009BF5C`, `func_8009BFBC`,
//! `func_8009BFCC`, `func_8009BFD8`, `func_8009BFE4`). Wave 4c's rest ports the follow
//! (`func_8009BE28`, `func_8009BF34`), the reset and the rate reset (`func_8009BF04`, `func_8009C000`)
//! and the setter `func_8009BF8C`; the alignment to the floor (`func_8009D2F0`, `func_8009D3A8`) is a
//! player method below. The follows take the frame's time step as an argument.

use crate::actors::player::Player;
use crate::world::spatial::SurfaceFlags;
use bt_core::math::angle::slope_pitch_and_roll;
use bt_core::math::scalar::{clamp_f32, smaller_magnitude};
use bt_core::math::trig::{normalize_degrees, normalize_degrees_signed};
use bt_core::math::vec3::Vec3;
use bt_render::animation::AnimationEvaluator;

/// The default limit (degrees per second) and rate of the follow.
const DEFAULT_LIMIT: f32 = 500.0;
const DEFAULT_RATE: f32 = 0.8;
/// The follow's speed never drops below this magnitude (degrees per second) while it moves.
const MINIMUM_SPEED: f32 = 3.0;
/// The floor's flag that keeps the pitch and the roll as they are.
const FLOOR_KEEPS_ANGLES: SurfaceFlags = SurfaceFlags(0x2);
/// The scale of the full alignment.
const FULL_ALIGNMENT: f32 = 1.0;
const HALF_TURN: f32 = 180.0;

/// T3. +0xDC.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Pitch {
    pub angle: f32,
    pub ideal: f32,
    pub limit: f32,
    pub rate: f32,
}

impl Pitch {
    /// The pitch, in degrees.
    #[doc(alias = "func_8009BFCC")]
    #[doc(alias = "func_800F5AE0")]
    pub fn get(&self) -> f32 {
        self.angle
    }

    /// The pitch the block follows.
    #[doc(alias = "func_8009BFD8")]
    pub fn ideal(&self) -> f32 {
        self.ideal
    }

    /// Sets the pitch the block follows, normalised into degrees (`func_800136E4`).
    #[doc(alias = "func_8009BF5C")]
    pub fn set_ideal(&mut self, angle: f32) {
        self.ideal = normalize_degrees(angle);
    }

    /// Makes the pitch the ideal at once.
    #[doc(alias = "func_8009BFBC")]
    pub fn apply_ideal(&mut self) {
        self.angle = self.ideal;
    }

    /// The follow's limit (degrees per second) and rate.
    #[doc(alias = "func_8009BFE4")]
    pub fn set_rate(&mut self, limit: f32, rate: f32) {
        self.limit = limit;
        self.rate = rate;
    }

    /// Sets the pitch, normalised into degrees (`func_8009BF8C`; no caller in the game).
    #[doc(alias = "func_8009BF8C")]
    pub fn set(&mut self, angle: f32) {
        self.angle = normalize_degrees(angle);
    }

    /// Resets the block (`func_8009BF04`): the pitch and its ideal are 0, the follow has its default
    /// limit and rate.
    #[doc(alias = "func_8009BF04")]
    pub fn reset(&mut self) {
        self.angle = 0.0;
        self.ideal = 0.0;
        self.reset_rate();
    }

    /// Gives the follow its default limit and rate (`func_8009C000`).
    #[doc(alias = "func_8009C000")]
    pub fn reset_rate(&mut self) {
        self.set_rate(DEFAULT_LIMIT, DEFAULT_RATE);
    }

    /// One step with the block's own limit and rate (`func_8009BF34`); `delta` is the frame's time step.
    #[doc(alias = "func_8009BF34")]
    pub fn update(&mut self, delta: f32) {
        self.follow(self.limit, self.rate, delta);
    }

    /// Turns towards the ideal at a speed that is the difference times `rate`, kept between 3 and
    /// `limit` degrees per second, no farther than the difference (`func_8009BE28`).
    ///
    /// # Panics
    ///
    /// As [`normalize_degrees_signed`] and [`normalize_degrees`] for an angle too large to truncate.
    #[doc(alias = "func_8009BE28")]
    fn follow(&mut self, limit: f32, rate: f32, delta: f32) {
        let difference = normalize_degrees_signed(self.ideal - self.angle);
        let mut speed = difference * rate;
        if speed != 0.0 {
            speed = if speed < 0.0 {
                clamp_f32(speed, -limit, -MINIMUM_SPEED)
            } else {
                clamp_f32(speed, MINIMUM_SPEED, limit)
            };
        }
        self.angle += smaller_magnitude(speed * delta, difference);
        self.angle = normalize_degrees(self.angle);
    }
}

impl<W: AnimationEvaluator> Player<W> {
    /// Sets the ideal pitch and roll from the floor's slope, seen from the player's facing (turned half
    /// a turn when `reversed`), the tilt scaled by `scale` (`func_8009D2F0`). Nothing changes when the
    /// floor's flag 2 is set. `reversed` is only tested against 0.
    #[doc(alias = "func_8009D2F0")]
    pub fn align_to_floor_scaled(&mut self, reversed: bool, scale: f32) {
        if self.collision.floor_flags().0 & FLOOR_KEEPS_ANGLES.0 != 0 {
            return;
        }
        let normal = self.collision.floor_normal();
        let facing = if reversed {
            normalize_degrees(self.yaw.get() + HALF_TURN)
        } else {
            self.yaw.get()
        };
        let mut angles = Vec3::ZERO;
        // The answer (whether the normal has a direction) is not used: the angles are 0 without one.
        slope_pitch_and_roll(&mut angles, &normal, facing, scale);
        self.pitch.set_ideal(angles.x);
        self.roll.set_ideal(angles.z);
    }

    /// The full alignment to the floor (`func_8009D3A8`).
    #[doc(alias = "func_8009D3A8")]
    pub fn align_to_floor(&mut self, reversed: bool) {
        self.align_to_floor_scaled(reversed, FULL_ALIGNMENT);
    }
}
