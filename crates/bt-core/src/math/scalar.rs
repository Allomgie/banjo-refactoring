//! Scalar maths: clamp, minimum and maximum, angle wrapping, the remainder
//! of a division, linear remaps, smoothstep, power by squaring, the step
//! towards a target, and the small float helpers of the hand-written
//! assembly unit `core2/1ECB9F0`: absolute value, sign, the smaller of two
//! magnitudes, a dead zone for a value and for three components, and the
//! bit tests `is_nan_f32` and `classify_f32`.
//!
//! Ports 23 of the 35 functions of `core2/1ECA640.c`, from `func_800F0D50`
//! to `func_800F1660`, in the order of the original, and all seven functions
//! of `core2/1ECB9F0` (`mlAbsF`, `func_800F2108` to `func_800F21C4`), which
//! have no C source and are ported from the assembly. The other functions of
//! the TU `1ECA640` are not ported yet: eleven of them wait for the
//! hand-written trig and random helpers or for the angle difference of
//! `ml_angles`, and are recorded in `mapping/deferred.toml`; `func_800F1574`
//! (the countdown) belongs to `bt_core::time`. The assembly helpers sit here
//! and not in `float`: that module holds the float-to-int conversion, and
//! these functions are the scalar helpers that the callers of this module
//! use (the mapping's target for the unit is `bt_core::math`).
//!
//! Angles are in degrees, as everywhere in the game. All arithmetic is
//! `f32` in the order and grouping of the original (R-4.5a): no `f64`, no
//! fused multiply-add. The comparisons are written out as the original makes
//! them instead of calling `f32::clamp`, `f32::min` or `f32::max`, because
//! those differ from the original for equal operands of opposite sign and
//! (`clamp`) panic for a reversed range, which the original accepts.
//!
//! # Equivalence decisions
//!
//! - **Float to int.** [`fmod`] truncates a quotient with
//!   [`truncate_to_i32`], which panics where the console stops the game
//!   (R-4.5b). [`fraction_of_period`] reaches the same trap through [`fmod`].
//! - **No merges.** The two float minimum functions differ for operands that
//!   compare equal but have different bits (`-0.0` and `0.0`), and the three
//!   remaps differ in clamping and in the zero-range check, so each original
//!   keeps its own function.
//! - **Return values.** Several functions the original declares `int` or
//!   `void` do return a value that the callers use ([`remap_clamped_mirrored`]
//!   returns the result of [`remap_clamped`]); they return it here. The
//!   `s32` truth value of [`is_magnitude_greater`] is a `bool`.
//! - **A loop that never ends.** [`pow_u32`] shifts the exponent right with
//!   a sign-extending shift, so an exponent with the top bit set never
//!   reaches zero and the original loops for ever. The port panics instead
//!   (see the function).
//! - **Subnormal results (B-10), a deviation.** The console flushes a
//!   subnormal result to zero, the PC keeps it. With operands just above
//!   the smallest normal float, nine functions here therefore return a
//!   different value: the four remaps, [`fraction_of_period`], [`fmod`],
//!   [`lerp`], [`approach`] and [`smoothstep`]. Accepted by the author for
//!   now; `docs/DEVIATIONS.md` §5 lists them with their reachability.
//! - **Functions without a caller.** [`min_f32_first_on_tie`],
//!   [`smoothstep`], [`pow_u32`] and [`is_nan_f32`] have no caller in the
//!   game. They are ported and verified like the others, and their doc
//!   comments say so.
//! - **NaN and subnormal operands (B-7).** The assembly helpers that do
//!   float arithmetic or comparisons ([`abs_f32`], [`smaller_magnitude`],
//!   [`zero_if_small`], [`zero_small_components`]) stop the game on the
//!   console for a NaN or subnormal operand; the Rust functions compute a
//!   value instead (category A of the findings report). Both cannot arise
//!   from arithmetic in a running game, and the specification keeps them
//!   out of the ranges. The helpers that only move or test bits
//!   ([`sign_or_zero`], [`is_nan_f32`], [`classify_f32`]) are total and are
//!   compared for every kind of operand.
//! - **A call without its argument.** The C of `func_800F122C` calls
//!   `func_800F2108` with no argument and relies on the register still
//!   holding the first argument; [`lerp_mirrored`] passes it explicitly.

use crate::math::float::truncate_to_i32;

