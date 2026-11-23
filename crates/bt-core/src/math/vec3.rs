//! Three-component vectors of `f32`, `i32` and `i16`: arithmetic,
//! conversions, products, lengths and distances, normalising, directions
//! from angles and rotations.
//!
//! Ported from `core2/1EC8070.c` (the original's `ml_vec3` library): all 66
//! functions. About 80 TUs of the game call them. [`reflect`] also stands
//! for its copy `func_800F059C` in the geometry unit (`core2/1EC9740.c`); the
//! port merges duplicates of the original. The angles are degrees
//! (ARCHITECTURE §4.11), the sine and cosine come from [`trig`].
//!
//! # Types
//!
//! The original passes `f32[3]`, `s32[3]` and `s16[3]` arrays and untyped
//! pointers to them. They become three small structs with named components:
//! [`Vec3`] (catalogue entry `Vec3`), [`IntVec3`] (`IntVec3`) and
//! [`ShortVec3`] (`ShortVec3`). The in-memory layout is not modelled; the
//! components keep the order x, y, z.
//!
//! # Shape of the functions
//!
//! The original writes its results through a destination pointer, and the
//! port keeps that shape: a destination is a `&mut` argument, the sources are
//! `&` arguments, and the components are written one after the other in the
//! original's order. Float operations keep the grouping and operand order of
//! the C (R-4.5a). The names are what the functions do (R-5.1); the original
//! names are `#[doc(alias)]`.
//!
//! The original does not mind when the destination is also a source, and the
//! callers use it (the three single-axis rotations with `dst == src` in about
//! 50 calls, `func_800EFDE8`, `func_800EFA98`, `func_800EE780` and
//! `func_800EFB24` in a few). A Rust function cannot take the same vector as
//! `&mut` and `&`; a caller copies the source first (`let src = *v;`). The
//! functions the callers alias read each source component before they write
//! the same component of the destination (or have read the whole source
//! before the first write), so the copy gives the result the original gives.
//! The cross product does not have that property, and no caller aliases it
//! (a scan of the calls for two identical arguments).
//!
//! # Sine and cosine
//!
//! The direction and rotation functions call the sine functions of the trig
//! unit. In the C these are the pairs `func_800137F4` (returns the sine)
//! then `func_80013788` (the cosine), and `func_800137AC` (**returns the
//! cosine**) then `func_800137C4` (the sine), each pair left in two global
//! words by the first call. The port takes both from one
//! [`SinCos`](crate::math::trig::SinCos) ([`sin_cos_degrees`]), as the trig port documents. The C's
//! local names are swapped in the functions that start with the second pair
//! (`func_800EF7B0`, `func_800EF8BC`, `func_800EF934`, `func_800EF9A8` and
//! `func_800EFD60`: a variable called `sine` holds the cosine): the port names
//! the values for what they are, and keeps the order of the products and sums
//! as written, term by term. The oracle test compares every one of them.
//!
//! The original also leaves the last pair in the two global words after each
//! of these functions. The port has no such words; the callers always read
//! the cosine or the sine from a call straight after the sine function (the
//! trig port assumes the same, \[A\] of its report).
//!
//! # Equivalence decisions
//!
//! - **Float to integer.** `func_800EE904`, `func_800EE940` and
//!   `func_800EF0B4` convert with [`truncate_to_i32`] (R-4.5b), which panics
//!   where the console stops the game; a store into an `s16` keeps the low 16
//!   bits.
//! - **Integer arithmetic.** The `s32` cross product and the `s16` sum wrap as
//!   the machine code does (`wrapping_*`); the result of the cross product is
//!   converted to `f32` after the integer subtraction.
//! - **`func_800EEFFC`** is a non-matching fragment in the C: it computes the
//!   square root of x² + z² and drops the result, and is declared `int`. The
//!   build leaves the root in `$f0`, every caller declares the function `f32`
//!   and uses the value, so it is ported as the length in the XZ plane,
//!   [`length_xz`]. The C multiplies the squared z by 1.0 (and copies the
//!   operands) for the match; the port leaves that out, it changes no value.
//! - **Stores before a trap.** The original stores each component as it
//!   computes it, so a trap in a later sine call leaves the earlier
//!   components written. The port writes in the same order, and an
//!   unoptimised build leaves the same components written, but an optimised
//!   build may drop a store that precedes a panic (seen in the oracle test
//!   with `--release`). The console stops at the trap, so no game state
//!   depends on the half-written vector; the oracle test keeps the angles
//!   that are evaluated after a store inside the table's domain, and the unit
//!   tests check that a huge second or third angle panics.
//! - **`func_800EED58` and `func_800EEDA0`** have no `return` when the first
//!   or the second component differs. The value they leave in `$v0` in that
//!   case is 0 (the oracle compares the register); the port returns `false`.
//! - **Missing return values.** `func_800EFA20`, `func_800EFA88`, `func_800EF080`,
//!   `func_800EF0B4`, `func_800EF11C`, `func_800EF174`, `func_800EFB24` and
//!   `func_800EFB58` are declared with the implicit `int` of K&R C and return
//!   nothing meaningful; the port returns nothing.
//! - **`func_800EFA6C`** is a K&R definition with `s16` parameters; the
//!   callers pass `int` expressions, so the port takes `i16` and the caller
//!   truncates, as the C does by itself.
//! - **Square roots** are the `sqrtf` of the libultra, one `sqrt.s`, which is
//!   [`f32::sqrt`]; the sums under it are non-negative, so the console's
//!   trap for `sqrt` of a negative number cannot happen.
//!
//! # Functions without a caller
//!
//! `func_800EF080`, `func_800EF49C` and `func_800EFD60` have no caller in the
//! game (decomp `dd255b2`); their docs say so.
//!
//! [`trig`]: crate::math::trig

use crate::math::float::truncate_to_i32;
use crate::math::scalar::abs_f32;
use crate::math::trig::{cos_degrees, normalize_degrees, sin_cos_degrees};
use crate::math::vec2::Vec2;

/// A vector of three `f32`: a position, an offset, a velocity or a direction.
///
/// `PartialEq` compares the components as floats (`-0.0 == 0.0`, a NaN is
/// unequal to everything), like the original's comparisons; see [`equal`].
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Vec3 {
    /// First component.
    pub x: f32,
    /// Second component (up, in the game's world).
    pub y: f32,
    /// Third component.
    pub z: f32,
}

