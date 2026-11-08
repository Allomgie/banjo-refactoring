//! Small spatial helpers on points, segments, planes, boxes and directions
//! that the camera, the collision and the world code share.
//!
//! Ports eight functions of six translation units of the decomp
//! (`dd255b2`), the parts of the mapping's `bt_core::math` target that no
//! other math module covers:
//!
//! | Original | TU | Rust |
//! |---|---|---|
//! | `func_800A516C` | `core2/1E7E9A0.c` | [`look_rotation`] |
//! | `func_800A5430` | `core2/1E7EC10.c` | [`point_behind`] |
//! | `func_800AADEC` | `core2/1E83B90.c` | [`is_point_near_line`] |
//! | `func_800AAEF4` | `core2/1E83B90.c` | [`sphere_may_touch_segment`] |
//! | `func_800E36D0` | `core2/1EBCFC0.c` | [`farthest_corner_distance`] |
//! | `func_800E37E8` | `core2/1EBCFC0.c` | [`divide_bounds_down`] |
//! | `func_801115C8` | `core2/1EE9AB0.c` | [`segment_plane_crossing`] |
//! | `func_80115F98` | `core2/1EEF790.c` | [`clear_vec3`] |
//!
//! The other functions of those translation units belong to the camera, the
//! collision queries, the viewport, the music controller and the dynamic
//! camera, and are ported with their own modules; `func_800FF060` and the
//! other approach helpers of the same units are in [`crate::math::motion`].
//!
//! All arithmetic is `f32` in the order and grouping of the original
//! (R-4.5a). Vectors are the types of [`crate::math::vec3`]; the functions
//! that write a vector take the destination as `&mut`.
//!
//! # Equivalence decisions
//!
//! - **Types of the original.** `func_800A5430` takes its angle pair as
//!   `s32 angles[2]`, but passes the two words on to `func_800EF4E4`, whose
//!   angles are `f32`; the words are floats (the function has no caller in
//!   the decomp, so the types were never exercised). Its pointer arguments
//!   `unk_0` (the base vector) and `unk_1` (the destination) are an `s32`
//!   and an `unsigned int`. `func_800AAEF4` is called with `s32 *` for the
//!   two segment ends in `core2/1EC3810.c`; they are `f32` vectors.
//!   `func_800E37E8` is an implicit-`int` function without a `return`; the
//!   port returns nothing. `func_80115F98` is a K&R function declared `int`
//!   without a `return` (its callers ignore the value); the port returns
//!   nothing.
//! - **Return values.** `func_800AADEC`, `func_800AAEF4` and
//!   `func_801115C8` return 0 or 1; they are `bool` and `Option<f32>`
//!   (the crossing fraction, which the original writes through a pointer only
//!   when there is a crossing). `func_800E36D0` returns the `int` conversion
//!   of a float and is `i32`.
//! - **Merges.** `func_80115F98` computes what [`vec3::clear`]
//!   (`func_800EFD24`) computes. The port keeps it as the one-line wrapper
//!   [`clear_vec3`], because the module of `vec3` is verified and not edited
//!   here; the alias can move to `vec3::clear` when the modules are next
//!   touched (listed in the findings report).
//! - **Float to int.** [`farthest_corner_distance`] converts a float to
//!   `i32` with [`truncate_to_i32`], which panics where the console stops the
//!   game (R-4.5b); [`look_rotation`] reaches the same trap through the angle
//!   functions, and [`point_behind`] through the rotation.
//! - **Integer division.** [`divide_bounds_down`] divides with Rust's `/`,
//!   which panics for a zero divisor and for `i32::MIN / -1`, where the
//!   original's code is guarded by the compiler's `break 7` and `break 6`
//!   and stops the game too.
//! - **Subnormal results (B-10).** The console flushes a subnormal result to
//!   zero and the host keeps it; `docs/DEVIATIONS.md` §5 lists the functions
//!   for which the specification finds a difference, with their
//!   reachability.
//! - **NaN and subnormal operands (B-7)** stop the game on the console; the
//!   Rust code computes a value. They cannot arise from arithmetic in a
//!   running game (category A of the findings report).

use crate::math::angle::pitch_and_yaw_between_points;
use crate::math::float::truncate_to_i32;
use crate::math::trig::normalize_degrees;
use crate::math::vec3::{self, IntVec3, Vec3};

/// The length below which a segment counts as a point in
/// [`is_point_near_line`]: its squared length, 0.01.
const DEGENERATE_SEGMENT_LENGTH_SQUARED: f32 = 0.01;

