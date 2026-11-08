//! Quaternions: copy, conjugate, comparison, identity, product, conversion
//! to rotation matrices and from Euler angles, and spherical interpolation.
//!
//! Ported from two units of the original, all 12 functions:
//!
//! - `core2/1EB2EF0.c` (the quaternion library of the pose code): the 9
//!   functions `func_800D9600` to `func_800D9CE8`;
//! - the hand-written assembly unit `core2/1EB2C90.s` (the non-C unit
//!   1EB2C90 of the mapping, no C source): `func_800D93A0`, `func_800D9470`
//!   and `func_800D952C`, which the pose code uses for the conversion from
//!   Euler angles and for the product.
//!
//! Callers: the bone pose blend and the bone override list (`core2/1EB93C0.c`,
//! `1EBA250.c`), the model matrix list (`core2/1E875C0.c`), the view matrices
//! of `core2/1EA3AA0.c` and the dialog camera, and several overlays for
//! the conversion from Euler angles (`ch/newfreezy.c`, `ch/spotlight.c`, ...).
//!
//! | Original | Rust |
//! |---|---|
//! | `func_800D9600` | [`copy`] |
//! | `func_800D9624` | [`conjugate`] |
//! | `func_800D965C` | [`to_matrix4`] |
//! | `func_800D97E8` | [`equal`] |
//! | `func_800D9888` | [`slerp`] |
//! | `func_800D9AD4` | [`slerp_shortest`] |
//! | `func_800D9C34` | [`set_identity`] |
//! | `func_800D9C4C` | [`is_identity`] |
//! | `func_800D9CE8` | [`to_matrix3`] |
//! | `func_800D93A0` | [`from_euler_degrees_yxz`] |
//! | `func_800D952C` | [`from_euler_degrees_zyx`] |
//! | `func_800D9470` | [`multiply`] |
//!
//! # Type
//!
//! The original passes `f32[4]` arrays, stored (x, y, z, w), and the one
//! function without a caller takes a local struct `UnkStruct` (three words
//! and a float). They become [`Quat`] with named components (catalogue entry
//! `Quaternion`; the local view of `core2/1EB2EF0.c` is an alias of it). The
//! identity is (0, 0, 0, 1). The 4×4 and 3×3 matrices are
//! [`Mat4`] and [`Mat3`] of [`crate::math::matrix`], `rows[i][j]` being the
//! C's `m[i][j]`.
//!
//! # Shape of the functions
//!
//! As in [`crate::math::vec3`]: the original writes through a destination
//! pointer, and the port keeps that shape (`&mut` destination, `&` sources,
//! components written in the original's order). A function that reads a
//! source after it has stored into the destination (`func_800D9888`'s
//! last case) cannot take the same quaternion as source and destination in
//! Rust; none of the callers aliases them (their destinations are separate
//! pose entries or locals). `func_800D9470` reads all eight source components
//! before it stores, and `slerp_shortest` reads both sources before the call
//! that stores; the product is called with its destination equal to its first
//! source (`core2/1EBA250.c`, `ch/newfreezy.c`), so the caller copies the
//! first source first (`let a = *q;`), which gives the same result.
//!
//! # The angle functions
//!
//! Angles are degrees (ARCHITECTURE §4.11). The spherical interpolation uses
//! the arccosine and the sine in degrees of [`crate::math::trig`]; the
//! conversions from Euler angles use the sine and cosine in degrees. All read
//! the sine table installed from the ROM (D-18) and, for the arccosine, the
//! arcsine index.
//!
//! # Constants
//!
//! The interpolation's threshold (1e-5) is a literal of the C (`1e-05f`) that
//! the compiler put into the read-only data at `D_80125D20`; as a literal it
//! is code (R-1.10) and is [`SLERP_EPSILON`]. The oracle test checks it
//! against that word of the build. The 90 degrees of the fallback is an
//! immediate of the code.
//!
//! # Equivalence decisions
//!
//! - **The empty `if` of the two matrix functions.** Both start with an `if`
//!   that compares the four components with zero and has an empty body ("empty
//!   block needed for the match" in the C). It has no effect and is left out.
//! - **A zero quaternion** divides 2 by a squared length of zero. The result
//!   is infinity, and the next product with the zero components is an invalid
//!   operation, which stops the game on the console; Rust yields NaN
//!   (category A). The callers pass unit quaternions (made by
//!   [`from_euler_degrees_yxz`] and [`from_euler_degrees_zyx`], or stored
//!   rotations of a pose), so the case does not arise. The same holds for a
//!   quaternion whose squared length underflows to zero.
//! - **`copy`, `equal` and `set_identity`** are one-liners that the derived
//!   `Copy`, `PartialEq` and the constant [`Quat::IDENTITY`] also give. They
//!   stay as functions so that each original has a counterpart to compare
//!   (porting guide §6.8). `equal` compares the floats with `==` like the
//!   original (`-0.0` equals `0.0`, a NaN equals nothing).
//! - **`func_800D9C34` writes the three zero components as the integer 0**
//!   (the local struct has `s32` fields there) and the `w` as the bits of
//!   1.0. Both are the bits of `+0.0` and `1.0`, so it is the identity.
//!   No caller in the game (decomp `dd255b2`).
//! - **The spare floating-point registers.** `func_800D9470` moves `$f20`,
//!   `$f22` and `$f24` (callee-saved) through integer registers to use them,
//!   and `func_800D93A0` and `func_800D952C` save them on the stack. The port
//!   has no registers; nothing observes it.
//! - **A shortest-path negation** of `func_800D9AD4` is written as the
//!   negated copy `-q2`, component by component, so `-0.0` appears where the
//!   original's `neg.s` gives it.
//! - **Float to int and traps.** None of the functions converts to an integer
//!   itself. The sine and cosine of the trig unit can stop the game for an
//!   angle out of the range of their conversion (about 7.7e11 degrees); the
//!   interpolation and the Euler conversions pass that on (a panic of
//!   [`truncate_to_i32`](crate::math::float::truncate_to_i32)). The Euler
//!   angles are the rotations of an actor or a bone, never that large.
//! - **Stores before a trap.** The last case of [`slerp`] stores four
//!   components before it computes its two weights, as the original does,
//!   so a trap there leaves the destination written in both (the oracle test,
//!   built with `--release`, agrees on those cases; an optimised build is free
//!   to drop a store that precedes a panic, and nothing reads the half-written
//!   quaternion of a stopped game).

