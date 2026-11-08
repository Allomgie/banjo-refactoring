//! Spline maths: the evaluators of a path (position and derivative), the
//! arc length of a path segment and the stepping along a path by an arc
//! length.
//!
//! Ported from `overlays/ml/spline.c` (the overlay `mlspline`, a pure maths
//! library with no state): all 16 functions. The path API that picks an
//! evaluator by the point count and the subtype of a path is in
//! [`crate::math::spline_path`].
//!
//! | Original | Rust |
//! |---|---|
//! | `mlspline_entrypoint_0` | [`linear_position`] |
//! | `mlspline_entrypoint_1` | [`linear_position_1d`] |
//! | `mlspline_entrypoint_2` | [`quadratic_position`] |
//! | `mlspline_entrypoint_3` | [`quadratic_position_1d`] |
//! | `mlspline_entrypoint_4` | [`catmull_rom_position`] |
//! | `mlspline_entrypoint_5` | [`b_spline_position`] |
//! | `mlspline_entrypoint_6` | [`linear_derivative`] |
//! | `mlspline_entrypoint_7` | [`quadratic_derivative`] |
//! | `mlspline_entrypoint_8` | [`catmull_rom_derivative`] |
//! | `mlspline_entrypoint_9` | [`catmull_rom_position_1d`] |
//! | `mlspline_entrypoint_10` | [`b_spline_derivative`] |
//! | `func_8080145C_mlspline` | [`speed`] |
//! | `func_80801488_mlspline` | [`integrate_speed`] |
//! | `mlspline_entrypoint_11` | [`arc_length`] |
//! | `mlspline_entrypoint_12` | [`arc_length_limited`] |
//! | `mlspline_entrypoint_13` | [`parameter_after_arc_length`] |
//!
//! # Shape
//!
//! The original passes the control points as a pointer into an `f32[3]`
//! array, with the point count next to it, and returns its results through an
//! output pointer; the evaluators are called through function pointers that
//! the path API returns. The port takes the control points as a slice of
//! [`Vec3`] (the count of the original is the length of the slice) and
//! returns the result. The four kinds of evaluator are the enum
//! [`SplineKind`], with [`SplineKind::position`] and
//! [`SplineKind::derivative`]; the integrator and the stepper take the
//! derivative as a closure `Fn(f32) -> Vec3` where the original takes a
//! function pointer, the points and the count.
//!
//! The parameter `t` of a path runs from 0 to 1 over the whole path. The
//! cubic evaluators (Catmull-Rom and B-spline, with their derivatives) split
//! `t` into a segment and a parameter inside the segment; they need at least
//! four points, as the dispatch of the path API gives them (the first segment
//! reads three points whatever the count, so a shorter slice panics where the
//! original reads the bytes behind the array).
//!
//! # Equivalence decisions
//!
//! - **One function per 3D and 1D pair.** The 1D evaluators
//!   (`mlspline_entrypoint_1`, `_3`, `_9`) compute, for one value, what the
//!   3D evaluators (`_0`, `_2`, `_4`) compute for each of their three
//!   components, with the same operations in the same order (`_0` and `_1`
//!   write the product and the sum in the other operand order, which is the
//!   same value; `t + t` and `2.0 * t` likewise). The port has one function
//!   for the value of one component and calls it per component in the 3D
//!   evaluator; each original stays an entry of the specification and is
//!   compared against its own Rust function.
//! - **The unused count.** `mlspline_entrypoint_0` to `_3`, `_6` and `_7`
//!   take a point count and ignore it. The port omits it.
//! - **`mlspline_entrypoint_6`** is declared to return `int` and has no
//!   `return`; its caller code takes it as `void`. It calls the vector
//!   difference `func_800EFB24` with two arguments, destination and second
//!   point: the third (the first point) is what its own third parameter
//!   still holds in `$a2`. The port passes it explicitly (a finding of
//!   category D in the report) and returns the difference
//!   `points[1] - points[0]`, the derivative of the linear evaluator.
//! - **Writing the output.** The 3D evaluators write the three components
//!   one after the other, often with `out[i] *= t` and `out[i] += ...` on the
//!   (volatile) output. A float stored and read back is the same value
//!   (single precision throughout), so the port computes each component in
//!   a local with the same operations in the same order.
//! - **Float to int.** The segment index is the truncation of the scaled
//!   parameter ([`truncate_to_i32`], R-4.5b); the scaled parameter lies
//!   between 0 and the point count, far inside the `i32` range. In the
//!   stepper ([`parameter_after_arc_length`]) the truncated value is a
//!   parameter that a degenerate path (a derivative of zero length) can send
//!   to infinity: the conversion then stops the game on the console and
//!   panics here.
//! - **Subnormal results (B-10).** The console flushes a subnormal result to
//!   zero, the host keeps it. The report lists what the oracle test shows.
//!
//! # Types
//!
//! [`SplineKind`] is a name for the four evaluators of the original (which
//! it holds as the addresses of the overlay entry points); it models no
//! data of the ROM. The points are [`Vec3`].

