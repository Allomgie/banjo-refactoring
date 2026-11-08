//! Matrices of `f32`: the 4×4 matrix of the game's transforms (transforming
//! points, directions and 4-vectors, the rotation about an axis, scale and
//! translation matrices, the product, the copy and the Euler angles) and the
//! 3×3 rotation matrix type.
//!
//! Ported from `core2/1ECBCC0.c` (the original's `ml_mtx_color`): the 11
//! matrix functions of its 32. The 20 colour functions of the same TU are in
//! [`color`](crate::math::color). `func_800F2984`, the look-at matrix that
//! also fills the reflection `LookAt` light struct of the renderer, is not
//! ported here: the mapping gives it to `bt_render::camera`, because its
//! second result is a light struct of the renderer's display lists, and it
//! stays deferred. [`Mat3`] is
//! the 3×3 rotation matrix of the quaternion unit (`core2/1EB2EF0.c`); no
//! function of this TU uses it.
//!
//! # Layout and convention
//!
//! The original's matrices are `f32[4][4]` (`MtxF`, catalogue entry
//! `Matrix4F`) and `f32[3][3]`, row-major. [`Mat4`] and [`Mat3`] keep the rows
//! in that order: `rows[i][j]` is the C's `m[i][j]`. The convention is that of
//! the N64's matrices: a point is a row vector that multiplies the matrix from
//! the left, so the translation sits in `rows[3][0..3]` and
//! [`multiply`]`(out, a, b)` applies `a` first, then `b`. The functions that
//! take a matrix in the C as `f32 *` or `u8 *` and index it with byte offsets
//! (`func_800F2454`, `func_800F24D0`, `func_800F2C1C`) read the same layout.
//!
//! # Shape of the functions
//!
//! As in [`vec3`]: the original writes through a destination pointer, and the
//! port keeps that shape. The destination is a `&mut` argument and comes
//! first, the sources are `&` arguments, and the components are written in
//! the original's order. Float operations keep the grouping and the operand
//! order of the C (R-4.5a). The vectors are [`Vec3`], and the C's `s32`
//! parameters that hold a pointer to a vector (the `in` of
//! `func_800F23D0`, `func_800F2454`, `func_800F24D0`) are `&Vec3`. A vector of
//! four components, which has no type of its own, is `[f32; 4]`.
//!
//! # Equivalence decisions
//!
//! - **Aliased arguments.** Two callers pass the same array as source and
//!   destination: `func_800F23D0` with `out == in` (`core2/1E7F6A0.c` and
//!   `core2/1E9E480.c`) and `func_800F27D4` with `out == b`
//!   (`core2/1E7F6A0.c`). The C copies the input vector into a local before
//!   it writes (`func_800F23D0`) and computes the whole product into a local
//!   matrix before it copies it out (`func_800F27D4`), so its result is that
//!   of separate arrays. A Rust function cannot take the same value as `&mut`
//!   and `&`: a caller copies the source first (`let b = *proj;`), and the
//!   result is the same. The oracle passes separate arrays, so it does not
//!   test the aliased call itself (\[A\] of the report). `func_800F2454`,
//!   `func_800F24D0` and `func_800F2D34` also copy their input first; no
//!   caller aliases them.
//! - **Missing return values.** `func_800F2704` (declared `int`) and
//!   `func_800F274C` (declared `s32`) have no `return`; the value they leave
//!   in `$v0` is the leftover of an inner call or loop. The two callers of
//!   `func_800F274C` ignore it, and `func_800F2704` has no caller; the port
//!   returns nothing.
//! - **Call without an argument.** `func_800F2704` calls `func_800F274C()`
//!   with no argument in the C (needed for the match). The matrix is still in
//!   `$a0`, so the call is the identity fill of the matrix; the port passes it
//!   explicitly (category D of the report).
//! - **Matrix passed as `f32 *`.** `func_800F23D0` takes the matrix as
//!   `f32 *` and the others as `u8 *`, `f32[4][4]` or `MtxF *`; all are the
//!   same 16 floats.
//! - **Sine and arcsine.** `func_800F254C` calls the sine functions of the
//!   trig unit (`func_800137F4` returns the sine and leaves the pair in two
//!   global words, which `func_80013788` reads); the port takes both from one
//!   [`SinCos`](crate::math::trig::SinCos) of
//!   [`sin_cos_degrees`](crate::math::trig::sin_cos_degrees). `func_800F2C1C`
//!   calls the arcsine, arccosine and cosine of the same unit. The sine table
//!   and the arcsine index are ROM content (D-18) that the trig module reads
//!   from its installed tables.
//! - **`func_800F2C1C` and the arccosine.** The C passes a second argument
//!   (`0.0`) to the arccosine, which takes one; the port omits it.
//!
//! # Functions without a caller
//!
//! `func_800F2454` and `func_800F2704` have no caller in the game (decomp
//! `dd255b2`); their docs say so.
//!
//! [`vec3`]: crate::math::vec3

