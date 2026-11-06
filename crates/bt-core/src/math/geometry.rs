//! Intersection, containment and closest-point geometry on top of the vector
//! library: the lerp of two vectors, point-in-box, sphere, circle and
//! cylinder tests, the closest point on a line, a segment or the edges of a
//! triangle, projection onto a plane, ray-circle, segment-cylinder and
//! segment-segment intersections, a cone test and ray-plane intersection.
//!
//! Ported from `core2/1EC9740.c` (the original's `ml_geometry`): 18 of its 19
//! functions are here. The 19th, the reflection `func_800F059C`, is a copy
//! of a function of the vector library and is merged into it,
//! [`vec3::reflect`] (see the equivalence decisions). The collision code
//! (`core2/1EE5DF0.c`, `core2/1EADCF0.c`), the mesh animator (`core2/1EC6180.c`) and some 50 overlays call them. The
//! functions are pure: they work through their arguments, and every callee is
//! a function of the vector library ([`vec3`], run for real in the oracle
//! test) or `sqrtf`.
//!
//! # Types
//!
//! The original passes `f32[3]` arrays and, in several prototypes, `s32`
//! parameters that are pointers to such arrays (K&R habit: the integer is
//! only the address). All of them become [`Vec3`] references; the integer
//! vector of `func_800F0130` is an [`IntVec3`] (the decomp's local struct
//! `V_F0130` is that vector). A triangle is three consecutive vectors, nine
//! floats in the original, `&[Vec3; 3]` here.
//!
//! # Shape of the functions
//!
//! As in [`vec3`], a result written through a pointer is a `&mut` argument,
//! the sources are `&` arguments, and float operations keep the grouping and
//! operand order of the C (R-4.5a). A caller whose destination is also a
//! source copies the source first; the functions that callers alias read each
//! source component before they write the same component of the destination,
//! so the copy gives the result the original gives (`func_800EFE50` with the
//! destination equal to a source in some callers; `func_800F059C`, now
//! [`vec3::reflect`], with the output equal to the vector in both of its
//! callers).
//!
//! # Equivalence decisions
//!
//! - **Return values of truth.** The tests return `s32` 0 or 1 (or `int`);
//!   the port returns `bool`. `func_800EFED0` has no `return` in the C and
//!   leaves its flag in `$v0` (the build confirms it); the port returns it.
//! - **Return counts.** `func_800F05F8` returns the number of roots, 0, 1 or
//!   2, and stores them in `out_t` (`out_t[0]` for one or two roots,
//!   `out_t[1]` for two, nothing for none); the port returns
//!   `Option<RayCircleHits>` with the roots in it, `None` for 0.
//! - **Missing `return`.** `func_800F0524` is declared `int` and returns
//!   nothing (its last statement is a call of a `void` function); all callers
//!   ignore the value, so the port returns nothing.
//! - **A call with a missing argument.** `func_800F0BD0` calls the zero test
//!   `func_800EEEA8` with no argument; the prototype in the C is `(void)`, but
//!   the function takes a vector and the register `$a0` still holds the
//!   function's own first parameter, the offset. The port passes that
//!   offset explicitly (checked in the machine code of the build).
//! - **`func_800F0C68`** is not an incomplete match, as the mapping suspected:
//!   it normalises its vector in place, which the callers rely on, and returns
//!   `x / sqrt(x² + y²)`. Its first parameter is never read (the callers pass
//!   the cone's origin); the port leaves it out.
//! - **A duplicate merged.** `func_800F059C` is a copy of the reflection of
//!   the vector library (`func_800EFDE8`): the C of both builds the negated
//!   incident vector, takes the dot product with the normal, scales the
//!   normal by twice that and subtracts. The port has one function for both,
//!   [`vec3::reflect`], which carries both original names; the oracle test of
//!   this unit compares it with `func_800F059C`, the one of the vector library
//!   with `func_800EFDE8`.
//! - **`func_800F03AC`** keeps its offset in an `s32` local of the C (with
//!   an unused byte array after it, a matching artefact); it is a vector of
//!   three floats, the port uses a [`Vec3`].
//! - **Shared output of `func_800F0734`.** Three of its four callers
//!   (`core2/1EE5DF0.c`, `overlays/ch/stinger.c`, `overlays/su/egg.c`) pass
//!   the same array as `out_enter` and `out_exit`. The second interpolation
//!   then overwrites the first, and the height test of the entry point reads
//!   the exit point, so only the exit point decides. Two functions port this:
//!   [`segment_cylinder_intersection`] for two different arrays and
//!   [`segment_cylinder_intersection_shared_output`] for one array. Both are
//!   compared with the original; the shared case with explicit cases that
//!   give both pointers the same object.
//! - **Integer arithmetic.** `func_800F0130` multiplies and adds `s32`
//!   values; the port wraps (`wrapping_*`) as the machine code does.
//! - **Square roots** are `sqrtf` of the libultra, one `sqrt.s`, which is
//!   [`f32::sqrt`]. Where a root's argument could be negative the C guards it
//!   (`func_800F05F8` compares first; `func_800F0734` compares the squared
//!   radius with the squared distance first).
//! - **NaN and subnormals** cannot arise from arithmetic in a running game
//!   (B-7); where an operation of the C would trap on one (a comparison
//!   with a NaN, `0 / 0`), the port computes a value. The ranges of the
//!   specification keep such inputs out.
//!
//! # Functions without a caller
//!
//! `func_800F0130` has no caller in the game (decomp `dd255b2`); its doc says
//! so. `func_800F0274` and `func_800F03AC` are only called by other functions
//! of this unit.

