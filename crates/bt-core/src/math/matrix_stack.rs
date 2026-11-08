//! The matrix stack: Rare's float matrix library (`mlMtx*`), which keeps a
//! stack of 4×4 matrices and applies translations, rotations and scales to
//! the top one, and transforms points and directions by it.
//!
//! Ported from `core1/mlmtx.c` (the original's `matrix_stack`): 26 of its 28
//! functions, and from the hand-written assembly unit `core1/mtx_asm.s` all
//! six functions, which work on the same stack: `mlMtxTranslate` and
//! `mlMtxScale_xyz` (the two the mapping names), and four that no C function
//! names, `func_80019AA0` (pushes the product of two matrices),
//! `func_80019BB8` (multiplies the top by a 3×3 matrix), `func_80019CD4`
//! (resets the stack to the identity matrix) and `func_80019D78` (builds a
//! rotation matrix from three angles). The other two functions of the C file,
//! `mlMtxApply` (conversion of the top to a fixed-point `Mtx`) and
//! `func_80018BC4` (the range check of its translation), are the renderer's
//! (`bt_render::gfx` in the mapping) and are not ported here.
//!
//! # State
//!
//! The original has two globals: the array `D_8007B4F0` of 31 matrices and
//! the pointer `s_mtx_stack` to the top one. The port has no global state
//! (R-4.1): [`MatrixStack`] owns the 31 matrices and the index of the top, and
//! its methods are the functions. The pointer moves by whole matrices only,
//! so an index holds the same information.
//!
//! The matrices are [`Mat4`] with the row-vector convention of
//! [`matrix`]: a point multiplies the matrix from the left, and the
//! translation sits in `rows[3][0..3]`. A rotation, scale or translation
//! multiplies the top matrix *from the left*: the new transform is applied
//! to the points first, in the local frame of what was on the stack before.
//! The angles are in degrees.
//!
//! # Equivalence decisions
//!
//! - **Capacity.** The stack has [`STACK_CAPACITY`] matrices and no bounds
//!   check in the original. A push onto the last matrix writes the 32nd
//!   matrix over `s_mtx_stack` and the globals behind it, and a pop of the
//!   bottom matrix moves the pointer in front of the array; the original
//!   goes on until something reads through the pointer. The port panics in
//!   both cases ([`MatrixStack::push_duplicate`], [`MatrixStack::push_translation`],
//!   [`MatrixStack::pop`], [`MatrixStack::previous`]). The oracle does not
//!   cover those calls; it runs every other function with the top at the
//!   bottom and at the last matrix as well. Whether any caller reaches the
//!   ends was not traced (a finding of the report).
//! - **Initial state.** The original's pointer is `NULL` until the first
//!   reset (`mlMtxSet`, `mlMtx_set_translation` or the assembly's identity
//!   reset), and any other function would stop on it. [`MatrixStack::new`]
//!   starts at the bottom of an array of zero matrices instead, which is the
//!   state after a reset except for the contents; a caller that uses the stack
//!   before a reset has a bug in the original and in the port.
//! - **Pointers become references.** `mlMtx_get_stack_pointer` and
//!   `func_80018BB4` return pointers to the top and to the matrix below it,
//!   which the render code passes to its callbacks. They are
//!   [`MatrixStack::current`] and [`MatrixStack::previous`]. The callbacks
//!   that write through the pointer are not ported yet; a mutable accessor
//!   follows with them.
//! - **Matrix arguments.** `mlMtxGet`, `mlMtxSet` and `func_80018C50` take
//!   `MtxF *`; the port takes `&Mat4`. The product of `func_80018C50` is
//!   [`matrix::multiply`], which sums in the same order and starts from 0.0
//!   as the C does, and the C computes the whole product before it copies it
//!   to the top, which is what the copy of the top in the port does.
//! - **Sine and cosine.** Each rotation calls `func_800137F4` for the sine
//!   and then `func_80013788`, which reads the cosine the first call left in
//!   a global word. The port takes both from one [`SinCos`] of
//!   [`sin_cos_degrees`](trig::sin_cos_degrees). A rotation by
//!   0.0 degrees leaves the stack alone and does not call them.
//! - **The three rotations** are one routine, `rotate_rows`:
//!   pitch turns rows 1 and 2, yaw rows 2 and 0, roll rows 0 and 1, each pair
//!   `(a, b)` as `a' = a·cos + b·sin`, `b' = b·cos − a·sin` on the first three
//!   columns. The yaw of the C names its pair the other way round and writes
//!   row 0 before row 2; the values are the same, and the order of the two
//!   stores is not observable.
//! - **Merged duplicates.** `func_80019224`, `func_800193C4` and
//!   `func_80019480` compute the same transformed point; the first reads its
//!   input into a local so that it may be its own output, and the third takes
//!   the point as three numbers. They are one function,
//!   [`MatrixStack::transform_point`]; a caller that transforms a point in
//!   place copies it first, which gives the C's result (most call sites of
//!   `func_80019224` and all of `func_800192FC` pass the same array twice; the
//!   specification passes separate arrays, and a test of the oracle calls both
//!   originals with one array and compares with the port on a copy).
//!   `mlMtxScale` is
//!   [`MatrixStack::scale_xyz`] with one factor three times, as a thin
//!   wrapper, [`MatrixStack::scale_uniform`].
//! - **Optional parts.** `func_80019750` and `func_8001980C` skip a part when
//!   its pointer is `NULL`; the port takes `Option<&Vec3>` (the game passes
//!   `NULL` for the pivot and, in three places, for the position).
//! - **Float to int.** `func_8001953C` stores truncated floats in `s32`
//!   outputs through [`truncate_to_i32`], which panics where the console
//!   stops the game, and compares the corners with the *truncated* minimum and
//!   maximum so far, converted back to `f32`, as the C does.
//! - **Inverse scale.** `func_8001980C` computes `1.0f / scale` three times;
//!   the port computes it once, which is the same value. For a scale of 0 the
//!   quotient is infinity and the products with the zero entries of a matrix
//!   are invalid operations, which stop the console and give NaN here (B-7;
//!   no caller passes a zero scale as far as is known).
//!
//! - **The assembly products** (`func_80019AA0`, `func_80019BB8`) are not
//!   [`matrix::multiply`]. They sum three terms (`(a·x + b·y) + c·z`) and do
//!   not start from 0.0, which differs from the 0.0 start of `multiply` in the
//!   sign of a zero result, and they never read the fourth column of the
//!   factors: [`MatrixStack::push_product`] writes 0, 0, 0, 1 there, and
//!   [`MatrixStack::premultiply_rotation`] leaves the fourth column and the
//!   translation row alone. Each has its own loop in the original's order.
//! - **The FPU register mode.** `func_80019AA0` and `func_80019BB8` set the
//!   FR bit of the Status register (32 floating-point registers of 64 bits)
//!   with `mtc0` for their loop and clear it before they return. The port has
//!   no registers and the bit is not observable after the call; the oracle
//!   runs the code with the bit set (see the report).
//! - **Unwritten element.** `func_80019D78` leaves `m[3][3]` of its
//!   destination alone (it zeroes `m[3][2]` twice, and the 1.0 it loads is
//!   never stored); [`MatrixStack::rotation_from_pitch_yaw_roll`] does the
//!   same. The function has no caller in the game.
//!
//! # Functions without a caller
//!
//! `func_8001953C` ([`MatrixStack::transform_box_bounds`]) and
//! `mlMtx_push_duplicate` ([`MatrixStack::push_duplicate`]) have no caller in
//! the game (decomp `dd255b2`); their docs say so.
//!
//! [`matrix`]: crate::math::matrix