/// The sign bit of an `f32`.
const SIGN_BIT: u32 = 0x8000_0000;
/// The exponent field of an `f32`; all ones for infinities and NaNs.
const EXPONENT_MASK: u32 = 0x7F80_0000;
/// The mantissa field of an `f32`.
const MANTISSA_MASK: u32 = 0x007F_FFFF;
/// The top bit of the mantissa. A NaN with it set is signaling in the MIPS
/// encoding, quiet with it clear (IEEE 754-2008 has it the other way round).
const TOP_MANTISSA_BIT: u32 = 0x0040_0000;
/// The bit pattern of `1.0f32`.
const ONE_BITS: u32 = 0x3F80_0000;

/// Clamps `value` to `[min, max]`: `min` when `value < min`, else `max` when
/// `max < value`, else `value`. A reversed range (`max < min`) is not
/// rejected; the first test wins.
#[doc(alias = "func_800F0D50")]
pub fn clamp_f32(value: f32, min: f32, max: f32) -> f32 {
    if value < min {
        min
    } else if max < value {
        max
    } else {
        value
    }
}

/// Clamps `value` to `[min, max]`, the integer version of [`clamp_f32`].
#[doc(alias = "func_800F0D90")]
pub fn clamp_i32(value: i32, min: i32, max: i32) -> i32 {
    if value < min {
        return min;
    }
    if max < value {
        return max;
    }
    value
}

/// Clamps `value` to `[-limit, limit]`: `limit` when `limit < value`, else
/// `-limit` when `-limit > value`, else `value`.
#[doc(alias = "func_800F0DC0")]
pub fn clamp_symmetric(value: f32, limit: f32) -> f32 {
    if limit < value {
        limit
    } else {
        let negative_limit = -limit;
        if negative_limit > value {
            negative_limit
        } else {
            value
        }
    }
}

/// The larger of two floats; `b` when they compare equal.
#[doc(alias = "func_800F0E00")]
pub fn max_f32(a: f32, b: f32) -> f32 {
    if b < a { a } else { b }
}

/// The larger of two integers.
#[doc(alias = "func_800F0E28")]
pub fn max_i32(a: i32, b: i32) -> i32 {
    if b < a { a } else { b }
}

/// Wraps an angle in whole degrees into `0..360` by adding or subtracting
/// 360 one step at a time.
///
/// The original is a K&R function without declared types (`int` argument and
/// result). The loops run once per 360 degrees of distance, so a very large
/// angle takes very long, as in the original.
#[doc(alias = "func_800F0E44")]
pub fn wrap_angle_degrees(mut angle: i32) -> i32 {
    while angle < 0 {
        angle += 360;
    }
    while angle >= 360 {
        angle -= 360;
    }
    angle
}

/// Moves `angle` by multiples of 360 degrees until it is within 180 degrees
/// of `reference`.
///
/// Does not end for an angle so large that adding 360 does not change it.
#[doc(alias = "func_800F0E7C")]
pub fn wrap_angle_near(mut angle: f32, reference: f32) -> f32 {
    while reference + 180.0 < angle {
        angle -= 360.0;
    }
    while angle < reference - 180.0 {
        angle += 360.0;
    }
    angle
}

/// Unwraps an array of keyframes, three angles each, so that every angle is
/// within 180 degrees of the same angle in the previous keyframe.
///
/// `angles` holds `count` keyframes one after the other (x, y, z of the
/// first, then of the second, and so on); the function walks the first
/// `count * 3 - 3` values, which are the "previous" values, and adjusts the
/// value three places further on. Nothing happens for `count <= 1`.
/// Because every keyframe is adjusted against its already adjusted
/// predecessor, the corrections accumulate along the array.
///
/// # Panics
///
/// If `angles` is shorter than `count * 3`; the original reads and writes
/// past the array in that case.
#[doc(alias = "func_800F0EF0")]
pub fn unwrap_keyframe_angles(count: i32, angles: &mut [f32]) {
    // The original computes `count * 3 - 3` in 32 bits; a non-positive
    // result runs no iteration.
    let steps = count.wrapping_mul(3).wrapping_sub(3);
    let steps = usize::try_from(steps).unwrap_or(0);
    for i in 0..steps {
        let previous = angles[i];
        while angles[i + 3] + 180.0 <= previous {
            angles[i + 3] += 360.0;
        }
        while previous <= angles[i + 3] - 180.0 {
            angles[i + 3] -= 360.0;
        }
    }
}

/// Where `time` lies within a repeating `period`, as a fraction: the
/// remainder from [`fmod`] divided by `period`.
///
/// # Panics
///
/// Where [`fmod`] does.
#[doc(alias = "func_800F0F9C")]
pub fn fraction_of_period(time: f32, period: f32) -> f32 {
    fmod(time, period) / period
}

