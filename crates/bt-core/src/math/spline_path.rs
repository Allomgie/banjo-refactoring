//! The path API on top of the spline evaluators: which evaluator a path
//! uses, the position and direction at a parameter, the length of a piece of
//! path, the parameter after a distance, the parameter of a point and the
//! loop point.
//!
//! Ported from `core2/1EA1270.c`: the 14 functions that the mapping gives to
//! `bt_core::math`. The other two functions of the TU (`func_800C7FD4` and
//! `func_800C8070`, which advance a parameter by the frame time) go to
//! `bt_game::subsystems::paths`. The evaluators are in
//! [`crate::math::spline`].
//!
//! | Original | Rust |
//! |---|---|
//! | `func_800C7980`, `func_800C79EC` | [`select_kind`] |
//! | `func_800C7A58` | [`library_init`] |
//! | `func_800C7A60` | [`library_free`] |
//! | `func_800C7A68` | [`position`] |
//! | `func_800C7AE4` | [`arc_length_between`] |
//! | `func_800C7B28` | [`arc_length_between_limited`] |
//! | `func_800C7B7C` | [`parameter_after_distance`] |
//! | `func_800C7BCC` | [`parameter_of_control_point`] |
//! | `func_800C7E28` | [`loop_parameter`] |
//! | `func_800C810C` | [`tangent_and_angles`] |
//! | `func_800C8198` | [`closest_parameter_in_range`] |
//! | `func_800C82CC` | [`nearest_parameter`] |
//! | `func_800C84A4` | [`set_subtype`] |
//!
//! # The path
//!
//! The original passes a pointer to the path object: a header with the point
//! count (a byte at +2), the subtype (a byte at +3), a flag (+4) and the
//! cached loop parameter (+0xC), then the control points from +0x14. The
//! functions here read the count and the points, and a few the subtype. The
//! port takes `(subtype, points)`: the points as a slice of [`Vec3`] (the
//! count is its length, at most 255 as the byte of the header) and the
//! subtype as the byte. Parsing the object is the job of the caller (the path
//! subsystem, from the asset). The one function that writes into the
//! object, `func_800C7E28`, returns the loop parameter that it stores
//! ([`loop_parameter`]), and `func_800C84A4` becomes [`set_subtype`] on the
//! byte.
//!
//! The evaluator of a path is picked by its point count and subtype
//! ([`select_kind`]): two points are a line, three a quadratic, more a
//! Catmull-Rom curve, or a B-spline for the subtype 1. A path of fewer than
//! two points has none; the original then calls through a null pointer
//! (the call stops the game), and so the functions that evaluate a path
//! panic for it.
//!
//! # Equivalence decisions
//!
//! - **One function for the two selectors.** `func_800C7980` (the
//!   derivative evaluator) and `func_800C79EC` (the position evaluator) pick
//!   by the same tests (fewer than two points, two, three, subtype 1) and
//!   return the two entry points of the same kind. They are
//!   [`select_kind`]; the specification compares each against the address of
//!   its entry point.
//! - **Function pointers.** The original calls the overlay's entry points
//!   through resident stubs (`_mlspline_entrypoint_N`), which the overlay
//!   loader fills in. The port calls the functions of [`crate::math::spline`]
//!   directly, through [`SplineKind`].
//! - **Missing arguments (category D).** `func_800C7AE4`, `func_800C7B28`
//!   and `func_800C7B7C` call `func_800C7980()` without its `path`
//!   argument. The call works because `$a0` still holds the path when the
//!   call is made. The port passes the path.
//! - **Types of the arguments and of the result.** The three functions
//!   above declare their float parameters as `s32` (and `func_800C7B28` its
//!   path), and `func_800C7AE4` and `func_800C7B28` are declared `void` and
//!   `int` with no `return`. The callers declare them with `f32` parameters
//!   and an `f32` result (`core2/1EAF950.c`, `overlays/gl/spline/cs.c`,
//!   `node.c`, `overlays/nc/ba/spline.c`) and the values pass through
//!   unchanged: the float arguments arrive in the integer registers the
//!   `s32` parameters are read from, and the result is the `$f0` that the
//!   overlay function leaves. The port takes `f32` and returns `f32`.
//! - **`func_800C7B7C`** has a fourth parameter that it ignores. Its
//!   only caller (`overlays/ch/clockworkmouse.c`) passes `1.0`, apparently
//!   meaning "do not loop", and the function always passes 0.0 as the loop
//!   parameter to the stepper, so a path continues past its end at the
//!   start. The port omits the parameter and keeps the behaviour, which the
//!   report lists as a question.
//! - **`func_800C7BCC`** returns -1.0 for "no such point"; the port returns
//!   an [`Option`].
//! - **`func_800C7A58` and `func_800C7A60`** are empty. The world overlay
//!   calls them when it starts and when it ends. They are ported as empty
//!   functions so that nothing is lost; a later clean-up can remove them
//!   (ARCHITECTURE §5).
//! - **Division by zero.** A path of one point makes `func_800C7BCC` divide
//!   by `count - 1 = 0` (0/0, a trap on the console, where its point matches);
//!   the paths of the game have at least two points. The functions are
//!   specified for two or more.
//! - **Far points.** [`closest_parameter_in_range`] starts its best squared
//!   distance at `1e8`, so a point more than 10,000 units from every sampled
//!   position never replaces the start of the window (a finding of category
//!   G; kept, and covered by explicit cases of the oracle test).
//! - **Subnormal results (B-10).** See [`crate::math::spline`].

