//! The bone override list: procedural rotations, scales and translations
//! that actors lay over the animated pose of their skeleton (a wobbling
//! scale, a leaning rotation), and the functions that apply them to one
//! bone.
//!
//! Ported from `core2/1EBA250.c`, 12 of its 15 functions as items of the
//! port. `func_800E0A28` (the handle table's lookup) has no counterpart, and
//! `func_800E0A98` and `func_800E0AC0` (the fix-up of the list's self pointer
//! after a defragmentation or a relocation of the handle table) are not
//! ported (see the equivalence decisions).
//!
//! | Original | Rust |
//! |---|---|
//! | `func_800E0960`, `func_800E09B8` | [`BoneOverrideList::new`] |
//! | `func_800E0A50`, `func_800E0A70` | [`BoneOverrideList::free`] |
//! | `func_800E0ACC` | [`BoneOverrideList::reset`] |
//! | `func_800E0AF0` | [`BoneOverrideList::set_weight`] |
//! | `func_800E0AFC`, `func_800E0B8C`, `func_800E0C20` | [`BoneOverrideList::add`] |
//! | `func_800E0CB4` | [`BoneOverrideList::apply_rotations`] |
//! | `func_800E0E94` | [`BoneOverrideList::apply_scales`] |
//! | `func_800E0FE8` | [`BoneOverrideList::apply_translations`] |
//!
//! # The data
//!
//! A list is a block of a 32-byte header and a fixed number of 20-byte
//! entries (the catalogue entries `BoneOverrideList` and `BoneOverrideEntry`).
//! The header holds the pointer to the entries (the block's own address plus
//! 32), the number of entries in use, the capacity, a flag per kind that
//! says whether an entry of that kind was ever added, the list's weight and
//! a 128-bit set of the bones that have an entry. An entry holds a weight,
//! three floats (Euler angles in degrees, a scale, or a translation), the
//! bone and the kind (0 a rotation, 3 a scale, 6 a translation).
//! [`BoneOverrideList`] owns a `Vec` of the entries in use. The capacity
//! stays a number: the list never grows past it (R-4.11), and an `add` to a
//! full list does nothing, as in the original.
//!
//! # Equivalence decisions
//!
//! - **Heap and handle table collapse.** `func_800E0960` allocates a list
//!   from the heap and `func_800E09B8` from core1's handle table (which lets
//!   the defragmenting heap move the block); both build the same empty list
//!   ([`BoneOverrideList::new`]). `func_800E0A50` frees a list from the heap
//!   and `func_800E0A70` from the handle table ([`BoneOverrideList::free`],
//!   which consumes the list). `func_800E0A28` (handle to pointer) has no
//!   counterpart: the owner holds the list. The adapter makes the handle
//!   table's calls (stubs) around the one Rust function.
//! - **The self pointer vanishes.** The header's pointer to the entries is
//!   the address after the header in every list the game makes;
//!   `func_800E0A98` and `func_800E0AC0` write it again after a block was
//!   moved. A `Vec` does not move behind a reference, so neither function has
//!   a counterpart.
//! - **One `add` for three functions.** `func_800E0AFC`, `func_800E0B8C` and
//!   `func_800E0C20` differ in the kind written into the entry (0, 3, 6) and
//!   in the header flag they set (the rotation flag at `+8`, the scale flag
//!   at `+9`, the translation flag at `+0xA`): [`BoneOverrideList::add`]
//!   takes the [`OverrideKind`] (porting guide §6.7). Each original has an
//!   entry of its own in the specification.
//! - **The bone set has room for 128 bones.** The original sets the bit
//!   `bone & 31` of the word `bone >> 5` of a four-word set for a `u8` bone,
//!   so a bone of 128 or more writes a word behind the set, into the first
//!   entries of the list. The game's skeletons have at most 109 bones, so
//!   this is latent (category G, DEVIATIONS §1): the port panics there
//!   ([`BONE_SET_CAPACITY`]).
//! - **The `-1.0` special case of the rotation weight.** An entry whose
//!   weight times the list's weight is exactly `-1.0` replaces the rotation
//!   with the entry's, and ends the loop: later entries of the bone are not
//!   applied. The original has a second test for `-1.0` inside the branch
//!   for negative weights, which cannot run (the value returned earlier);
//!   the port leaves that branch out, and with it the call of the
//!   shortest-path interpolation (`func_800D9AD4`) that only it made.
//! - **The product of two rotations** takes the bone's rotation as its first
//!   factor and also as its destination; the port copies it first
//!   ([`quaternion::multiply`] reads all eight components before it stores,
//!   as the original's `func_800D9470` does).
//! - **Float order** is that of the C: the weight of an entry is
//!   `entry * list`, the lerp is `a + (b - a) * -weight`, the additive scale
//!   `scale * (1.0 + (target - 1.0) * weight)`, the additive translation
//!   `pos + target * weight`. A weight that is NaN takes neither branch.
//!
//! # Functions without a caller
//!
//! `func_800E0CB4`, `func_800E0E94` and `func_800E0FE8` have no caller in the
//! decompiled code (decomp `dd255b2`); they are called by the skeletal
//! animation code that is not decompiled.

