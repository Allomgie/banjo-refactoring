//! The bone pose: one rotation, scale and translation for each bone of a
//! skeleton, and what the game does with it (reset to the identity, read and
//! write one bone, copy, blend two poses).
//!
//! Ported from `core2/1EB93C0.c` (18 functions, the "bone transform list" of
//! the original's comments; 15 of them are items of the port, `func_800DFCE8`,
//! the handle table's lookup, has no counterpart) and `func_801040D0` of
//! `core2/1EDD9C0.c`, which resets a static pose buffer. `func_800E0018` and
//! `func_800E0040`, which fix the pose's self pointer after the heap moved it,
//! are not ported (see the equivalence decisions).
//!
//! | Original | Rust |
//! |---|---|
//! | `func_800DFAD0` | [`BonePose::reset_to_identity`] |
//! | `func_800DFB40` | [`BonePose::copy_rotation`] |
//! | `func_800DFB7C` | [`BonePose::copy_bone`] |
//! | `func_800DFBE0` | [`BonePose::copy_scale`] |
//! | `func_800DFC20` | [`BonePose::copy_translation`] |
//! | `func_800DFC60`, `func_800DFCC0` | [`BonePose::free`] |
//! | `func_800DFC80`, `func_800DFD10`, `func_801040D0` | [`BonePose::identity`] |
//! | `func_800DFD64` | [`BonePose::blend`] |
//! | `func_800DFEA8` | [`BonePose::copy_from`] |
//! | `func_800DFF2C` | [`BonePose::set_rotation`] |
//! | `func_800DFF64` | [`BonePose::set_scale`] |
//! | `func_800DFFA0` | [`BonePose::set_translation`] |
//! | `func_800DFFDC` | [`BonePose::set_rotation_from_euler`] |
//!
//! # The data
//!
//! The original's pose is a block `{ bones: *mut Bone, count: s32, Bone[count] }`
//! with 40 bytes per bone: the rotation quaternion at `+0x00`, the scale at
//! `+0x10` and the translation at `+0x1C` (the catalogue entry `BonePose`).
//! The pointer at the start points to the bones that follow the header; only
//! the bones themselves are state. [`BonePose`] owns a `Vec<PoseBone>`
//! and its length is the original's count. The original allocates
//! [`POSE_BONE_COUNT`] (109) bones, as many as a skeleton may have.
//!
//! # Equivalence decisions
//!
//! - **Heap and handle table collapse.** `func_800DFC80` allocates a pose on
//!   the heap, `func_800DFD10` through core1's handle table (the table lets
//!   the defragmenting heap move the block and fix up its owner); both build
//!   the same identity pose and are [`BonePose::identity`]. `func_800DFC60`
//!   frees a pose from the heap and `func_800DFCC0` from the handle table:
//!   [`BonePose::free`], which consumes the pose. `func_800DFCE8` (handle to
//!   pointer) has no counterpart: the owner holds the pose. The handle
//!   variants are verified in the adapter, which makes the handle table's
//!   calls (stubs of `func_8001B668`, `func_8001B754` and `func_8001B798`)
//!   and compares the data effect with the heap variant's.
//! - **The self pointer vanishes.** The header's pointer to the bones is
//!   `&pose[2]` in every pose the game makes (`func_800DFC80`,
//!   `func_800DFD10`, `func_801040D0`); `func_800E0018` and `func_800E0040`
//!   write it again after a defragmentation moved the block. A `Vec` does not
//!   move behind a reference, so neither function has a counterpart.
//! - **The count is the length.** Every loop of the original runs over the
//!   count of one pose and indexes the others without a check. The port runs
//!   over [`BonePose::len`] and panics where the original would read or write
//!   past the bones of another pose (category A of the report): `blend` over
//!   the destination's length (the sources are read at the same indices),
//!   `copy_from` over the source's. A count of zero or less runs no
//!   iteration in the original (the comparison is on the pointer and the end
//!   address), which an empty pose does too.
//! - **Indices are checked.** The getters and setters of one bone add
//!   `index * 40` to the bones pointer without a bound; the port indexes the
//!   `Vec` and panics outside it. The game's callers pass bone ids that the
//!   skeleton owns.
//! - **The static buffer.** `func_801040D0` writes the header of the static
//!   pose `D_80135AB0` (the bones at `D_80135AB8`), resets its 109 bones and
//!   returns its address. The users of that address (the overlays
//!   `clockworkmouse`, `evilmumbo`, `robot`, `spotlight`, `fireball`,
//!   `dialog` and `digger/boss`) own the pose as a field in the port, and the
//!   function is [`BonePose::identity`].
//! - **The blend** keeps the order of the original: the rotation is copied
//!   from the first pose when the two are equal and interpolated along the
//!   shortest path otherwise, then the six floats of scale and translation
//!   are interpolated as `a + (b - a) * t`, in memory order.
//! - **The Euler conversion of `func_800DFFDC`.** The C's local for the
//!   quaternion is three floats and a pad word; `func_800D93A0` writes four.
//!   The port uses a [`Quat`] (category D).

