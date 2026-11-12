//! Planar texture-coordinate projection: the records of a model's "shift"
//! section project vertices onto a plane around a moving point and write the
//! result as their texture coordinates.
//!
//! Ported from `overlays/db/shift.c` (decomp `dd255b2`), all 3 functions. No
//! other code of the decomp calls them (the purpose, a scrolling or shifted
//! texture such as a light spot, is inferred from the arithmetic; category Q
//! of the findings report).
//!
//! | Original | Rust |
//! |---|---|
//! | `func_80800000_dbshift` | [`project_onto_axes`] |
//! | `dbshift_entrypoint_0` | [`ShiftSection::record_count`] |
//! | `dbshift_entrypoint_1` | [`ShiftSection::project_record`] |
//!
//! # The data
//!
//! The section is a word that counts the records, then the records one after
//! the other. A record is two 2D axis vectors (at `+0` and `+8`), two scale
//! floats (`+0x10`, `+0x14`), the index of the first vertex it covers (`+0x18`)
//! and the number of vertices (`+0x1A`) as halfwords, and then one 2D vector
//! for each vertex (from `+0x1C`, 8 bytes each). [`ShiftSection::parse`] reads
//! them into [`ShiftRecord`]s. The section is ROM content: it is an argument.
//!
//! # Equivalence decisions
//!
//! - **The record walk.** The original finds record `n` by adding up the sizes
//!   of the records before it (`0x1C` plus eight times the vertex count). The
//!   parser walks the same way once; a record index outside `0..count` writes
//!   nothing, as in the original.
//! - **The vertex list** is the model's [`VertexList`]; the original adds
//!   `first_vertex * 16` to the address of its first vertex (`func_800B2190`)
//!   and writes the two texture halfwords of the following `count` vertices.
//!   A vertex outside the list is written past it in the original; the port
//!   panics (a bug of the game, latent: the section of a valid model names
//!   the vertices of its own list).
//! - **The texture coordinates** are `(int)` conversions of a float, stored
//!   into halfwords: [`truncate_to_i32`] and then the low 16 bits. A projection
//!   that overflows or divides by zero (two parallel axes) stops the game in
//!   the original and panics here.
//! - **The moving point** is passed by the original as an `s32` that holds
//!   the address of two floats; the port takes the [`Vec2`] (category D).
//! - **Negative counts.** The original advances by the count as read, so a
//!   negative count moves backwards. The parser refuses it
//!   ([`ModelError::NegativeCount`]).

use bt_assets::model::{ModelError, VertexList};
use bt_core::math::float::truncate_to_i32;
use bt_core::math::vec2::{self, Vec2};

use super::section_bytes::SectionBytes;

/// The size of a record without its vertex entries.
const RECORD_HEADER_SIZE: usize = 0x1C;
/// The size of one vertex entry (a 2D vector).
const ENTRY_SIZE: usize = 8;
/// The factor from a texture coordinate to the fixed-point halfword (5 bits of
/// fraction, and the 2 bits of the texture size).
const FIXED_POINT_SCALE: f32 = 64.0;
/// The offset subtracted from a scaled coordinate before it is converted.
const HALF_TEXEL: f32 = 0.5;

/// One record of the section: a plane and the vertices projected onto it.
#[derive(Debug, Clone, PartialEq)]
pub struct ShiftRecord {
    /// The first axis of the plane (at `+0`).
    pub axis_u: Vec2,
    /// The second axis of the plane (at `+8`).
    pub axis_v: Vec2,
    /// The scale of the first coordinate (at `+0x10`).
    pub scale_u: f32,
    /// The scale of the second coordinate (at `+0x14`).
    pub scale_v: f32,
    /// The index of the first vertex of the model's list the record covers.
    pub first_vertex: i16,
    /// The origin of each vertex on the plane, in the order of the vertices.
    pub entries: Vec<Vec2>,
}

