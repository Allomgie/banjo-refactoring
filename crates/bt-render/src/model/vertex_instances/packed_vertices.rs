//! The packed vertex overlay: the buffer of per-vertex colours that the
//! per-actor instance cache keeps for a tinted model, and its release.
//!
//! Ported from `overlays/gl/packvtx.c` (decomp `dd255b2`), both functions. The
//! only caller is the instance cache (`core2/1ED9D70.c`,
//! [`VertexInstances`](super::VertexInstances)), which asks for a buffer when it
//! creates a variant and releases it with the variant; it reaches the overlay
//! through [`VertexInstanceEnvironment`](super::VertexInstanceEnvironment).
//!
//! | Original | Rust |
//! |---|---|
//! | `glpackvtx_entrypoint_0` | [`pack_vertices`] |
//! | `glpackvtx_entrypoint_1` | [`PackedVertices::release`] |
//!
//! # How the two sides meet
//!
//! The instance cache holds a packed buffer as the opaque
//! [`PackedVertexBuffer`](super::PackedVertexBuffer) and gets it from
//! [`VertexInstanceEnvironment::pack_vertices`](super::VertexInstanceEnvironment::pack_vertices).
//! An environment that owns the packed buffers implements that method with
//! [`pack_vertices`]: it passes the model's vertex list, the palette of the
//! animation asset (as [`PaletteEntries`]) if the variant has an animation, and
//! the tint; it keeps the returned [`PackedVertices`] under the handle it gives
//! the cache, and drops it in `release_packed_vertices`
//! ([`PackedVertices::release`]).
//!
//! # The data
//!
//! A packed buffer has one 10-byte entry for each vertex of the model: three
//! zero halfwords (the position slots, which the renderer fills in), the three
//! colour bytes and a byte that the original never writes. The colour of a
//! vertex is its own colour, scaled by the palette entry that its flags word
//! names (the low nine bits), if there is a palette, and then by the tint, if
//! there is one that is not white. The palette is asset content: the caller
//! passes it.
//!
//! # Equivalence decisions
//!
//! - **The palette** is read through [`PaletteReader`], once per vertex in
//!   vertex order, because the original asks the palette overlay
//!   (`_dbpalette_entrypoint_0`, [`palette`]) for each
//!   vertex; [`PaletteEntries`] is the implementation over a palette array.
//! - **Arithmetic.** A channel is `(byte * factor) >> 8` with the `int` factor
//!   of the palette or the tint, kept as a byte: the product wraps like the
//!   machine's `int`, the shift is arithmetic and the store keeps the low eight
//!   bits.
//! - **The unwritten byte.** The original does not write the last byte of an
//!   entry; the block comes from the heap, which does not clear it. The
//!   oracle's served heap hands out zeroed blocks, so a difference there is
//!   invisible to it (assumption A); [`PackedVertices::to_bytes`] writes 0.
//! - **The heap** is replaced by ownership (D-20): the buffer is a value and
//!   `glpackvtx_entrypoint_1` (`heap_free`) is dropping it. That function is
//!   declared `s32` but has no `return` (category D); the callers ignore it.

use bt_assets::model::VertexList;
use bt_core::math::color::{IntRgb, IntRgba};

use super::super::palette;
use super::super::vertex_tints::PALETTE_INDEX_MASK;

/// The size of one entry of the buffer in bytes.
pub const PACKED_VERTEX_SIZE: usize = 10;

/// The tint under which the colours are left as they are.
const WHITE: i32 = 255;

/// One entry of the buffer (catalogue entry `PackedVertex`): the position slots,
/// the colour of a vertex and a byte. The packing writes the colour and zeroes the
/// position; the renderer's lighting fills the position in.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PackedVertex {
    /// X, Y and Z: 0 when the packing has made the entry.
    pub position: [i16; 3],
    /// Red, green and blue.
    pub color: [u8; 3],
    /// The byte after the colour: the packing does not write it (assumption A of
    /// the report: the heap block holds 0 there).
    pub extra: u8,
}

/// The packed colours of a model's vertices.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PackedVertices {
    vertices: Vec<PackedVertex>,
}

impl PackedVertices {
    /// The entries, one for each vertex of the model.
    pub fn vertices(&self) -> &[PackedVertex] {
        &self.vertices
    }

    /// The byte image of the buffer: for each vertex the position, the colour and
    /// the extra byte.
    pub fn to_bytes(&self) -> Vec<u8> {
        let mut bytes = vec![0; self.vertices.len() * PACKED_VERTEX_SIZE];
        for (entry, vertex) in bytes
            .chunks_exact_mut(PACKED_VERTEX_SIZE)
            .zip(&self.vertices)
        {
            for (slot, coordinate) in entry.chunks_exact_mut(2).zip(vertex.position) {
                slot.copy_from_slice(&coordinate.to_be_bytes());
            }
            entry[6..9].copy_from_slice(&vertex.color);
            entry[9] = vertex.extra;
        }
        bytes
    }

    /// Releases the buffer.
    #[doc(alias = "glpackvtx_entrypoint_1")]
    pub fn release(self) {
        drop(self);
    }
}