impl Vec3 {
    /// The zero vector.
    pub const ZERO: Vec3 = Vec3 {
        x: 0.0,
        y: 0.0,
        z: 0.0,
    };

    /// A vector from its components.
    pub const fn new(x: f32, y: f32, z: f32) -> Vec3 {
        Vec3 { x, y, z }
    }
}

/// A vector of three `i32`: a position on the integer grid of the map.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct IntVec3 {
    /// First component.
    pub x: i32,
    /// Second component.
    pub y: i32,
    /// Third component.
    pub z: i32,
}

impl IntVec3 {
    /// A vector from its components.
    pub const fn new(x: i32, y: i32, z: i32) -> IntVec3 {
        IntVec3 { x, y, z }
    }
}

/// A vector of three `i16`: a compact position or offset of the game's data.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ShortVec3 {
    /// First component.
    pub x: i16,
    /// Second component.
    pub y: i16,
    /// Third component.
    pub z: i16,
}

impl ShortVec3 {
    /// A vector from its components.
    pub const fn new(x: i16, y: i16, z: i16) -> ShortVec3 {
        ShortVec3 { x, y, z }
    }
}

/// The factor of the octagonal distance: the tangent of 22.5 degrees,
/// `sqrt(2) - 1`, written as a literal in the C.
#[doc(alias = "D_80125EA0")]
const OCTAGON_FACTOR: f32 = 0.414_213_57;

/// Truncates a float and keeps the low 16 bits, as a store of the result of
/// `trunc.w.s` into an `s16` does.
fn truncate_to_i16(value: f32) -> i16 {
    truncate_to_i32(value) as i16
}

// ---------------------------------------------------------------------------
// Copy, set, clear
// ---------------------------------------------------------------------------

/// Copies `src` into `dst`.
#[doc(alias = "func_800EE7F8")]
#[doc(alias = "ml_vec3f_copy")]
pub fn copy(dst: &mut Vec3, src: &Vec3) {
    dst.x = src.x;
    dst.y = src.y;
    dst.z = src.z;
}

/// Copies a vector of `i16`.
#[doc(alias = "func_800EE814")]
#[doc(alias = "ml_vec3s_copy")]
#[doc(alias = "gspropctrl_entrypoint_10")]
pub fn copy_short(dst: &mut ShortVec3, src: &ShortVec3) {
    dst.x = src.x;
    dst.y = src.y;
    dst.z = src.z;
}

/// Copies a vector of `i32`.
#[doc(alias = "func_800EE830")]
#[doc(alias = "ml_vec3i_copy")]
pub fn copy_int(dst: &mut IntVec3, src: &IntVec3) {
    dst.x = src.x;
    dst.y = src.y;
    dst.z = src.z;
}

/// Sets the three components.
#[doc(alias = "func_800EFA4C")]
pub fn set(dst: &mut Vec3, x: f32, y: f32, z: f32) {
    dst.x = x;
    dst.y = y;
    dst.z = z;
}

/// Sets the three components of a vector of `i16`.
///
/// The original is a K&R function whose parameters are `s16`; the caller
/// passes `int` expressions and the store keeps their low 16 bits, which is
/// what the `as i16` of the caller does here.
#[doc(alias = "func_800EFA6C")]
pub fn set_short(dst: &mut ShortVec3, x: i16, y: i16, z: i16) {
    dst.x = x;
    dst.y = y;
    dst.z = z;
}

/// Sets the three components of a vector of `i32`.
#[doc(alias = "func_800EFA88")]
pub fn set_int(dst: &mut IntVec3, x: i32, y: i32, z: i32) {
    dst.x = x;
    dst.y = y;
    dst.z = z;
}

/// Sets all components to zero.
///
/// Also `func_80115F98` of `core2/1EEF790.c`, the same computation (it
/// stores the third component first, which nothing can observe), compared
/// against the original in the specification of [`spatial`](crate::math::spatial).
#[doc(alias = "func_800EFD24")]
#[doc(alias = "ml_vec3f_clear")]
#[doc(alias = "func_80115F98")]
pub fn clear(vec: &mut Vec3) {
    vec.x = 0.0;
    vec.y = 0.0;
    vec.z = 0.0;
}

/// Sets all components of a vector of `i32` to zero.
#[doc(alias = "func_800EFD3C")]
#[doc(alias = "ml_vec3i_clear")]
pub fn clear_int(vec: &mut IntVec3) {
    vec.x = 0;
    vec.y = 0;
    vec.z = 0;
}

/// Sets all components of a vector of `i16` to zero.
#[doc(alias = "func_800EFD4C")]
#[doc(alias = "ml_vec3s_clear")]
pub fn clear_short(vec: &mut ShortVec3) {
    vec.x = 0;
    vec.y = 0;
    vec.z = 0;
}

// ---------------------------------------------------------------------------
// Conversions
// ---------------------------------------------------------------------------

/// Converts a vector of `i32` to `f32` (rounding to nearest, as `cvt.s.w`).
#[doc(alias = "func_800EE84C")]
#[doc(alias = "ml_vec3i_to_vec3f")]
pub fn int_to_float(dst: &mut Vec3, src: &IntVec3) {
    dst.x = src.x as f32;
    dst.y = src.y as f32;
    dst.z = src.z as f32;
}

/// Converts a vector of `i16` to `f32`.
#[doc(alias = "func_800EE88C")]
#[doc(alias = "ml_vec3s_to_vec3f")]
#[doc(alias = "gspropctrl_entrypoint_11")]
pub fn short_to_float(dst: &mut Vec3, src: &ShortVec3) {
    dst.x = f32::from(src.x);
    dst.y = f32::from(src.y);
    dst.z = f32::from(src.z);
}

/// Widens a vector of `i16` to `i32`.
#[doc(alias = "func_800EE8CC")]
#[doc(alias = "ml_vec3s_to_vec3i")]
#[doc(alias = "gspropctrl_entrypoint_9")]
pub fn short_to_int(dst: &mut IntVec3, src: &ShortVec3) {
    dst.x = i32::from(src.x);
    dst.y = i32::from(src.y);
    dst.z = i32::from(src.z);
}