use crate::math::float::truncate_to_i32;
use crate::math::matrix::{self, Mat3, Mat4};
use crate::math::trig::{self, SinCos};
use crate::math::vec3::{IntVec3, Vec3};

/// The number of matrices the stack holds (`D_8007B4F0[0x1F]`).
pub const STACK_CAPACITY: usize = 31;

/// The matrix stack: [`STACK_CAPACITY`] matrices, and the one on top.
///
/// Catalogue entry `Matrix4F` is the element; the stack itself is the pair of
/// globals `D_8007B4F0` (the array) and `s_mtx_stack` (the pointer to the top
/// matrix).
#[doc(alias = "D_8007B4F0")]
#[doc(alias = "s_mtx_stack")]
#[derive(Debug, Clone, PartialEq)]
pub struct MatrixStack {
    /// The matrices, bottom first. The ones above the top keep their old
    /// contents, as the original's array does.
    entries: [Mat4; STACK_CAPACITY],
    /// The index of the top matrix.
    top: usize,
}

impl Default for MatrixStack {
    fn default() -> MatrixStack {
        MatrixStack::new()
    }
}

impl MatrixStack {
    /// A stack of zero matrices with the bottom one on top; see the module
    /// documentation for how this differs from the original's start.
    pub fn new() -> MatrixStack {
        MatrixStack {
            entries: [Mat4::default(); STACK_CAPACITY],
            top: 0,
        }
    }

    /// A stack from its matrices and the index of the top one, for code that
    /// restores a saved state.
    ///
    /// # Panics
    ///
    /// If `top` is not below [`STACK_CAPACITY`].
    pub fn from_parts(entries: [Mat4; STACK_CAPACITY], top: usize) -> MatrixStack {
        assert!(
            top < STACK_CAPACITY,
            "matrix stack top {top} is outside the stack"
        );
        MatrixStack { entries, top }
    }

    /// All the matrices of the stack, the ones above the top included.
    pub fn entries(&self) -> &[Mat4; STACK_CAPACITY] {
        &self.entries
    }

    /// The index of the top matrix; 0 is the bottom of the stack.
    pub fn top_index(&self) -> usize {
        self.top
    }

    /// Copies the top matrix to `dst`.
    #[doc(alias = "mlMtxGet")]
    pub fn get(&self, dst: &mut Mat4) {
        matrix::copy(dst, self.current());
    }

    /// The top matrix.
    #[doc(alias = "mlMtx_get_stack_pointer")]
    pub fn current(&self) -> &Mat4 {
        &self.entries[self.top]
    }

    /// The matrix below the top one.
    ///
    /// # Panics
    ///
    /// If the top is the bottom of the stack. The original returns a pointer
    /// in front of the array then; the callers (the render code of
    /// `core2/1EB5E70.c`) call it with at least one matrix pushed.
    #[doc(alias = "func_80018BB4")]
    pub fn previous(&self) -> &Mat4 {
        assert!(
            self.top > 0,
            "the matrix stack has no matrix below its bottom"
        );
        &self.entries[self.top - 1]
    }

    /// Multiplies `mtx` by the top matrix and stores the product on top:
    /// `top = mtx * top`, so `mtx` is applied first.
    ///
    /// The product is [`matrix::multiply`].
    #[doc(alias = "func_80018C50")]
    pub fn premultiply(&mut self, mtx: &Mat4) {
        let top = *self.current();
        matrix::multiply(&mut self.entries[self.top], mtx, &top);
    }

    /// Pops the top matrix; the one below it becomes the top. The popped
    /// matrix stays in the array.
    ///
    /// # Panics
    ///
    /// If the top is the bottom of the stack. The original moves the pointer
    /// in front of the array and fails when it is used next.
    #[doc(alias = "mlMtxPop")]
    pub fn pop(&mut self) {
        assert!(self.top > 0, "pop of the bottom matrix of the matrix stack");
        self.top -= 1;
    }

    /// Pushes a matrix: it becomes the top.
    ///
    /// # Panics
    ///
    /// If the stack is full ([`STACK_CAPACITY`] matrices). The original has no
    /// check and overwrites the globals behind the array.
    fn push(&mut self, matrix: Mat4) {
        assert!(
            self.top + 1 < STACK_CAPACITY,
            "push onto a full matrix stack ({STACK_CAPACITY} matrices)"
        );
        self.top += 1;
        self.entries[self.top] = matrix;
    }

    /// Pushes a copy of the top matrix.
    ///
    /// No caller in the game (decomp `dd255b2`).
    ///
    /// # Panics
    ///
    /// If the stack is full, see [`STACK_CAPACITY`].
    #[doc(alias = "mlMtx_push_duplicate")]
    pub fn push_duplicate(&mut self) {
        self.push(*self.current());
    }