use crate::math::float::truncate_to_i32;
use crate::math::scalar::{abs_f32, clamp_f32};
use crate::math::vec3::{self, Vec3};

/// The four kinds of spline that the path API picks from: the position
/// evaluator and its derivative differ per kind.
///
/// The original names each by the entry points of the overlay: linear
/// (`mlspline_entrypoint_0` and `_6`), quadratic (`_2` and `_7`),
/// Catmull-Rom (`_4` and `_8`) and clamped uniform cubic B-spline (`_5` and
/// `_10`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SplineKind {
    /// A straight line between two points.
    Linear,
    /// A quadratic curve through three points.
    Quadratic,
    /// A Catmull-Rom curve through four or more points (the path passes
    /// through them).
    CatmullRom,
    /// A clamped uniform cubic B-spline over four or more points (the path
    /// starts and ends at the first and last point, and is pulled towards the
    /// others).
    BSpline,
}

impl SplineKind {
    /// The position at `t` of the path through `points`.
    pub fn position(self, t: f32, points: &[Vec3]) -> Vec3 {
        match self {
            SplineKind::Linear => linear_position(t, points),
            SplineKind::Quadratic => quadratic_position(t, points),
            SplineKind::CatmullRom => catmull_rom_position(t, points),
            SplineKind::BSpline => b_spline_position(t, points),
        }
    }

    /// The derivative of the position (the direction of travel, not a unit
    /// vector) at `t` of the path through `points`.
    pub fn derivative(self, t: f32, points: &[Vec3]) -> Vec3 {
        match self {
            SplineKind::Linear => linear_derivative(points),
            SplineKind::Quadratic => quadratic_derivative(t, points),
            SplineKind::CatmullRom => catmull_rom_derivative(t, points),
            SplineKind::BSpline => b_spline_derivative(t, points),
        }
    }
}

// ---------------------------------------------------------------------------
// Linear and quadratic
// ---------------------------------------------------------------------------

/// One component of the linear interpolation between `a` and `b`.
fn linear_value(t: f32, a: f32, b: f32) -> f32 {
    (b - a) * t + a
}

/// One component of the quadratic through `a`, `b` and `c` at parameter `t`.
fn quadratic_value(t: f32, a: f32, b: f32, c: f32) -> f32 {
    let mut value = ((c + a) - 2.0 * b) * (t + t) + ((4.0 * b - 3.0 * a) - c);
    value *= t;
    value += a;
    value
}

/// One component of the derivative of the quadratic through `p0`, `p1` and
/// `p2`.
fn quadratic_slope(t: f32, p0: f32, p1: f32, p2: f32) -> f32 {
    let term_a = (p0 - 2.0 * p1 + p2) * (4.0 * t);
    let term_b = 4.0 * p1 - 3.0 * p0 - p2;
    term_a + term_b
}

/// Linear interpolation of two 3D points: `points[0]` at `t = 0`,
/// `points[1]` at `t = 1`; no clamping.
#[doc(alias = "mlspline_entrypoint_0")]
pub fn linear_position(t: f32, points: &[Vec3]) -> Vec3 {
    let (a, b) = (&points[0], &points[1]);
    Vec3::new(
        linear_value(t, a.x, b.x),
        linear_value(t, a.y, b.y),
        linear_value(t, a.z, b.z),
    )
}

/// Linear interpolation of two values.
#[doc(alias = "mlspline_entrypoint_1")]
pub fn linear_position_1d(t: f32, points: &[f32]) -> f32 {
    linear_value(t, points[0], points[1])
}

