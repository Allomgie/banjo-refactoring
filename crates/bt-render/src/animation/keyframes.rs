//! The keyframe interpolation and the pose store of the animation
//! evaluation.
//!
//! Ported from the hand-written assembly unit `core2/1EB9DB0` (no C source;
//! decomp `dd255b2`): its two functions.
//!
//! | Original | Rust |
//! |---|---|
//! | `func_800E04C0` | [`evaluate_track`] (the trait [`KeyframeEvaluator`] of `bt_assets::anim` is implemented by [`KeyframeInterpolator`]) |
//! | `func_800E084C` | [`store_bone_transform`] (the trait `bt_assets::anim::BonePose` is implemented by [`BonePose`]) |
//!
//! Nothing is deferred.
//!
//! # What the original does
//!
//! `func_800E04C0` gets a track of an animation file (its 4-byte header and
//! its keyframes), a frame as a float and a span, and returns the value of
//! the track at that frame. A keyframe is a halfword with the frame number in
//! its lower 14 bits and two flag bits (`0x4000`, `0x8000`), and a signed
//! halfword with the value in 1/64 units (degrees for the rotation channels).
//!
//! - **One keyframe**: the value times 1/64, whatever the frame.
//! - **Otherwise** the frame is truncated to an integer and compared, as an
//!   unsigned number, with the first and last keyframe. Inside, a binary
//!   search over the keyframes finds the two that enclose it. Before the
//!   first or from the last on, a span of 0 holds the end value (the segment
//!   from a keyframe to itself). A non-zero span wraps the animation: the
//!   segment runs from the last keyframe, `span` frames earlier, to the first
//!   (before the first), or from the last to the first, `span` frames later
//!   (after the last).
//! - **The weight** of the segment is `(frame - lower) / (upper - lower)`
//!   with the frame numbers as floats, and 1.0 where the frame lies beyond
//!   the upper keyframe or the two frames are equal.
//! - **The value** is linear between the two keyframes' values, unless one
//!   of them has its flag (the lower one `0x4000`, the upper one `0x8000`):
//!   then it is a cubic through four values, the one before the lower
//!   keyframe, the two, and the one after the upper (with a span of 0 the
//!   neighbours of the first and last keyframe are the keyframe itself; with
//!   a span, the last and the first keyframe wrap around).
//! - **Rotation channels** (the track's channel code 9 and above) are
//!   angles: before the interpolation the differences of consecutive values
//!   that are more than 360 degrees (23040) apart are brought back by 720
//!   degrees (46080), and the result is reduced into 0 to 360 afterwards.
//!
//! `func_800E084C` stores a bone's nine floats (rotation as Euler angles in
//! degrees, scale, translation) into a pose: the scale and the translation
//! are copied, and the rotation is turned into a quaternion from the sines
//! and cosines of the half angles.
//!
//! # Equivalence decisions
//!
//! - **The track is a value.** The original gets a pointer into the
//!   animation file and reads the header halfword (the channel code is its
//!   low four bits), the count at `+2` and the keyframes behind it. The port
//!   gets the parsed [`Track`] of `bt_assets::anim`, whose keyframes are the
//!   ones the file holds. Pointer comparisons of the original (the first and
//!   last keyframe, the neighbours) are index comparisons.
//! - **A track without keyframes.** The original reads the keyframe at the
//!   track's header and the ones before it; the port panics (category A of
//!   the report). The parser accepts such a track, but none of the 79,335
//!   tracks of the 1,231 animations of the ROM is one (the oracle test
//!   `render_hasm_assets` counts), so the case is latent (DEVIATIONS §1). The
//!   same test shows that the frames of every track are sorted, which the
//!   search relies on.
//! - **Integer arithmetic.** The original uses the trapping `add`/`sub`
//!   instructions of the assembler on values that come from halfwords; none
//!   of them can overflow, so plain `i32` arithmetic is exact. The two
//!   frame differences use the non-trapping form and wrap, as `u32` does
//!   here.
//! - **Float to integer.** The frame is converted with `trunc.w.s` and the
//!   rotation reduction truncates the quotient of the result by 360 the same
//!   way: [`truncate_to_i32`] panics where the console stops.
//! - **The constants** 1/64 (`0x3C800000`), 1/128 (`0x3C000000`), 1/360
//!   (`0x3B360B61`) and 360.0 are float literals of the assembly, kept as
//!   bit patterns.
//! - **The pose store** writes the scale and the translation before it
//!   calls the sine function, so a stop in the sine (an angle beyond the
//!   range of the turn count) leaves them stored; the port stores in the same
//!   order. The pose entry of the bone is `bones[bone]`: the original adds
//!   `40 * bone` to the pose pointer without a check, the port panics for a
//!   bone outside the pose (category A).
//! - **The sine function's pair.** `func_800137AC` returns the cosine in
//!   `$f0` and, in `$f2`, the sine; `func_800E084C` reads both after a
//!   single call per angle ([`sin_cos_degrees`] returns the pair).

