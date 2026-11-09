//! The vertex-normal section of a model.
//!
//! Ported from `overlays/db/vtxnormal.c` (the overlay `dbvtxnormal`, 3
//! functions). Used by `gl/id` to deform and relight the groups of the
//! map-mesh effects.
//!
//! # What the original does
//!
//! A model's normals are an array of four bytes per vertex, in the order of
//! the vertex list. The overlay returns the address of the normal of vertex n,
//! frees a copy of the array, and makes a heap copy of the model's array,
//! sized by the model's vertex count.
//!
//! # Shape of the port
//!
//! [`VertexNormals`] owns the entries; [`VertexNormals::of_model`] is the
//! copy, and dropping the value is the free.
//!
//! # Equivalence decisions
//!
//! * **The copy is an owned value** (D-20). The original allocates the block
//!   with `heap_alloc` and copies the section into it with `aligned4_memcpy`.
//!   The oracle serves the allocation itself and compares the block's bytes.
//! * **The address of an entry** is the base address plus four times the
//!   index, in 32-bit arithmetic. The port has no base address: it gives the
//!   offset of the entry ([`VertexNormals::entry_offset`]), and the oracle's
//!   adapter adds the base.
//! * **The missing argument.** `dbvtxnormal_entrypoint_2` calls
//!   `func_800B2840` with no argument in the C; the code passes the model it
//!   was given (category D of the findings report). The port reads the vertex
//!   count of the model's own vertex list.
//! * **The copy reads past a short section.** The original copies four bytes
//!   per vertex from the normal section, wherever the file ends; the port
//!   returns [`ModelError::TooShort`] when the file ends first. A model
//!   without normals gives [`ModelError::MissingSection`]; the original reads
//!   from address 0.
//!
//! # Findings
//!
//! See `reports/porting/bt_assets/model.md`.

use super::{Model, ModelError, Section};

/// A model's vertex normals: four bytes per vertex.
///
/// The bytes are an x, y and z component and one more byte; the render wave
/// decides how to read them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VertexNormals {
    entries: Vec<[u8; 4]>,
}

impl VertexNormals {
    /// The size of an entry in the file.
    pub const ENTRY_SIZE: usize = 4;

    /// The offset of the entry of vertex `index` from the start of the array:
    /// four times the index, with the 32-bit wrap of the original.
    #[doc(alias = "dbvtxnormal_entrypoint_0")]
    pub fn entry_offset(index: i32) -> i32 {
        index.wrapping_mul(Self::ENTRY_SIZE as i32)
    }

    /// A copy of the model's normals: one entry for each vertex of its vertex
    /// list.
    ///
    /// This is `dbvtxnormal_entrypoint_2`; no caller in the game (decomp
    /// `dd255b2`). Freeing the copy (`dbvtxnormal_entrypoint_1`, no caller
    /// either) is dropping it.
    ///
    /// # Errors
    ///
    /// If the model has no normal section, or the file ends before the
    /// entries do.
    ///
    /// # Panics
    ///
    /// If the file ends before the vertex list's count word.
    #[doc(alias = "dbvtxnormal_entrypoint_2")]
    #[doc(alias = "dbvtxnormal_entrypoint_1")]
    pub fn of_model(model: &Model) -> Result<VertexNormals, ModelError> {
        let count = usize::try_from(model.vertex_count()).unwrap_or(0);
        let start = model
            .section_offset(Section::VertexNormals)
            .ok_or(ModelError::MissingSection)? as usize;
        let bytes = model.as_bytes();
        let end = start + count * Self::ENTRY_SIZE;
        let section = bytes.get(start..end).ok_or(ModelError::TooShort {
            needed: end,
            available: bytes.len(),
        })?;
        Ok(VertexNormals {
            entries: section
                .chunks_exact(Self::ENTRY_SIZE)
                .map(|entry| [entry[0], entry[1], entry[2], entry[3]])
                .collect(),
        })
    }

    /// The entries, one per vertex.
    pub fn entries(&self) -> &[[u8; 4]] {
        &self.entries
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn entry_offset_wraps() {
        assert_eq!(VertexNormals::entry_offset(3), 12);
        assert_eq!(VertexNormals::entry_offset(-1), -4);
        assert_eq!(VertexNormals::entry_offset(0x4000_0000), 0);
    }

    #[test]
    fn copies_one_entry_per_vertex() {
        let mut bytes = vec![0u8; 0xA0];
        // The vertex list at 0x4C holds two vertices (count word 4); the
        // normals start at 0x80.
        bytes[0x10..0x14].copy_from_slice(&0x4Cu32.to_be_bytes());
        bytes[0x4C + 0x16..0x4C + 0x18].copy_from_slice(&4u16.to_be_bytes());
        bytes[0x38..0x3C].copy_from_slice(&0x80u32.to_be_bytes());
        for i in 0..8 {
            bytes[0x80 + i] = 0x10 + i as u8;
        }
        let model = Model::new(bytes);
        let normals = VertexNormals::of_model(&model).unwrap();
        assert_eq!(
            normals.entries(),
            &[[0x10, 0x11, 0x12, 0x13], [0x14, 0x15, 0x16, 0x17]]
        );
    }

    #[test]
    fn a_model_without_normals_is_refused() {
        let model = Model::new(vec![0u8; 0x80]);
        assert_eq!(
            VertexNormals::of_model(&model),
            Err(ModelError::MissingSection)
        );
    }
}