use crate::math::vec3::{self, IntVec3, Vec3};

/// The squared length below which a line or segment counts as a point: the
/// direction of the line has no usable length (`0.01`, a literal of the C).
const DEGENERATE_LENGTH_SQUARED: f32 = 0.01;

/// The roots of [`ray_circle_intersection_xz`]: one root when the ray touches
/// the circle, two when it crosses it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum RayCircleHits {
    /// A double root (the discriminant's root is zero): the one parameter.
    One(f32),
    /// Two roots: the parameter from `(root - b) / 2a` first, then the one
    /// from `-(b + root) / 2a`. For a nonzero direction the first is the
    /// larger.
    Two(f32, f32),
}

/// `dst = start + t * (end - start)` per component.
#[doc(alias = "func_800EFE50")]
pub fn lerp(dst: &mut Vec3, start: &Vec3, end: &Vec3, t: f32) {
    dst.x = start.x + t * (end.x - start.x);
    dst.y = start.y + t * (end.y - start.y);
    dst.z = start.z + t * (end.z - start.z);
}

/// Whether `point` is strictly inside the axis-aligned box: every component
/// lies strictly between the box's minimum and maximum. The comparisons run
/// in the order x, y, z, as in the C.
#[doc(alias = "func_800EFED0")]
pub fn is_point_in_box(box_min: &Vec3, box_max: &Vec3, point: &Vec3) -> bool {
    box_min.x < point.x
        && point.x < box_max.x
        && box_min.y < point.y
        && point.y < box_max.y
        && box_min.z < point.z
        && point.z < box_max.z
}

/// Whether `point` is inside or on the sphere (`distance² <= radius²`).
#[doc(alias = "func_800EFFB4")]
pub fn is_point_in_sphere(center: &Vec3, radius: f32, point: &Vec3) -> bool {
    let mut delta = Vec3::ZERO;
    vec3::subtract(&mut delta, point, center);
    vec3::length_squared(&delta) <= radius * radius
}

/// Whether two spheres overlap or touch (`distance² <= (ra + rb)²`).
#[doc(alias = "func_800F0008")]
pub fn spheres_overlap(center_a: &Vec3, radius_a: f32, center_b: &Vec3, radius_b: f32) -> bool {
    let mut delta = Vec3::ZERO;
    vec3::subtract(&mut delta, center_a, center_b);
    vec3::length_squared(&delta) <= ((radius_a + radius_b) * (radius_a + radius_b))
}

/// Whether `point` is strictly inside the circle around `center` in the XZ
/// plane (the height is ignored).
#[doc(alias = "func_800F0064")]
pub fn is_point_in_circle_xz(center: &Vec3, radius: f32, point: &Vec3) -> bool {
    vec3::distance_squared_xz(center, point) < radius * radius
}

/// Whether `point` is inside the vertical cylinder around `center`: its
/// height lies between `center.y + y_bottom` and `center.y + y_top`
/// (inclusive) and it is strictly inside the circle in the XZ plane. The
/// height offsets are relative to the center.
#[doc(alias = "func_800F00A4")]
pub fn is_point_in_cylinder(
    center: &Vec3,
    radius: f32,
    y_top: f32,
    y_bottom: f32,
    point: &Vec3,
) -> bool {
    if (point.y < (center.y + y_bottom)) || ((center.y + y_top) < point.y) {
        return false;
    }
    vec3::distance_squared_xz(center, point) < (radius * radius)
}