use bt_assets::anim::{self, BoneTransform, Keyframe, KeyframeEvaluator, Track};
use bt_core::math::float::truncate_to_i32;
use bt_core::math::quaternion::Quat;
use bt_core::math::trig::sin_cos_degrees;

use crate::model::bone_pose::{BonePose, PoseBone};

/// The value unit of a keyframe: 1/64 (`0x3C800000`).
const VALUE_SCALE: f32 = f32::from_bits(0x3C80_0000);
/// The value unit of the cubic form: 1/128 (`0x3C000000`), because the cubic
/// is evaluated with doubled coefficients.
const CUBIC_VALUE_SCALE: f32 = f32::from_bits(0x3C00_0000);
/// 1/360 (`0x3B360B61`): the factor of the reduction of a rotation.
const INVERSE_TURN: f32 = f32::from_bits(0x3B36_0B61);
/// A turn in degrees.
const TURN: f32 = 360.0;
/// The first channel code of the rotation channels (the codes 9 to 15 name
/// the channels 0 to 6).
const FIRST_ANGLE_CODE: u8 = 9;
/// 360 degrees in value units (360 * 64).
const HALF_RANGE: i32 = 0x5A00;
/// 720 degrees in value units (720 * 64).
const FULL_RANGE: i32 = 0xB400;
/// The flag of a keyframe that makes the segment starting at it cubic.
const LOWER_CUBIC_FLAG: u16 = 0x4000;
/// The flag of a keyframe that makes the segment ending at it cubic.
const UPPER_CUBIC_FLAG: u16 = 0x8000;

/// The value of a track at a frame (`func_800E04C0`).
///
/// `frame` is the frame number as a float and `span` the animation's frame
/// span (last minus first frame) when the caller wraps the animation, and 0
/// otherwise.
///
/// # Panics
///
/// If the track has no keyframes (category A), and where the console stops
/// the game in a float-to-integer conversion: for a frame (with two or more
/// keyframes) that is NaN, infinite or outside the `i32` range, and for a
/// rotation channel whose result divided by 360 is.
#[doc(alias = "func_800E04C0")]
pub fn evaluate_track(track: &Track, frame: f32, span: i32) -> f32 {
    let keys = track.keyframes.as_slice();
    assert!(
        !keys.is_empty(),
        "a track without keyframes: the original reads the memory before its keyframes"
    );
    if keys.len() == 1 {
        return f32::from(keys[0].value) * VALUE_SCALE;
    }
    let last = keys.len() - 1;
    // `trunc.w.s` and then an unsigned comparison: a negative frame is a
    // large number.
    let target = truncate_to_i32(frame) as u32;
    let Segment {
        lower,
        upper,
        lower_frame,
        upper_frame,
    } = segment(keys, target, span);

    // The weight of the upper keyframe in the segment.
    let mut weight = 1.0f32;
    if upper_frame >= target {
        let length = upper_frame.wrapping_sub(lower_frame);
        if length != 0 {
            let offset = frame - (lower_frame as i32 as f32);
            weight = offset / (length as i32 as f32);
        }
    }

    // The neighbours of the segment for the cubic form.
    let lower_key: &Keyframe = &keys[lower];
    let upper_key: &Keyframe = &keys[upper];
    let flags = (lower_key.frame_and_flags & LOWER_CUBIC_FLAG)
        | (upper_key.frame_and_flags & UPPER_CUBIC_FLAG);
    let before = if lower_key.frame_and_flags & LOWER_CUBIC_FLAG == 0 {
        i32::from(lower_key.value)
    } else if lower >= 1 {
        i32::from(keys[lower - 1].value)
    } else if span == 0 {
        i32::from(keys[0].value)
    } else {
        i32::from(keys[last].value)
    };
    let after = if upper_key.frame_and_flags & UPPER_CUBIC_FLAG == 0 {
        i32::from(upper_key.value)
    } else if upper < last {
        i32::from(keys[upper + 1].value)
    } else if span == 0 {
        i32::from(keys[last].value)
    } else {
        i32::from(keys[0].value)
    };
    let mut values = [
        before,
        i32::from(lower_key.value),
        i32::from(upper_key.value),
        after,
    ];
    let is_angle = track.code >= FIRST_ANGLE_CODE;
    if is_angle {
        values = unwrap_angles(values);
    }
    let [value_before, value_lower, value_upper, value_after] = values;

    let mut result = if flags == 0 {
        let from = value_lower as f32 * VALUE_SCALE;
        let to = value_upper as f32 * VALUE_SCALE;
        from + (to - from) * weight
    } else {
        // A cubic in the weight with the coefficients of four values.
        let step = value_upper - value_lower;
        let cubic = (value_after - value_before + step) - (step << 2);
        let quadratic = ((value_before << 1) + (step << 2) - value_lower) - value_after;
        let linear = value_upper - value_before;
        let constant = value_lower << 1;
        let polynomial = (((cubic as f32 * weight + quadratic as f32) * weight + linear as f32)
            * weight)
            + constant as f32;
        polynomial * CUBIC_VALUE_SCALE
    };

    if is_angle {
        result = reduce_angle(result);
    }
    result
}

