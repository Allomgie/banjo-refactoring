//! The position block (`Position`).
//!
//! Declared by wave 4c's step K0-D; the plan `4c/g4/movement_pose.md` fills it in step by step.
//! Step K0-b (core, level 0) ported the setters, getters and the history shift (`func_8009C0BC`, `func_8009C0F8`,
//! `func_8009C128`, `func_8009C150`, `func_8009C15C`, `func_8009C188`, `func_8009C1CC`,
//! `func_8009C1F8`, `func_8009C21C`); the lifecycle steps are the plan's rest.

use bt_core::math::vec3::Vec3;

/// T5. +0xE4.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct Position {
    pub current: Vec3,
    pub previous: Vec3,
    pub before_previous: Vec3,
    pub pending: Vec3,
}

impl Position {
    /// Puts the player at a place with no history: the position and the one before it
    /// (`func_8009C0BC`; the second copy goes to `previous`).
    #[doc(alias = "func_8009C0BC")]
    pub fn place(&mut self, position: &Vec3) {
        self.current = *position;
        self.previous = *position;
    }

    /// Sets the position (`func_8009C0F8`; the original's definition omits the argument it copies:
    /// the caller's second one, the place).
    #[doc(alias = "func_8009C0F8")]
    pub fn set(&mut self, position: &Vec3) {
        self.current = *position;
    }

    /// Sets the pending displacement (`func_8009C1F8`; the argument is the caller's second one, as in
    /// [`Position::set`]).
    #[doc(alias = "func_8009C1F8")]
    pub fn set_pending(&mut self, displacement: &Vec3) {
        self.pending = *displacement;
    }

    /// Where the player is.
    #[doc(alias = "func_8009C128")]
    pub fn get(&self) -> Vec3 {
        self.current
    }

    /// The height of the position.
    #[doc(alias = "func_8009C150")]
    pub fn y(&self) -> f32 {
        self.current.y
    }

    /// The position before the last shift.
    #[doc(alias = "func_8009C15C")]
    pub fn previous(&self) -> Vec3 {
        self.previous
    }

    /// The position before that.
    #[doc(alias = "func_8009C188")]
    pub fn before_previous(&self) -> Vec3 {
        self.before_previous
    }

    /// The displacement the apply step adds.
    #[doc(alias = "func_8009C1CC")]
    pub fn pending(&self) -> Vec3 {
        self.pending
    }

    /// Shifts the history: the previous position becomes the one before it, then the position the
    /// previous one.
    #[doc(alias = "func_8009C21C")]
    pub fn shift_history(&mut self) {
        self.before_previous = self.previous;
        self.previous = self.current;
    }
}
