//! Sprite and font texture assets: the header and directory accessors.
//!
//! Ported from `core2/1E88E90.c` (9 of its 10 functions: the sprite
//! accessors `func_800AF5A0` to `func_800AF5FC` and `func_800B0CFC`) and from
//! `core2/1E8A640.c` (all 4 functions, the font accessors `func_800B0D50` to
//! `func_800B0D6C`). `func_800AF614` of the first TU, which builds the RDP
//! commands that load one sprite frame, is `bt_render::sprite` (a later wave).
//! The block texture decoder, `overlays/gl/rtc.c`, is the submodule
//! [`block_codec`]; the texture list loader `overlays/db/tex.c` is
//! `bt_assets::texture::model_textures` (layer C).
//!
//! # The two asset layouts
//!
//! Both kinds of asset are plain byte images that the game reads in place,
//! through the asset cache. Their numbers are big-endian. The accessors of the
//! original are single loads at fixed offsets; here the header is read once
//! into a typed value ([`SpriteHeader`], [`FontHeader`]), and the accessors
//! are its methods. Nothing of an asset's contents is in the port (R-1.1):
//! the layouts (offsets, sizes) are code, the values come from the bytes.
//!
//! | Original | Rust |
//! |---|---|
//! | `func_800AF5A0` | [`SpriteHeader::frame_count`] |
//! | `func_800AF5A8` | [`SpriteHeader::format_flags`] |
//! | `func_800AF5B0` | [`SpriteHeader::icon_size`] |
//! | `func_800AF5C4` | [`SpriteHeader::size_in_quarters`] |
//! | `func_800AF5D8` | [`SpriteHeader::segment_2_offset`] |
//! | `func_800AF5E4` | [`SpriteHeader::segment_1_offset`] |
//! | `func_800AF5F0` | [`SpriteHeader::display_list_offset`] |
//! | `func_800AF5FC` | [`frame_entry_offset`] |
//! | `func_800B0CFC` | [`billboard_extent`] |
//! | `func_800B0D50` | [`FontHeader::first_field`] |
//! | `func_800B0D58` | [`FontHeader::format_flags`] |
//! | `func_800B0D60` | [`FontHeader::data_base_offset`] |
//! | `func_800B0D6C` | [`glyph_entry_offset`] |
//!
//! # Equivalence decisions
//!
//! * **Pointers into the asset are offsets.** Four of the originals return the
//!   address of something inside the asset (`sprite + offset read from the
//!   header`, a frame entry, a glyph entry). The port returns the offset from
//!   the start of the asset, as an `i32` (the original adds a signed value, so
//!   the sum may lie before the asset or wrap around; the offset keeps the
//!   sign). A caller adds it to wherever it keeps the asset.
//! * **The header is read as a whole.** The original reads the one field a
//!   function needs, and would read past the end of an asset that is shorter
//!   than the field. [`SpriteHeader::parse`] and [`FontHeader::parse`] return
//!   `None` for a slice shorter than the header ([`SpriteHeader::SIZE`],
//!   [`FontHeader::SIZE`]); no asset the game passes is that short.
//! * **The null sprite.** `func_800B0CFC` returns 1 for a null pointer, which
//!   the cache hands out when a sprite is not loaded; [`billboard_extent`]
//!   takes an `Option`.
//! * **Functions without a return statement.** `func_800AF5B0` and
//!   `func_800AF5C4` are K&R functions that return garbage; their callers (or
//!   none) ignore it, so the port returns the pair they store through their
//!   pointers.
//! * **Arithmetic on the entry offsets wraps.** `func_800AF5FC` and
//!   `func_800B0D6C` compute `base + frame * 12` and `base + index * 8` in 32
//!   bits; [`frame_entry_offset`] and [`glyph_entry_offset`] wrap the same way.
//! * **`func_800AF5E4` and `func_800AF5F0`** mask the loaded word with a 64-bit
//!   constant of all ones, which changes nothing for the sign-extended `s32`
//!   (matching artefact, D finding).
//!
//! No caller in the game (decomp `dd255b2`): `func_800AF5C4` and
//! `func_800B0D50`.
//!
//! # Findings
//!
//! See `reports/porting/bt_assets/texture.md`.

