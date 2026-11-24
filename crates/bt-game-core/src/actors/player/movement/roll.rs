//! The roll (`Roll`).
//!
//! Declared by wave 4c's step K0-D; the plan `4c/g4/movement_pose.md` fills it in step by step.
//! Step K0-b (core, level 0) ported the four accessors (`baroll_get`, `baroll_getIdeal`, `baroll_setIdeal`,
//! `baroll_applyIdeal`); the rest is the plan's rest.

use bt_core::math::trig::normalize_degrees;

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
}