/// [`is_point_in_circle_xz`] for integer points, in 32-bit arithmetic that
/// wraps.
///
/// No caller in the game (decomp `dd255b2`).
#[doc(alias = "func_800F0130")]
pub fn is_point_in_circle_xz_int(center: &IntVec3, radius: i32, point: &IntVec3) -> bool {
    let dx = point.x.wrapping_sub(center.x);
    let dz = point.z.wrapping_sub(center.z);
    dx.wrapping_mul(dx).wrapping_add(dz.wrapping_mul(dz)) < radius.wrapping_mul(radius)
}

/// The point of the infinite line through `line_start` and `line_end` that
/// is closest to `point`. A line shorter than the epsilon (squared length
/// below `0.01`) is its start point.
#[doc(alias = "func_800F018C")]
pub fn closest_point_on_line(out: &mut Vec3, line_start: &Vec3, line_end: &Vec3, point: &Vec3) {
    let mut dir = Vec3::ZERO;
    let mut to_point = Vec3::ZERO;
    vec3::subtract(&mut dir, line_end, line_start);
    let len_sq = vec3::length_squared(&dir);
    if len_sq < DEGENERATE_LENGTH_SQUARED {
        vec3::copy(out, line_start);
    } else {
        let inv_len = 1.0 / len_sq.sqrt();
        dir.x *= inv_len;
        dir.y *= inv_len;
        dir.z *= inv_len;
        vec3::subtract(&mut to_point, point, line_start);
        vec3::scale_into(out, &dir, vec3::dot(&to_point, &dir));
        vec3::add_assign(out, line_start);
    }
}

/// The point of the segment `seg_start..seg_end` that is closest to
/// `point`. A segment shorter than the epsilon (squared length below `0.01`)
/// is its start point.
#[doc(alias = "func_800F0274")]
pub fn closest_point_on_segment(out: &mut Vec3, seg_start: &Vec3, seg_end: &Vec3, point: &Vec3) {
    let mut dir = Vec3::ZERO;
    let mut to_point = Vec3::ZERO;
    vec3::subtract(&mut dir, seg_end, seg_start);
    let len_sq = vec3::length_squared(&dir);
    if len_sq < DEGENERATE_LENGTH_SQUARED {
        vec3::copy(out, seg_start);
    } else {
        let len = len_sq.sqrt();
        let inv_len = 1.0 / len;
        dir.x *= inv_len;
        dir.y *= inv_len;
        dir.z *= inv_len;
        vec3::subtract(&mut to_point, point, seg_start);
        let proj = vec3::dot(&to_point, &dir);
        if proj <= 0.0 {
            vec3::copy(out, seg_start);
        } else if len <= proj {
            vec3::copy(out, seg_end);
        } else {
            vec3::scale_into(out, &dir, proj);
            vec3::add_assign(out, seg_start);
        }
    }
}

/// Projects `point` onto the plane through `plane_point` with the given
/// normal (assumed to be of unit length).
#[doc(alias = "func_800F03AC")]
pub fn project_onto_plane(out: &mut Vec3, plane_point: &Vec3, normal: &Vec3, point: &Vec3) {
    let mut offset = Vec3::ZERO;
    vec3::subtract(&mut offset, point, plane_point);
    let distance = vec3::dot(normal, &offset);
    vec3::scale_into(&mut offset, normal, distance);
    vec3::subtract(out, point, &offset);
}

/// The point on the edges of a triangle that is closest to `point`: the
/// closest points on the edges AB, BC and CA are compared by their squared
/// distance to `point`. On a tie AB beats BC and CA, and BC beats CA (an edge
/// is replaced only by a strictly closer one).
#[doc(alias = "func_800F0410")]
pub fn closest_point_on_triangle_edges(out: &mut Vec3, tri: &[Vec3; 3], point: &Vec3) {
    let mut closest_ab = Vec3::ZERO;
    let mut closest_bc = Vec3::ZERO;
    let mut closest_ca = Vec3::ZERO;
    closest_point_on_segment(&mut closest_ab, &tri[0], &tri[1], point);
    closest_point_on_segment(&mut closest_bc, &tri[1], &tri[2], point);
    closest_point_on_segment(&mut closest_ca, &tri[2], &tri[0], point);
    let dist_ab = vec3::distance_squared(&closest_ab, point);
    let dist_bc = vec3::distance_squared(&closest_bc, point);
    let dist_ca = vec3::distance_squared(&closest_ca, point);
    if dist_ab < dist_bc {
        if dist_ca < dist_ab {
            vec3::copy(out, &closest_ca);
        } else {
            vec3::copy(out, &closest_ab);
        }
    } else if dist_ca < dist_bc {
        vec3::copy(out, &closest_ca);
    } else {
        vec3::copy(out, &closest_bc);
    }
}

