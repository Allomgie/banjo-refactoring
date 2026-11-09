//! The skeleton section of a model.
//!
//! Ported from `overlays/db/skeleton.c` (the overlay `dbskeleton`, 5
//! functions). Used by the skeleton-explode effect, the baddie skeleton
//! helper, the root-motion subsystem and several bosses and minigames.
//!
//! # What the original does
//!
//! The section starts with a float (the skeleton's scale), then a halfword
//! at `+4` that counts the joints, a halfword nobody reads, and the joints
//! from `+8`, 16 bytes each: a position of three floats, a bone id and the
//! bone id of the parent. The functions return the count, the scale, the
//! position of the joint with a given bone id (zeroing the output and
//! returning 0 when there is none), whether a bone id exists, and the bone id
//! of the n-th joint.
//!
//! # Shape of the port
//!
//! [`Skeleton`] is parsed from the section's bytes. The position lookup
//! returns an `Option` instead of an output array and a flag; the oracle's
//! adapter writes the zeros the original writes.
//!
//! # Equivalence decisions
//!
//! * **The count is signed.** Both loops of the original stop at a pointer
//!   that is the start plus the signed count times 16, so a negative count
//!   runs no iteration. [`Skeleton::parse`] keeps the count as read and gives
//!   an empty joint list for it.
//! * **A joint is read once.** `dbskeleton_entrypoint_2` and `_3` read the
//!   same fields through two struct views (`DbSkeleton`, `SkHdr`); they are
//!   [`Skeleton::joint_position`] and [`Skeleton::has_bone`] on the one type.
//! * **Vector copy and clear.** The original copies a position with
//!   `func_800EE7F8` and clears the output with `func_800EFD24`; the port
//!   returns the position (`bt_core::math::vec3::copy` and `clear` are the
//!   same operations on an output vector).
//! * **No bounds check on the joint index.** `dbskeleton_entrypoint_4` reads
//!   at the index without a test, so a bad index reads whatever follows; the
//!   port panics on an index outside the list (callers pass indices below the
//!   count; category A of the findings report).
//!
//! # Findings
//!
//! See `reports/porting/bt_assets/model.md`.

use super::{ModelError, be_f32, be_i16};

/// One joint of a skeleton: 16 bytes.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Joint {
    /// The joint's position.
    pub position: [f32; 3],
    /// The id of the bone this joint belongs to.
    pub bone_id: i16,
    /// The bone id of the parent joint.
    pub parent: i16,
}

/// A model's skeleton section.
#[derive(Debug, Clone, PartialEq)]
pub struct Skeleton {
    scale: f32,
    joint_count: i16,
    joints: Vec<Joint>,
}

impl Skeleton {
    /// The size of a joint in the file.
    const JOINT_SIZE: usize = 16;
    /// Where the joints start.
    const JOINTS_OFFSET: usize = 8;

    /// Reads a skeleton from the bytes that start at the section. The bytes
    /// may continue past it.
    ///
    /// # Errors
    ///
    /// If the bytes end before the header or the joints do.
    pub fn parse(bytes: &[u8]) -> Result<Skeleton, ModelError> {
        if bytes.len() < Self::JOINTS_OFFSET {
            return Err(ModelError::TooShort {
                needed: Self::JOINTS_OFFSET,
                available: bytes.len(),
            });
        }
        let joint_count = be_i16(bytes, 4);
        let count = usize::try_from(joint_count).unwrap_or(0);
        let needed = Self::JOINTS_OFFSET + count * Self::JOINT_SIZE;
        if bytes.len() < needed {
            return Err(ModelError::TooShort {
                needed,
                available: bytes.len(),
            });
        }
        let joints = (0..count)
            .map(|i| {
                let at = Self::JOINTS_OFFSET + i * Self::JOINT_SIZE;
                Joint {
                    position: [
                        be_f32(bytes, at),
                        be_f32(bytes, at + 4),
                        be_f32(bytes, at + 8),
                    ],
                    bone_id: be_i16(bytes, at + 12),
                    parent: be_i16(bytes, at + 14),
                }
            })
            .collect();
        Ok(Skeleton {
            scale: be_f32(bytes, 0),
            joint_count,
            joints,
        })
    }

