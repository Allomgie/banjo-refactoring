//! The control mask stack (`ControlMaskStack`, `core2/1E6B700.c`).
//!
//! The block at +0x48 of a player: three masks and their count. The lifecycle and others test the
//! top mask per part of the update. Step 4c K0-a ported the test [`ControlMaskStack::allows`]
//! (`func_80091E80`); wave 4c's rest adds [`ControlMaskStack::reset`] (`func_80091E20`),
//! [`ControlMaskStack::push`] (`func_80091E48`) and [`ControlMaskStack::pop`] (`func_80091E6C`).
//!
//! Equivalence decisions:
//!
//! * With an empty stack the original reads the byte before the block; the port panics (R-4.11).
//! * A push at three masks writes beside the block in the original (the count's own byte); the
//!   port panics (R-4.11, Q-4c3-12). A pop of an empty stack wraps the count to 255, as the
//!   original's byte does (the next test would panic here).
//! * A popped mask keeps its byte; the reset leaves the other two masks as they were.
//! * The original takes a word and a mask beyond the byte never matches; the port takes a
//!   [`ControlMask`] (O5), whose bits are those of the byte.

use crate::actors::player::ControlMask;

/// control T1. +0x48, 4 bytes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct ControlMaskStack {
    pub masks: [ControlMask; ControlMaskStack::ROOM], // +0x00
    pub count: u8,                                    // +0x03
}
impl ControlMaskStack {
    pub const ROOM: usize = 3;
}

impl ControlMaskStack {
    /// Starts the stack with one mask of all seven bits: the count is 0, then [`Self::push`].
    #[doc(alias = "func_80091E20")]
    pub fn reset(&mut self) {
        self.count = 0;
        self.push(ControlMask::ALL);
    }

    /// Pushes a mask (the low byte of the original's word).
    ///
    /// # Panics
    ///
    /// If the stack holds three masks already, where the original writes beside the block.
    #[doc(alias = "func_80091E48")]
    #[doc(alias = "func_800F4CEC")]
    pub fn push(&mut self, mask: ControlMask) {
        let count = self.count;
        let room = self
            .masks
            .get_mut(usize::from(count))
            .unwrap_or_else(|| panic!("control mask {count} is beyond the three of the block"));
        *room = mask;
        self.count = count + 1;
    }

    /// Drops the top mask; the count wraps at 0 as the original's byte does.
    #[doc(alias = "func_80091E6C")]
    #[doc(alias = "func_800F4CC0")]
    pub fn pop(&mut self) {
        self.count = self.count.wrapping_sub(1);
    }

    /// True if every bit of `mask` is in the top mask.
    ///
    /// # Panics
    ///
    /// If the stack is empty or its count is beyond the room.
    #[doc(alias = "func_80091E80")]
    pub fn allows(&self, mask: ControlMask) -> bool {
        let top = usize::from(self.count)
            .checked_sub(1)
            .and_then(|top| self.masks.get(top))
            .unwrap_or_else(|| panic!("control mask count {} has no top mask", self.count));
        top.0 & mask.0 == mask.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stack(masks: [u8; 3], count: u8) -> ControlMaskStack {
        ControlMaskStack {
            masks: masks.map(ControlMask),
            count,
        }
    }

    #[test]
    fn allows_tests_the_top_mask_only() {
        let stack = stack([0x01, 0x06, 0x7F], 2);
        assert!(stack.allows(ControlMask::MOVEMENT));
        assert!(stack.allows(ControlMask(0x06)));
        assert!(!stack.allows(ControlMask::DRAWN));
        assert!(!stack.allows(ControlMask(0x03)));
    }

    #[test]
    fn reset_pushes_all_seven_bits_and_keeps_the_other_masks() {
        let mut stack = stack([0x11, 0x22, 0x33], 3);
        stack.reset();
        assert_eq!(
            (stack.masks, stack.count),
            ([ControlMask::ALL, ControlMask(0x22), ControlMask(0x33)], 1)
        );
    }

    #[test]
    fn push_and_pop_move_the_count_and_a_popped_mask_keeps_its_byte() {
        let mut stack = stack([0, 0, 0], 0);
        stack.push(ControlMask(0x05));
        stack.push(ControlMask(0x06));
        assert_eq!((stack.count, stack.masks[1]), (2, ControlMask(0x06)));
        stack.pop();
        assert_eq!((stack.count, stack.masks[1]), (1, ControlMask(0x06)));
        stack.pop();
        stack.pop();
        assert_eq!(stack.count, 255, "the count wraps at 0");
    }

    #[test]
    #[should_panic(expected = "control mask 3 is beyond the three of the block")]
    fn push_panics_at_three_masks() {
        stack([0; 3], 3).push(ControlMask::DRAWN);
    }

    #[test]
    #[should_panic(expected = "control mask count 0 has no top mask")]
    fn allows_panics_on_an_empty_stack() {
        stack([0x7F; 3], 0).allows(ControlMask::DRAWN);
    }

    #[test]
    #[should_panic(expected = "control mask count 4 has no top mask")]
    fn allows_panics_beyond_the_room() {
        stack([0x7F; 3], 4).allows(ControlMask::DRAWN);
    }
}
