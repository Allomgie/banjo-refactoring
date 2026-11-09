//! The `vpl` records of a model, and the copy of a module's vertices.
//!
//! Ported from `overlays/db/vpl.c` (the overlay `dbvpl`, 2 functions). The
//! map model asks whether a record exists (`core2/1E97EF0.c`), and the
//! visual-property module (`overlays/vp/module.c`) copies vertices with the
//! second function. What "vpl" stands for is not known; the records feed the
//! map-mesh effects (ARCHITECTURE Q-5).
//!
//! # What the original does
//!
//! The first function reads a count at `+0x2C` of the model and then that many
//! offsets from `+0x30`; each offset leads to a record that starts with a word,
//! its id. It returns the address of the first record with the id it was
//! given, or 0. The second function walks a vertex list (the `module`): for
//! every vertex whose index is not the sentinel `0x7FFF` it scales the colour,
//! copies the vertex into the map vertex buffer at its index, and tags the
//! copy with the vertex's own position in the list.
//!
//! # Shape of the port
//!
//! [`find_record`] returns the offset of the record. [`copy_vertices_to_map`]
//! works on a parsed [`VertexList`] and a slice of [`N64Vertex`].
//!
//! # Equivalence decisions
//!
//! * **The tint scales the module in place.** The original multiplies the
//!   source vertex's colour before copying it and leaves the scaled colour in
//!   the module's list; the port does the same to the list it is given. The
//!   scale, for red, green and blue (alpha is left alone), is `(colour * tint) >> 8` in `int`, stored in a byte. A tint of
//!   `255` in all three channels skips the scaling.
//! * **The first argument is unused** (the `fx_data` the overlay's caller
//!   passes); the port omits it.
//! * **The buffer index is checked by Rust.** The original writes at the
//!   vertex's index into a buffer of any size; the port panics when the index
//!   is outside the slice. The index has 15 bits and the sentinel is skipped,
//!   so a buffer of `0x7FFF` vertices is always large enough.
//! * **Records outside the file.** The original reads wherever the offsets
//!   point; [`find_record`] panics when the file ends first. A count of 0 (the
//!   case in every model of the ROM, see the findings report) reads nothing.
//!
//! # Findings
//!
//! See `reports/porting/bt_assets/model.md`.

use super::{Model, N64Vertex, VertexList, be_u32};

/// Where the record count lies in a model.
const COUNT_OFFSET: usize = 0x2C;
/// Where the table of record offsets starts.
const TABLE_OFFSET: usize = 0x30;
/// The vertex index that marks a vertex as not to be copied.
const NO_INDEX: u16 = 0x7FFF;

/// The offset of the first record whose id is `id`, from the start of the
/// model, or `None`.
///
/// # Panics
///
/// If the file ends before a table entry or a record that the search reads.
#[doc(alias = "dbvpl_entrypoint_0")]
pub fn find_record(model: &Model, id: i32) -> Option<u32> {
    let bytes = model.as_bytes();
    let count = be_u32(bytes, COUNT_OFFSET) as i32;
    (0..count)
        .map(|i| be_u32(bytes, TABLE_OFFSET + i as usize * 4))
        .find(|&offset| be_u32(bytes, offset as usize) as i32 == id)
}

/// Copies the vertices of `module` into `map_vertices` at the index each one
/// stores, scaling their colours by `tint` first.
///
/// The copy keeps the top bit of the vertex's own flag word and replaces the
/// low 15 bits with the vertex's position in the module's list.
///
/// # Panics
///
/// If a vertex's index is outside `map_vertices`.
#[doc(alias = "dbvpl_entrypoint_1")]
pub fn copy_vertices_to_map(
    module: &mut VertexList,
    map_vertices: &mut [N64Vertex],
    tint: [i32; 3],
) {
    let scale = tint != [255, 255, 255];
    for (position, vertex) in module.vertices_mut().iter_mut().enumerate() {
        let index = vertex.flags & NO_INDEX;
        if index == NO_INDEX {
            continue;
        }
        if scale {
            for (color, factor) in vertex.color.iter_mut().zip(tint) {
                *color = (i32::from(*color).wrapping_mul(factor) >> 8) as u8;
            }
        }
        let destination = &mut map_vertices[usize::from(index)];
        *destination = *vertex;
        destination.flags = (destination.flags & 0x8000) | ((position & 0x7FFF) as u16);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn vertex(flags: u16, color: [u8; 4]) -> N64Vertex {
        N64Vertex {
            position: [1, 2, 3],
            flags,
            texture: [4, 5],
            color,
        }
    }

    #[test]
    fn finds_the_first_record_with_the_id() {
        let mut bytes = vec![0u8; 0x80];
        bytes[0x2C..0x30].copy_from_slice(&2u32.to_be_bytes());
        bytes[0x30..0x34].copy_from_slice(&0x60u32.to_be_bytes());
        bytes[0x34..0x38].copy_from_slice(&0x70u32.to_be_bytes());
        bytes[0x60..0x64].copy_from_slice(&7u32.to_be_bytes());
        bytes[0x70..0x74].copy_from_slice(&9u32.to_be_bytes());
        let model = Model::new(bytes);
        assert_eq!(find_record(&model, 9), Some(0x70));
        assert_eq!(find_record(&model, 7), Some(0x60));
        assert_eq!(find_record(&model, 8), None);
    }

    #[test]
    fn no_records_find_nothing() {
        assert_eq!(find_record(&Model::new(vec![0; 0x40]), 0), None);
    }

    #[test]
    fn copies_and_retags() {
        let mut list_bytes = vec![0u8; 0x18];
        list_bytes[0x16..0x18].copy_from_slice(&6u16.to_be_bytes());
        for v in [
            vertex(0x8002, [200, 100, 50, 77]),
            vertex(0x7FFF, [1, 2, 3, 4]),
            vertex(0x0000, [255, 255, 255, 9]),
        ] {
            let mut b = [0u8; 16];
            v.write_to(&mut b);
            list_bytes.extend_from_slice(&b);
        }
        let mut module = VertexList::parse(&list_bytes).unwrap();
        let mut map = vec![vertex(0x8000, [0; 4]); 4];
        copy_vertices_to_map(&mut module, &mut map, [128, 64, 255]);
        // N64Vertex 0 goes to slot 2: colours scaled, flag word = its own top bit
        // (0x8000) with the position 0.
        assert_eq!(map[2].color, [100, 25, 49, 77]);
        assert_eq!(map[2].flags, 0x8000);
        // N64Vertex 2 goes to slot 0 with position 2.
        assert_eq!(map[0].color, [127, 63, 254, 9]);
        assert_eq!(map[0].flags, 0x0002);
        // The module keeps the scaled colours; the sentinel vertex is untouched.
        assert_eq!(module.vertices()[0].color, [100, 25, 49, 77]);
        assert_eq!(module.vertices()[1].color, [1, 2, 3, 4]);
        assert_eq!(map[1], vertex(0x8000, [0; 4]));
    }

    #[test]
    fn full_tint_leaves_colours_alone() {
        let mut list_bytes = vec![0u8; 0x18];
        list_bytes[0x16..0x18].copy_from_slice(&2u16.to_be_bytes());
        let mut b = [0u8; 16];
        vertex(1, [10, 20, 30, 40]).write_to(&mut b);
        list_bytes.extend_from_slice(&b);
        let mut module = VertexList::parse(&list_bytes).unwrap();
        let mut map = vec![vertex(0, [0; 4]); 2];
        copy_vertices_to_map(&mut module, &mut map, [255, 255, 255]);
        assert_eq!(map[1].color, [10, 20, 30, 40]);
    }
}
