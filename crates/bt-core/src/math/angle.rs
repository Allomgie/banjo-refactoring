//! Angles in degrees: yaw and pitch of a vector or between two points, the
//! signed shortest difference between two angles, and turning an angle
//! towards a target.
//!
//! Ports all 20 functions of `core2/1ECB0F0.c` (the mapping calls the unit
//! `ml_angles`), from `func_800F1800` to `func_800F20BC`, in the order of the
//! original. All angles are degrees, as everywhere in the game. The module
//! has no state: every function reads its arguments, the trig helpers of
//! [`crate::math::trig`] (which read the installed sine table, D-18) and, in
//! three functions, the vector library [`crate::math::vec3`]; it returns a
//! value or writes into the caller's output.
//!
//! | Original | Rust |
//! |---|---|
//! | `func_800F1800` | [`abs_arcsin_degrees`] |
//! | `func_800F1828` | [`pitch_between_points`] |
//! | `func_800F1884` | [`pitch_of_vector`] |
//! | `func_800F18FC` | [`pitch_and_yaw_between_points`] |
//! | `func_800F1988` | [`yaw_and_tilt_of_vector`] |
//! | `func_800F1A88`, `func_800F1AFC` | [`pitch_and_yaw_of_vector`], [`rotation_of_vector`] |
//! | `func_800F1B78` | [`slope_pitch_and_roll`] |
//! | `func_800F1C98` | [`sine_between`] |
//! | `func_800F1CF0` | [`xz_sine_between`] |
//! | `func_800F1DCC` | [`signed_angle_difference`] |
//! | `func_800F1DF4` | [`yaw_between_points`] |
//! | `func_800F1E28` | [`yaw_between_points_i16`] |
//! | `func_800F1E6C` | [`yaw_towards_point`] |
//! | `func_800F1EA4` | [`yaw_of_xz_vector`] |
//! | `func_800F1F0C` | [`yaw_offset_to_point`] |
//! | `func_800F1F38` | [`turn_towards`] |
//! | `func_800F1FF0` | [`turn_towards_damped`] |
//! | `func_800F2094` | [`angle_difference_magnitude`] |
//! | `func_800F20BC` | [`is_angle_within`] |
//!
//! `func_800F1DCC` was the last thing that `func_800F16AC` and
//! `func_800F1738` of `core2/1ECA640.c` waited for; they are now
//! `blend_angles` and `clamp_angle_to_arc` in [`crate::math::scalar`].
//! `func_800F1B78`, `func_800F1C98` and `func_800F1E6C` waited for the
//! vector library and were ported after it: they call [`vec3::clear`]
//! (`func_800EFD24`), [`vec3::length`] (`func_800EEF94`), [`vec3::cross`]
//! (`func_800EE97C`) and [`vec3::subtract`] (`func_800EFB24`).
//!
//! # Conventions
//!
//! - **Vectors** are `[f32; 3]` (x, y, z) in the 17 functions that were ported
//!   first, and [`Vec3`] in the three that call the vector library
//!   ([`slope_pitch_and_roll`], [`sine_between`], [`yaw_towards_point`]); the
//!   components are the same. The yaw is measured in the XZ plane as the
//!   angle of (x, z), the pitch as the angle of (y, XZ length). A rotation
//!   triple is (pitch, yaw, roll), indexed by [`PITCH`], [`YAW`] and [`ROLL`]
//!   (for a `Vec3` rotation: `x`, `y`, `z`).
//! - **Out-parameters.** Where the original returns a truth value and writes
//!   its results through pointers, the port returns an [`Option`]. `None`
//!   stands for the return value 0, and the original has written zero into
//!   its outputs then: [`pitch_of_vector`], [`yaw_of_xz_vector`] and
//!   [`yaw_towards_point`] (pitch and yaw 0.0) and [`yaw_and_tilt_of_vector`]
//!   (both fields 0.0, which is what [`YawAndTilt::default`] gives). A caller
//!   that wants the original's outputs uses `unwrap_or_default()` or
//!   `unwrap_or(0.0)`. [`slope_pitch_and_roll`] writes several outputs in
//!   both cases and returns the truth value as a `bool`.
//! - **Float order.** Every operation is `f32`, in the order and grouping of
//!   the original (R-4.5a). `sqrtf` is the square root of the build, a
//!   correctly rounded `sqrt.s`, as [`f32::sqrt`].
//!
//! # Equivalence decisions
//!
//! - **The angle difference.** `func_800F1DCC` computes `1.0f * to - from`
//!   and wraps it with `func_80013728`. Multiplying a normal float by 1.0 is
//!   exact, so [`signed_angle_difference`] subtracts `to - from` directly. The
//!   C has no `return`: the result of the wrap stays in the float result
//!   register, and every caller uses it (category D of the findings report).
//! - **Return values the C drops.** `func_800F1E28` (`void`) and
//!   `func_800F1F0C` (`void`) end with a call whose float result stays in the
//!   result register; the callers of `func_800F1F0C` use it as an `f32`.
//!   Both return it here.
//! - **The sine of an angle in XZ.** In `func_800F1CF0` the C assigns the
//!   larger of `prod` and `abs_cross` to the denominator through a chain of
//!   assignments that exists only for the match; [`xz_sine_between`] writes it
//!   as a plain maximum, which divides by the same value.
//! - **Not a magnitude.** The second output of `func_800F1988`, called
//!   `out_mag` in the C, is not a length: it is the arcsine of the XZ length
//!   in degrees ([`YawAndTilt::tilt`]). For a unit surface normal it is the
//!   angle between the normal and the Y axis, which is what the callers
//!   (`bs/drone/slide.c`: `slope_angle`; the shadow, the egg and the Klungo
//!   code) store as a rotation.
//! - **Trig domain.** [`abs_arcsin_degrees`] and, through it,
//!   [`yaw_and_tilt_of_vector`] take an argument that must lie in the domain
//!   of the arcsine of [`crate::math::trig`] (between -1 and 1, plus a sliver
//!   beyond); a longer vector makes the original read past its arcsine index
//!   and the port panic (see `trig`). The callers pass unit vectors.
//! - **Float to int.** The trig helpers truncate with
//!   [`crate::math::float::truncate_to_i32`]: the functions here panic where
//!   the original stops the game, with the inputs `trig` documents (an angle
//!   whose number of turns leaves the `i32` range, or an arcsine argument of
//!   about 8,192 and more).
//! - **Subnormal results (B-10).** The console flushes a subnormal result to
//!   zero, the PC keeps it; `docs/DEVIATIONS.md` §5 lists the functions of the
//!   module for which the specification finds a difference, with their
//!   reachability.
//! - **NaN and subnormal operands (B-7)** stop the game on the console; the
//!   Rust code computes a value. They cannot arise from arithmetic in a
//!   running game, and the specification keeps them out of the ranges
//!   (category A of the findings report).
//! - **The slope function.** The C describes `func_800F1B78` as mapping a
//!   stick into a velocity (parameters `out_vel` and `stick`). Its seven
//!   callers pass the normal of the ground under an actor and write the
//!   result into the actor's rotation (pitch at index 0, roll at index 2), so
//!   [`slope_pitch_and_roll`] is named for that, and its `normal` is a
//!   surface normal. The clear of the output comes first, before the trap
//!   that [`yaw_and_tilt_of_vector`] or the angle difference may end in, and
//!   the port keeps that order (the output is compared after a trap). The
//!   scaled value is the arcsine of the normal's XZ length (see
//!   [`YawAndTilt::tilt`]), scaled before the branch on the direction, as in
//!   the C; for a normal without a direction it is not read.
//! - **A zero denominator.** [`sine_between`] divides by the product of the
//!   two lengths. A zero vector makes the quotient 0/0, an invalid operation
//!   that stops the game on the console (B-7) and gives NaN in Rust; the
//!   specification keeps zero vectors out of its ranges, and the callers pass
//!   a normal, an axis and a position offset (category G of the findings
//!   report).
//! - **Functions without a caller.** [`rotation_of_vector`] and
//!   [`yaw_between_points_i16`] have no caller in the game; their doc
//!   comments say so.