    /// Pushes a translation matrix: the identity with `x`, `y` and `z` in the
    /// translation row (the stack below is not applied).
    ///
    /// # Panics
    ///
    /// If the stack is full, see [`STACK_CAPACITY`].
    #[doc(alias = "mlMtx_push_translation")]
    pub fn push_translation(&mut self, x: f32, y: f32, z: f32) {
        let mut matrix = Mat4::default();
        matrix::set_translation(&mut matrix, x, y, z);
        self.push(matrix);
    }

    /// Empties the stack and puts a translation matrix on it.
    #[doc(alias = "mlMtx_set_translation")]
    pub fn reset_to_translation(&mut self, x: f32, y: f32, z: f32) {
        self.top = 0;
        matrix::set_translation(&mut self.entries[0], x, y, z);
    }

    /// Empties the stack and puts a copy of `src` on it.
    #[doc(alias = "mlMtxSet")]
    pub fn reset_to(&mut self, src: &Mat4) {
        self.top = 0;
        matrix::copy(&mut self.entries[0], src);
    }

    /// Turns two rows of the top matrix by `angle` degrees, on the first
    /// three columns: with `a` and `b` the elements of the rows `first` and
    /// `second`, `a' = a * cos + b * sin` and `b' = b * cos - a * sin`. The
    /// matrix is left alone for an angle of 0.0, and the sine and cosine are
    /// not looked up.
    ///
    /// # Panics
    ///
    /// As [`sin_cos_degrees`](trig::sin_cos_degrees): for an angle beyond
    /// about 7.7e11 degrees, and if no sine table is installed.
    fn rotate_rows(&mut self, first: usize, second: usize, angle: f32) {
        if angle != 0.0 {
            let SinCos { sin, cos } = trig::sin_cos_degrees(angle);
            let rows = &mut self.entries[self.top].rows;
            let [first_row, second_row] = rows
                .get_disjoint_mut([first, second])
                .expect("two different rows of the matrix");
            for (cell_a, cell_b) in first_row[..3].iter_mut().zip(&mut second_row[..3]) {
                let (a, b) = (*cell_a, *cell_b);
                *cell_a = a * cos + b * sin;
                *cell_b = b * cos - a * sin;
            }
        }
    }

    /// Rotates the top matrix about the X axis by `angle` degrees (rows 1 and
    /// 2).
    ///
    /// # Panics
    ///
    /// For an angle beyond about 7.7e11 degrees, see
    /// [`sin_cos_degrees`](trig::sin_cos_degrees); the matrix is left alone.
    #[doc(alias = "mlMtxRotPitch")]
    pub fn rotate_pitch(&mut self, angle: f32) {
        self.rotate_rows(1, 2, angle);
    }

    /// Rotates the top matrix about the Y axis by `angle` degrees (rows 2 and
    /// 0).
    ///
    /// # Panics
    ///
    /// As [`rotate_pitch`](Self::rotate_pitch).
    #[doc(alias = "mlMtxRotYaw")]
    pub fn rotate_yaw(&mut self, angle: f32) {
        self.rotate_rows(2, 0, angle);
    }

    /// Rotates the top matrix about the Z axis by `angle` degrees (rows 0 and
    /// 1).
    ///
    /// # Panics
    ///
    /// As [`rotate_pitch`](Self::rotate_pitch).
    #[doc(alias = "mlMtxRotRoll")]
    pub fn rotate_roll(&mut self, angle: f32) {
        self.rotate_rows(0, 1, angle);
    }

    /// Rotates the top matrix by yaw, then pitch, then roll (degrees).
    ///
    /// # Panics
    ///
    /// As [`rotate_pitch`](Self::rotate_pitch), for any of the three angles;
    /// the rotations before it have been applied.
    #[doc(alias = "mlMtxRotatePYR")]
    pub fn rotate_yaw_pitch_roll(&mut self, pitch: f32, yaw: f32, roll: f32) {
        self.rotate_yaw(yaw);
        self.rotate_pitch(pitch);
        self.rotate_roll(roll);
    }

    /// Scales the first three rows of the top matrix by `x`, `y` and `z`
    /// (columns 0 to 2): the translation row and the fourth column stay.
    ///
    /// The assembly entry `mlMtxScale_xyz`, written for the same matrix
    /// layout: `m[0][i] *= x`, `m[1][i] *= y`, `m[2][i] *= z` for `i` = 0 to 2.
    #[doc(alias = "mlMtxScale_xyz")]
    pub fn scale_xyz(&mut self, x: f32, y: f32, z: f32) {
        let rows = &mut self.entries[self.top].rows;
        for (row, factor) in rows.iter_mut().zip([x, y, z]) {
            for cell in &mut row[..3] {
                *cell *= factor;
            }
        }
    }

    /// Scales the top matrix by `scale` on all three axes: [`scale_xyz`]
    /// with one factor.
    ///
    /// [`scale_xyz`]: Self::scale_xyz
    #[doc(alias = "mlMtxScale")]
    pub fn scale_uniform(&mut self, scale: f32) {
        self.scale_xyz(scale, scale, scale);
    }

    /// Translates the top matrix by `(x, y, z)` in its local frame: the
    /// translation row becomes
    /// `m[3][i] + x * m[0][i] + y * m[1][i] + z * m[2][i]`, summed in that
    /// order, for `i` = 0 to 2.
    ///
    /// The assembly entry `mlMtxTranslate`.
    #[doc(alias = "mlMtxTranslate")]
    pub fn translate(&mut self, x: f32, y: f32, z: f32) {
        let [row_x, row_y, row_z, row_translation] = &mut self.entries[self.top].rows;
        for (((cell, x_cell), y_cell), z_cell) in row_translation[..3]
            .iter_mut()
            .zip(&row_x[..3])
            .zip(&row_y[..3])
            .zip(&row_z[..3])
        {
            *cell = *cell + x_cell * x + y_cell * y + z_cell * z;
        }
    }

    /// Sets the translation row of the top matrix to `(x, y, z)`; the other
    /// elements, `m[3][3]` too, stay.
    #[doc(alias = "func_800191F8")]
    pub fn set_translation(&mut self, x: f32, y: f32, z: f32) {
        let row = &mut self.entries[self.top].rows[3];
        row[0] = x;
        row[1] = y;
        row[2] = z;
    }

