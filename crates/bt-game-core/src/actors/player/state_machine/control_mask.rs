//! The control mask stack (`ControlMaskStack`).
//!
//! Declared by wave 4c's step K0-D as an empty file; the plan `4c/g3/control.md` fills it in
//! its own step (nothing is ported here yet).

use crate::actors::player::ControlMask;

/// control T1. +0x48, 4 bytes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ControlMaskStack {
    pub masks: [ControlMask; ControlMaskStack::ROOM], // +0x00
    pub count: u8,                                    // +0x03
}
impl ControlMaskStack {
    pub const ROOM: usize = 3;
}