pub mod block_codec;
pub mod model_textures;

/// A big-endian `i16` at `offset`.
fn read_i16(bytes: &[u8], offset: usize) -> i16 {
    i16::from_be_bytes([bytes[offset], bytes[offset + 1]])
}

/// A big-endian `i32` at `offset`.
fn read_i32(bytes: &[u8], offset: usize) -> i32 {
    i32::from_be_bytes([
        bytes[offset],
        bytes[offset + 1],
        bytes[offset + 2],
        bytes[offset + 3],
    ])
}

/// The offset of the frame directory in a sprite asset.
pub const FRAME_DIRECTORY_OFFSET: i32 = 0x1C;

/// The size of one entry of a sprite's frame directory.
pub const FRAME_ENTRY_SIZE: i32 = 0xC;

/// The offset of the glyph table in a font asset.
pub const GLYPH_TABLE_OFFSET: i32 = 0xC;

/// The size of one entry of a font's glyph table.
pub const GLYPH_ENTRY_SIZE: i32 = 8;

/// The number of frames of a sprite asset, its first halfword, read without
/// the rest of the header (the frame animators read only this; a whole
/// header gives it as [`SpriteHeader::frame_count`]). `None` if the asset is
/// shorter than two bytes.
pub fn sprite_frame_count(asset: &[u8]) -> Option<i16> {
    (asset.len() >= 2).then(|| read_i16(asset, 0))
}

/// The header of a sprite asset: the fields the accessors of
/// `core2/1E88E90.c` read.
///
/// The frame directory follows the header at [`FRAME_DIRECTORY_OFFSET`]; the
/// offsets of the header are relative to the start of the asset.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SpriteHeader {
    frame_count: i16,
    format_flags: i16,
    icon_size: (i16, i16),
    size_in_quarters: (i16, i16),
    extent: (i16, i16),
    segment_2_offset: i16,
    segment_1_offset: i32,
    display_list_offset: i32,
}

impl SpriteHeader {
    /// The bytes the header occupies, up to and including the display list
    /// offset (the frame directory starts here).
    pub const SIZE: usize = FRAME_DIRECTORY_OFFSET as usize;

    /// Reads the header from the start of a sprite asset; `None` if the asset
    /// is shorter than [`SpriteHeader::SIZE`].
    pub fn parse(asset: &[u8]) -> Option<SpriteHeader> {
        if asset.len() < SpriteHeader::SIZE {
            return None;
        }
        Some(SpriteHeader {
            frame_count: read_i16(asset, 0),
            format_flags: read_i16(asset, 2),
            icon_size: (read_i16(asset, 4), read_i16(asset, 6)),
            size_in_quarters: (read_i16(asset, 8), read_i16(asset, 0xA)),
            extent: (read_i16(asset, 0xC), read_i16(asset, 0xE)),
            segment_2_offset: read_i16(asset, 0x12),
            segment_1_offset: read_i32(asset, 0x14),
            display_list_offset: read_i32(asset, 0x18),
        })
    }

    /// The number of frames, the first halfword. The particle emitters and
    /// the animated props use it as their frame count.
    #[doc(alias = "func_800AF5A0")]
    pub fn frame_count(&self) -> i16 {
        self.frame_count
    }

    /// The pixel format flags, the second halfword (one bit per format; the
    /// frame loader tests them, `bt_render::sprite`).
    #[doc(alias = "func_800AF5A8")]
    pub fn format_flags(&self) -> i16 {
        self.format_flags
    }

    /// The width and height at +4 and +6, which the text printer reads to
    /// size an inline icon. The meaning (the sprite's or the frame's size) is
    /// open (Q).
    #[doc(alias = "func_800AF5B0")]
    pub fn icon_size(&self) -> (i32, i32) {
        (self.icon_size.0 as i32, self.icon_size.1 as i32)
    }

    /// The width and height at +8 and +0xA, in units of four pixels (the
    /// sprite renderer multiplies them by four). No caller in the game
    /// (decomp `dd255b2`).
    #[doc(alias = "func_800AF5C4")]
    pub fn size_in_quarters(&self) -> (i32, i32) {
        (
            self.size_in_quarters.0 as i32,
            self.size_in_quarters.1 as i32,
        )
    }