    /// Transforms a point by the top matrix, applying the translation:
    /// [`transform_point_row_vector`](matrix::transform_point_row_vector) with
    /// the top matrix. `dst` is overwritten.
    ///
    /// The C has three copies of this computation: `func_800193C4`,
    /// `func_80019480` (which takes the point as three numbers) and
    /// `func_80019224`, which reads its input into a local first, so that its
    /// output may be its input (most of its call sites do that). A caller of the
    /// port copies such a point first (`let p = *point;`).
    #[doc(alias = "func_80019224")]
    #[doc(alias = "func_800193C4")]
    #[doc(alias = "func_80019480")]
    pub fn transform_point(&self, dst: &mut Vec3, point: &Vec3) {
        matrix::transform_point_row_vector(dst, self.current(), point);
    }

    /// Transforms a direction by the transpose of the upper-left 3×3 part of
    /// the top matrix, without the translation:
    /// [`transform_direction_column_vector`](matrix::transform_direction_column_vector)
    /// with the top matrix. For a rotation this is the inverse rotation of the
    /// direction. `dst` is overwritten.
    ///
    /// The C reads its input into a local first, so that its output may be its
    /// input (all its call sites do that); a caller of the port copies the direction
    /// first.
    #[doc(alias = "func_800192FC")]
    pub fn transform_direction_column_vector(&self, dst: &mut Vec3, direction: &Vec3) {
        matrix::transform_direction_column_vector(dst, self.current(), direction);
    }

    /// Transforms the eight corners of the box `in_min`..`in_max` by the top
    /// matrix and writes the bounds of the result to `out_min` and `out_max`.
    ///
    /// The corners are built from the integers as floats and transformed by
    /// [`transform_point`](Self::transform_point). The bounds start as the
    /// truncated first corner; each further corner replaces the minimum of an
    /// axis if it is below it, else the maximum if it is above it, in each
    /// case compared with the stored integer converted to `f32` and stored
    /// truncated. So the bounds are of the truncated corners, but the
    /// comparison is with the float.
    ///
    /// No caller in the game (decomp `dd255b2`).
    ///
    /// # Panics
    ///
    /// If a stored corner coordinate does not fit an `i32` (or is not
    /// finite), see [`truncate_to_i32`]; the outputs written so far stay.
    #[doc(alias = "func_8001953C")]
    pub fn transform_box_bounds(
        &self,
        out_min: &mut IntVec3,
        out_max: &mut IntVec3,
        in_min: &IntVec3,
        in_max: &IntVec3,
    ) {
        let mut corners = [Vec3::ZERO; 8];
        for (i, corner) in corners.iter_mut().enumerate() {
            corner.x = (if i & 1 != 0 { in_max.x } else { in_min.x }) as f32;
            corner.y = (if i & 2 != 0 { in_max.y } else { in_min.y }) as f32;
            corner.z = (if i & 4 != 0 { in_max.z } else { in_min.z }) as f32;
        }
        for corner in corners.iter_mut() {
            let point = *corner;
            self.transform_point(corner, &point);
        }
        for axis in 0..3 {
            let first = truncate_to_i32(axis_of(&corners[0], axis));
            *int_axis_mut(out_max, axis) = first;
            *int_axis_mut(out_min, axis) = first;
        }
        for corner in &corners[1..] {
            for axis in 0..3 {
                let value = axis_of(corner, axis);
                if value < *int_axis_mut(out_min, axis) as f32 {
                    *int_axis_mut(out_min, axis) = truncate_to_i32(value);
                } else if (*int_axis_mut(out_max, axis) as f32) < value {
                    *int_axis_mut(out_max, axis) = truncate_to_i32(value);
                }
            }
        }
    }

    /// Applies a placement to the top matrix: translate by `position`, rotate
    /// by yaw (`rotation.y`), pitch (`rotation.x`) and roll (`rotation.z`),
    /// scale uniformly (skipped for a scale of exactly 1.0), then translate
    /// by `-pivot`. A part given as `None` is skipped.
    ///
    /// The game calls it right after resetting the stack to the identity, to
    /// build the model matrix of an actor or of a hit volume.
    ///
    /// # Panics
    ///
    /// As [`rotate_pitch`](Self::rotate_pitch); the parts before it have been
    /// applied.
    #[doc(alias = "func_80019750")]
    pub fn apply_transform(
        &mut self,
        position: Option<&Vec3>,
        rotation: Option<&Vec3>,
        scale: f32,
        pivot: Option<&Vec3>,
    ) {
        if let Some(position) = position {
            self.translate(position.x, position.y, position.z);
        }
        if let Some(rotation) = rotation {
            self.rotate_yaw(rotation.y);
            self.rotate_pitch(rotation.x);
            self.rotate_roll(rotation.z);
        }
        if scale != 1.0 {
            self.scale_uniform(scale);
        }
        if let Some(pivot) = pivot {
            self.translate(-pivot.x, -pivot.y, -pivot.z);
        }
    }

    /// The inverse of [`apply_transform`](Self::apply_transform): translate by
    /// `pivot`, scale by the reciprocal of `scale` (skipped for exactly 1.0),
    /// rotate by roll, pitch and yaw of the negated angles, then translate by
    /// `-position`. A part given as `None` is skipped.
    ///
    /// # Panics
    ///
    /// As [`rotate_pitch`](Self::rotate_pitch); the parts before it have been
    /// applied.
    #[doc(alias = "func_8001980C")]
    pub fn apply_inverse_transform(
        &mut self,
        position: Option<&Vec3>,
        rotation: Option<&Vec3>,
        scale: f32,
        pivot: Option<&Vec3>,
    ) {
        if let Some(pivot) = pivot {
            self.translate(pivot.x, pivot.y, pivot.z);
        }
        if scale != 1.0 {
            self.scale_uniform(1.0 / scale);
        }
        if let Some(rotation) = rotation {
            self.rotate_roll(-rotation.z);
            self.rotate_pitch(-rotation.x);
            self.rotate_yaw(-rotation.y);
        }
        if let Some(position) = position {
            self.translate(-position.x, -position.y, -position.z);
        }
    }

    /// Translates the top matrix by `position`, then rotates it by roll
    /// (`rotation.z`), pitch (`rotation.x`) and yaw (`rotation.y`), in that
    /// order: the opposite order to the rotations of
    /// [`apply_transform`](Self::apply_transform).
    ///
    /// # Panics
    ///
    /// As [`rotate_pitch`](Self::rotate_pitch); the parts before it have been
    /// applied.
    #[doc(alias = "func_800198D4")]
    pub fn translate_then_rotate(&mut self, position: &Vec3, rotation: &Vec3) {
        self.translate(position.x, position.y, position.z);
        self.rotate_roll(rotation.z);
        self.rotate_pitch(rotation.x);
        self.rotate_yaw(rotation.y);
    }

