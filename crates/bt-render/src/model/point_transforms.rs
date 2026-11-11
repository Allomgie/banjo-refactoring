//! The transforms of the packed vertex data of a model: the normals of the
//! lighting and environment map code, and the points of the morph and bone
//! animation code.
//!
//! Ported from four functions of the hand-written assembly unit
//! `core2/1EEFCA0` (no C source; decomp `dd255b2`); its fifth function is
//! [`matrix_pool_writer`](super::matrix_pool_writer).
//!
//! | Original | Rust |
//! |---|---|
//! | `func_801163B0` | [`rotate_packed_normals`] |
//! | `func_8011649C` | [`project_vectors_on_axis`] |
//! | `func_801164E0` | [`unpack_normals_with_projection`] |
//! | `func_80116568` | [`transform_points`], [`transform_points_in_place`] |
//!
//! Nothing is deferred.
//!
//! # What the original does
//!
//! A *packed normal* is a vertex's normal as three signed bytes in a 4-byte
//! record (the fourth byte is not read), each byte standing for a number
//! of 127ths. A *point* is three signed halfwords.
//!
//! - `func_801163B0` turns packed normals into float vectors, rotated by the
//!   upper-left 3x3 of a matrix (the animation of a morph: normals go
//!   through the same matrix as the points).
//! - `func_801164E0` turns packed normals into float vectors, and also gives
//!   the dot product of each with a direction. `func_8011649C` then replaces
//!   the first component of each of those vectors by its dot product with
//!   another direction. Together they are the environment map's texture
//!   coordinates (`core2/1EE8860`): the s coordinate from the first
//!   direction, the t coordinate from the second.
//! - `func_80116568` transforms points by a matrix (the upper 3x3 and the
//!   translation row) and rounds the result to halfwords.
//!
//! # Equivalence decisions
//!
//! - **Counts.** Every loop of the original is a do-while: it runs once
//!   before it tests the count, so a count of 0 or less processes one
//!   element. The functions take the count as the original does and run
//!   `max(count, 1)` elements; the slices must hold them (the original would
//!   read and write past the arrays, category A of the report: the port
//!   panics).
//! - **Packed normals** are `[i8; 3]`: the fourth byte of each record is not
//!   read and has no value here.
//! - **Rounding.** The point transform rounds with `round.w.s`: to the
//!   nearest integer, ties to even. `round.w.s` stops the game for a NaN, an
//!   infinity, a subnormal and a result outside the `i32` range as
//!   `trunc.w.s` does, so the port checks as
//!   [`truncate_to_i32`](bt_core::math::float::truncate_to_i32) does. The
//!   result is stored as a halfword: the low 16 bits.
//! - **The order of a trap.** `func_80116568` rounds the x and y results, stores x,
//!   rounds z, and stores y and z; the port stores in that order, so a stop
//!   in y leaves the element untouched and a stop in z leaves x stored.
//! - **Aliasing.** The callers pass the same array as the source and the
//!   destination of `func_80116568` (the morph code). Each element is read
//!   completely before it is written, so the result is that of separate
//!   arrays; [`transform_points_in_place`] is that use.
//! - **The coprocessor.** `func_80116568` sets the FR bit of the status
//!   register for its loop and clears it afterwards; it saves and restores
//!   `$f20`. Neither can be seen by a Rust caller.
//! - **The constant** 1/127 (`0x3C010204`, `D_80126630` and `D_80126634`,
//!   two copies of the same word in the data of the unit) is a float literal
//!   of the assembly, kept as a bit pattern (the report asks the author to
//!   approve this reading under R-1.10a).

use bt_core::math::matrix::Mat4;
use bt_core::math::vec3::Vec3;

/// One 127th: the weight of a packed normal's byte (`0x3C010204`).
const NORMAL_UNIT: f32 = f32::from_bits(0x3C01_0204);