use crate::math::scalar::{abs_f32, remap_clamped};
use crate::math::trig::{
    arcsin_degrees, atan2_degrees, atan2_degrees_with_hypot, normalize_degrees,
    normalize_degrees_signed,
};
use crate::math::vec3::{self, Vec3};

/// The index of the pitch (the angle about the X axis) in a rotation triple.
pub const PITCH: usize = 0;
/// The index of the yaw (the angle in the XZ plane) in a rotation triple.
pub const YAW: usize = 1;
/// The index of the roll in a rotation triple.
pub const ROLL: usize = 2;

/// The yaw of a vector and the arcsine of its XZ length, as
/// [`yaw_and_tilt_of_vector`] returns them. Both are in degrees.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct YawAndTilt {
    /// The yaw of the vector in the XZ plane, from 0 up to 360.
    pub yaw: f32,
    /// The absolute arcsine of the vector's XZ length, in degrees: for a unit
    /// vector the angle between it and the Y axis, from 0 up to 90.
    pub tilt: f32,
}

/// The absolute value of the arcsine of `value` in degrees: from 0 up to 90
/// for `value` between -1 and 1.
///
/// # Panics
///
/// As [`arcsin_degrees`]: if `value` times 2^18 does not fit an `i32` (about
/// 8,192 and more, or NaN), lies beyond the arcsine table's domain, or if no
/// table is installed.
#[doc(alias = "func_800F1800")]
pub fn abs_arcsin_degrees(value: f32) -> f32 {
    abs_f32(arcsin_degrees(value))
}

