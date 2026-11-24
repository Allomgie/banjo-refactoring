//! The control locks (`ControlLocks`).
//!
//! Declared by wave 4c's step K0-D as an empty file; the plan `4c/g3/control.md` fills it in
//! its own step (nothing is ported here yet).

use crate::actors::player::ControlLock;
use bt_core::math::vec3::Vec3;

/// control T3. +0xF0, 0x84 bytes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ControlLocks {
    pub requests: [ControlLockRequest; ControlLocks::ROOM], // +0x00
    pub count: u8,                                          // +0x80
    pub announced: ControlLock,                             // +0x81
}
impl ControlLocks {
    pub const ROOM: usize = 8;
}

/// control T3. One request of the control locks (0x10 bytes).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ControlLockRequest {
    pub kind: ControlLock, // +0x00
    pub has_target: bool,  // +0x01 [O1]
    pub target: Vec3,      // +0x04
}
