//! Markers: the fixed pool of 200 position records that props and actors
//! are known by (`D_80132ED0`, `core2/1EC4CC0.c`).
//!
//! A marker is the stable identity of an actor (decision A1 of stage F): the
//! actor array moves actors when one is removed, the marker stays in its
//! slot and holds the actor's current index. [`MarkerId`] is the slot.
//!
//! Only what the actor array needs is ported so far: the slot pool and the
//! two halfwords that tie a marker to its actor. The rest of the marker, its
//! allocation and its draw callback come with `core2/1EC4CC0.c`.

use super::array::ActorIndex;
use bt_core::math::trig::normalize_degrees;
use bt_core::math::vec3::Vec3;

/// The number of markers the pool holds.
pub const MARKER_COUNT: usize = 200;

/// A marker's slot in the pool: the stable id of an actor or a prop.
///
/// It carries no generation. A stale id resolves to whatever the slot
/// holds now, as a stale marker pointer does in the original, which checks
/// nothing either.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct MarkerId(pub u8);

/// One marker, 0x30 bytes in the original.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Marker {
    /// TODO(stage F, `core2/1EC4CC0.c`): position, draw callback, id and
    /// model, bytes 0x00 to 0x17.
    pub unknown_00: [u8; 0x18],
    /// Bit 0: the marker belongs to an actor; the other bits are the
    /// cached radius (`core2/1EC4CC0.c`).
    pub flags: u16,
    /// The index of the marker's actor in bits 15 to 5; bits 4 to 0 are
    /// not the actor array's.
    pub actor_slot: u16,
    /// TODO(stage F, `core2/1EC4CC0.c`): cube id and model centre, bytes
    /// 0x1C to 0x23.
    pub unknown_1c: [u8; 8],
    /// The two packed words at +0x24: kind, rotation and draw options.
    pub packed: MarkerPacked,
    /// TODO(stage F, `core2/1EC4CC0.c`): bytes 0x2C to 0x2F.
    pub unknown_2c: [u8; 4],
}

/// The marker's two packed words at +0x24 and +0x28, as one `u64` (the word
/// at +0x24 in the high half). The bits the framework does not name stay.
///
/// - bits 63 to 54: the marker's kind (the descriptor's marker kind);
/// - bits 47 to 39, 31 to 23 and 22 to 14: the rotation, three angles in
///   whole degrees (pitch, yaw, roll);
/// - the others: draw and collision options of other modules.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MarkerPacked(pub u64);

impl MarkerPacked {
    /// The lowest bit of each angle (nine bits each).
    const ANGLES: [u32; 3] = [39, 23, 14];

    /// The marker's kind (bits 63 to 54).
    pub fn kind(self) -> u32 {
        (self.0 >> 54) as u32
    }

    /// Sets the marker's kind (its low ten bits).
    pub fn set_kind(&mut self, kind: u32) {
        self.0 = (self.0 & !(0x3FF << 54)) | u64::from(kind & 0x3FF) << 54;
    }

    /// The rotation: three angles in whole degrees.
    pub fn rotation(self) -> [u32; 3] {
        Self::ANGLES.map(|shift| ((self.0 >> shift) & 0x1FF) as u32)
    }

    /// Stores a rotation in degrees: each angle is wrapped into a turn and
    /// cut to whole degrees (nine bits).
    ///
    /// # Panics
    ///
    /// As `normalize_degrees`, for an angle of more than about 7.7e11
    /// degrees.
    pub fn set_rotation(&mut self, rotation: &Vec3) {
        for (shift, angle) in Self::ANGLES
            .into_iter()
            .zip([rotation.x, rotation.y, rotation.z])
        {
            // A float to an unsigned bit field: truncated, low nine bits.
            let degrees = u64::from(normalize_degrees(angle) as u32 & 0x1FF);
            self.0 = (self.0 & !(0x1FF << shift)) | degrees << shift;
        }
    }
}

impl Marker {
    /// Whether the marker belongs to an actor (bit 0 of the flags).
    pub fn has_actor(&self) -> bool {
        self.flags & 1 != 0
    }

    /// The index of the marker's actor in the actor array.
    pub fn actor_index(&self) -> ActorIndex {
        ActorIndex(usize::from(self.actor_slot >> 5))
    }

    /// Stores the index of the marker's actor in its 11 bits; the low five
    /// bits stay. An index of 2048 or more keeps its low 11 bits, as the
    /// original's bit field does.
    pub fn set_actor_index(&mut self, index: ActorIndex) {
        let bits = (index.0 & 0x7FF) as u16;
        self.actor_slot = (self.actor_slot & 0x1F) | (bits << 5);
    }
}

/// The marker pool.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Markers {
    slots: Vec<Marker>,
}

impl Default for Markers {
    fn default() -> Self {
        Markers {
            slots: vec![Marker::default(); MARKER_COUNT],
        }
    }
}

impl Markers {
    /// The marker in a slot.
    pub fn get(&self, id: MarkerId) -> &Marker {
        &self.slots[usize::from(id.0)]
    }

    /// The marker in a slot, to change it.
    pub fn get_mut(&mut self, id: MarkerId) -> &mut Marker {
        &mut self.slots[usize::from(id.0)]
    }
}
