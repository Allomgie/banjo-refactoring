//! Markers: the fixed pool of 200 position records that props and actors
//! are known by (`D_80132ED0`, `core2/1EC4CC0.c`).
//!
//! A marker is the stable identity of an actor (decision A1 of stage F): the
//! actor array moves actors when one is removed, the marker stays in its
//! slot and holds the actor's current index. [`MarkerId`] is the slot.
//!
//! The pool ([`Markers`]) hands out slots in the original's order (the first
//! free slot, by a bitmap of used slots) and stamps each new marker with a
//! running number. Ported so far: the pool (allocation, release, the running
//! number) and the marker's setters. The cube entry, the position, the
//! collision handlers, the model's radius and the draw come with the rest of
//! `core2/1EC4CC0.c` (stage F, C4).

use super::array::ActorIndex;
use bt_core::math::trig::normalize_degrees;
use bt_core::math::vec3::Vec3;

/// The number of markers the pool holds.
pub const MARKER_COUNT: usize = 200;

/// The first running number a marker gets, after a reset and after the
/// numbers wrap.
pub const FIRST_NUMBER: i32 = 0x6B7;

/// The last running number before the numbers wrap.
pub const LAST_NUMBER: i32 = 0x7FFF;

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
    /// TODO(stage F, `core2/1EC4CC0.c`): the cube entry (+0x00), the
    /// collision object (+0x04) and the getter of the collision handlers
    /// (+0x08).
    pub unknown_00: [u8; 0x0C],
    /// The custom hits of `su/baddie/customhits` (+0x0C), a word the
    /// framework only stores. \[A\] The overlay passes a pointer to its own
    /// data; the unit that ports it gives the word its type.
    pub custom_hits: u32,
    /// TODO(wave 4a, group 1): bytes 0x10 and 0x11, the skeleton's handle.
    pub unknown_10: [u8; 2],
    /// The running number and the bit that keeps the marker out of the cube
    /// grid (+0x12).
    pub stamp: MarkerStamp,
    /// The marker's model asset (+0x14); 0 and 0xFFFF stand for none.
    pub model: u16,
    /// The marker's animation asset (+0x16).
    pub animation: u16,
    /// Bit 0: the marker belongs to an actor; the other bits are the
    /// cached radius (`core2/1EC4CC0.c`).
    pub flags: u16,
    /// The index of the marker's actor in bits 15 to 5; bits 4 to 0 are
    /// not the actor array's.
    pub actor_slot: u16,
    /// TODO(stage F, `core2/1EC4CC0.c`): the cube id (+0x1C) and the
    /// model's centre (+0x1E).
    pub unknown_1c: [u8; 8],
    /// The two packed words at +0x24: kind, rotation and draw options.
    pub packed: MarkerPacked,
    /// TODO(wave 4a, group 2): bytes 0x2C to 0x2F, which the constructor
    /// fills from the descriptor.
    pub unknown_2c: [u8; 4],
}

/// The marker's halfword at +0x12: the running number in bits 15 to 1, and
/// in bit 0 whether the marker stays out of the cube grid (its cube entry
/// then lies in the grid's list of markers without a cube).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MarkerStamp(pub u16);

impl MarkerStamp {
    /// The running number (15 bits).
    pub fn number(self) -> u16 {
        self.0 >> 1
    }

    /// Stores a running number: its low 15 bits; bit 0 stays.
    pub fn set_number(&mut self, number: i32) {
        self.0 = (self.0 & 1) | ((number as u16) << 1);
    }

    /// Whether the marker stays out of the cube grid (bit 0).
    pub fn outside_cubes(self) -> bool {
        self.0 & 1 != 0
    }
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
    #[doc(alias = "func_800EC340")]
    pub fn set_actor_index(&mut self, index: ActorIndex) {
        let bits = (index.0 & 0x7FF) as u16;
        self.actor_slot = (self.actor_slot & 0x1F) | (bits << 5);
    }

    /// Stores the custom hits word.
    #[doc(alias = "func_800EC358")]
    pub fn set_custom_hits(&mut self, custom_hits: u32) {
        self.custom_hits = custom_hits;
    }

    /// Sets the model asset: the low 16 bits of `model`.
    #[doc(alias = "func_800EC360")]
    pub fn set_model(&mut self, model: i32) {
        self.model = model as u16;
    }

    /// Sets the animation asset: the low 16 bits of `animation`.
    #[doc(alias = "func_800EC368")]
    pub fn set_animation(&mut self, animation: i32) {
        self.animation = animation as u16;
    }

    /// Whether the marker belongs to an actor and has a model (the model
    /// 0xFFFF counts as one).
    ///
    /// \[A\] For a marker without an actor the original returns whatever
    /// its result register holds, which is the zero of the test; `false`
    /// is that.
    #[doc(alias = "func_800EC800")]
    pub fn actor_has_model(&self) -> bool {
        self.has_actor() && self.model != 0
    }
}

/// The marker pool: 200 markers, the bitmap of the slots in use and the
/// running number.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Markers {
    slots: Vec<Marker>,
    /// One bit per slot, slot 0 in bit 7 of the first byte.
    used: [u8; MARKER_COUNT / 8],
    /// The running number the next marker gets.
    next_number: i32,
}