/// The pitch from the point `from` to the point `to`: the angle of the
/// height difference against the distance in the XZ plane, from 0 up to 360
/// (a rise gives 0 to 90, a fall 270 to 360).
///
/// # Panics
///
/// As [`atan2_degrees`].
#[doc(alias = "func_800F1828")]
pub fn pitch_between_points(from: &[f32; 3], to: &[f32; 3]) -> f32 {
    let dx = to[0] - from[0];
    let dy = to[1] - from[1];
    let dz = to[2] - from[2];
    let xz_dist_sq = (dx * dx) + (dz * dz);
    atan2_degrees(dy, xz_dist_sq.sqrt())
}

/// The pitch of a vector: the angle of its height against its XZ length.
/// `None` when the XZ length is exactly zero (a vertical vector); the
/// original stores a pitch of 0.0 then and returns 0.
///
/// # Panics
///
/// As [`atan2_degrees`].
#[doc(alias = "func_800F1884")]
pub fn pitch_of_vector(vec: &[f32; 3]) -> Option<f32> {
    let z = vec[2];
    let x = vec[0];
    let xz_len = ((z * z) + (x * x)).sqrt();
    if xz_len == 0.0 {
        return None;
    }
    Some(atan2_degrees(vec[1], xz_len))
}

/// Writes the pitch ([`PITCH`]) and the yaw ([`YAW`]) from the point `from`
/// to the point `to` into `angles`; the roll is left alone. The yaw is stored
/// first, as in the original.
///
/// # Panics
///
/// As [`atan2_degrees`].
#[doc(alias = "func_800F18FC")]
pub fn pitch_and_yaw_between_points(from: &[f32; 3], to: &[f32; 3], angles: &mut [f32; 3]) {
    let dx = to[0] - from[0];
    let dy = to[1] - from[1];
    let dz = to[2] - from[2];

    let dist = ((dx * dx) + (dz * dz)).sqrt();

    angles[YAW] = atan2_degrees_with_hypot(dx, dz, dist);
    angles[PITCH] = atan2_degrees(dy, dist);
}