use crate::math::matrix::{Mat3, Mat4};
use crate::math::trig::{SinCos, arccos_degrees, sin_cos_degrees, sin_degrees};
use crate::math::vec3::Vec3;

/// The threshold of [`slerp`]: below it a quaternion pair counts as equal
/// (`1 - dot`) or as opposite (`1 + dot`). The `f32` nearest to 1e-5,
/// 9.999999747e-06.
#[doc(alias = "D_80125D20")]
pub const SLERP_EPSILON: f32 = 1.0e-5;

/// A quaternion (x, y, z, w) in the original's order: three components of
/// the axis scaled by the sine of half the angle, then the cosine of half the
/// angle.
///
/// `PartialEq` compares the components as floats (`-0.0 == 0.0`, a NaN is
/// unequal to everything), like the original's comparisons; see [`equal`].
/// There is no `Default`: the zero quaternion is not a rotation, and the
/// identity is [`Quat::IDENTITY`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Quat {
    /// The x component of the axis part.
    pub x: f32,
    /// The y component of the axis part.
    pub y: f32,
    /// The z component of the axis part.
    pub z: f32,
    /// The scalar part, the cosine of half the angle.
    pub w: f32,
}

impl Quat {
    /// The identity rotation, (0, 0, 0, 1); [`set_identity`] writes it.
    pub const IDENTITY: Quat = Quat {
        x: 0.0,
        y: 0.0,
        z: 0.0,
        w: 1.0,
    };

    /// A quaternion from its components.
    pub const fn new(x: f32, y: f32, z: f32, w: f32) -> Quat {
        Quat { x, y, z, w }
    }
}

/// Copies a quaternion.
///
/// The C has an implicit `int` return and no `return`; every caller declares
/// it `void`.
#[doc(alias = "func_800D9600")]
pub fn copy(dst: &mut Quat, src: &Quat) {
    dst.x = src.x;
    dst.y = src.y;
    dst.z = src.z;
    dst.w = src.w;
}