    /// The inverse of [`translate_then_rotate`](Self::translate_then_rotate):
    /// rotates by the negated yaw, pitch and roll, then translates by
    /// `-position`.
    ///
    /// # Panics
    ///
    /// As [`rotate_pitch`](Self::rotate_pitch); the parts before it have been
    /// applied.
    #[doc(alias = "func_80019924")]
    pub fn inverse_translate_then_rotate(&mut self, position: &Vec3, rotation: &Vec3) {
        self.rotate_yaw(-rotation.y);
        self.rotate_pitch(-rotation.x);
        self.rotate_roll(-rotation.z);
        self.translate(-position.x, -position.y, -position.z);
    }

    /// Rotates about the point `position`: translates by it, rotates by roll,
    /// pitch and yaw, and translates back by `-position`.
    ///
    /// # Panics
    ///
    /// As [`rotate_pitch`](Self::rotate_pitch); the parts before it have been
    /// applied.
    #[doc(alias = "func_80019994")]
    pub fn rotate_about_point(&mut self, position: &Vec3, rotation: &Vec3) {
        self.translate(position.x, position.y, position.z);
        self.rotate_roll(rotation.z);
        self.rotate_pitch(rotation.x);
        self.rotate_yaw(rotation.y);
        self.translate(-position.x, -position.y, -position.z);
    }

    /// The inverse rotation about the point `position`: translates by it,
    /// rotates by the negated yaw, pitch and roll, and translates back by
    /// `-position`.
    ///
    /// # Panics
    ///
    /// As [`rotate_pitch`](Self::rotate_pitch); the parts before it have been
    /// applied.
    #[doc(alias = "func_80019A10")]
    pub fn inverse_rotate_about_point(&mut self, position: &Vec3, rotation: &Vec3) {
        self.translate(position.x, position.y, position.z);
        self.rotate_yaw(-rotation.y);
        self.rotate_pitch(-rotation.x);
        self.rotate_roll(-rotation.z);
        self.translate(-position.x, -position.y, -position.z);
    }

    /// Empties the stack and puts the identity matrix on it.
    ///
    /// The same state as [`reset_to_translation`](Self::reset_to_translation)
    /// with a zero translation. 36 call sites start a matrix hierarchy this
    /// way. The C function returns nothing (the register `$v0` holds the
    /// address of the array, which no caller reads).
    #[doc(alias = "func_80019CD4")]
    pub fn reset_to_identity(&mut self) {
        self.top = 0;
        matrix::set_identity(&mut self.entries[0]);
    }

    /// Pushes the product `inner * outer`: `inner` is applied first, then
    /// `outer`. For `j` = 0 to 2 the new top is
    /// `top[i][j] = (inner[i][0] * outer[0][j] + inner[i][1] * outer[1][j]) +
    /// inner[i][2] * outer[2][j]` for `i` = 0 to 2, and
    /// `top[3][j] = ((inner[3][0] * outer[0][j] + inner[3][1] * outer[1][j]) +
    /// inner[3][2] * outer[2][j]) + outer[3][j]`; the fourth column is
    /// `(0, 0, 0, 1)`. The fourth columns of `inner` and `outer` and
    /// `inner[3][3]` are not read, so the factors are affine matrices (as the
    /// stack's are). The matrix below is not changed.
    ///
    /// The callers pass the model matrix (a copy of the top, taken with
    /// [`get`](Self::get)) as `outer` and the matrix of a bone as `inner`.
    ///
    /// # Panics
    ///
    /// If the stack is full, see [`STACK_CAPACITY`]. The original sets the
    /// pointer first and then writes.
    #[doc(alias = "func_80019AA0")]
    pub fn push_product(&mut self, outer: &Mat4, inner: &Mat4) {
        assert!(
            self.top + 1 < STACK_CAPACITY,
            "push onto a full matrix stack ({STACK_CAPACITY} matrices)"
        );
        self.top += 1;
        let out = &mut self.entries[self.top].rows;
        for j in 0..3 {
            let (x, y, z) = (outer.rows[0][j], outer.rows[1][j], outer.rows[2][j]);
            for (out_row, row) in out.iter_mut().zip(&inner.rows) {
                out_row[j] = (row[0] * x + row[1] * y) + row[2] * z;
            }
            out[3][j] += outer.rows[3][j];
        }
        for (i, row) in out.iter_mut().enumerate() {
            row[3] = if i == 3 { 1.0 } else { 0.0 };
        }
    }

    /// Multiplies the top matrix by the 3×3 matrix `rotation` from the left,
    /// on the first three rows and columns: for `i` and `j` = 0 to 2,
    /// `top[i][j] = (rotation[i][0] * top[0][j] + rotation[i][1] * top[1][j]) +
    /// rotation[i][2] * top[2][j]`. The translation row and the fourth column
    /// stay. So `rotation` is applied first, as in
    /// [`premultiply`](Self::premultiply); the caller passes the matrix of a
    /// quaternion.
    #[doc(alias = "func_80019BB8")]
    pub fn premultiply_rotation(&mut self, rotation: &Mat3) {
        let rows = &mut self.entries[self.top].rows;
        for j in 0..3 {
            let (x, y, z) = (rows[0][j], rows[1][j], rows[2][j]);
            for (row, factors) in rows.iter_mut().zip(&rotation.rows) {
                row[j] = (factors[0] * x + factors[1] * y) + factors[2] * z;
            }
        }
    }