/// Splits a vector into its yaw and the arcsine of its XZ length. `None`
/// when the XZ length is below 0.01; the original stores 0.0 in both outputs
/// and returns 0 then.
///
/// The yaw is `abs(arcsin(x / length))`, taken to `180 - yaw` for a negative
/// `z` and then to `360 - yaw` for a negative `x`: the angle of (x, z) from 0
/// up to 360. The callers pass surface normals.
///
/// # Panics
///
/// As [`abs_arcsin_degrees`], for the XZ length too: a vector with an XZ
/// length above about 1.0000076 is outside the arcsine table.
#[doc(alias = "func_800F1988")]
pub fn yaw_and_tilt_of_vector(vec: &[f32; 3]) -> Option<YawAndTilt> {
    let xz_len = ((vec[2] * vec[2]) + (vec[0] * vec[0])).sqrt();
    if xz_len < 0.01 {
        return None;
    }
    let mut yaw = abs_arcsin_degrees(vec[0] / xz_len);
    if vec[2] < 0.0 {
        yaw = 180.0 - yaw;
    }
    if vec[0] < 0.0 {
        yaw = 360.0 - yaw;
    }
    let tilt = abs_arcsin_degrees(xz_len);
    Some(YawAndTilt { yaw, tilt })
}

/// Writes the pitch ([`PITCH`]) and the yaw ([`YAW`]) of a vector into
/// `angles`; the roll is left alone. The yaw is stored first, as in the
/// original. A vertical vector has no yaw: the axis rules of
/// [`atan2_degrees_with_hypot`] give 0 for it, and the pitch is 90 or 270 (0
/// for a zero height).
///
/// # Panics
///
/// As [`atan2_degrees`].
#[doc(alias = "func_800F1A88")]
pub fn pitch_and_yaw_of_vector(vec: &[f32; 3], angles: &mut [f32; 3]) {
    let len = ((vec[0] * vec[0]) + (vec[2] * vec[2])).sqrt();
    angles[YAW] = atan2_degrees_with_hypot(vec[0], vec[2], len);
    angles[PITCH] = atan2_degrees(vec[1], len);
}

/// [`pitch_and_yaw_of_vector`] that also sets the roll ([`ROLL`]) to 0.0.
///
/// No caller in the game (decomp `dd255b2`).
///
/// # Panics
///
/// As [`atan2_degrees`].
#[doc(alias = "func_800F1AFC")]
pub fn rotation_of_vector(vec: &[f32; 3], angles: &mut [f32; 3]) {
    let len = ((vec[0] * vec[0]) + (vec[2] * vec[2])).sqrt();
    angles[YAW] = atan2_degrees_with_hypot(vec[0], vec[2], len);
    angles[PITCH] = atan2_degrees(vec[1], len);
    angles[ROLL] = 0.0;
}