/// The conjugate: x, y and z negated, w kept. For a unit quaternion it is the
/// inverse rotation.
#[doc(alias = "func_800D9624")]
pub fn conjugate(dst: &mut Quat, src: &Quat) {
    dst.x = -src.x;
    dst.y = -src.y;
    dst.z = -src.z;
    dst.w = src.w;
}

/// The nine rotation elements shared by the two matrix conversions, as
/// `m[row][column]`: the standard formulas with the factor `2 / |q|²`, so
/// the quaternion need not be normalised.
fn rotation_elements(q: &Quat) -> [[f32; 3]; 3] {
    let scale = 2.0 / (q.x * q.x + q.y * q.y + q.z * q.z + q.w * q.w);
    let xs = q.x * scale;
    let ys = q.y * scale;
    let zs = q.z * scale;
    let wx = q.w * xs;
    let wy = q.w * ys;
    let wz = q.w * zs;
    let xx = q.x * xs;
    let xy = q.x * ys;
    let xz = q.x * zs;
    let yy = q.y * ys;
    let yz = q.y * zs;
    let zz = q.z * zs;
    [
        [1.0 - (yy + zz), xy + wz, xz - wy],
        [xy - wz, 1.0 - (xx + zz), yz + wx],
        [xz + wy, yz - wx, 1.0 - (xx + yy)],
    ]
}

/// The rotation matrix of a quaternion as a 4×4 matrix: the 3×3 rotation in
/// the upper left (row-vector convention, so the translation row is the
/// last), zeros in the last row and column, and 1 in the corner. Every
/// element is written.
///
/// The quaternion must not be zero (see the module documentation).
#[doc(alias = "func_800D965C")]
pub fn to_matrix4(q: &Quat, mtx: &mut Mat4) {
    let rotation = rotation_elements(q);
    for (row, elements) in rotation.iter().enumerate() {
        mtx.rows[row][..3].copy_from_slice(elements);
        mtx.rows[row][3] = 0.0;
    }
    mtx.rows[3] = [0.0, 0.0, 0.0, 1.0];
}

/// Whether two quaternions are equal component by component (float
/// comparison: `-0.0` equals `0.0`).
#[doc(alias = "func_800D97E8")]
pub fn equal(a: &Quat, b: &Quat) -> bool {
    a.x == b.x && a.y == b.y && a.z == b.z && a.w == b.w
}

/// 90 degrees: the angle of the fixed turn that [`slerp`] uses for nearly
/// opposite quaternions.
const QUARTER_TURN_DEGREES: f32 = 90.0;

/// Spherical linear interpolation from `q1` (at `t` = 0) to `q2` (at `t` = 1).
///
/// With `dot` the dot product of the two:
///
/// - **Nearly equal** (`1 - dot` not above [`SLERP_EPSILON`]): the weights are
///   the linear ones, `1 - t` and `t`.
/// - **General case:** the angle is the arccosine of `dot` in degrees, and the
///   weights are `sin((1 - t) * angle) / sin(angle)` and `sin(t * angle) /
///   sin(angle)`. If the sine of the angle is exactly zero the weights are
///   the linear ones again. (With `dot` this far from 1 and -1 the angle lies
///   between a quarter of a degree and 180 degrees, where the table's sine is
///   not zero, so that fallback is not reached through the table; it is kept
///   as the original has it.)
/// - **Nearly opposite** (`1 + dot` not above [`SLERP_EPSILON`]): the
///   interpolation has no unique path. The original turns `q1` through 90
///   degrees in a fixed plane: it stores (-y, x, -w, z) of `q1`, weights with
///   `sin((1 - t) * 90)` and `sin(t * 90)`, and blends the first three
///   components of `q1` and that quaternion. **The fourth component is not
///   blended:** it is the third component of `q1` (`dst.w = q1.z`).
///
/// The result is not normalised, and `t` outside 0 to 1 extrapolates. For
/// the shortest path use [`slerp_shortest`]. `dst` must not be `q1`.
///
/// # Panics
///
/// If the angle of a sine is out of the range of its conversion (about
/// 7.7e11 degrees, from a huge `t`), or if the tables are not installed.
#[doc(alias = "func_800D9888")]
pub fn slerp(dst: &mut Quat, q1: &Quat, q2: &Quat, t: f32) {
    let dot = q1.x * q2.x + q1.y * q2.y + q1.z * q2.z + q1.w * q2.w;
    if 1.0 + dot > SLERP_EPSILON {
        let (w1, w2);
        if 1.0 - dot > SLERP_EPSILON {
            let theta = arccos_degrees(dot);
            let sin_theta = sin_degrees(theta);
            if sin_theta != 0.0 {
                w1 = sin_degrees((1.0 - t) * theta) / sin_theta;
                w2 = sin_degrees(t * theta) / sin_theta;
            } else {
                w1 = 1.0 - t;
                w2 = t;
            }
        } else {
            w1 = 1.0 - t;
            w2 = t;
        }
        dst.x = w1 * q1.x + w2 * q2.x;
        dst.y = w1 * q1.y + w2 * q2.y;
        dst.z = w1 * q1.z + w2 * q2.z;
        dst.w = w1 * q1.w + w2 * q2.w;
    } else {
        dst.x = -q1.y;
        dst.y = q1.x;
        dst.z = -q1.w;
        dst.w = q1.z;
        let w1 = sin_degrees((1.0 - t) * QUARTER_TURN_DEGREES);
        let w2 = sin_degrees(t * QUARTER_TURN_DEGREES);
        dst.x = w1 * q1.x + w2 * dst.x;
        dst.y = w1 * q1.y + w2 * dst.y;
        dst.z = w1 * q1.z + w2 * dst.z;
    }
}

