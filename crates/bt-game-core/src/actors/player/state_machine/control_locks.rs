//! The control locks (`ControlLocks`, `core2/1E76500.c`).
//!
//! The block at +0xF0 of a player: a stack of up to eight requests from the world, each a kind and
//! an optional target. This step (4c K0-a) ports [`ControlLocks::top`] (`func_8009CC68`),
//! [`ControlLocks::target`] (`func_8009CC18`), [`ControlLocks::push`] (`func_8009CCFC`) and
//! [`ControlLocks::set_target`] (`func_8009CD70`); wave 4c's rest adds [`ControlLocks::reset`]
//! (`func_8009CC90`), [`ControlLocks::announce_again`] (`func_8009CEE8`), the announcement of a
//! lock to the state (`func_8009CDE0`, [`announce_control_lock`]) and the frame's update
//! ([`update_control_locks`], `func_8009CF04`, with the private `ControlLocks::in_force`).
//!
//! Equivalence decisions:
//!
//! * A popped request keeps its bytes and a push overwrites them field by field (O3), so the
//!   requests are a fixed array.
//! * The original tests no room: a push at eight, or a read of the top request of an empty
//!   stack, reaches beside the block; the port panics (R-4.11, Q-4c3-12).
//! * The update tells the running state the kind in force once: the top request's, or
//!   [`ControlLock::LOCKED`] if any request in use has that kind. The state's answer decides
//!   whether the kind counts as announced; a kind without an interrupt (0 and 5 or more) counts as
//!   accepted without a call. The announcement stores the kind after the state's hook ran, through
//!   a fresh look at the player (the hook may push or pop a lock).
//! * The target is set for `None` too: `has_target` is true and the point is zero.

use crate::actors::player::state_machine::{StateTableWorld, send_interrupt};
use crate::actors::player::{
    ControlLock, InterruptId, InterruptReply, Player, PlayerSlot, PlayersState,
};
use bt_core::math::vec3::Vec3;
use bt_render::animation::AnimationEvaluator;

/// The interrupts that tell a state about a control lock (the codes of `func_8009CDE0`).
const LOCKED_INTERRUPT: InterruptId = InterruptId(0x1E);
const LISTENING_INTERRUPT: InterruptId = InterruptId(0x1C);
const WAITING_INTERRUPT: InterruptId = InterruptId(0x1D);
const FACING_INTERRUPT: InterruptId = InterruptId(0x25);

/// What the control locks' announcement asks of the world: the state table's hooks, through which
/// the interrupt reaches the running state.
pub trait SendBounds: PlayersState + StateTableWorld {}
impl<W: PlayersState + StateTableWorld> SendBounds for W {}

/// Tells the player's state about a lock (`func_8009CDE0`): the kinds 1 to 4 send their
/// interrupt and count as announced if the state accepts it; any other kind counts as accepted
/// without a call. An announced kind is stored as the one the state was last told.
#[doc(alias = "func_8009CDE0")]
pub fn announce_control_lock<W: SendBounds>(world: &mut W, player: PlayerSlot, lock: ControlLock) {
    let interrupt = match lock {
        ControlLock::LOCKED => Some(LOCKED_INTERRUPT),
        ControlLock::LISTENING => Some(LISTENING_INTERRUPT),
        ControlLock::WAITING => Some(WAITING_INTERRUPT),
        ControlLock::FACING => Some(FACING_INTERRUPT),
        _ => None,
    };
    let accepted = interrupt.is_none_or(|interrupt| {
        send_interrupt(world, player, interrupt) == InterruptReply::ACCEPTED
    });
    if accepted {
        world.player_mut(player).control_locks.announced = lock;
    }
}

/// The frame's update of the control locks (`func_8009CF04`): with requests, the kind in force
/// is told to the state once (again after [`ControlLocks::announce_again`]).
#[doc(alias = "func_8009CF04")]
pub fn update_control_locks<W: SendBounds>(world: &mut W, player: PlayerSlot) {
    let locks = &world.player(player).control_locks;
    if locks.count == 0 {
        return;
    }
    let in_force = locks.in_force();
    if in_force != locks.announced {
        announce_control_lock(world, player, in_force);
    }
}