/// The segment of a track around a frame: the indices of its two keyframes
/// and their frame numbers.
struct Segment {
    lower: usize,
    upper: usize,
    lower_frame: u32,
    upper_frame: u32,
}

/// The segment that holds the frame `target` in a track of two or more
/// keyframes. Before the first keyframe and from the last one on, a wrapped
/// animation (`span` not 0) runs from the last keyframe to the first across
/// the span; otherwise the segment is the first or the last keyframe alone.
fn segment(keys: &[Keyframe], target: u32, span: i32) -> Segment {
    let last = keys.len() - 1;
    let frame_of = |index: usize| u32::from(keys[index].frame());
    let span_bits = span as u32;
    let first_frame = frame_of(0);
    if target < first_frame {
        if span != 0 {
            Segment {
                lower: last,
                upper: 0,
                lower_frame: frame_of(last).wrapping_sub(span_bits),
                upper_frame: first_frame,
            }
        } else {
            Segment {
                lower: 0,
                upper: 0,
                lower_frame: first_frame,
                upper_frame: first_frame,
            }
        }
    } else if target < frame_of(last) {
        // The keyframes are sorted: the search halves the index range of
        // `lower` and `upper` until they are neighbours.
        let (mut low, mut high) = (0, last);
        loop {
            let half = (high - low) / 2;
            if half == 0 {
                break;
            }
            let middle = low + half;
            if target < frame_of(middle) {
                high = middle;
            } else {
                low = middle;
            }
        }
        Segment {
            lower: low,
            upper: high,
            lower_frame: frame_of(low),
            upper_frame: frame_of(high),
        }
    } else if span != 0 {
        Segment {
            lower: last,
            upper: 0,
            lower_frame: frame_of(last),
            upper_frame: first_frame.wrapping_add(span_bits),
        }
    } else {
        Segment {
            lower: last,
            upper: last,
            lower_frame: frame_of(last),
            upper_frame: frame_of(last),
        }
    }
}

/// A difference of two rotation values brought into half a turn (360
/// degrees) either way by a full 720 degrees.
fn bring_together(difference: i32) -> i32 {
    if (difference.wrapping_add(HALF_RANGE) as u32) > FULL_RANGE as u32 {
        if difference < 0 {
            difference + FULL_RANGE
        } else {
            difference - FULL_RANGE
        }
    } else {
        difference
    }
}

/// The four values of a rotation segment with consecutive values more than
/// half a turn apart brought together ([`bring_together`] on the
/// differences); the values are rebuilt from the first one.
fn unwrap_angles([before, lower, upper, after]: [i32; 4]) -> [i32; 4] {
    let first_difference = bring_together(lower - before);
    let second_difference = bring_together(upper - lower);
    let third_difference = bring_together(after - upper);
    let lower = before + first_difference;
    let upper = lower + second_difference;
    let after = upper + third_difference;
    [before, lower, upper, after]
}

/// A rotation reduced into 0 to 360: the whole turns are cut off towards
/// zero, and a negative result gets a turn added.
///
/// # Panics
///
/// Where the console stops: the result divided by 360 is NaN, infinite or
/// outside the `i32` range.
fn reduce_angle(result: f32) -> f32 {
    let negative_or_nan = result.abs() != result;
    let turns = truncate_to_i32(INVERSE_TURN * result) as f32;
    let mut reduced = result - turns * TURN;
    if negative_or_nan {
        reduced += TURN;
    }
    reduced
}

/// The keyframe evaluator of the animation files: [`evaluate_track`].
#[derive(Debug, Clone, Copy, Default)]
pub struct KeyframeInterpolator;

impl KeyframeEvaluator for KeyframeInterpolator {
    fn evaluate(&mut self, track: &Track, frame: f32, span: i32) -> f32 {
        evaluate_track(track, frame, span)
    }
}

