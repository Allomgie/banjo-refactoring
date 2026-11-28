//! The control locks (`ControlLocks`, `core2/1E76500.c`).
//!
//! The block at +0xF0 of a player: a stack of up to eight requests from the world, each a kind and
//! an optional target. This step (4c K0-a) ports [`ControlLocks::top`] (`func_8009CC68`),
//! [`ControlLocks::target`] (`func_8009CC18`), [`ControlLocks::push`] (`func_8009CCFC`) and
//! [`ControlLocks::set_target`] (`func_8009CD70`); the reset, the pop, the announcement and the
//! update belong to later steps.
//!
//! Equivalence decisions:
//!
//! * A popped request keeps its bytes and a push overwrites them field by field (O3), so the
//!   requests are a fixed array.
//! * The original tests no room: a push at eight, or a read of the top request of an empty
//!   stack, reaches beside the block; the port panics (R-4.11, Q-4c3-12).
//! * The target is set for `None` too: `has_target` is true and the point is zero.

use crate::actors::player::{ControlLock, Player};
use bt_core::math::vec3::Vec3;
use bt_render::animation::AnimationEvaluator;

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
    /// The kind of the top request, or [`ControlLock::NONE`] for an empty stack.
    ///
    /// # Panics
    ///
    /// If the count is beyond the room.
    #[doc(alias = "func_8009CC68")]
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