use crate::math::angle::pitch_and_yaw_of_vector;
use crate::math::scalar::{clamp_f32, max_f32, min_f32};
use crate::math::spline::{self, SplineKind};
use crate::math::trig::normalize_degrees;
use crate::math::vec3::{self, Vec3};

/// The evaluator that a path of `point_count` points and the given subtype
/// uses, or `None` for a path of fewer than two points.
///
/// Two points are [`SplineKind::Linear`], three [`SplineKind::Quadratic`];
/// more are [`SplineKind::BSpline`] for the subtype 1 and
/// [`SplineKind::CatmullRom`] otherwise. The original has two functions that
/// return the entry points of the position evaluator and of its derivative;
/// both pick by these tests.
#[doc(alias = "func_800C7980")]
#[doc(alias = "func_800C79EC")]
pub fn select_kind(point_count: usize, subtype: u8) -> Option<SplineKind> {
    if point_count < 2 {
        None
    } else if point_count == 2 {
        Some(SplineKind::Linear)
    } else if point_count == 3 {
        Some(SplineKind::Quadratic)
    } else if subtype == 1 {
        Some(SplineKind::BSpline)
    } else {
        Some(SplineKind::CatmullRom)
    }
}

/// The evaluator of a path, which must have two or more points.
fn kind_of(subtype: u8, points: &[Vec3]) -> SplineKind {
    select_kind(points.len(), subtype).expect(
        "a path of fewer than two points has no evaluator: the original calls a null pointer",
    )
}

/// Called by the world overlay when it starts; does nothing.
#[doc(alias = "func_800C7A58")]
pub fn library_init() {}

/// Called by the world overlay when it ends; does nothing.
#[doc(alias = "func_800C7A60")]
pub fn library_free() {}

/// The position at `t` of the path; `t` is clamped to 0..1 first (the
/// original tests `t < 0`, then `t > 1`, which is what [`clamp_f32`] does).
///
/// # Panics
///
/// For a path of fewer than two points.
#[doc(alias = "func_800C7A68")]
pub fn position(subtype: u8, points: &[Vec3], t: f32) -> Vec3 {
    let t = clamp_f32(t, 0.0, 1.0);
    kind_of(subtype, points).position(t, points)
}

/// The length of the path between the parameters `lo` and `hi`, in either
/// order ([`spline::arc_length`]).
///
/// The original is declared `void` and takes the parameters as `s32`; see the
/// module documentation.
///
/// # Panics
///
/// For a path of fewer than two points.
#[doc(alias = "func_800C7AE4")]
pub fn arc_length_between(subtype: u8, points: &[Vec3], lo: f32, hi: f32) -> f32 {
    let kind = kind_of(subtype, points);
    spline::arc_length(points.len() as i32, lo, hi, &|t| kind.derivative(t, points))
}

/// [`arc_length_between`] with the limit of the refinement: the integral
/// stops at `2 * half_limit` intervals ([`spline::arc_length_limited`]).
///
/// # Panics
///
/// For a path of fewer than two points.
#[doc(alias = "func_800C7B28")]
pub fn arc_length_between_limited(
    subtype: u8,
    points: &[Vec3],
    lo: f32,
    hi: f32,
    half_limit: i32,
) -> f32 {
    let kind = kind_of(subtype, points);
    spline::arc_length_limited(points.len() as i32, lo, hi, half_limit << 1, &|t| {
        kind.derivative(t, points)
    })
}

/// The parameter that lies `distance` further along the path than `t`
/// (further back for a negative distance). A path continues at its start
/// when it runs past its end, and the other way round
/// ([`spline::parameter_after_arc_length`] with a loop parameter of 0).
///
/// # Panics
///
/// For a path of fewer than two points.
#[doc(alias = "func_800C7B7C")]
pub fn parameter_after_distance(subtype: u8, points: &[Vec3], t: f32, distance: f32) -> f32 {
    let kind = kind_of(subtype, points);
    spline::parameter_after_arc_length(points.len() as i32, t, distance, 0.0, &|t| {
        kind.derivative(t, points)
    })
}