use bt_core::math::quaternion::{self, Quat};
use bt_core::math::vec3::{self, Vec3};

/// The number of bones the set of bones with an entry can name.
pub const BONE_SET_CAPACITY: usize = 128;

/// What an entry does to its bone.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OverrideKind {
    /// Euler angles in degrees, applied to the bone's rotation (code 0).
    Rotation,
    /// A scale (code 3).
    Scale,
    /// A translation (code 6).
    Translation,
}

impl OverrideKind {
    /// The code stored in an entry: 0, 3 or 6.
    pub fn code(self) -> u8 {
        match self {
            OverrideKind::Rotation => 0,
            OverrideKind::Scale => 3,
            OverrideKind::Translation => 6,
        }
    }

    /// The kind of a stored code, `None` for a code the game never writes.
    pub fn from_code(code: u8) -> Option<OverrideKind> {
        match code {
            0 => Some(OverrideKind::Rotation),
            3 => Some(OverrideKind::Scale),
            6 => Some(OverrideKind::Translation),
            _ => None,
        }
    }
}

/// One entry of a list: 20 bytes in the original.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BoneOverrideEntry {
    /// The entry's weight. Negative: blend towards the value; positive:
    /// add it.
    pub weight: f32,
    /// Euler angles in degrees, a scale or a translation, by the kind.
    pub value: Vec3,
    /// The bone the entry applies to.
    pub bone: u8,
    /// What the entry does.
    pub kind: OverrideKind,
}

/// A bone override list.
#[derive(Debug, Clone, PartialEq)]
pub struct BoneOverrideList {
    entries: Vec<BoneOverrideEntry>,
    capacity: i16,
    has_rotations: bool,
    has_scales: bool,
    has_translations: bool,
    weight: f32,
    bones: [u32; 4],
}

impl BoneOverrideList {
    /// A list from the stored state: the entries in use, the capacity, the
    /// flags per kind (rotation, scale, translation), the list's weight and
    /// the set of bones. For the owners that keep a list in stored form and
    /// for the adapter of the oracle; the bone set is not checked against
    /// the entries.
    pub fn from_parts(
        entries: Vec<BoneOverrideEntry>,
        capacity: i16,
        has_kinds: [bool; 3],
        weight: f32,
        bones: [u32; 4],
    ) -> BoneOverrideList {
        BoneOverrideList {
            entries,
            capacity,
            has_rotations: has_kinds[0],
            has_scales: has_kinds[1],
            has_translations: has_kinds[2],
            weight,
            bones,
        }
    }

    /// The entries in use.
    pub fn entries(&self) -> &[BoneOverrideEntry] {
        &self.entries
    }

    /// The number of entries the list holds before an `add` does nothing.
    pub fn capacity(&self) -> i16 {
        self.capacity
    }

    /// Whether a rotation, a scale and a translation entry was added since
    /// the last reset, in that order (the header bytes `+8`, `+9`, `+0xA`).
    pub fn has_kinds(&self) -> [bool; 3] {
        [self.has_rotations, self.has_scales, self.has_translations]
    }

    /// The list's weight (the header float at `+0xC`).
    pub fn weight(&self) -> f32 {
        self.weight
    }

    /// The set of bones that have an entry: bone `b` is bit `b & 31` of
    /// word `b >> 5`.
    pub fn bone_set(&self) -> [u32; 4] {
        self.bones
    }

    /// A new, empty list with room for `capacity` entries and the weight
    /// 0.0. The original stores the capacity in 16 bits. The heap variant
    /// (`func_800E0960`) and the handle variant (`func_800E09B8`) make the
    /// same list.
    #[doc(alias = "func_800E0960")]
    #[doc(alias = "func_800E09B8")]
    pub fn new(capacity: i32) -> BoneOverrideList {
        let capacity = capacity as i16;
        let mut list = BoneOverrideList {
            entries: Vec::with_capacity(usize::try_from(capacity).unwrap_or(0)),
            capacity,
            has_rotations: false,
            has_scales: false,
            has_translations: false,
            weight: 0.0,
            bones: [0; 4],
        };
        list.reset();
        list
    }