use bt_core::math::quaternion::{self, Quat};
use bt_core::math::vec3::{self, Vec3};

/// The number of bones of the poses the game allocates (`0x6D`).
pub const POSE_BONE_COUNT: usize = 0x6D;

/// The transform of one bone: 40 bytes in the original.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PoseBone {
    /// The rotation (`+0x00`).
    pub rotation: Quat,
    /// The scale (`+0x10`).
    pub scale: Vec3,
    /// The translation (`+0x1C`).
    pub translation: Vec3,
}

impl PoseBone {
    /// The identity: rotation (0, 0, 0, 1), scale 1, translation 0.
    pub const IDENTITY: PoseBone = PoseBone {
        rotation: Quat::IDENTITY,
        scale: Vec3::new(1.0, 1.0, 1.0),
        translation: Vec3::ZERO,
    };
}

/// A bone pose: the transforms of the bones of a skeleton.
#[derive(Debug, Clone, PartialEq)]
pub struct BonePose {
    bones: Vec<PoseBone>,
}

impl BonePose {
    /// A pose of the given bones, which the adapter of a test or the owner
    /// of a model builds from stored data.
    pub fn from_bones(bones: Vec<PoseBone>) -> BonePose {
        BonePose { bones }
    }

    /// The bones.
    pub fn bones(&self) -> &[PoseBone] {
        &self.bones
    }

    /// The bones, writable.
    pub fn bones_mut(&mut self) -> &mut [PoseBone] {
        &mut self.bones
    }

    /// The number of bones (the original's count).
    pub fn len(&self) -> usize {
        self.bones.len()
    }

    /// Whether the pose has no bones.
    pub fn is_empty(&self) -> bool {
        self.bones.is_empty()
    }

    /// A pose of [`POSE_BONE_COUNT`] bones, every bone the identity. The heap
    /// variant (`func_800DFC80`), the handle variant (`func_800DFD10`) and
    /// the reset of the static buffer (`func_801040D0`; the buffer is a field
    /// of its owner in the port) all make this pose.
    #[doc(alias = "func_800DFC80")]
    #[doc(alias = "func_800DFD10")]
    #[doc(alias = "func_801040D0")]
    pub fn identity() -> BonePose {
        let mut pose = BonePose {
            bones: vec![PoseBone::IDENTITY; POSE_BONE_COUNT],
        };
        pose.reset_to_identity();
        pose
    }

    /// Frees the pose: from the heap (`func_800DFC60`) or from the handle
    /// table (`func_800DFCC0`).
    #[doc(alias = "func_800DFC60")]
    #[doc(alias = "func_800DFCC0")]
    pub fn free(self) {}

    /// Resets every bone to the identity: rotation (0, 0, 0, 1), scale
    /// (1, 1, 1), translation (0, 0, 0).
    #[doc(alias = "func_800DFAD0")]
    pub fn reset_to_identity(&mut self) {
        for bone in &mut self.bones {
            bone.rotation.x = 0.0;
            bone.rotation.y = 0.0;
            bone.rotation.z = 0.0;
            bone.rotation.w = 1.0;
            bone.scale.x = 1.0;
            bone.scale.y = 1.0;
            bone.scale.z = 1.0;
            bone.translation.x = 0.0;
            bone.translation.y = 0.0;
            bone.translation.z = 0.0;
        }
    }

    /// Copies the rotation of a bone to `out`.
    ///
    /// # Panics
    ///
    /// If `index` is not a bone of the pose.
    #[doc(alias = "func_800DFB40")]
    pub fn copy_rotation(&self, index: usize, out: &mut Quat) {
        quaternion::copy(out, &self.bones[index].rotation);
    }

