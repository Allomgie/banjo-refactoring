//! The conversion of float matrices to the RSP's fixed-point form, for the
//! bone matrices of a model.
//!
//! Ported from `func_80116684`, the fifth function of the hand-written
//! assembly unit `core2/1EEFCA0` (no C source; decomp `dd255b2`); the other
//! four are [`point_transforms`](super::point_transforms).
//!
//! | Original | Rust |
//! |---|---|
//! | `func_80116684` | [`convert_to_fixed_point`], [`MatrixPoolWriter`] for the frame's matrix arena |
//!
//! Nothing is deferred.
//!
//! # What the original does
//!
//! `func_80116684(src, dst, count)` converts `count` float matrices (64 bytes
//! each) to 16.16 fixed point and writes them to `dst` in the RSP's layout
//! (libultra's `Mtx`: the 16 integer halfwords, then the 16 fraction
//! halfwords). The bone matrix list calls it with the list's base matrix and
//! its bone matrices (`func_800AE598`, `count + 1` matrices) and moves the
//! matrix pool's cursor on by the bytes written.
//!
//! Each element of the first three columns is multiplied by 65536, rounded
//! to the nearest integer (ties to even) and split into its upper and lower
//! halfword. The fourth column is not read: it is written as 0, 0, 0, 1
//! (integer part 1 in the last row). A matrix therefore comes out as an affine
//! matrix whatever its fourth column holds.
//!
//! # Equivalence decisions
//!
//! - **The destination.** The original writes through a pointer into the
//!   matrix pool. The port returns the matrix ([`FixedPointMatrix`], one
//!   16.16 number per element; the packing into halfwords is
//!   [`gbi::matrix_words`](crate::gfx::gbi::matrix_words)), and
//!   [`MatrixPoolWriter`] for the frame's matrix [`Arena`] pushes it. The
//!   arena panics when it is full: the original does not check the pool
//!   (the same finding as `func_8001A4B8`, DEVIATIONS §1).
//! - **Rounding, not truncation.** `guMtxF2L`, which
//!   [`FixedPointMatrix::from_floats`] ports, truncates; this function
//!   rounds (`cvt.w.s`). The two differ in the last fraction bit, so the
//!   bone matrices are not made by `from_floats`.
//! - **A stop in the conversion.** An element of magnitude 32768 or more (or
//!   a NaN, an infinity, a subnormal) stops the game; the port panics. The
//!   original has stored the elements before it; the port returns nothing,
//!   and for a pool of several matrices the matrices before the failing one
//!   are pushed (category A).
//! - **The count.** The original loops with the test at the end and a count
//!   of 0 would run 2^32 times; its one caller passes the list's count plus
//!   one. An empty slice writes nothing.
//! - **The coprocessor.** `func_80116684` saves and restores `$f20` to `$f30`
//!   and uses the registers for the conversion; nothing of that is
//!   observable.

use bt_core::math::matrix::Mat4;

use super::bone_matrices::MatrixPoolWriter;
use super::point_transforms::round_to_i32;
use crate::gfx::arena::Arena;
use crate::gfx::matrix::FixedPointMatrix;

/// One in 16.16 fixed point, as a float (`0x47800000`).
const ONE: f32 = 65536.0;
/// The fixed-point one, the integer part 1.
const FIXED_ONE: i32 = 1 << 16;

/// Converts a float matrix to fixed point: the first three columns rounded,
/// the fourth column (0, 0, 0, 1).
///
/// # Panics
///
/// Where the console stops the game: for an element of magnitude 32768 or
/// more, NaN, infinity or a subnormal element.
#[doc(alias = "func_80116684")]
pub fn convert_to_fixed_point(matrix: &Mat4) -> FixedPointMatrix {
    let mut elements = [[0; 4]; 4];
    for (row, fixed_row) in matrix.rows.iter().zip(elements.iter_mut()) {
        for (value, fixed) in row.iter().take(3).zip(fixed_row.iter_mut()) {
            *fixed = round_to_i32(ONE * *value);
        }
    }
    elements[3][3] = FIXED_ONE;
    FixedPointMatrix { elements }
}

impl MatrixPoolWriter for Arena<FixedPointMatrix> {
    /// Converts the matrices with [`convert_to_fixed_point`] and pushes them
    /// onto the arena, in order.
    fn write_matrices(&mut self, matrices: &[Mat4]) {
        for matrix in matrices {
            self.push(convert_to_fixed_point(matrix));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identity_converts() {
        let mut m = Mat4::default();
        for i in 0..4 {
            m.rows[i][i] = 1.0;
        }
        let fixed = convert_to_fixed_point(&m);
        assert_eq!(fixed.elements[0][0], 0x10000);
        assert_eq!(fixed.elements[3][3], 0x10000);
        assert_eq!(fixed.elements[0][3], 0);
    }

    #[test]
    fn rounds_to_even_and_ignores_the_fourth_column() {
        let mut m = Mat4::default();
        // 2.5 / 65536 is 2.5 fixed-point units: rounds to 2; 3.5 to 4.
        m.rows[0][0] = 2.5 / 65536.0;
        m.rows[0][1] = 3.5 / 65536.0;
        m.rows[0][3] = 77.0;
        m.rows[3][3] = 77.0;
        let fixed = convert_to_fixed_point(&m);
        assert_eq!(fixed.elements[0][0], 2);
        assert_eq!(fixed.elements[0][1], 4);
        assert_eq!(fixed.elements[0][3], 0);
        assert_eq!(fixed.elements[3][3], 0x10000);
    }

    #[test]
    fn the_arena_gets_one_matrix_each() {
        let mut arena = Arena::<FixedPointMatrix>::with_capacity(4);
        let (mut first, mut second) = (Mat4::default(), Mat4::default());
        first.rows[0][0] = 1.0;
        second.rows[0][0] = 2.0;
        arena.write_matrices(&[first, second]);
        assert_eq!(arena.len(), 2);
        assert_eq!(arena.items()[0].elements[0][0], 0x10000);
        assert_eq!(arena.items()[1].elements[0][0], 0x20000);
    }
}