/// Quadratic interpolation of three 3D points: `points[0]` at `t = 0`,
/// `points[2]` at `t = 1`; no clamping.
#[doc(alias = "mlspline_entrypoint_2")]
pub fn quadratic_position(t: f32, points: &[Vec3]) -> Vec3 {
    let (a, b, c) = (&points[0], &points[1], &points[2]);
    Vec3::new(
        quadratic_value(t, a.x, b.x, c.x),
        quadratic_value(t, a.y, b.y, c.y),
        quadratic_value(t, a.z, b.z, c.z),
    )
}

/// Quadratic interpolation of three values.
#[doc(alias = "mlspline_entrypoint_3")]
pub fn quadratic_position_1d(t: f32, points: &[f32]) -> f32 {
    quadratic_value(t, points[0], points[1], points[2])
}

/// The derivative of the linear evaluator: `points[1] - points[0]`, the same
/// at every `t`.
#[doc(alias = "mlspline_entrypoint_6")]
pub fn linear_derivative(points: &[Vec3]) -> Vec3 {
    let mut derivative = Vec3::ZERO;
    vec3::subtract(&mut derivative, &points[1], &points[0]);
    derivative
}

/// The derivative of [`quadratic_position`] at `t`.
#[doc(alias = "mlspline_entrypoint_7")]
pub fn quadratic_derivative(t: f32, points: &[Vec3]) -> Vec3 {
    let (p0, p1, p2) = (&points[0], &points[1], &points[2]);
    Vec3::new(
        quadratic_slope(t, p0.x, p1.x, p2.x),
        quadratic_slope(t, p0.y, p1.y, p2.y),
        quadratic_slope(t, p0.z, p1.z, p2.z),
    )
}

// ---------------------------------------------------------------------------
// Segments of the paths of more than three points
// ---------------------------------------------------------------------------

/// Where `t` lies on a path of four or more points, and which control points
/// the segment uses (`first` is the index of its first control point).
#[derive(Debug, Clone, Copy)]
enum Segment {
    /// The first segment: control points 0, 1 and 2.
    Start,
    /// `t = 1` exactly: the end of the path (the last point, or the slope
    /// between the last two points).
    End { first: usize },
    /// The last segment before the end: three control points from `first`.
    Triple { first: usize },
    /// An inner segment: four control points from `first`.
    Quad { first: usize },
}

/// Splits the parameter: `t` is clamped to 0..1 and scaled to the number of
/// intervals of the path (`count - 1`); the integer part picks the segment,
/// the fraction is the parameter inside it.
fn locate(t: f32, count: usize) -> (Segment, f32) {
    let count = count as i32;
    let last = count - 1;
    let scaled = clamp_f32(t, 0.0, 1.0) * last as f32;
    let index = truncate_to_i32(scaled);
    let local_t = scaled - index as f32;
    if index == 0 {
        return (Segment::Start, local_t);
    }
    let first = index - 1;
    let segment = if count == first + 2 {
        Segment::End {
            first: first as usize,
        }
    } else if count == first + 3 {
        Segment::Triple {
            first: first as usize,
        }
    } else {
        Segment::Quad {
            first: first as usize,
        }
    };
    (segment, local_t)
}

/// One component of the Catmull-Rom position; `at(i)` is that component of
/// control point `i`.
fn catmull_rom_value(segment: Segment, t: f32, at: impl Fn(usize) -> f32) -> f32 {
    match segment {
        Segment::Start => {
            let (p0, p1, p2) = (at(0), at(1), at(2));
            let mut value =
                ((p2 - p0) * 0.5 + (p0 - p1) * 1.5) * t + ((2.0 * p1 - p2 * 0.5) - 1.5 * p0);
            value *= t;
            value += (p1 - p0) * 0.5;
            value *= t;
            value += p0;
            value
        }
        Segment::End { first } => at(first + 1),
        Segment::Triple { first } => {
            let (p0, p1, p2) = (at(first), at(first + 1), at(first + 2));
            let mut value = ((p2 - p0) * 0.5 + (p1 - p2) * 1.5) * t + (p0 - p1 * 2.5 + p2 * 1.5);
            value *= t;
            value += (p2 - p0) * 0.5;
            value *= t;
            value += p1;
            value
        }
        Segment::Quad { first } => {
            let (p0, p1, p2, p3) = (at(first), at(first + 1), at(first + 2), at(first + 3));
            let mut value =
                ((p3 - p0) * 0.5 + (p1 - p2) * 1.5) * t + ((p0 - p1 * 2.5 + 2.0 * p2) - p3 * 0.5);
            value *= t;
            value += (p2 - p0) * 0.5;
            value *= t;
            value += p1;
            value
        }
    }
}