/// A model's texture-shift section.
#[derive(Debug, Clone, PartialEq)]
pub struct ShiftSection {
    record_count: i32,
    records: Vec<ShiftRecord>,
}

impl ShiftSection {
    /// Reads the section from the bytes that start at it. The bytes may
    /// continue past the section.
    ///
    /// # Errors
    ///
    /// If a vertex count is negative or the bytes end before a record does.
    /// A record count that is not positive gives a section without records.
    pub fn parse(bytes: &[u8]) -> Result<ShiftSection, ModelError> {
        let bytes = SectionBytes(bytes);
        let record_count = bytes.i32(0)?;
        let mut records = Vec::new();
        let mut at = 4;
        for _ in 0..record_count.max(0) {
            let count =
                usize::try_from(bytes.i16(at + 0x1A)?).map_err(|_| ModelError::NegativeCount)?;
            let vector = |at: usize| -> Result<Vec2, ModelError> {
                Ok(Vec2::new(bytes.f32(at)?, bytes.f32(at + 4)?))
            };
            let entries = (0..count)
                .map(|i| vector(at + RECORD_HEADER_SIZE + i * ENTRY_SIZE))
                .collect::<Result<_, _>>()?;
            records.push(ShiftRecord {
                axis_u: vector(at)?,
                axis_v: vector(at + 8)?,
                scale_u: bytes.f32(at + 0x10)?,
                scale_v: bytes.f32(at + 0x14)?,
                first_vertex: bytes.i16(at + 0x18)?,
                entries,
            });
            at += RECORD_HEADER_SIZE + count * ENTRY_SIZE;
        }
        Ok(ShiftSection {
            record_count,
            records,
        })
    }

    /// The records.
    pub fn records(&self) -> &[ShiftRecord] {
        &self.records
    }

    /// The number of records, as the first word of the section holds it.
    #[doc(alias = "dbshift_entrypoint_0")]
    pub fn record_count(&self) -> i32 {
        self.record_count
    }

    /// Writes the texture coordinates of the vertices record `record_index`
    /// covers: for each, its entry projected onto the record's plane relative
    /// to `point`, scaled, offset by half a texel and converted to the
    /// fixed-point halfwords. Does nothing for an index outside the records.
    ///
    /// # Panics
    ///
    /// If a vertex the record covers is not in the list, or a coordinate
    /// cannot be converted (see the module documentation).
    #[doc(alias = "dbshift_entrypoint_1")]
    pub fn project_record(&self, record_index: i32, vertices: &mut VertexList, point: &Vec2) {
        // The records are as many as a positive count says.
        let Some(record) = usize::try_from(record_index)
            .ok()
            .and_then(|index| self.records.get(index))
        else {
            return;
        };
        let first = i32::from(record.first_vertex);
        for (i, entry) in record.entries.iter().enumerate() {
            let st = project_onto_axes(entry, &record.axis_u, point, &record.axis_v);
            let index = usize::try_from(first + i as i32).expect("a vertex of the list");
            let vertex = &mut vertices.vertices_mut()[index];
            vertex.texture[0] =
                truncate_to_i32((-st.x * record.scale_u - HALF_TEXEL) * FIXED_POINT_SCALE) as i16;
            vertex.texture[1] =
                truncate_to_i32((st.y * record.scale_v - HALF_TEXEL) * FIXED_POINT_SCALE) as i16;
        }
    }
}