/// The parameter of the first control point that equals `pos` exactly, or
/// `None`. Control point `i` of `n` lies at parameter `i / (n - 1)`.
#[doc(alias = "func_800C7BCC")]
pub fn parameter_of_control_point(points: &[Vec3], pos: &Vec3) -> Option<f32> {
    let point_count = points.len() as i32;
    for (index, point) in points.iter().enumerate() {
        if point.x == pos.x && point.y == pos.y && point.z == pos.z {
            return Some(index as f32 / (point_count - 1) as f32);
        }
    }
    None
}

/// The parameter at which the path closes on itself: that of the first
/// control point equal to the last one, or 1.0 if none is. The original
/// stores it in the path (+0xC) and returns it; the caller of the port
/// stores it.
#[doc(alias = "func_800C7E28")]
pub fn loop_parameter(points: &[Vec3]) -> f32 {
    let point_count = points.len() as i32;
    let last = &points[points.len() - 1];
    for (index, point) in points[..points.len() - 1].iter().enumerate() {
        if point.x == last.x && point.y == last.y && point.z == last.z {
            return index as f32 / (point_count - 1) as f32;
        }
    }
    1.0
}

/// The direction of travel at `t` and the angles it makes: `tangent` becomes
/// the unit vector of the path's derivative, `angles` the pitch (normalised),
/// the yaw plus 180 degrees (normalised) and a roll of 0. `t` is not
/// clamped; it is inside 0..1 in the callers.
///
/// # Panics
///
/// For a path of fewer than two points, and as
/// [`crate::math::angle::pitch_and_yaw_of_vector`] and
/// [`normalize_degrees`] do.
#[doc(alias = "func_800C810C")]
pub fn tangent_and_angles(
    subtype: u8,
    points: &[Vec3],
    t: f32,
    tangent: &mut Vec3,
    angles: &mut Vec3,
) {
    *tangent = kind_of(subtype, points).derivative(t, points);
    pitch_and_yaw_of_vector(tangent, angles);
    angles.x = normalize_degrees(angles.x);
    angles.y = normalize_degrees(angles.y + 180.0);
    angles.z = 0.0;
    vec3::normalize(tangent);
}

/// Samples the path from `from` to `to` (clamped to 0..1) in steps of `step`
/// and returns the parameter whose position is closest to `point`; the first
/// of equally close ones. `step` must be positive.
///
/// # Panics
///
/// For a path of fewer than two points.
#[doc(alias = "func_800C8198")]
pub fn closest_parameter_in_range(
    subtype: u8,
    points: &[Vec3],
    point: &Vec3,
    from: f32,
    to: f32,
    step: f32,
) -> f32 {
    let from = max_f32(0.0, from);
    let to = min_f32(1.0, to);
    let mut best_dist = 1e+08;
    let mut best_t = from;
    let mut t = from;
    loop {
        let pos = position(subtype, points, t);
        let mut diff = Vec3::ZERO;
        vec3::subtract(&mut diff, point, &pos);
        let dist = diff.x * diff.x + diff.y * diff.y + diff.z * diff.z;
        if dist < best_dist {
            best_dist = dist;
            best_t = t;
        }
        if t == to {
            break;
        }
        t += step;
        if t > to {
            t = to;
        }
    }
    best_t
}

/// The parameter of the point of the path nearest to `point`: the parameter
/// of a control point that equals it exactly, if there is one; otherwise a
/// search in steps of 0.01 over the whole path followed by five refinements
/// around the best parameter, each with a step of one fifth of the one
/// before. The result is 1.0 if the path end is not farther from `point`
/// than the best parameter.
///
/// # Panics
///
/// For a path of fewer than two points (unless a control point matches).
#[doc(alias = "func_800C82CC")]
pub fn nearest_parameter(subtype: u8, points: &[Vec3], point: &Vec3) -> f32 {
    if let Some(t) = parameter_of_control_point(points, point) {
        return t;
    }
    let mut step = 0.01f32;
    let mut t = closest_parameter_in_range(subtype, points, point, 0.0, 1.0, step);
    for _ in 0..5 {
        let lo = t - step;
        let hi = t + step;
        step = step / 10.0 + step / 10.0;
        t = closest_parameter_in_range(subtype, points, point, lo, hi, step);
    }
    let best_pos = position(subtype, points, t);
    let end_pos = position(subtype, points, 1.0);
    if vec3::distance_squared(point, &best_pos) < vec3::distance_squared(point, &end_pos) {
        return t;
    }
    1.0
}