use crate::math::scalar::abs_f32;
use crate::math::trig;
use crate::math::vec3::{self, Vec3};

/// A 4×4 matrix of `f32` (catalogue entry `Matrix4F`), rows in the
/// original's order.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Mat4 {
    /// The rows; `rows[i][j]` is the C's `m[i][j]`.
    pub rows: [[f32; 4]; 4],
}

/// A 3×3 matrix of `f32`, rows in the original's order.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Mat3 {
    /// The rows; `rows[i][j]` is the C's `m[i][j]`.
    pub rows: [[f32; 3]; 3],
}

/// The smallest `1 - |m[2][1]|` for which [`euler_angles_degrees`] reads the
/// first angle from the arcsine; at or below it the matrix is in gimbal lock.
/// A literal of the C (`1e-05f`).
pub const GIMBAL_LOCK_MARGIN: f32 = 1e-05;

/// The first Euler angle in gimbal lock, in degrees: a quarter turn.
const GIMBAL_LOCK_ANGLE_DEGREES: f32 = 90.0;

/// Transforms a point by a matrix, applying the translation.
///
/// The point is a row vector (the fourth component is 1), so
/// `dst[i] = ((p.x * m[0][i] + p.y * m[1][i]) + p.z * m[2][i]) + m[3][i]`.
/// The fourth column of the matrix is not read. `dst` is overwritten.
///
/// The C reads the point into a local first, so `dst` may be the point
/// itself; the port needs a copy of the point then (see the module
/// documentation).
#[doc(alias = "func_800F23D0")]
pub fn transform_point_row_vector(dst: &mut Vec3, matrix: &Mat4, point: &Vec3) {
    let m = &matrix.rows;
    dst.x = point.x * m[0][0] + point.y * m[1][0] + point.z * m[2][0] + m[3][0];
    dst.y = point.x * m[0][1] + point.y * m[1][1] + point.z * m[2][1] + m[3][1];
    dst.z = point.x * m[0][2] + point.y * m[1][2] + point.z * m[2][2] + m[3][2];
}

/// Transforms a direction by the upper-left 3×3 part of a matrix: the row
/// vector times the matrix, without the translation.
///
/// `dst[i] = (d.x * m[0][i] + d.y * m[1][i]) + d.z * m[2][i]`. The
/// translation row and the fourth column are not read. `dst` is overwritten.
///
/// No caller in the game (decomp `dd255b2`).
#[doc(alias = "func_800F2454")]
pub fn transform_direction_row_vector(dst: &mut Vec3, matrix: &Mat4, direction: &Vec3) {
    let m = &matrix.rows;
    dst.x = (direction.x * m[0][0] + direction.y * m[1][0]) + direction.z * m[2][0];
    dst.y = (direction.x * m[0][1] + direction.y * m[1][1]) + direction.z * m[2][1];
    dst.z = (direction.x * m[0][2] + direction.y * m[1][2]) + direction.z * m[2][2];
}

