//! The bone matrix list of a skinned model: one 4×4 matrix per bone of the
//! skeleton and a base matrix, built from the skeleton's parent links and the
//! animation pose, with the lookups the actors use to attach things to a bone.
//!
//! Ported from `core2/1E875C0.c`, 22 of its 24 functions; `func_800AE5F0`
//! (the defragmentation of the list and its override list) is replaced by
//! Rust ownership and `func_800AE080`, `func_800AE0E8` and `func_800AE124`
//! split into the handle lookup, which has no counterpart, and the function
//! that uses its result.
//!
//! | Original | Rust |
//! |---|---|
//! | `func_800ADCD0`, `func_800ADD80` | [`BoneMatrixList::resize_to_skeleton`] |
//! | `func_800ADE2C` | [`BoneMatrixList::matrix`] |
//! | `func_800ADE50` | [`BoneMatrixList::find_bone_matrix`] |
//! | `func_800ADEC4` | [`BoneMatrixList::set_matrices_of_bone`] |
//! | `func_800ADF5C`, `func_800ADFE0` | [`BoneMatrixList::free`] |
//! | `func_800ADF98`, `func_800AE020` | [`BoneMatrixList::new`] |
//! | `func_800AE0B8`, `func_800AE0D0`, `func_800AE0E8`, `func_800AE124` | [`BoneMatrixList::count_or`] |
//! | `func_800AE160`, `func_800AE1E8` | [`BoneMatrixList::update_from_pose`] |
//! | `func_800AE290` | [`BoneMatrixList::build_from_pose`] |
//! | `func_800AE40C` | [`BoneMatrixList::build_from_pose_scaled`] |
//! | `func_800AE598` | [`BoneMatrixList::copy_to_matrix_pool`] |
//! | `func_800AE630` | [`BoneMatrixList::bone_position`] |
//! | `func_800AE6BC` | [`BoneMatrixList::bone_overrides`] |
//! | `func_800AE6FC` | [`BoneMatrixList::set_bone_overrides`] |
//! | `func_800AE708` | [`BoneMatrixList::copy_matrices_by_bone_id`] |
//!
//! # The data
//!
//! A list is a block `{ count: s32, capacity: s32, overrides: *mut
//! BoneOverrideList (+8), overrides_handle: s16 (+0xC), base: f32[4][4]
//! (+0x10), matrices: f32[4][4] × capacity (+0x50) }` (the catalogue entry
//! `BoneMatrixList`). The matrix of a bone is at `0x50 + 0x40 * bone`; the
//! index -1 names the base matrix. [`BoneMatrixList`] keeps the base matrix,
//! the block's matrices (their number is the capacity) and the count of those
//! in use, and the optional override list that the block owns.
//!
//! The original's functions use the game's matrix stack (`mlMtx*`)
//! as scratch space: they reset it to the identity, set it to a parent's
//! matrix, multiply a rotation and a scale on and copy the top into a bone's
//! matrix. The stack is [`bt_core::math::matrix_stack::MatrixStack`], and the
//! functions that use it take it (`stack`), as the other ports of the wave do;
//! what they leave on it is state the oracle compares.
//!
//! # Calls into the renderer
//!
//! Two functions call hand-written assembly that belongs to the renderer and
//! is not ported (it is the animation evaluation proper, `func_800AE820` of
//! `core2/1E88110`, and the conversion of the matrices to the fixed-point
//! form of the RSP, `func_80116684`). They go through two small traits that
//! the functions receive: [`BoneMatrixEvaluator`] and [`MatrixPoolWriter`].
//! Their methods name the originals in their docs and carry no alias.
//!
//! # Equivalence decisions
//!
//! - **Heap and handle table collapse.** The original has a variant that
//!   works on a block it holds a pointer to (`func_800ADCD0`, `func_800ADF5C`,
//!   `func_800ADF98`, `func_800AE160`) and one that works on a handle of
//!   core1's table (`func_800ADD80`, `func_800ADFE0`, `func_800AE020`,
//!   `func_800AE1E8`, `func_800AE290`, `func_800AE40C`); the table exists so
//!   that the defragmenting heap can move a block. The two variants do the
//!   same to the same data and are one function each. The handle's calls
//!   (`func_8001B668` allocates, `func_8001B710` reallocates, `func_8001B754`
//!   frees, `func_8001B798` returns the block, `func_800AE080` is the lookup
//!   with the check for handle 0) have no counterpart. The adapter of the
//!   oracle makes them as stubs, in the original's order, around the one Rust
//!   function; that is how the handle variants are verified.
//! - **The override list is owned.** The block holds a pointer to an override
//!   list (`+8`) or the handle of one (`+0xC`), which the pointer variants
//!   free (`func_800E0A50`) and the handle variants free through the handle
//!   table (`func_800E0A70`): `Option<BoneOverrideList>`.
//!   `func_800AE6BC` returns the list for the handle if there is one and the
//!   pointer otherwise; `func_800AE6FC` stores a handle. In the port both are
//!   the field.
//! - **Growth.** A list whose capacity is below the skeleton's bone count is
//!   reallocated to `count * 64 + 0x50` bytes and its capacity set to the
//!   count; the old contents are copied. The port grows its storage to the
//!   count (the new matrices are zero; the original's hold what the heap held,
//!   and every function that grows the list fills the new matrices before it
//!   reads them: `func_800ADCD0` and `func_800ADD80` write the identity,
//!   `func_800AE290` and `func_800AE40C` their bone matrices and
//!   `func_800AE160` and `func_800AE1E8` leave them to the evaluation).
//!   The list never shrinks. The count (`s32`) is the skeleton's bone count
//!   (`s16`); a negative bone count is not reachable (a skeleton has at least
//!   no joints) and the port rejects it (category A).
//! - **Lookups by bone id.** `func_800ADE50` and `func_800AE630` compare the
//!   skeleton's bone count with the list's count and return 0 on a mismatch;
//!   then they walk the matrices and the skeleton's joints together and take
//!   the first joint whose bone id is the argument. `func_800ADEC4` does the
//!   same walk but acts on every matching joint.
//! - **Matrix by bone index.** `func_800ADE2C` does address arithmetic on the
//!   list's address: bone -1 is `+0x10`, any other bone `+0x50 + 0x40 * bone`,
//!   unchecked. [`BoneMatrixList::matrix`] returns the matrix: the base for -1
//!   and the block's matrix `bone` otherwise, and panics for an index outside
//!   the block (the original would form a pointer past it; category A).
//! - **A missing list.** `func_800AE0B8` and `func_800AE0D0` return the count
//!   of a list or a default for NULL (1 and 0). They are
//!   [`BoneMatrixList::count_or`] with the default as an argument (porting
//!   guide §6.7), taking an `Option`; the handle variants `func_800AE0E8` and
//!   `func_800AE124` do the same for a handle (the adapter resolves it).
//!   `func_800AE708` calls `func_800AE0B8()` without an argument (K&R, needed
//!   for the match): the callee reads `$a0`, which still holds the list
//!   (category D); the port passes the list.
//! - **The pose of a bone.** `func_800AE290` and `func_800AE40C` read the
//!   bone's pose through its id (`func_800DFB7C`). Both are
//!   [`BoneMatrixList::build_from_pose`] and
//!   [`BoneMatrixList::build_from_pose_scaled`] on one private routine; they
//!   differ in the scale of the pose, which only the second applies. Neither
//!   applies the translation: the matrices carry rotation (and scale) only.
//!   The parent's matrix is the one the previous iteration left on the stack
//!   when the parent is the previous bone; otherwise the stack is set to the
//!   parent's matrix (read from the block, also from a bone that comes later
//!   and so still holds the old value) or reset to the identity for the root.
//! - **Heap-only function.** `func_800AE598` copies the base matrix and the
//!   bone matrices to the matrix pool through the assembly routine and
//!   advances the pool's cursor by one 64-byte matrix each; the cursor's
//!   advance belongs to the pool ([`MatrixPoolWriter`]).
//! - **Defragmentation.** `func_800AE5F0` frees nothing and moves the list and
//!   its override list; in the port nothing moves (`none::replaced_by_std`
//!   in the mapping).