/// Linear remap of `value` from `[in_min, in_max]` to `[out_min, out_max]`,
/// clamped to the output range; an input range of zero width gives `out_max`.
///
/// The clamp works in either direction: for a reversed output range
/// (`out_max <= out_min`) the result is limited to `[out_max, out_min]`.
/// Called from more than 200 TUs.
#[doc(alias = "func_800F10B4")]
pub fn remap_clamped(value: f32, in_min: f32, in_max: f32, out_min: f32, out_max: f32) -> f32 {
    if in_max == in_min {
        return out_max;
    }
    let result = (value - in_min) / (in_max - in_min) * (out_max - out_min) + out_min;
    if out_min < out_max {
        if result > out_max {
            return out_max;
        } else if result < out_min {
            return out_min;
        }
    } else if result < out_max {
        return out_max;
    } else if result > out_min {
        return out_min;
    }
    result
}

/// Linear remap without clamping; an input range of zero width gives
/// `out_max`.
#[doc(alias = "func_800F1198")]
pub fn remap(value: f32, in_min: f32, in_max: f32, out_min: f32, out_max: f32) -> f32 {
    if in_max != in_min {
        return (value - in_min) / (in_max - in_min) * (out_max - out_min) + out_min;
    }
    out_max
}

/// Linear remap without clamping and without the zero-range check.
///
/// A zero-width input range divides by zero. That gives an infinity, or
/// for `value == in_min` the invalid operation `0 / 0`, on which the console
/// traps and this port returns NaN (category A of the findings report).
#[doc(alias = "func_800F11E4")]
pub fn remap_unchecked(value: f32, in_min: f32, in_max: f32, out_min: f32, out_max: f32) -> f32 {
    let offset = value - in_min;
    let range = in_max - in_min;
    offset / range * (out_max - out_min) + out_min
}

/// Linear interpolation from `min` (at `t = 0`) to `max` (at `t = 1`),
/// without clamping `t`. The operands of the original are in this order:
/// `(max - min) * t + min`.
#[doc(alias = "func_800F1214")]
pub fn lerp(t: f32, min: f32, max: f32) -> f32 {
    (max - min) * t + min
}

/// [`lerp`] of the magnitude of `t`, mirrored back to the sign of `t`:
/// `sign(t) * ((max - min) * |t| + min)`, where `sign` is [`sign_or_zero`].
///
/// With `min == 0` this is an odd function of `t` that maps a stick
/// position in `-1..1` onto `-max..max`. For `t == 0` (of either sign) the
/// sign is zero and so is the result, whatever `min` is: the formula jumps
/// from `-min` through 0 to `min` there when `min` is not zero. The callers
/// pass `min` of 0 or a configured minimum.
///
/// The C calls the sign function without an argument; the first argument
/// of the function is still in the register it reads, so the port passes
/// `t` explicitly (category D of the findings report).
#[doc(alias = "func_800F122C")]
pub fn lerp_mirrored(t: f32, min: f32, max: f32) -> f32 {
    let sign = sign_or_zero(t);
    let magnitude = t * sign;
    sign * ((max - min) * magnitude + min)
}

/// [`remap_clamped`] that mirrors the ranges for a negative `value`: for
/// `value < 0` all four range bounds are negated before the remap.
///
/// The original is declared `void`, but it returns the result of
/// [`remap_clamped`] in the float result register and all its callers use
/// it (the callers declare it `f32`).
#[doc(alias = "func_800F1344")]
pub fn remap_clamped_mirrored(
    value: f32,
    in_min: f32,
    in_max: f32,
    out_min: f32,
    out_max: f32,
) -> f32 {
    if value < 0.0 {
        remap_clamped(value, -in_min, -in_max, -out_min, -out_max)
    } else {
        remap_clamped(value, in_min, in_max, out_min, out_max)
    }
}

/// The remainder of `value / divisor` with the quotient truncated towards
/// zero: `(q - trunc(q)) * divisor` with `q = value / divisor`. It has the
/// sign of `value`, like C's `fmod`, but it goes through a 32-bit integer.
///
/// # Panics
///
/// When the quotient is outside the `i32` range, infinite or NaN (a zero
/// `divisor`, for example), where the original stops the game
/// ([`truncate_to_i32`]).
#[doc(alias = "func_800F13C4")]
pub fn fmod(value: f32, divisor: f32) -> f32 {
    let quotient = value / divisor;
    (quotient - truncate_to_i32(quotient) as f32) * divisor
}