/// The pitch and the yaw (degrees) of the direction from the point `from`
/// to the point `to`, with the roll 0, as a camera or an actor that looks at
/// `to` from `from` has them: `angles.x` is the pitch of
/// [`pitch_and_yaw_between_points`] negated and wrapped into 0..=360,
/// `angles.y` its yaw, and `angles.z` is zero.
///
/// The original calls the pitch function (which stores the yaw first and
/// then the pitch), then stores the wrapped pitch, then the roll; a trap in
/// one of the steps leaves the stores before it. Called from 11 TUs, among
/// them `core2/1EAF950.c`, `core2/1EE9AB0.c` and overlays of the player and
/// of characters.
///
/// # Panics
///
/// As [`pitch_and_yaw_between_points`] and [`normalize_degrees`].
#[doc(alias = "func_800A516C")]
pub fn look_rotation(angles: &mut Vec3, from: &Vec3, to: &Vec3) {
    pitch_and_yaw_between_points(from, to, angles);
    angles.x = normalize_degrees(-angles.x);
    angles.z = 0.0;
}

/// Sets `dst` to the point `distance` behind `base` as seen along the
/// rotation `pitch`, `yaw` (degrees): the vector `(0, 0, -distance)` is
/// rotated about the X axis by `pitch`, then about the Y axis by `yaw`
/// ([`vec3::rotate_x_then_y`]) and added to `base`.
///
/// No caller in the game (decomp `dd255b2`). The original takes the angles as the two words of an `s32`
/// array, which are `f32` (see the module documentation), the base as an
/// `s32` and the destination as an `unsigned int`; they are pointers to
/// three-float vectors.
///
/// # Panics
///
/// As [`vec3::rotate_x_then_y`]; `dst` is not written then.
#[doc(alias = "func_800A5430")]
pub fn point_behind(dst: &mut Vec3, base: &Vec3, pitch: f32, yaw: f32, distance: f32) {
    let mut offset = Vec3::ZERO;
    vec3::rotate_x_then_y(&mut offset, pitch, yaw, 0.0, 0.0, -distance);
    vec3::add(dst, &offset, base);
}

/// Whether `point` is closer than the square root of `radius_squared` to the
/// infinite line through `segment_start` and `segment_end`: the squared length
/// of the cross product of the offset to the point and the unit direction of
/// the line, compared with `radius_squared`. A segment shorter than 0.1
/// (squared length below 0.01) counts as a point: the squared distance to its
/// start is compared instead.
///
/// The line is not limited to the segment; [`sphere_may_touch_segment`] adds
/// the limit. No caller outside `func_800AAEF4` in the game (decomp
/// `dd255b2`).
#[doc(alias = "func_800AADEC")]
pub fn is_point_near_line(
    segment_start: &Vec3,
    segment_end: &Vec3,
    point: &Vec3,
    radius_squared: f32,
) -> bool {
    let mut direction = Vec3::ZERO;
    vec3::subtract(&mut direction, segment_end, segment_start);
    let length_squared = vec3::length_squared(&direction);
    if length_squared < DEGENERATE_SEGMENT_LENGTH_SQUARED {
        return vec3::distance_squared(segment_start, point) < radius_squared;
    }
    let inverse_length = 1.0 / length_squared.sqrt();
    direction.x *= inverse_length;
    direction.y *= inverse_length;
    direction.z *= inverse_length;
    let mut to_point = Vec3::ZERO;
    vec3::subtract(&mut to_point, point, segment_start);
    let mut cross = Vec3::ZERO;
    vec3::cross(&mut cross, &to_point, &direction);
    vec3::length_squared(&cross) < radius_squared
}

/// A conservative test whether the sphere at `point` with `radius` may touch
/// the segment from `segment_start` to `segment_end`: the point must be nearer
/// than `radius` to the line of the segment ([`is_point_near_line`]), and the
/// squared distance to the midpoint of the segment must be below
/// `h + r² + 2r²h` with `h` the squared half length of the segment and `r²`
/// the squared radius. (The units of the sum do not agree, as the original
/// has it; the bound is a cheap test that the callers follow with an exact
/// one.)
///
/// Called by the collision code with the bounding sphere of a model
/// (`core2/1EC3810.c`).
#[doc(alias = "func_800AAEF4")]
pub fn sphere_may_touch_segment(
    point: &Vec3,
    radius: f32,
    segment_start: &Vec3,
    segment_end: &Vec3,
) -> bool {
    let radius_squared = radius * radius;
    if !is_point_near_line(segment_start, segment_end, point, radius_squared) {
        return false;
    }
    let mut middle = Vec3::ZERO;
    vec3::set(
        &mut middle,
        (segment_start.x + segment_end.x) * 0.5,
        (segment_start.y + segment_end.y) * 0.5,
        (segment_start.z + segment_end.z) * 0.5,
    );
    let distance_squared = vec3::distance_squared(&middle, point);
    let half_length_squared = vec3::distance_squared(&middle, segment_start);
    if half_length_squared + radius_squared + (2.0 * radius_squared) * half_length_squared
        <= distance_squared
    {
        return false;
    }
    true
}

