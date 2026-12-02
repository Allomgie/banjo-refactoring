//! The detonator's pulse (`DetonatorPulse`).
//!
//! Declared by wave 4c's step K0-D as an empty file; the plan `4d/INTERFACE.md` fills it in
//! its own step (nothing is ported here yet).

pub mod states;

use bt_core::math::scalar::{fmod, remap_clamped};

/// T5. +0xE8 (0xC bytes, `ba/pulse.c`): the detonator's pulse. Owner: group T1; no other user.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DetonatorPulse {
    /// +0x00 [O1: a `bool`; the three writers store 0 or 1 and the one reader tests it].
    pub descending: bool,
    pub period: f32, // +0x04
    pub value: f32,  // +0x08
}

impl DetonatorPulse {
    /// The pulse's value over its period as a fraction, 0 to 1 (clamped).
    ///
    /// The original is declared `void` and takes the period as a word; the callee's result is left
    /// in the float register, which the fuse light's tint reads, so the port returns it \[D\].
    #[doc(alias = "bapulse_entrypoint_1")]
    pub fn fraction(&self) -> f32 {
        remap_clamped(self.value, 0.0, self.period, 0.0, 1.0)
    }

    /// Starts the ramp again: rising, from `value`, over `period` seconds.
    #[doc(alias = "bapulse_entrypoint_3")]
    pub fn restart(&mut self, value: f32, period: f32) {
        self.descending = false;
        self.value = value;
        self.period = period;
    }

    /// One frame of the ramp: the value rises to the period and falls to 0, turning at each end
    /// (the overshoot folded back by `fmod`). A period of 0 reaches `fmod`'s stop (a quotient that is
    /// not a number), where the original stops the game.
    #[doc(alias = "bapulse_entrypoint_4")]
    pub fn step(&mut self, frame_time: f32) {
        if !self.descending {
            self.value += frame_time;
            let value = self.value;
            if value >= self.period {
                self.value = self.period - fmod(value, self.period);
                self.descending = true;
            }
        } else {
            self.value -= frame_time;
            let value = self.value;
            if value < 0.0 {
                self.value = fmod(-value, self.period);
                self.descending = false;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pulse(value: f32, period: f32, descending: bool) -> DetonatorPulse {
        DetonatorPulse {
            descending,
            period,
            value,
        }
    }

    #[test]
    fn the_fraction_is_the_value_over_the_period_clamped() {
        assert_eq!(pulse(0.075, 0.15, false).fraction(), 0.5);
        assert_eq!(pulse(-1.0, 0.15, false).fraction(), 0.0);
        assert_eq!(pulse(2.0, 0.15, false).fraction(), 1.0);
    }

    #[test]
    fn restart_rises_again_from_the_value() {
        let mut p = pulse(0.1, 1.0, true);
        p.restart(0.0, 0.15);
        assert_eq!(p, pulse(0.0, 0.15, false));
    }

    #[test]
    fn the_ramp_turns_when_the_value_reaches_the_period() {
        let mut p = pulse(0.5, 1.0, false);
        p.step(0.5);
        assert!(p.descending);
        assert_eq!(p.value, 1.0);
    }

    #[test]
    fn the_ramp_turns_at_each_end() {
        let mut p = pulse(0.1, 0.15, false);
        p.step(0.1);
        assert!(p.descending);
        assert!((p.value - 0.1).abs() < 1e-6);
        p.step(0.25);
        assert!(!p.descending);
        assert!((p.value - 0.15).abs() < 1e-6);
    }
}