/// One component of the derivative of the Catmull-Rom position.
fn catmull_rom_slope(segment: Segment, t: f32, at: impl Fn(usize) -> f32) -> f32 {
    match segment {
        Segment::Start => {
            let (a, b, c) = (at(0), at(1), at(2));
            let mut value = ((a - b) * 4.5 + 1.5 * (c - a)) * t + ((4.0 * b - c) - 3.0 * a);
            value *= t;
            value += 0.5 * (b - a);
            value
        }
        Segment::End { first } => (at(first + 1) - at(first)) * 0.5,
        Segment::Triple { first } => {
            let (a, b, c) = (at(first), at(first + 1), at(first + 2));
            let mut value = ((b - c) * 4.5 + 1.5 * (c - a)) * t + (((a + a) - 5.0 * b) + 3.0 * c);
            value *= t;
            value += 0.5 * (c - a);
            value
        }
        Segment::Quad { first } => {
            let (a, b, c, d) = (at(first), at(first + 1), at(first + 2), at(first + 3));
            let mut value =
                ((b - c) * 4.5 + 1.5 * (d - a)) * t + ((((a + a) - 5.0 * b) + 4.0 * c) - d);
            value *= t;
            value += 0.5 * (c - a);
            value
        }
    }
}

/// One component of the clamped cubic B-spline position.
fn b_spline_value(segment: Segment, t: f32, at: impl Fn(usize) -> f32) -> f32 {
    match segment {
        Segment::Start => {
            let (p0, p1, p2) = (at(0), at(1), at(2));
            let mut value = ((p2 - p0) * 0.16666667 - (p1 - p0) * 0.5) * t + (p1 - p0) * 0.5;
            value *= t;
            value += (p1 - p0) * 0.5;
            value *= t;
            value += (p0 * 5.0 + p1) * 0.16666667;
            value
        }
        Segment::End { first } => at(first + 1),
        Segment::Triple { first } => {
            let (p0, p1, p2) = (at(first), at(first + 1), at(first + 2));
            let sum = p0 + p2;
            let mut value = ((p2 - p0) * 0.16666667 + (p1 - p2) * 0.5) * t + (sum * 0.5 - p1);
            value *= t;
            value += (p2 - p0) * 0.5;
            value *= t;
            value += sum * 0.16666667 + p1 * 0.6666667;
            value
        }
        Segment::Quad { first } => {
            let (p0, p1, p2, p3) = (at(first), at(first + 1), at(first + 2), at(first + 3));
            let mut value = ((p3 - p0) * 0.16666667 + (p1 - p2) * 0.5) * t;
            value += (p0 + p2) * 0.5 - p1;
            value *= t;
            value += (p2 - p0) * 0.5;
            value *= t;
            value += (p0 + p2) * 0.16666667 + p1 * 0.6666667;
            value
        }
    }
}

/// One component of the derivative of the clamped cubic B-spline position.
fn b_spline_slope(segment: Segment, t: f32, at: impl Fn(usize) -> f32) -> f32 {
    match segment {
        Segment::Start => {
            let (p0, p1, p2) = (at(0), at(1), at(2));
            let slope = p1 - p0;
            let mut value = ((((p2 - p0) * 0.5) - ((p1 - p0) * 1.5)) * t) + slope;
            value *= t;
            value += (p1 - p0) * 0.5;
            value
        }
        Segment::End { first } => (at(first + 1) - at(first)) * 0.5,
        Segment::Triple { first } => {
            let (p0, p1, p2) = (at(first), at(first + 1), at(first + 2));
            let slope = (p2 - p0) * 0.5;
            let mut value = ((((p1 - p2) * 1.5) + slope) * t) + ((p0 + p2) - (p1 + p1));
            value *= t;
            value += slope;
            value
        }
        Segment::Quad { first } => {
            let (p0, p1, p2, p3) = (at(first), at(first + 1), at(first + 2), at(first + 3));
            let mut value = ((((p3 - p0) * 0.5) + ((p1 - p2) * 1.5)) * t) + ((p0 + p2) - (p1 + p1));
            value *= t;
            value += (p2 - p0) * 0.5;
            value
        }
    }
}