/// The smaller of two floats; `b` when they compare equal.
#[doc(alias = "func_800F13F0")]
pub fn min_f32(a: f32, b: f32) -> f32 {
    if a < b { a } else { b }
}

/// The smaller of two integers.
#[doc(alias = "func_800F1418")]
pub fn min_i32(a: i32, b: i32) -> i32 {
    if a < b { a } else { b }
}

/// The smaller of two floats; `a` when they compare equal. The twin of
/// [`min_f32`], which returns `b` then: the two differ for `-0.0` and `0.0`,
/// so they are not merged.
///
/// No caller in the game (decomp `dd255b2`).
#[doc(alias = "func_800F14D4")]
pub fn min_f32_first_on_tie(a: f32, b: f32) -> f32 {
    if a <= b { a } else { b }
}

/// Smoothstep: 0 below `edge_min`, 1 from `edge_max` on, and between them
/// `t * t * (3 - 2t)` with `t = (x - edge_min) / (edge_max - edge_min)`.
///
/// No caller in the game (decomp `dd255b2`).
#[doc(alias = "func_800F14FC")]
pub fn smoothstep(edge_min: f32, edge_max: f32, x: f32) -> f32 {
    if x < edge_min {
        return 0.0;
    }
    if edge_max <= x {
        return 1.0;
    }
    let t = (x - edge_min) / (edge_max - edge_min);
    (t * t) * (3.0 - (2.0 * t))
}

/// `base` to the power `power` by repeated squaring, multiplying in the
/// order of the original (lowest bit first).
///
/// The original shifts the exponent right with a sign-extending shift
/// (`(s32) power >>= 1`), so an exponent with the top bit set stays negative
/// and never reaches zero: the loop does not end and the game hangs.
///
/// No caller in the game (decomp `dd255b2`).
///
/// # Panics
///
/// For `power >= 2^31`, where the original never returns.
#[doc(alias = "func_800F15C4")]
pub fn pow_u32(mut base: f32, power: u32) -> f32 {
    assert!(
        power <= i32::MAX as u32,
        "pow_u32 of {power:#x}: the original shifts with sign extension and never returns"
    );
    let mut result = 1.0;
    let mut remaining = power;
    while remaining != 0 {
        if remaining & 1 != 0 {
            result *= base;
        }
        base *= base;
        remaining >>= 1;
    }
    result
}

/// Moves `value` towards `target` by at most `step`, without overshooting.
/// `step` is expected to be positive; the direction comes from the order of
/// `value` and `target`. Returns `value` when it equals `target`.
#[doc(alias = "func_800F15F8")]
pub fn approach(value: f32, target: f32, step: f32) -> f32 {
    if value < target {
        return min_f32(value + step, target);
    }
    if target < value {
        return max_f32(value - step, target);
    }
    value
}

/// Whether `|a| > |b|`.
#[doc(alias = "func_800F1660")]
pub fn is_magnitude_greater(mut a: f32, mut b: f32) -> bool {
    if a < 0.0 {
        a = -a;
    }
    if b < 0.0 {
        b = -b;
    }
    b < a
}

/// The absolute value: clears the sign bit, so `-0.0` gives `0.0`.
///
/// Ported from the hand-written assembly of `core2/1ECB9F0.s`; the original
/// is one `abs.s` instruction. For a NaN operand the console stops the game
/// (the VR4300 raises an invalid operation, B-7) where this returns the NaN;
/// a NaN cannot come from arithmetic in a running game (category A of the
/// findings report). Called from more than 250 places.
#[doc(alias = "mlAbsF")]
pub fn abs_f32(value: f32) -> f32 {
    value.abs()
}

/// The sign of `value` as a float: `1.0` for a positive value, `-1.0` for a
/// negative one, and `0.0` for zero of either sign (`-0.0` gives `+0.0`).
///
/// Not `f32::signum`, which gives `1.0` for `+0.0` and `-1.0` for `-0.0`.
/// Ported from the hand-written assembly of `core2/1ECB9F0.s`: the function
/// works on the bit pattern, takes the sign bit, and returns zero when the
/// pattern is nothing but the sign bit and otherwise `1.0` with that sign.
/// It does no float arithmetic, so it never stops the game: a subnormal
/// gives `±1.0`, and so does a NaN or an infinity (by its sign bit).
#[doc(alias = "func_800F2108")]
pub fn sign_or_zero(value: f32) -> f32 {
    let bits = value.to_bits();
    let sign = bits & SIGN_BIT;
    if bits == sign {
        0.0
    } else {
        f32::from_bits(ONE_BITS | sign)
    }
}