/// How long the player is invulnerable once the last control lock is let go, in seconds.
const RELEASE_INVULNERABILITY: f32 = 1.2;

impl<W: AnimationEvaluator> Player<W> {
    /// Lets go of the top control lock; letting go of the last one makes the player invulnerable
    /// for a moment and forgets the announced lock. Nothing happens for an empty stack
    /// (`func_8009CCA4`).
    #[doc(alias = "func_8009CCA4")]
    pub fn pop_control_lock(&mut self) {
        if self.control_locks.count == 0 {
            return;
        }
        self.control_locks.count -= 1;
        if self.control_locks.count == 0 {
            self.make_invulnerable(RELEASE_INVULNERABILITY);
            self.control_locks.announced = ControlLock::NONE;
        }
    }
}

/// control T3. +0xF0, 0x84 bytes.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct ControlLocks {
    pub requests: [ControlLockRequest; ControlLocks::ROOM], // +0x00
    pub count: u8,                                          // +0x80
    pub announced: ControlLock,                             // +0x81
}
impl ControlLocks {
    pub const ROOM: usize = 8;
}

/// control T3. One request of the control locks (0x10 bytes).
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct ControlLockRequest {
    pub kind: ControlLock, // +0x00
    pub has_target: bool,  // +0x01 [O1]
    pub target: Vec3,      // +0x04
}

impl ControlLocks {
    /// Forgets every request: the count and the announced kind are 0; the requests keep their
    /// bytes.
    #[doc(alias = "func_8009CC90")]
    pub fn reset(&mut self) {
        self.announced = ControlLock::NONE;
        self.count = 0;
    }

    /// Makes the next update tell the state the kind in force once more: the announced kind is
    /// forgotten if there are requests.
    #[doc(alias = "func_8009CEE8")]
    pub fn announce_again(&mut self) {
        if self.count != 0 {
            self.announced = ControlLock::NONE;
        }
    }

    /// The kind in force: [`ControlLock::LOCKED`] if any request in use has it, else the top
    /// request's kind.
    ///
    /// # Panics
    ///
    /// If the stack is empty or its count is beyond the room.
    fn in_force(&self) -> ControlLock {
        let in_use = self
            .requests
            .get(..usize::from(self.count))
            .unwrap_or_else(|| panic!("control lock count {} is beyond the eight", self.count));
        if in_use
            .iter()
            .any(|request| request.kind == ControlLock::LOCKED)
        {
            return ControlLock::LOCKED;
        }
        self.top_request().kind
    }

    /// The kind of the top request, or [`ControlLock::NONE`] for an empty stack.
    ///
    /// # Panics
    ///
    /// If the count is beyond the room.
    #[doc(alias = "func_8009CC68")]
    #[doc(alias = "func_800F5B0C")]
    pub fn top(&self) -> ControlLock {
        match self.count {
            0 => ControlLock::NONE,
            _ => self.top_request().kind,
        }
    }

    /// The target of the top request, if it has one.
    ///
    /// # Panics
    ///
    /// If the stack is empty.
    #[doc(alias = "func_8009CC18")]
    pub fn target(&self) -> Option<Vec3> {
        let top = self.top_request();
        top.has_target.then_some(top.target)
    }

    /// Pushes a request of `lock` without a target.
    ///
    /// # Panics
    ///
    /// If the stack is full.
    #[doc(alias = "func_8009CCFC")]
    pub fn push(&mut self, lock: ControlLock) {
        let count = usize::from(self.count);
        let room = self
            .requests
            .get_mut(count)
            .unwrap_or_else(|| panic!("control lock {count} is beyond the eight of the block"));
        *room = ControlLockRequest {
            kind: lock,
            has_target: false,
            target: Vec3::ZERO,
        };
        self.count += 1;
    }

