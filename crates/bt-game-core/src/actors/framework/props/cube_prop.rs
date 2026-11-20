//! The cube props (`D_80132DB4`, 0xC bytes each: an actor's, a model's or a
//! sprite's prop) and their flags: wave 4a, group 2 (`props.md` T7).
//! **Step K0-D declares the type and the views of the flag halfword**, which
//! group 1 (`set_model`, the 2.5D draw), group 3 (the prop-flag accessors),
//! stage F's markers and 4c/4d read; the byte conversions, the pool and the
//! lookups are the unit's.
//!
//! The first word of a prop is read by kind (O3): for a marker's prop it
//! holds the marker ([`CubeProp::marker`]); a model's and a sprite's prop
//! have their own views of it.

use crate::actors::framework::markers::MarkerId;
use bt_core::math::vec3::ShortVec3;

/// A prop of the cube grid: its place in the grid's array of cube props
/// (`D_80132DB4`). The original holds a pointer; the unit keeps the
/// reference valid when the array moves.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CubePropRef(pub u16);

/// The prop's halfword at +0x0A. The bits the framework does not name stay.
///
/// - bit 0: the prop is a marker's;
/// - bit 1: the prop is a model, whose radius comes from its geometry (else a
///   sprite's, from its size; `core2/1EC4CC0.c` chooses by it);
/// - bit 3: the prop is solid (collision queries visit a marker's prop only
///   with it);
/// - bit 4: the prop is enabled (every walk over a cube's props tests it);
/// - bit 5: for a model, the prop lighter has replaced it; for a marker's
///   prop, the sprite's mirror flag;
/// - bits 10 to 6: the phase, a random number from 0 to 31 drawn when a
///   marker gets the prop (the start offset of a sprite's animation);
/// - bits 15 to 11: a sprite's frame; cleared when a marker gets the prop;
/// - bits 15 to 8: for a model, its scale in percent (they share the bits
///   with the frame: the kinds of prop differ, O3);
/// - bits 7 to 0: stored whole by `set_model`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CubePropFlags(pub u16);

impl CubePropFlags {
    /// The bits cleared when a marker gets the prop: 15 to 11 and 5.
    const CLEARED: u16 = 0xF800 | 0x0020;

    /// Bit 0: the prop is a marker's.
    pub fn is_marker(self) -> bool {
        self.0 & 1 != 0
    }

    /// Sets or clears bit 0.
    pub fn set_is_marker(&mut self, on: bool) {
        self.0 = (self.0 & !1) | u16::from(on);
    }

    /// Bit 1: the prop is a model.
    pub fn is_model(self) -> bool {
        self.0 & 0x2 != 0
    }

    /// Sets or clears bit 1.
    pub fn set_is_model(&mut self, on: bool) {
        self.0 = (self.0 & !0x2) | u16::from(on) << 1;
    }

    /// Bit 3: the prop is solid.
    pub fn solid(self) -> bool {
        self.0 & 1 << 3 != 0
    }

    /// Sets or clears bit 3.
    pub fn set_solid(&mut self, on: bool) {
        self.0 = (self.0 & !(1 << 3)) | u16::from(on) << 3;
    }

    /// Bit 4: the prop is enabled.
    pub fn enabled(self) -> bool {
        self.0 & 1 << 4 != 0
    }

    /// Sets or clears bit 4.
    pub fn set_enabled(&mut self, on: bool) {
        self.0 = (self.0 & !(1 << 4)) | u16::from(on) << 4;
    }

    /// Bit 5 of a model's prop: the prop lighter has replaced it.
    pub fn replaced(self) -> bool {
        self.0 & 1 << 5 != 0
    }

    /// Sets or clears bit 5 of a model's prop.
    pub fn set_replaced(&mut self, on: bool) {
        self.0 = (self.0 & !(1 << 5)) | u16::from(on) << 5;
    }

    /// Bit 5 of a marker's prop: the sprite's mirror flag. The same bit is
    /// [`replaced`](Self::replaced) for a model's prop.
    pub fn marker_mirrored(self) -> bool {
        self.0 & 1 << 5 != 0
    }

    /// Sets or clears bit 5 of a marker's prop.
    pub fn set_marker_mirrored(&mut self, on: bool) {
        self.0 = (self.0 & !(1 << 5)) | u16::from(on) << 5;
    }