/// Of two values the one with the smaller magnitude: `a` when `|a| < |b|`,
/// otherwise `b` (also when the magnitudes are equal). The sign of the
/// returned value is its own.
///
/// The callers use it to limit a step to the remaining distance: the step
/// is `a` and the distance `b`, and the step is not allowed to go beyond it.
///
/// Ported from the hand-written assembly of `core2/1ECB9F0.s`. For a NaN or
/// subnormal operand the console stops the game (B-7); this returns a value
/// (category A of the findings report).
#[doc(alias = "func_800F212C")]
pub fn smaller_magnitude(a: f32, b: f32) -> f32 {
    if a.abs() < b.abs() { a } else { b }
}

/// `0.0` when `|value| < threshold`, otherwise `value` unchanged (with its
/// sign). The callers compare the result with zero to ask "is it close
/// enough". A zero or negative `threshold` is never above a magnitude, so
/// `value` comes back as it is (`-0.0` stays `-0.0`).
///
/// Ported from the hand-written assembly of `core2/1ECB9F0.s`. For a NaN or
/// subnormal operand the console stops the game (B-7); this returns a value
/// (category A of the findings report).
#[doc(alias = "func_800F214C")]
pub fn zero_if_small(value: f32, threshold: f32) -> f32 {
    if value.abs() < threshold { 0.0 } else { value }
}

/// Sets every component of the vector to `0.0` whose magnitude is below
/// `threshold`; the others stay as they are. The callers clean up a
/// velocity after integrating it.
///
/// Ported from the hand-written assembly of `core2/1ECB9F0.s`: three floats
/// from the pointer, in order. The original returns nothing. For a NaN or
/// subnormal component or threshold the console stops the game (B-7); this
/// computes a value (category A of the findings report).
#[doc(alias = "func_800F2168")]
pub fn zero_small_components(vector: &mut [f32; 3], threshold: f32) {
    for component in vector.iter_mut() {
        if component.abs() < threshold {
            *component = 0.0;
        }
    }
}

/// Whether `value` is a NaN: all exponent bits set and a non-zero mantissa
/// (the sign does not matter). The same as `f32::is_nan`, written on the
/// bits like the original, which does not touch the FPU and so accepts every
/// bit pattern.
///
/// Ported from the hand-written assembly of `core2/1ECB9F0.s`; the original
/// returns `s32` 0 or 1. No caller in the game (decomp `dd255b2`).
#[doc(alias = "func_800F219C")]
pub fn is_nan_f32(value: f32) -> bool {
    let bits = value.to_bits();
    bits & EXPONENT_MASK == EXPONENT_MASK && bits & MANTISSA_MASK != 0
}

/// The kind of an `f32`, as [`classify_f32`] tells it. The discriminants are
/// the codes the original returns; its only caller (the register display of
/// the debugger overlay `gz/reg`) switches on them to print the value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i32)]
pub enum FloatClass {
    /// A NaN with the top mantissa bit set. That is a signaling NaN in the
    /// MIPS encoding (the opposite of IEEE 754-2008), which the VR4300 uses.
    SignalingNan = 0,
    /// A NaN with the top mantissa bit clear: quiet in the MIPS encoding.
    QuietNan = 1,
    /// Positive infinity.
    PositiveInfinity = 2,
    /// Negative infinity.
    NegativeInfinity = 3,
    /// A positive normal number.
    PositiveNormal = 4,
    /// A negative normal number.
    NegativeNormal = 5,
    /// A positive subnormal number.
    PositiveSubnormal = 6,
    /// A negative subnormal number.
    NegativeSubnormal = 7,
    /// Positive zero.
    PositiveZero = 8,
    /// Negative zero.
    NegativeZero = 9,
}