use bt_assets::model::skeleton::Skeleton;
use bt_core::math::matrix::{self, Mat3, Mat4};
use bt_core::math::matrix_stack::MatrixStack;
use bt_core::math::quaternion::{self, Quat};
use bt_core::math::vec3::Vec3;

use super::bone_overrides::BoneOverrideList;
use super::bone_pose::BonePose;

/// The animation evaluation the renderer provides: it computes the matrix of
/// every bone from the pose, the skeleton and the override list.
pub trait BoneMatrixEvaluator {
    /// The original's `func_800AE820` (hand-written assembly of
    /// `core2/1E88110`): fills `matrices`, one per bone, from `pose` and
    /// `skeleton`, applying `overrides` if the list has any.
    fn evaluate_bone_matrices(
        &mut self,
        pose: &BonePose,
        skeleton: &Skeleton,
        matrices: &mut [Mat4],
        overrides: Option<&BoneOverrideList>,
    );
}

/// The frame's matrix pool, as far as the bone matrices need it.
pub trait MatrixPoolWriter {
    /// The original's `func_80116684` (assembly): converts the matrices to
    /// the fixed-point form of the RSP and writes them at the pool's cursor.
    /// The cursor moves on by 64 bytes for each matrix.
    fn write_matrices(&mut self, matrices: &[Mat4]);
}

