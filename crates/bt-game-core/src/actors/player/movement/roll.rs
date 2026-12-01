//! The roll (`Roll`).
//!
//! Declared by wave 4c's step K0-D; the plan `4c/g4/movement_pose.md` fills it in step by step.
//! Step K0-b (core, level 0) ported the four accessors (`baroll_get`, `baroll_getIdeal`, `baroll_setIdeal`,
//! `baroll_applyIdeal`). Wave 4c's rest ports the follow (`__baroll_update`, `baroll_update`), the
//! reset and the rate setters (`baroll_reset`, `baroll_setAngularVelocity`,
//! `baroll_resetAngularVelocity`) and the setter `baroll_set`. The follows take the frame's time step
//! as an argument (the original reads it from the engine, `func_800D8FF8`).

use bt_core::math::scalar::{abs_f32, clamp_f32};
use bt_core::math::trig::normalize_degrees;

/// The default limit (degrees per second) and rate of the follow.
const DEFAULT_LIMIT: f32 = 700.0;
const DEFAULT_RATE: f32 = 7.5;
/// The follow's step is at least this many degrees.
const MINIMUM_STEP: f32 = 0.1;
const HALF_TURN: f32 = 180.0;
const FULL_TURN: f32 = 360.0;

/// T2. +0xF4 (`BaRoll`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Roll {
    pub angle: f32,
    pub ideal: f32,
    pub limit: f32,
    pub rate: f32,
}

impl Roll {
    /// The roll, in degrees.
    #[doc(alias = "baroll_get")]
    pub fn get(&self) -> f32 {
        self.angle
    }

    /// The roll the block follows.
    #[doc(alias = "baroll_getIdeal")]
    pub fn ideal(&self) -> f32 {
        self.ideal
    }

    /// Sets the roll the block follows, normalised into degrees (`func_800136E4`).
    #[doc(alias = "baroll_setIdeal")]
    pub fn set_ideal(&mut self, angle: f32) {
        self.ideal = normalize_degrees(angle);
    }

    /// Makes the roll the ideal at once.
    #[doc(alias = "baroll_applyIdeal")]
    pub fn apply_ideal(&mut self) {
        self.angle = self.ideal;
    }

    /// Sets the roll, normalised into degrees (`baroll_set`; no caller in the game).
    #[doc(alias = "baroll_set")]
    pub fn set(&mut self, angle: f32) {
        self.angle = normalize_degrees(angle);
    }

    /// Resets the block (`baroll_reset`): the roll and its ideal are 0, the follow has its default
    /// limit and rate.
    #[doc(alias = "baroll_reset")]
    pub fn reset(&mut self) {
        self.angle = 0.0;
        self.ideal = 0.0;
        self.reset_rate();
    }

    /// The follow's limit (degrees per second) and rate (`baroll_setAngularVelocity`).
    #[doc(alias = "baroll_setAngularVelocity")]
    pub fn set_rate(&mut self, limit: f32, rate: f32) {
        self.limit = limit;
        self.rate = rate;
    }

    /// Gives the follow its default limit and rate (`baroll_resetAngularVelocity`).
    #[doc(alias = "baroll_resetAngularVelocity")]
    pub fn reset_rate(&mut self) {
        self.set_rate(DEFAULT_LIMIT, DEFAULT_RATE);
    }

    /// One step with the block's own limit and rate (`baroll_update`); `delta` is the frame's time step.
    #[doc(alias = "baroll_update")]
    pub fn update(&mut self, delta: f32) {
        self.follow(self.limit, self.rate, delta);
    }

    /// Turns towards the ideal along the shortest arc: the step is the difference times `rate` times
    /// `delta`, at least 0.1 degrees and at most `limit` times `delta`, and no farther than the
    /// difference, else the roll becomes the ideal (`__baroll_update`). The angle is wrapped by one
    /// turn only, not normalised.
    #[doc(alias = "__baroll_update")]
    fn follow(&mut self, limit: f32, rate: f32, delta: f32) {
        let largest_step = limit * delta;
        let mut difference = self.ideal - self.angle;
        if HALF_TURN < abs_f32(difference) {
            difference += if difference < 0.0 {
                FULL_TURN
            } else {
                -FULL_TURN
            };
        }
        let step = difference * rate * delta;
        let step = if step < 0.0 {
            clamp_f32(step, -largest_step, -MINIMUM_STEP)
        } else {
            clamp_f32(step, MINIMUM_STEP, largest_step)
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
}
