//! The light section of a map model, seen by the two map lighting stages.
//!
//! The section is the data behind the model header's word at `+0x30`
//! (`bt_assets::model::Section::Lights`, `func_800B27BC`). The game's two
//! overlays that use it, `overlays/db/light.c` (the pre-lighting at map load,
//! [`super::vertex_prelight`]) and `overlays/rt/light.c` (the cell grid of the
//! point lights, [`super::map_point_lights`]), each declare their own view of
//! it in C (`LightMesh1400`, `RtSrc`, `RtLightGrid32_80800000_rtlight` and
//! `RtLightGrid32_8080036C_rtlight`); they are one block.
//!
//! # Layout
//!
//! All numbers are big-endian, as in the file.
//!
//! | Offset | Type | Meaning |
//! |---|---|---|
//! | `0x00` | `s16[3]` | first cell of the grid, in cell units ([`LightSection::origin`]) |
//! | `0x06` | `s16[3]` | last cell of the grid, in cell units ([`LightSection::last_cell`]) |
//! | `0x0C` | `u16` | cells per row ([`LightSection::stride_y`]) |
//! | `0x0E` | `u16` | cells per layer ([`LightSection::stride_z`]) |
//! | `0x10` | `u16` | number of cells ([`LightSection::cell_count`]) |
//! | `0x12` | `s16` | edge of a cell in world units ([`LightSection::cell_size`]) |
//! | `0x14` | `s32` | number of vertex indices ([`LightSection::vertex_count`]) |
//! | `0x18` | `(u16, u16)[cell_count]` | for each cell the first record and the number of records ([`LightSection::cells`]) |
//! | after the cells | `s16[vertex_count]` | the vertex indices ([`LightSection::vertex_indices`]) |
//!
//! `overlays/db/light.c` reads the word at `0x10` as the offset of the index
//! list in units of four bytes (`LightMesh1400::offset`), which is the same
//! as the cell count: the index list starts behind the cell table.
//!
//! # Rust shape
//!
//! [`LightSection`] is a view over the bytes of the section: the file
//! (asset) content stays outside the repository and is borrowed. The bytes
//! may continue past the section, as in the model file. A section shorter
//! than what its header says is an error at [`LightSection::new`]; the original
//! would read past the file. A negative `vertex_count` (the original's `s32`)
//! is read as no indices \[A\]: the loops of both overlays do not run for it.

use std::fmt;

/// The size of the section's header.
pub const HEADER_SIZE: usize = 0x18;

/// The size of one entry of the cell table.
pub const CELL_ENTRY_SIZE: usize = 4;

/// The bytes ended before the section did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SectionTooShort {
    /// How many bytes the header says the section has.
    pub needed: usize,
    /// How many bytes were given.
    pub available: usize,
}

impl fmt::Display for SectionTooShort {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "light section needs {} bytes, {} given",
            self.needed, self.available
        )
    }
}

impl std::error::Error for SectionTooShort {}

/// The records of one cell of the grid: the index of its first record and how
/// many it has.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CellRecords {
    /// The index of the cell's first record.
    pub first: u16,
    /// The number of the cell's records.
    pub count: u16,
}

/// A view over the bytes of a model's light section.
///
/// The catalogue entry is `LightSection`; the decomp's views of it are
/// `LightMesh1400` (`overlays/db/light.c`) and `RtSrc` (`overlays/rt/light.c`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LightSection<'a> {
    bytes: &'a [u8],
}

impl<'a> LightSection<'a> {
    /// A view over the section that starts at the first byte of `bytes`.
    ///
    /// # Errors
    ///
    /// If the bytes end before the header, the cell table or the index list
    /// do.
    pub fn new(bytes: &'a [u8]) -> Result<LightSection<'a>, SectionTooShort> {
        if bytes.len() < HEADER_SIZE {
            return Err(SectionTooShort {
                needed: HEADER_SIZE,
                available: bytes.len(),
            });
        }
        let section = LightSection { bytes };
        let needed = section.index_list_offset() + 2 * section.index_count();
        if bytes.len() < needed {
            return Err(SectionTooShort {
                needed,
                available: bytes.len(),
            });
        }
        Ok(section)
    }

    fn u16_at(&self, offset: usize) -> u16 {
        u16::from_be_bytes([self.bytes[offset], self.bytes[offset + 1]])
    }

    fn i16_at(&self, offset: usize) -> i16 {
        i16::from_be_bytes([self.bytes[offset], self.bytes[offset + 1]])
    }

    /// The first cell of the grid, per axis.
    pub fn origin(&self) -> [i16; 3] {
        [self.i16_at(0), self.i16_at(2), self.i16_at(4)]
    }

    /// The last cell of the grid, per axis.
    pub fn last_cell(&self) -> [i16; 3] {
        [self.i16_at(6), self.i16_at(8), self.i16_at(0xA)]
    }

    /// Cells per row (the step from one `y` to the next).
    pub fn stride_y(&self) -> u16 {
        self.u16_at(0xC)
    }

    /// Cells per layer (the step from one `z` to the next).
    pub fn stride_z(&self) -> u16 {
        self.u16_at(0xE)
    }

    /// The number of cells.
    pub fn cell_count(&self) -> u16 {
        self.u16_at(0x10)
    }

    /// The edge of a cell in world units.
    pub fn cell_size(&self) -> i16 {
        self.i16_at(0x12)
    }

    /// The number of vertex indices, as the signed word of the file.
    pub fn vertex_count(&self) -> i32 {
        i32::from_be_bytes([
            self.bytes[0x14],
            self.bytes[0x15],
            self.bytes[0x16],
            self.bytes[0x17],
        ])
    }

    /// The cells in the order of the file: the first record and the number
    /// of records of each.
    pub fn cells(&self) -> impl Iterator<Item = CellRecords> + '_ {
        (0..usize::from(self.cell_count())).map(move |index| {
            let at = HEADER_SIZE + index * CELL_ENTRY_SIZE;
            CellRecords {
                first: self.u16_at(at),
                count: self.u16_at(at + 2),
            }
        })
    }