/// [`slerp`] along the shortest path: `q2` is negated when it lies on the
/// far side of `q1`, which is when the squared distance to `q1` is larger
/// than the squared distance to `-q1` (`|q1 - q2|² > |q1 + q2|²`). Both
/// quaternions describe the same rotation, so only the path changes.
///
/// # Panics
///
/// As [`slerp`].
#[doc(alias = "func_800D9AD4")]
pub fn slerp_shortest(dst: &mut Quat, q1: &Quat, q2: &Quat, t: f32) {
    let diff = Quat::new(q1.x - q2.x, q1.y - q2.y, q1.z - q2.z, q1.w - q2.w);
    let diff_sq = (diff.x * diff.x) + (diff.y * diff.y) + (diff.z * diff.z) + (diff.w * diff.w);
    let sum = Quat::new(q1.x + q2.x, q1.y + q2.y, q1.z + q2.z, q1.w + q2.w);
    let sum_sq = (sum.x * sum.x) + (sum.y * sum.y) + (sum.z * sum.z) + (sum.w * sum.w);
    if diff_sq <= sum_sq {
        slerp(dst, q1, q2, t);
        return;
    }
    let negated = Quat::new(-q2.x, -q2.y, -q2.z, -q2.w);
    slerp(dst, q1, &negated, t);
}

/// Sets the identity quaternion, (0, 0, 0, 1).
///
/// No caller in the game (decomp `dd255b2`).
#[doc(alias = "func_800D9C34")]
pub fn set_identity(q: &mut Quat) {
    *q = Quat::IDENTITY;
}

/// Whether `q` is exactly the identity, (0, 0, 0, 1) (float comparison, so
/// `-0.0` counts as 0).
#[doc(alias = "func_800D9C4C")]
pub fn is_identity(q: &Quat) -> bool {
    q.x == 0.0 && q.y == 0.0 && q.z == 0.0 && q.w == 1.0
}

/// The rotation matrix of a quaternion as a 3×3 matrix: the upper left of
/// [`to_matrix4`], with the same formulas. Every element is written.
///
/// The quaternion must not be zero (see the module documentation).
#[doc(alias = "func_800D9CE8")]
pub fn to_matrix3(q: &Quat, mtx: &mut Mat3) {
    mtx.rows = rotation_elements(q);
}

/// The half-angle sine and cosine of the three Euler angles (degrees), in
/// the order the two conversions use: x, y, z.
///
/// Each angle is halved first (`* 0.5`), and the three sine-cosine pairs are
/// taken in order x, y, z.
fn half_angle_sin_cos(angles: &Vec3) -> [SinCos; 3] {
    let half_x = angles.x * 0.5;
    let half_y = angles.y * 0.5;
    let half_z = angles.z * 0.5;
    let x = sin_cos_degrees(half_x);
    let y = sin_cos_degrees(half_y);
    let z = sin_cos_degrees(half_z);
    [x, y, z]
}