/// Applies a per-component evaluator to the x, y and z of the points.
fn per_component(points: &[Vec3], evaluate: impl Fn(&dyn Fn(usize) -> f32) -> f32 + Copy) -> Vec3 {
    Vec3::new(
        evaluate(&|i| points[i].x),
        evaluate(&|i| points[i].y),
        evaluate(&|i| points[i].z),
    )
}

// ---------------------------------------------------------------------------
// Catmull-Rom and B-spline
// ---------------------------------------------------------------------------

/// The Catmull-Rom position along a path of four or more points; `t` is
/// clamped to 0..1 (0 is the first point, 1 the last).
///
/// The curve passes through every control point, and the first segment is
/// the curve of the first three points. At `t = 1` the result is the last
/// point itself.
#[doc(alias = "mlspline_entrypoint_4")]
pub fn catmull_rom_position(t: f32, points: &[Vec3]) -> Vec3 {
    let (segment, t) = locate(t, points.len());
    per_component(points, |at| catmull_rom_value(segment, t, at))
}

/// [`catmull_rom_position`] for a path of values.
#[doc(alias = "mlspline_entrypoint_9")]
pub fn catmull_rom_position_1d(t: f32, points: &[f32]) -> f32 {
    let (segment, t) = locate(t, points.len());
    catmull_rom_value(segment, t, |i| points[i])
}

/// The derivative of [`catmull_rom_position`] with respect to `t` inside the
/// segment (not scaled by the number of segments).
#[doc(alias = "mlspline_entrypoint_8")]
pub fn catmull_rom_derivative(t: f32, points: &[Vec3]) -> Vec3 {
    let (segment, t) = locate(t, points.len());
    per_component(points, |at| catmull_rom_slope(segment, t, at))
}

/// The clamped uniform cubic B-spline position along a path of four or more
/// points; `t` is clamped to 0..1. The curve starts at a point near the
/// first control point (one sixth of the way towards the second), and ends
/// at the last one.
#[doc(alias = "mlspline_entrypoint_5")]
pub fn b_spline_position(t: f32, points: &[Vec3]) -> Vec3 {
    let (segment, t) = locate(t, points.len());
    per_component(points, |at| b_spline_value(segment, t, at))
}

/// The derivative of [`b_spline_position`] with respect to `t` inside the
/// segment.
#[doc(alias = "mlspline_entrypoint_10")]
pub fn b_spline_derivative(t: f32, points: &[Vec3]) -> Vec3 {
    let (segment, t) = locate(t, points.len());
    per_component(points, |at| b_spline_slope(segment, t, at))
}

// ---------------------------------------------------------------------------
// Arc length and stepping
// ---------------------------------------------------------------------------

/// The speed at `t`: the length of the derivative vector.
#[doc(alias = "func_8080145C_mlspline")]
pub fn speed(t: f32, derivative: &impl Fn(f32) -> Vec3) -> f32 {
    vec3::length(&derivative(t))
}

/// The integral of the speed from `lo` to `hi` by the composite Simpson rule,
/// refined (the number of panels doubles) until the relative change is at most
/// `tolerance` or the number of panels reaches `max_iterations`. `count` is the
/// number of control points of the path: a path of four or more points
/// multiplies the result by `count - 1` (the speed is per segment).
///
/// The result is signed: negative for `hi < lo`.
#[doc(alias = "func_80801488_mlspline")]
pub fn integrate_speed(
    count: i32,
    lo: f32,
    hi: f32,
    max_iterations: i32,
    tolerance: f32,
    derivative: &impl Fn(f32) -> Vec3,
) -> f32 {
    let mut panels: i32 = 1;
    let h = hi - lo;
    let mut h6 = h * 0.166_666_66;
    let speed_lo = speed(lo, derivative);
    let speed_ends = speed(hi, derivative) + speed_lo;
    let mut speed_sum = 0.0f32;
    let mut half = h * 0.5;
    let mut speed_mid = speed(lo + half, derivative);
    let mut simpson = (2.0 * speed_sum + speed_ends + 4.0 * speed_mid) * h6;
    let mut previous = simpson + simpson;
    while panels < max_iterations
        && 0.0 < abs_f32(simpson)
        && tolerance < abs_f32((simpson - previous) / simpson)
    {
        let doubled = panels.wrapping_mul(2);
        h6 *= 0.5;
        speed_sum += speed_mid;
        half *= 0.5;
        previous = simpson;
        panels = doubled;
        speed_mid = 0.0;
        let mut i = 1;
        while i < panels.wrapping_mul(2) {
            speed_mid += speed(i as f32 * half + lo, derivative);
            i += 2;
        }
        simpson = (2.0 * speed_sum + speed_ends + 4.0 * speed_mid) * h6;
    }
    if count >= 4 {
        simpson *= (count - 1) as f32;
    }
    simpson
}