    /// Builds the rotation matrix of three angles in degrees into `dst`: the
    /// first about the X axis (as [`rotate_pitch`](Self::rotate_pitch)), the
    /// second about Y, the third about Z. With `(c1, s1)`, `(c2, s2)` and
    /// `(c3, s3)` the cosine and sine of the three angles, the rows are
    /// `(c2·c3, c2·s3, -s2)`, `((s1·c3)·s2 - c1·s3, (s1·s3)·s2 + c1·c3, s1·c2)`
    /// and `((c1·c3)·s2 + s1·s3, (c1·s3)·s2 - s1·c3, c1·c2)`, and the
    /// translation row is zero. The fourth column is zero, but `dst[3][3]` is
    /// not written (the original zeroes `dst[3][2]` twice and never stores the
    /// 1.0 it loads).
    ///
    /// Does not touch the stack; it is here because it builds the matrices
    /// the stack works with. No caller in the game (decomp `dd255b2`).
    ///
    /// # Panics
    ///
    /// As [`rotate_pitch`](Self::rotate_pitch); `dst` is not changed then.
    #[doc(alias = "func_80019D78")]
    pub fn rotation_from_pitch_yaw_roll(dst: &mut Mat4, pitch: f32, yaw: f32, roll: f32) {
        let SinCos { sin: s1, cos: c1 } = trig::sin_cos_degrees(pitch);
        let SinCos { sin: s2, cos: c2 } = trig::sin_cos_degrees(yaw);
        let SinCos { sin: s3, cos: c3 } = trig::sin_cos_degrees(roll);
        let rows = &mut dst.rows;
        rows[0][0] = c2 * c3;
        rows[0][1] = c2 * s3;
        rows[0][2] = -s2;
        rows[1][0] = (s1 * c3) * s2 - c1 * s3;
        rows[1][1] = (s1 * s3) * s2 + c1 * c3;
        rows[1][2] = s1 * c2;
        rows[2][0] = (c1 * c3) * s2 + s1 * s3;
        rows[2][1] = (c1 * s3) * s2 - s1 * c3;
        rows[2][2] = c1 * c2;
        for row in &mut rows[..3] {
            row[3] = 0.0;
        }
        rows[3][..3].fill(0.0);
    }
}

/// Component `axis` (0 to 2) of a vector.
fn axis_of(vector: &Vec3, axis: usize) -> f32 {
    match axis {
        0 => vector.x,
        1 => vector.y,
        _ => vector.z,
    }
}