/// Projects `point` onto the plane of a triangle: the normal is the
/// normalised cross product of the edges AB and AC, the plane passes
/// through A. A degenerate triangle has a zero normal (the normalisation
/// leaves it alone), and the point is then unchanged.
#[doc(alias = "func_800F0524")]
pub fn project_onto_triangle_plane(out: &mut Vec3, tri: &[Vec3; 3], point: &Vec3) {
    let mut edge1 = Vec3::ZERO;
    let mut edge2 = Vec3::ZERO;
    let mut normal = Vec3::ZERO;
    vec3::subtract(&mut edge1, &tri[1], &tri[0]);
    vec3::subtract(&mut edge2, &tri[2], &tri[0]);
    vec3::cross(&mut normal, &edge1, &edge2);
    vec3::normalize(&mut normal);
    project_onto_plane(out, &tri[0], &normal, point);
}

/// A ray against a circle in the XZ plane (the height of everything is
/// ignored): solves `a t² + b t + c = 0` for the ray `origin + t dir`
/// against the circle around `center` and returns the roots. `None` if the
/// direction has no horizontal part or the discriminant is negative.
#[doc(alias = "func_800F05F8")]
pub fn ray_circle_intersection_xz(
    origin: &Vec3,
    dir: &Vec3,
    center: &Vec3,
    radius: f32,
) -> Option<RayCircleHits> {
    let offset_x = origin.x - center.x;
    let offset_z = origin.z - center.z;
    let a = dir.x * dir.x + dir.z * dir.z;
    if a == 0.0 {
        return None;
    }
    let b = 2.0 * (dir.x * offset_x + dir.z * offset_z);
    let c = offset_x * offset_x + offset_z * offset_z - radius * radius;
    let b_sq = b * b;
    let four_ac = 4.0 * a * c;
    if b_sq < four_ac {
        return None;
    }
    let root = (b_sq - four_ac).sqrt();
    let half_over_a = 0.5 / a;
    let first = (root - b) * half_over_a;
    if root != 0.0 {
        let second = -(b + root) * half_over_a;
        return Some(RayCircleHits::Two(first, second));
    }
    Some(RayCircleHits::One(first))
}

/// What the part of the segment-cylinder test that both variants share
/// decided.
enum CylinderTest {
    /// The result is known.
    Decided(bool),
    /// The segment has a horizontal extent and crosses the circle; the
    /// height of the entry point and of the exit point decide.
    Heights {
        enter_in_range: bool,
        exit_in_range: bool,
    },
}

/// The test of [`segment_cylinder_intersection`] with two output arrays;
/// the writes into the arrays are those of the C, in its order.
fn segment_cylinder_test(
    seg_start: &Vec3,
    seg_end: &Vec3,
    base: &Vec3,
    radius: f32,
    height: f32,
    out_enter: &mut Vec3,
    out_exit: &mut Vec3,
) -> CylinderTest {
    let mut rel_start = Vec3::ZERO;
    let mut rel_end = Vec3::ZERO;
    let mut seg_dir = Vec3::ZERO;
    let mut closest = Vec3::ZERO;
    vec3::subtract(&mut rel_start, seg_start, base);
    vec3::subtract(&mut rel_end, seg_end, base);
    vec3::subtract(&mut seg_dir, &rel_end, &rel_start);
    let dot = rel_start.x * seg_dir.x + rel_start.z * seg_dir.z;
    let len_sq = seg_dir.x * seg_dir.x + seg_dir.z * seg_dir.z;
    if len_sq != 0.0 {
        // The parameter of the point of the line closest to the axis; the C
        // computes `-dot / len_sq` afresh for each use, with the same value.
        let t_closest = -dot / len_sq;
        if t_closest < 0.0 {
            vec3::copy(&mut closest, &rel_start);
        } else if t_closest < 1.0 {
            vec3::scale_into(&mut closest, &seg_dir, t_closest);
            vec3::add_assign(&mut closest, &rel_start);
        } else {
            vec3::copy(&mut closest, &rel_end);
        }
        let radius_sq = radius * radius;
        let dist_sq = closest.x * closest.x + closest.z * closest.z;
        if radius_sq < dist_sq {
            return CylinderTest::Decided(false);
        }
        let len = len_sq.sqrt();
        let t_half = (radius_sq - dist_sq).sqrt() / len;
        let t_enter = if t_closest - t_half > 0.0 {
            t_closest - t_half
        } else {
            0.0
        };
        let t_exit = if t_closest + t_half < 1.0 {
            t_closest + t_half
        } else {
            1.0
        };
        lerp(out_enter, seg_start, seg_end, t_enter);
        lerp(out_exit, seg_start, seg_end, t_exit);
        let top = base.y + height;
        CylinderTest::Heights {
            enter_in_range: base.y <= out_enter.y && out_enter.y < top,
            exit_in_range: base.y <= out_exit.y && out_exit.y < top,
        }
    } else {
        if is_point_in_circle_xz(seg_start, radius, base) {
            if seg_start.y < base.y && base.y < seg_end.y {
                vec3::copy(out_enter, base);
                vec3::set(out_exit, base.x, base.y + height, base.z);
                return CylinderTest::Decided(true);
            }
            let top = base.y + height;
            if top < seg_start.y && seg_end.y < top {
                vec3::set(out_enter, base.x, top, base.z);
                vec3::copy(out_exit, base);
                return CylinderTest::Decided(true);
            }
        }
        CylinderTest::Decided(false)
    }
}