    /// Gives the top request the target `target` (the origin for `None`, which still counts as a
    /// target).
    ///
    /// # Panics
    ///
    /// If the stack is empty.
    #[doc(alias = "func_8009CD70")]
    #[doc(alias = "func_800F8804")]
    pub fn set_target(&mut self, target: Option<&Vec3>) {
        let top = self.top_request_mut();
        top.has_target = true;
        top.target = target.copied().unwrap_or(Vec3::ZERO);
    }

    fn top_request(&self) -> &ControlLockRequest {
        let top = usize::from(self.count).wrapping_sub(1);
        self.requests
            .get(top)
            .unwrap_or_else(|| panic!("control lock count {} has no top request", self.count))
    }

    fn top_request_mut(&mut self) -> &mut ControlLockRequest {
        let (top, count) = (usize::from(self.count).wrapping_sub(1), self.count);
        self.requests
            .get_mut(top)
            .unwrap_or_else(|| panic!("control lock count {count} has no top request"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn locks(count: u8) -> ControlLocks {
        let request = ControlLockRequest {
            kind: ControlLock::LISTENING,
            has_target: false,
            target: Vec3::ZERO,
        };
        ControlLocks {
            requests: [request; ControlLocks::ROOM],
            count,
            announced: ControlLock::NONE,
        }
    }

    #[test]
    fn reset_forgets_the_requests_but_keeps_their_bytes() {
        let mut locks = locks(3);
        locks.announced = ControlLock::WAITING;
        locks.reset();
        assert_eq!((locks.count, locks.announced), (0, ControlLock::NONE));
        assert_eq!(locks.requests[2].kind, ControlLock::LISTENING);
    }

    #[test]
    fn announce_again_forgets_the_announced_kind_only_with_requests() {
        let mut locks = locks(0);
        locks.announced = ControlLock::WAITING;
        locks.announce_again();
        assert_eq!(locks.announced, ControlLock::WAITING);
        locks.count = 1;
        locks.announce_again();
        assert_eq!(locks.announced, ControlLock::NONE);
    }

    #[test]
    fn a_locked_request_under_two_others_is_in_force() {
        let mut locks = locks(3);
        locks.requests[0].kind = ControlLock::LOCKED;
        assert_eq!(locks.in_force(), ControlLock::LOCKED);
        locks.requests[0].kind = ControlLock::FACING;
        assert_eq!(locks.in_force(), ControlLock::LISTENING, "the top request");
        locks.requests[3].kind = ControlLock::LOCKED;
        assert_eq!(locks.in_force(), ControlLock::LISTENING, "not in use");
    }

    #[test]
    #[should_panic(expected = "control lock count 9 is beyond the eight")]
    fn the_kind_in_force_panics_beyond_the_room() {
        locks(9).in_force();
    }

    #[test]
    fn top_of_an_empty_stack_is_none() {
        assert_eq!(locks(0).top(), ControlLock::NONE);
    }

    #[test]
    fn push_overwrites_a_popped_request_and_counts() {
        let mut locks = locks(1);
        locks.requests[1].has_target = true;
        locks.requests[1].target = Vec3::new(1.0, 2.0, 3.0);
        locks.push(ControlLock::FACING);
        assert_eq!(locks.count, 2);
        assert_eq!(locks.top(), ControlLock::FACING);
        assert_eq!(locks.target(), None);
        assert_eq!(locks.requests[1].target, Vec3::ZERO);
    }

    #[test]
    fn set_target_marks_the_target_even_for_none() {
        let mut locks = locks(2);
        locks.set_target(None);
        assert_eq!(locks.target(), Some(Vec3::ZERO));
        locks.set_target(Some(&Vec3::new(4.0, 5.0, 6.0)));
        assert_eq!(locks.target(), Some(Vec3::new(4.0, 5.0, 6.0)));
    }

    #[test]
    #[should_panic(expected = "control lock 8 is beyond the eight of the block")]
    fn push_panics_at_eight() {
        locks(8).push(ControlLock::LOCKED);
    }

    #[test]
    #[should_panic(expected = "control lock count 0 has no top request")]
    fn target_panics_on_an_empty_stack() {
        locks(0).target();
    }
}