/// Transforms a direction by the transpose of the upper-left 3×3 part of a
/// matrix: the matrix times the direction as a column vector, without the
/// translation.
///
/// `dst[i] = (d.x * m[i][0] + d.y * m[i][1]) + d.z * m[i][2]`. For a
/// rotation matrix this is the inverse rotation of
/// [`transform_direction_row_vector`]. `dst` is overwritten.
///
/// The caller (`core2/1EE8860.c`) transforms the right and up vectors of the
/// environment-map texture coordinates of a model with it.
#[doc(alias = "func_800F24D0")]
pub fn transform_direction_column_vector(dst: &mut Vec3, matrix: &Mat4, direction: &Vec3) {
    let m = &matrix.rows;
    dst.x = (direction.x * m[0][0] + direction.y * m[0][1]) + direction.z * m[0][2];
    dst.y = (direction.x * m[1][0] + direction.y * m[1][1]) + direction.z * m[1][2];
    dst.z = (direction.x * m[2][0] + direction.y * m[2][1]) + direction.z * m[2][2];
}

/// Sets `matrix` to the rotation by `angle` degrees about `axis`, for the
/// row-vector convention (a point times the matrix is turned
/// counter-clockwise when seen from the tip of the axis).
///
/// The axis is normalised in place first (a zero axis stays zero and gives
/// the matrix of the cosine alone on the diagonal), then the matrix is
/// filled from the sine and cosine of the angle, after an identity fill that
/// leaves the translation row and the fourth column at identity values.
///
/// The one caller (`core2/1E7F6A0.c`, the tilt of a shadow's light direction)
/// passes the cross product of two unit vectors and the arccosine of 0.4.
///
/// # Panics
///
/// If `angle` exceeds about 7.7e11 degrees (its number of turns overflows an
/// `i32`), or if no sine table is installed (see
/// [`sin_cos_degrees`](trig::sin_cos_degrees)). The axis is normalised before
/// that, and the matrix is left alone.
#[doc(alias = "func_800F254C")]
pub fn set_rotation_axis_angle(matrix: &mut Mat4, axis: &mut Vec3, angle: f32) {
    vec3::normalize(axis);
    let trig::SinCos { sin, cos } = trig::sin_cos_degrees(angle);
    let one_minus_cos = 1.0 - cos;
    let xy = axis.x * axis.y * one_minus_cos;
    let yz = axis.y * axis.z * one_minus_cos;
    let zx = axis.z * axis.x * one_minus_cos;
    set_identity(matrix);
    let m = &mut matrix.rows;

    let square = axis.x * axis.x;
    m[0][0] = (1.0 - square) * cos + square;
    m[2][1] = yz - axis.x * sin;
    m[1][2] = axis.x * sin + yz;

    let square = axis.y * axis.y;
    m[1][1] = (1.0 - square) * cos + square;
    m[2][0] = axis.y * sin + zx;
    m[0][2] = zx - axis.y * sin;

    let square = axis.z * axis.z;
    m[2][2] = (1.0 - square) * cos + square;
    m[1][0] = xy - axis.z * sin;
    m[0][1] = axis.z * sin + xy;
}

/// Sets `matrix` to a scale matrix: the identity with the diagonal replaced
/// by `x`, `y` and `z` (and `m[3][3]` stored as 1 again).
///
/// The one caller (`core2/1EBB4F0.c`, the sprite renderer) scales by the
/// ratio of a requested size to the sprite's size, with `z` = 1.
#[doc(alias = "func_800F26B0")]
pub fn set_scale(matrix: &mut Mat4, x: f32, y: f32, z: f32) {
    set_identity(matrix);
    matrix.rows[0][0] = x;
    matrix.rows[1][1] = y;
    matrix.rows[2][2] = z;
    matrix.rows[3][3] = 1.0;
}

/// Sets `matrix` to a translation matrix: the identity with `x`, `y` and `z`
/// in the translation row `rows[3]`.
///
/// No caller in the game (decomp `dd255b2`). The C returns `int` without a
/// `return` statement; the port returns nothing.
#[doc(alias = "func_800F2704")]
pub fn set_translation(matrix: &mut Mat4, x: f32, y: f32, z: f32) {
    set_identity(matrix);
    matrix.rows[3][0] = x;
    matrix.rows[3][1] = y;
    matrix.rows[3][2] = z;
}

/// Sets `matrix` to the identity: 1 on the diagonal, 0 elsewhere.
///
/// The C returns `s32` without a `return` statement; the port returns
/// nothing.
#[doc(alias = "func_800F274C")]
pub fn set_identity(matrix: &mut Mat4) {
    for (i, row) in matrix.rows.iter_mut().enumerate() {
        for (j, cell) in row.iter_mut().enumerate() {
            *cell = if i == j { 1.0 } else { 0.0 };
        }
    }
}

