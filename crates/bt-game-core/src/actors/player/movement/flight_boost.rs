//! The flight boost (`FlightBoost`).
//!
//! Declared by wave 4c's step K0-D as an empty file; the plan `4c/g4/movement_flight.md` fills it in
//! its own step (nothing is ported here yet).

/// T2. +0x24.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FlightBoost {
    pub enabled: u8,
    pub waiting: f32,
    pub timers: [f32; 5],
}
