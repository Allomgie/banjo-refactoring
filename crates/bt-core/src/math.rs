//! Maths used everywhere in the game: vectors, matrices, angles, geometry,
//! splines and the random number generator (ARCHITECTURE §3, §4.11).
//!
//! Ported so far: the RNG ([`rng`]) and the float-to-int conversion the
//! original uses ([`float`]).

pub mod float;
pub mod rng;