/// A bone matrix list.
#[derive(Debug, Clone, PartialEq)]
pub struct BoneMatrixList {
    base: Mat4,
    /// The matrices of the block: its capacity.
    matrices: Vec<Mat4>,
    /// The matrices in use.
    count: usize,
    overrides: Option<BoneOverrideList>,
}

/// The number of bones of a skeleton as a count of matrices.
///
/// # Panics
///
/// For a negative bone count (not reachable, see the module documentation).
fn bone_count(skeleton: &Skeleton) -> usize {
    usize::try_from(skeleton.bone_count()).expect("a skeleton has no negative bone count")
}

impl BoneMatrixList {
    /// A list from the stored state: the base matrix, the block's matrices
    /// (their number is the capacity), the number of them in use and the
    /// override list. For the owners that keep a list in stored form and
    /// for the adapter of the oracle.
    ///
    /// # Panics
    ///
    /// If `count` is above the number of matrices.
    pub fn from_parts(
        base: Mat4,
        matrices: Vec<Mat4>,
        count: usize,
        overrides: Option<BoneOverrideList>,
    ) -> BoneMatrixList {
        assert!(
            count <= matrices.len(),
            "more matrices in use than the block holds"
        );
        BoneMatrixList {
            base,
            matrices,
            count,
            overrides,
        }
    }

    /// The base matrix (`+0x10`).
    pub fn base(&self) -> &Mat4 {
        &self.base
    }

    /// The matrices of the block, all `capacity` of them.
    pub fn block_matrices(&self) -> &[Mat4] {
        &self.matrices
    }

    /// The matrices in use, one per bone.
    pub fn matrices(&self) -> &[Mat4] {
        &self.matrices[..self.count]
    }

    /// The matrices in use, writable.
    pub fn matrices_mut(&mut self) -> &mut [Mat4] {
        &mut self.matrices[..self.count]
    }

    /// The number of matrices the block holds (`+4`).
    pub fn capacity(&self) -> usize {
        self.matrices.len()
    }

    /// The number of matrices in use (`+0`).
    pub fn count(&self) -> usize {
        self.count
    }