/// Makes a vector from a point of the XZ plane: `(x, 0, z)` from the
/// [`Vec2`] `(x, z)`, whose second component is the depth here.
#[doc(alias = "func_800EE8E8")]
#[doc(alias = "ml_vec2f_to_vec3f")]
pub fn xz_to_vec3(dst: &mut Vec3, src: &Vec2) {
    dst.x = src.x;
    dst.y = 0.0;
    dst.z = src.y;
}

/// Converts a vector of `f32` to `i32`, truncating towards zero.
///
/// # Panics
///
/// If a component is NaN, infinite, subnormal or outside the `i32` range,
/// where the console stops the game (R-4.5b). The original has stored the
/// components before it (module documentation, "Stores before a trap").
#[doc(alias = "func_800EE904")]
#[doc(alias = "ml_vec3f_to_vec3i")]
pub fn float_to_int(dst: &mut IntVec3, src: &Vec3) {
    dst.x = truncate_to_i32(src.x);
    dst.y = truncate_to_i32(src.y);
    dst.z = truncate_to_i32(src.z);
}

/// Converts a vector of `f32` to `i16`: truncated to an `i32` first, then
/// the low 16 bits are stored (a value beyond the `i16` range wraps).
///
/// # Panics
///
/// As [`float_to_int`].
#[doc(alias = "func_800EE940")]
#[doc(alias = "ml_vec3f_to_vec3s")]
pub fn float_to_short(dst: &mut ShortVec3, src: &Vec3) {
    dst.x = truncate_to_i16(src.x);
    dst.y = truncate_to_i16(src.y);
    dst.z = truncate_to_i16(src.z);
}

// ---------------------------------------------------------------------------
// Sums, differences and scaling
// ---------------------------------------------------------------------------

/// `dst = a + b`.
#[doc(alias = "func_800EE780")]
#[doc(alias = "ml_vec3f_sum")]
pub fn add(dst: &mut Vec3, a: &Vec3, b: &Vec3) {
    dst.x = a.x + b.x;
    dst.y = a.y + b.y;
    dst.z = a.z + b.z;
}

/// `dst = a + b * scale`.
#[doc(alias = "func_800EE7B4")]
#[doc(alias = "ml_vec3f_scaled_sum")]
pub fn add_scaled(dst: &mut Vec3, a: &Vec3, b: &Vec3, scale: f32) {
    dst.x = a.x + b.x * scale;
    dst.y = a.y + b.y * scale;
    dst.z = a.z + b.z * scale;
}

/// `dst += src`.
#[doc(alias = "func_800EF04C")]
pub fn add_assign(dst: &mut Vec3, src: &Vec3) {
    dst.x += src.x;
    dst.y += src.y;
    dst.z += src.z;
}

/// `dst += src` for vectors of `i16`; the sum wraps in 16 bits (the original
/// adds as `int` and stores the low half).
///
/// No caller in the game (decomp `dd255b2`).
#[doc(alias = "func_800EF080")]
pub fn add_assign_short(dst: &mut ShortVec3, src: &ShortVec3) {
    dst.x = dst.x.wrapping_add(src.x);
    dst.y = dst.y.wrapping_add(src.y);
    dst.z = dst.z.wrapping_add(src.z);
}

/// Adds a vector of `f32` to a vector of `i16`: each sum is computed in
/// `f32`, truncated towards zero and stored in 16 bits.
///
/// # Panics
///
/// As [`float_to_int`], for a sum outside the `i32` range.
#[doc(alias = "func_800EF0B4")]
pub fn add_assign_float_to_short(dst: &mut ShortVec3, src: &Vec3) {
    dst.x = truncate_to_i16(f32::from(dst.x) + src.x);
    dst.y = truncate_to_i16(f32::from(dst.y) + src.y);
    dst.z = truncate_to_i16(f32::from(dst.z) + src.z);
}

/// Adds a vector of `i16` to a vector of `f32`.
#[doc(alias = "func_800EF11C")]
pub fn add_assign_short_to_float(dst: &mut Vec3, src: &ShortVec3) {
    dst.x += f32::from(src.x);
    dst.y += f32::from(src.y);
    dst.z += f32::from(src.z);
}

/// `dst += src * scale`.
#[doc(alias = "func_800EF174")]
pub fn add_assign_scaled(dst: &mut Vec3, src: &Vec3, scale: f32) {
    dst.x += src.x * scale;
    dst.y += src.y * scale;
    dst.z += src.z * scale;
}

/// `dst -= src`.
#[doc(alias = "func_800EF3DC")]
#[doc(alias = "ml_vec3f_subtract")]
pub fn subtract_assign(dst: &mut Vec3, src: &Vec3) {
    dst.x -= src.x;
    dst.y -= src.y;
    dst.z -= src.z;
}

/// `dst = a - b`.
#[doc(alias = "func_800EFB24")]
pub fn subtract(dst: &mut Vec3, a: &Vec3, b: &Vec3) {
    dst.x = a.x - b.x;
    dst.y = a.y - b.y;
    dst.z = a.z - b.z;
}

/// `dst = a - b` for vectors of `i32` (wrapping).
#[doc(alias = "func_800EFB58")]
pub fn subtract_int(dst: &mut IntVec3, a: &IntVec3, b: &IntVec3) {
    dst.x = a.x.wrapping_sub(b.x);
    dst.y = a.y.wrapping_sub(b.y);
    dst.z = a.z.wrapping_sub(b.z);
}

/// `vec *= scale`.
#[doc(alias = "func_800EF334")]
#[doc(alias = "ml_vec3f_apply_scale")]
pub fn scale_assign(vec: &mut Vec3, scale: f32) {
    vec.x *= scale;
    vec.y *= scale;
    vec.z *= scale;
}

/// `dst = src * scale`.
#[doc(alias = "func_800EFA20")]
pub fn scale_into(dst: &mut Vec3, src: &Vec3, scale: f32) {
    dst.x = src.x * scale;
    dst.y = src.y * scale;
    dst.z = src.z * scale;
}

// ---------------------------------------------------------------------------
// Products, lengths and distances
// ---------------------------------------------------------------------------

/// The cross product `a × b`.
///
/// The destination must not be one of the sources: the original does not
/// guard against it either, and would read overwritten components.
#[doc(alias = "func_800EE97C")]
#[doc(alias = "ml_vec3f_cross_product")]
pub fn cross(dst: &mut Vec3, a: &Vec3, b: &Vec3) {
    dst.x = a.y * b.z - a.z * b.y;
    dst.y = a.z * b.x - a.x * b.z;
    dst.z = a.x * b.y - a.y * b.x;
}