/// The largest projection onto `direction` of the vectors from `origin` to
/// the eight corners of the box between `corner_a` and `corner_b` (not
/// less than zero), truncated to an integer. Every corner takes each
/// component from one of the two points.
///
/// The visible-range calculation of the camera (`core2/1EED8E0.c`) uses it
/// with the map's bounding box, the camera position and the camera direction
/// to set the far plane.
///
/// # Panics
///
/// If the result does not fit an `i32` (about 2.1e9) or is subnormal, where
/// the console stops the game ([`truncate_to_i32`]).
#[doc(alias = "func_800E36D0")]
pub fn farthest_corner_distance(
    corner_a: &IntVec3,
    corner_b: &IntVec3,
    origin: &Vec3,
    direction: &Vec3,
) -> i32 {
    let mut best = 0.0f32;
    for x_from_a in [false, true] {
        for y_from_a in [false, true] {
            for z_from_a in [false, true] {
                let corner_x = if x_from_a { corner_a.x } else { corner_b.x };
                let corner_y = if y_from_a { corner_a.y } else { corner_b.y };
                let corner_z = if z_from_a { corner_a.z } else { corner_b.z };
                let offset_x = corner_x as f32 - origin.x;
                let offset_y = corner_y as f32 - origin.y;
                let offset_z = corner_z as f32 - origin.z;
                let projection =
                    direction.x * offset_x + direction.y * offset_y + direction.z * offset_z;
                if best < projection {
                    best = projection;
                }
            }
        }
    }
    truncate_to_i32(best)
}

/// Divides the integer bounds `low` and `high` by `divisor`, rounding down
/// to the grid cell: a nonnegative component is divided with the truncating
/// division, a negative one is divided and then reduced by one. (A negative
/// component that is an exact multiple of the divisor therefore ends one
/// cell lower than its quotient; the map's cell bounds are padded this way.)
/// The components are processed in the order x, y, z, `low` before `high`,
/// and stored one at a time.
///
/// The map bounds of the world cube grid (`core2/1E97EF0.c`) use it with the
/// cell size.
///
/// # Panics
///
/// For a zero `divisor`, or `i32::MIN` divided by -1, where the original
/// stops the game (at a `break` after it has stored the quotient of the
/// unguarded division; the port panics before the store, which nothing can
/// observe once the game has stopped). The subtraction of one wraps, as in
/// the original.
#[doc(alias = "func_800E37E8")]
pub fn divide_bounds_down(low: &mut IntVec3, high: &mut IntVec3, divisor: i32) {
    fn divide_down(value: i32, divisor: i32) -> i32 {
        if value >= 0 {
            value / divisor
        } else {
            (value / divisor).wrapping_sub(1)
        }
    }
    low.x = divide_down(low.x, divisor);
    high.x = divide_down(high.x, divisor);
    low.y = divide_down(low.y, divisor);
    high.y = divide_down(high.y, divisor);
    low.z = divide_down(low.z, divisor);
    high.z = divide_down(high.z, divisor);
}

/// Where the segment from `start` to `end` crosses the plane with the given
/// `normal` and `plane_distance` (`normal · p = plane_distance`): the
/// fraction of the way from `start` to `end`, from 0 to 1, or `None` when the
/// segment does not cross it. A segment that ends on the plane or lies in it
/// does not cross it (the comparisons are strict).
///
/// The dynamic camera's position spring uses it with a side plane and a
/// front plane (`core2/1EE9AB0.c`).
#[doc(alias = "func_801115C8")]
pub fn segment_plane_crossing(
    normal: &Vec3,
    plane_distance: f32,
    start: &Vec3,
    end: &Vec3,
) -> Option<f32> {
    let start_dot = vec3::dot(normal, start);
    let end_dot = vec3::dot(normal, end);
    if (((start_dot < plane_distance) && (plane_distance < end_dot))
        || ((plane_distance < start_dot) && (end_dot < plane_distance)))
        && (end_dot != start_dot)
    {
        return Some((plane_distance - start_dot) / (end_dot - start_dot));
    }
    None
}

