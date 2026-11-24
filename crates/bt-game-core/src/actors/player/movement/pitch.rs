//! The pitch (`Pitch`).
//!
//! Declared by wave 4c's step K0-D; the plan `4c/g4/movement_pose.md` fills it in step by step.
//! Step K0-b (core, level 0) ported the accessors and the rate setter (`func_8009BF5C`, `func_8009BFBC`,
//! `func_8009BFCC`, `func_8009BFD8`, `func_8009BFE4`); the rest is the plan's rest.

use bt_core::math::trig::normalize_degrees;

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
}
