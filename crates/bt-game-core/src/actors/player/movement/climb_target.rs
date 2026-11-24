//! The climb target (`ClimbTarget`).
//!
//! Declared by wave 4c's step K0-D; the plan `4c/g4/movement_ground.md` fills it in step by step.
//! Step K0-b (core, level 0) ported the six getters of the block (`func_80098590`, `func_800985B8`,
//! `func_80098610`, `func_8009861C`, `func_80098628`, `func_8009864C`); the rest is the plan's rest.

use bt_core::math::vec3::Vec3;

/// T4. +0xE0.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ClimbTarget {
    pub bottom: Vec3,
    pub top: Vec3,
    pub radius: f32,
    pub released_bottom: Vec3,
    pub cooldown: f32,
    pub offered: bool,
    pub top_exit: u8,
    pub kind: ClimbKind,
    pub surface: u8,
    pub facing: f32,
}

/// T4's kind \[O2 newtype\].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ClimbKind(pub u8);
impl ClimbKind {
    pub const POLE: Self = Self(1);
    pub const WALL: Self = Self(2);
}

impl ClimbTarget {
    /// The bottom of the target (`func_80098590`).
    #[doc(alias = "func_80098590")]
    pub fn bottom(&self) -> Vec3 {
        self.bottom
    }

    /// The height of the bottom (`func_800985B8`).
    #[doc(alias = "func_800985B8")]
    pub fn bottom_y(&self) -> f32 {
        self.bottom.y
    }

    /// The facing a wall target stores (`func_80098610`).
    #[doc(alias = "func_80098610")]
    pub fn facing(&self) -> f32 {
        self.facing
    }

    /// Whether it is a pole or a wall (`func_8009861C`).
    #[doc(alias = "func_8009861C")]
    pub fn kind(&self) -> ClimbKind {
        self.kind
    }

    /// The radius around the target's line (`func_80098628`).
    #[doc(alias = "func_80098628")]
    pub fn radius(&self) -> f32 {
        self.radius
    }

    /// The height of the top (`func_8009864C`).
    #[doc(alias = "func_8009864C")]
    pub fn top_y(&self) -> f32 {
        self.top.y
    }
}
