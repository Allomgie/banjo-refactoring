//! The colour tints of a vertex list: scale the colours of a list by a tint,
//! set them to one colour, or recolour them from a palette, and write them
//! back to memory for the RDP.
//!
//! Ported from `core2/1E8A670.c`, the 3 functions the mapping gives to
//! `bt_render::model` (the other functions of the TU are the vertex-list
//! accessors of `bt_assets::model` and the hitbox tests of
//! `bt_game::subsystems::collision`).
//!
//! | Original | Rust |
//! |---|---|
//! | `func_800B2464` | [`tint_vertex_colors`] |
//! | `func_800B2540` | [`set_vertex_colors`] |
//! | `func_800B25D8` | [`recolor_from_palette`] |
//!
//! # Equivalence decisions
//!
//! - **Lists are [`VertexList`]s.** The original takes the address of a list
//!   (`u8 *`, or a local struct view) and works on the vertices at `+0x18`;
//!   the number of vertices is the list's count word halved. The functions
//!   write the first three colour bytes of each vertex of the destination
//!   list; the alpha byte stays.
//! - **The cache write-back** (`osWritebackDCache` of the vertices, so that
//!   the RDP reads the new colours) has no effect on a host; the port calls
//!   [`VertexTintEnvironment::write_back_vertices`] where the original calls
//!   it, so that the call's place and its size are compared. `func_800B2464`
//!   skips everything, the write-back included, for a tint of (255, 255, 255).
//! - **The palette** comes from the `db` overlay (`_dbpalette_entrypoint_0`,
//!   not ported): [`VertexTintEnvironment::palette_color`], asked once per
//!   vertex with the palette id and the vertex's flags word masked with
//!   `0x1FF`, in vertex order.
//! - **Arithmetic on the channels.** `func_800B2464` and `func_800B25D8` store
//!   `(source channel * tint) >> 8` as a byte: the product of the byte and the
//!   `i32` tint (wrapping like the machine's `int`), shifted arithmetically,
//!   keeps its low eight bits. `func_800B2540` stores the low eight bits of
//!   each channel of the colour.
//! - **The source list** is read at the same indices as the destination; the
//!   original assumes it has at least as many vertices, and the port panics
//!   if it has fewer (category A).
//! - **The vertex colours as normals.** A vertex list whose vertices carry
//!   normals instead of colours is not tinted by the game; the functions do
//!   not check.

use bt_assets::model::{N64Vertex, VertexList};
use bt_core::math::color::IntRgb;

/// The mask of the flags word that `func_800B25D8` takes as the palette index.
pub const PALETTE_INDEX_MASK: u16 = 0x1FF;

/// What the tint functions ask of the platform and the `db` overlay.
pub trait VertexTintEnvironment {
    /// The original's `osWritebackDCache` of the list's vertices: the number
    /// of bytes is 16 times the vertex count.
    fn write_back_vertices(&mut self, bytes: usize);

    /// The original's `_dbpalette_entrypoint_0`: the colour of entry
    /// `index` of the palette `palette_id`.
    fn palette_color(&mut self, palette_id: i32, index: u16) -> IntRgb;
}

/// The destination's vertices with the source's at the same places.
///
/// # Panics
///
/// If the source list has fewer vertices than the destination.
fn with_sources<'a>(
    dst: &'a mut VertexList,
    src: &'a VertexList,
) -> impl Iterator<Item = (&'a mut N64Vertex, &'a N64Vertex)> {
    let (dst, src) = (dst.vertices_mut(), src.vertices());
    assert!(
        src.len() >= dst.len(),
        "the source has {} vertices, the destination {}",
        src.len(),
        dst.len()
    );
    dst.iter_mut().zip(src)
}

/// Writes the list's vertices back through the cache.
fn write_back(list: &VertexList, env: &mut impl VertexTintEnvironment) {
    env.write_back_vertices(list.vertices().len() * N64Vertex::SIZE);
}

/// `(source * tint) >> 8` as a byte.
fn tinted(source: u8, tint: i32) -> u8 {
    (i32::from(source).wrapping_mul(tint) >> 8) as u8
}

/// Sets the colours of the destination list to the source list's colours times
/// the tint over 256, unless the tint is (255, 255, 255), when nothing
/// happens. Writes the vertices back through the cache.
///
/// # Panics
///
/// If the source list has fewer vertices than the destination.
#[doc(alias = "func_800B2464")]
pub fn tint_vertex_colors(
    dst: &mut VertexList,
    tint: &IntRgb,
    src: &VertexList,
    env: &mut impl VertexTintEnvironment,
) {
    if tint.r == 0xFF && tint.g == 0xFF && tint.b == 0xFF {
        return;
    }
    let tint = [tint.r, tint.g, tint.b];
    for (vertex, source) in with_sources(dst, src) {
        for ((out, &channel), tint) in vertex.color.iter_mut().zip(&source.color).zip(tint) {
            *out = tinted(channel, tint);
        }
    }
    write_back(dst, env);
}