    /// The joints.
    pub fn joints(&self) -> &[Joint] {
        &self.joints
    }

    /// The number of bones: the halfword at `+4`, as read (`int`).
    #[doc(alias = "dbskeleton_entrypoint_0")]
    pub fn bone_count(&self) -> i32 {
        i32::from(self.joint_count)
    }

    /// The skeleton's scale: the float at the start of the section.
    #[doc(alias = "dbskeleton_entrypoint_1")]
    pub fn scale(&self) -> f32 {
        self.scale
    }

    /// The position of the first joint whose bone id is `bone_id`, or `None`
    /// (the original zeroes the output vector and returns 0).
    #[doc(alias = "dbskeleton_entrypoint_2")]
    pub fn joint_position(&self, bone_id: i32) -> Option<[f32; 3]> {
        self.joints
            .iter()
            .find(|joint| i32::from(joint.bone_id) == bone_id)
            .map(|joint| joint.position)
    }

    /// Whether some joint has the bone id `bone_id`.
    ///
    /// No caller in the game (decomp `dd255b2`).
    #[doc(alias = "dbskeleton_entrypoint_3")]
    pub fn has_bone(&self, bone_id: i32) -> bool {
        self.joints
            .iter()
            .any(|joint| i32::from(joint.bone_id) == bone_id)
    }

    /// The bone id of the n-th joint. The decompilation comments call this
    /// the parent index; the offset it reads (`+8 + 16 n + 12`) is the joint's
    /// own bone id, and the callers use it as one (category D of the findings
    /// report).
    ///
    /// # Panics
    ///
    /// If `n` is not the index of a joint.
    #[doc(alias = "dbskeleton_entrypoint_4")]
    pub fn joint_bone_id(&self, n: i32) -> i16 {
        let index = usize::try_from(n).expect("a joint index is not negative");
        self.joints[index].bone_id
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn section(joints: &[(f32, i16, i16)]) -> Vec<u8> {
        let mut bytes = Vec::new();
        bytes.extend_from_slice(&2.5f32.to_be_bytes());
        bytes.extend_from_slice(&(joints.len() as i16).to_be_bytes());
        bytes.extend_from_slice(&[0, 0]);
        for &(x, id, parent) in joints {
            for v in [x, x + 1.0, x + 2.0] {
                bytes.extend_from_slice(&v.to_be_bytes());
            }
            bytes.extend_from_slice(&id.to_be_bytes());
            bytes.extend_from_slice(&parent.to_be_bytes());
        }
        bytes
    }

    #[test]
    fn looks_up_joints() {
        let skeleton =
            Skeleton::parse(&section(&[(0.0, 5, -1), (10.0, 7, 5), (20.0, 7, 5)])).unwrap();
        assert_eq!(skeleton.bone_count(), 3);
        assert_eq!(skeleton.scale(), 2.5);
        assert_eq!(skeleton.joint_position(7), Some([10.0, 11.0, 12.0]));
        assert_eq!(skeleton.joint_position(8), None);
        assert!(skeleton.has_bone(5));
        assert!(!skeleton.has_bone(6));
        assert_eq!(skeleton.joint_bone_id(2), 7);
        assert_eq!(skeleton.joints()[1].parent, 5);
    }

    #[test]
    fn negative_count_has_no_joints() {
        let mut bytes = section(&[]);
        bytes[4..6].copy_from_slice(&(-3i16).to_be_bytes());
        let skeleton = Skeleton::parse(&bytes).unwrap();
        assert_eq!(skeleton.bone_count(), -3);
        assert_eq!(skeleton.joint_position(0), None);
    }

    #[test]
    fn short_section_is_refused() {
        let mut bytes = section(&[(0.0, 1, 0)]);
        bytes.pop();
        assert!(Skeleton::parse(&bytes).is_err());
    }
}