    /// The offset of the data the renderer binds to RDP segment 2, the
    /// halfword at +0x12, from the start of the asset.
    #[doc(alias = "func_800AF5D8")]
    pub fn segment_2_offset(&self) -> i32 {
        self.segment_2_offset as i32
    }

    /// The offset of the data the renderer binds to RDP segment 1, the word at
    /// +0x14, from the start of the asset.
    #[doc(alias = "func_800AF5E4")]
    pub fn segment_1_offset(&self) -> i32 {
        self.segment_1_offset
    }

    /// The offset of the display list the frames index into, the word at
    /// +0x18, from the start of the asset.
    #[doc(alias = "func_800AF5F0")]
    pub fn display_list_offset(&self) -> i32 {
        self.display_list_offset
    }
}

/// The offset of a frame's entry in the sprite's frame directory, from the
/// start of the asset: `0x1C + frame * 12`, wrapping in 32 bits like the
/// original's address arithmetic. It does not read the asset.
#[doc(alias = "func_800AF5FC")]
pub fn frame_entry_offset(frame: i32) -> i32 {
    FRAME_DIRECTORY_OFFSET.wrapping_add(frame.wrapping_mul(FRAME_ENTRY_SIZE))
}

/// The larger of the two extents at +0xC and +0xE of a sprite, at least 1; 1
/// for a sprite that is not loaded (`None`). The caller halves it to get the
/// radius of a billboard.
#[doc(alias = "func_800B0CFC")]
pub fn billboard_extent(sprite: Option<&SpriteHeader>) -> i32 {
    let Some(sprite) = sprite else {
        return 1;
    };
    let (first, second) = sprite.extent;
    let larger = if second < first { first } else { second };
    if larger <= 0 { 1 } else { larger as i32 }
}

/// The header of a font asset (a glyph sheet): the fields the accessors of
/// `core2/1E8A640.c` read. The glyph table follows at [`GLYPH_TABLE_OFFSET`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FontHeader {
    first_field: i16,
    format_flags: i16,
    data_base_offset: i32,
}

impl FontHeader {
    /// The bytes up to the end of the data base offset; the glyph table
    /// starts here.
    pub const SIZE: usize = GLYPH_TABLE_OFFSET as usize;

    /// Reads the header from the start of a font asset; `None` if the asset
    /// is shorter than [`FontHeader::SIZE`].
    pub fn parse(asset: &[u8]) -> Option<FontHeader> {
        if asset.len() < FontHeader::SIZE {
            return None;
        }
        Some(FontHeader {
            first_field: read_i16(asset, 0),
            format_flags: read_i16(asset, 2),
            data_base_offset: read_i32(asset, 8),
        })
    }

    /// The first halfword of the header. Probably the glyph count; its
    /// meaning is open (Q). No caller in the game (decomp `dd255b2`).
    #[doc(alias = "func_800B0D50")]
    pub fn first_field(&self) -> i16 {
        self.first_field
    }

    /// The pixel format flags, the second halfword; the text printer uses them
    /// to choose how to load the palette.
    #[doc(alias = "func_800B0D58")]
    pub fn format_flags(&self) -> i16 {
        self.format_flags
    }

    /// The offset of the palette and image data, the word at +8, from the
    /// start of the asset. A glyph's image lies at this offset plus the
    /// glyph's own image offset.
    #[doc(alias = "func_800B0D60")]
    pub fn data_base_offset(&self) -> i32 {
        self.data_base_offset
    }
}