/// Classifies `value` by its bit pattern. For a NaN the sign is ignored; for
/// every other class it selects between the positive and negative code.
///
/// Ported from the hand-written assembly of `core2/1ECB9F0.s`. It does not
/// touch the FPU and so accepts every bit pattern, which is what it is for:
/// the debugger overlay prints the float registers of a stopped thread, NaNs
/// and subnormals included.
#[doc(alias = "func_800F21C4")]
pub fn classify_f32(value: f32) -> FloatClass {
    let bits = value.to_bits();
    let negative = bits & SIGN_BIT != 0;
    let exponent = bits & EXPONENT_MASK;
    let mantissa = bits & MANTISSA_MASK;
    if exponent == EXPONENT_MASK {
        if mantissa == 0 {
            if negative {
                FloatClass::NegativeInfinity
            } else {
                FloatClass::PositiveInfinity
            }
        } else if mantissa & TOP_MANTISSA_BIT != 0 {
            FloatClass::SignalingNan
        } else {
            FloatClass::QuietNan
        }
    } else if exponent == 0 {
        match (mantissa == 0, negative) {
            (true, false) => FloatClass::PositiveZero,
            (true, true) => FloatClass::NegativeZero,
            (false, false) => FloatClass::PositiveSubnormal,
            (false, true) => FloatClass::NegativeSubnormal,
        }
    } else if negative {
        FloatClass::NegativeNormal
    } else {
        FloatClass::PositiveNormal
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clamps() {
        assert_eq!(clamp_f32(5.0, 0.0, 3.0), 3.0);
        assert_eq!(clamp_f32(-5.0, 0.0, 3.0), 0.0);
        assert_eq!(clamp_f32(1.5, 0.0, 3.0), 1.5);
        // A reversed range is not rejected: the lower bound wins first.
        assert_eq!(clamp_f32(1.0, 3.0, 0.0), 3.0);
        assert_eq!(clamp_i32(9, 1, 5), 5);
        assert_eq!(clamp_i32(-9, 1, 5), 1);
        assert_eq!(clamp_symmetric(7.0, 3.0), 3.0);
        assert_eq!(clamp_symmetric(-7.0, 3.0), -3.0);
        assert_eq!(clamp_symmetric(2.0, 3.0), 2.0);
    }

    #[test]
    fn min_and_max_pick_the_original_operand_on_ties() {
        assert_eq!(max_f32(1.0, 2.0), 2.0);
        assert!(max_f32(0.0, -0.0).is_sign_negative());
        assert!(max_f32(-0.0, 0.0).is_sign_positive());
        assert!(min_f32(0.0, -0.0).is_sign_negative());
        assert!(min_f32(-0.0, 0.0).is_sign_positive());
        assert!(min_f32_first_on_tie(-0.0, 0.0).is_sign_negative());
        assert!(min_f32_first_on_tie(0.0, -0.0).is_sign_positive());
        assert_eq!(max_i32(-3, 4), 4);
        assert_eq!(min_i32(-3, 4), -3);
    }

    #[test]
    fn wraps_whole_degrees() {
        assert_eq!(wrap_angle_degrees(0), 0);
        assert_eq!(wrap_angle_degrees(360), 0);
        assert_eq!(wrap_angle_degrees(-1), 359);
        assert_eq!(wrap_angle_degrees(725), 5);
        assert_eq!(wrap_angle_degrees(-725), 355);
    }

    #[test]
    fn wraps_near_a_reference() {
        assert_eq!(wrap_angle_near(350.0, 0.0), -10.0);
        assert_eq!(wrap_angle_near(-350.0, 0.0), 10.0);
        assert_eq!(wrap_angle_near(180.0, 0.0), 180.0);
        assert_eq!(wrap_angle_near(90.0, 400.0), 450.0);
    }

    #[test]
    fn unwraps_keyframes_against_the_adjusted_predecessor() {
        // Two keyframes: the second must come within 180 of the first.
        let mut angles = [10.0, 350.0, 0.0, 350.0, 10.0, 0.0];
        unwrap_keyframe_angles(2, &mut angles);
        assert_eq!(angles, [10.0, 350.0, 0.0, -10.0, 370.0, 0.0]);

        // Each keyframe is adjusted against its already adjusted
        // predecessor: x runs 0, 350, 700 and becomes 0, -10, -20.
        let mut chain = [0.0, 0.0, 0.0, 350.0, 0.0, 0.0, 700.0, 0.0, 0.0];
        unwrap_keyframe_angles(3, &mut chain);
        assert_eq!(chain[3], -10.0);
        assert_eq!(chain[6], -20.0);

        // A smooth ramp stays as it is.
        let mut ramp = [0.0, 0.0, 0.0, 170.0, 0.0, 0.0, 340.0, 0.0, 0.0];
        unwrap_keyframe_angles(3, &mut ramp);
        assert_eq!([ramp[3], ramp[6]], [170.0, 340.0]);

        // No keyframes to compare: nothing happens.
        let mut single = [1.0, 2.0, 3.0];
        unwrap_keyframe_angles(1, &mut single);
        unwrap_keyframe_angles(0, &mut single);
        unwrap_keyframe_angles(-4, &mut single);
        assert_eq!(single, [1.0, 2.0, 3.0]);
    }

    #[test]
    fn remaps() {
        assert_eq!(remap_clamped(5.0, 0.0, 10.0, 0.0, 100.0), 50.0);
        assert_eq!(remap_clamped(15.0, 0.0, 10.0, 0.0, 100.0), 100.0);
        assert_eq!(remap_clamped(-5.0, 0.0, 10.0, 0.0, 100.0), 0.0);
        // Reversed output range: clamped in the other direction.
        assert_eq!(remap_clamped(15.0, 0.0, 10.0, 100.0, 0.0), 0.0);
        assert_eq!(remap_clamped(-5.0, 0.0, 10.0, 100.0, 0.0), 100.0);
        // Zero-width input range gives out_max.
        assert_eq!(remap_clamped(3.0, 2.0, 2.0, 7.0, 9.0), 9.0);
        assert_eq!(remap(3.0, 2.0, 2.0, 7.0, 9.0), 9.0);
        assert_eq!(remap(15.0, 0.0, 10.0, 0.0, 100.0), 150.0);
        assert_eq!(remap_unchecked(15.0, 0.0, 10.0, 0.0, 100.0), 150.0);
        assert_eq!(lerp(0.25, 10.0, 20.0), 12.5);
    }

    #[test]
    fn mirrored_remap_negates_the_ranges_below_zero() {
        assert_eq!(remap_clamped_mirrored(0.5, 0.0, 1.0, 10.0, 20.0), 15.0);
        assert_eq!(remap_clamped_mirrored(-0.5, 0.0, 1.0, 10.0, 20.0), -15.0);
        assert_eq!(remap_clamped_mirrored(-2.0, 0.0, 1.0, 10.0, 20.0), -20.0);
    }

    #[test]
    fn fmod_truncates_the_quotient() {
        assert_eq!(fmod(7.5, 2.0), 1.5);
        assert_eq!(fmod(-7.5, 2.0), -1.5);
        assert_eq!(fmod(1.0, 1.0), 0.0);
        assert_eq!(fraction_of_period(0.75, 0.5), 0.5);
    }

    #[test]
    #[should_panic(expected = "out of range")]
    fn fmod_traps_on_a_zero_divisor() {
        fmod(1.0, 0.0);
    }

    #[test]
    #[should_panic(expected = "out of range")]
    fn fmod_traps_when_the_quotient_leaves_the_i32_range() {
        fmod(3.0e9, 1.0);
    }

    #[test]
    fn smoothstep_edges_and_middle() {
        assert_eq!(smoothstep(1.0, 3.0, 0.0), 0.0);
        assert_eq!(smoothstep(1.0, 3.0, 3.0), 1.0);
        assert_eq!(smoothstep(1.0, 3.0, 2.0), 0.5);
    }

    #[test]
    fn powers() {
        assert_eq!(pow_u32(2.0, 0), 1.0);
        assert_eq!(pow_u32(2.0, 10), 1024.0);
        assert_eq!(pow_u32(-2.0, 3), -8.0);
        assert_eq!(pow_u32(0.0, 0), 1.0);
        assert_eq!(pow_u32(1.5, 0x7FFF_FFFF), f32::INFINITY);
    }

    #[test]
    #[should_panic(expected = "never returns")]
    fn pow_with_the_top_bit_set_hangs_in_the_original() {
        pow_u32(1.0, 0x8000_0000);
    }

    #[test]
    fn approach_stops_at_the_target() {
        assert_eq!(approach(0.0, 10.0, 3.0), 3.0);
        assert_eq!(approach(9.0, 10.0, 3.0), 10.0);
        assert_eq!(approach(10.0, 0.0, 3.0), 7.0);
        assert_eq!(approach(1.0, 0.0, 3.0), 0.0);
        assert_eq!(approach(5.0, 5.0, 3.0), 5.0);
    }

    #[test]
    fn compares_magnitudes() {
        assert!(is_magnitude_greater(-3.0, 2.0));
        assert!(!is_magnitude_greater(2.0, -3.0));
        assert!(!is_magnitude_greater(2.0, -2.0));
    }

    #[test]
    fn mirrored_lerp_takes_the_sign_of_t() {
        assert_eq!(lerp_mirrored(0.5, 0.0, 10.0), 5.0);
        assert_eq!(lerp_mirrored(-0.5, 0.0, 10.0), -5.0);
        assert_eq!(lerp_mirrored(1.0, 2.0, 10.0), 10.0);
        assert_eq!(lerp_mirrored(-1.0, 2.0, 10.0), -10.0);
        // Zero has no sign, so the result is zero even for a non-zero min.
        assert_eq!(lerp_mirrored(0.0, 2.0, 10.0), 0.0);
        assert_eq!(lerp_mirrored(-0.0, 2.0, 10.0), 0.0);
    }

    #[test]
    fn absolute_value_clears_the_sign() {
        assert_eq!(abs_f32(-3.5), 3.5);
        assert_eq!(abs_f32(3.5), 3.5);
        assert!(abs_f32(-0.0).is_sign_positive());
    }

    #[test]
    fn sign_is_minus_one_zero_or_one() {
        assert_eq!(sign_or_zero(2.5), 1.0);
        assert_eq!(sign_or_zero(-2.5), -1.0);
        assert_eq!(sign_or_zero(f32::INFINITY), 1.0);
        assert_eq!(sign_or_zero(f32::NEG_INFINITY), -1.0);
        // Zero of either sign gives positive zero, unlike `f32::signum`.
        assert_eq!(sign_or_zero(0.0).to_bits(), 0);
        assert_eq!(sign_or_zero(-0.0).to_bits(), 0);
        // Bit work: a subnormal and a NaN have a sign like any other value.
        assert_eq!(sign_or_zero(f32::from_bits(1)), 1.0);
        assert_eq!(sign_or_zero(f32::from_bits(0x8000_0001)), -1.0);
        assert_eq!(sign_or_zero(f32::from_bits(0xFFC0_0000)), -1.0);
    }

    #[test]
    fn smaller_magnitude_prefers_the_second_on_a_tie() {
        assert_eq!(smaller_magnitude(1.0, -3.0), 1.0);
        assert_eq!(smaller_magnitude(-5.0, 3.0), 3.0);
        assert_eq!(smaller_magnitude(-2.0, 2.0), 2.0);
        assert_eq!(smaller_magnitude(2.0, -2.0), -2.0);
        assert!(smaller_magnitude(0.0, -0.0).is_sign_negative());
        assert!(smaller_magnitude(-0.0, 0.0).is_sign_positive());
    }

    #[test]
    fn small_values_become_zero() {
        assert_eq!(zero_if_small(0.005, 0.01), 0.0);
        assert_eq!(zero_if_small(-0.005, 0.01), 0.0);
        assert_eq!(zero_if_small(0.01, 0.01), 0.01);
        assert_eq!(zero_if_small(-0.5, 0.01), -0.5);
        assert!(zero_if_small(-0.0, 0.0).is_sign_negative());
        assert!(zero_if_small(-0.0, 1.0).is_sign_positive());

        let mut velocity = [0.00005, -3.0, -0.00009];
        zero_small_components(&mut velocity, 0.0001);
        assert_eq!(velocity, [0.0, -3.0, 0.0]);
        let mut at_limit = [0.0001, -0.0001, 0.0];
        zero_small_components(&mut at_limit, 0.0001);
        assert_eq!(at_limit, [0.0001, -0.0001, 0.0]);
    }

    #[test]
    fn nan_test_works_on_the_bits() {
        assert!(is_nan_f32(f32::NAN));
        assert!(is_nan_f32(f32::from_bits(0xFFC0_0000)));
        assert!(is_nan_f32(f32::from_bits(0x7F80_0001)));
        assert!(!is_nan_f32(f32::INFINITY));
        assert!(!is_nan_f32(f32::NEG_INFINITY));
        assert!(!is_nan_f32(0.0));
        assert!(!is_nan_f32(f32::MAX));
    }

    #[test]
    fn classifies_every_kind() {
        use FloatClass::*;
        let class = |bits: u32| classify_f32(f32::from_bits(bits));
        // MIPS encoding: the top mantissa bit set means signaling.
        assert_eq!(class(0x7FC0_0000), SignalingNan);
        assert_eq!(class(0xFFC0_0000), SignalingNan);
        assert_eq!(class(0x7F80_0001), QuietNan);
        assert_eq!(class(0xFF80_0001), QuietNan);
        assert_eq!(class(0x7F80_0000), PositiveInfinity);
        assert_eq!(class(0xFF80_0000), NegativeInfinity);
        assert_eq!(class(0x3F80_0000), PositiveNormal);
        assert_eq!(class(0xBF80_0000), NegativeNormal);
        assert_eq!(class(0x0000_0001), PositiveSubnormal);
        assert_eq!(class(0x8000_0001), NegativeSubnormal);
        assert_eq!(class(0x0000_0000), PositiveZero);
        assert_eq!(class(0x8000_0000), NegativeZero);
        assert_eq!(PositiveZero as i32, 8);
        assert_eq!(NegativeZero as i32, 9);
    }
}
