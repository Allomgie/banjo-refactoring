//! The clockwork Kazooie's egg fuse block (`ClockworkEggFuse`).
//!
//! Declared by wave 4c's step K0-D as an empty file; the plan `4d/INTERFACE.md` fills it in
//! its own step (nothing is ported here yet).

pub mod states;

/// T1. +0x10, `BaBabyKaz` (8 bytes, `ba/bykaz.c`): the clockwork Kazooie egg.
/// Owner: group T2. Read by S5 (first person) and by 4c through the methods below.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ClockworkEggFuse {
    /// +0x00: stored by `_bababykaz_entrypoint_10` (the low byte of its `int`), handed out by entry point 4 \[O1: a number, not a flag\].
    pub unknown_00: u8,
    /// +0x01: stored by `_bababykaz_entrypoint_7` (0 or 1 from every caller found), handed out by entry point 3 as a number \[O1\].
    pub unknown_01: u8,
    /// +0x04: the seconds left on the fuse.
    pub seconds_left: f32,
}
