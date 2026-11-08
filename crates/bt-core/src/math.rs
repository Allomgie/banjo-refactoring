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
//!
//! The matrices ([`matrix`]: the 4×4 transforms of points, directions and
//! 4-vectors, the rotation about an axis, scale, translation and identity
//! matrices, the product, the copy and the Euler angles) and the colours
//! ([`color`]: RGB and RGBA colours as bytes and as `i32` channels, with the
//! copies, conversions, scaling, clamping, blends and comparisons) come from
//! the two halves of the TU `core2/1ECBCC0.c`.
//!
//! The quaternions ([`quaternion`]: copy, conjugate, comparison, identity,
//! product, conversion to rotation matrices and from Euler angles in degrees,
//! spherical interpolation, and the library's hand-written assembly unit
//! `core2/1EB2C90`).
//!
//! The matrix stack ([`matrix_stack`]: the stack of 4×4 matrices of
//! `core1/mlmtx.c` with its push, pop, reset, translation, rotation and scale
//! operations, the transforms of points, directions and boxes by the top
//! matrix, and the composite placement helpers, and the six functions of the
//! hand-written assembly unit `core1/mtx_asm.s` that work on it).
//!
//! The piecewise-linear curve lookup ([`curve_lookup`]: the value of a table
//! of points at any position, by a binary search and a clamped remap) and the
//! phase oscillator of the bobbing actors ([`wave`]: a struct with an eased
//! speed, a sine remap into a range and a test for the phase passing a
//! fraction of the period, from the overlay `overlays/ml/wave.c`).
//!
//! The splines: the evaluators of the overlay `mlspline` ([`spline`]: linear,
//! quadratic, Catmull-Rom and B-spline positions and their derivatives, the
//! arc length by Simpson integration and the stepping along a path by an arc
//! length) and the path API of `core2/1EA1270.c` on top of them
//! ([`spline_path`]: the evaluator of a path, position and direction angles at
//! a parameter, lengths and distances along a path, the parameter of a point,
//! the loop point).
//!
//! The helpers from nine translation units that the camera, collision and
//! world code share: the motion towards a target ([`motion`]: the
//! trapezoidal motion profile, the damped spring, and the angular, scalar and
//! 2D approach built on them) and small spatial helpers ([`spatial`]: the
//! look-at rotation, a point behind a position, point-to-line and
//! sphere-to-segment tests, the farthest box corner along a direction, the
//! rounding-down division of integer bounds, the crossing of a segment with a
//! plane, the zeroing of a vector).

pub mod angle;
pub mod color;
pub mod curve_lookup;
pub mod float;
pub mod geometry;
pub mod matrix;
pub mod matrix_stack;
pub mod motion;
pub mod quaternion;
pub mod rng;
pub mod scalar;
pub mod spatial;
pub mod spline;
pub mod spline_path;
pub mod trig;
pub mod vec2;
pub mod vec3;
pub mod wave;
