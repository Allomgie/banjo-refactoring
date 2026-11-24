//! The helpers of the states (`StateHelpers`): decisions, modes, turning, music.
//!
//! This step (4c K0-a) ports [`fall_time`] (`func_8009F3BC`), the knockback's flight time; the
//! other helpers belong to later steps.
//!
//! Equivalence decisions:
//!
//! * [`fall_time`] steps with the original's sixtieth of a second and the three updates in its
//!   order (R-4.5a): no closed formula, so every rounding of the `f32` steps is the original's.
//! * It does not end for an acceleration that never brings the height down (not negative); the
//!   original does not either.

/// helpers T1. +0x12C, 4 bytes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct StateHelpers {
    /// +0x00: cleared by the init; no reader in the game.
    pub spare: u32,
}

/// The length of a step of [`fall_time`]: a sixtieth of a second.
const STEP: f32 = 1.0 / 60.0;

/// The time a body thrown up from `height` with `velocity` and `acceleration` needs to be at or
/// below `target_height` again, in steps of a sixtieth of a second.
///
/// Does not return for an acceleration that is not negative while the body is above the target.
#[doc(alias = "func_8009F3BC")]
pub fn fall_time(height: f32, target_height: f32, velocity: f32, acceleration: f32) -> f32 {
    let (mut time, mut height, mut velocity) = (0.0, height, velocity);
    while 0.0 < velocity || target_height < height {
        time += STEP;
        height += velocity * STEP;
        velocity += acceleration * STEP;
    }
    time
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_body_at_the_target_without_velocity_needs_no_time() {
        assert_eq!(fall_time(5.0, 5.0, 0.0, -10.0), 0.0);
        assert_eq!(fall_time(1.0, 5.0, -3.0, -10.0), 0.0);
    }

    #[test]
    fn a_dropped_body_falls_in_about_the_closed_time() {
        // 0.5 * 10 * t^2 = 5: one second, up to the step's error.
        let time = fall_time(5.0, 0.0, 0.0, -10.0);
        assert!((time - 1.0).abs() < 0.03, "{time}");
    }

    #[test]
    fn the_time_is_a_whole_number_of_steps() {
        let time = fall_time(10.0, 2.0, 4.0, -9.0);
        let steps = time / STEP;
        assert!((steps - steps.round()).abs() < 1e-2, "{steps}");
    }
}