/// The pitch and roll that stand an actor on a slope, from the ground's
/// normal and the actor's facing yaw. Writes the pitch into `angles.x` and
/// the roll into `angles.z`, and returns whether the normal has a direction;
/// all three components are cleared first, so the yaw (`angles.y`) is 0.0.
///
/// The normal is split into a yaw and the arcsine of its XZ length, `tilt`
/// ([`yaw_and_tilt_of_vector`]); the tilt is multiplied by `scale`. A normal
/// whose XZ length is below 0.01 (flat ground) has no direction: the
/// function returns `false` and leaves `angles` cleared. Otherwise `d` is the
/// magnitude of the angle between `facing_yaw` and the normal's yaw
/// ([`signed_angle_difference`]), and
///
/// - the pitch is `d` remapped from 0..180 to `tilt..-tilt` (full tilt when
///   facing along the normal's horizontal direction, none at 90 degrees, the
///   opposite when facing against it), and
/// - the roll is `d` remapped from 0..90 to `0..tilt` for `d` below 90 and
///   from 90..180 to `tilt..0` from there on, negated when the signed
///   difference of the facing yaw and the normal's yaw is negative.
///
/// The callers pass the scale 1.0 or 0.5 (`func_8009D2F0` passes it on from
/// its own callers), the ground normal found under the actor, and store the
/// results as the actor's pitch and roll.
///
/// # Panics
///
/// As [`yaw_and_tilt_of_vector`] and [`signed_angle_difference`]. The output
/// has been cleared by then.
#[doc(alias = "func_800F1B78")]
pub fn slope_pitch_and_roll(angles: &mut Vec3, normal: &Vec3, facing_yaw: f32, scale: f32) -> bool {
    vec3::clear(angles);
    let split = yaw_and_tilt_of_vector(&[normal.x, normal.y, normal.z]);
    let has_direction = split.is_some();
    let split = split.unwrap_or_default();
    let tilt = split.tilt * scale;
    if has_direction {
        let yaw_difference = signed_angle_difference(facing_yaw, split.yaw);
        let magnitude = abs_f32(yaw_difference);
        angles.x = remap_clamped(magnitude, 0.0, 180.0, tilt, -tilt);
        if magnitude < 90.0 {
            angles.z = remap_clamped(magnitude, 0.0, 90.0, 0.0, tilt);
        } else {
            angles.z = remap_clamped(magnitude, 90.0, 180.0, tilt, 0.0);
        }
        if yaw_difference < 0.0 {
            angles.z = -angles.z;
        }
    }
    has_direction
}

/// The sine of the angle between two vectors in space: the length of their
/// cross product divided by the product of their lengths, from 0 up to 1
/// (a little above 1 by rounding is possible). It is not signed: the cross
/// product's length is taken.
///
/// The one caller (`overlays/ba/shoessuck.c`) takes the arcsine of it to get
/// the angle between the up axis and a wall normal, and between an offset and
/// an axis.
///
/// Zero for parallel vectors; a zero vector divides 0 by 0, which stops the
/// game on the console and gives NaN here (see the module documentation).
#[doc(alias = "func_800F1C98")]
pub fn sine_between(a: &Vec3, b: &Vec3) -> f32 {
    let length_a = vec3::length(a);
    let length_b = vec3::length(b);
    let mut cross_product = Vec3::ZERO;
    vec3::cross(&mut cross_product, a, b);
    vec3::length(&cross_product) / (length_a * length_b)
}

/// The signed sine of the angle between two vectors in the XZ plane: the
/// cross product of their XZ parts divided by the product of their XZ
/// lengths, which is the cross product's own magnitude when rounding makes it
/// the larger. Zero when the product of the lengths is not above 1e-6.
///
/// The result is in -1 to 1, and its sign says on which side of `a` the
/// vector `b` lies. The callers (`overlays/bs/firstp.c`,
/// `overlays/ch/fantasy/athlete.c`) use it as the progress of a movement
/// along a direction.
#[doc(alias = "func_800F1CF0")]
pub fn xz_sine_between(a: &[f32; 3], b: &[f32; 3]) -> f32 {
    let len0 = ((a[2] * a[2]) + (a[0] * a[0])).sqrt();
    let len1 = ((b[0] * b[0]) + (b[2] * b[2])).sqrt();
    let prod = len1 * len0;
    if 1e-6_f32 < prod {
        let cross_z = (a[2] * b[0]) - (a[0] * b[2]);
        let abs_cross = abs_f32(cross_z);
        let denom = if prod < abs_cross { abs_cross } else { prod };
        return cross_z / denom;
    }
    0.0
}

/// The signed shortest angle from `from` to `to`: `to - from` wrapped into
/// `[-180, 180)` by [`normalize_degrees_signed`]. A positive result means
/// that `to` is the larger angle, up to whole turns.
///
/// The C has no `return`; the result of the wrap stays in the float result
/// register and every caller uses it (about 60 TUs).
///
/// # Panics
///
/// As [`normalize_degrees_signed`]: if the number of turns of `to - from`
/// does not fit an `i32` (about 7.7e11 degrees).
#[doc(alias = "func_800F1DCC")]
pub fn signed_angle_difference(to: f32, from: f32) -> f32 {
    normalize_degrees_signed(to - from)
}