/// Stores the transform of a bone into a pose (`func_800E084C`): the scale
/// and the translation as they are, the rotation (Euler angles in degrees)
/// as a quaternion.
///
/// The quaternion is built from the sines `s` and cosines `c` of the half
/// angles about x, y and z: `x = sx*cy*cz - cx*sy*sz`,
/// `y = cx*sy*cz + sx*cy*sz`, `z = cx*cy*sz - sx*sy*cz` and
/// `w = cx*cy*cz + sx*sy*sz`, each product from the left.
///
/// # Panics
///
/// If `bone` is not a bone of the pose (category A), and where the sine
/// function stops: for a half angle whose number of turns does not fit an
/// `i32`, or when no sine table is installed. The scale and the translation
/// are stored by then.
#[doc(alias = "func_800E084C")]
pub fn store_bone_transform(pose: &mut BonePose, bone: usize, transform: &BoneTransform) {
    let entry: &mut PoseBone = &mut pose.bones_mut()[bone];
    entry.scale.x = transform.scale[0];
    entry.scale.y = transform.scale[1];
    entry.scale.z = transform.scale[2];
    entry.translation.x = transform.translation[0];
    entry.translation.y = transform.translation[1];
    entry.translation.z = transform.translation[2];

    let half_x = transform.rotation[0] * 0.5;
    let half_y = transform.rotation[1] * 0.5;
    let half_z = transform.rotation[2] * 0.5;
    let x = sin_cos_degrees(half_x);
    let y = sin_cos_degrees(half_y);
    let z = sin_cos_degrees(half_z);
    let cx_cy = x.cos * y.cos;
    let sx_cy = x.sin * y.cos;
    let cx_sy = x.cos * y.sin;
    let sx_sy = x.sin * y.sin;
    entry.rotation = Quat::new(
        sx_cy * z.cos - cx_sy * z.sin,
        cx_sy * z.cos + sx_cy * z.sin,
        cx_cy * z.sin - sx_sy * z.cos,
        cx_cy * z.cos + sx_sy * z.sin,
    );
}

impl anim::BonePose for BonePose {
    fn store_bone(&mut self, bone: u16, transform: &BoneTransform) {
        store_bone_transform(self, usize::from(bone), transform);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn track(code: u8, keys: &[(u16, i16)]) -> Track {
        Track {
            offset: 0,
            bone: 1,
            code,
            keyframes: keys
                .iter()
                .map(|&(frame_and_flags, value)| Keyframe {
                    frame_and_flags,
                    value,
                })
                .collect(),
        }
    }

    #[test]
    fn one_keyframe_is_its_value() {
        let t = track(0, &[(5, 640)]);
        assert_eq!(evaluate_track(&t, 3.0, 0), 10.0);
        // The frame is not converted: even a NaN does not stop it.
        assert_eq!(evaluate_track(&t, f32::NAN, 0), 10.0);
    }

    #[test]
    fn linear_between_two_keyframes() {
        let t = track(0, &[(0, 0), (10, 640)]);
        assert_eq!(evaluate_track(&t, 5.0, 0), 5.0);
        assert_eq!(evaluate_track(&t, 5.5, 0), 5.5);
    }

    #[test]
    fn holds_the_ends_without_a_span() {
        let t = track(0, &[(2, 64), (10, 640)]);
        assert_eq!(evaluate_track(&t, 0.0, 0), 1.0);
        assert_eq!(evaluate_track(&t, 50.0, 0), 10.0);
    }

    #[test]
    fn wraps_with_a_span() {
        // The segment after the last keyframe runs to the first, 12 frames
        // later: at frame 11 it is halfway from 10 to 1; beyond frame 12 it
        // holds the first keyframe's value.
        let t = track(0, &[(0, 64), (10, 640)]);
        assert_eq!(evaluate_track(&t, 11.0, 12), 10.0 + (1.0 - 10.0) * 0.5);
        assert_eq!(evaluate_track(&t, 16.0, 12), 1.0);
    }

    #[test]
    fn angle_channels_bring_far_values_together_and_reduce() {
        // -400 to 400 degrees is 800 degrees apart: the difference is brought
        // back by 720 to 80, so a quarter of the way is -380, which the
        // reduction turns into 340.
        let t = track(9, &[(0, -400 * 64), (10, 400 * 64)]);
        let value = evaluate_track(&t, 2.5, 0);
        assert!((value - 340.0).abs() < 1e-3, "{value}");
    }

    #[test]
    fn cubic_flag_changes_the_value() {
        let plain = track(0, &[(0, 0), (10, 640), (20, 0)]);
        let flagged = track(0, &[(0x4000, 0), (10, 640), (20, 0)]);
        assert_ne!(
            evaluate_track(&plain, 2.0, 0),
            evaluate_track(&flagged, 2.0, 0)
        );
    }
}
