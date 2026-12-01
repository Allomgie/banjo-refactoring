//! The ten state timers (`StateTimers`, `ba/statetimer`, `core2/bastatetimer.c`).
//!
//! The block at +0x3C of a player: ten timers that count down by themselves once a frame and keep
//! their value of the frame before. This step (4c K0-a) ports the readers and the setter:
//! [`StateTimers::get`] (`bastatetimer_get`), [`StateTimers::previous`] (`bastatetimer_getPrevious`),
//! [`StateTimers::is_active`] (`bastatetimer_isActive`), [`StateTimers::is_done`]
//! (`bastatetimer_isDone`) and [`StateTimers::set`] (`bastatetimer_set`). The size function and
//! the empty free are dropped (D-20). Wave 4c's rest adds the edge test
//! ([`StateTimers::is_at`], `bastatetimer_isAt`), the init ([`StateTimers::reset`],
//! `bastatetimerlist_init`) and the frame's update ([`update_state_timers`],
//! `bastatetimerlist_update`, with its loop body [`StateTimers::count_down`]).
//!
//! Equivalence decisions:
//!
//! * A timer id beyond the ten panics (Q-4c3-6): the original reads beside the block.
//! * The tests compare with `0.0`, so `-0.0` counts as zero, as in the original.
//! * The frame's update asks first whether the actors may notice the player (`func_800F424C`,
//!   through [`Noticeability`]), then the frame's delta (`func_800D8FF8`, `EngineWorld::frame_time`),
//!   as the original does; a timer whose hold flag is set stands still while the player is not
//!   noticeable. The original's loop runs over the ten timers in ascending order: `previous` takes
//!   `now` for every timer, the count-down only for a timer that is not 0 (`-0.0` is 0) and not
//!   held; a negative result becomes 0.0.
//! * The init gives the hold flag to the timers 2 and 3 only (the matching build; the mapping's
//!   note).

use crate::actors::framework::world::EngineWorld;
use crate::actors::player::api::PlayerWorld;
use crate::actors::player::{PlayerSlot, PlayerStateTimerId, PlayersState};

/// The one question the frame's update asks of the world: whether the actors may notice the
/// player (`func_800F424C`). Narrow on purpose (the plan puts it on the lifecycle's trait; main
/// keeps it on [`PlayerWorld`], which every world of the player's services implements: the
/// blanket impl below makes it available there).
pub trait Noticeability {
    /// `func_800F424C`, `func_800F6478`. Whether the actors may notice the player.
    fn is_noticeable(&mut self, player: PlayerSlot) -> bool;
}

impl<W: PlayerWorld + ?Sized> Noticeability for W {
    fn is_noticeable(&mut self, player: PlayerSlot) -> bool {
        PlayerWorld::is_noticeable(self, player)
    }
}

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
    #[doc(alias = "func_800F7ECC")]
    pub fn set(&mut self, id: PlayerStateTimerId, time: f32) {
        let timer = self.timer_mut(id);
        timer.now = time;
        timer.previous = time;
    }

    /// Whether the timer fell through `time` in this frame: it is below `time` now and was not
    /// at the frame before.
    #[doc(alias = "bastatetimer_isAt")]
    pub fn is_at(&self, id: PlayerStateTimerId, time: f32) -> bool {
        let timer = self.timer(id);
        timer.now < time && time <= timer.previous
    }

    /// Stops a timer: `set` with 0 (`bastatetimer_clear`).
    #[doc(alias = "bastatetimer_clear")]
    pub fn clear(&mut self, id: PlayerStateTimerId) {
        self.set(id, 0.0);
    }
}

impl StateTimers {
    /// Starts the block: every timer at 0 (now and previous); the hold flag set for the timers
    /// 2 and 3 only.
    #[doc(alias = "bastatetimerlist_init")]
    pub fn reset(&mut self) {
        for (index, timer) in self.timers.iter_mut().enumerate() {
            *timer = StateTimer {
                now: 0.0,
                previous: 0.0,
                holds_while_hidden: index == 2 || index == 3,
            };
        }
    }

    /// One frame of the ten timers (the loop of `bastatetimerlist_update`): every timer keeps
    /// its time as `previous`; one that is not 0 and not held (its hold flag set while the player
    /// is `hidden`, not noticeable) loses `delta`, and a negative result becomes 0.0.
    pub fn count_down(&mut self, delta: f32, hidden: bool) {
        for timer in &mut self.timers {
            timer.previous = timer.now;
            if timer.now != 0.0 && !(timer.holds_while_hidden && hidden) {
                timer.now -= delta;
                if timer.now < 0.0 {
                    timer.now = 0.0;
                }
            }
        }
    }
}

/// The frame's update of a player's state timers (`bastatetimerlist_update`): asks whether the
/// actors may notice the player, then the frame's delta, and counts the timers down.
#[doc(alias = "bastatetimerlist_update")]
pub fn update_state_timers<W: PlayersState + EngineWorld + Noticeability>(
    world: &mut W,
    player: PlayerSlot,
) {
    let hidden = !world.is_noticeable(player);
    let delta = world.frame_time().delta();
    world
        .player_mut(player)
        .state_timers
        .count_down(delta, hidden);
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
    fn is_at_is_open_at_now_and_closed_at_previous() {
        let mut timers = block();
        timers.timers[0] = StateTimer {
            now: 1.0,
            previous: 2.0,
            holds_while_hidden: false,
        };
        assert!(timers.is_at(PlayerStateTimerId(0), 1.5));
        assert!(
            timers.is_at(PlayerStateTimerId(0), 2.0),
            "previous is included"
        );
        assert!(!timers.is_at(PlayerStateTimerId(0), 1.0), "now is excluded");
    }

    #[test]
    fn reset_holds_only_the_timers_two_and_three() {
        let mut timers = block();
        timers.set(PlayerStateTimerId(4), 3.0);
        timers.reset();
        for (index, timer) in timers.timers.iter().enumerate() {
            assert_eq!((timer.now, timer.previous), (0.0, 0.0));
            assert_eq!(timer.holds_while_hidden, index == 2 || index == 3);
        }
    }

    #[test]
    fn count_down_clamps_holds_and_skips_zero() {
        let mut timers = block();
        timers.reset();
        for index in 0..4 {
            timers.set(PlayerStateTimerId(index), 1.0);
        }
        timers.set(PlayerStateTimerId(4), 0.25);
        timers.set(PlayerStateTimerId(5), -0.0);
        timers.count_down(0.5, true);
        assert_eq!(timers.get(PlayerStateTimerId(0)), 0.5);
        assert_eq!(timers.get(PlayerStateTimerId(2)), 1.0, "held while hidden");
        assert_eq!(timers.get(PlayerStateTimerId(3)), 1.0);
        assert_eq!(timers.get(PlayerStateTimerId(4)), 0.0, "clamped at 0");
        assert_eq!(timers.previous(PlayerStateTimerId(4)), 0.25);
        timers.count_down(0.5, false);
        assert_eq!(
            timers.get(PlayerStateTimerId(2)),
            0.5,
            "counts when noticeable"
        );
        assert_eq!(
            timers.get(PlayerStateTimerId(0)),
            0.0,
            "exactly the delta ends it"
        );
    }

    #[test]
    #[should_panic(expected = "state timer 10 is beyond the ten of the block")]
    fn a_timer_beyond_the_block_panics() {
        block().get(PlayerStateTimerId(10));
    }
}