/// The yaw from the point `from` to the point `to`: the angle of the
/// difference in the XZ plane, from 0 up to 360. Called from about 60 TUs.
///
/// # Panics
///
/// As [`atan2_degrees`].
#[doc(alias = "func_800F1DF4")]
pub fn yaw_between_points(from: &[f32; 3], to: &[f32; 3]) -> f32 {
    let dx = to[0] - from[0];
    let dz = to[2] - from[2];
    atan2_degrees(dx, dz)
}

/// The yaw from the 16-bit point `from` to the 16-bit point `to` (x at index
/// 0, z at index 2; index 1 is the height and is not read). The differences
/// are taken in 32 bits and converted to floats.
///
/// The C declares `void` and has no `return`; the yaw stays in the float
/// result register, and the port returns it.
///
/// No caller in the game (decomp `dd255b2`).
///
/// # Panics
///
/// As [`atan2_degrees`].
#[doc(alias = "func_800F1E28")]
pub fn yaw_between_points_i16(from: &[i16; 3], to: &[i16; 3]) -> f32 {
    let dx = i32::from(to[0]) - i32::from(from[0]);
    let dz = i32::from(to[2]) - i32::from(from[2]);
    atan2_degrees(dx as f32, dz as f32)
}

/// The yaw from the point `from` to the point `to`, from 0 up to 360: the
/// yaw of their difference in the XZ plane ([`yaw_of_xz_vector`]). `None`
/// when the two points have the same x and z; the original stores a yaw of
/// 0.0 then and returns 0. 31 TUs call it with two positions; several test
/// the truth value to skip a heading that does not exist.
///
/// The C has no `return`; the truth value of [`yaw_of_xz_vector`] stays in
/// the result register, and the callers test it.
///
/// # Panics
///
/// As [`atan2_degrees`].
#[doc(alias = "func_800F1E6C")]
pub fn yaw_towards_point(from: &Vec3, to: &Vec3) -> Option<f32> {
    let mut delta = Vec3::ZERO;
    vec3::subtract(&mut delta, to, from);
    yaw_of_xz_vector(&[delta.x, delta.y, delta.z])
}

/// The yaw of a vector in the XZ plane, from 0 up to 360. `None` when both
/// `x` and `z` are zero; the original stores a yaw of 0.0 then and returns 0.
///
/// # Panics
///
/// As [`atan2_degrees`].
#[doc(alias = "func_800F1EA4")]
pub fn yaw_of_xz_vector(vec: &[f32; 3]) -> Option<f32> {
    if vec[0] != 0.0 || vec[2] != 0.0 {
        Some(atan2_degrees(vec[0], vec[2]))
    } else {
        None
    }
}

/// The signed angle from `reference_yaw` to the yaw from the point `from` to
/// the point `to`: [`signed_angle_difference`] of [`yaw_between_points`] and
/// the reference. Its two callers (`overlays/ba/duo.c`,
/// `overlays/ch/lava/hand.c`) ask on which side of a heading a point lies.
///
/// The C declares `void` and has no `return`; the result of the difference
/// stays in the float result register, and both callers use it as an `f32`.
///
/// # Panics
///
/// As [`atan2_degrees`] and [`signed_angle_difference`].
#[doc(alias = "func_800F1F0C")]
pub fn yaw_offset_to_point(from: &[f32; 3], to: &[f32; 3], reference_yaw: f32) -> f32 {
    let yaw = yaw_between_points(from, to);
    signed_angle_difference(yaw, reference_yaw)
}