    /// Frees the list: from the heap (`func_800E0A50`) or from the handle
    /// table (`func_800E0A70`).
    #[doc(alias = "func_800E0A50")]
    #[doc(alias = "func_800E0A70")]
    pub fn free(self) {}

    /// Clears the entries, the set of bones and the flags of the kinds.
    /// The capacity and the weight stay.
    #[doc(alias = "func_800E0ACC")]
    pub fn reset(&mut self) {
        self.bones = [0; 4];
        self.entries.clear();
        self.has_rotations = false;
        self.has_scales = false;
        self.has_translations = false;
    }

    /// Sets the list's weight, which every entry's weight is multiplied by
    /// when it is applied.
    #[doc(alias = "func_800E0AF0")]
    pub fn set_weight(&mut self, weight: f32) {
        self.weight = weight;
    }

    /// Appends an entry of `kind` for `bone` (Euler angles for a rotation, a
    /// scale, a translation), marks the bone in the set and the kind's flag.
    /// Does nothing if the list is full.
    ///
    /// `func_800E0AFC` adds a rotation, `func_800E0B8C` a scale and
    /// `func_800E0C20` a translation.
    ///
    /// # Panics
    ///
    /// If `bone` is [`BONE_SET_CAPACITY`] or more (the original writes behind
    /// the set; see the module documentation).
    #[doc(alias = "func_800E0AFC")]
    #[doc(alias = "func_800E0B8C")]
    #[doc(alias = "func_800E0C20")]
    pub fn add(&mut self, kind: OverrideKind, bone: u8, weight: f32, x: f32, y: f32, z: f32) {
        if self.entries.len() as i32 >= i32::from(self.capacity) {
            return;
        }
        assert!(
            usize::from(bone) < BONE_SET_CAPACITY,
            "bone {bone} is outside the set of bones of an override list"
        );
        self.entries.push(BoneOverrideEntry {
            weight,
            value: Vec3::new(x, y, z),
            bone,
            kind,
        });
        self.bones[usize::from(bone >> 5)] |= 1 << (bone & 31);
        match kind {
            OverrideKind::Rotation => self.has_rotations = true,
            OverrideKind::Scale => self.has_scales = true,
            OverrideKind::Translation => self.has_translations = true,
        }
    }

    /// Applies the rotation entries of `bone`, in order, to `rotation`: an
    /// entry whose weight (the entry's times the list's) is exactly -1.0
    /// replaces it and ends the loop; a negative weight blends towards the
    /// entry's rotation (spherical interpolation by the negated weight); a
    /// positive weight scales the Euler angles by the weight and multiplies
    /// the rotation by the result. A weight of zero (or NaN) does nothing.
    ///
    /// # Panics
    ///
    /// As [`quaternion::from_euler_degrees_zyx`] and [`quaternion::slerp`].
    #[doc(alias = "func_800E0CB4")]
    pub fn apply_rotations(&self, bone: u8, rotation: &mut Quat) {
        for entry in &self.entries {
            if entry.bone == bone && entry.kind == OverrideKind::Rotation {
                let weight = entry.weight * self.weight;
                let mut euler = entry.value;
                if weight == -1.0 {
                    quaternion::from_euler_degrees_zyx(rotation, &euler);
                    return;
                }
                let mut entry_rotation = Quat::IDENTITY;
                if weight < 0.0 {
                    quaternion::from_euler_degrees_zyx(&mut entry_rotation, &euler);
                    let mut blended = Quat::IDENTITY;
                    quaternion::slerp(&mut blended, rotation, &entry_rotation, -weight);
                    rotation.x = blended.x;
                    rotation.y = blended.y;
                    rotation.z = blended.z;
                    rotation.w = blended.w;
                } else if weight > 0.0 {
                    vec3::scale_assign(&mut euler, weight);
                    quaternion::from_euler_degrees_zyx(&mut entry_rotation, &euler);
                    let current = *rotation;
                    quaternion::multiply(rotation, &current, &entry_rotation);
                }
            }
        }
    }