/// The cross product of two vectors of `i32`, computed in 32-bit integers
/// (the products and the difference wrap) and converted to `f32` at the end.
#[doc(alias = "func_800EE9EC")]
#[doc(alias = "ml_vec3i_cross_product")]
pub fn cross_int(dst: &mut Vec3, a: &IntVec3, b: &IntVec3) {
    dst.x = a.y.wrapping_mul(b.z).wrapping_sub(a.z.wrapping_mul(b.y)) as f32;
    dst.y = a.z.wrapping_mul(b.x).wrapping_sub(a.x.wrapping_mul(b.z)) as f32;
    dst.z = a.x.wrapping_mul(b.y).wrapping_sub(a.y.wrapping_mul(b.x)) as f32;
}

/// The dot product `a · b`.
#[doc(alias = "func_800EEAA4")]
#[doc(alias = "ml_vec3f_dot_product")]
pub fn dot(a: &Vec3, b: &Vec3) -> f32 {
    a.x * b.x + a.y * b.y + a.z * b.z
}

/// The distance between two points.
#[doc(alias = "func_800EEAD4")]
#[doc(alias = "ml_vec3f_distance")]
pub fn distance(a: &Vec3, b: &Vec3) -> f32 {
    distance_squared(a, b).sqrt()
}

/// The squared distance between two points.
#[doc(alias = "func_800EEB40")]
#[doc(alias = "ml_vec3f_distance_sq")]
pub fn distance_squared(a: &Vec3, b: &Vec3) -> f32 {
    let dx = a.x - b.x;
    let dy = a.y - b.y;
    let dz = a.z - b.z;
    dx * dx + dy * dy + dz * dz
}

/// The length of a vector: `((x² + y²) + z²)` under a square root.
#[doc(alias = "func_800EEF94")]
pub fn length(vec: &Vec3) -> f32 {
    let mut sum = vec.x * vec.x;
    sum += vec.y * vec.y;
    sum += vec.z * vec.z;
    sum.sqrt()
}

/// The squared length of a vector.
#[doc(alias = "func_800EEFD4")]
pub fn length_squared(vec: &Vec3) -> f32 {
    vec.x * vec.x + vec.y * vec.y + vec.z * vec.z
}

/// The length of a vector in the XZ plane, `sqrt(x² + z²)`.
///
/// The original is a non-matching fragment that drops the root and is
/// declared `int` (see the module documentation); callers use it as an `f32`
/// ("speed" of a velocity, distance of an offset).
#[doc(alias = "func_800EEFFC")]
pub fn length_xz(vec: &Vec3) -> f32 {
    (vec.x * vec.x + vec.z * vec.z).sqrt()
}

/// The squared length of a vector in the XZ plane, `z² + x²`.
#[doc(alias = "func_800EF030")]
pub fn length_squared_xz(vec: &Vec3) -> f32 {
    vec.z * vec.z + vec.x * vec.x
}

/// The distance between two points in the XZ plane; zero when both
/// differences are zero.
#[doc(alias = "func_800EFB8C")]
pub fn distance_xz(a: &Vec3, b: &Vec3) -> f32 {
    let dx = a.x - b.x;
    let dz = a.z - b.z;
    if dx == 0.0 && dz == 0.0 {
        return 0.0;
    }
    let dist_sq = dx * dx + dz * dz;
    dist_sq.sqrt()
}

/// An approximation of the distance in the XZ plane by an octagon: the sum of
/// the absolute differences, minus the smaller one times `sqrt(2) - 1`.
#[doc(alias = "func_800EFBFC")]
pub fn distance_xz_octagon(a: &Vec3, b: &Vec3) -> f32 {
    let abs_dx = abs_f32(b.x - a.x);
    let abs_dz = abs_f32(b.z - a.z);
    let smaller = if abs_dx < abs_dz { abs_dx } else { abs_dz };
    abs_dx + abs_dz - smaller * OCTAGON_FACTOR
}

/// The squared distance between two points in the XZ plane; zero when both
/// differences are zero.
#[doc(alias = "func_800EFC7C")]
pub fn distance_squared_xz(a: &Vec3, b: &Vec3) -> f32 {
    let dx = a.x - b.x;
    let dz = a.z - b.z;
    if dx != 0.0 || dz != 0.0 {
        dx * dx + dz * dz
    } else {
        0.0
    }
}

// ---------------------------------------------------------------------------
// Comparisons
// ---------------------------------------------------------------------------

/// Whether all three components are equal (float comparison, so `-0.0`
/// equals `0.0` and a NaN equals nothing).
#[doc(alias = "func_800EECE0")]
pub fn equal(a: &Vec3, b: &Vec3) -> bool {
    a.x == b.x && a.y == b.y && a.z == b.z
}

/// Whether all three components of two vectors of `i32` are equal.
///
/// The C has no `return` when the first or second components differ and
/// leaves 0 in the result register then.
#[doc(alias = "func_800EED58")]
pub fn equal_int(a: &IntVec3, b: &IntVec3) -> bool {
    a.x == b.x && a.y == b.y && a.z == b.z
}

/// Whether all three components of two vectors of `i16` are equal.
///
/// Like [`equal_int`], the C has no `return` for the unequal case.
#[doc(alias = "func_800EEDA0")]
pub fn equal_short(a: &ShortVec3, b: &ShortVec3) -> bool {
    a.x == b.x && a.y == b.y && a.z == b.z
}

/// Whether every component of `a` is within `tolerance` of the one of `b`
/// (strictly less than, per axis, tested x first).
#[doc(alias = "func_800EEDE8")]
pub fn is_near(a: &Vec3, b: &Vec3, tolerance: f32) -> bool {
    abs_f32(a.x - b.x) < tolerance
        && abs_f32(a.y - b.y) < tolerance
        && abs_f32(a.z - b.z) < tolerance
}

/// Whether the vector is the zero vector (`-0.0` counts as zero, a NaN does
/// not).
#[doc(alias = "func_800EEEA8")]
pub fn is_zero(vec: &Vec3) -> bool {
    !((vec.x != 0.0) || (vec.y != 0.0) || (vec.z != 0.0))
}

