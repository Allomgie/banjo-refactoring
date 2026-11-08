//! Maths used everywhere in the game: vectors, matrices, angles, geometry,
//! splines and the random number generator (ARCHITECTURE §3, §4.11).
//!
//! Ported so far: the RNG ([`rng`]), the float-to-int conversion the
//! original uses ([`float`]), the scalar helpers ([`scalar`]: clamp,
//! minimum and maximum, angle wrapping, remaps, smoothstep, power,
//! approach, and the float helpers of the assembly unit `core2/1ECB9F0`:
//! absolute value, sign, dead zones, NaN test and classification) and the
//! angle helpers ([`trig`]: normalising angles, sine and cosine from the
//! game's sine table, tangent, arcsine, arccosine and the angle of a
//! vector), and the vector library ([`vec3`]: vectors of `f32`, `i32` and
//! `i16`, their arithmetic and conversions, products, lengths and distances,
//! normalising, directions from angles and rotations).
//!
//! Also ported: the angle functions ([`angle`]: pitch and yaw of vectors and
//! between points, angle differences, turning towards a target, the pitch and
//! roll on a slope), the geometry helpers ([`geometry`]: lerp, containment
//! tests of boxes, spheres, circles and cylinders, closest points on lines,
//! segments and triangles, projection onto a plane, ray and segment
//! intersections, a cone test) and the vectors of two components ([`vec2`]:
//! cross product, unit vector from an angle, length and its octagonal
//! approximation, difference, perpendicular).

pub mod angle;
pub mod float;
pub mod geometry;
pub mod matrix;
pub mod rng;
pub mod scalar;
pub mod trig;
pub mod vec2;
pub mod vec3;
