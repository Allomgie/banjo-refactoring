//! The textures of a model: the list in a model's texture section, and loading
//! every texture it names.
//!
//! Ported from `overlays/db/tex.c` (both functions, `dbtex_entrypoint_0` and
//! `dbtex_entrypoint_1`). The map, the map sections and the sky call it with
//! the texture section of their model (`Model::texture_section_offset` of
//! `bt_assets::model` finds it) when they load, and free the result when they
//! unload.
//!
//! | Original | Rust |
//! |---|---|
//! | `dbtex_entrypoint_0` | [`ModelTextures::load`] |
//! | `dbtex_entrypoint_1` | [`free`] |
//!
//! # The texture section
//!
//! The section starts with a header of eight bytes, big-endian: the number of
//! bytes the loaded textures take altogether (a word), the number of
//! entries (a halfword) and a halfword of flags. The entries follow, eight
//! bytes each: the texture's asset number (a word) and a second word that this
//! function only copies. A section whose flags lack [`LOAD_TEXTURES_FLAG`]
//! (0x100) has nothing to load. The texture assets are
//! [`TEXTURE_ASSET_BASE`] plus the asset number.
//!
//! # What the original builds
//!
//! One heap block of the declared texture bytes plus the header and the
//! entries, which starts with a copy of the header and the entries; every
//! texture is then inflated into the block behind them, one after the other,
//! each placed after the previous one by the size of the previous inflate
//! (the size the header of the compressed asset announces: the inflated size
//! in units of 16 bytes, rounded up). The model renderer (a later wave) reads
//! the textures from this block.
//!
//! # Equivalence decisions
//!
//! * **A list instead of a packed block.** [`ModelTextures`] holds the header
//!   fields, the entries and one buffer per texture. The buffer of a texture
//!   has the size the original advances by, so [`ModelTextures::packed_block`]
//!   rebuilds the original's block byte for byte (the oracle compares it).
//! * **The asset base is a named constant**, [`TEXTURE_ASSET_BASE`].
//! * **Inflating goes through the slot table's synchronous load**
//!   (`func_800E6950`, [`SlotTable::load_inflated`]), which also sets the size
//!   of the last loaded asset that the original reads back
//!   (`func_800D5944`).
//! * **Bytes behind a texture.** The C code does not clear the block it
//!   allocates, so the bytes between the end of an inflated texture and the
//!   next one hold whatever the heap held; the port's are zero (assumption A:
//!   nothing reads them; the texture is as large as the announced size says).
//! * **A section that declares too little.** If the textures take more than
//!   the header declares, the original writes past the end of its block; the
//!   port's [`ModelTextures::packed_block`] panics ("undefined in the port").
//!   The ROM test of this crate checks that no model of the game does.
//! * **A negative entry count** is a corrupt header: the original copies a
//!   negative size. The port stops ("undefined in the port").
//!
//! # Findings
//!
//! See `reports/porting/bt_assets/texture/model_textures.md`.

use bt_rom::read::RomSource;

use crate::cache::{AssetData, SlotTable};

/// The asset number of the first texture asset: a texture entry's number is
/// added to it.
pub const TEXTURE_ASSET_BASE: i32 = 0x1EF6;

/// The flag in the header that says the section has textures to load.
pub const LOAD_TEXTURES_FLAG: i16 = 0x100;

/// The bytes of the header before the entries.
pub const HEADER_SIZE: usize = 8;

/// The bytes of one entry.
pub const ENTRY_SIZE: usize = 8;

/// One entry of the texture list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TextureEntry {
    /// The texture's asset number, relative to [`TEXTURE_ASSET_BASE`].
    pub asset_number: i32,
    /// The second word of the entry. This function copies it and never reads
    /// it; the model renderer (a later wave) uses it.
    pub renderer_word: i32,
}

/// The textures of one model, loaded: the header, the entries and the
/// inflated textures in the order of the entries.
#[derive(Clone, Debug)]
pub struct ModelTextures {
    /// The bytes the loaded textures take altogether, as the header declares.
    pub declared_texture_bytes: i32,
    /// The header's flags.
    pub flags: i16,
    /// The entries of the list.
    pub entries: Vec<TextureEntry>,
    /// The inflated texture of each entry, the size the original advances by
    /// after it.
    pub textures: Vec<AssetData>,
}

fn be_i32(bytes: &[u8], at: usize) -> i32 {
    i32::from_be_bytes([bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]])
}

fn be_i16(bytes: &[u8], at: usize) -> i16 {
    i16::from_be_bytes([bytes[at], bytes[at + 1]])
}