    /// A new, empty list: no matrices, no override list, and the current
    /// matrix as base. The original resets the stack to the identity first and
    /// copies the top into the base, so the base is the identity and the stack
    /// is left reset. The heap variant (`func_800ADF98`) and the handle
    /// variant (`func_800AE020`) are the same.
    #[doc(alias = "func_800ADF98")]
    #[doc(alias = "func_800AE020")]
    pub fn new(stack: &mut MatrixStack) -> BoneMatrixList {
        let mut base = Mat4::default();
        stack.reset_to_identity();
        stack.get(&mut base);
        BoneMatrixList {
            base,
            matrices: Vec::new(),
            count: 0,
            overrides: None,
        }
    }

    /// Frees the list and, first, its override list. The heap variant
    /// (`func_800ADF5C`) frees the override list through `func_800E0A50`, the
    /// handle variant (`func_800ADFE0`) through its handle.
    #[doc(alias = "func_800ADF5C")]
    #[doc(alias = "func_800ADFE0")]
    pub fn free(self) {
        if let Some(overrides) = self.overrides {
            overrides.free();
        }
    }

    /// Grows the storage to `count` matrices if it holds fewer. The original
    /// reallocates the block to `count * 64 + 0x50` bytes and sets the
    /// capacity; the new matrices are zero here.
    fn grow_to(&mut self, count: usize) {
        if self.matrices.len() < count {
            self.matrices.resize(count, Mat4::default());
        }
    }

    /// Resizes the list to the skeleton's bone count (growing the block if it
    /// is too small) and sets every matrix to the identity. The matrix stack
    /// is reset to the identity on the way and left so.
    ///
    /// # Panics
    ///
    /// For a negative bone count.
    #[doc(alias = "func_800ADCD0")]
    #[doc(alias = "func_800ADD80")]
    pub fn resize_to_skeleton(&mut self, skeleton: &Skeleton, stack: &mut MatrixStack) {
        let count = bone_count(skeleton);
        self.grow_to(count);
        self.count = count;
        stack.reset_to_identity();
        for matrix in &mut self.matrices[..count] {
            stack.get(matrix);
        }
    }

    /// The base matrix for bone -1, otherwise the block's matrix `bone`.
    ///
    /// # Panics
    ///
    /// If `bone` is below -1 or not a matrix of the block.
    #[doc(alias = "func_800ADE2C")]
    pub fn matrix(&self, bone: i32) -> &Mat4 {
        if bone == -1 {
            &self.base
        } else {
            &self.matrices[usize::try_from(bone).expect("a bone index is -1 or more")]
        }
    }

    /// The matrix of the first joint of `skeleton` whose bone id is
    /// `bone_id`, or `None` if the skeleton's bone count differs from the
    /// list's count or no joint has the id.
    #[doc(alias = "func_800ADE50")]
    pub fn find_bone_matrix(&self, skeleton: &Skeleton, bone_id: i32) -> Option<&Mat4> {
        if skeleton.bone_count() != self.count as i32 {
            return None;
        }
        self.matrices()
            .iter()
            .zip(skeleton.joints())
            .find(|(_, joint)| i32::from(joint.bone_id) == bone_id)
            .map(|(matrix, _)| matrix)
    }

    /// Copies `matrix` over the matrix of every joint of `skeleton` whose
    /// bone id is `bone_id`, if the skeleton's bone count is the list's
    /// count; does nothing otherwise.
    #[doc(alias = "func_800ADEC4")]
    pub fn set_matrices_of_bone(&mut self, skeleton: &Skeleton, bone_id: i32, matrix: &Mat4) {
        if self.count as i32 != skeleton.bone_count() {
            return;
        }
        for (target, joint) in self.matrices[..self.count]
            .iter_mut()
            .zip(skeleton.joints())
        {
            if bone_id == i32::from(joint.bone_id) {
                matrix::copy(target, matrix);
            }
        }
    }