/// Turns the angle `current` towards `target` by the shortest way, by at most
/// `max_step`, and wraps the result into `[0, 360]` with
/// [`normalize_degrees`]. An angle equal to `target` comes back as `target`,
/// unwrapped.
///
/// A negative `max_step` is not rejected: the clamp then gives a step of the
/// other sign, as in the original.
///
/// # Panics
///
/// As [`signed_angle_difference`] and [`normalize_degrees`].
#[doc(alias = "func_800F1F38")]
pub fn turn_towards(current: f32, target: f32, max_step: f32) -> f32 {
    if target == current {
        return target;
    }
    let mut delta = signed_angle_difference(target, current);
    delta = if delta > 0.0 {
        if delta < max_step { delta } else { max_step }
    } else if -max_step < delta {
        delta
    } else {
        -max_step
    };
    normalize_degrees(current + delta)
}

/// Turns the angle `current` towards `target` by `factor` times the shortest
/// difference, with the step limited to `max_step` in magnitude, and wraps the
/// result into `[0, 360]`. Inside the dead zone (a step smaller than
/// `dead_zone` in magnitude) it returns `target` itself, unwrapped.
///
/// # Panics
///
/// As [`signed_angle_difference`] and [`normalize_degrees`].
#[doc(alias = "func_800F1FF0")]
pub fn turn_towards_damped(
    current: f32,
    target: f32,
    factor: f32,
    dead_zone: f32,
    max_step: f32,
) -> f32 {
    let mut step = signed_angle_difference(target, current) * factor;
    let abs_step = abs_f32(step);
    if abs_step < dead_zone {
        return target;
    }
    if max_step < abs_step {
        step = if step < 0.0 { -max_step } else { max_step };
    }
    normalize_degrees(current + step)
}

/// The magnitude of the shortest angle between two angles, from 0 up to 180.
///
/// # Panics
///
/// As [`signed_angle_difference`].
#[doc(alias = "func_800F2094")]
pub fn angle_difference_magnitude(to: f32, from: f32) -> f32 {
    abs_f32(signed_angle_difference(to, from))
}

/// Whether the shortest angle between two angles is smaller than `tolerance`
/// (strictly).
///
/// # Panics
///
/// As [`signed_angle_difference`].
#[doc(alias = "func_800F20BC")]
pub fn is_angle_within(to: f32, from: f32, tolerance: f32) -> bool {
    angle_difference_magnitude(to, from) < tolerance
}

#[cfg(test)]
mod tests {
    use super::*;

    // The functions that need the arcsine tables of `trig` (the yaw and pitch
    // extraction) are compared with the original in the oracle test only: the
    // tables are ROM content, which a unit test does not have. The angle
    // difference and the turning functions use `normalize_*`, which needs
    // none.

    #[test]
    fn difference_is_signed_and_takes_the_short_way() {
        assert_eq!(signed_angle_difference(10.0, 350.0), 20.0);
        assert_eq!(signed_angle_difference(350.0, 10.0), -20.0);
        assert_eq!(signed_angle_difference(90.0, 0.0), 90.0);
        assert_eq!(signed_angle_difference(0.0, 90.0), -90.0);
        // The interval is [-180, 180): 180 maps to -180.
        assert_eq!(signed_angle_difference(180.0, 0.0), -180.0);
        assert_eq!(signed_angle_difference(-180.0, 0.0), -180.0);
        assert_eq!(signed_angle_difference(5.0, 5.0), 0.0);
        assert_eq!(angle_difference_magnitude(350.0, 10.0), 20.0);
        assert!(is_angle_within(359.0, 1.0, 3.0));
        assert!(!is_angle_within(359.0, 1.0, 2.0));
    }

    #[test]
    fn turning_stops_at_the_target_and_limits_the_step() {
        assert_eq!(turn_towards(10.0, 50.0, 15.0), 25.0);
        assert_eq!(turn_towards(10.0, 20.0, 15.0), 20.0);
        // Over the wrap: from 350 towards 10 is 20 degrees up.
        assert_eq!(turn_towards(350.0, 10.0, 15.0), 5.0);
        assert_eq!(turn_towards(10.0, 350.0, 15.0), 355.0);
        // Equal angles come back unwrapped.
        assert_eq!(turn_towards(400.0, 400.0, 15.0), 400.0);
        // A zero step stays where it is, wrapped.
        assert_eq!(turn_towards(370.0, 100.0, 0.0), 10.0);
    }