/// Whether any component is nonzero: the complement of [`is_zero`].
#[doc(alias = "func_800EEF24")]
pub fn is_nonzero(vec: &Vec3) -> bool {
    (vec.x != 0.0) || (vec.y != 0.0) || (vec.z != 0.0)
}

// ---------------------------------------------------------------------------
// Normalising and lengths set
// ---------------------------------------------------------------------------

/// Normalises a vector in place; a vector of zero length is left as it is.
#[doc(alias = "func_800EF2A0")]
pub fn normalize(vec: &mut Vec3) {
    let length_sq = vec.x * vec.x + vec.y * vec.y + vec.z * vec.z;
    if length_sq != 0.0 {
        let length = length_sq.sqrt();
        vec.x *= 1.0 / length;
        vec.y *= 1.0 / length;
        vec.z *= 1.0 / length;
    }
}

/// Scales a vector to the given length; a vector of zero length is left as
/// it is.
#[doc(alias = "func_800EF368")]
#[doc(alias = "ml_vec3f_set_length")]
pub fn set_length(vec: &mut Vec3, target_length: f32) {
    let length_sq = vec.x * vec.x + vec.y * vec.y + vec.z * vec.z;
    if length_sq != 0.0 {
        scale_assign(vec, target_length / length_sq.sqrt());
    }
}

/// Writes `src` normalised into `dst`; a vector of zero length is copied.
///
/// The original takes the destination as an `s32` holding an address.
#[doc(alias = "func_800EF410")]
pub fn normalize_into(dst: &mut Vec3, src: &Vec3) {
    let length_sq = (src.x * src.x + src.y * src.y) + src.z * src.z;
    if length_sq != 0.0 {
        scale_into(dst, src, 1.0 / length_sq.sqrt());
    } else {
        copy(dst, src);
    }
}

/// Writes `src` scaled to the given length into `dst`; a vector of zero
/// length is copied.
#[doc(alias = "func_800EFA98")]
pub fn set_length_into(dst: &mut Vec3, src: &Vec3, length: f32) {
    let length_sq = (src.x * src.x + src.y * src.y) + src.z * src.z;
    if length_sq != 0.0 {
        let factor = length / length_sq.sqrt();
        scale_into(dst, src, factor);
    } else {
        copy(dst, src);
    }
}

/// Wraps each component, as an angle in degrees, into `[0, 360]`
/// ([`normalize_degrees`]).
///
/// # Panics
///
/// As [`normalize_degrees`].
///
/// No caller in the game (decomp `dd255b2`).
#[doc(alias = "func_800EF49C")]
pub fn normalize_angles(vec: &mut Vec3) {
    vec.x = normalize_degrees(vec.x);
    vec.y = normalize_degrees(vec.y);
    vec.z = normalize_degrees(vec.z);
}

// ---------------------------------------------------------------------------
// Directions from angles
// ---------------------------------------------------------------------------

/// The direction in the XZ plane of a yaw, scaled by `length`:
/// `(sin yaw * length, 0, cos yaw * length)`.
///
/// # Panics
///
/// If the angle's number of turns does not fit an `i32` (the trap of the
/// sine in degrees, see [`sin_cos_degrees`]). Nothing is written then.
#[doc(alias = "func_800EEB9C")]
pub fn set_xz_direction(dst: &mut Vec3, yaw: f32, length: f32) {
    let angle = sin_cos_degrees(yaw);
    dst.x = angle.sin * length;
    dst.y = 0.0;
    dst.z = angle.cos * length;
}

/// Like [`set_xz_direction`] but leaves the Y component alone.
///
/// # Panics
///
/// As [`set_xz_direction`].
#[doc(alias = "func_800EFCD8")]
pub fn set_xz_direction_keep_y(dst: &mut Vec3, yaw: f32, length: f32) {
    let angle = sin_cos_degrees(yaw);
    let x = angle.sin * length;
    dst.x = x;
    dst.z = angle.cos * length;
}

/// Adds the XZ direction of a yaw, scaled by `length`, to `dst`:
/// `x += length * sin yaw`, `z += length * cos yaw`.
///
/// # Panics
///
/// As [`set_xz_direction`].
#[doc(alias = "func_800EF1B8")]
pub fn add_assign_xz_direction(dst: &mut Vec3, yaw: f32, length: f32) {
    let angle = sin_cos_degrees(yaw);
    dst.x += length * angle.sin;
    dst.z += length * angle.cos;
}

/// Adds the direction of a pitch and a yaw, scaled by `length`, to `dst`.
///
/// The horizontal part is `cos pitch * length`, split by the yaw into x
/// (sine) and z (cosine); the vertical part is `length * sin pitch`.
///
/// # Panics
///
/// As [`set_xz_direction`], for either angle. The original has added the Y
/// component when the yaw is the one that traps.
#[doc(alias = "func_800EF214")]
pub fn add_assign_direction(dst: &mut Vec3, pitch: f32, yaw: f32, length: f32) {
    let pitch_angle = sin_cos_degrees(pitch);
    let horizontal = pitch_angle.cos * length;
    dst.y += length * pitch_angle.sin;
    // The store must happen before the yaw's table lookup, which can stop (the
    // optimiser would otherwise move it behind the possible panic).
    std::hint::black_box(&dst.y);
    let yaw_angle = sin_cos_degrees(yaw);
    dst.x += horizontal * yaw_angle.sin;
    dst.z += horizontal * yaw_angle.cos;
}

/// Sets `dst` to the direction of a pitch and a yaw, scaled by `length`:
/// clears it, then [`add_assign_direction`].
///
/// # Panics
///
/// As [`add_assign_direction`]. The original has cleared `dst` by then.
#[doc(alias = "func_800EEC30")]
pub fn set_direction(dst: &mut Vec3, pitch: f32, yaw: f32, length: f32) {
    clear(dst);
    add_assign_direction(dst, pitch, yaw, length);
}

/// [`set_direction`] with pitch and yaw taken from the first two components
/// of an angle vector (pitch, yaw, roll).
#[doc(alias = "func_800EEBF0")]
pub fn set_direction_from_angles(dst: &mut Vec3, angles: &Vec3, length: f32) {
    clear(dst);
    add_assign_direction(dst, angles.x, angles.y, length);
}