    /// The count of the list, or `missing` if there is none. The count is
    /// 1 for `func_800AE0B8` and `func_800AE0E8`, 0 for `func_800AE0D0` and
    /// `func_800AE124`; the last two look the list up by its handle.
    #[doc(alias = "func_800AE0B8")]
    #[doc(alias = "func_800AE0D0")]
    #[doc(alias = "func_800AE0E8")]
    #[doc(alias = "func_800AE124")]
    pub fn count_or(list: Option<&BoneMatrixList>, missing: i32) -> i32 {
        match list {
            Some(list) => list.count as i32,
            None => missing,
        }
    }

    /// Grows the list to the skeleton's bone count if needed, sets the count
    /// and lets the renderer evaluate the bone matrices from `pose` and the
    /// list's override list. The matrices keep their old values until the
    /// evaluator writes them.
    ///
    /// # Panics
    ///
    /// For a negative bone count.
    #[doc(alias = "func_800AE160")]
    #[doc(alias = "func_800AE1E8")]
    pub fn update_from_pose(
        &mut self,
        skeleton: &Skeleton,
        pose: &BonePose,
        evaluator: &mut impl BoneMatrixEvaluator,
    ) {
        let count = bone_count(skeleton);
        self.grow_to(count);
        self.count = count;
        evaluator.evaluate_bone_matrices(
            pose,
            skeleton,
            &mut self.matrices[..count],
            self.overrides.as_ref(),
        );
    }

    /// Builds the bone matrices from the skeleton's parent links and the
    /// pose: each is its parent's matrix with the bone's rotation applied. The
    /// matrix stack is used as scratch and is left holding the last matrix.
    ///
    /// # Panics
    ///
    /// For a negative bone count, a bone id that is not a bone of `pose`, or a
    /// parent that is not a matrix of the block; and as the conversion of a
    /// zero quaternion does.
    #[doc(alias = "func_800AE290")]
    pub fn build_from_pose(
        &mut self,
        skeleton: &Skeleton,
        pose: &BonePose,
        stack: &mut MatrixStack,
    ) {
        self.build(skeleton, pose, stack, false);
    }

    /// As [`build_from_pose`](Self::build_from_pose), with the pose's scale
    /// applied after the rotation.
    ///
    /// # Panics
    ///
    /// As [`build_from_pose`](Self::build_from_pose).
    #[doc(alias = "func_800AE40C")]
    pub fn build_from_pose_scaled(
        &mut self,
        skeleton: &Skeleton,
        pose: &BonePose,
        stack: &mut MatrixStack,
    ) {
        self.build(skeleton, pose, stack, true);
    }

    fn build(
        &mut self,
        skeleton: &Skeleton,
        pose: &BonePose,
        stack: &mut MatrixStack,
        scaled: bool,
    ) {
        let count = bone_count(skeleton);
        self.grow_to(count);
        self.count = count;
        for (index, joint) in skeleton.joints().iter().enumerate().take(count) {
            let mut rotation = Quat::IDENTITY;
            let mut scale = Vec3::ZERO;
            let mut translation = Vec3::ZERO;
            pose.copy_bone(
                usize::try_from(joint.bone_id).expect("a bone id is not negative"),
                &mut rotation,
                &mut scale,
                &mut translation,
            );
            if joint.parent == -1 {
                stack.reset_to_identity();
            } else if i32::from(joint.parent) + 1 != index as i32 {
                let parent = self.matrices
                    [usize::try_from(joint.parent).expect("a parent index is -1 or more")];
                stack.reset_to(&parent);
            }
            if !quaternion::is_identity(&rotation) {
                let mut rotation_matrix = Mat3::default();
                quaternion::to_matrix3(&rotation, &mut rotation_matrix);
                stack.premultiply_rotation(&rotation_matrix);
            }
            if scaled {
                stack.scale_xyz(scale.x, scale.y, scale.z);
            }
            stack.get(&mut self.matrices[index]);
        }
    }