    /// Copies the rotation, the scale and the translation of a bone to the
    /// three outputs, in that order.
    ///
    /// # Panics
    ///
    /// If `index` is not a bone of the pose.
    #[doc(alias = "func_800DFB7C")]
    pub fn copy_bone(
        &self,
        index: usize,
        rotation_out: &mut Quat,
        scale_out: &mut Vec3,
        translation_out: &mut Vec3,
    ) {
        let bone = &self.bones[index];
        quaternion::copy(rotation_out, &bone.rotation);
        vec3::copy(scale_out, &bone.scale);
        vec3::copy(translation_out, &bone.translation);
    }

    /// Copies the scale of a bone to `out`.
    ///
    /// # Panics
    ///
    /// If `index` is not a bone of the pose.
    #[doc(alias = "func_800DFBE0")]
    pub fn copy_scale(&self, index: usize, out: &mut Vec3) {
        vec3::copy(out, &self.bones[index].scale);
    }

    /// Copies the translation of a bone to `out`.
    ///
    /// # Panics
    ///
    /// If `index` is not a bone of the pose.
    #[doc(alias = "func_800DFC20")]
    pub fn copy_translation(&self, index: usize, out: &mut Vec3) {
        vec3::copy(out, &self.bones[index].translation);
    }

    /// Blends two poses into this one: the rotation is interpolated along the
    /// shortest path (or copied from `a` when the two rotations are equal),
    /// the scale and the translation linearly, `a + (b - a) * blend`. `blend`
    /// 0 gives `a` and 1 gives `b`.
    ///
    /// The loop runs over this pose's bones; `a` and `b` are read at the same
    /// indices.
    ///
    /// # Panics
    ///
    /// If `a` or `b` has fewer bones than this pose, or as
    /// [`quaternion::slerp_shortest`] does.
    #[doc(alias = "func_800DFD64")]
    pub fn blend(&mut self, a: &BonePose, b: &BonePose, blend: f32) {
        for (index, dst) in self.bones.iter_mut().enumerate() {
            let bone_a = &a.bones[index];
            let bone_b = &b.bones[index];
            if quaternion::equal(&bone_a.rotation, &bone_b.rotation) {
                quaternion::copy(&mut dst.rotation, &bone_a.rotation);
            } else {
                quaternion::slerp_shortest(
                    &mut dst.rotation,
                    &bone_a.rotation,
                    &bone_b.rotation,
                    blend,
                );
            }
            dst.scale.x = bone_a.scale.x + (bone_b.scale.x - bone_a.scale.x) * blend;
            dst.scale.y = bone_a.scale.y + (bone_b.scale.y - bone_a.scale.y) * blend;
            dst.scale.z = bone_a.scale.z + (bone_b.scale.z - bone_a.scale.z) * blend;
            dst.translation.x =
                bone_a.translation.x + (bone_b.translation.x - bone_a.translation.x) * blend;
            dst.translation.y =
                bone_a.translation.y + (bone_b.translation.y - bone_a.translation.y) * blend;
            dst.translation.z =
                bone_a.translation.z + (bone_b.translation.z - bone_a.translation.z) * blend;
        }
    }

    /// Copies all bones of `src` into this pose, bone by bone: rotation,
    /// scale and translation. This pose is the original's `*dst`.
    ///
    /// No caller in the game (decomp `dd255b2`).
    ///
    /// # Panics
    ///
    /// If this pose has fewer bones than `src`.
    #[doc(alias = "func_800DFEA8")]
    pub fn copy_from(&mut self, src: &BonePose) {
        for (index, src_bone) in src.bones.iter().enumerate() {
            let dst = &mut self.bones[index];
            quaternion::copy(&mut dst.rotation, &src_bone.rotation);
            vec3::copy(&mut dst.scale, &src_bone.scale);
            vec3::copy(&mut dst.translation, &src_bone.translation);
        }
    }

    /// Sets the rotation of a bone.
    ///
    /// # Panics
    ///
    /// If `index` is not a bone of the pose.
    #[doc(alias = "func_800DFF2C")]
    pub fn set_rotation(&mut self, index: usize, rotation: &Quat) {
        quaternion::copy(&mut self.bones[index].rotation, rotation);
    }