/// A segment against a vertical cylinder (the center of its base, a radius
/// and a height). Returns whether the segment passes through the cylinder's
/// side: the entry and exit points of the segment with the infinite
/// cylinder (clamped to the segment) are written to `out_enter` and
/// `out_exit`, and the segment counts as a hit if either lies from the
/// base up to, not including, the top.
///
/// A segment that is vertical (no horizontal extent) is a hit if it starts
/// inside the circle and crosses the base or the top plane in the right
/// direction (upwards through the base, downwards through the top), and then
/// the points are the base and the top center.
///
/// The outputs are written on a miss as well, when the segment reaches the
/// infinite cylinder but not the right heights. Three callers pass the same
/// array for both outputs, see
/// [`segment_cylinder_intersection_shared_output`].
#[doc(alias = "func_800F0734")]
pub fn segment_cylinder_intersection(
    seg_start: &Vec3,
    seg_end: &Vec3,
    base: &Vec3,
    radius: f32,
    height: f32,
    out_enter: &mut Vec3,
    out_exit: &mut Vec3,
) -> bool {
    match segment_cylinder_test(
        seg_start, seg_end, base, radius, height, out_enter, out_exit,
    ) {
        CylinderTest::Decided(hit) => hit,
        CylinderTest::Heights {
            enter_in_range,
            exit_in_range,
        } => enter_in_range || exit_in_range,
    }
}

/// [`segment_cylinder_intersection`] as three of its callers use it, with the
/// same array for `out_enter` and `out_exit`: the exit point overwrites the
/// entry point, so `out` holds the exit point, and the height test of the
/// entry point reads the exit point too; only the exit point decides.
#[doc(alias = "func_800F0734")]
pub fn segment_cylinder_intersection_shared_output(
    seg_start: &Vec3,
    seg_end: &Vec3,
    base: &Vec3,
    radius: f32,
    height: f32,
    out: &mut Vec3,
) -> bool {
    // Nothing is written on an early miss, so both start as the array was
    // and the exit point is the array afterwards.
    let mut enter = *out;
    let mut exit = *out;
    let test = segment_cylinder_test(
        seg_start, seg_end, base, radius, height, &mut enter, &mut exit,
    );
    *out = exit;
    match test {
        CylinderTest::Decided(hit) => hit,
        CylinderTest::Heights { exit_in_range, .. } => exit_in_range,
    }
}

/// Whether two segments cross in the XZ plane (the heights are ignored):
/// each segment's endpoints must not lie strictly on the same side of the
/// line through the other. Touching and collinear segments count as
/// crossing.
#[doc(alias = "func_800F0AA4")]
pub fn segments_intersect_xz(a_start: &Vec3, a_end: &Vec3, b_start: &Vec3, b_end: &Vec3) -> bool {
    let mut line_a = a_end.z - a_start.z;
    let mut line_b = a_start.x - a_end.x;
    let mut line_c = a_end.x * a_start.z - a_start.x * a_end.z;
    let mut side_start = line_a * b_start.x + line_b * b_start.z + line_c;
    let mut side_end = line_a * b_end.x + line_b * b_end.z + line_c;
    if side_start * side_end > 0.0 {
        return false;
    }
    line_a = b_end.z - b_start.z;
    line_b = b_start.x - b_end.x;
    line_c = b_end.x * b_start.z - b_start.x * b_end.z;
    side_start = line_a * a_start.x + line_b * a_start.z + line_c;
    side_end = line_a * a_end.x + line_b * a_end.z + line_c;
    if side_start * side_end > 0.0 {
        return false;
    }
    true
}

