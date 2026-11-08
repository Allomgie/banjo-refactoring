//! Matrices of `f32`: the 4×4 matrix of the game's transforms and the 3×3
//! rotation matrix.
//!
//! Skeleton of wave 1 package 3: the two types only, so that the quaternion
//! unit (`core2/1EB2EF0.c`) and this module can be ported side by side.
//! The functions of `core2/1ECBCC0.c` (the original's `ml_mtx` part of
//! `ml_mtx_color`) follow with the port of this module.
//!
//! # Layout
//!
//! The original's matrices are `f32[4][4]` (`MtxF`, catalogue entry
//! `Matrix4F`) and `f32[3][3]`, row-major. [`Mat4`] and [`Mat3`] keep the rows
//! in that order: `rows[i][j]` is the C's `m[i][j]`.

/// A 4×4 matrix of `f32` (catalogue entry `Matrix4F`), rows in the
/// original's order.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Mat4 {
    /// The rows; `rows[i][j]` is the C's `m[i][j]`.
    pub rows: [[f32; 4]; 4],
}

/// A 3×3 matrix of `f32`, rows in the original's order.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Mat3 {
    /// The rows; `rows[i][j]` is the C's `m[i][j]`.
    pub rows: [[f32; 3]; 3],
}