/// Stores the subtype into the path's byte (+3); the low 8 bits of the value
/// are kept. The game sets 1 to make the path a B-spline.
#[doc(alias = "func_800C84A4")]
pub fn set_subtype(path_subtype: &mut u8, subtype: i32) {
    *path_subtype = subtype as u8;
}

#[cfg(test)]
mod tests {
    use super::*;

    fn path(count: usize) -> Vec<Vec3> {
        (0..count)
            .map(|i| {
                let x = i as f32 * 10.0;
                Vec3::new(x, (x * 0.3).sin() * 5.0, (i % 2) as f32 * 4.0)
            })
            .collect()
    }

    #[test]
    fn the_evaluator_follows_the_count_and_the_subtype() {
        assert_eq!(select_kind(0, 0), None);
        assert_eq!(select_kind(1, 1), None);
        assert_eq!(select_kind(2, 1), Some(SplineKind::Linear));
        assert_eq!(select_kind(3, 1), Some(SplineKind::Quadratic));
        assert_eq!(select_kind(4, 0), Some(SplineKind::CatmullRom));
        assert_eq!(select_kind(4, 2), Some(SplineKind::CatmullRom));
        assert_eq!(select_kind(9, 1), Some(SplineKind::BSpline));
    }

    #[test]
    fn the_position_is_clamped_to_the_path() {
        let points = path(5);
        assert_eq!(position(0, &points, -3.0), points[0]);
        assert_eq!(position(0, &points, 2.0), points[4]);
        assert_eq!(position(1, &points, 9.0), points[4]);
    }

    #[test]
    #[should_panic(expected = "fewer than two points")]
    fn a_path_of_one_point_has_no_evaluator() {
        position(0, &path(1), 0.5);
    }

    #[test]
    fn control_points_are_found_by_exact_match() {
        let points = path(5);
        assert_eq!(parameter_of_control_point(&points, &points[3]), Some(0.75));
        assert_eq!(parameter_of_control_point(&points, &points[0]), Some(0.0));
        assert_eq!(
            parameter_of_control_point(&points, &Vec3::new(1.0, 2.0, 3.0)),
            None
        );
        assert_eq!(nearest_parameter(0, &points, &points[2]), 0.5);
    }

    #[test]
    fn the_loop_point_is_the_first_copy_of_the_last_point() {
        let mut points = path(6);
        assert_eq!(loop_parameter(&points), 1.0);
        points[5] = points[2];
        assert_eq!(loop_parameter(&points), 0.4);
        points[5] = points[0];
        assert_eq!(loop_parameter(&points), 0.0);
    }

    #[test]
    fn the_nearest_parameter_finds_a_point_on_the_path() {
        let points = path(6);
        for expected in [0.13f32, 0.42, 0.77] {
            let on_path = position(0, &points, expected);
            let found = nearest_parameter(0, &points, &on_path);
            assert!((found - expected).abs() < 1e-3, "{expected}: {found}");
        }
        // Far beyond the end: the end is the nearest.
        let beyond = Vec3::new(500.0, 0.0, 0.0);
        assert_eq!(nearest_parameter(0, &points, &beyond), 1.0);
    }

    #[test]
    fn the_tangent_is_a_unit_vector_with_its_angles() {
        let points = [Vec3::new(0.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 10.0)];
        let mut tangent = Vec3::ZERO;
        let mut angles = Vec3::new(7.0, 7.0, 7.0);
        tangent_and_angles(0, &points, 0.5, &mut tangent, &mut angles);
        assert_eq!(tangent, Vec3::new(0.0, 0.0, 1.0));
        assert_eq!(angles.x, 0.0);
        assert_eq!(angles.y, 180.0);
        assert_eq!(angles.z, 0.0);
    }

    #[test]
    fn distances_along_the_path_add_up() {
        let points = path(6);
        let whole = arc_length_between(0, &points, 0.0, 1.0);
        let parts =
            arc_length_between(0, &points, 0.0, 0.4) + arc_length_between(0, &points, 0.4, 1.0);
        assert!((whole - parts).abs() < 0.05 * whole);
        let limited = arc_length_between_limited(0, &points, 0.0, 1.0, 0x400);
        assert!((limited - whole).abs() < 0.05 * whole);
        let t = parameter_after_distance(0, &points, 0.1, whole * 0.3);
        let travelled = arc_length_between(0, &points, 0.1, t);
        assert!((travelled - whole * 0.3).abs() < 0.2, "{travelled}");
    }

    #[test]
    fn the_subtype_keeps_the_low_byte() {
        let mut byte = 0u8;
        set_subtype(&mut byte, 1);
        assert_eq!(byte, 1);
        set_subtype(&mut byte, 0x1FF);
        assert_eq!(byte, 0xFF);
        library_init();
        library_free();
    }
}