/// Whether a target lies in a cone: `offset` is the vector from the cone's
/// origin to the target, `axis` the cone's direction (of unit length, as
/// [`normalize_axis_and_cone_cosine`] leaves it), `max_distance` the length
/// of the cone along the axis and `min_cosine` the cosine of its half angle.
/// A zero offset is outside, a target farther along the axis than the
/// length is outside, and the cosine of the angle between axis and offset
/// must not be below the minimum.
///
/// The C calls the zero test without an argument; it tests `offset` (module
/// documentation).
#[doc(alias = "func_800F0BD0")]
pub fn is_in_cone(offset: &Vec3, axis: &Vec3, max_distance: f32, min_cosine: f32) -> bool {
    if vec3::is_zero(offset) {
        return false;
    }
    let along_axis = vec3::dot(axis, offset);
    if max_distance < along_axis {
        return false;
    }
    let offset_len = vec3::length(offset);
    let ratio = along_axis / offset_len;
    if ratio < min_cosine {
        return false;
    }
    true
}

/// Normalises a cone's axis in place and returns the cosine of the cone's
/// half angle: `length / sqrt(length² + radius²)` for a cone of the given
/// length along the axis and radius at its end. The result is the
/// `min_cosine` of [`is_in_cone`].
///
/// The original's first parameter (the cone's origin) is not read.
#[doc(alias = "func_800F0C68")]
pub fn normalize_axis_and_cone_cosine(axis: &mut Vec3, length: f32, radius: f32) -> f32 {
    vec3::normalize(axis);
    length / (length * length + radius * radius).sqrt()
}