    #[test]
    fn damped_turning_has_a_dead_zone_and_a_cap() {
        // Half the way: 40 * 0.5 = 20.
        assert_eq!(turn_towards_damped(0.0, 40.0, 0.5, 1.0, 100.0), 20.0);
        // Capped at 5.
        assert_eq!(turn_towards_damped(0.0, 40.0, 0.5, 1.0, 5.0), 5.0);
        assert_eq!(turn_towards_damped(0.0, -40.0, 0.5, 1.0, 5.0), 355.0);
        // Inside the dead zone it snaps to the target, unwrapped.
        assert_eq!(turn_towards_damped(0.0, 1.5, 0.5, 1.0, 5.0), 1.5);
        assert_eq!(turn_towards_damped(10.0, 370.5, 0.5, 1.0, 5.0), 370.5);
    }

    #[test]
    fn the_cross_sine_is_signed_and_clamped() {
        // a along +z, b along +x: cross_z = a.z * b.x - a.x * b.z = 1.
        assert_eq!(xz_sine_between(&[0.0, 0.0, 1.0], &[1.0, 0.0, 0.0]), 1.0);
        assert_eq!(xz_sine_between(&[0.0, 0.0, 1.0], &[-1.0, 0.0, 0.0]), -1.0);
        assert_eq!(xz_sine_between(&[0.0, 0.0, 1.0], &[0.0, 0.0, 2.0]), 0.0);
        // The heights are ignored.
        assert_eq!(xz_sine_between(&[0.0, 9.0, 1.0], &[1.0, -9.0, 0.0]), 1.0);
        // Short vectors give zero: the product of the lengths is below 1e-6.
        assert_eq!(
            xz_sine_between(&[0.0, 0.0, 0.0005], &[0.0005, 0.0, 0.0]),
            0.0
        );
    }

    #[test]
    fn flat_ground_has_no_slope_direction() {
        // An XZ length below 0.01 needs no arcsine table; the output is
        // cleared, whatever it held.
        let mut angles = Vec3::new(1.0, 2.0, 3.0);
        let flat = Vec3::new(0.005, 1.0, -0.005);
        assert!(!slope_pitch_and_roll(&mut angles, &flat, 90.0, 1.0));
        assert_eq!(angles, Vec3::ZERO);
    }

    #[test]
    fn sine_between_is_the_unsigned_sine() {
        let x = Vec3::new(1.0, 0.0, 0.0);
        let y = Vec3::new(0.0, 2.0, 0.0);
        assert_eq!(sine_between(&x, &y), 1.0);
        assert_eq!(sine_between(&y, &x), 1.0);
        assert_eq!(sine_between(&x, &Vec3::new(3.0, 0.0, 0.0)), 0.0);
        assert_eq!(sine_between(&x, &Vec3::new(-3.0, 0.0, 0.0)), 0.0);
        // A zero vector divides 0 by 0.
        assert!(sine_between(&x, &Vec3::ZERO).is_nan());
    }

    #[test]
    fn yaw_towards_a_point_above_is_none() {
        let from = Vec3::new(1.0, 2.0, 3.0);
        assert_eq!(yaw_towards_point(&from, &Vec3::new(1.0, 50.0, 3.0)), None);
    }

    #[test]
    fn yaw_of_an_xz_vector_is_none_for_zero() {
        assert_eq!(yaw_of_xz_vector(&[0.0, 5.0, 0.0]), None);
        assert_eq!(yaw_of_xz_vector(&[-0.0, 5.0, -0.0]), None);
        assert_eq!(pitch_of_vector(&[0.0, 5.0, 0.0]), None);
    }
}