/// The coordinates of `point` along the two axes of a plane through `entry`:
/// the 2D cross products of the offset with each axis, over the cross product
/// of the axes.
///
/// The first coordinate is the offset's cross product with `axis_v`, the
/// second its cross product with `axis_u`, as the original computes them.
#[doc(alias = "func_80800000_dbshift")]
pub fn project_onto_axes(entry: &Vec2, axis_u: &Vec2, point: &Vec2, axis_v: &Vec2) -> Vec2 {
    let denominator = vec2::cross(axis_u, axis_v);
    let mut offset = Vec2::ZERO;
    vec2::subtract(&mut offset, point, entry);
    Vec2::new(
        vec2::cross(&offset, axis_v) / denominator,
        vec2::cross(&offset, axis_u) / denominator,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A record: the scale, the first vertex and the entries.
    type TestRecord<'a> = (f32, i16, &'a [(f32, f32)]);

    fn section(records: &[TestRecord]) -> Vec<u8> {
        let mut bytes = (records.len() as i32).to_be_bytes().to_vec();
        for (scale, first, entries) in records {
            // The axes (1, 0) and (0, 1), then the two scales.
            for value in [1.0f32, 0.0, 0.0, 1.0, *scale, *scale] {
                bytes.extend(value.to_bits().to_be_bytes());
            }
            bytes.extend(first.to_be_bytes());
            bytes.extend((entries.len() as i16).to_be_bytes());
            for (x, y) in entries.iter() {
                for value in [x, y] {
                    bytes.extend(value.to_bits().to_be_bytes());
                }
            }
        }
        bytes
    }

    fn list(count: usize) -> VertexList {
        let mut bytes = vec![0; 0x18 + 16 * count];
        bytes[0x16..0x18].copy_from_slice(&((2 * count) as u16).to_be_bytes());
        VertexList::parse(&bytes).unwrap()
    }

    #[test]
    fn the_axes_of_the_identity_plane_give_the_offset_back() {
        let st = project_onto_axes(
            &Vec2::new(1.0, 2.0),
            &Vec2::new(1.0, 0.0),
            &Vec2::new(4.0, 7.0),
            &Vec2::new(0.0, 1.0),
        );
        // offset (3, 5): cross(offset, v) = 3, cross(offset, u) = -5
        assert_eq!(st, Vec2::new(3.0, -5.0));
    }

    fn to_halfword(value: f32) -> i16 {
        let converted = truncate_to_i32(value);
        converted as i16
    }

    #[test]
    fn a_record_writes_the_texture_of_its_vertices() {
        let bytes = section(&[(1.0, 1, &[(0.0, 0.0), (1.0, 1.0)])]);
        let section = ShiftSection::parse(&bytes).unwrap();
        assert_eq!(section.record_count(), 1);
        let mut vertices = list(4);
        section.project_record(0, &mut vertices, &Vec2::new(2.0, 1.0));
        // The record covers vertices 1 and 2: the entries (0, 0) and (1, 1).
        let texture = |entry: Vec2| {
            let st = project_onto_axes(
                &entry,
                &Vec2::new(1.0, 0.0),
                &Vec2::new(2.0, 1.0),
                &Vec2::new(0.0, 1.0),
            );
            [
                to_halfword((-st.x - 0.5) * 64.0),
                to_halfword((st.y - 0.5) * 64.0),
            ]
        };
        assert_eq!(vertices.vertices()[0].texture, [0, 0]);
        assert_eq!(vertices.vertices()[1].texture, texture(Vec2::new(0.0, 0.0)));
        assert_eq!(vertices.vertices()[2].texture, texture(Vec2::new(1.0, 1.0)));
        assert_eq!(vertices.vertices()[3].texture, [0, 0]);
    }

    #[test]
    fn an_index_outside_the_records_does_nothing() {
        let bytes = section(&[(1.0, 0, &[(0.0, 0.0)])]);
        let section = ShiftSection::parse(&bytes).unwrap();
        let mut vertices = list(1);
        section.project_record(-1, &mut vertices, &Vec2::new(5.0, 5.0));
        section.project_record(1, &mut vertices, &Vec2::new(5.0, 5.0));
        assert_eq!(vertices.vertices()[0].texture, [0, 0]);
    }

    #[test]
    fn a_negative_count_is_refused() {
        let mut bytes = section(&[(1.0, 0, &[])]);
        bytes[4 + 0x1A] = 0xFF;
        bytes[4 + 0x1B] = 0xFF;
        assert_eq!(ShiftSection::parse(&bytes), Err(ModelError::NegativeCount));
    }
}