/// A ray against a plane through `plane_point` with the given normal. If the
/// ray is not parallel to the plane (`dir · normal` is not zero), `origin`
/// is moved along `dir` to the point where it meets the plane and `true` is
/// returned; otherwise `origin` is left alone and the result is `false`. The
/// parameter can be negative: the plane may lie behind the ray.
#[doc(alias = "func_800F0CB4")]
pub fn ray_plane_intersection(
    origin: &mut Vec3,
    dir: &Vec3,
    plane_point: &Vec3,
    normal: &Vec3,
) -> bool {
    let denom = vec3::dot(dir, normal);
    if denom == 0.0 {
        return false;
    }
    let plane_dist = vec3::dot(normal, plane_point);
    let origin_dist = vec3::dot(origin, normal);
    let mut t = plane_dist - origin_dist;
    t /= denom;
    vec3::add_assign_scaled(origin, dir, t);
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v(x: f32, y: f32, z: f32) -> Vec3 {
        Vec3::new(x, y, z)
    }

    #[test]
    fn lerp_interpolates() {
        let mut dst = Vec3::ZERO;
        lerp(&mut dst, &v(0.0, 10.0, -4.0), &v(10.0, 20.0, 4.0), 0.5);
        assert_eq!(dst, v(5.0, 15.0, 0.0));
    }

    #[test]
    fn box_bounds_are_strict() {
        let (lo, hi) = (v(0.0, 0.0, 0.0), v(2.0, 2.0, 2.0));
        assert!(is_point_in_box(&lo, &hi, &v(1.0, 1.0, 1.0)));
        assert!(!is_point_in_box(&lo, &hi, &v(0.0, 1.0, 1.0)));
        assert!(!is_point_in_box(&lo, &hi, &v(1.0, 2.0, 1.0)));
        assert!(!is_point_in_box(&lo, &hi, &v(1.0, 1.0, 3.0)));
    }

    #[test]
    fn sphere_tests_include_the_surface() {
        let c = v(1.0, 1.0, 1.0);
        assert!(is_point_in_sphere(&c, 2.0, &v(3.0, 1.0, 1.0)));
        assert!(!is_point_in_sphere(&c, 2.0, &v(3.5, 1.0, 1.0)));
        assert!(spheres_overlap(&c, 1.0, &v(3.0, 1.0, 1.0), 1.0));
        assert!(!spheres_overlap(&c, 1.0, &v(3.5, 1.0, 1.0), 1.0));
    }

    #[test]
    fn circle_and_cylinder_tests() {
        let c = v(0.0, 10.0, 0.0);
        assert!(is_point_in_circle_xz(&c, 5.0, &v(3.0, 99.0, 4.0 - 0.5)));
        assert!(!is_point_in_circle_xz(&c, 5.0, &v(3.0, 0.0, 4.0)));
        assert!(is_point_in_cylinder(&c, 5.0, 4.0, -2.0, &v(1.0, 14.0, 1.0)));
        assert!(is_point_in_cylinder(&c, 5.0, 4.0, -2.0, &v(1.0, 8.0, 1.0)));
        assert!(!is_point_in_cylinder(
            &c,
            5.0,
            4.0,
            -2.0,
            &v(1.0, 14.5, 1.0)
        ));
        assert!(!is_point_in_cylinder(&c, 5.0, 4.0, -2.0, &v(1.0, 7.5, 1.0)));
    }

    #[test]
    fn integer_circle_wraps() {
        let c = IntVec3::new(0, 0, 0);
        assert!(is_point_in_circle_xz_int(&c, 5, &IntVec3::new(3, 9, 3)));
        assert!(!is_point_in_circle_xz_int(&c, 5, &IntVec3::new(3, 9, 4)));
        // 65536² wraps to 0 in 32 bits: the point counts as at the center.
        assert!(is_point_in_circle_xz_int(
            &c,
            1,
            &IntVec3::new(65_536, 0, 65_536)
        ));
    }

    #[test]
    fn closest_points_on_line_and_segment() {
        let mut out = Vec3::ZERO;
        let (a, b) = (v(0.0, 0.0, 0.0), v(10.0, 0.0, 0.0));
        closest_point_on_line(&mut out, &a, &b, &v(20.0, 5.0, 0.0));
        assert_eq!(out, v(20.0, 0.0, 0.0));
        closest_point_on_segment(&mut out, &a, &b, &v(20.0, 5.0, 0.0));
        assert_eq!(out, b);
        closest_point_on_segment(&mut out, &a, &b, &v(-3.0, 5.0, 0.0));
        assert_eq!(out, a);
        closest_point_on_segment(&mut out, &a, &b, &v(4.0, 5.0, 0.0));
        assert_eq!(out, v(4.0, 0.0, 0.0));
        // A segment shorter than the epsilon is its start.
        closest_point_on_segment(&mut out, &a, &v(0.05, 0.0, 0.0), &v(4.0, 5.0, 0.0));
        assert_eq!(out, a);
        closest_point_on_line(&mut out, &a, &v(0.05, 0.0, 0.0), &v(4.0, 5.0, 0.0));
        assert_eq!(out, a);
    }

    #[test]
    fn planes_and_triangles() {
        let mut out = Vec3::ZERO;
        project_onto_plane(
            &mut out,
            &v(0.0, 2.0, 0.0),
            &v(0.0, 1.0, 0.0),
            &v(3.0, 7.0, 4.0),
        );
        assert_eq!(out, v(3.0, 2.0, 4.0));
        let tri = [v(0.0, 1.0, 0.0), v(4.0, 1.0, 0.0), v(0.0, 1.0, 4.0)];
        project_onto_triangle_plane(&mut out, &tri, &v(1.0, 9.0, 1.0));
        assert_eq!(out, v(1.0, 1.0, 1.0));
        closest_point_on_triangle_edges(&mut out, &tri, &v(1.0, 1.0, 1.0));
        assert_eq!(out, v(1.0, 1.0, 0.0));
        closest_point_on_triangle_edges(&mut out, &tri, &v(5.0, 1.0, -1.0));
        assert_eq!(out, v(4.0, 1.0, 0.0));
    }

    #[test]
    fn ray_circle_roots() {
        let c = v(0.0, 0.0, 0.0);
        let origin = v(-5.0, 3.0, 0.0);
        let dir = v(1.0, 9.0, 0.0);
        assert_eq!(
            ray_circle_intersection_xz(&origin, &dir, &c, 2.0),
            Some(RayCircleHits::Two(7.0, 3.0))
        );
        assert_eq!(
            ray_circle_intersection_xz(&v(-5.0, 0.0, 2.0), &dir, &c, 2.0),
            Some(RayCircleHits::One(5.0))
        );
        assert_eq!(
            ray_circle_intersection_xz(&v(-5.0, 0.0, 3.0), &dir, &c, 2.0),
            None
        );
        // No horizontal direction.
        assert_eq!(
            ray_circle_intersection_xz(&origin, &v(0.0, 1.0, 0.0), &c, 2.0),
            None
        );
    }

    #[test]
    fn segment_cylinder_passes_through_the_side() {
        let base = v(0.0, 0.0, 0.0);
        let (mut enter, mut exit) = (Vec3::ZERO, Vec3::ZERO);
        let hit = segment_cylinder_intersection(
            &v(-8.0, 5.0, 0.0),
            &v(8.0, 5.0, 0.0),
            &base,
            2.0,
            10.0,
            &mut enter,
            &mut exit,
        );
        assert!(hit);
        assert_eq!(enter, v(-2.0, 5.0, 0.0));
        assert_eq!(exit, v(2.0, 5.0, 0.0));
        // Above the cylinder: written, but a miss.
        let hit = segment_cylinder_intersection(
            &v(-8.0, 15.0, 0.0),
            &v(8.0, 15.0, 0.0),
            &base,
            2.0,
            10.0,
            &mut enter,
            &mut exit,
        );
        assert!(!hit);
        assert_eq!(enter, v(-2.0, 15.0, 0.0));
        // A vertical segment up through the base.
        let hit = segment_cylinder_intersection(
            &v(0.5, -3.0, 0.0),
            &v(0.5, 3.0, 0.0),
            &base,
            2.0,
            10.0,
            &mut enter,
            &mut exit,
        );
        assert!(hit);
        assert_eq!(enter, base);
        assert_eq!(exit, v(0.0, 10.0, 0.0));
    }

    #[test]
    fn shared_output_tests_the_exit_point_only() {
        // The segment enters the cylinder's height range at the entry point
        // but leaves it above the top: two arrays say hit, one array says
        // miss (the entry point is overwritten by the exit point).
        let base = v(0.0, 0.0, 0.0);
        let (start, end) = (v(-4.0, 5.0, 0.0), v(4.0, 15.0, 0.0));
        let (mut enter, mut exit) = (Vec3::ZERO, Vec3::ZERO);
        assert!(segment_cylinder_intersection(
            &start, &end, &base, 2.0, 10.0, &mut enter, &mut exit
        ));
        let mut shared = Vec3::ZERO;
        assert!(!segment_cylinder_intersection_shared_output(
            &start,
            &end,
            &base,
            2.0,
            10.0,
            &mut shared
        ));
        assert_eq!(shared, exit);
    }

    #[test]
    fn segments_cross_in_xz() {
        let a = (v(0.0, 0.0, 0.0), v(10.0, 7.0, 10.0));
        assert!(segments_intersect_xz(
            &a.0,
            &a.1,
            &v(0.0, 1.0, 10.0),
            &v(10.0, 2.0, 0.0)
        ));
        assert!(!segments_intersect_xz(
            &a.0,
            &a.1,
            &v(0.0, 1.0, 10.0),
            &v(4.0, 2.0, 6.0)
        ));
    }

    #[test]
    fn collinear_segments_count_as_crossing_even_when_apart() {
        // The original's zero product of the two sides: reproduced.
        assert!(segments_intersect_xz(
            &v(0.0, 0.0, 0.0),
            &v(10.0, 0.0, 10.0),
            &v(20.0, 0.0, 20.0),
            &v(30.0, 0.0, 30.0)
        ));
    }

    #[test]
    fn vertical_segments_hit_only_through_the_base_up_or_the_top_down() {
        let base = v(0.0, 0.0, 0.0);
        let (mut a, mut b) = (Vec3::ZERO, Vec3::ZERO);
        let mut hit = |start_y: f32, end_y: f32| {
            segment_cylinder_intersection(
                &v(0.5, start_y, 0.0),
                &v(0.5, end_y, 0.0),
                &base,
                2.0,
                10.0,
                &mut a,
                &mut b,
            )
        };
        assert!(hit(-3.0, 3.0));
        assert!(hit(13.0, 7.0));
        assert!(!hit(3.0, -3.0));
        assert!(!hit(7.0, 13.0));
        assert!(!hit(3.0, 7.0));
    }

    #[test]
    fn cone_tests() {
        let mut axis = v(0.0, 0.0, 5.0);
        let cosine = normalize_axis_and_cone_cosine(&mut axis, 3.0, 4.0);
        assert_eq!(axis, v(0.0, 0.0, 1.0));
        assert_eq!(cosine, 0.6);
        assert!(is_in_cone(&v(0.0, 0.0, 2.0), &axis, 3.0, cosine));
        assert!(!is_in_cone(&v(0.0, 0.0, 4.0), &axis, 3.0, cosine));
        assert!(!is_in_cone(&v(0.0, 0.0, 0.0), &axis, 3.0, cosine));
        assert!(!is_in_cone(&v(2.0, 0.0, 1.0), &axis, 3.0, cosine));
    }

    #[test]
    fn ray_plane() {
        let mut origin = v(1.0, 5.0, 1.0);
        let up = v(0.0, 1.0, 0.0);
        assert!(ray_plane_intersection(
            &mut origin,
            &v(0.0, -1.0, 0.0),
            &v(0.0, 2.0, 0.0),
            &up
        ));
        assert_eq!(origin, v(1.0, 2.0, 1.0));
        let mut origin = v(1.0, 5.0, 1.0);
        assert!(!ray_plane_intersection(
            &mut origin,
            &v(1.0, 0.0, 0.0),
            &v(0.0, 2.0, 0.0),
            &up
        ));
        assert_eq!(origin, v(1.0, 5.0, 1.0));
    }
}