/// A packed normal as the three floats it stands for: each byte (sign
/// extended) times [`NORMAL_UNIT`].
fn unpack(normal: [i8; 3]) -> Vec3 {
    Vec3::new(
        f32::from(normal[0]) * NORMAL_UNIT,
        f32::from(normal[1]) * NORMAL_UNIT,
        f32::from(normal[2]) * NORMAL_UNIT,
    )
}

/// The elements the original processes for a count (a do-while).
fn elements(count: i32) -> usize {
    usize::try_from(count.max(1)).expect("a positive count fits usize")
}

/// Rounds to the nearest integer, ties to even, like `round.w.s` and
/// `cvt.w.s` in the default rounding mode.
///
/// # Panics
///
/// Where the console stops the game: for NaN, infinity, a subnormal value
/// and a value outside the `i32` range.
pub(super) fn round_to_i32(value: f32) -> i32 {
    const I32_LIMIT: f32 = 2_147_483_648.0;
    assert!(
        (value == 0.0 || value.is_normal()) && (-I32_LIMIT..I32_LIMIT).contains(&value),
        "float-to-int conversion of {value:e} is out of range: the original raises a \
         floating-point exception here"
    );
    // lint: allow(float_to_int) the value is checked above and integral after rounding
    value.round_ties_even() as i32
}

/// Turns packed normals into float vectors rotated by the upper-left 3x3 of
/// `matrix`: `out[k]` is `n.z * m[2][i] + (n.y * m[1][i] + n.x * m[0][i])`
/// for column `i`, with `n` the unpacked normal `normals[k]`.
///
/// # Panics
///
/// If a slice is shorter than `max(count, 1)`.
#[doc(alias = "func_801163B0")]
pub fn rotate_packed_normals(normals: &[[i8; 3]], matrix: &Mat4, out: &mut [Vec3], count: i32) {
    let m = &matrix.rows;
    for k in 0..elements(count) {
        let n = unpack(normals[k]);
        out[k] = Vec3::new(
            n.z * m[2][0] + (n.y * m[1][0] + n.x * m[0][0]),
            n.z * m[2][1] + (n.y * m[1][1] + n.x * m[0][1]),
            n.z * m[2][2] + (n.y * m[1][2] + n.x * m[0][2]),
        );
    }
}

/// Replaces the first component of each vector by its dot product with
/// `axis`, `(v.x * a.x + v.y * a.y) + v.z * a.z`; the other components stay.
///
/// # Panics
///
/// If `vectors` is shorter than `max(count, 1)`.
#[doc(alias = "func_8011649C")]
pub fn project_vectors_on_axis(axis: &Vec3, vectors: &mut [Vec3], count: i32) {
    for vector in &mut vectors[..elements(count)] {
        vector.x = (vector.x * axis.x + vector.y * axis.y) + vector.z * axis.z;
    }
}

/// Turns packed normals into float vectors (`vectors[k]`, the unpacked
/// normal) and stores the dot product of each with `direction` in
/// `projections[k]`, `(n.x * d.x + n.y * d.y) + n.z * d.z`.
///
/// # Panics
///
/// If a slice is shorter than `max(count, 1)`.
#[doc(alias = "func_801164E0")]
pub fn unpack_normals_with_projection(
    direction: &Vec3,
    normals: &[[i8; 3]],
    vectors: &mut [Vec3],
    projections: &mut [f32],
    count: i32,
) {
    for k in 0..elements(count) {
        let n = unpack(normals[k]);
        vectors[k] = n;
        projections[k] = (n.x * direction.x + n.y * direction.y) + n.z * direction.z;
    }
}

/// Transforms one point; the stores in the order of the original.
fn transform_point(matrix: &Mat4, source: [i16; 3], destination: &mut [i16; 3]) {
    let m = &matrix.rows;
    let (x, y, z) = (
        f32::from(source[0]),
        f32::from(source[1]),
        f32::from(source[2]),
    );
    let fx = ((x * m[0][0] + m[3][0]) + y * m[1][0]) + z * m[2][0];
    let fy = ((x * m[0][1] + m[3][1]) + y * m[1][1]) + z * m[2][1];
    let fz = ((x * m[0][2] + m[3][2]) + y * m[1][2]) + z * m[2][2];
    let rx = round_to_i32(fx);
    let ry = round_to_i32(fy);
    destination[0] = rx as i16;
    let rz = round_to_i32(fz);
    destination[1] = ry as i16;
    destination[2] = rz as i16;
}

