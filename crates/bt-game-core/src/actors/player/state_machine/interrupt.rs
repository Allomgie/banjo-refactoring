//! The interrupt's arguments and its deferred queue (`Interrupt`).
//!
//! Declared by wave 4c's step K0-D as an empty file; the plan `4c/g3/interrupt.md` fills it in
//! its own step (nothing is ported here yet).

use crate::actors::player::InterruptArgs;
use crate::actors::player::QueuedInterrupt;

/// interrupt T1. +0xC0, 0xF0 bytes.
#[derive(Clone, Debug, PartialEq)]
pub struct Interrupt {
    pub args: InterruptArgs, // +0x00
    /// +0x24: no function of the group reads or writes it (interrupt §3).
    pub unknown_24: u32,
    pub queue: [QueuedInterrupt; Interrupt::QUEUE_ROOM], // +0x28
}
impl Interrupt {
    pub const QUEUE_ROOM: usize = 5;
}
