//! Float-to-int conversion as the original executes it (R-4.5b, B-7).
//!
//! IDO compiles a C cast from `float` to `int` to `trunc.w.s` (and an
//! `unsigned` cast to a `cvt.w.s` sequence with truncation). In range it
//! truncates towards zero, like Rust's `as`. For infinity, NaN, a subnormal
//! value or a value outside the `i32` range, the VR4300 FPU raises an
//! *unimplemented operation* exception, which cannot be masked; libultra
//! emulates nothing, so the game stops. Rust's `as` would instead saturate
//! and map NaN to 0, which the original never does.
//!
//! The `unsigned` sequence converts to a signed word first, with truncation,
//! so it stops at the same inputs (it has a second try for values from 2^31
//! on, which never runs, because the first conversion has already raised the
//! exception). It does not wrap below zero: it tests the converted integer
//! and loads -1 when it is negative ([`truncate_to_u32`]).
//!
//! The hardware behaviour is taken from the n64-systemtest test ROM (whose
//! expectations were checked on the console) and ares' VR4300 interpreter;
//! see docs/VERIFICATION.md §3. The `unsigned` sequence was found by the
//! oracle in the sequence player (`reports/porting/bt_audio/engine/seqplayer.md`).
//!
//! Not original functions; helpers for the ports that contain such casts.

/// The smallest `f32` that no longer fits an `i32` (2^31).
const I32_LIMIT: f32 = 2_147_483_648.0;

/// Truncates like `trunc.w.s` on the console.
///
/// # Panics
///
/// If `value` is NaN, infinite, subnormal or outside the `i32` range. The
/// console stops the game in that case (see the module documentation); a
/// panic is the equivalent. Callers whose inputs cannot get there say so
/// where they call it.
pub fn truncate_to_i32(value: f32) -> i32 {
    assert!(
        (value == 0.0 || value.is_normal()) && (-I32_LIMIT..I32_LIMIT).contains(&value),
        "float-to-int conversion of {value:e} is out of range: the original raises a \
         floating-point exception here"
    );
    value as i32
}

/// Converts like IDO's cast from `float` to `unsigned`: the value is
/// truncated towards zero, and a result below zero becomes all ones (the
/// sequence tests the converted integer and loads -1). So -0.5 gives 0 and
/// -1.0 gives `0xFFFF_FFFF`; nothing wraps.
///
/// A cast to a narrower unsigned type (`(u8) f`) is this conversion
/// followed by `as u8`.
///
/// # Panics
///
/// Where [`truncate_to_i32`] panics: from 2^31 on, below -2^31, and for
/// NaN, infinity and subnormal values. The console stops the game there
/// (see the module documentation).
pub fn truncate_to_u32(value: f32) -> u32 {
    let truncated = truncate_to_i32(value);
    if truncated < 0 {
        u32::MAX
    } else {
        truncated as u32
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn truncates_towards_zero() {
        assert_eq!(truncate_to_i32(1.9), 1);
        assert_eq!(truncate_to_i32(-1.9), -1);
        assert_eq!(truncate_to_i32(-0.0), 0);
        assert_eq!(truncate_to_i32(f32::MIN_POSITIVE), 0);
        assert_eq!(truncate_to_i32(-I32_LIMIT), i32::MIN);
        assert_eq!(truncate_to_i32(2_147_483_520.0), 2_147_483_520);
    }

    #[test]
    #[should_panic(expected = "out of range")]
    fn traps_at_two_to_the_31() {
        truncate_to_i32(I32_LIMIT);
    }

    #[test]
    #[should_panic(expected = "out of range")]
    fn traps_on_nan() {
        truncate_to_i32(f32::NAN);
    }

    #[test]
    #[should_panic(expected = "out of range")]
    fn traps_on_infinity() {
        truncate_to_i32(f32::NEG_INFINITY);
    }

    #[test]
    #[should_panic(expected = "out of range")]
    fn traps_on_subnormal() {
        truncate_to_i32(f32::from_bits(1));
    }

    #[test]
    fn unsigned_truncates_and_is_all_ones_below_zero() {
        assert_eq!(truncate_to_u32(126.9), 126);
        assert_eq!(truncate_to_u32(2_147_483_520.0), 2_147_483_520);
        assert_eq!(truncate_to_u32(-0.0), 0);
        assert_eq!(truncate_to_u32(-0.5), 0);
        assert_eq!(truncate_to_u32(-1.0), u32::MAX);
        assert_eq!(truncate_to_u32(-47.3), u32::MAX);
        assert_eq!(truncate_to_u32(-I32_LIMIT), u32::MAX);
    }

    #[test]
    fn a_narrower_unsigned_keeps_the_low_bits() {
        // `(u8) f` in the original: the tremolo's gain of the sequence
        // player, below zero for a tremolo deeper than its centre.
        let gain = truncate_to_u32(-47.3);
        assert_eq!(gain as u8, 0xFF);
    }

    #[test]
    #[should_panic(expected = "out of range")]
    fn unsigned_traps_at_two_to_the_31() {
        truncate_to_u32(I32_LIMIT);
    }

    #[test]
    #[should_panic(expected = "out of range")]
    fn unsigned_traps_on_nan() {
        truncate_to_u32(f32::NAN);
    }
}
