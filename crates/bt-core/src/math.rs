//! Maths used everywhere in the game: vectors, matrices, angles, geometry,
//! splines and the random number generator (ARCHITECTURE §3, §4.11).
//!
//! Ported so far: the RNG ([`rng`]), the float-to-int conversion the
//! original uses ([`float`]) and the scalar helpers ([`scalar`]: clamp,
//! minimum and maximum, angle wrapping, remaps, smoothstep, power,
//! approach).

pub mod float;
pub mod rng;
pub mod scalar;
