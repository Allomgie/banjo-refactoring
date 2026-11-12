//! The evaluation of a skeleton at a pose: the matrix of every bone.
//!
//! Ported from the hand-written assembly unit `core2/1E88110` (no C source;
//! decomp `dd255b2`): its seven functions.
//!
//! | Original | Rust |
//! |---|---|
//! | `func_800AE820` | [`evaluate_bone_matrices`] (the trait [`BoneMatrixEvaluator`] is implemented by [`BoneEvaluation`]) |
//! | `func_800AE8A8` | the first pass of it, `accumulate_rotations_and_scales` |
//! | `func_800AEAA0` | the second pass, `build_rotation_matrices` |
//! | `func_800AEBA8` | the third pass, `place_bones` |
//! | `func_800AEDA0`, `func_800AF04C`, `func_800AF2F0` | the hooks of the passes that apply a bone override list: `override_rotation`, `override_scale`, `override_translation` |
//!
//! Nothing is deferred.
//!
//! # What the original does
//!
//! `func_800AE820(pose, skeleton, matrices, overrides)` writes one 4x4 float
//! matrix per joint of the skeleton into `matrices`, from the pose's
//! rotation, scale and translation of the joint's bone and from the joint's
//! rest position. It sets the FR bit of the status register, runs three
//! passes over the joints, and clears the bit. The passes share their
//! registers and the output block.
//!
//! 1. **Rotations and scales** (`func_800AE8A8`). For each joint in order:
//!    the bone's quaternion (after the rotation override) is multiplied onto
//!    the parent's accumulated quaternion (the identity for a joint without
//!    parent, parent -1), unless it is the quaternion the original's
//!    identity test lets through (see below); the bone's scale (after the
//!    scale override) is multiplied onto the parent's accumulated scale.
//!    The joint's matrix block holds the results: the quaternion in
//!    elements 0 to 3, the scale in 4 to 6, and the address of the bone's
//!    translation in element 12.
//! 2. **Matrices** (`func_800AEAA0`). Each block's quaternion and scale
//!    become the rotation matrix: element 0 to 2, 4 to 6 and 8 to 10 are the
//!    rotation's rows times the scale; 3, 7 and 11 are 0 and 15 is 1.
//! 3. **Translations** (`func_800AEBA8`). For each joint: the bone's
//!    translation (after the translation override), times the skeleton's
//!    scale, plus the joint's rest position, is transformed by the parent's
//!    rotation rows and added to the parent's translation; the joint's own
//!    rotation applied to the rest position is subtracted. The result goes
//!    to elements 12 to 14.
//!
//! The *hooks* run only if the override list is given, has an entry of the
//! kind (its header flag) and has the bone in its set of bones (bit
//! `bone & 31` of word `bone >> 5` of the list's four words). They save every
//! register, pass the bone's value to the C override function
//! ([`BoneOverrideList::apply_rotations`], `apply_scales`,
//! `apply_translations`), and reload the value.
//!
//! # Equivalence decisions
//!
//! - **The parent's registers.** A joint whose parent is the joint just
//!   done uses the registers of that joint; any other parent is loaded from
//!   its matrix block. The registers hold exactly what was stored for the
//!   joint (the same bits), so the two paths give the same values, and the
//!   port always reads the parent's block. The one exception is the first
//!   joint: the original takes its registers for the parent 0 uninitialised.
//!   The port requires the parent to be -1 or the index of an earlier
//!   joint (category A of the report, latent: none of the 445 skeletons of
//!   the models of the ROM has another, and none is without joints; the
//!   oracle test `render_hasm_assets` counts).
//! - **The address in element 12.** The first pass stores the address of
//!   the bone's translation in element 12 for the third pass to read. The
//!   port reads the pose's translation for the joint's bone in the third
//!   pass; element 12 is written by that pass in any case. A parent that
//!   comes later than its child, whose element 12 the original would read as
//!   an address, is excluded by the rule above.
//! - **The identity test of the rotation never fires.** The first pass
//!   skips the multiplication when `(0xFF800000 + w) | z | y | x`, as
//!   unsigned 32-bit words, is zero, apparently meant to find the quaternion
//!   (0, 0, 0, 1.0). That is the case only for x, y and z all zero bits and w
//!   the bit pattern `0x00800000` (the smallest normal float); for 1.0
//!   (`0x3F800000`) the test would need the constant `0xC0800000`. The port
//!   keeps the test as written (category G, DEVIATIONS §1, latent: the
//!   multiplication by the identity gives the parent's quaternion anyway, so
//!   the bug costs only time; the skip would give the parent's quaternion
//!   instead of a product with a tiny w for the one quaternion that passes
//!   it, which a pose does not hold).
//! - **The bone set has room for 128 bones.** The hooks index the four words
//!   of the set by `bone >> 5` without a bound; the port panics for a bone of
//!   128 or more (as [`BONE_SET_CAPACITY`] says for the overrides' `add`).
//!   The game's skeletons have at most 109 bones.
//! - **Overrides are a value.** The original gets the list's address (0 for
//!   none) and in the third pass clears its own copy of that address if the
//!   list has no translation entries, to skip the hook. The port gets an
//!   `Option` and tests the header flag of each kind where the hook would run.
//! - **Saved registers.** The hooks save the general and float registers
//!   and the status register's FR bit around the call into C; they hold the
//!   bone's value in a scratch block (`D_8011A5A0`) and the registers in
//!   another (`D_8011A4A0`). None of it is observable: the scratch blocks
//!   are written before they are read in each call.
//! - **A skeleton without joints.** All three passes test their loop count
//!   at the end, so a count of 0 would run on without end; the port panics
//!   (category A). A model always has at least one bone.
//! - **Float order** is that of the assembly, term by term; products are
//!   written with the same grouping. A stop in a hook (the Euler conversion of
//!   a rotation override) leaves the matrices as far as the port got; the
//!   oracle keeps the override angles in range.