/// Sets the colours of every vertex of the list to `rgb` (each channel keeps
/// its low eight bits). Writes the vertices back through the cache.
#[doc(alias = "func_800B2540")]
pub fn set_vertex_colors(
    list: &mut VertexList,
    rgb: &IntRgb,
    env: &mut impl VertexTintEnvironment,
) {
    for vertex in list.vertices_mut() {
        vertex.color[0] = rgb.r as u8;
        vertex.color[1] = rgb.g as u8;
        vertex.color[2] = rgb.b as u8;
    }
    write_back(list, env);
}

/// Sets the colours of the destination list to the source list's colours times
/// the palette colour of the source vertex over 256: the palette entry is the
/// vertex's flags word masked with [`PALETTE_INDEX_MASK`]. Writes the vertices
/// back through the cache.
///
/// # Panics
///
/// If the source list has fewer vertices than the destination.
#[doc(alias = "func_800B25D8")]
pub fn recolor_from_palette(
    dst: &mut VertexList,
    src: &VertexList,
    palette_id: i32,
    env: &mut impl VertexTintEnvironment,
) {
    for (vertex, source) in with_sources(dst, src) {
        let rgb = env.palette_color(palette_id, source.flags & PALETTE_INDEX_MASK);
        for ((out, &channel), tint) in vertex
            .color
            .iter_mut()
            .zip(&source.color)
            .zip([rgb.r, rgb.g, rgb.b])
        {
            *out = tinted(channel, tint);
        }
    }
    write_back(dst, env);
}

#[cfg(test)]
mod tests {
    use super::*;
    use bt_assets::model::N64Vertex;

    #[derive(Default)]
    struct Env {
        written_back: Vec<usize>,
        asked: Vec<(i32, u16)>,
    }

    impl VertexTintEnvironment for Env {
        fn write_back_vertices(&mut self, bytes: usize) {
            self.written_back.push(bytes);
        }
        fn palette_color(&mut self, palette_id: i32, index: u16) -> IntRgb {
            self.asked.push((palette_id, index));
            IntRgb::new(256, 128, 64)
        }
    }

    fn list(colors: &[[u8; 4]], flags: u16) -> VertexList {
        let mut bytes = vec![0; 0x18 + 16 * colors.len()];
        bytes[0x16..0x18].copy_from_slice(&((2 * colors.len()) as u16).to_be_bytes());
        for (i, color) in colors.iter().enumerate() {
            N64Vertex {
                position: [0; 3],
                flags,
                texture: [0; 2],
                color: *color,
            }
            .write_to(&mut bytes[0x18 + 16 * i..]);
        }
        VertexList::parse(&bytes).unwrap()
    }

    #[test]
    fn a_white_tint_does_nothing() {
        let mut env = Env::default();
        let mut dst = list(&[[1, 2, 3, 4]], 0);
        let src = list(&[[100, 100, 100, 100]], 0);
        tint_vertex_colors(&mut dst, &IntRgb::new(255, 255, 255), &src, &mut env);
        assert_eq!(dst.vertices()[0].color, [1, 2, 3, 4]);
        assert!(env.written_back.is_empty());
    }

    #[test]
    fn a_tint_scales_the_source_colours() {
        let mut env = Env::default();
        let mut dst = list(&[[1, 2, 3, 4]; 2], 0);
        let src = list(&[[200, 100, 50, 9]; 2], 0);
        tint_vertex_colors(&mut dst, &IntRgb::new(128, 256, 64), &src, &mut env);
        assert_eq!(dst.vertices()[1].color, [100, 100, 12, 4]);
        assert_eq!(env.written_back, [32]);
    }

    #[test]
    fn colours_are_set_to_the_low_bytes() {
        let mut env = Env::default();
        let mut dst = list(&[[1, 2, 3, 4]], 0);
        set_vertex_colors(&mut dst, &IntRgb::new(300, -1, 7), &mut env);
        assert_eq!(dst.vertices()[0].color, [44, 255, 7, 4]);
        assert_eq!(env.written_back, [16]);
    }

    #[test]
    fn the_palette_entry_is_the_masked_flags() {
        let mut env = Env::default();
        let mut dst = list(&[[0; 4]], 0);
        let src = list(&[[100, 100, 100, 100]], 0xFFFF);
        recolor_from_palette(&mut dst, &src, 5, &mut env);
        assert_eq!(env.asked, [(5, 0x1FF)]);
        assert_eq!(dst.vertices()[0].color, [100, 50, 25, 0]);
    }
}
