//! The control mask stack (`ControlMaskStack`, `core2/1E6B700.c`).
//!
//! The block at +0x48 of a player: three masks and their count. The lifecycle and others test the
//! top mask per part of the update. This step (4c K0-a) ports the test [`ControlMaskStack::allows`]
//! (`func_80091E80`); the reset, push and pop belong to later steps.
//!
//! Equivalence decisions:
//!
//! * With an empty stack the original reads the byte before the block; the port panics (R-4.11).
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