use bt_assets::model::skeleton::Skeleton;
use bt_core::math::matrix::Mat4;
use bt_core::math::quaternion::Quat;
use bt_core::math::vec3::Vec3;

use super::bone_matrices::BoneMatrixEvaluator;
use super::bone_overrides::{BONE_SET_CAPACITY, BoneOverrideList, OverrideKind};
use super::bone_pose::BonePose;

/// What the original's test for the identity rotation adds to the `w` bits
/// before it ors the words (`0xFF800000`).
const IDENTITY_TEST_OFFSET: u32 = 0xFF80_0000;

/// A matrix's rows 0 and 1 (the elements 0 to 6) as the quaternion and the
/// scale the first pass stored there.
fn accumulated(matrix: &Mat4) -> (Quat, Vec3) {
    let rows = &matrix.rows;
    (
        Quat::new(rows[0][0], rows[0][1], rows[0][2], rows[0][3]),
        Vec3::new(rows[1][0], rows[1][1], rows[1][2]),
    )
}

/// The override list and the bone as the list names it, if the hook of the
/// list runs for this bone: the header has an entry of the kind and the
/// bone's bit is in the set.
///
/// # Panics
///
/// If the list has an entry of the kind and the bone is outside its set of
/// bones.
fn overridden(
    list: Option<&BoneOverrideList>,
    kind: OverrideKind,
    bone: usize,
) -> Option<(&BoneOverrideList, u8)> {
    let list = list?;
    if !list.has(kind) {
        return None;
    }
    assert!(
        bone < BONE_SET_CAPACITY,
        "bone {bone} is outside the list's set of bones"
    );
    let in_set = list.bone_set()[bone >> 5] & (1 << (bone & 31)) != 0;
    in_set.then(|| {
        (
            list,
            u8::try_from(bone).expect("a bone of the set fits a byte"),
        )
    })
}

/// The bone id of a joint as an index of the pose.
///
/// # Panics
///
/// For a negative id.
fn bone_index(bone_id: i16) -> usize {
    usize::try_from(bone_id).expect("a bone id is not negative")
}

/// The parent's matrix block of a joint, or `None` for the root (parent -1).
///
/// # Panics
///
/// If the parent is not -1 or an earlier joint (see the module
/// documentation).
fn parent_of(parent: i16, joint: usize) -> Option<usize> {
    if parent == -1 {
        return None;
    }
    let parent = usize::try_from(parent).expect("a parent is -1 or a joint index");
    assert!(
        parent < joint,
        "joint {joint} has the parent {parent}, which is not an earlier joint"
    );
    Some(parent)
}