/// The length of the path between `lo` and `hi`: the absolute value of
/// [`integrate_speed`] with a limit of 2048 panels and a tolerance of 0.001.
#[doc(alias = "mlspline_entrypoint_11")]
pub fn arc_length(count: i32, lo: f32, hi: f32, derivative: &impl Fn(f32) -> Vec3) -> f32 {
    abs_f32(integrate_speed(count, lo, hi, 0x800, 0.001, derivative))
}

/// [`arc_length`] with the limit of panels given by the caller.
#[doc(alias = "mlspline_entrypoint_12")]
pub fn arc_length_limited(
    count: i32,
    lo: f32,
    hi: f32,
    max_iterations: i32,
    derivative: &impl Fn(f32) -> Vec3,
) -> f32 {
    abs_f32(integrate_speed(
        count,
        lo,
        hi,
        max_iterations,
        0.001,
        derivative,
    ))
}

/// The parameter that lies `arc_len` further along the path than `start_t`
/// (further back for a negative length), found by Newton's method on the
/// integral of the speed: at most ten rounds, each ending when the integral
/// is within 0.01 of the length or the correction is below 0.000001. A
/// length below 0.01 returns `start_t` at once.
///
/// `loop_t` is the parameter where the path closes on itself ([`crate::math::spline_path::loop_parameter`]),
/// or 1.0 for a path that does not loop: the stepping then stops at the end
/// (the parameter is 1.0 or 0.0) instead of continuing from `loop_t` on the
/// other side. `count` is the number of control points, for
/// [`integrate_speed`] and the scale of the first guess.
///
/// The accuracy test compares the signed integral with `|arc_len|`, so a
/// negative length never passes it and runs until the correction is small or
/// the rounds are used up (as in the original, DEVIATIONS §1).
///
/// # Panics
///
/// When a wrap at the loop point converts a parameter outside the `i32` range
/// ([`truncate_to_i32`]; an infinite first step on a path whose derivative is
/// zero at `start_t`, DEVIATIONS §1).
#[doc(alias = "mlspline_entrypoint_13")]
pub fn parameter_after_arc_length(
    count: i32,
    start_t: f32,
    arc_len: f32,
    loop_t: f32,
    derivative: &impl Fn(f32) -> Vec3,
) -> f32 {
    if abs_f32(arc_len) < 0.01 {
        return start_t;
    }
    let segments = (if count >= 4 { count - 1 } else { 1 }) as f32;
    // Newton's step for `length` at the parameter `t`: the length divided by
    // the speed there, scaled to the parameter of the whole path.
    let newton_step = |length: f32, t: f32| length / (speed(t, derivative) * segments);
    let integral = |from: f32, to: f32| integrate_speed(count, from, to, 0x400, 0.01, derivative);
    let first_step = newton_step(arc_len, start_t);
    let path = ArcPath {
        start_t,
        loop_t,
        arc_len,
        forward: 0.0 < first_step,
    };
    let target = abs_f32(arc_len);

    let mut guess = start_t + first_step;
    let mut t = guess;
    for _ in 0..10 {
        let reach = path.reach(guess, &integral);
        t = reach.t;
        if !reach.ran_out && abs_f32(reach.length - target) > 0.01 {
            let correction = newton_step(reach.length - arc_len, t);
            if abs_f32(correction) < 0.000_001 {
                break;
            }
            guess = path.unwrap_past_start(t - correction);
        } else {
            break;
        }
    }
    t
}