    /// Applies the scale entries of `bone`, in order, to `scale`: a negative
    /// weight blends towards the entry's scale, a positive weight multiplies
    /// the scale by `1 + (target - 1) * weight` per component.
    #[doc(alias = "func_800E0E94")]
    pub fn apply_scales(&self, bone: u8, scale: &mut Vec3) {
        for entry in &self.entries {
            if entry.bone == bone && entry.kind == OverrideKind::Scale {
                let weight = entry.weight * self.weight;
                if weight < 0.0 {
                    scale.x += (entry.value.x - scale.x) * -weight;
                    scale.y += (entry.value.y - scale.y) * -weight;
                    scale.z += (entry.value.z - scale.z) * -weight;
                } else if weight > 0.0 {
                    scale.x *= 1.0 + (entry.value.x - 1.0) * weight;
                    scale.y *= 1.0 + (entry.value.y - 1.0) * weight;
                    scale.z *= 1.0 + (entry.value.z - 1.0) * weight;
                }
            }
        }
    }

    /// Applies the translation entries of `bone`, in order, to `position`: a
    /// negative weight blends towards the entry's translation, a positive
    /// weight adds the translation times the weight.
    #[doc(alias = "func_800E0FE8")]
    pub fn apply_translations(&self, bone: u8, position: &mut Vec3) {
        for entry in &self.entries {
            if entry.bone == bone && entry.kind == OverrideKind::Translation {
                let weight = entry.weight * self.weight;
                if weight < 0.0 {
                    position.x += (entry.value.x - position.x) * -weight;
                    position.y += (entry.value.y - position.y) * -weight;
                    position.z += (entry.value.z - position.z) * -weight;
                } else if weight > 0.0 {
                    position.x += entry.value.x * weight;
                    position.y += entry.value.y * weight;
                    position.z += entry.value.z * weight;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_list_is_empty_with_zero_weight() {
        let list = BoneOverrideList::new(3);
        assert_eq!(list.capacity(), 3);
        assert!(list.entries().is_empty());
        assert_eq!(list.weight(), 0.0);
        assert_eq!(list.bone_set(), [0; 4]);
        assert_eq!(list.has_kinds(), [false; 3]);
    }

    #[test]
    fn add_marks_the_bone_and_the_kind() {
        let mut list = BoneOverrideList::new(4);
        list.add(OverrideKind::Scale, 33, 0.5, 1.0, 2.0, 3.0);
        list.add(OverrideKind::Translation, 0, 1.0, 0.0, 0.0, 0.0);
        assert_eq!(list.bone_set(), [1, 2, 0, 0]);
        assert_eq!(list.has_kinds(), [false, true, true]);
        assert_eq!(list.entries().len(), 2);
        assert_eq!(list.entries()[0].kind.code(), 3);
        assert_eq!(list.entries()[1].kind.code(), 6);
        list.reset();
        assert_eq!(list.bone_set(), [0; 4]);
        assert!(list.entries().is_empty());
        assert_eq!(list.capacity(), 4);
    }

    #[test]
    fn a_full_list_ignores_an_add() {
        let mut list = BoneOverrideList::new(1);
        list.add(OverrideKind::Rotation, 5, 1.0, 0.0, 0.0, 0.0);
        list.add(OverrideKind::Rotation, 6, 1.0, 0.0, 0.0, 0.0);
        assert_eq!(list.entries().len(), 1);
        assert_eq!(list.bone_set(), [1 << 5, 0, 0, 0]);
    }

    #[test]
    #[should_panic]
    fn a_bone_past_the_set_panics() {
        let mut list = BoneOverrideList::new(1);
        list.add(OverrideKind::Rotation, 128, 1.0, 0.0, 0.0, 0.0);
    }

    #[test]
    fn scale_entries_blend_or_multiply() {
        let mut list = BoneOverrideList::new(2);
        list.set_weight(1.0);
        list.add(OverrideKind::Scale, 7, -0.5, 3.0, 3.0, 3.0);
        let mut scale = Vec3::new(1.0, 2.0, 3.0);
        list.apply_scales(7, &mut scale);
        assert_eq!(scale, Vec3::new(2.0, 2.5, 3.0));
        list.apply_scales(8, &mut scale);
        assert_eq!(scale, Vec3::new(2.0, 2.5, 3.0));
    }

    #[test]
    fn translation_entries_add_or_blend() {
        let mut list = BoneOverrideList::new(2);
        list.set_weight(2.0);
        list.add(OverrideKind::Translation, 1, 0.5, 1.0, 2.0, 3.0);
        let mut position = Vec3::new(10.0, 10.0, 10.0);
        list.apply_translations(1, &mut position);
        assert_eq!(position, Vec3::new(11.0, 12.0, 13.0));
    }
}