/// The first pass (`func_800AE8A8`): the accumulated quaternion and scale of
/// every joint, stored in its matrix block.
fn accumulate_rotations_and_scales(
    pose: &BonePose,
    skeleton: &Skeleton,
    matrices: &mut [Mat4],
    overrides: Option<&BoneOverrideList>,
) {
    for (index, joint) in skeleton.joints().iter().enumerate() {
        let (parent_rotation, parent_scale) = match parent_of(joint.parent, index) {
            None => (Quat::IDENTITY, Vec3::new(1.0, 1.0, 1.0)),
            Some(parent) => accumulated(&matrices[parent]),
        };
        let bone_id = bone_index(joint.bone_id);
        let bone = &pose.bones()[bone_id];

        let mut rotation = bone.rotation;
        if let Some((list, bone)) = overridden(overrides, OverrideKind::Rotation, bone_id) {
            list.apply_rotations(bone, &mut rotation);
        }
        let (p, q) = (parent_rotation, rotation);
        let identity_test = IDENTITY_TEST_OFFSET.wrapping_add(q.w.to_bits())
            | q.z.to_bits()
            | q.y.to_bits()
            | q.x.to_bits();
        let accumulated_rotation = if identity_test == 0 {
            p
        } else {
            Quat::new(
                ((p.x * q.w + p.y * q.z) - p.z * q.y) + p.w * q.x,
                ((p.y * q.w - p.x * q.z) + p.z * q.x) + p.w * q.y,
                ((p.x * q.y - p.y * q.x) + p.z * q.w) + p.w * q.z,
                p.w * q.w - ((p.x * q.x + p.y * q.y) + p.z * q.z),
            )
        };

        let mut scale = bone.scale;
        if let Some((list, bone)) = overridden(overrides, OverrideKind::Scale, bone_id) {
            list.apply_scales(bone, &mut scale);
        }

        let block = &mut matrices[index].rows;
        block[0][0] = accumulated_rotation.x;
        block[0][1] = accumulated_rotation.y;
        block[0][2] = accumulated_rotation.z;
        block[0][3] = accumulated_rotation.w;
        block[1][0] = parent_scale.x * scale.x;
        block[1][1] = parent_scale.y * scale.y;
        block[1][2] = parent_scale.z * scale.z;
    }
}

/// The second pass (`func_800AEAA0`): the rotation matrices from the stored
/// quaternions and scales.
fn build_rotation_matrices(matrices: &mut [Mat4]) {
    for matrix in matrices {
        let (rotation, scale) = accumulated(matrix);
        let (x, y, z, w) = (rotation.x, rotation.y, rotation.z, rotation.w);
        let (x2, y2, z2) = (x + x, y + y, z + z);
        let xx = x * x2;
        let xy = x * y2;
        let xz = x * z2;
        let yy = y * y2;
        let yz = y * z2;
        let zz = z * z2;
        let wx = w * x2;
        let wy = w * y2;
        let wz = w * z2;
        let rows = &mut matrix.rows;
        rows[0][3] = 0.0;
        rows[1][3] = 0.0;
        rows[2][3] = 0.0;
        rows[3][3] = 1.0;
        rows[0][0] = ((1.0 - yy) - zz) * scale.x;
        rows[0][1] = (xy + wz) * scale.x;
        rows[0][2] = (xz - wy) * scale.x;
        rows[1][0] = (xy - wz) * scale.y;
        rows[1][1] = ((1.0 - xx) - zz) * scale.y;
        rows[1][2] = (yz + wx) * scale.y;
        rows[2][0] = (xz + wy) * scale.z;
        rows[2][1] = (yz - wx) * scale.z;
        rows[2][2] = ((1.0 - xx) - yy) * scale.z;
    }
}