    /// Writes the base matrix and the bone matrices to the frame's matrix
    /// pool, converted to fixed point (the pool's cursor moves on by one
    /// matrix each).
    #[doc(alias = "func_800AE598")]
    pub fn copy_to_matrix_pool(&self, pool: &mut impl MatrixPoolWriter) {
        let mut all = Vec::with_capacity(self.count + 1);
        all.push(self.base);
        all.extend_from_slice(&self.matrices[..self.count]);
        pool.write_matrices(&all);
    }

    /// The position of the joint with the bone id `bone_id`, transformed by
    /// its bone matrix, or `None` if the skeleton's bone count differs from
    /// the list's count or no joint has the id (the original returns 0 and
    /// leaves `out` alone).
    #[doc(alias = "func_800AE630")]
    pub fn bone_position(&self, skeleton: &Skeleton, bone_id: i32, out: &mut Vec3) -> bool {
        if self.count as i32 != skeleton.bone_count() {
            return false;
        }
        for (matrix, joint) in self.matrices[..self.count].iter().zip(skeleton.joints()) {
            if bone_id == i32::from(joint.bone_id) {
                let position = Vec3::new(joint.position[0], joint.position[1], joint.position[2]);
                matrix::transform_point_row_vector(out, matrix, &position);
                return true;
            }
        }
        false
    }

    /// The list's override list, if it has one.
    #[doc(alias = "func_800AE6BC")]
    pub fn bone_overrides(&self) -> Option<&BoneOverrideList> {
        self.overrides.as_ref()
    }

    /// Gives the list an override list (the original stores its handle).
    #[doc(alias = "func_800AE6FC")]
    pub fn set_bone_overrides(&mut self, overrides: Option<BoneOverrideList>) {
        self.overrides = overrides;
    }