/// The product `out = a * b`, with the row-vector convention: the transform
/// `a` applied first, then `b`.
///
/// Each element is the sum over `k` = 0 to 3 of `a[i][k] * b[k][j]`, added
/// one `k` after the other onto a start of 0.0. The C computes the whole
/// product in a local matrix and then copies it out, so `out` may be `a` or
/// `b`; the port needs a copy of that input then (see the module
/// documentation).
#[doc(alias = "func_800F27D4")]
pub fn multiply(out: &mut Mat4, a: &Mat4, b: &Mat4) {
    for i in 0..4 {
        for j in 0..4 {
            let mut sum = 0.0;
            for k in 0..4 {
                sum += a.rows[i][k] * b.rows[k][j];
            }
            out.rows[i][j] = sum;
        }
    }
}

/// Copies a matrix, element by element.
///
/// The C types the matrices as arrays of four four-float structs
/// (`R_F293C`); the elements are the same 16 floats.
#[doc(alias = "func_800F293C")]
pub fn copy(dst: &mut Mat4, src: &Mat4) {
    *dst = *src;
}

/// The Euler angles in degrees of the rotation part of a matrix: `angles.x`,
/// `angles.y` and `angles.z` about the X, Y and Z axes.
///
/// With `m` = `matrix.rows`: the first angle is the arcsine of `-m[2][1]`,
/// and the other two are the arcsines of `m[2][0]` and `m[0][1]` divided by
/// the cosine of the first angle (a reciprocal multiplied in). When
/// `1 - |m[2][1]|` is at most [`GIMBAL_LOCK_MARGIN`] the matrix is in gimbal
/// lock: the first angle is +90 for a negative `m[2][1]` and -90 otherwise,
/// the second is the arccosine of `m[0][0]` and the third is 0. The
/// translation row and the fourth column are not read.
///
/// The callers (`overlays/ch/exploder.c`, `newfreezy.c`, `skeletonexplode.c`)
/// pass the rotation matrix of a skeleton bone or of a piece.
///
/// # Panics
///
/// As [`arcsin_degrees`](trig::arcsin_degrees) and
/// [`arccos_degrees`](trig::arccos_degrees): for a quotient beyond the
/// arcsine's table (the arguments of a rotation matrix stay within it, up to
/// rounding), and if no table is installed.
#[doc(alias = "func_800F2C1C")]
pub fn euler_angles_degrees(angles: &mut Vec3, matrix: &Mat4) {
    let m = &matrix.rows;
    let cos_x = if GIMBAL_LOCK_MARGIN < 1.0 - abs_f32(m[2][1]) {
        let angle_x = trig::arcsin_degrees(-m[2][1]);
        angles.x = angle_x;
        trig::cos_degrees(angle_x)
    } else {
        angles.x = if m[2][1] < 0.0 {
            GIMBAL_LOCK_ANGLE_DEGREES
        } else {
            -GIMBAL_LOCK_ANGLE_DEGREES
        };
        0.0
    };
    if cos_x != 0.0 {
        let inverse_cos_x = 1.0 / cos_x;
        angles.y = trig::arcsin_degrees(m[2][0] * inverse_cos_x);
        angles.z = trig::arcsin_degrees(m[0][1] * inverse_cos_x);
    } else {
        angles.y = trig::arccos_degrees(m[0][0]);
        angles.z = 0.0;
    }
}