/// The quaternion of three Euler angles in degrees, composed as the product
/// `qy * qx * qz` of [`multiply`], where `qx`, `qy` and `qz` are the
/// rotations of the angle about each axis (the sine of half the angle on that
/// axis, the cosine in `w`). The angles are (x, y, z).
///
/// Used by the actors' rotation setters (`ch/newfreezy.c`, `ch/robot.c`, ...),
/// the camera views (`core2/1EA3AA0.c`) and the pose code (`core2/1EB93C0.c`).
///
/// # Panics
///
/// If an angle is out of the range of the sine's conversion (about 1.5e12
/// degrees before halving), or if no sine table is installed.
#[doc(alias = "func_800D93A0")]
pub fn from_euler_degrees_yxz(dst: &mut Quat, angles: &Vec3) {
    let [x, y, z] = half_angle_sin_cos(angles);
    let cos_x_cos_y = x.cos * y.cos;
    let sin_x_cos_y = x.sin * y.cos;
    let cos_x_sin_y = x.cos * y.sin;
    let sin_x_sin_y = x.sin * y.sin;
    dst.x = sin_x_cos_y * z.cos + cos_x_sin_y * z.sin;
    dst.y = cos_x_sin_y * z.cos - sin_x_cos_y * z.sin;
    dst.z = cos_x_cos_y * z.sin - sin_x_sin_y * z.cos;
    dst.w = cos_x_cos_y * z.cos + sin_x_sin_y * z.sin;
}

/// The quaternion of three Euler angles in degrees, composed as the product
/// `qz * qy * qx` of [`multiply`] (the axis rotations as in
/// [`from_euler_degrees_yxz`]). The angles are (x, y, z). The bone override
/// list uses it for rotation entries (`core2/1EBA250.c`).
///
/// Differs from [`from_euler_degrees_yxz`] only in the sign of the second
/// term of the first two components.
///
/// # Panics
///
/// As [`from_euler_degrees_yxz`].
#[doc(alias = "func_800D952C")]
pub fn from_euler_degrees_zyx(dst: &mut Quat, angles: &Vec3) {
    let [x, y, z] = half_angle_sin_cos(angles);
    let cos_x_cos_y = x.cos * y.cos;
    let sin_x_cos_y = x.sin * y.cos;
    let cos_x_sin_y = x.cos * y.sin;
    let sin_x_sin_y = x.sin * y.sin;
    dst.x = sin_x_cos_y * z.cos - cos_x_sin_y * z.sin;
    dst.y = cos_x_sin_y * z.cos + sin_x_cos_y * z.sin;
    dst.z = cos_x_cos_y * z.sin - sin_x_sin_y * z.cos;
    dst.w = cos_x_cos_y * z.cos + sin_x_sin_y * z.sin;
}

