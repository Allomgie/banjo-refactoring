//! The pair's block and the split-off, rejoin and partner functions.
//!
//! Declared by wave 4c's step K0-D as an empty file; the plan `4c/g1/duo.md` fills it in
//! its own step (nothing is ported here yet).

use crate::actors::player::DuoState;
use bt_core::math::vec3::Vec3;

/// T20 (duo). The pair's block (+0x58, 0x14 bytes).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Duo {
    /// +0x00 (T25) \[O2\].
    pub state: DuoState,
    /// +0x01: a meeting point was given (set with the point and the yaw by the state
    /// machine's answers) [O1: `_baduo_entrypoint_10` stores the low byte of its argument]. (P)
    pub meeting_requested: u8,
    /// +0x02: 1 when split, 0 when together [O1: `_baduo_entrypoint_11` stores the low byte]. (P)
    pub apart: u8,
    /// +0x03: padding (O10).
    pub padding_03: u8,
    /// +0x04.
    pub meeting_yaw: f32,
    /// +0x08.
    pub meeting_point: Vec3,
}

/// T21. The four ways a second player leaves the first (4c's `SplitOff`, kept).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SplitOff {
    ClockworkKazooie,
    Partner,
    Mumbo,
    GoldenGoliath,
}