/// Transforms points by a matrix: `((x*m[0][i] + m[3][i]) + y*m[1][i]) +
/// z*m[2][i]` for each column `i`, rounded to the nearest integer and
/// stored as halfwords.
///
/// # Panics
///
/// If a slice is shorter than `max(count, 1)`, and where the console stops
/// the game in the rounding (see the module documentation).
#[doc(alias = "func_80116568")]
pub fn transform_points(
    matrix: &Mat4,
    source: &[[i16; 3]],
    destination: &mut [[i16; 3]],
    count: i32,
) {
    for k in 0..elements(count) {
        transform_point(matrix, source[k], &mut destination[k]);
    }
}

/// [`transform_points`] with one array as source and destination, as the
/// morph code calls `func_80116568`.
#[doc(alias = "func_80116568")]
pub fn transform_points_in_place(matrix: &Mat4, points: &mut [[i16; 3]], count: i32) {
    for point in &mut points[..elements(count)] {
        let source = *point;
        transform_point(matrix, source, point);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn identity() -> Mat4 {
        let mut m = Mat4::default();
        for i in 0..4 {
            m.rows[i][i] = 1.0;
        }
        m
    }

    #[test]
    fn unit_normals() {
        let mut out = [Vec3::new(9.0, 9.0, 9.0)];
        rotate_packed_normals(&[[127, 0, -127]], &identity(), &mut out, 1);
        assert!((out[0].x - 1.0).abs() < 1e-6 && (out[0].z + 1.0).abs() < 1e-6);
    }

    #[test]
    fn a_count_of_zero_runs_once() {
        let mut out = [Vec3::new(9.0, 9.0, 9.0); 2];
        rotate_packed_normals(&[[127, 0, 0], [127, 0, 0]], &identity(), &mut out, 0);
        assert!((out[0].x - 1.0).abs() < 1e-6);
        assert_eq!(out[1], Vec3::new(9.0, 9.0, 9.0));
    }

    #[test]
    fn projection_replaces_the_first_component() {
        let mut v = [Vec3::new(1.0, 2.0, 3.0)];
        project_vectors_on_axis(&Vec3::new(1.0, 1.0, 1.0), &mut v, 1);
        assert_eq!(v[0], Vec3::new(6.0, 2.0, 3.0));
    }

    #[test]
    fn unpacking_with_projection() {
        let mut vectors = [Vec3::default()];
        let mut dots = [0.0f32];
        unpack_normals_with_projection(
            &Vec3::new(1.0, 0.0, 0.0),
            &[[127, 127, 0]],
            &mut vectors,
            &mut dots,
            1,
        );
        assert!((dots[0] - 1.0).abs() < 1e-6);
        assert!((vectors[0].y - 1.0).abs() < 1e-6);
    }

    #[test]
    fn points_round_to_even() {
        let mut m = identity();
        m.rows[0][0] = 0.5;
        let mut dst = [[0i16; 3]];
        // 3 * 0.5 = 1.5 rounds to 2; 5 * 0.5 = 2.5 rounds to 2.
        transform_points(&m, &[[3, 0, 0]], &mut dst, 1);
        assert_eq!(dst[0][0], 2);
        transform_points(&m, &[[5, 0, 0]], &mut dst, 1);
        assert_eq!(dst[0][0], 2);
    }

    #[test]
    fn in_place_equals_separate() {
        let mut m = identity();
        m.rows[3][0] = 7.0;
        m.rows[1][0] = 2.0;
        let src = [[1i16, 2, 3], [-4, 5, -6]];
        let mut separate = [[0i16; 3]; 2];
        transform_points(&m, &src, &mut separate, 2);
        let mut in_place = src;
        transform_points_in_place(&m, &mut in_place, 2);
        assert_eq!(separate, in_place);
    }
}