/// The Hamilton product `a * b` of two quaternions (x, y, z, w). The bone
/// override list composes the rotations of its entries with it. Not
/// normalised.
///
/// All eight source components are read before the first store, so the
/// original allows `dst` to be `a` or `b`; in Rust the caller copies the
/// source first.
#[doc(alias = "func_800D9470")]
pub fn multiply(dst: &mut Quat, a: &Quat, b: &Quat) {
    let x = a.x * b.w + a.y * b.z - a.z * b.y + a.w * b.x;
    let y = a.y * b.w - a.x * b.z + a.z * b.x + a.w * b.y;
    let z = a.x * b.y - a.y * b.x + a.z * b.w + a.w * b.z;
    let w = a.w * b.w - (a.x * b.x + a.y * b.y + a.z * b.z);
    dst.x = x;
    dst.y = y;
    dst.z = z;
    dst.w = w;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::math::trig::{SINE_TABLE_LEN, SineTable, TWO_PI};

    /// The synthetic sine table of the tests of `trig` (`f32::sin` with the
    /// quarter points exact), so that installing it here and there agrees.
    /// Not the game's table (D-18): the module never builds one.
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

    fn q(x: f32, y: f32, z: f32, w: f32) -> Quat {
        Quat::new(x, y, z, w)
    }

    #[test]
    fn the_epsilon_is_the_single_float_of_1e_minus_5() {
        assert_eq!(SLERP_EPSILON.to_bits(), 0x3727_C5AC);
    }

    #[test]
    fn copy_conjugate_equal_and_identity() {
        let mut d = Quat::IDENTITY;
        copy(&mut d, &q(1.0, 2.0, 3.0, 4.0));
        assert_eq!(d, q(1.0, 2.0, 3.0, 4.0));
        conjugate(&mut d, &q(1.0, -2.0, 0.0, 4.0));
        assert_eq!(d.x, -1.0);
        assert_eq!(d.y, 2.0);
        assert!(d.z.is_sign_negative() && d.z == 0.0);
        assert_eq!(d.w, 4.0);
        assert!(equal(&q(0.0, 1.0, 2.0, 3.0), &q(-0.0, 1.0, 2.0, 3.0)));
        assert!(!equal(&q(0.0, 1.0, 2.0, 3.0), &q(0.0, 1.0, 2.0, 3.5)));
        let mut i = q(5.0, 5.0, 5.0, 5.0);
        set_identity(&mut i);
        assert!(is_identity(&i));
        assert!(is_identity(&q(-0.0, 0.0, -0.0, 1.0)));
        assert!(!is_identity(&q(0.0, 0.0, 0.0, -1.0)));
        assert!(!is_identity(&q(0.0, 1e-9, 0.0, 1.0)));
    }

    #[test]
    fn the_identity_gives_the_identity_matrices() {
        let mut m4 = Mat4 {
            rows: [[7.0; 4]; 4],
        };
        to_matrix4(&Quat::IDENTITY, &mut m4);
        for (i, row) in m4.rows.iter().enumerate() {
            for (j, value) in row.iter().enumerate() {
                assert_eq!(*value, if i == j { 1.0 } else { 0.0 }, "[{i}][{j}]");
            }
        }
        let mut m3 = Mat3 {
            rows: [[7.0; 3]; 3],
        };
        to_matrix3(&Quat::IDENTITY, &mut m3);
        for (i, row) in m3.rows.iter().enumerate() {
            for (j, value) in row.iter().enumerate() {
                assert_eq!(*value, if i == j { 1.0 } else { 0.0 }, "[{i}][{j}]");
            }
        }
    }

    #[test]
    fn a_quarter_turn_about_z_in_both_matrices() {
        // 90 degrees about z: (0, 0, sin 45, cos 45); scale-free by 2 / |q|^2.
        let h = std::f32::consts::FRAC_1_SQRT_2;
        let mut m4 = Mat4::default();
        let mut m3 = Mat3::default();
        to_matrix4(&q(0.0, 0.0, h, h), &mut m4);
        to_matrix3(&q(0.0, 0.0, h, h), &mut m3);
        // Row-vector convention: rows[0] = image of the x axis.
        let near = |a: f32, b: f32| (a - b).abs() < 1e-6;
        assert!(near(m4.rows[0][0], 0.0) && near(m4.rows[0][1], 1.0));
        assert!(near(m4.rows[1][0], -1.0) && near(m4.rows[1][1], 0.0));
        assert_eq!(m4.rows[3], [0.0, 0.0, 0.0, 1.0]);
        for i in 0..3 {
            assert_eq!(m4.rows[i][3], 0.0);
            assert_eq!(&m4.rows[i][..3], &m3.rows[i][..]);
        }
    }

    #[test]
    fn the_matrix_does_not_need_a_unit_quaternion() {
        let mut a = Mat3::default();
        let mut b = Mat3::default();
        to_matrix3(&q(0.0, 0.0, 0.5, 0.5), &mut a);
        to_matrix3(&q(0.0, 0.0, 2.0, 2.0), &mut b);
        for (ra, rb) in a.rows.iter().zip(&b.rows) {
            for (x, y) in ra.iter().zip(rb) {
                assert!((x - y).abs() < 1e-6);
            }
        }
    }

    #[test]
    fn the_product_follows_hamilton() {
        let mut d = Quat::IDENTITY;
        // i * j = k.
        multiply(&mut d, &q(1.0, 0.0, 0.0, 0.0), &q(0.0, 1.0, 0.0, 0.0));
        assert_eq!(d, q(0.0, 0.0, 1.0, 0.0));
        // The identity is neutral on both sides.
        let a = q(0.1, 0.2, 0.3, 0.4);
        multiply(&mut d, &a, &Quat::IDENTITY);
        assert_eq!(d, a);
        multiply(&mut d, &Quat::IDENTITY, &a);
        assert_eq!(d, a);
        // i * i = -1.
        multiply(&mut d, &q(1.0, 0.0, 0.0, 0.0), &q(1.0, 0.0, 0.0, 0.0));
        assert_eq!(d, q(0.0, 0.0, 0.0, -1.0));
    }

    #[test]
    fn the_euler_conversions_are_products_of_the_axis_rotations() {
        install_test_table();
        let angles = Vec3::new(30.0, 50.0, 70.0);
        let axis = |angle: f32, which: usize| {
            let half = angle * 0.5;
            let (s, c) = (
                crate::math::trig::sin_degrees(half),
                crate::math::trig::cos_degrees(half),
            );
            let mut v = [0.0f32; 3];
            v[which] = s;
            Quat::new(v[0], v[1], v[2], c)
        };
        let (qx, qy, qz) = (axis(30.0, 0), axis(50.0, 1), axis(70.0, 2));
        let mut yx = Quat::IDENTITY;
        let mut yxz = Quat::IDENTITY;
        multiply(&mut yx, &qy, &qx);
        multiply(&mut yxz, &yx, &qz);
        let mut got = Quat::IDENTITY;
        from_euler_degrees_yxz(&mut got, &angles);
        let near = |a: &Quat, b: &Quat| {
            (a.x - b.x).abs() < 1e-5
                && (a.y - b.y).abs() < 1e-5
                && (a.z - b.z).abs() < 1e-5
                && (a.w - b.w).abs() < 1e-5
        };
        assert!(near(&got, &yxz), "{got:?} {yxz:?}");
        let mut zy = Quat::IDENTITY;
        let mut zyx = Quat::IDENTITY;
        multiply(&mut zy, &qz, &qy);
        multiply(&mut zyx, &zy, &qx);
        from_euler_degrees_zyx(&mut got, &angles);
        assert!(near(&got, &zyx), "{got:?} {zyx:?}");
        // Zero angles give the identity in both.
        from_euler_degrees_yxz(&mut got, &Vec3::ZERO);
        assert!(is_identity(&got));
        from_euler_degrees_zyx(&mut got, &Vec3::ZERO);
        assert!(is_identity(&got));
    }

    #[test]
    fn slerp_of_nearly_equal_quaternions_is_linear() {
        // dot = 1: the linear weights (no table is read).
        let a = q(0.0, 0.0, 0.0, 1.0);
        let mut d = Quat::IDENTITY;
        slerp(&mut d, &a, &a, 0.25);
        assert_eq!(d, a);
        let b = q(0.0, 0.0, 0.0, 1.0);
        slerp(&mut d, &a, &b, 0.5);
        assert_eq!(d, a);
    }

    #[test]
    fn slerp_of_opposite_quaternions_turns_through_a_quarter() {
        install_test_table();
        // dot = -1 (so 1 + dot = 0): the fixed 90 degree turn; w is q1.z.
        let a = q(0.5, 0.5, 0.5, 0.5);
        let b = q(-0.5, -0.5, -0.5, -0.5);
        let mut d = Quat::IDENTITY;
        slerp(&mut d, &a, &b, 0.0);
        // t = 0: weights (sin 90 = 1, sin 0 = 0): the first three of a.
        assert_eq!((d.x, d.y, d.z), (0.5, 0.5, 0.5));
        assert_eq!(d.w, a.z, "the fourth component is q1.z, not blended");
        slerp(&mut d, &a, &b, 1.0);
        // t = 1: weights (0, 1): the rotated quaternion (-y, x, -w).
        assert_eq!((d.x, d.y, d.z), (-0.5, 0.5, -0.5));
        assert_eq!(d.w, a.z);
    }

    #[test]
    fn the_shortest_path_flips_the_far_quaternion() {
        install_test_table();
        // q2 = -q1 describes the same rotation: the flip makes the pair
        // equal (dot = 1), so the linear weights give q1 back.
        let a = q(0.5, 0.5, 0.5, 0.5);
        let b = q(-0.5, -0.5, -0.5, -0.5);
        let mut d = Quat::IDENTITY;
        slerp_shortest(&mut d, &a, &b, 0.5);
        assert_eq!(d, a);
    }
}