/// Sets `dst` to a horizontal direction whose length is scaled by the cosine
/// of a pitch: `(sin yaw * h, 0, cos yaw * h)` with `h = cos pitch * length`.
/// Unlike [`set_direction`] it has no vertical part.
///
/// The original takes the destination as an untyped byte pointer and writes
/// floats at offsets 0, 4 and 8.
///
/// # Panics
///
/// As [`set_xz_direction`]. The original has set the Y component to zero when
/// the yaw is the angle that traps.
#[doc(alias = "func_800EEC70")]
pub fn set_horizontal_direction(dst: &mut Vec3, pitch: f32, yaw: f32, length: f32) {
    let horizontal = cos_degrees(pitch) * length;
    dst.y = 0.0;
    let yaw_angle = sin_cos_degrees(yaw);
    dst.x = yaw_angle.sin * horizontal;
    dst.z = yaw_angle.cos * horizontal;
}

// ---------------------------------------------------------------------------
// Rotations
// ---------------------------------------------------------------------------

/// Rotates the point `(x, y, z)` about the X axis by `angle_x`, then about
/// the Y axis by `angle_y`, and stores it in `dst`.
///
/// # Panics
///
/// As [`set_xz_direction`], for either angle. The original has written `dst.y`
/// when the second angle is the one that traps.
#[doc(alias = "func_800EF4E4")]
pub fn rotate_x_then_y(dst: &mut Vec3, angle_x: f32, angle_y: f32, x: f32, y: f32, z: f32) {
    let about_x = sin_cos_degrees(angle_x);
    let tmp = y * about_x.sin + z * about_x.cos;
    dst.y = y * about_x.cos - z * about_x.sin;
    let about_y = sin_cos_degrees(angle_y);
    dst.x = tmp * about_y.sin + x * about_y.cos;
    dst.z = tmp * about_y.cos - x * about_y.sin;
}

/// Rotates the point `(x, y, z)` about the X axis by `angles.x`, then the Y
/// axis by `angles.y`, then the Z axis by `angles.z` (degrees), and stores
/// it in `dst`.
///
/// # Panics
///
/// As [`rotate_x_then_y`], for any of the three angles.
#[doc(alias = "func_800EF5A0")]
pub fn rotate_xyz(dst: &mut Vec3, angles: &Vec3, x: f32, y: f32, z: f32) {
    let about_x = sin_cos_degrees(angles.x);
    let tmp = y * about_x.sin + z * about_x.cos;
    dst.y = y * about_x.cos - z * about_x.sin;
    let about_y = sin_cos_degrees(angles.y);
    dst.x = tmp * about_y.sin + x * about_y.cos;
    dst.z = tmp * about_y.cos - x * about_y.sin;
    let about_z = sin_cos_degrees(angles.z);
    let tmp = dst.x * about_z.cos - dst.y * about_z.sin;
    dst.y = dst.x * about_z.sin + dst.y * about_z.cos;
    dst.x = tmp;
}

/// Rotates the point `(x, y, z)` about the Z axis by `angles.z`, then the X
/// axis by `angles.x`, then the Y axis by `angles.y` (degrees), and stores
/// it in `dst`.
///
/// # Panics
///
/// As [`rotate_xyz`].
#[doc(alias = "func_800EF6A8")]
pub fn rotate_zxy(dst: &mut Vec3, angles: &Vec3, x: f32, y: f32, z: f32) {
    let about_z = sin_cos_degrees(angles.z);
    dst.y = x * about_z.sin + y * about_z.cos;
    dst.x = x * about_z.cos - y * about_z.sin;
    let about_x = sin_cos_degrees(angles.x);
    let tmp = dst.y * about_x.sin + z * about_x.cos;
    dst.y = dst.y * about_x.cos - z * about_x.sin;
    let about_y = sin_cos_degrees(angles.y);
    let old_x = dst.x;
    dst.z = tmp * about_y.cos - old_x * about_y.sin;
    dst.x = old_x * about_y.cos + tmp * about_y.sin;
}

/// Rotates the point `(x, y, z)` about the Y axis by `angles.y`, then the X
/// axis by `angles.x`, then the Z axis by `angles.z` (degrees), and stores
/// it in `dst`.
///
/// # Panics
///
/// As [`rotate_xyz`].
#[doc(alias = "func_800EF7B0")]
pub fn rotate_yxz(dst: &mut Vec3, angles: &Vec3, x: f32, y: f32, z: f32) {
    let about_y = sin_cos_degrees(angles.y);
    let tmp = z * about_y.sin + x * about_y.cos;
    dst.y = y;
    dst.z = z * about_y.cos - x * about_y.sin;
    dst.x = tmp;
    let about_x = sin_cos_degrees(angles.x);
    let tmp = dst.y * about_x.cos - dst.z * about_x.sin;
    dst.z = dst.y * about_x.sin + dst.z * about_x.cos;
    dst.y = tmp;
    let about_z = sin_cos_degrees(angles.z);
    let tmp = dst.x * about_z.cos - dst.y * about_z.sin;
    dst.y = dst.x * about_z.sin + dst.y * about_z.cos;
    dst.x = tmp;
}

/// Rotates `src` about the X axis by `angle` degrees.
///
/// The destination may be the source in the original; here the caller
/// copies it first (module documentation).
///
/// # Panics
///
/// As [`set_xz_direction`]; nothing is written then.
#[doc(alias = "func_800EF8BC")]
pub fn rotate_x(dst: &mut Vec3, src: &Vec3, angle: f32) {
    let rotation = sin_cos_degrees(angle);
    dst.x = src.x;
    let new_y = src.y * rotation.cos - src.z * rotation.sin;
    dst.z = src.y * rotation.sin + src.z * rotation.cos;
    dst.y = new_y;
}

/// Rotates `src` about the Y axis by `angle` degrees.
///
/// # Panics
///
/// As [`rotate_x`].
#[doc(alias = "func_800EF934")]
pub fn rotate_y(dst: &mut Vec3, src: &Vec3, angle: f32) {
    let rotation = sin_cos_degrees(angle);
    let x = src.z * rotation.sin + src.x * rotation.cos;
    dst.y = src.y;
    dst.z = src.z * rotation.cos - src.x * rotation.sin;
    dst.x = x;
}