/// Sets the three components of `vec` to zero.
///
/// The same computation as [`vec3::clear`] (`func_800EFD24`), which this
/// wraps; see the module documentation. The original stores the third
/// component first and the first last, which nothing can observe. The dynamic
/// camera's sway component clears its two offset vectors with it
/// (`core2/1EEF790.c`).
#[doc(alias = "func_80115F98")]
pub fn clear_vec3(vec: &mut Vec3) {
    vec3::clear(vec);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_point_on_the_line_is_near_it_and_one_far_away_is_not() {
        let start = Vec3::new(0.0, 0.0, 0.0);
        let end = Vec3::new(10.0, 0.0, 0.0);
        // Beyond the end of the segment, but on the line.
        assert!(is_point_near_line(
            &start,
            &end,
            &Vec3::new(50.0, 0.5, 0.0),
            1.0
        ));
        assert!(!is_point_near_line(
            &start,
            &end,
            &Vec3::new(5.0, 2.0, 0.0),
            1.0
        ));
    }

    #[test]
    fn a_degenerate_segment_is_a_point() {
        let start = Vec3::new(1.0, 1.0, 1.0);
        let end = Vec3::new(1.05, 1.0, 1.0);
        assert!(is_point_near_line(
            &start,
            &end,
            &Vec3::new(1.0, 1.0, 2.0),
            1.5
        ));
        assert!(!is_point_near_line(
            &start,
            &end,
            &Vec3::new(1.0, 1.0, 4.0),
            1.5
        ));
    }

    #[test]
    fn the_sphere_test_limits_the_line_to_the_segment_region() {
        let start = Vec3::new(0.0, 0.0, 0.0);
        let end = Vec3::new(10.0, 0.0, 0.0);
        assert!(sphere_may_touch_segment(
            &Vec3::new(5.0, 0.5, 0.0),
            1.0,
            &start,
            &end
        ));
        // On the line, but far beyond the end.
        assert!(!sphere_may_touch_segment(
            &Vec3::new(1000.0, 0.0, 0.0),
            1.0,
            &start,
            &end
        ));
    }

    #[test]
    fn the_farthest_corner_is_the_largest_projection() {
        let low = IntVec3::new(0, 0, 0);
        let high = IntVec3::new(10, 20, 30);
        let origin = Vec3::new(0.0, 0.0, 0.0);
        let along_z = Vec3::new(0.0, 0.0, 1.0);
        assert_eq!(farthest_corner_distance(&low, &high, &origin, &along_z), 30);
        // Looking away from the box: no corner is in front, the result is 0.
        let away = Vec3::new(0.0, 0.0, -1.0);
        assert_eq!(farthest_corner_distance(&low, &high, &origin, &away), 0);
    }

    #[test]
    fn the_bounds_are_divided_down() {
        let mut low = IntVec3::new(-5, 0, 7);
        let mut high = IntVec3::new(-4, 9, 10);
        divide_bounds_down(&mut low, &mut high, 2);
        // -5 / 2 = -2, minus one; -4 / 2 = -2, minus one (exact multiples
        // also go one lower).
        assert_eq!(low, IntVec3::new(-3, 0, 3));
        assert_eq!(high, IntVec3::new(-3, 4, 5));
    }

    #[test]
    #[should_panic(expected = "divide by zero")]
    fn the_bounds_division_by_zero_stops() {
        divide_bounds_down(&mut IntVec3::default(), &mut IntVec3::default(), 0);
    }

    #[test]
    fn the_midpoint_bound_rejects_a_touching_sphere() {
        // Half length 1, radius 0.5: a centre on the line 0.45 beyond the
        // end touches the segment, but the squared distance to the midpoint
        // (2.1025) exceeds the bound 1 + 0.25 + 2 * 0.25 = 1.75 (the exact
        // bound would be 2.25; see the function and docs/DEVIATIONS.md).
        let start = Vec3::new(-1.0, 0.0, 0.0);
        let end = Vec3::new(1.0, 0.0, 0.0);
        let centre = Vec3::new(1.45, 0.0, 0.0);
        assert!(is_point_near_line(&start, &end, &centre, 0.25));
        assert!(!sphere_may_touch_segment(&centre, 0.5, &start, &end));
        // The bound is met with equality at (2, 0, 0) for the radius 1: not
        // accepted (the comparison is `<=` for rejection).
        let tie = Vec3::new(2.0, 0.0, 0.0);
        assert!(!sphere_may_touch_segment(&tie, 1.0, &start, &end));
    }

    #[test]
    fn a_crossing_gives_the_fraction() {
        let normal = Vec3::new(0.0, 1.0, 0.0);
        let start = Vec3::new(0.0, 0.0, 0.0);
        let end = Vec3::new(0.0, 4.0, 0.0);
        assert_eq!(
            segment_plane_crossing(&normal, 1.0, &start, &end),
            Some(0.25)
        );
        assert_eq!(
            segment_plane_crossing(&normal, 1.0, &end, &start),
            Some(0.75)
        );
        // Ending on the plane, and beyond it, are not crossings.
        assert_eq!(segment_plane_crossing(&normal, 4.0, &start, &end), None);
        assert_eq!(segment_plane_crossing(&normal, 5.0, &start, &end), None);
    }

    #[test]
    fn the_wrapper_clears_all_components() {
        let mut vec = Vec3::new(1.0, -2.0, 3.0);
        clear_vec3(&mut vec);
        assert_eq!(vec, Vec3::ZERO);
    }
}