    /// Bits 10 to 6: the phase, a number from 0 to 31 (stage F's `random`,
    /// renamed by group 2).
    pub fn phase(self) -> u16 {
        (self.0 >> 6) & 0x1F
    }

    /// Stores the phase in bits 10 to 6 (its low five bits).
    pub fn set_phase(&mut self, phase: u32) {
        self.0 = (self.0 & !0x07C0) | ((phase & 0x1F) as u16) << 6;
    }

    /// Bits 15 to 11: a sprite's frame.
    pub fn frame(self) -> u16 {
        self.0 >> 11
    }

    /// Stores the frame in bits 15 to 11 (its low five bits).
    pub fn set_frame(&mut self, frame: u16) {
        self.0 = (self.0 & 0x07FF) | (frame & 0x1F) << 11;
    }

    /// Clears the frame (bits 15 to 11).
    pub fn clear_frame(&mut self) {
        self.0 &= 0x07FF;
    }

    /// Bits 15 to 8: a model's scale in percent.
    pub fn model_scale_percent(self) -> u8 {
        (self.0 >> 8) as u8
    }

    /// Stores the low byte (bits 7 to 0) whole (`set_model`, Q-4a-13).
    pub fn set_low_byte(&mut self, byte: u8) {
        self.0 = (self.0 & 0xFF00) | u16::from(byte);
    }

    /// The state of a prop that was just pushed into a cube's range
    /// (`func_800E98C0`, `func_800E99E0`): bits 3 and 2 cleared, bit 4 (enabled)
    /// set, and bit 0 as asked. A plain prop (`is_marker` false) also loses
    /// its model bit and its frame (bits 15 to 11); bit 5 stays as the
    /// element had it.
    #[doc(alias = "func_800E98C0")]
    #[doc(alias = "func_800E99E0")]
    pub fn reset_for_new(&mut self, is_marker: bool) {
        self.set_solid(false);
        self.0 &= !(1 << 2);
        self.set_enabled(true);
        self.set_is_marker(is_marker);
        if !is_marker {
            self.set_is_model(false);
            self.clear_frame();
        }
    }

    /// Sets the bits a marker's prop gets: the model bit and the phase (the
    /// low five bits of `phase`), with bits 15 to 11 and 5 cleared.
    pub fn set_for_marker(&mut self, is_model: bool, phase: i32) {
        let bits = (self.0 & !(Self::CLEARED | 0x07C0 | 0x2)) | u16::from(is_model) << 1;
        self.0 = bits | ((phase as u16) & 0x1F) << 6;
    }
}

/// A prop of the cube grid, 0xC bytes in the original (O3: the first word
/// is read by the kind of prop).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CubeProp {
    /// The first word (+0x00): a marker's prop holds the marker (the slot
    /// plus one; 0 for none), a model's and a sprite's prop their own
    /// packed fields.
    pub head: u32,
    /// Where the prop is, in whole units (+0x04).
    pub position: ShortVec3,
    /// The prop's packed bits (+0x0A).
    pub flags: CubePropFlags,
}

/// The size of a cube prop in bytes.
const SIZE: usize = 0xC;

