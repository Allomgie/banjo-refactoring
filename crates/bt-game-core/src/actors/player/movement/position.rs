//! The position block (`Position`).
//!
//! Declared by wave 4c's step K0-D; the plan `4c/g4/movement_pose.md` fills it in step by step.
//! Step K0-b (core, level 0) ported the setters, getters and the history shift (`func_8009C0BC`, `func_8009C0F8`,
//! `func_8009C128`, `func_8009C150`, `func_8009C15C`, `func_8009C188`, `func_8009C1CC`,
//! `func_8009C1F8`, `func_8009C21C`). Wave 4c's rest ports the lifecycle steps (`func_8009C038`,
//! `func_8009C08C`, `func_8009C25C`) and the two height setters (`func_8009C118`, `func_8009C1B4`).

use bt_core::math::vec3::{self, Vec3};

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
    #[doc(alias = "func_800F5F7C")]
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

    /// Clears the position, its history and the pending displacement (`func_8009C038`).
    #[doc(alias = "func_8009C038")]
    pub fn reset(&mut self) {
        *self = Self::default();
    }

    /// The per-frame step: shifts the history, then clears the pending displacement
    /// (`func_8009C08C`).
    #[doc(alias = "func_8009C08C")]
    pub fn update(&mut self) {
        self.shift_history();
        self.pending = Vec3::ZERO;
    }

    /// Adds the pending displacement to the position, then clears it (`func_8009C25C`).
    #[doc(alias = "func_8009C25C")]
    pub fn apply_pending(&mut self) {
        vec3::add_assign(&mut self.current, &self.pending);
        self.pending = Vec3::ZERO;
    }

    /// Sets the height of the position (`func_8009C118`).
    #[doc(alias = "func_8009C118")]
    pub fn set_y(&mut self, y: f32) {
        self.current.y = y;
    }

    /// Raises the position by `dy` (`func_8009C1B4`).
    #[doc(alias = "func_8009C1B4")]
    pub fn add_y(&mut self, dy: f32) {
        self.current.y += dy;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn applying_the_pending_displacement_clears_it() {
        let mut position = Position {
            current: Vec3::new(1.0, 2.0, 3.0),
            pending: Vec3::new(0.5, 0.5, 0.5),
            ..Position::default()
        };
        position.apply_pending();
        assert_eq!(position.current, Vec3::new(1.5, 2.5, 3.5));
        assert_eq!(position.pending, Vec3::ZERO);
    }

    #[test]
    fn the_update_shifts_the_history_and_clears_the_pending_displacement() {
        let mut position = Position {
            current: Vec3::new(1.0, 0.0, 0.0),
            previous: Vec3::new(2.0, 0.0, 0.0),
            pending: Vec3::new(9.0, 9.0, 9.0),
            ..Position::default()
        };
        position.update();
        assert_eq!(position.before_previous, Vec3::new(2.0, 0.0, 0.0));
        assert_eq!(position.previous, Vec3::new(1.0, 0.0, 0.0));
        assert_eq!(position.pending, Vec3::ZERO);
    }
}