    /// Copies the matrices of this list (the source) into `dst`, one for each
    /// joint of `dst_skeleton`, from the matrix of the joint with the same
    /// bone id in `source_skeleton`. `dst` is first resized to
    /// `dst_skeleton`'s bone count and its matrices reset to the identity.
    /// Returns `false` (leaving `dst` as far as it got) if this list has no
    /// matrices, the source skeleton has fewer bones or another scale than
    /// `dst_skeleton`, or a bone of `dst_skeleton` is not in the source.
    ///
    /// # Panics
    ///
    /// For a negative bone count of `dst_skeleton`.
    #[doc(alias = "func_800AE708")]
    pub fn copy_matrices_by_bone_id(
        &self,
        source_skeleton: &Skeleton,
        dst: &mut BoneMatrixList,
        dst_skeleton: &Skeleton,
        stack: &mut MatrixStack,
    ) -> bool {
        if Self::count_or(Some(self), 1) == 0 {
            return false;
        }
        if source_skeleton.bone_count() < dst_skeleton.bone_count() {
            return false;
        }
        if dst_skeleton.scale() != source_skeleton.scale() {
            return false;
        }
        dst.resize_to_skeleton(dst_skeleton, stack);
        for (target, joint) in dst.matrices[..dst.count]
            .iter_mut()
            .zip(dst_skeleton.joints())
        {
            match self.find_bone_matrix(source_skeleton, i32::from(joint.bone_id)) {
                None => return false,
                Some(found) => matrix::copy(target, found),
            }
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn skeleton(joints: &[(f32, i16, i16)], scale: f32) -> Skeleton {
        let mut bytes = Vec::new();
        bytes.extend_from_slice(&scale.to_be_bytes());
        bytes.extend_from_slice(&(joints.len() as i16).to_be_bytes());
        bytes.extend_from_slice(&[0, 0]);
        for &(x, id, parent) in joints {
            for v in [x, x + 1.0, x + 2.0] {
                bytes.extend_from_slice(&v.to_be_bytes());
            }
            bytes.extend_from_slice(&id.to_be_bytes());
            bytes.extend_from_slice(&parent.to_be_bytes());
        }
        Skeleton::parse(&bytes).unwrap()
    }

    fn marked(value: f32) -> Mat4 {
        let mut m = Mat4::default();
        m.rows[0][0] = value;
        m
    }

    fn identity() -> Mat4 {
        let mut m = Mat4::default();
        matrix::set_identity(&mut m);
        m
    }

    fn list(count: usize, capacity: usize) -> BoneMatrixList {
        BoneMatrixList::from_parts(
            marked(100.0),
            (0..capacity).map(|i| marked(i as f32 + 1.0)).collect(),
            count,
            None,
        )
    }

    #[test]
    fn a_new_list_has_the_identity_as_base() {
        let mut stack = MatrixStack::new();
        stack.reset_to(&marked(7.0));
        let list = BoneMatrixList::new(&mut stack);
        assert_eq!(*list.base(), identity());
        assert_eq!(list.count(), 0);
        assert_eq!(list.capacity(), 0);
        assert_eq!(*stack.current(), identity());
    }

    #[test]
    fn resizing_grows_the_block_and_resets_the_matrices() {
        let mut stack = MatrixStack::new();
        let mut list = list(1, 1);
        let skeleton = skeleton(&[(0.0, 0, -1), (1.0, 1, 0), (2.0, 2, 1)], 1.0);
        list.resize_to_skeleton(&skeleton, &mut stack);
        assert_eq!(list.capacity(), 3);
        assert_eq!(list.count(), 3);
        assert!(list.matrices().iter().all(|m| *m == identity()));
        // The list never shrinks.
        let small = self::skeleton(&[(0.0, 0, -1)], 1.0);
        list.resize_to_skeleton(&small, &mut stack);
        assert_eq!(list.capacity(), 3);
        assert_eq!(list.count(), 1);
    }

    #[test]
    fn the_base_is_bone_minus_one() {
        let list = list(2, 2);
        assert_eq!(list.matrix(-1).rows[0][0], 100.0);
        assert_eq!(list.matrix(1).rows[0][0], 2.0);
    }

    #[test]
    fn lookups_need_a_skeleton_of_the_lists_size() {
        let list = list(2, 2);
        let skeleton = skeleton(&[(0.0, 10, -1), (1.0, 20, 0)], 1.0);
        assert_eq!(
            list.find_bone_matrix(&skeleton, 20).unwrap().rows[0][0],
            2.0
        );
        assert!(list.find_bone_matrix(&skeleton, 30).is_none());
        let other = self::skeleton(&[(0.0, 10, -1)], 1.0);
        assert!(list.find_bone_matrix(&other, 10).is_none());
        let mut out = Vec3::ZERO;
        assert!(!list.bone_position(&other, 10, &mut out));
        assert!(list.bone_position(&skeleton, 10, &mut out));
    }

    #[test]
    fn a_matrix_is_set_for_every_joint_with_the_id() {
        let mut list = list(3, 3);
        let skeleton = skeleton(&[(0.0, 5, -1), (1.0, 5, 0), (2.0, 6, 1)], 1.0);
        list.set_matrices_of_bone(&skeleton, 5, &marked(9.0));
        let firsts: Vec<f32> = list.matrices().iter().map(|m| m.rows[0][0]).collect();
        assert_eq!(firsts, [9.0, 9.0, 3.0]);
    }

    #[test]
    fn the_count_of_a_missing_list_is_the_default() {
        assert_eq!(BoneMatrixList::count_or(None, 1), 1);
        assert_eq!(BoneMatrixList::count_or(None, 0), 0);
        assert_eq!(BoneMatrixList::count_or(Some(&list(2, 3)), 0), 2);
    }

    #[test]
    fn freeing_drops_the_override_list() {
        let mut list = list(0, 0);
        list.set_bone_overrides(Some(BoneOverrideList::new(2)));
        assert!(list.bone_overrides().is_some());
        list.free();
    }
}