    /// Sets the scale of a bone.
    ///
    /// # Panics
    ///
    /// If `index` is not a bone of the pose.
    #[doc(alias = "func_800DFF64")]
    pub fn set_scale(&mut self, index: usize, scale: &Vec3) {
        vec3::copy(&mut self.bones[index].scale, scale);
    }

    /// Sets the translation of a bone.
    ///
    /// # Panics
    ///
    /// If `index` is not a bone of the pose.
    #[doc(alias = "func_800DFFA0")]
    pub fn set_translation(&mut self, index: usize, translation: &Vec3) {
        vec3::copy(&mut self.bones[index].translation, translation);
    }

    /// Sets the rotation of a bone from Euler angles in degrees, converted by
    /// [`quaternion::from_euler_degrees_yxz`].
    ///
    /// # Panics
    ///
    /// If `index` is not a bone of the pose, or as the conversion does.
    #[doc(alias = "func_800DFFDC")]
    pub fn set_rotation_from_euler(&mut self, index: usize, angles: &Vec3) {
        let mut rotation = Quat::IDENTITY;
        quaternion::from_euler_degrees_yxz(&mut rotation, angles);
        self.set_rotation(index, &rotation);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bone(seed: f32) -> PoseBone {
        PoseBone {
            rotation: Quat::new(0.0, 0.0, 0.0, 1.0),
            scale: Vec3::new(seed, seed + 1.0, seed + 2.0),
            translation: Vec3::new(10.0 * seed, 20.0 * seed, 30.0 * seed),
        }
    }

    #[test]
    fn the_identity_pose_has_109_identity_bones() {
        let pose = BonePose::identity();
        assert_eq!(pose.len(), POSE_BONE_COUNT);
        assert!(pose.bones().iter().all(|b| *b == PoseBone::IDENTITY));
    }

    #[test]
    fn reset_overwrites_every_bone() {
        let mut pose = BonePose::from_bones(vec![bone(2.0), bone(3.0)]);
        pose.reset_to_identity();
        assert_eq!(pose.bones(), [PoseBone::IDENTITY; 2]);
    }

    #[test]
    fn a_bone_is_copied_out_and_set() {
        let mut pose = BonePose::from_bones(vec![bone(1.0), bone(2.0)]);
        let (mut rotation, mut scale, mut translation) = (Quat::IDENTITY, Vec3::ZERO, Vec3::ZERO);
        pose.copy_bone(1, &mut rotation, &mut scale, &mut translation);
        assert_eq!(scale, Vec3::new(2.0, 3.0, 4.0));
        assert_eq!(translation, Vec3::new(20.0, 40.0, 60.0));
        pose.set_scale(0, &scale);
        pose.set_translation(0, &translation);
        pose.set_rotation(0, &Quat::new(1.0, 0.0, 0.0, 0.0));
        assert_eq!(pose.bones()[0].scale, scale);
        assert_eq!(pose.bones()[0].translation, translation);
        assert_eq!(pose.bones()[0].rotation, Quat::new(1.0, 0.0, 0.0, 0.0));
    }

    #[test]
    fn blending_equal_rotations_copies_the_first() {
        let a = BonePose::from_bones(vec![bone(1.0)]);
        let b = BonePose::from_bones(vec![bone(3.0)]);
        let mut dst = BonePose::from_bones(vec![PoseBone::IDENTITY]);
        dst.blend(&a, &b, 0.5);
        assert_eq!(dst.bones()[0].rotation, Quat::IDENTITY);
        assert_eq!(dst.bones()[0].scale, Vec3::new(2.0, 3.0, 4.0));
        assert_eq!(dst.bones()[0].translation, Vec3::new(20.0, 40.0, 60.0));
    }

    #[test]
    fn copy_from_copies_the_sources_bones() {
        let src = BonePose::from_bones(vec![bone(1.0), bone(2.0)]);
        let mut dst = BonePose::identity();
        dst.copy_from(&src);
        assert_eq!(&dst.bones()[..2], src.bones());
        assert_eq!(dst.bones()[2], PoseBone::IDENTITY);
    }

    #[test]
    #[should_panic]
    fn a_bone_outside_the_pose_panics() {
        let pose = BonePose::from_bones(vec![bone(1.0)]);
        let mut out = Vec3::ZERO;
        pose.copy_scale(1, &mut out);
    }
}