    /// Where the index list starts, from the start of the section.
    pub fn index_list_offset(&self) -> usize {
        HEADER_SIZE + usize::from(self.cell_count()) * CELL_ENTRY_SIZE
    }

    fn index_count(&self) -> usize {
        usize::try_from(self.vertex_count()).unwrap_or(0)
    }

    /// The vertex indices, in the order of the file. The original reads them
    /// as `s16`.
    pub fn vertex_indices(&self) -> impl Iterator<Item = i16> + '_ {
        let start = self.index_list_offset();
        (0..self.index_count()).map(move |i| self.i16_at(start + 2 * i))
    }
}

/// The index of a vertex in the model's vertex slice, from its `s16` index.
///
/// # Panics
///
/// For a negative index, where the original reads before the vertex list
/// (the map data never holds one).
pub(super) fn vertex_slot(index: i16) -> usize {
    usize::try_from(index).unwrap_or_else(|_| panic!("negative vertex index {index}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn section(cells: &[(u16, u16)], indices: &[i16]) -> Vec<u8> {
        let mut bytes = vec![0u8; HEADER_SIZE];
        for (i, v) in [-1i16, 2, 3, 4, 5, 6].iter().enumerate() {
            bytes[2 * i..2 * i + 2].copy_from_slice(&v.to_be_bytes());
        }
        bytes[0xC..0xE].copy_from_slice(&7u16.to_be_bytes());
        bytes[0xE..0x10].copy_from_slice(&9u16.to_be_bytes());
        bytes[0x10..0x12].copy_from_slice(&(cells.len() as u16).to_be_bytes());
        bytes[0x12..0x14].copy_from_slice(&64i16.to_be_bytes());
        bytes[0x14..0x18].copy_from_slice(&(indices.len() as i32).to_be_bytes());
        for (first, count) in cells {
            bytes.extend_from_slice(&first.to_be_bytes());
            bytes.extend_from_slice(&count.to_be_bytes());
        }
        for index in indices {
            bytes.extend_from_slice(&index.to_be_bytes());
        }
        bytes
    }

    #[test]
    fn reads_the_header_the_cells_and_the_indices() {
        let bytes = section(&[(0, 2), (2, 1)], &[10, -3, 7]);
        let s = LightSection::new(&bytes).unwrap();
        assert_eq!(s.origin(), [-1, 2, 3]);
        assert_eq!(s.last_cell(), [4, 5, 6]);
        assert_eq!((s.stride_y(), s.stride_z()), (7, 9));
        assert_eq!(
            (s.cell_count(), s.cell_size(), s.vertex_count()),
            (2, 64, 3)
        );
        assert_eq!(s.cells().nth(1), Some(CellRecords { first: 2, count: 1 }));
        assert_eq!(s.index_list_offset(), 0x20);
        assert_eq!(s.vertex_indices().collect::<Vec<_>>(), [10, -3, 7]);
    }

    #[test]
    fn a_short_section_is_an_error() {
        let mut bytes = section(&[(0, 2)], &[1, 2]);
        bytes.pop();
        assert!(LightSection::new(&bytes).is_err());
        assert!(LightSection::new(&bytes[..4]).is_err());
    }

    #[test]
    fn a_negative_count_is_no_indices() {
        let mut bytes = section(&[], &[]);
        bytes[0x14..0x18].copy_from_slice(&(-5i32).to_be_bytes());
        let s = LightSection::new(&bytes).unwrap();
        assert_eq!(s.vertex_indices().count(), 0);
    }
}