/// The offset of a glyph's entry in a font's glyph table, from the start of the
/// asset: `0xC + index * 8`, wrapping in 32 bits. It does not read the asset.
#[doc(alias = "func_800B0D6C")]
pub fn glyph_entry_offset(index: i32) -> i32 {
    GLYPH_TABLE_OFFSET.wrapping_add(index.wrapping_mul(GLYPH_ENTRY_SIZE))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A header image with each field set to a value of its own.
    fn sprite_bytes() -> Vec<u8> {
        let mut bytes = vec![0u8; 0x40];
        let halfwords: [(usize, i16); 8] = [
            (0, 7),
            (2, 0x400),
            (4, 24),
            (6, -5),
            (8, 3),
            (0xA, 9),
            (0xC, 40),
            (0xE, 12),
        ];
        for (offset, value) in halfwords {
            bytes[offset..offset + 2].copy_from_slice(&value.to_be_bytes());
        }
        bytes[0x12..0x14].copy_from_slice(&(-0x20i16).to_be_bytes());
        bytes[0x14..0x18].copy_from_slice(&(-0x1234i32).to_be_bytes());
        bytes[0x18..0x1C].copy_from_slice(&(-0x100i32).to_be_bytes());
        bytes
    }

    #[test]
    fn sprite_fields_are_read_big_endian_and_signed() {
        let header = SpriteHeader::parse(&sprite_bytes()).unwrap();
        assert_eq!(header.frame_count(), 7);
        assert_eq!(header.format_flags(), 0x400);
        assert_eq!(header.icon_size(), (24, -5));
        assert_eq!(header.size_in_quarters(), (3, 9));
        assert_eq!(header.segment_2_offset(), -0x20);
        assert_eq!(header.segment_1_offset(), -0x1234);
        assert_eq!(header.display_list_offset(), -0x100);
    }

    #[test]
    fn a_short_asset_has_no_header() {
        let bytes = sprite_bytes();
        assert!(SpriteHeader::parse(&bytes[..SpriteHeader::SIZE]).is_some());
        assert!(SpriteHeader::parse(&bytes[..SpriteHeader::SIZE - 1]).is_none());
        assert!(FontHeader::parse(&bytes[..FontHeader::SIZE]).is_some());
        assert!(FontHeader::parse(&bytes[..FontHeader::SIZE - 1]).is_none());
    }

    #[test]
    fn frame_and_glyph_entries_wrap_like_32_bit_addresses() {
        assert_eq!(frame_entry_offset(0), 0x1C);
        assert_eq!(frame_entry_offset(3), 0x1C + 36);
        assert_eq!(frame_entry_offset(-1), 0x10);
        // 0x2AAA_AAAB * 12 is 0x2_0000_0004, which wraps to 4.
        assert_eq!(frame_entry_offset(0x2AAA_AAAB), 0x20);
        assert_eq!(glyph_entry_offset(0), 0xC);
        assert_eq!(glyph_entry_offset(10), 0xC + 80);
        assert_eq!(glyph_entry_offset(i32::MAX), 0xC_i32.wrapping_sub(8));
    }

    #[test]
    fn the_billboard_extent_is_the_larger_extent_but_at_least_one() {
        let with_extent = |first: i16, second: i16| {
            let mut bytes = sprite_bytes();
            bytes[0xC..0xE].copy_from_slice(&first.to_be_bytes());
            bytes[0xE..0x10].copy_from_slice(&second.to_be_bytes());
            SpriteHeader::parse(&bytes).unwrap()
        };
        assert_eq!(billboard_extent(None), 1);
        assert_eq!(billboard_extent(Some(&with_extent(40, 12))), 40);
        assert_eq!(billboard_extent(Some(&with_extent(12, 40))), 40);
        assert_eq!(billboard_extent(Some(&with_extent(0, 0))), 1);
        assert_eq!(billboard_extent(Some(&with_extent(-3, -9))), 1);
        assert_eq!(billboard_extent(Some(&with_extent(-3, 5))), 5);
        assert_eq!(
            billboard_extent(Some(&with_extent(i16::MIN, i16::MAX))),
            32767
        );
    }

    #[test]
    fn font_fields_are_read_big_endian_and_signed() {
        let mut bytes = vec![0u8; 0x20];
        bytes[0..2].copy_from_slice(&(-2i16).to_be_bytes());
        bytes[2..4].copy_from_slice(&5i16.to_be_bytes());
        bytes[8..12].copy_from_slice(&(-0x2468i32).to_be_bytes());
        let header = FontHeader::parse(&bytes).unwrap();
        assert_eq!(header.first_field(), -2);
        assert_eq!(header.format_flags(), 5);
        assert_eq!(header.data_base_offset(), -0x2468);
    }
}
