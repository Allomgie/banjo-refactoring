//! The fixed-point matrix of the RSP, and the conversion of the top of the
//! matrix stack into one.
//!
//! Ported from `core1/mlmtx.c` (decomp `dd255b2`): the two functions of the
//! matrix-stack library that the mapping gives to the renderer. The other
//! 26 are [`bt_core::math::matrix_stack`].
//!
//! # What the original does
//!
//! The game computes its transforms in floats on the matrix stack. The RSP
//! reads matrices in signed 16.16 fixed point (libultra's `Mtx`), so a
//! function that draws converts the top of the stack with libultra's
//! `guMtxF2L` into the frame's matrix buffer and points a matrix command to
//! the result. The integer part of an element has 16 bits; one caller
//! (`core2/1EBCFC0.c`) asks first whether the translation fits.
//!
//! | Original | Rust |
//! |---|---|
//! | `mlMtxApply` | [`top_as_fixed_point`] |
//! | `guMtxF2L` (libultra) | [`FixedPointMatrix::from_floats`] |
//! | `func_80018BC4` | [`translation_exceeds_fixed_point`] |
//!
//! Nothing is deferred. The stack itself (`D_8007B4F0`, `s_mtx_stack`) is
//! the [`MatrixStack`] the functions are given.
//!
//! # Equivalence decisions
//!
//! - **The destination.** `mlMtxApply` writes through a pointer, which the
//!   callers take from the frame's matrix buffer. The port returns the
//!   matrix; the caller puts it into its buffer
//!   ([`arena`](super::arena)).
//! - **The layout** of `Mtx` (the integer parts of all elements, then the
//!   fractions) is the RSP's and is not the port's: a
//!   [`FixedPointMatrix`] holds each element as one 16.16 number, and
//!   [`gbi::matrix_words`](super::gbi::matrix_words) packs it for the
//!   comparison.
//! - **The conversion** multiplies by 65536 in `f32` and truncates
//!   (`FTOFIX32`). Where the console stops in that conversion (an element
//!   of magnitude 32768 or more, an infinity, a NaN) the port panics
//!   (R-4.5b). The original has stored the pairs of elements before the
//!   stop by then; the port returns nothing.
//! - **The range check** compares with 32767.0 and -32768.0 as the
//!   original does, so a translation between 32767 and 32768 counts as too
//!   large although its conversion does not stop.

use bt_core::math::float::truncate_to_i32;
use bt_core::math::matrix::Mat4;
use bt_core::math::matrix_stack::MatrixStack;

/// A 4×4 matrix in signed 16.16 fixed point, as the RSP reads it
/// (libultra's `Mtx`, catalogue entry `FixedPointMatrix`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct FixedPointMatrix {
    /// The elements; `elements[i][j]` is 65536 times the float matrix's
    /// `rows[i][j]`.
    pub elements: [[i32; 4]; 4],
}

impl FixedPointMatrix {
    /// One in 16.16 fixed point, as a float.
    const ONE: f32 = 65536.0;

    /// The fixed-point form of a float: 65536 times the value, truncated
    /// (`FTOFIX32` of libultra's `gu.h`).
    ///
    /// # Panics
    ///
    /// Where the console stops the game in the conversion: if the product
    /// does not fit an `i32` (a value of magnitude 32768 or more).
    pub fn fixed(value: f32) -> i32 {
        truncate_to_i32(value * FixedPointMatrix::ONE)
    }

    /// Converts a float matrix, element by element in row order.
    ///
    /// # Panics
    ///
    /// Where [`FixedPointMatrix::fixed`] does, for any element.
    #[doc(alias = "guMtxF2L")]
    pub fn from_floats(matrix: &Mat4) -> FixedPointMatrix {
        let mut elements = [[0; 4]; 4];
        for (fixed_row, row) in elements.iter_mut().zip(&matrix.rows) {
            for (fixed, value) in fixed_row.iter_mut().zip(row) {
                *fixed = FixedPointMatrix::fixed(*value);
            }
        }
        FixedPointMatrix { elements }
    }
}