/// The third pass (`func_800AEBA8`): the translation of every joint's
/// matrix.
fn place_bones(
    pose: &BonePose,
    skeleton: &Skeleton,
    matrices: &mut [Mat4],
    overrides: Option<&BoneOverrideList>,
) {
    let skeleton_scale = skeleton.scale();
    for (index, joint) in skeleton.joints().iter().enumerate() {
        // The parent's rotation rows and translation: the identity for the
        // root.
        let (parent_rows, parent_translation) = match parent_of(joint.parent, index) {
            None => (
                [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
                [0.0f32; 3],
            ),
            Some(parent) => {
                let m = &matrices[parent].rows;
                (
                    [
                        [m[0][0], m[0][1], m[0][2]],
                        [m[1][0], m[1][1], m[1][2]],
                        [m[2][0], m[2][1], m[2][2]],
                    ],
                    [m[3][0], m[3][1], m[3][2]],
                )
            }
        };
        let bone_id = bone_index(joint.bone_id);
        let mut translation = pose.bones()[bone_id].translation;
        if let Some((list, bone)) = overridden(overrides, OverrideKind::Translation, bone_id) {
            list.apply_translations(bone, &mut translation);
        }
        let [jx, jy, jz] = joint.position;
        // The joint's offset from its parent's origin.
        let ox = translation.x * skeleton_scale + jx;
        let oy = translation.y * skeleton_scale + jy;
        let oz = translation.z * skeleton_scale + jz;

        let pivot = [
            ((parent_translation[0] + parent_rows[0][0] * ox) + parent_rows[1][0] * oy)
                + parent_rows[2][0] * oz,
            ((parent_translation[1] + parent_rows[0][1] * ox) + parent_rows[1][1] * oy)
                + parent_rows[2][1] * oz,
            ((parent_translation[2] + parent_rows[0][2] * ox) + parent_rows[1][2] * oy)
                + parent_rows[2][2] * oz,
        ];
        let m = &mut matrices[index].rows;
        m[3][0] = ((pivot[0] - m[0][0] * jx) - m[1][0] * jy) - m[2][0] * jz;
        m[3][1] = ((pivot[1] - m[0][1] * jx) - m[1][1] * jy) - m[2][1] * jz;
        m[3][2] = ((pivot[2] - m[0][2] * jx) - m[1][2] * jy) - m[2][2] * jz;
    }
}

/// The matrix of every joint of a skeleton at a pose (`func_800AE820`).
///
/// `matrices` receives one matrix per joint of the skeleton (the first
/// `joints` entries; the rest is not touched). `overrides` is the bone
/// override list of the model, if it has one.
///
/// # Panics
///
/// If the skeleton has no joints, a joint's parent is not -1 or an earlier
/// joint, a joint's bone is not a bone of the pose, `matrices` has fewer
/// matrices than the skeleton has joints, or a hook meets a bone of 128 or
/// more (all category A); and where a hook stops (see
/// [`BoneOverrideList::apply_rotations`]).
#[doc(alias = "func_800AE820")]
#[doc(alias = "func_800AE8A8")]
#[doc(alias = "func_800AEAA0")]
#[doc(alias = "func_800AEBA8")]
#[doc(alias = "func_800AEDA0")]
#[doc(alias = "func_800AF04C")]
#[doc(alias = "func_800AF2F0")]
pub fn evaluate_bone_matrices(
    pose: &BonePose,
    skeleton: &Skeleton,
    matrices: &mut [Mat4],
    overrides: Option<&BoneOverrideList>,
) {
    let count = skeleton.joints().len();
    assert!(
        count > 0,
        "a skeleton without joints: the original's loops would not end"
    );
    let matrices = &mut matrices[..count];
    accumulate_rotations_and_scales(pose, skeleton, matrices, overrides);
    build_rotation_matrices(matrices);
    place_bones(pose, skeleton, matrices, overrides);
}

/// The bone matrix evaluator of the renderer: [`evaluate_bone_matrices`].
#[derive(Debug, Clone, Copy, Default)]
pub struct BoneEvaluation;

impl BoneMatrixEvaluator for BoneEvaluation {
    fn evaluate_bone_matrices(
        &mut self,
        pose: &BonePose,
        skeleton: &Skeleton,
        matrices: &mut [Mat4],
        overrides: Option<&BoneOverrideList>,
    ) {
        evaluate_bone_matrices(pose, skeleton, matrices, overrides);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A skeleton section from its scale and joints (position, bone, parent).
    fn skeleton(scale: f32, joints: &[([f32; 3], i16, i16)]) -> Skeleton {
        let mut bytes = Vec::new();
        bytes.extend(scale.to_be_bytes());
        bytes.extend((joints.len() as i16).to_be_bytes());
        bytes.extend([0, 0]);
        for (position, bone, parent) in joints {
            for value in position {
                bytes.extend(value.to_be_bytes());
            }
            bytes.extend(bone.to_be_bytes());
            bytes.extend(parent.to_be_bytes());
        }
        Skeleton::parse(&bytes).expect("a valid skeleton")
    }

    fn close(a: f32, b: f32) -> bool {
        (a - b).abs() < 1e-5
    }

    #[test]
    fn a_joint_at_rest_has_the_identity_and_no_translation() {
        let pose = BonePose::identity();
        let skeleton = skeleton(1.0, &[([1.0, 2.0, 3.0], 1, -1)]);
        let mut matrices = [Mat4::default(); 2];
        evaluate_bone_matrices(&pose, &skeleton, &mut matrices, None);
        let m = matrices[0].rows;
        assert_eq!(m[0], [1.0, 0.0, 0.0, 0.0]);
        assert_eq!(m[1], [0.0, 1.0, 0.0, 0.0]);
        assert_eq!(m[2], [0.0, 0.0, 1.0, 0.0]);
        assert_eq!(m[3], [0.0, 0.0, 0.0, 1.0]);
        // The second matrix is not touched.
        assert_eq!(matrices[1], Mat4::default());
    }

    #[test]
    fn a_rotated_joint_turns_about_its_position() {
        // A quarter turn about z: the joint at (1, 0, 0) moves its own point
        // to the position the translation row says.
        let half = std::f32::consts::FRAC_1_SQRT_2;
        let mut pose = BonePose::identity();
        pose.bones_mut()[1].rotation = Quat::new(0.0, 0.0, half, half);
        let skeleton = skeleton(1.0, &[([1.0, 0.0, 0.0], 1, -1)]);
        let mut matrices = [Mat4::default()];
        evaluate_bone_matrices(&pose, &skeleton, &mut matrices, None);
        let m = matrices[0].rows;
        assert!(close(m[0][1], 1.0) && close(m[1][0], -1.0) && close(m[2][2], 1.0));
        assert!(close(m[3][0], 1.0) && close(m[3][1], -1.0) && close(m[3][2], 0.0));
    }

    #[test]
    fn a_child_carries_its_parents_rotation_and_scale() {
        let half = std::f32::consts::FRAC_1_SQRT_2;
        let mut pose = BonePose::identity();
        pose.bones_mut()[1].rotation = Quat::new(0.0, 0.0, half, half);
        pose.bones_mut()[1].scale = Vec3::new(2.0, 2.0, 2.0);
        let skeleton = skeleton(1.0, &[([0.0; 3], 1, -1), ([0.0, 5.0, 0.0], 2, 0)]);
        let mut matrices = [Mat4::default(); 2];
        evaluate_bone_matrices(&pose, &skeleton, &mut matrices, None);
        // The child's bone is at rest: its matrix is the parent's.
        assert_eq!(matrices[1].rows[..3], matrices[0].rows[..3]);
        assert!(close(matrices[1].rows[0][1], 2.0));
    }

    #[test]
    #[should_panic(expected = "not an earlier joint")]
    fn a_parent_must_come_first() {
        let pose = BonePose::identity();
        let skeleton = skeleton(1.0, &[([0.0; 3], 1, 1), ([0.0; 3], 2, -1)]);
        evaluate_bone_matrices(&pose, &skeleton, &mut [Mat4::default(); 2], None);
    }

    #[test]
    #[should_panic(expected = "without joints")]
    fn a_skeleton_needs_a_joint() {
        let pose = BonePose::identity();
        let skeleton = skeleton(1.0, &[]);
        evaluate_bone_matrices(&pose, &skeleton, &mut [], None);
    }
}
