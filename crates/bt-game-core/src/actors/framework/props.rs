//! The props of the cube grid (`core2/1EC2FD0.c`): what a marker's cube
//! entry is.
//!
//! **Provisional (stage F, C4b; Q-F12 of the stage F record).** The prop
//! arrays and their functions are wave 4a's group 2 (T7 of the interface
//! plan of 4a). The marker functions of `core2/1EC4CC0.c` write a marker's
//! prop, so this module declares [`CubeProp`] with the fields they write and
//! [`CubePropRef`] as the marker's reference to it. Group 2 takes both
//! over, completes them (the other kinds of props share the words, O3) and
//! ports the arrays; until then the framework reaches a prop through
//! `PendingFramework` (`new_cube_prop`, `remove_cube_prop`, `cube_prop`,
//! `cube_prop_mut`).

use super::markers::MarkerId;
use bt_core::math::vec3::ShortVec3;

/// A prop of the cube grid: its place in the grid's array of props
/// (`D_80132DB4`, 0xC bytes each). The original holds a pointer; group 2
/// keeps it valid when the array moves.
///
/// Provisional for T7 (see the module's documentation).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct CubePropRef(pub u16);

/// A prop of the cube grid, 0xC bytes in the original. The fields are the
/// ones a marker's functions write.
///
/// Provisional for T7 (see the module's documentation): the first word is
/// the marker for a marker's prop only; the props of other kinds view it
/// otherwise.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CubeProp {
    /// The marker the prop stands for (+0x00).
    pub marker: Option<MarkerId>,
    /// Where the prop is, in whole units (+0x04).
    pub position: ShortVec3,
    /// The prop's packed bits (+0x0A).
    pub flags: CubePropFlags,
}

/// The prop's halfword at +0x0A. The bits the framework does not name stay.
///
/// - bits 15 to 11: cleared when a marker gets the prop;
/// - bits 10 to 6: a random number from 0 to 31, drawn then;
/// - bit 5: cleared then;
/// - bit 1: the prop is a model, whose radius comes from its geometry (else
///   a sprite's, from its size; `core2/1EC4CC0.c` chooses by it);
/// - the others: group 2's (bit 0 marks a marker's prop).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CubePropFlags(pub u16);

impl CubePropFlags {
    /// The bits cleared when a marker gets the prop: 15 to 11 and 5.
    const CLEARED: u16 = 0xF800 | 0x0020;

    /// The random number (bits 10 to 6).
    pub fn random(self) -> u16 {
        (self.0 >> 6) & 0x1F
    }

    /// Whether the prop is a model (bit 1).
    pub fn is_model(self) -> bool {
        self.0 & 0x2 != 0
    }

    /// Sets the bits a marker's prop gets: the model bit and the random
    /// number (its low five bits), with bits 15 to 11 and 5 cleared.
    pub fn set_for_marker(&mut self, is_model: bool, random: i32) {
        let bits = (self.0 & !(Self::CLEARED | 0x07C0 | 0x2)) | u16::from(is_model) << 1;
        self.0 = bits | ((random as u16) & 0x1F) << 6;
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
        assert_eq!((flags.random(), flags.is_model()), (5, false));
        let mut flags = CubePropFlags(0);
        flags.set_for_marker(true, -1);
        assert_eq!(flags.0, 0b0000_0111_1100_0010);
    }
}