/// The direction and the loop of a [`parameter_after_arc_length`] search.
struct ArcPath {
    start_t: f32,
    /// The parameter where the path closes on itself; 1.0 for an open path.
    loop_t: f32,
    /// The signed length to go.
    arc_len: f32,
    /// Whether the search steps towards larger parameters.
    forward: bool,
}

/// A guess of [`ArcPath::reach`], moved onto the path, and the signed path
/// length from the start to it.
struct Reach {
    t: f32,
    length: f32,
    /// The guess lay beyond the end of an open path, which is shorter than
    /// the length to go: the search ends on the end.
    ran_out: bool,
}

impl ArcPath {
    fn is_open(&self) -> bool {
        self.loop_t == 1.0
    }

    /// Puts the guess `t` on the path (on the end of an open path, or wrapped
    /// across the loop point) and measures the signed length from the start
    /// to it, across the loop point if the guess wrapped.
    fn reach(&self, t: f32, integral: &impl Fn(f32, f32) -> f32) -> Reach {
        let (start, loop_t) = (self.start_t, self.loop_t);
        let plain = |t: f32| Reach {
            t,
            length: integral(start, t),
            ran_out: false,
        };
        // On the end of an open path (t is 1.0 or 0.0).
        let end = |t: f32| {
            let length = integral(start, t);
            let ran_out = if self.forward {
                length < self.arc_len
            } else {
                self.arc_len < length
            };
            Reach { t, length, ran_out }
        };
        if self.forward {
            if 1.0 <= t {
                if self.is_open() {
                    end(1.0)
                } else {
                    // Past the end: continue from the loop point.
                    let t = fraction(t + loop_t);
                    let to_end = integral(start, 1.0);
                    Reach {
                        t,
                        length: to_end + integral(loop_t, t),
                        ran_out: false,
                    }
                }
            } else {
                plain(t)
            }
        } else if self.is_open() {
            if t < 0.0 { end(0.0) } else { plain(t) }
        } else if t < loop_t {
            // Before the loop point: continue back from the end.
            let t = fraction(t - loop_t) + 1.0;
            let to_loop = integral(start, loop_t);
            Reach {
                t,
                length: to_loop + integral(1.0, t),
                ran_out: false,
            }
        } else {
            plain(t)
        }
    }

    /// A Newton correction that went back past the start moves to the other
    /// side of the loop by the looped part `1.0 - loop_t` (nothing for an open
    /// path).
    fn unwrap_past_start(&self, t: f32) -> f32 {
        if self.forward {
            if t < self.start_t {
                return t + (1.0 - self.loop_t);
            }
        } else if self.start_t < t {
            return t - (1.0 - self.loop_t);
        }
        t
    }
}

/// The part of `t` after the decimal point, with the sign of `t`.
///
/// # Panics
///
/// If `t` is outside the `i32` range ([`truncate_to_i32`]).
fn fraction(t: f32) -> f32 {
    t - truncate_to_i32(t) as f32
}

#[cfg(test)]
mod tests {
    use super::*;

    fn path() -> Vec<Vec3> {
        vec![
            Vec3::new(0.0, 0.0, 0.0),
            Vec3::new(10.0, 0.0, 0.0),
            Vec3::new(20.0, 5.0, 0.0),
            Vec3::new(30.0, 5.0, 10.0),
            Vec3::new(40.0, 0.0, 10.0),
            Vec3::new(50.0, 0.0, 0.0),
        ]
    }

    #[test]
    fn linear_and_quadratic_hit_their_end_points() {
        let points = path();
        assert_eq!(linear_position(0.0, &points), points[0]);
        assert_eq!(linear_position(1.0, &points), points[1]);
        assert_eq!(linear_position(0.5, &points), Vec3::new(5.0, 0.0, 0.0));
        assert_eq!(quadratic_position(0.0, &points), points[0]);
        assert_eq!(quadratic_position(1.0, &points), points[2]);
        assert_eq!(linear_position_1d(0.25, &[2.0, 6.0]), 3.0);
        assert_eq!(quadratic_position_1d(1.0, &[1.0, 7.0, 4.0]), 4.0);
    }

