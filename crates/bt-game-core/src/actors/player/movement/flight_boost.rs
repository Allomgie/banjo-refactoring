//! The flight boost (`FlightBoost`, `overlays/ba/boost.c`).
//!
//! Up to five running boost timers and one waiting request (+0x24). A boost is refused (stored as the
//! waiting request) while another one started less than a quarter of a second before; the frame step
//! counts the running timers down and then tries the waiting request once. Wave 4c's step K0-D
//! declared the block; the rest of `4c/g4/movement_flight.md` (F8) ports `baboost_entrypoint_1` to
//! `_5` here. `baboost_entrypoint_0` (the block's size) is dropped (D-20).
//!
//! The original names the block's fields `unk0` (the queue's switch), `unk4` (the waiting request) and
//! `unk8` (the timers); a timer of 0 is a free slot.

use bt_core::time::countdown_step;

/// How close two boosts may start, in seconds (`baboost_entrypoint_2`).
const MINIMUM_GAP: f32 = 0.25;

/// T2. +0x24.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FlightBoost {
    pub enabled: u8,
    pub waiting: f32,
    pub timers: [f32; 5],
}

impl FlightBoost {
    /// The number of running boosts: the timers that are not 0 (`baboost_entrypoint_1`).
    #[must_use]
    #[doc(alias = "baboost_entrypoint_1")]
    pub fn running(&self) -> i32 {
        self.timers
            .iter()
            .map(|&timer| i32::from(timer != 0.0))
            .sum()
    }

    /// Tries to start a boost of `time`: refused (stored as the waiting request, `false`) when one
    /// is within a quarter of a second of its start, else it takes the first free slot (`true`), and
    /// with every slot taken it waits as well (`baboost_entrypoint_2`).
    ///
    /// The refusal test also holds for the empty slots: a `time` below 0.25 is refused whatever runs.
    #[doc(alias = "baboost_entrypoint_2")]
    pub fn start(&mut self, time: f32) -> bool {
        if self.timers.iter().any(|&timer| time - MINIMUM_GAP < timer) {
            self.waiting = time;
            return false;
        }
        if let Some(slot) = self.timers.iter_mut().find(|timer| **timer == 0.0) {
            *slot = time;
            return true;
        }
        self.waiting = time;
        false
    }

    /// Clears every timer and the waiting request, and switches the queue off (`baboost_entrypoint_3`).
    #[doc(alias = "baboost_entrypoint_3")]
    pub fn clear(&mut self) {
        self.timers = [0.0; 5];
        self.waiting = 0.0;
        self.enabled = 0;
    }

    /// Switches the queue as the byte comes; off also clears it (`baboost_entrypoint_4`).
    #[doc(alias = "baboost_entrypoint_4")]
    pub fn set_enabled(&mut self, value: u8) {
        self.enabled = value;
        if self.enabled == 0 {
            self.clear();
        }
    }

    /// The frame's step: with the queue on, the timers count down by `delta` (a timer that runs out
    /// is 0) and the waiting request is tried once (`baboost_entrypoint_5`).
    #[doc(alias = "baboost_entrypoint_5")]
    pub fn update(&mut self, delta: f32) {
        if self.enabled == 0 {
            return;
        }
        for timer in &mut self.timers {
            countdown_step(timer, delta);
        }
        if self.waiting != 0.0 {
            let pending = self.waiting;
            self.waiting = 0.0;
            self.start(pending);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_boost_takes_the_first_free_slot() {
        let mut boost = FlightBoost::default();
        assert!(boost.start(1.0));
        assert_eq!(boost.timers, [1.0, 0.0, 0.0, 0.0, 0.0]);
        assert_eq!(boost.running(), 1);
    }

    #[test]
    fn a_second_boost_within_a_quarter_second_waits() {
        let mut boost = FlightBoost::default();
        boost.start(1.0);
        assert!(!boost.start(1.2));
        assert_eq!(boost.waiting, 1.2);
        assert_eq!(boost.running(), 1);
    }

    #[test]
    fn the_sixth_boost_waits() {
        let mut boost = FlightBoost {
            timers: [9.0, 8.0, 7.0, 6.0, 5.0],
            ..FlightBoost::default()
        };
        assert!(!boost.start(20.0));
        assert_eq!(boost.waiting, 20.0);
    }

    #[test]
    fn switching_off_clears_the_queue() {
        let mut boost = FlightBoost {
            enabled: 1,
            waiting: 3.0,
            timers: [1.0; 5],
        };
        boost.set_enabled(0);
        assert_eq!(boost, FlightBoost::default());
    }

    #[test]
    fn the_step_counts_down_and_retries_the_waiting_request() {
        let mut boost = FlightBoost {
            enabled: 1,
            waiting: 5.0,
            timers: [0.1, 0.0, 0.0, 0.0, 0.0],
        };
        boost.update(0.2);
        assert_eq!(boost.timers, [5.0, 0.0, 0.0, 0.0, 0.0]);
        assert_eq!(boost.waiting, 0.0);
    }

    #[test]
    fn a_waiting_request_of_one_second_is_retried_too() {
        let mut boost = FlightBoost {
            enabled: 1,
            waiting: 1.0,
            timers: [0.0; 5],
        };
        boost.update(0.0);
        assert_eq!(boost.timers, [1.0, 0.0, 0.0, 0.0, 0.0]);
        assert_eq!(boost.waiting, 0.0);
    }

    #[test]
    fn a_boost_exactly_a_quarter_second_after_the_last_is_taken() {
        let mut boost = FlightBoost {
            timers: [0.75, 0.0, 0.0, 0.0, 0.0],
            ..FlightBoost::default()
        };
        assert!(boost.start(1.0));
        assert_eq!(boost.timers, [0.75, 1.0, 0.0, 0.0, 0.0]);
    }
}
