//! The fifteen stepped timers (`StepTimers`, `ba/timer`).
//!
//! The block at +0x13C of a player: fifteen timers that whoever uses one steps, up or down, and
//! that keep their value before the last step. This step (4c K0-a) ports [`StepTimers::get`]
//! (`batimer_get`), [`StepTimers::set`] (`batimer_set`) and [`StepTimers::count_down`]
//! (`batimer_decrement`). The size function is dropped (D-20).
//!
//! Equivalence decisions:
//!
//! * The original's `batimer_decrement` asks the frame's delta only when the timer is not zero;
//!   the port takes the delta as a parameter (Q-4c3-13): the caller reads it first.
//! * A timer id beyond the fifteen panics (Q-4c3-6): the original reads beside the block.

use crate::actors::player::StepTimerId;
use bt_core::math::scalar::max_f32;

/// timers T2. +0x13C, 0x78 bytes: two arrays, as the original keeps them.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct StepTimers {
    pub now: [f32; StepTimers::COUNT],      // +0x00
    pub previous: [f32; StepTimers::COUNT], // +0x3C
}
impl StepTimers {
    pub const COUNT: usize = 15;
}

impl StepTimers {
    fn index(id: StepTimerId) -> usize {
        let index = usize::from(id.0);
        assert!(
            index < Self::COUNT,
            "step timer {} is beyond the fifteen of the block",
            id.0
        );
        index
    }

    /// The time on a timer.
    #[doc(alias = "batimer_get")]
    pub fn get(&self, id: StepTimerId) -> f32 {
        self.now[Self::index(id)]
    }

    /// Sets a timer: previous and now both take `value`.
    #[doc(alias = "batimer_set")]
    pub fn set(&mut self, id: StepTimerId, value: f32) {
        let index = Self::index(id);
        self.previous[index] = value;
        self.now[index] = value;
    }

    /// Steps a timer down by `delta` (the frame's time), not below zero; true when the timer is
    /// zero afterwards. A timer that is zero already stays so and returns false.
    #[doc(alias = "batimer_decrement")]
    pub fn count_down(&mut self, id: StepTimerId, delta: f32) -> bool {
        let index = Self::index(id);
        self.previous[index] = self.now[index];
        if self.now[index] == 0.0 {
            return false;
        }
        self.now[index] = max_f32(0.0, self.now[index] - delta);
        self.now[index] == 0.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn block() -> StepTimers {
        StepTimers {
            now: [0.0; StepTimers::COUNT],
            previous: [0.0; StepTimers::COUNT],
        }
    }

    #[test]
    fn set_gives_both_arrays_the_value() {
        let mut timers = block();
        timers.set(StepTimerId(3), 1.5);
        assert_eq!((timers.now[3], timers.previous[3]), (1.5, 1.5));
        assert_eq!(timers.get(StepTimerId(3)), 1.5);
        assert_eq!(timers.get(StepTimerId(4)), 0.0);
    }

    #[test]
    fn count_down_clamps_at_zero_and_reports_the_end() {
        let mut timers = block();
        let id = StepTimerId(14);
        assert!(
            !timers.count_down(id, 1.0),
            "a zero timer stays and is not the end"
        );
        timers.set(id, 2.0);
        assert!(!timers.count_down(id, 0.5));
        assert_eq!((timers.now[14], timers.previous[14]), (1.5, 2.0));
        assert!(timers.count_down(id, 1.5), "exactly the delta ends it");
        timers.set(id, 1.0);
        assert!(timers.count_down(id, 4.0), "below the delta clamps to zero");
        assert_eq!(timers.get(id), 0.0);
    }

    #[test]
    #[should_panic(expected = "step timer 15 is beyond the fifteen of the block")]
    fn a_timer_beyond_the_block_panics() {
        block().get(StepTimerId(15));
    }
}
