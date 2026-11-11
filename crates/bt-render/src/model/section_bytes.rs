//! Bounds-checked big-endian reads for the parsers of the model sections that
//! live in `bt_render::model` (skinning, morph targets, texture shift).
//!
//! Not original functions. The original reads these sections through
//! pointers and does not check where they end; the parsers read through
//! [`SectionBytes`] and report [`ModelError::TooShort`] where the original
//! would read whatever follows the section in memory.

use bt_assets::model::ModelError;

/// The bytes of a section, from its first byte to the end of the file.
#[derive(Debug, Clone, Copy)]
pub(super) struct SectionBytes<'a>(pub(super) &'a [u8]);

impl SectionBytes<'_> {
    fn array<const N: usize>(&self, at: usize) -> Result<[u8; N], ModelError> {
        self.0
            .get(at..at + N)
            .map(|bytes| std::array::from_fn(|i| bytes[i]))
            .ok_or(ModelError::TooShort {
                needed: at + N,
                available: self.0.len(),
            })
    }

    /// The byte at `at`.
    pub(super) fn u8(&self, at: usize) -> Result<u8, ModelError> {
        Ok(self.array::<1>(at)?[0])
    }

    /// The signed byte at `at`.
    pub(super) fn i8(&self, at: usize) -> Result<i8, ModelError> {
        Ok(self.u8(at)? as i8)
    }

    /// The signed halfword at `at`.
    pub(super) fn i16(&self, at: usize) -> Result<i16, ModelError> {
        Ok(i16::from_be_bytes(self.array(at)?))
    }

    /// The unsigned halfword at `at`.
    pub(super) fn u16(&self, at: usize) -> Result<u16, ModelError> {
        Ok(u16::from_be_bytes(self.array(at)?))
    }

    /// The signed word at `at`.
    pub(super) fn i32(&self, at: usize) -> Result<i32, ModelError> {
        Ok(i32::from_be_bytes(self.array(at)?))
    }

    /// The float at `at`.
    pub(super) fn f32(&self, at: usize) -> Result<f32, ModelError> {
        Ok(f32::from_bits(u32::from_be_bytes(self.array(at)?)))
    }
}
