//! Maths used everywhere in the game: vectors, matrices, angles, geometry,
//! splines and the random number generator (ARCHITECTURE §3, §4.11).
//!
//! Ported so far: the RNG ([`rng`]), the float-to-int conversion the
//! original uses ([`float`]) and the scalar helpers ([`scalar`]: clamp,
//! minimum and maximum, angle wrapping, remaps, smoothstep, power,
//! approach, and the float helpers of the assembly unit `core2/1ECB9F0`:
//! absolute value, sign, dead zones, NaN test and classification).

pub mod float;
pub mod rng;
pub mod scalar;