/// Transforms a 4-component row vector by a matrix:
/// `dst[j] = (((v[0] * m[0][j] + v[1] * m[1][j]) + v[2] * m[2][j]) + v[3] * m[3][j]`
/// for `j` = 0 to 3, written in that order.
///
/// The one caller (`core2/1EBCFC0.c`) transforms a vector by the renderer's
/// current matrix.
#[doc(alias = "func_800F2D34")]
pub fn transform_vec4(dst: &mut [f32; 4], matrix: &Mat4, vector: &[f32; 4]) {
    let m = &matrix.rows;
    for (j, out) in dst.iter_mut().enumerate() {
        *out =
            vector[0] * m[0][j] + vector[1] * m[1][j] + vector[2] * m[2][j] + vector[3] * m[3][j];
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::math::trig::{SINE_TABLE_LEN, SineTable, TWO_PI};

    fn v(x: f32, y: f32, z: f32) -> Vec3 {
        Vec3::new(x, y, z)
    }

    /// A matrix with the elements 1 to 16 in row order.
    fn counting() -> Mat4 {
        let mut matrix = Mat4::default();
        for (n, cell) in matrix.rows.iter_mut().flatten().enumerate() {
            *cell = n as f32 + 1.0;
        }
        matrix
    }

    /// The synthetic sine table of the tests of `trig` (`f32::sin` with the
    /// quarter points exact). Not the game's table (D-18): the module never
    /// builds one.
    fn install_test_table() {
        let words: Vec<u32> = (0..SINE_TABLE_LEN)
            .map(|k| {
                let exact = match k {
                    0 | 1024 => Some(0.0),
                    512 => Some(1.0),
                    1536 => Some(-1.0),
                    _ => None,
                };
                exact
                    .unwrap_or_else(|| (k as f32 * TWO_PI / SINE_TABLE_LEN as f32).sin())
                    .to_bits()
            })
            .collect();
        SineTable::from_words(&words).unwrap().install();
    }

    #[test]
    fn identity_scale_and_translation() {
        let mut matrix = counting();
        set_identity(&mut matrix);
        for (i, row) in matrix.rows.iter().enumerate() {
            for (j, cell) in row.iter().enumerate() {
                assert_eq!(*cell, if i == j { 1.0 } else { 0.0 });
            }
        }
        set_scale(&mut matrix, 2.0, 3.0, 4.0);
        assert_eq!(matrix.rows[0], [2.0, 0.0, 0.0, 0.0]);
        assert_eq!(matrix.rows[1], [0.0, 3.0, 0.0, 0.0]);
        assert_eq!(matrix.rows[2], [0.0, 0.0, 4.0, 0.0]);
        assert_eq!(matrix.rows[3], [0.0, 0.0, 0.0, 1.0]);
        set_translation(&mut matrix, 5.0, 6.0, 7.0);
        assert_eq!(matrix.rows[0], [1.0, 0.0, 0.0, 0.0]);
        assert_eq!(matrix.rows[3], [5.0, 6.0, 7.0, 1.0]);
    }

    #[test]
    fn the_translation_row_moves_points_but_not_directions() {
        let mut matrix = Mat4::default();
        set_translation(&mut matrix, 5.0, 6.0, 7.0);
        let mut out = Vec3::ZERO;
        transform_point_row_vector(&mut out, &matrix, &v(1.0, 2.0, 3.0));
        assert_eq!(out, v(6.0, 8.0, 10.0));
        transform_direction_row_vector(&mut out, &matrix, &v(1.0, 2.0, 3.0));
        assert_eq!(out, v(1.0, 2.0, 3.0));
        transform_direction_column_vector(&mut out, &matrix, &v(1.0, 2.0, 3.0));
        assert_eq!(out, v(1.0, 2.0, 3.0));
    }

    #[test]
    fn the_row_and_column_transforms_are_transposes() {
        let matrix = counting();
        let mut row = Vec3::ZERO;
        let mut column = Vec3::ZERO;
        transform_direction_row_vector(&mut row, &matrix, &v(1.0, 10.0, 100.0));
        transform_direction_column_vector(&mut column, &matrix, &v(1.0, 10.0, 100.0));
        // row: 1 * (1, 2, 3) + 10 * (5, 6, 7) + 100 * (9, 10, 11)
        assert_eq!(row, v(951.0, 1062.0, 1173.0));
        // column: 1 * (1, 5, 9) + 10 * (2, 6, 10) + 100 * (3, 7, 11)
        assert_eq!(column, v(321.0, 765.0, 1209.0));
        // The 4-vector transform with a zero fourth component is the row transform.
        let mut four = [0.0; 4];
        transform_vec4(&mut four, &matrix, &[1.0, 10.0, 100.0, 0.0]);
        assert_eq!([four[0], four[1], four[2]], [row.x, row.y, row.z]);
        assert_eq!(four[3], 1.0 * 4.0 + 10.0 * 8.0 + 100.0 * 12.0);
        transform_vec4(&mut four, &matrix, &[0.0, 0.0, 0.0, 1.0]);
        assert_eq!(four, [13.0, 14.0, 15.0, 16.0]);
    }

    #[test]
    fn the_product_applies_the_left_factor_first() {
        let mut scale = Mat4::default();
        let mut shift = Mat4::default();
        set_scale(&mut scale, 2.0, 2.0, 2.0);
        set_translation(&mut shift, 1.0, 0.0, 0.0);
        let mut product = Mat4::default();
        let mut out = Vec3::ZERO;
        // Scale first, then shift: (1, 0, 0) -> (2, 0, 0) -> (3, 0, 0).
        multiply(&mut product, &scale, &shift);
        transform_point_row_vector(&mut out, &product, &v(1.0, 0.0, 0.0));
        assert_eq!(out, v(3.0, 0.0, 0.0));
        // Shift first, then scale: (1, 0, 0) -> (2, 0, 0) -> (4, 0, 0).
        multiply(&mut product, &shift, &scale);
        transform_point_row_vector(&mut out, &product, &v(1.0, 0.0, 0.0));
        assert_eq!(out, v(4.0, 0.0, 0.0));
        // The identity is neutral, and a caller's copy of an aliased input works.
        let matrix = counting();
        let mut identity = Mat4::default();
        set_identity(&mut identity);
        let mut result = matrix;
        let source = result;
        multiply(&mut result, &identity, &source);
        assert_eq!(result, matrix);
        let mut copied = Mat4::default();
        copy(&mut copied, &matrix);
        assert_eq!(copied, matrix);
    }

    #[test]
    fn the_rotation_turns_counter_clockwise_about_the_axis() {
        install_test_table();
        let mut matrix = Mat4::default();
        // The axis is normalised in place.
        let mut axis = v(0.0, 0.0, 2.0);
        set_rotation_axis_angle(&mut matrix, &mut axis, 90.0);
        assert_eq!(axis, v(0.0, 0.0, 1.0));
        let mut out = Vec3::ZERO;
        transform_point_row_vector(&mut out, &matrix, &v(1.0, 0.0, 0.0));
        assert_eq!(out, v(0.0, 1.0, 0.0));
        // The translation row and the fourth column are the identity's.
        assert_eq!(matrix.rows[3], [0.0, 0.0, 0.0, 1.0]);
        assert_eq!(matrix.rows[0][3], 0.0);
        // The same turn about X and Y (right-hand rule): y -> z and z -> x.
        let mut axis = v(1.0, 0.0, 0.0);
        set_rotation_axis_angle(&mut matrix, &mut axis, 90.0);
        transform_point_row_vector(&mut out, &matrix, &v(0.0, 1.0, 0.0));
        assert_eq!(out, v(0.0, 0.0, 1.0));
        let mut axis = v(0.0, 1.0, 0.0);
        set_rotation_axis_angle(&mut matrix, &mut axis, 90.0);
        transform_point_row_vector(&mut out, &matrix, &v(0.0, 0.0, 1.0));
        assert_eq!(out, v(1.0, 0.0, 0.0));
        // The column transform is the inverse rotation.
        transform_direction_column_vector(&mut out, &matrix, &v(1.0, 0.0, 0.0));
        assert_eq!(out, v(0.0, 0.0, 1.0));
        // A zero axis stays zero and the matrix holds the cosine on the diagonal.
        let mut axis = Vec3::ZERO;
        set_rotation_axis_angle(&mut matrix, &mut axis, 0.0);
        assert_eq!(axis, Vec3::ZERO);
        assert_eq!(matrix.rows[0][0], 1.0);
        assert_eq!(matrix.rows[0][1], 0.0);
    }

    #[test]
    fn a_huge_angle_panics_after_the_axis_is_normalised() {
        install_test_table();
        let mut matrix = Mat4::default();
        let mut axis = v(0.0, 3.0, 0.0);
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            set_rotation_axis_angle(&mut matrix, &mut axis, 1.0e12);
        }));
        assert!(result.is_err());
        assert_eq!(matrix, Mat4::default());
    }
}
