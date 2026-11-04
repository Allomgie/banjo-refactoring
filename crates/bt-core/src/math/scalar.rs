//! Scalar maths: clamp, minimum and maximum, angle wrapping, the remainder
//! of a division, linear remaps, smoothstep, power by squaring and the
//! step towards a target.
//!
//! Ports 22 of the 35 functions of `core2/1ECA640.c`, from `func_800F0D50`
//! to `func_800F1660`, in the order of the original. The other functions of
//! the TU are not ported yet: twelve of them wait for the hand-written
//! trig and random helpers or for the angle difference of `ml_angles`, and
//! are recorded in `mapping/deferred.toml`; `func_800F1574` (the countdown)
//! belongs to `bt_core::time`.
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
//!   [`smoothstep`] and [`pow_u32`] have no caller in the game. They are
//!   ported and verified like the others, and their doc comments say so.

use crate::math::float::truncate_to_i32;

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
}
