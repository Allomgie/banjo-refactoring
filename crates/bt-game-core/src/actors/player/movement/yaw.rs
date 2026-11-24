//! The yaw (`Yaw`).
//!
//! Declared by wave 4c's step K0-D; the plan `4c/g4/movement_pose.md` fills it in step by step.
//! Step K0-b (core, level 0) ported the accessors and the three setters (`yaw_get`, `yaw_getIdeal`, `yaw_set`,
//! `yaw_setIdeal`, `yaw_applyIdeal`, `yaw_setUpdateType`, `yaw_setVelocityBounded`); the follow
//! functions are the plan's rest.

use crate::actors::player::YawUpdateMode;
use bt_core::math::trig::normalize_degrees;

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
    pub fn get(&self) -> f32 {
        self.angle
    }

    /// The facing the yaw follows.
    #[doc(alias = "yaw_getIdeal")]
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
}
