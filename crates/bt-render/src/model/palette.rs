//! Colour palette entries: a packed RGBA word unpacked into four channels, and
//! four channels packed back into a word.
//!
//! Ported from `overlays/db/palette.c` (decomp `dd255b2`), both functions. The
//! overlay is the palette the model code asks for a colour: the vertex tints
//! (`core2/1E8A670.c`, [`VertexTintEnvironment::palette_color`](super::vertex_tints::VertexTintEnvironment::palette_color)),
//! the packed vertex overlay ([`PaletteReader`](super::vertex_instances::packed_vertices::PaletteReader))
//! and the palette fades of `overlays/su/baddie/palette.c`.
//!
//! | Original | Rust |
//! |---|---|
//! | `dbpalette_entrypoint_0` | [`unpack_entry`] |
//! | `dbpalette_entrypoint_1` | [`pack_entry`] |
//!
//! # The data
//!
//! A palette is an array of `u32` entries, one colour each: the red channel in
//! bits 0 to 7, green in 8 to 15, blue in 16 to 23 and alpha in 24 to 31. The
//! palettes are asset content (ROM content): the functions take them as
//! arguments.
//!
//! # Equivalence decisions
//!
//! - **The palette is a slice.** The original gets the address of the first
//!   entry (an `s32` in the unpacking function, a `u32 *` in the packing
//!   one) and an index, and does not check the index. The port indexes the
//!   slice and panics for an index outside it (a bug of the game, latent:
//!   the callers take the index from a vertex's flags masked with `0x1FF`
//!   or count up to the palette's length).
//! - **The four channels are `i32`.** [`unpack_entry`] gives each channel as
//!   a value from 0 to 255. [`pack_entry`] does not mask a channel: the
//!   red channel is stored as a whole word and the others are shifted into
//!   place and or'd on, so a channel that does not fit its byte spills into
//!   the channels above it (a negative green channel sets every bit above bit
//!   8), and bits shifted past bit 31 are lost. The callers pass the blends
//!   of two palette colours, which are within 0 to 255.
//! - **No return value.** `dbpalette_entrypoint_1` is declared `s32` but has
//!   no `return` (category D); its callers ignore the result, and the port
//!   returns nothing.

use bt_core::math::color::IntRgba;

/// The mask of one channel of an entry.
const CHANNEL_MASK: u32 = 0xFF;

/// The channels of the palette entry `index`.
///
/// # Panics
///
/// If `index` is not an entry of `palette`.
#[doc(alias = "dbpalette_entrypoint_0")]
pub fn unpack_entry(palette: &[u32], index: usize) -> IntRgba {
    let entry = palette[index];
    IntRgba::new(
        (entry & CHANNEL_MASK) as i32,
        ((entry >> 8) & CHANNEL_MASK) as i32,
        ((entry >> 16) & CHANNEL_MASK) as i32,
        ((entry >> 24) & CHANNEL_MASK) as i32,
    )
}

/// Stores the four channels as the palette entry `index`: the red channel as
/// it is, the others shifted to bits 8, 16 and 24 and or'd on (see the module
/// documentation for channels outside 0 to 255).
///
/// # Panics
///
/// If `index` is not an entry of `palette`.
#[doc(alias = "dbpalette_entrypoint_1")]
pub fn pack_entry(palette: &mut [u32], index: usize, channels: &IntRgba) {
    let entry = &mut palette[index];
    *entry = 0;
    *entry = channels.r as u32;
    *entry |= (channels.g as u32) << 8;
    *entry |= (channels.b as u32) << 16;
    *entry |= (channels.a as u32) << 24;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_entry_unpacks_into_its_bytes() {
        let palette = [0, 0x4433_2211];
        assert_eq!(
            unpack_entry(&palette, 1),
            IntRgba::new(0x11, 0x22, 0x33, 0x44)
        );
        assert_eq!(unpack_entry(&palette, 0), IntRgba::new(0, 0, 0, 0));
    }

    #[test]
    fn channels_pack_into_their_bytes() {
        let mut palette = [0xFFFF_FFFF; 2];
        pack_entry(&mut palette, 1, &IntRgba::new(0x11, 0x22, 0x33, 0x44));
        assert_eq!(palette, [0xFFFF_FFFF, 0x4433_2211]);
    }

    #[test]
    fn a_channel_that_does_not_fit_spills_upwards() {
        let mut palette = [0];
        pack_entry(&mut palette, 0, &IntRgba::new(0x1FF, 0, 0, 0));
        assert_eq!(palette[0], 0x1FF);
        pack_entry(&mut palette, 0, &IntRgba::new(0, -1, 0, 0));
        assert_eq!(palette[0], 0xFFFF_FF00);
        pack_entry(&mut palette, 0, &IntRgba::new(0, 0, 0, 0x1FF));
        assert_eq!(palette[0], 0xFF00_0000);
    }

    #[test]
    fn packing_and_unpacking_round_trip() {
        let mut palette = [0];
        let colour = IntRgba::new(1, 2, 255, 128);
        pack_entry(&mut palette, 0, &colour);
        assert_eq!(unpack_entry(&palette, 0), colour);
    }
}