impl ModelTextures {
    /// Loads the textures a model's texture section lists
    /// (`dbtex_entrypoint_0`): none if there is no section or its flags lack
    /// [`LOAD_TEXTURES_FLAG`].
    ///
    /// `header` is the section, from its first byte to at least the end of
    /// the last entry.
    ///
    /// # Panics
    ///
    /// If the entry count is negative or the section is shorter than the
    /// header and the entries say.
    #[doc(alias = "dbtex_entrypoint_0")]
    pub fn load(
        slots: &mut SlotTable,
        rom: &impl RomSource,
        header: Option<&[u8]>,
    ) -> Option<ModelTextures> {
        let header = header?;
        let flags = be_i16(header, 6);
        if flags & LOAD_TEXTURES_FLAG == 0 {
            return None;
        }
        let count = usize::try_from(be_i16(header, 4))
            .expect("undefined in the port: a negative texture count");
        let entries: Vec<TextureEntry> = (0..count)
            .map(|i| TextureEntry {
                asset_number: be_i32(header, HEADER_SIZE + ENTRY_SIZE * i),
                renderer_word: be_i32(header, HEADER_SIZE + ENTRY_SIZE * i + 4),
            })
            .collect();
        let textures = entries
            .iter()
            .map(|entry| {
                slots.load_inflated(rom, entry.asset_number.wrapping_add(TEXTURE_ASSET_BASE))
            })
            .collect();
        Some(ModelTextures {
            declared_texture_bytes: be_i32(header, 0),
            flags,
            entries,
            textures,
        })
    }

    /// The bytes of the original's heap block: the header and the entries,
    /// then the textures one after the other, in a block of the declared
    /// size plus the header and entries.
    ///
    /// # Panics
    ///
    /// If the textures do not fit the declared size (the original then writes
    /// beyond its block).
    pub fn packed_block(&self) -> Vec<u8> {
        let header_size = HEADER_SIZE + ENTRY_SIZE * self.entries.len();
        let size = usize::try_from(i64::from(self.declared_texture_bytes) + header_size as i64)
            .expect("undefined in the port: a negative block size");
        let mut block = vec![0u8; size];
        block[..4].copy_from_slice(&self.declared_texture_bytes.to_be_bytes());
        block[4..6].copy_from_slice(&(self.entries.len() as i16).to_be_bytes());
        block[6..8].copy_from_slice(&self.flags.to_be_bytes());
        for (i, entry) in self.entries.iter().enumerate() {
            let at = HEADER_SIZE + ENTRY_SIZE * i;
            block[at..at + 4].copy_from_slice(&entry.asset_number.to_be_bytes());
            block[at + 4..at + 8].copy_from_slice(&entry.renderer_word.to_be_bytes());
        }
        let mut at = header_size;
        for texture in &self.textures {
            let bytes = texture.bytes();
            assert!(
                at + bytes.len() <= block.len(),
                "undefined in the port: the textures do not fit the declared size"
            );
            block[at..at + bytes.len()].copy_from_slice(&bytes);
            at += bytes.len();
        }
        block
    }
}

/// Frees the textures of a model (`dbtex_entrypoint_1`). The original frees
/// the heap block unless it is NULL; here the value is dropped.
#[doc(alias = "dbtex_entrypoint_1")]
pub fn free(textures: Option<ModelTextures>) {
    drop(textures);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_section_without_the_flag_loads_nothing() {
        let mut slots = SlotTable::new();
        let rom = bt_rom::read::RomImage(&[]);
        let mut header = vec![0u8; 16];
        header[5] = 1;
        assert!(ModelTextures::load(&mut slots, &rom, Some(&header)).is_none());
        assert!(ModelTextures::load(&mut slots, &rom, None).is_none());
    }

    #[test]
    fn a_section_with_the_flag_and_no_entries_is_just_the_header() {
        let mut slots = SlotTable::new();
        let rom = bt_rom::read::RomImage(&[]);
        let mut header = vec![0u8; 8];
        header[3] = 40;
        header[6] = 1;
        let textures = ModelTextures::load(&mut slots, &rom, Some(&header)).unwrap();
        assert!(textures.entries.is_empty());
        let block = textures.packed_block();
        assert_eq!(block.len(), 48);
        assert_eq!(&block[..8], &header[..]);
        free(Some(textures));
    }

    #[test]
    #[should_panic(expected = "negative texture count")]
    fn a_negative_count_stops() {
        let mut slots = SlotTable::new();
        let rom = bt_rom::read::RomImage(&[]);
        let header = [0, 0, 0, 0, 0xFF, 0xFF, 1, 0];
        let _ = ModelTextures::load(&mut slots, &rom, Some(&header));
    }
}
