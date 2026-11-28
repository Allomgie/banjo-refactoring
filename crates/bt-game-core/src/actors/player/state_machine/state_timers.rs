//! The ten state timers (`StateTimers`, `ba/statetimer`, `core2/bastatetimer.c`).
//!
//! The block at +0x3C of a player: ten timers that count down by themselves once a frame and keep
//! their value of the frame before. This step (4c K0-a) ports the readers and the setter:
//! [`StateTimers::get`] (`bastatetimer_get`), [`StateTimers::previous`] (`bastatetimer_getPrevious`),
//! [`StateTimers::is_active`] (`bastatetimer_isActive`), [`StateTimers::is_done`]
//! (`bastatetimer_isDone`) and [`StateTimers::set`] (`bastatetimer_set`). The size function and
//! the empty free are dropped (D-20); the edge test, the clear, the init and the frame's update
//! belong to later steps.
//!
//! Equivalence decisions:
//!
//! * A timer id beyond the ten panics (Q-4c3-6): the original reads beside the block.
//! * The tests compare with `0.0`, so `-0.0` counts as zero, as in the original.

use crate::actors::player::PlayerStateTimerId;

/// timers T1. +0x3C, 0x78 bytes.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct StateTimers {
    pub timers: [StateTimer; PlayerStateTimerId::COUNT],
}

/// timers T1. One state timer (0xC bytes).
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct StateTimer {
    pub now: f32,                 // +0x00
    pub previous: f32,            // +0x04
    pub holds_while_hidden: bool, // +0x08 [O1]
}

impl StateTimers {
    /// The timer `id`; panics for an id beyond the block (Q-4c3-6).
    fn timer(&self, id: PlayerStateTimerId) -> &StateTimer {
        self.timers
            .get(usize::from(id.0))
            .unwrap_or_else(|| panic!("state timer {} is beyond the ten of the block", id.0))
    }

    fn timer_mut(&mut self, id: PlayerStateTimerId) -> &mut StateTimer {
        self.timers
            .get_mut(usize::from(id.0))
            .unwrap_or_else(|| panic!("state timer {} is beyond the ten of the block", id.0))
    }

    /// The time left on a timer.
    #[doc(alias = "bastatetimer_get")]
    pub fn get(&self, id: PlayerStateTimerId) -> f32 {
        self.timer(id).now
    }

    /// The time the timer had at the frame before.
    #[doc(alias = "bastatetimer_getPrevious")]
    pub fn previous(&self, id: PlayerStateTimerId) -> f32 {
        self.timer(id).previous
    }

    /// Whether the timer still runs (its time is not zero).
    #[doc(alias = "bastatetimer_isActive")]
    pub fn is_active(&self, id: PlayerStateTimerId) -> bool {
        self.timer(id).now != 0.0
    }

    /// Whether the timer has run out (its time is zero).
    #[doc(alias = "bastatetimer_isDone")]
    pub fn is_done(&self, id: PlayerStateTimerId) -> bool {
        self.timer(id).now == 0.0
    }

    /// Starts a timer with `time`: now and previous both take it.
    #[doc(alias = "bastatetimer_set")]
    pub fn set(&mut self, id: PlayerStateTimerId, time: f32) {
        let timer = self.timer_mut(id);
        timer.now = time;
        timer.previous = time;
    }

    /// Stops a timer: `set` with 0 (`bastatetimer_clear`).
    #[doc(alias = "bastatetimer_clear")]
    pub fn clear(&mut self, id: PlayerStateTimerId) {
        self.set(id, 0.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn block() -> StateTimers {
        StateTimers {
            timers: [StateTimer {
                now: 0.0,
                previous: 0.0,
                holds_while_hidden: false,
            }; PlayerStateTimerId::COUNT],
        }
    }

    #[test]
    fn set_gives_now_and_previous_the_same_time() {
        let mut timers = block();
        timers.set(PlayerStateTimerId::INVULNERABILITY, 2.5);
        assert_eq!(timers.get(PlayerStateTimerId::INVULNERABILITY), 2.5);
        assert_eq!(timers.previous(PlayerStateTimerId::INVULNERABILITY), 2.5);
        assert_eq!(timers.get(PlayerStateTimerId::INVISIBILITY), 0.0);
    }

    #[test]
    fn a_timer_is_active_or_done_by_zero_and_minus_zero_is_zero() {
        let mut timers = block();
        let id = PlayerStateTimerId::WADING_BOOTS;
        assert!(timers.is_done(id) && !timers.is_active(id));
        timers.set(id, -0.0);
        assert!(timers.is_done(id) && !timers.is_active(id));
        timers.set(id, f32::MIN_POSITIVE);
        assert!(timers.is_active(id) && !timers.is_done(id));
    }

    #[test]
    #[should_panic(expected = "state timer 10 is beyond the ten of the block")]
    fn a_timer_beyond_the_block_panics() {
        block().get(PlayerStateTimerId(10));
    }
}