/// Rotates `src` about the Z axis by `angle` degrees.
///
/// # Panics
///
/// As [`rotate_x`].
#[doc(alias = "func_800EF9A8")]
pub fn rotate_z(dst: &mut Vec3, src: &Vec3, angle: f32) {
    let rotation = sin_cos_degrees(angle);
    let new_x = src.x * rotation.cos - src.y * rotation.sin;
    dst.y = src.x * rotation.sin + src.y * rotation.cos;
    dst.z = src.z;
    dst.x = new_x;
}

/// The half extents in X and Z of a box with half extents `src.x` and `src.z`
/// after a yaw of `angle` degrees: `x |cos| + z |sin|` and `z |cos| + x |sin|`;
/// Y is copied.
///
/// # Panics
///
/// As [`rotate_x`].
///
/// No caller in the game (decomp `dd255b2`).
#[doc(alias = "func_800EFD60")]
pub fn rotated_box_half_extents(dst: &mut Vec3, src: &Vec3, angle: f32) {
    let rotation = sin_cos_degrees(angle);
    let abs_cos = abs_f32(rotation.cos);
    let abs_sin = abs_f32(rotation.sin);
    let x = src.x;
    let z = src.z;
    dst.x = x * abs_cos + z * abs_sin;
    dst.y = src.y;
    dst.z = z * abs_cos + x * abs_sin;
}