    #[test]
    fn catmull_rom_passes_through_the_control_points() {
        let points = path();
        let last = points.len() - 1;
        for (i, point) in points.iter().enumerate() {
            let at = catmull_rom_position(i as f32 / last as f32, &points);
            assert!((at.x - point.x).abs() < 1e-3, "{i}: {at:?} vs {point:?}");
            assert!((at.y - point.y).abs() < 1e-3);
            assert!((at.z - point.z).abs() < 1e-3);
        }
        assert_eq!(catmull_rom_position(1.0, &points), points[last]);
        assert_eq!(catmull_rom_position(7.0, &points), points[last]);
        assert_eq!(catmull_rom_position(-1.0, &points), points[0]);
    }

    #[test]
    fn the_one_dimensional_curve_is_the_x_of_the_three_dimensional_one() {
        let points = path();
        let xs: Vec<f32> = points.iter().map(|p| p.x).collect();
        for step in 0..=20 {
            let t = step as f32 / 20.0;
            assert_eq!(
                catmull_rom_position_1d(t, &xs),
                catmull_rom_position(t, &points).x
            );
        }
    }

    #[test]
    fn b_spline_starts_a_sixth_towards_the_second_point_and_ends_at_the_last() {
        let points = path();
        let start = b_spline_position(0.0, &points);
        assert!((start.x - 10.0 / 6.0).abs() < 1e-5);
        assert_eq!(b_spline_position(1.0, &points), points[5]);
    }

    #[test]
    fn derivatives_follow_the_positions() {
        let points = path();
        let segments = points.len() as f32 - 1.0;
        for kind in [SplineKind::CatmullRom, SplineKind::BSpline] {
            // Inside a segment, the position changes by derivative * dt.
            for t in [0.1f32, 0.35, 0.5, 0.7, 0.9] {
                let dt = 1.0e-3;
                let ahead = kind.position(t + dt, &points);
                let behind = kind.position(t - dt, &points);
                let slope = kind.derivative(t, &points);
                // The derivative is per segment, the position per path.
                let per_path = (ahead.x - behind.x) / (2.0 * dt);
                assert!(
                    (per_path - slope.x * segments).abs() < 0.5,
                    "{kind:?} at {t}"
                );
            }
        }
        let triple = &points[..3];
        assert_eq!(
            SplineKind::Linear.derivative(0.3, &points),
            Vec3::new(10.0, 0.0, 0.0)
        );
        let slope = quadratic_derivative(0.0, triple);
        assert_eq!(slope, Vec3::new(20.0, -5.0, 0.0));
    }

    #[test]
    fn the_arc_length_of_a_straight_path_is_its_length() {
        let points = [Vec3::new(0.0, 0.0, 0.0), Vec3::new(30.0, 40.0, 0.0)];
        let derivative = |t| SplineKind::Linear.derivative(t, &points);
        let whole = arc_length(2, 0.0, 1.0, &derivative);
        assert!((whole - 50.0).abs() < 1e-3);
        assert!((arc_length(2, 0.25, 0.75, &derivative) - 25.0).abs() < 1e-3);
        // Signed integral, absolute length.
        assert!(integrate_speed(2, 1.0, 0.0, 0x800, 0.001, &derivative) < 0.0);
        assert!((arc_length(2, 1.0, 0.0, &derivative) - 50.0).abs() < 1e-3);
    }

    #[test]
    fn stepping_by_an_arc_length_inverts_the_arc_length() {
        let points = path();
        let derivative = |t| SplineKind::CatmullRom.derivative(t, &points);
        let count = points.len() as i32;
        let end = parameter_after_arc_length(count, 0.2, 30.0, 1.0, &derivative);
        let travelled = arc_length(count, 0.2, end, &derivative);
        assert!((travelled - 30.0).abs() < 0.1, "{travelled}");
        let back = parameter_after_arc_length(count, 0.8, -30.0, 1.0, &derivative);
        assert!(back < 0.8);
        // A short length stays where it is; past the end, the path stops.
        assert_eq!(
            parameter_after_arc_length(count, 0.2, 0.005, 1.0, &derivative),
            0.2
        );
        assert_eq!(
            parameter_after_arc_length(count, 0.9, 1.0e4, 1.0, &derivative),
            1.0
        );
    }
}