impl CubeProp {
    /// A cube prop from its 0xC bytes, big-endian as the original lays them
    /// out (the only place with the prop's offsets, R-4.8).
    pub fn from_bytes(bytes: &[u8; SIZE]) -> CubeProp {
        let half = |at: usize| u16::from_be_bytes([bytes[at], bytes[at + 1]]);
        CubeProp {
            head: u32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]),
            position: ShortVec3 {
                x: half(4) as i16,
                y: half(6) as i16,
                z: half(8) as i16,
            },
            flags: CubePropFlags(half(0xA)),
        }
    }

    /// The prop's 0xC bytes ([`from_bytes`](Self::from_bytes) back).
    pub fn to_bytes(&self) -> [u8; SIZE] {
        let mut bytes = [0; SIZE];
        bytes[0..4].copy_from_slice(&self.head.to_be_bytes());
        bytes[4..6].copy_from_slice(&self.position.x.to_be_bytes());
        bytes[6..8].copy_from_slice(&self.position.y.to_be_bytes());
        bytes[8..0xA].copy_from_slice(&self.position.z.to_be_bytes());
        bytes[0xA..0xC].copy_from_slice(&self.flags.0.to_be_bytes());
        bytes
    }

    /// The marker of a marker's prop: the slot plus one in the first word; 0
    /// for none.
    ///
    /// # Panics
    ///
    /// If the word is no marker's (more than the pool's slots).
    pub fn marker(&self) -> Option<MarkerId> {
        let slot = self.head.checked_sub(1)?;
        Some(MarkerId(
            u8::try_from(slot).expect("a marker's prop holds its marker's slot plus one"),
        ))
    }

    /// Stores the marker of a marker's prop (the slot plus one; 0 for
    /// `None`).
    pub fn set_marker(&mut self, marker: Option<MarkerId>) {
        self.head = marker.map_or(0, |marker| u32::from(marker.0) + 1);
    }

    /// Bits 31 to 20 of the first word: the prop's type (`gsproplookup`).
    pub fn type_index(&self) -> u16 {
        (self.head >> 20) as u16
    }

    /// Bits 15 to 8 of the first word: a model prop's yaw in half degrees.
    pub fn model_yaw(&self) -> u8 {
        (self.head >> 8) as u8
    }

    /// Bits 7 to 0 of the first word: a model prop's pitch in half degrees.
    pub fn model_pitch(&self) -> u8 {
        self.head as u8
    }

    /// Bit 1 of the first word: a sprite prop's mirror flag.
    pub fn sprite_mirrored(&self) -> bool {
        self.head & 1 << 1 != 0
    }

    /// Sets or clears the sprite's mirror flag (bit 1 of the first word).
    pub fn set_sprite_mirrored(&mut self, on: bool) {
        self.head = (self.head & !(1 << 1)) | u32::from(on) << 1;
    }

    /// Clears the sprite's mirror flag.
    pub fn clear_sprite_mirror(&mut self) {
        self.set_sprite_mirrored(false);
    }

    /// Bit 9 of the first word: a sprite frame's offset bit.
    pub fn sprite_offset(&self) -> bool {
        self.head & 1 << 9 != 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_marker_s_bits_leave_the_others_alone() {
        let mut flags = CubePropFlags(0xFFFF);
        flags.set_for_marker(false, 0x25);
        assert_eq!(flags.0, 0b0000_0001_0101_1101);
        assert_eq!((flags.phase(), flags.is_model()), (5, false));
        let mut flags = CubePropFlags(0);
        flags.set_for_marker(true, -1);
        assert_eq!(flags.0, 0b0000_0111_1100_0010);
    }

    macro_rules! single_bits {
        ($($get:ident, $set:ident, $bit:expr);* $(;)?) => {
            $(
                assert!(CubePropFlags(1 << $bit).$get(), stringify!($get));
                assert!(!CubePropFlags(!(1u16 << $bit)).$get(), stringify!($get));
                let mut flags = CubePropFlags(0);
                flags.$set(true);
                assert_eq!(flags.0, 1 << $bit, stringify!($set));
                let mut flags = CubePropFlags(0xFFFF);
                flags.$set(false);
                assert_eq!(flags.0, !(1u16 << $bit), stringify!($set));
            )*
        };
    }

    #[test]
    fn the_single_bits_sit_where_the_plan_puts_them() {
        single_bits!(
            is_marker, set_is_marker, 0;
            is_model, set_is_model, 1;
            solid, set_solid, 3;
            enabled, set_enabled, 4;
            replaced, set_replaced, 5;
            marker_mirrored, set_marker_mirrored, 5;
        );
    }

    #[test]
    fn the_phase_the_frame_and_the_scale_are_fields() {
        assert_eq!(CubePropFlags(0x1F << 6).phase(), 0x1F);
        assert_eq!(CubePropFlags(!(0x1Fu16 << 6)).phase(), 0);
        let mut flags = CubePropFlags(0xFFFF);
        flags.set_phase(0x0A);
        assert_eq!(flags.0, !(0x1Fu16 << 6) | 0x0A << 6);
        flags.set_phase(0xFFFF_FFE5);
        assert_eq!(flags.phase(), 5, "the low five bits");
        assert_eq!(CubePropFlags(0x1F << 11).frame(), 0x1F);
        assert_eq!(CubePropFlags(0x07FF).frame(), 0);
        let mut flags = CubePropFlags(0xFFFF);
        flags.set_frame(0x15);
        assert_eq!(flags.0, 0x07FF | 0x15 << 11);
        flags.set_frame(0xFFE3);
        assert_eq!(flags.frame(), 3, "the low five bits");
        flags.clear_frame();
        assert_eq!(flags.0, 0x07FF);
        assert_eq!(CubePropFlags(0xAB00).model_scale_percent(), 0xAB);
        assert_eq!(CubePropFlags(0x00FF).model_scale_percent(), 0);
        let mut flags = CubePropFlags(0xFFFF);
        flags.set_low_byte(0x5A);
        assert_eq!(flags.0, 0xFF5A);
        flags.set_low_byte(0);
        assert_eq!(flags.0, 0xFF00);
    }

    #[test]
    fn a_marker_s_prop_holds_the_slot_plus_one() {
        let mut prop = CubeProp::default();
        assert_eq!(prop.marker(), None);
        prop.set_marker(Some(MarkerId(0)));
        assert_eq!(prop.head, 1);
        assert_eq!(prop.marker(), Some(MarkerId(0)));
        prop.set_marker(Some(MarkerId(199)));
        assert_eq!(prop.head, 200);
        assert_eq!(prop.marker(), Some(MarkerId(199)));
        prop.set_marker(None);
        assert_eq!(prop.head, 0);
    }

    #[test]
    #[should_panic(expected = "a marker's prop holds its marker's slot plus one")]
    fn a_head_beyond_the_pool_is_no_marker() {
        let prop = CubeProp {
            head: 0x102,
            ..CubeProp::default()
        };
        let _ = prop.marker();
    }

    #[test]
    fn the_head_of_a_model_or_sprite_prop_has_its_own_views() {
        let prop = CubeProp {
            head: 0xABC1_5A33 | 1 << 9 | 1 << 1,
            ..CubeProp::default()
        };
        assert_eq!(prop.type_index(), 0xABC);
        assert_eq!(prop.model_yaw(), 0x5A);
        assert_eq!(prop.model_pitch(), 0x33);
        assert!(prop.sprite_mirrored() && prop.sprite_offset());
        let prop = CubeProp {
            head: !(1u32 << 9 | 1 << 1),
            ..CubeProp::default()
        };
        assert!(!prop.sprite_mirrored() && !prop.sprite_offset());
        let mut prop = CubeProp {
            head: 0xFFFF_FFFF,
            ..CubeProp::default()
        };
        prop.clear_sprite_mirror();
        assert_eq!(prop.head, !(1u32 << 1));
        prop.set_sprite_mirrored(true);
        assert_eq!(prop.head, 0xFFFF_FFFF);
    }

    #[test]
    fn a_cube_prop_is_its_twelve_bytes() {
        let prop = CubeProp {
            head: 0x1234_5678,
            position: ShortVec3::new(-2, 3, -32768),
            flags: CubePropFlags(0xA55B),
        };
        let bytes = prop.to_bytes();
        assert_eq!(bytes[0..4], [0x12, 0x34, 0x56, 0x78]);
        assert_eq!(bytes[4..6], [0xFF, 0xFE], "x, big-endian");
        assert_eq!(bytes[6..8], [0x00, 0x03]);
        assert_eq!(bytes[8..0xA], [0x80, 0x00]);
        assert_eq!(bytes[0xA..0xC], [0xA5, 0x5B]);
        assert_eq!(CubeProp::from_bytes(&bytes), prop);
        assert_eq!(CubeProp::default().to_bytes(), [0; 0xC]);
    }

    #[test]
    fn a_new_prop_is_enabled_and_not_solid() {
        let mut flags = CubePropFlags(0xFFFF);
        flags.reset_for_new(true);
        assert_eq!(flags.0, !(1u16 << 3) & !(1 << 2), "a marker's prop");
        let mut flags = CubePropFlags(0xFFFF);
        flags.reset_for_new(false);
        assert_eq!(
            flags.0,
            0x07FF & !(1 << 3) & !(1 << 2) & !1 & !(1 << 1),
            "a plain prop also loses bit 0, the model bit and the frame; bit 5 stays"
        );
        let mut flags = CubePropFlags(0);
        flags.reset_for_new(false);
        assert_eq!(flags.0, 1 << 4);
        flags.reset_for_new(true);
        assert_eq!(flags.0, 1 << 4 | 1);
    }
}