/// Reflects an incident vector about a normal (assumed to be of unit
/// length): `dst = 2 (n · -i) n - (-i)`.
///
/// The destination may be the incident vector in the original; here the
/// caller copies it first.
///
/// The geometry unit of the original (`core2/1EC9740.c`) has a copy of this
/// function, `func_800F059C`, with the same computation; the port merges the
/// two, and both names lead here. Its two callers (`overlays/ch/tnt/mineshoot.c`,
/// `overlays/su/eggmove.c`) reflect a projectile's velocity on a surface
/// normal, with the velocity as the destination.
#[doc(alias = "func_800EFDE8", alias = "func_800F059C")]
pub fn reflect(dst: &mut Vec3, incident: &Vec3, normal: &Vec3) {
    let mut neg_incident = Vec3::ZERO;
    scale_into(&mut neg_incident, incident, -1.0);
    let dot_product = dot(&neg_incident, normal);
    scale_into(dst, normal, dot_product + dot_product);
    subtract_assign(dst, &neg_incident);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::math::trig::{SINE_TABLE_LEN, SineTable, TWO_PI};

    fn v(x: f32, y: f32, z: f32) -> Vec3 {
        Vec3::new(x, y, z)
    }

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

    #[test]
    fn sums_and_differences() {
        let mut dst = Vec3::ZERO;
        add(&mut dst, &v(1.0, 2.0, 3.0), &v(10.0, 20.0, 30.0));
        assert_eq!(dst, v(11.0, 22.0, 33.0));
        add_scaled(&mut dst, &v(1.0, 2.0, 3.0), &v(1.0, 1.0, 1.0), 0.5);
        assert_eq!(dst, v(1.5, 2.5, 3.5));
        subtract(&mut dst, &v(5.0, 5.0, 5.0), &v(1.0, 2.0, 3.0));
        assert_eq!(dst, v(4.0, 3.0, 2.0));
        subtract_assign(&mut dst, &v(1.0, 1.0, 1.0));
        assert_eq!(dst, v(3.0, 2.0, 1.0));
        add_assign(&mut dst, &v(1.0, 1.0, 1.0));
        assert_eq!(dst, v(4.0, 3.0, 2.0));
    }

    #[test]
    fn conversions_truncate_and_wrap() {
        let mut short = ShortVec3::default();
        float_to_short(&mut short, &v(1.9, -1.9, 65_537.5));
        assert_eq!(short, ShortVec3::new(1, -1, 1));
        let mut int = IntVec3::default();
        float_to_int(&mut int, &v(-0.5, 2.5, 100.0));
        assert_eq!(int, IntVec3::new(0, 2, 100));
        let mut sum = ShortVec3::new(32_767, 0, -1);
        add_assign_short(&mut sum, &ShortVec3::new(1, 1, -32_767));
        assert_eq!(sum, ShortVec3::new(-32_768, 1, -32_768));
    }

    #[test]
    #[should_panic(expected = "out of range")]
    fn float_to_int_traps() {
        let mut int = IntVec3::default();
        float_to_int(&mut int, &v(1.0, f32::INFINITY, 2.0));
    }

    #[test]
    fn a_trap_leaves_the_earlier_components_written() {
        let mut int = IntVec3::new(7, 7, 7);
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            float_to_int(&mut int, &v(1.0, f32::NAN, 2.0));
        }));
        assert!(result.is_err());
        assert_eq!(int, IntVec3::new(1, 7, 7));
    }

    #[test]
    fn integer_cross_product_wraps() {
        let mut dst = Vec3::ZERO;
        cross_int(&mut dst, &IntVec3::new(1, 2, 3), &IntVec3::new(4, 5, 6));
        assert_eq!(dst, v(-3.0, 6.0, -3.0));
        // 65536 * 65536 wraps to zero in 32 bits.
        cross_int(
            &mut dst,
            &IntVec3::new(0, 65_536, 0),
            &IntVec3::new(0, 0, 65_536),
        );
        assert_eq!(dst.x, 0.0);
    }

    #[test]
    fn lengths_and_normalising() {
        assert_eq!(length(&v(3.0, 4.0, 12.0)), 13.0);
        assert_eq!(length_squared(&v(3.0, 4.0, 12.0)), 169.0);
        assert_eq!(length_xz(&v(3.0, 100.0, 4.0)), 5.0);
        assert_eq!(length_squared_xz(&v(3.0, 100.0, 4.0)), 25.0);
        let mut vec = v(0.0, 3.0, 4.0);
        normalize(&mut vec);
        assert_eq!(vec, v(0.0, 0.6, 0.8));
        let mut zero = Vec3::ZERO;
        normalize(&mut zero);
        assert_eq!(zero, Vec3::ZERO);
        set_length(&mut vec, 10.0);
        assert!((length(&vec) - 10.0).abs() < 1e-5);
        let mut copied = Vec3::ZERO;
        set_length_into(&mut copied, &Vec3::ZERO, 5.0);
        assert_eq!(copied, Vec3::ZERO);
    }

    #[test]
    fn distances() {
        assert_eq!(distance(&v(0.0, 0.0, 0.0), &v(2.0, 3.0, 6.0)), 7.0);
        assert_eq!(distance_xz(&v(0.0, 9.0, 0.0), &v(3.0, 0.0, 4.0)), 5.0);
        assert_eq!(
            distance_squared_xz(&v(1.0, 0.0, 1.0), &v(1.0, 5.0, 1.0)),
            0.0
        );
        // The octagon is exact on an axis and overestimates the diagonal.
        assert_eq!(
            distance_xz_octagon(&v(0.0, 0.0, 0.0), &v(10.0, 0.0, 0.0)),
            10.0
        );
        let diagonal = distance_xz_octagon(&v(0.0, 0.0, 0.0), &v(10.0, 0.0, 10.0));
        assert!((diagonal - 15.857_864).abs() < 1e-4);
    }

    #[test]
    fn comparisons() {
        assert!(equal(&v(0.0, 1.0, 2.0), &v(-0.0, 1.0, 2.0)));
        assert!(!equal(&v(f32::NAN, 0.0, 0.0), &v(f32::NAN, 0.0, 0.0)));
        assert!(is_zero(&v(0.0, -0.0, 0.0)));
        assert!(is_nonzero(&v(0.0, 0.0, 1e-30)));
        assert!(is_nonzero(&v(f32::NAN, 0.0, 0.0)));
        assert!(is_near(&v(1.0, 1.0, 1.0), &v(1.4, 0.6, 1.0), 0.5));
        assert!(!is_near(&v(1.0, 1.0, 1.0), &v(1.5, 1.0, 1.0), 0.5));
    }

    #[test]
    fn reflection_flips_the_normal_component() {
        let mut dst = Vec3::ZERO;
        reflect(&mut dst, &v(1.0, -1.0, 0.0), &v(0.0, 1.0, 0.0));
        assert_eq!(dst, v(1.0, 1.0, 0.0));
    }

    #[test]
    fn rotations_turn_the_right_way() {
        install_test_table();
        let close = |a: Vec3, b: Vec3| {
            (a.x - b.x).abs() < 1e-4 && (a.y - b.y).abs() < 1e-4 && (a.z - b.z).abs() < 1e-4
        };
        let mut dst = Vec3::ZERO;
        // About Y by 90 degrees, x moves to -z (the original's convention).
        rotate_y(&mut dst, &v(1.0, 0.0, 0.0), 90.0);
        assert!(close(dst, v(0.0, 0.0, -1.0)), "{dst:?}");
        rotate_x(&mut dst, &v(0.0, 1.0, 0.0), 90.0);
        assert!(close(dst, v(0.0, 0.0, 1.0)), "{dst:?}");
        rotate_z(&mut dst, &v(1.0, 0.0, 0.0), 90.0);
        assert!(close(dst, v(0.0, 1.0, 0.0)), "{dst:?}");
        // The yaw direction: 0 degrees is +z, 90 degrees is +x.
        set_xz_direction(&mut dst, 90.0, 2.0);
        assert!(close(dst, v(2.0, 0.0, 0.0)), "{dst:?}");
        set_direction(&mut dst, 90.0, 0.0, 3.0);
        assert!(close(dst, v(0.0, 3.0, 0.0)), "{dst:?}");
    }

    #[test]
    fn the_combined_rotations_are_the_single_axis_rotations_in_turn() {
        install_test_table();
        let start = v(3.0, -5.0, 7.0);
        let angles = v(25.0, 110.0, -200.0);
        let turn = |f: fn(&mut Vec3, &Vec3, f32), vec: Vec3, angle: f32| {
            let mut out = Vec3::ZERO;
            f(&mut out, &vec, angle);
            out
        };
        let mut combined = Vec3::ZERO;
        rotate_xyz(&mut combined, &angles, start.x, start.y, start.z);
        let expected = turn(
            rotate_z,
            turn(rotate_y, turn(rotate_x, start, angles.x), angles.y),
            angles.z,
        );
        assert_eq!(combined, expected);
        rotate_zxy(&mut combined, &angles, start.x, start.y, start.z);
        let expected = turn(
            rotate_y,
            turn(rotate_x, turn(rotate_z, start, angles.z), angles.x),
            angles.y,
        );
        assert_eq!(combined, expected);
        rotate_yxz(&mut combined, &angles, start.x, start.y, start.z);
        let expected = turn(
            rotate_z,
            turn(rotate_x, turn(rotate_y, start, angles.y), angles.x),
            angles.z,
        );
        assert_eq!(combined, expected);
        rotate_x_then_y(&mut combined, angles.x, angles.y, start.x, start.y, start.z);
        let expected = turn(rotate_y, turn(rotate_x, start, angles.x), angles.y);
        assert_eq!(combined, expected);
    }

    #[test]
    fn the_direction_functions_agree() {
        install_test_table();
        let mut a = Vec3::ZERO;
        let mut b = v(1.0, 2.0, 3.0);
        set_direction(&mut a, 30.0, 140.0, 5.0);
        set_direction_from_angles(&mut b, &v(30.0, 140.0, 99.0), 5.0);
        assert_eq!(a, b);
        // Facing straight up or down has no horizontal part.
        let mut c = Vec3::ZERO;
        set_horizontal_direction(&mut c, 90.0, 140.0, 5.0);
        assert!(c.x.abs() < 1e-4 && c.y == 0.0 && c.z.abs() < 1e-4);
    }

    #[test]
    fn a_yaw_the_table_stops_at_leaves_the_height_added() {
        install_test_table();
        let mut dst = Vec3::new(1.0, 2.0, 3.0);
        let stopped = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            add_assign_direction(&mut dst, 90.0, 7.8e11, 4.0);
        }));
        assert!(stopped.is_err(), "the yaw stops the console");
        assert_eq!((dst.x, dst.z), (1.0, 3.0));
        assert!((dst.y - 6.0).abs() < 1e-3, "the height is added: {}", dst.y);
    }

    #[test]
    #[should_panic(expected = "out of range")]
    fn a_huge_second_angle_panics() {
        install_test_table();
        let mut dst = Vec3::ZERO;
        add_assign_direction(&mut dst, 10.0, 7.8e11, 1.0);
    }

    #[test]
    #[should_panic(expected = "out of range")]
    fn a_huge_third_angle_panics() {
        install_test_table();
        let mut dst = Vec3::ZERO;
        rotate_xyz(&mut dst, &v(10.0, 20.0, -7.8e11), 1.0, 2.0, 3.0);
    }
}