/// What the packing asks of the palette overlay.
pub trait PaletteReader {
    /// The original's `_dbpalette_entrypoint_0` on the palette the packing
    /// was given: the colour of entry `index`.
    fn read_entry(&mut self, index: u16) -> IntRgba;
}

/// A palette in memory: the array of `u32` entries of
/// [`palette::unpack_entry`].
#[derive(Debug, Clone, Copy)]
pub struct PaletteEntries<'a>(pub &'a [u32]);

impl PaletteReader for PaletteEntries<'_> {
    fn read_entry(&mut self, index: u16) -> IntRgba {
        palette::unpack_entry(self.0, usize::from(index))
    }
}

/// `(byte * factor) >> 8`, kept as a byte.
fn scaled(byte: u8, factor: i32) -> u8 {
    (i32::from(byte).wrapping_mul(factor) >> 8) as u8
}

/// Packs the colours of the list's vertices: each vertex's own colour, scaled
/// by the palette entry its flags word names (the low nine bits) if there is a
/// palette, and then by the tint unless there is none or it is white.
///
/// # Panics
///
/// If the palette reader does (an entry outside the palette).
#[doc(alias = "glpackvtx_entrypoint_0")]
pub fn pack_vertices(
    list: &VertexList,
    mut palette: Option<&mut dyn PaletteReader>,
    tint: Option<&IntRgb>,
) -> PackedVertices {
    let tint = tint.filter(|tint| tint.r != WHITE || tint.g != WHITE || tint.b != WHITE);
    let vertices = list
        .vertices()
        .iter()
        .map(|vertex| {
            let mut color = [vertex.color[0], vertex.color[1], vertex.color[2]];
            if let Some(palette) = palette.as_mut() {
                let entry = palette.read_entry(vertex.flags & PALETTE_INDEX_MASK);
                color = [
                    scaled(color[0], entry.r),
                    scaled(color[1], entry.g),
                    scaled(color[2], entry.b),
                ];
            }
            if let Some(tint) = tint {
                color = [
                    scaled(color[0], tint.r),
                    scaled(color[1], tint.g),
                    scaled(color[2], tint.b),
                ];
            }
            PackedVertex {
                color,
                ..PackedVertex::default()
            }
        })
        .collect();
    PackedVertices { vertices }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bt_assets::model::N64Vertex;

    fn list(colors: &[([u8; 3], u16)]) -> VertexList {
        let mut bytes = vec![0; 0x18 + 16 * colors.len()];
        bytes[0x16..0x18].copy_from_slice(&((2 * colors.len()) as u16).to_be_bytes());
        for (i, (color, flags)) in colors.iter().enumerate() {
            N64Vertex {
                position: [0; 3],
                flags: *flags,
                texture: [0; 2],
                color: [color[0], color[1], color[2], 9],
            }
            .write_to(&mut bytes[0x18 + 16 * i..]);
        }
        VertexList::parse(&bytes).unwrap()
    }

    #[test]
    fn without_palette_and_tint_the_colours_are_copied() {
        let packed = pack_vertices(&list(&[([1, 2, 3], 0xFFFF)]), None, None);
        assert_eq!(
            packed.vertices(),
            [PackedVertex {
                color: [1, 2, 3],
                ..PackedVertex::default()
            }]
        );
        assert_eq!(packed.to_bytes(), [0, 0, 0, 0, 0, 0, 1, 2, 3, 0]);
    }

    #[test]
    fn a_white_tint_changes_nothing() {
        let tint = IntRgb::new(255, 255, 255);
        let packed = pack_vertices(&list(&[([200, 100, 50], 0)]), None, Some(&tint));
        assert_eq!(packed.vertices()[0].color, [200, 100, 50]);
    }

    #[test]
    fn the_palette_entry_is_the_masked_flags_and_the_tint_follows() {
        let mut entries = [0u32; 512];
        entries[0x1FF] = 0x0000_8000 | 0x0080_0000 | 0x0000_0040;
        let mut reader = PaletteEntries(&entries);
        let tint = IntRgb::new(128, 256, 0);
        let packed = pack_vertices(
            &list(&[([200, 100, 50], 0xFFFF)]),
            Some(&mut reader),
            Some(&tint),
        );
        // palette: r = 0x40, g = 0x80, b = 0x80
        // r = 200 * 64 >> 8 = 50, then * 128 >> 8 = 25
        // g = 100 * 128 >> 8 = 50, then * 256 >> 8 = 50
        // b = 50 * 128 >> 8 = 25, then * 0 = 0
        assert_eq!(packed.vertices()[0].color, [25, 50, 0]);
    }

    #[test]
    fn a_factor_above_the_byte_range_keeps_the_low_byte() {
        let tint = IntRgb::new(512, -256, 300);
        let packed = pack_vertices(&list(&[([200, 100, 50], 0)]), None, Some(&tint));
        // 200 * 512 >> 8 = 400 -> 144; 100 * -256 >> 8 = -100 -> 156; 50 * 300 >> 8 = 58
        assert_eq!(packed.vertices()[0].color, [144, 156, 58]);
    }
}
