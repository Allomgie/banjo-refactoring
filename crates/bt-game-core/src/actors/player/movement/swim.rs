//! Swimming (`Swim`).
//!
//! Declared by wave 4c's step K0-D as an empty file; the plan `4c/g4/movement_flight.md` fills it in
//! its own step (nothing is ported here yet).

/// T3. +0x134.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Swim {
    pub speed: f32,
    pub decay: f32,
}