/// Component `axis` (0 to 2) of an integer vector.
fn int_axis_mut(vector: &mut IntVec3, axis: usize) -> &mut i32 {
    match axis {
        0 => &mut vector.x,
        1 => &mut vector.y,
        _ => &mut vector.z,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::math::trig::{SINE_TABLE_LEN, SineTable, TWO_PI};

    /// The synthetic sine table of the tests of `trig` (`f32::sin` with the
    /// quarter points exact). Not the game's table (D-18): the module never
    /// builds one.
    fn install_sine_table() {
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

    fn translation(x: f32, y: f32, z: f32) -> Mat4 {
        let mut m = Mat4::default();
        matrix::set_translation(&mut m, x, y, z);
        m
    }

    #[test]
    fn push_and_pop_move_the_top() {
        let mut stack = MatrixStack::new();
        stack.reset_to_translation(1.0, 2.0, 3.0);
        stack.push_translation(4.0, 5.0, 6.0);
        assert_eq!(stack.top_index(), 1);
        assert_eq!(*stack.current(), translation(4.0, 5.0, 6.0));
        assert_eq!(*stack.previous(), translation(1.0, 2.0, 3.0));
        stack.push_duplicate();
        assert_eq!(stack.top_index(), 2);
        assert_eq!(*stack.current(), translation(4.0, 5.0, 6.0));
        stack.pop();
        stack.pop();
        assert_eq!(stack.top_index(), 0);
        assert_eq!(*stack.current(), translation(1.0, 2.0, 3.0));
        // The popped matrices stay in the array.
        assert_eq!(stack.entries()[2], translation(4.0, 5.0, 6.0));
    }

    #[test]
    fn reset_to_empties_the_stack() {
        let mut stack = MatrixStack::new();
        stack.push_translation(1.0, 0.0, 0.0);
        stack.push_translation(2.0, 0.0, 0.0);
        let src = translation(7.0, 8.0, 9.0);
        stack.reset_to(&src);
        assert_eq!(stack.top_index(), 0);
        let mut got = Mat4::default();
        stack.get(&mut got);
        assert_eq!(got, src);
    }

    #[test]
    fn translate_moves_along_the_local_axes() {
        let mut stack = MatrixStack::new();
        stack.reset_to_translation(10.0, 20.0, 30.0);
        stack.scale_xyz(2.0, 3.0, 4.0);
        stack.translate(1.0, 1.0, 1.0);
        // Local (1, 1, 1) is (2, 3, 4) in the parent: 10 + 2, 20 + 3, 30 + 4.
        assert_eq!(stack.current().rows[3][..3], [12.0, 23.0, 34.0]);
        stack.set_translation(0.5, 0.25, 0.125);
        assert_eq!(stack.current().rows[3], [0.5, 0.25, 0.125, 1.0]);
    }

    #[test]
    fn scale_leaves_the_translation_alone() {
        let mut stack = MatrixStack::new();
        stack.reset_to(&Mat4 {
            rows: [
                [1.0, 2.0, 3.0, 4.0],
                [5.0, 6.0, 7.0, 8.0],
                [9.0, 10.0, 11.0, 12.0],
                [13.0, 14.0, 15.0, 16.0],
            ],
        });
        stack.scale_xyz(2.0, 3.0, 4.0);
        assert_eq!(
            stack.current().rows,
            [
                [2.0, 4.0, 6.0, 4.0],
                [15.0, 18.0, 21.0, 8.0],
                [36.0, 40.0, 44.0, 12.0],
                [13.0, 14.0, 15.0, 16.0],
            ]
        );
        stack.scale_uniform(0.5);
        assert_eq!(stack.current().rows[0], [1.0, 2.0, 3.0, 4.0]);
    }

    #[test]
    fn premultiply_applies_the_argument_first() {
        let mut stack = MatrixStack::new();
        stack.reset_to_translation(1.0, 0.0, 0.0);
        stack.scale_uniform(2.0);
        // The point (1, 0, 0) is scaled to (2, 0, 0) and then moved by 1.
        let mut mtx = translation(0.0, 5.0, 0.0);
        mtx.rows[0][0] = 3.0;
        stack.premultiply(&mtx);
        let mut out = Vec3::ZERO;
        stack.transform_point(&mut out, &Vec3::new(1.0, 0.0, 0.0));
        assert_eq!(out, Vec3::new(7.0, 10.0, 0.0));
    }

    #[test]
    fn rotations_turn_the_axes() {
        install_sine_table();
        let mut stack = MatrixStack::new();
        stack.reset_to(&translation(0.0, 0.0, 0.0));
        stack.rotate_yaw(90.0);
        let mut out = Vec3::ZERO;
        stack.transform_point(&mut out, &Vec3::new(1.0, 0.0, 0.0));
        assert!((out.x - 0.0).abs() < 1e-5 && (out.z + 1.0).abs() < 1e-5);
        // A rotation by exactly 0 degrees leaves the matrix bit for bit.
        let before = stack.clone();
        stack.rotate_pitch(0.0);
        stack.rotate_roll(-0.0);
        assert_eq!(stack, before);
    }

    #[test]
    fn placement_and_its_inverse_cancel() {
        install_sine_table();
        let position = Vec3::new(10.0, -20.0, 30.0);
        let rotation = Vec3::new(30.0, 45.0, 60.0);
        let pivot = Vec3::new(1.0, 2.0, 3.0);
        let mut stack = MatrixStack::new();
        stack.reset_to(&translation(0.0, 0.0, 0.0));
        stack.apply_transform(Some(&position), Some(&rotation), 2.0, Some(&pivot));
        stack.apply_inverse_transform(Some(&position), Some(&rotation), 2.0, Some(&pivot));
        // The pivot translation is applied before the inverse translates back.
        let mut out = Vec3::ZERO;
        stack.transform_point(&mut out, &Vec3::new(5.0, 6.0, 7.0));
        for (got, want) in [out.x, out.y, out.z].into_iter().zip([5.0, 6.0, 7.0]) {
            assert!((got - want).abs() < 1e-3, "{out:?}");
        }
    }

    #[test]
    fn skipped_parts_change_nothing() {
        let mut stack = MatrixStack::new();
        stack.reset_to_translation(1.0, 2.0, 3.0);
        let before = stack.clone();
        stack.apply_transform(None, None, 1.0, None);
        stack.apply_inverse_transform(None, None, 1.0, None);
        assert_eq!(stack, before);
    }

    #[test]
    fn box_bounds_compare_with_the_truncated_extremes() {
        let mut stack = MatrixStack::new();
        stack.reset_to_translation(0.5, 0.0, 0.0);
        stack.scale_uniform(1.5);
        let (mut lo, mut hi) = (IntVec3::default(), IntVec3::default());
        stack.transform_box_bounds(
            &mut lo,
            &mut hi,
            &IntVec3::new(-3, -3, -3),
            &IntVec3::new(5, 5, 5),
        );
        // x runs from -4.5 + 0.5 to 7.5 + 0.5, truncated towards zero.
        assert_eq!(lo, IntVec3::new(-4, -4, -4));
        assert_eq!(hi, IntVec3::new(8, 7, 7));
    }

    #[test]
    #[should_panic(expected = "full matrix stack")]
    fn push_onto_a_full_stack_panics() {
        let mut stack = MatrixStack::new();
        for _ in 0..STACK_CAPACITY {
            stack.push_duplicate();
        }
    }

    #[test]
    #[should_panic(expected = "bottom matrix")]
    fn pop_of_the_bottom_panics() {
        MatrixStack::new().pop();
    }

    #[test]
    #[should_panic(expected = "outside the stack")]
    fn from_parts_rejects_a_top_outside_the_stack() {
        MatrixStack::from_parts([Mat4::default(); STACK_CAPACITY], STACK_CAPACITY);
    }

    #[test]
    #[should_panic(expected = "no matrix below")]
    fn previous_of_the_bottom_panics() {
        let _ = MatrixStack::new().previous();
    }

    #[test]
    fn the_stack_holds_its_capacity() {
        let mut stack = MatrixStack::new();
        for _ in 1..STACK_CAPACITY {
            stack.push_duplicate();
        }
        assert_eq!(stack.top_index(), STACK_CAPACITY - 1);
    }

    /// An affine matrix of small integers (exact in `f32`): the fourth column
    /// is `(0, 0, 0, 1)`.
    fn affine(seed: f32) -> Mat4 {
        let mut m = Mat4::default();
        for (i, row) in m.rows.iter_mut().enumerate() {
            for (j, cell) in row.iter_mut().enumerate() {
                *cell = if j == 3 {
                    f32::from(i == 3)
                } else {
                    seed + (4 * i + j) as f32 - 3.0 * (i * j) as f32
                };
            }
        }
        m
    }

    #[test]
    fn push_product_is_inner_times_outer() {
        let (outer, inner) = (affine(1.0), affine(-2.0));
        let mut stack = MatrixStack::new();
        stack.reset_to_translation(7.0, 8.0, 9.0);
        let below = *stack.current();
        stack.push_product(&outer, &inner);
        assert_eq!(stack.top_index(), 1);
        assert_eq!(stack.entries()[0], below);
        let mut want = Mat4::default();
        matrix::multiply(&mut want, &inner, &outer);
        assert_eq!(*stack.current(), want);
    }

    #[test]
    fn push_product_ignores_the_fourth_columns_and_writes_its_own() {
        let (mut outer, mut inner) = (affine(1.0), affine(-2.0));
        let mut plain = MatrixStack::new();
        plain.push_product(&outer, &inner);
        for row in outer.rows.iter_mut().chain(inner.rows.iter_mut()) {
            row[3] = 99.0;
        }
        let mut dirty = MatrixStack::new();
        dirty.push_product(&outer, &inner);
        assert_eq!(dirty, plain);
        let top = dirty.current();
        assert_eq!(
            [
                top.rows[0][3],
                top.rows[1][3],
                top.rows[2][3],
                top.rows[3][3]
            ],
            [0.0, 0.0, 0.0, 1.0]
        );
    }

    #[test]
    fn push_product_adds_the_translation_of_outer_last() {
        // (1e8 + -1e8) + 1.0 is 1.0, but 1e8 + (-1e8 + 1.0) is 0.0 in f32.
        let mut outer = Mat4::default();
        outer.rows[0][0] = 1.0;
        outer.rows[1][0] = 1.0;
        outer.rows[3][0] = 1.0;
        let mut inner = Mat4::default();
        inner.rows[3] = [1.0e8, 0.0, 0.0, 1.0];
        inner.rows[3][1] = -1.0e8;
        let mut stack = MatrixStack::new();
        stack.push_product(&outer, &inner);
        // top[3][0] = ((1e8 * 1 + -1e8 * 1) + 0 * 0) + 1.0.
        assert_eq!(stack.current().rows[3][0], 1.0);
    }

    #[test]
    fn push_product_keeps_the_sign_of_a_negative_zero_sum() {
        // Three products of -0.0 sum to -0.0, and -0.0 + -0.0 stays -0.0; a
        // sum that started from 0.0 or added +0.0 would give +0.0.
        let mut outer = Mat4::default();
        outer.rows[0][0] = 1.0;
        outer.rows[1][0] = 1.0;
        outer.rows[2][0] = 1.0;
        outer.rows[3][0] = -0.0;
        let mut inner = Mat4::default();
        inner.rows[3] = [-0.0, -0.0, -0.0, 1.0];
        let mut stack = MatrixStack::new();
        stack.push_product(&outer, &inner);
        assert!(stack.current().rows[3][0].is_sign_negative());
        assert_eq!(stack.current().rows[3][0], 0.0);
    }

    #[test]
    #[should_panic(expected = "full matrix stack")]
    fn push_product_onto_a_full_stack_panics() {
        let mut stack =
            MatrixStack::from_parts([Mat4::default(); STACK_CAPACITY], STACK_CAPACITY - 1);
        stack.push_product(&Mat4::default(), &Mat4::default());
    }

    #[test]
    fn premultiply_rotation_is_the_upper_part_of_premultiply() {
        let top = affine(2.0);
        let rotation = Mat3 {
            rows: [[1.0, -2.0, 3.0], [0.0, 4.0, -1.0], [2.0, 1.0, 5.0]],
        };
        let mut stack = MatrixStack::new();
        stack.reset_to(&top);
        stack.premultiply_rotation(&rotation);
        // The same product with the rotation as the upper-left part of an
        // identity: the translation row and the fourth column are kept.
        let mut wide = Mat4::default();
        matrix::set_identity(&mut wide);
        for (wide_row, row) in wide.rows.iter_mut().zip(&rotation.rows) {
            wide_row[..3].copy_from_slice(row);
        }
        let mut want = Mat4::default();
        matrix::multiply(&mut want, &wide, &top);
        assert_eq!(*stack.current(), want);
        assert_eq!(stack.current().rows[3], top.rows[3]);
        assert_eq!(stack.top_index(), 0);
    }

    #[test]
    fn premultiply_rotation_sums_in_the_original_order() {
        // (a * x + b * y) + c * z: (1e8 - 1e8) + 1.0 is 1.0, but
        // 1e8 + (-1e8 + 1.0) would be 0.0 in f32.
        let mut top = Mat4::default();
        top.rows[0][0] = 1.0;
        top.rows[1][0] = 1.0;
        top.rows[2][0] = 1.0;
        let rotation = Mat3 {
            rows: [[1.0e8, -1.0e8, 1.0], [0.0; 3], [0.0; 3]],
        };
        let mut stack = MatrixStack::new();
        stack.reset_to(&top);
        stack.premultiply_rotation(&rotation);
        assert_eq!(stack.current().rows[0][0], 1.0);
    }

    #[test]
    fn reset_to_identity_empties_the_stack() {
        let mut stack = MatrixStack::new();
        stack.reset_to_translation(1.0, 2.0, 3.0);
        stack.push_translation(4.0, 5.0, 6.0);
        stack.reset_to_identity();
        assert_eq!(stack.top_index(), 0);
        let mut identity = Mat4::default();
        matrix::set_identity(&mut identity);
        assert_eq!(*stack.current(), identity);
        // The matrix above stays in the array.
        assert_eq!(stack.entries()[1], translation(4.0, 5.0, 6.0));
    }

    #[test]
    fn rotation_from_pitch_yaw_roll_matches_the_single_rotations() {
        install_sine_table();
        let corner = 7.0;
        for angle in [30.0f32, -75.0, 200.0] {
            let single = [
                (
                    angle,
                    0.0,
                    0.0,
                    MatrixStack::rotate_pitch as fn(&mut MatrixStack, f32),
                ),
                (0.0, angle, 0.0, MatrixStack::rotate_yaw),
                (0.0, 0.0, angle, MatrixStack::rotate_roll),
            ];
            for (pitch, yaw, roll, rotate) in single {
                let mut dst = Mat4::default();
                dst.rows[3][3] = corner;
                MatrixStack::rotation_from_pitch_yaw_roll(&mut dst, pitch, yaw, roll);
                let mut stack = MatrixStack::new();
                stack.reset_to_identity();
                rotate(&mut stack, angle);
                let mut want = *stack.current();
                want.rows[3][3] = corner;
                assert_eq!(dst, want, "angle {angle}");
            }
        }
    }

    #[test]
    fn rotation_from_pitch_yaw_roll_with_all_three_angles() {
        install_sine_table();
        let mut dst = Mat4::default();
        MatrixStack::rotation_from_pitch_yaw_roll(&mut dst, 90.0, 90.0, 90.0);
        // With the cosines 0 and the sines 1, the elements with one sine
        // factor and the ones with two remain.
        let want = [
            [0.0, 0.0, -1.0, 0.0],
            [-0.0, 1.0, 0.0, 0.0],
            [1.0, -0.0, 0.0, 0.0],
            [0.0, 0.0, 0.0, 0.0],
        ];
        assert_eq!(dst.rows, want);
    }

    #[test]
    fn rotation_from_pitch_yaw_roll_leaves_the_corner_alone() {
        install_sine_table();
        let mut dst = Mat4::default();
        for row in &mut dst.rows {
            *row = [9.0; 4];
        }
        MatrixStack::rotation_from_pitch_yaw_roll(&mut dst, 10.0, 20.0, 30.0);
        assert_eq!(dst.rows[3][3], 9.0);
        assert_eq!(dst.rows[3][..3], [0.0; 3]);
        assert_eq!([dst.rows[0][3], dst.rows[1][3], dst.rows[2][3]], [0.0; 3]);
    }

    #[test]
    fn rotation_from_pitch_yaw_roll_trap_leaves_dst_alone() {
        install_sine_table();
        let before = affine(3.0);
        let mut dst = before;
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            MatrixStack::rotation_from_pitch_yaw_roll(&mut dst, 10.0, 20.0, 1.0e13);
        }));
        assert!(result.is_err());
        assert_eq!(dst, before);
    }
}