/// The top of the matrix stack in the RSP's fixed point.
///
/// # Panics
///
/// Where the console stops the game: if an element of the matrix has a
/// magnitude of 32768 or more ([`FixedPointMatrix::fixed`]).
#[doc(alias = "mlMtxApply")]
pub fn top_as_fixed_point(stack: &MatrixStack) -> FixedPointMatrix {
    FixedPointMatrix::from_floats(stack.current())
}

/// The largest translation that the check lets through.
const MAX_TRANSLATION: f32 = 32767.0;
/// The smallest translation that the check lets through.
const MIN_TRANSLATION: f32 = -32768.0;

/// Whether a component of the translation of the top matrix (the first
/// three elements of its fourth row) lies outside the integer range of a
/// fixed-point matrix.
#[doc(alias = "func_80018BC4")]
// The two comparisons of the original, not a range test: a range would
// count a NaN as outside, the comparisons do not.
#[allow(clippy::manual_range_contains)]
pub fn translation_exceeds_fixed_point(stack: &MatrixStack) -> bool {
    stack.current().rows[3][..3]
        .iter()
        .any(|&coordinate| coordinate > MAX_TRANSLATION || coordinate < MIN_TRANSLATION)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stack_with(matrix: Mat4) -> MatrixStack {
        let mut stack = MatrixStack::new();
        stack.reset_to(&matrix);
        stack
    }

    fn identity() -> Mat4 {
        let mut matrix = Mat4::default();
        for i in 0..4 {
            matrix.rows[i][i] = 1.0;
        }
        matrix
    }

    #[test]
    fn an_element_is_65536_times_the_float_truncated() {
        assert_eq!(FixedPointMatrix::fixed(1.0), 0x0001_0000);
        assert_eq!(FixedPointMatrix::fixed(-1.0), -0x0001_0000);
        assert_eq!(FixedPointMatrix::fixed(0.5), 0x8000);
        // Truncated towards zero, not rounded down.
        assert_eq!(FixedPointMatrix::fixed(-0.00001), 0);
        assert_eq!(FixedPointMatrix::fixed(0.99999), 0xFFFF);
        assert_eq!(FixedPointMatrix::fixed(32767.5), 0x7FFF_8000);
        assert_eq!(FixedPointMatrix::fixed(-32768.0), i32::MIN);
    }

    #[test]
    #[should_panic(expected = "out of range")]
    fn an_element_of_32768_stops() {
        let _ = FixedPointMatrix::fixed(32768.0);
    }

    #[test]
    fn the_top_matrix_is_converted_row_by_row() {
        let mut matrix = identity();
        matrix.rows[0][1] = 2.0;
        matrix.rows[3] = [10.0, -20.0, 30.5, 1.0];
        let fixed = top_as_fixed_point(&stack_with(matrix));
        assert_eq!(fixed.elements[0], [0x1_0000, 0x2_0000, 0, 0]);
        assert_eq!(fixed.elements[1], [0, 0x1_0000, 0, 0]);
        assert_eq!(
            fixed.elements[3],
            [0xA_0000, -0x14_0000, 0x1E_8000, 0x1_0000]
        );
    }

    #[test]
    fn the_range_check_reads_the_three_translations_only() {
        let exceeds = |row: [f32; 4]| {
            let mut matrix = identity();
            matrix.rows[3] = row;
            translation_exceeds_fixed_point(&stack_with(matrix))
        };
        assert!(!exceeds([0.0, 0.0, 0.0, 1.0]));
        assert!(!exceeds([32767.0, -32768.0, 32767.0, 1.0]));
        assert!(exceeds([32767.004, 0.0, 0.0, 1.0]));
        assert!(exceeds([0.0, -32768.004, 0.0, 1.0]));
        assert!(exceeds([0.0, 0.0, 40000.0, 1.0]));
        // The fourth element is not a translation.
        assert!(!exceeds([0.0, 0.0, 0.0, 1.0e9]));
        // Nor is the rest of the matrix.
        let mut matrix = identity();
        matrix.rows[0][0] = 1.0e9;
        assert!(!translation_exceeds_fixed_point(&stack_with(matrix)));
    }
}