impl Default for Markers {
    fn default() -> Self {
        Markers {
            slots: vec![Marker::default(); MARKER_COUNT],
            used: [0; MARKER_COUNT / 8],
            next_number: 0,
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

    /// The bitmap of the slots in use: slot `i` in bit `7 - i % 8` of byte
    /// `i / 8`.
    pub fn used(&self) -> &[u8; MARKER_COUNT / 8] {
        &self.used
    }

    /// The bitmap of the slots in use, to change it.
    pub fn used_mut(&mut self) -> &mut [u8; MARKER_COUNT / 8] {
        &mut self.used
    }

    /// The running number the next marker gets.
    pub fn next_number(&self) -> i32 {
        self.next_number
    }

    /// Sets the running number the next marker gets.
    pub fn set_next_number(&mut self, number: i32) {
        self.next_number = number;
    }

    /// Whether the pool exists: always, it is a static of the game.
    #[doc(alias = "func_800EBB74")]
    pub fn is_present(&self) -> bool {
        true
    }

    /// Starts the running numbers again.
    #[doc(alias = "func_800EBB5C")]
    pub fn reset_numbers(&mut self) {
        self.next_number = FIRST_NUMBER;
    }

    /// Frees every slot and clears the running number of every marker (the
    /// bit that keeps a marker out of the cube grid stays).
    #[doc(alias = "func_800EBB94")]
    pub fn free_all(&mut self) {
        self.used = [0; MARKER_COUNT / 8];
        for marker in &mut self.slots {
            marker.stamp.0 &= 1;
        }
    }

    /// Takes the first free slot (the lowest), or `None` when the pool is
    /// full. The marker in it is left as it is.
    #[doc(alias = "func_800EBD78")]
    pub fn alloc(&mut self) -> Option<MarkerId> {
        let byte = self.used.iter().position(|&bits| bits != 0xFF)?;
        let bit = (!self.used[byte]).leading_zeros() as usize;
        self.used[byte] |= 0x80 >> bit;
        Some(MarkerId((byte * 8 + bit) as u8))
    }

    /// Gives a slot back to the pool and clears the marker's running number
    /// (the bit that keeps it out of the cube grid stays).
    #[doc(alias = "func_800EBE24")]
    pub fn release(&mut self, id: MarkerId) {
        let slot = usize::from(id.0);
        self.slots[slot].stamp.0 &= 1;
        self.used[slot / 8] &= !(0x80 >> (slot % 8));
    }

    /// The running number for a new marker. The numbers count up from
    /// [`FIRST_NUMBER`] to [`LAST_NUMBER`] and wrap.
    #[doc(alias = "func_800EC854")]
    pub fn take_number(&mut self) -> i32 {
        let number = self.next_number;
        self.next_number = number.wrapping_add(1);
        if self.next_number > LAST_NUMBER {
            self.next_number = FIRST_NUMBER;
        }
        number
    }

    /// Steps the running number back by one, wrapping below
    /// [`FIRST_NUMBER`] to [`LAST_NUMBER`].
    #[doc(alias = "func_800EC828")]
    pub fn step_number_back(&mut self) {
        self.next_number = self.next_number.wrapping_sub(1);
        if self.next_number < FIRST_NUMBER {
            self.next_number = LAST_NUMBER;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slots_are_taken_lowest_first_until_the_pool_is_full() {
        let mut markers = Markers::default();
        for i in 0..MARKER_COUNT {
            assert_eq!(markers.alloc(), Some(MarkerId(i as u8)));
        }
        assert_eq!(markers.used(), &[0xFF; 25]);
        assert_eq!(markers.alloc(), None);
        markers.release(MarkerId(9));
        assert_eq!(markers.used()[1], 0b1011_1111);
        assert_eq!(markers.alloc(), Some(MarkerId(9)));
    }

    #[test]
    fn a_release_keeps_only_the_bit_outside_the_cubes() {
        let mut markers = Markers::default();
        let id = markers.alloc().unwrap();
        markers.get_mut(id).stamp = MarkerStamp(0xABCD);
        markers.release(id);
        assert_eq!(markers.get(id).stamp, MarkerStamp(1));
        assert_eq!(markers.used(), &[0; 25]);
    }

    #[test]
    fn the_running_numbers_wrap_both_ways() {
        let mut markers = Markers::default();
        markers.reset_numbers();
        assert_eq!(markers.take_number(), FIRST_NUMBER);
        markers.set_next_number(LAST_NUMBER);
        assert_eq!(markers.take_number(), LAST_NUMBER);
        assert_eq!(markers.next_number(), FIRST_NUMBER);
        markers.step_number_back();
        assert_eq!(markers.next_number(), LAST_NUMBER);
        // Far outside the range, as random state can be: no overflow.
        markers.set_next_number(i32::MAX);
        assert_eq!(markers.take_number(), i32::MAX);
        assert_eq!(markers.next_number(), i32::MIN);
        markers.step_number_back();
        assert_eq!(markers.next_number(), i32::MAX);
    }

    #[test]
    fn the_stamp_holds_the_number_above_the_cube_bit() {
        let mut stamp = MarkerStamp(1);
        stamp.set_number(0x8123);
        assert_eq!((stamp.number(), stamp.outside_cubes()), (0x123, true));
    }
}
