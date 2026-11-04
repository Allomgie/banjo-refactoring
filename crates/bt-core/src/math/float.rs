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
//! The hardware behaviour is taken from the n64-systemtest test ROM (whose
//! expectations were checked on the console) and ares' VR4300 interpreter;
//! see docs/VERIFICATION.md §3.
//!
//! Not an original function; a helper for the ports that contain such casts.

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
}
