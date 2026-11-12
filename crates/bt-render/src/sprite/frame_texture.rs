//! The commands that load one frame of a sprite as a texture
//! (`func_800AF614` of `core2/1E88E90.c`).
//!
//! # What the original does
//!
//! A sprite asset stores its frames' pixels in one of nine formats (a flag
//! of the header says which). To draw with a frame as a texture, the game
//! describes the texture to the RDP: it sets the texture image, describes the
//! load tile, loads the pixels in one block, and describes the render tile
//! that the primitives sample, with the wrap modes and the masks of the
//! frame's size. A colour-indexed frame loads its palette first, before
//! anything else. The function also reports the size of the frame (the
//! header's width and height) to its caller, who needs it to scale the
//! quads it draws.
//!
//! | Original | Rust |
//! |---|---|
//! | `func_800AF614` | [`load_frame_texture`] |
//!
//! # Equivalence decisions
//!
//! * **The macros of the original are expanded by hand** in the C (a raw
//!   word per field); the port writes the commands of `gbi.h` they stand
//!   for: `gDPSetTextureLUT`, `gDPSetTextureImage` and `gDPSetTile`,
//!   `gDPLoadSync`, `gDPLoadBlock`, `gDPPipeSync` and `gDPSetTileSize`, and
//!   for the palette the sequence of `gDPLoadTLUT_pal16` and
//!   `gDPLoadTLUT_pal256`. The oracle compares their encoding with the
//!   words of the original.
//! * **The texture image's width is 1.** The commands that set the image
//!   write a width field of 0, which is a width of 1 (the load is by block,
//!   which does not use it).
//! * **A width or height without a mask.** The masks are the base-2
//!   logarithm of the size rounded up, for sizes that are multiples of 8;
//!   other sizes get no mask. A width of 0 (or a negative multiple of 8) makes
//!   the original's loop for the mask run forever, since the arithmetic shift
//!   of -1 never reaches 0; no sprite has such a size, and the port panics
//!   where the original would hang (G, latent).
//! * **The colour-indexed 4-bit frame is described as RGBA** in the render
//!   tile (format 0, size 4 bits), where the other 4-bit formats name their
//!   format; the load tile is RGBA 16 bits as for the 8-bit frames. The port
//!   writes what the original writes (D finding: probably the indexed
//!   format was meant, but the RDP takes the palette from the render
//!   state's look-up table mode, which the callers set).
//! * **The two out-parameters are the return value**: the width and height
//!   the original stores through its pointers.
//! * **Typed arguments.** The original takes the texture memory, the render
//!   tile and the two wrap modes as integers and uses their low 16, 3 and 2
//!   bits; the port takes a `u16`, a [`TileIndex`] and two [`WrapMode`]s, and
//!   the oracle's adapter decodes the integers.
//! * **The palette load** is shared with the print queue's font sheets
//!   (`push_palette_load` after the look-up table mode, which the queue
//!   sets through its render-state cache).
//! * **A frame without a known format flag** writes only the palette
//!   commands (none if the flag for them is not set either). The flags are
//!   tested in the order RGBA 32, RGBA 16, IA 16, CI 8, IA 8, I 8, CI 4, IA
//!   4, I 4; the first set flag decides.
//! * **Addresses.** The original writes the sum of the asset's address, the
//!   header's image base, the frame's image offset (and the palette offset
//!   for the palette) as an address in the command: the port writes an
//!   [`Address::Asset`] with that sum as the offset (wrapping in 32 bits, as
//!   the address does).
//!
//! Called from `bt_render::sprite::bitmap_font` and by the bubble overlay.

use crate::gfx::display_list::{
    Address, Command, DisplayList, ImageFormat, PixelSize, TexelCoord, TextureLut, TileIndex,
    TileWrap,
};

use super::SpriteAsset;

/// The size of a frame in texels, as the header gives it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FrameSize {
    /// The width (the halfword at +8 of the sprite).
    pub width: i32,
    /// The height (the halfword at +0xA).
    pub height: i32,
}

// The pixel format flags of a sprite's header (the halfword at +2) and of a
// font sheet's header (`FontHeader::format_flags`): one bit per format.
/// RGBA, 32 bits a texel.
pub(super) const FORMAT_RGBA32: i32 = 0x800;
/// RGBA, 16 bits a texel.
pub(super) const FORMAT_RGBA16: i32 = 0x400;
/// Intensity and alpha, 16 bits a texel.
pub(super) const FORMAT_IA16: i32 = 0x200;
/// Colour index, 8 bits a texel.
pub(super) const FORMAT_CI8: i32 = 0x4;
/// Intensity and alpha, 8 bits a texel.
pub(super) const FORMAT_IA8: i32 = 0x100;
/// Intensity, 8 bits a texel.
pub(super) const FORMAT_I8: i32 = 0x40;
/// Colour index, 4 bits a texel.
pub(super) const FORMAT_CI4: i32 = 0x1;
/// Intensity and alpha, 4 bits a texel.
pub(super) const FORMAT_IA4: i32 = 0x80;
/// Intensity, 4 bits a texel.
pub(super) const FORMAT_I4: i32 = 0x20;

/// Where the texture memory holds the palettes (`gDPLoadTLUT_pal*`): word 256.
const PALETTE_MEMORY: u16 = 256;

/// How a frame's texture repeats in one direction: the flags of
/// `G_TX_MIRROR` and `G_TX_CLAMP`. The mask comes from the frame's size.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct WrapMode {
    /// Every second repetition is mirrored.
    pub mirror: bool,
    /// The coordinate is clamped to the frame.
    pub clamp: bool,
}

impl WrapMode {
    /// Repeated, not mirrored (`G_TX_NOMIRROR | G_TX_WRAP`).
    pub const REPEAT: WrapMode = WrapMode {
        mirror: false,
        clamp: false,
    };

    /// Clamped, not mirrored (`G_TX_NOMIRROR | G_TX_CLAMP`).
    pub const CLAMP: WrapMode = WrapMode {
        mirror: false,
        clamp: true,
    };

    /// The flags in the low two bits of `mode`, as the original reads its
    /// argument: bit 0 mirrors, bit 1 clamps.
    pub const fn from_bits(mode: i32) -> WrapMode {
        WrapMode {
            mirror: mode & 1 != 0,
            clamp: mode & 2 != 0,
        }
    }

    /// The tile's wrap with the low four bits of `mask`.
    fn with_mask(self, mask: i32) -> TileWrap {
        TileWrap::new(self.mirror, self.clamp, (mask & 0xF) as u8, 0)
    }
}

/// How a frame's pixels are loaded and described.
struct Format {
    /// The format of the load tile and of the texture image.
    load_format: ImageFormat,
    /// The pixel size of the load tile and of the texture image.
    load_size: PixelSize,
    /// The pixel size of the render tile.
    render_size: PixelSize,
    /// The format of the render tile.
    render_format: ImageFormat,
    /// The last texel of the block load, in texels of the load size.
    last_texel: i32,
    /// The 64-bit words of a line of the render tile.
    line: i32,
    /// The `dxt` of the block load.
    dxt: i32,
}

impl Format {
    /// How a frame with the format flags `flags` and this size is loaded:
    /// the first set flag decides, in the order of the module doc; `None`
    /// without a known flag.
    fn describe(flags: i32, width: i32, height: i32) -> Option<Format> {
        let texels = width.wrapping_mul(height);
        if flags & FORMAT_RGBA32 != 0 {
            Some(Format::direct(
                ImageFormat::Rgba,
                PixelSize::Bits32,
                width,
                texels,
                4,
            ))
        } else if flags & FORMAT_RGBA16 != 0 {
            Some(Format::direct(
                ImageFormat::Rgba,
                PixelSize::Bits16,
                width,
                texels,
                2,
            ))
        } else if flags & FORMAT_IA16 != 0 {
            Some(Format::direct(
                ImageFormat::IntensityAlpha,
                PixelSize::Bits16,
                width,
                texels,
                2,
            ))
        } else if let Some(render_format) = eight_bit_format(flags) {
            // The 8-bit formats are loaded as 16-bit texels, two per texel of
            // the block, and described as 8-bit texels.
            Some(Format {
                load_format: render_format,
                load_size: PixelSize::Bits16,
                render_size: PixelSize::Bits8,
                render_format,
                last_texel: (texels.wrapping_add(1) >> 1).wrapping_sub(1),
                line: width.wrapping_add(7) >> 3,
                dxt: dxt(line_words(width, 1)),
            })
        } else {
            four_bit_formats(flags).map(|(load_format, render_format)| Format {
                load_format,
                load_size: PixelSize::Bits16,
                render_size: PixelSize::Bits4,
                render_format,
                last_texel: (texels.wrapping_add(3) >> 2).wrapping_sub(1),
                line: ((width >> 1).wrapping_add(7)) >> 3,
                dxt: dxt((width / 16).max(1)),
            })
        }
    }

    /// A format of 16 or 32 bits a texel, loaded and described as itself;
    /// `line_bits` is the factor of [`line_words`] for its `dxt` (the line
    /// of the render tile counts two bytes a texel for both sizes, as the
    /// original does).
    fn direct(
        format: ImageFormat,
        size: PixelSize,
        width: i32,
        texels: i32,
        line_bits: i32,
    ) -> Format {
        Format {
            load_format: format,
            load_size: size,
            render_size: size,
            render_format: format,
            last_texel: texels.wrapping_sub(1),
            line: width.wrapping_mul(2).wrapping_add(7) >> 3,
            dxt: dxt(line_words(width, line_bits)),
        }
    }
}

/// The mask of a wrap: the number of bits of the size, for a size that is a
/// multiple of 8 (`G_TX_NOMASK` otherwise).
fn mask_of(size: i32) -> i32 {
    if size & 7 != 0 {
        return 0;
    }
    assert!(
        size > 0,
        "the original's loop for the mask of a size of {size} never ends"
    );
    let mut remaining = size - 1;
    let mut mask = 0;
    while remaining != 0 {
        mask += 1;
        remaining >>= 1;
    }
    mask
}

/// The `dxt` of a block load of lines of `texel_words` 64-bit words:
/// 2048 divided by the line's words, rounded up (`CALC_DXT`).
fn dxt(texel_words: i32) -> i32 {
    (2048 + texel_words - 1) / texel_words
}

/// The words of a line of `width` texels of `bits` bits, at least one.
fn line_words(width: i32, bits: i32) -> i32 {
    (width * bits / 8).max(1)
}

/// The number of colours minus one of the palette that a frame (or a font
/// sheet) with the format flags `flags` loads: 15 for CI 4 (tested first),
/// 255 for CI 8, `None` for a format without a palette.
pub(super) fn palette_colors(flags: i32) -> Option<u16> {
    if flags & FORMAT_CI4 != 0 {
        Some(15)
    } else if flags & FORMAT_CI8 != 0 {
        Some(255)
    } else {
        None
    }
}

/// Loads a palette of `colors` + 1 colours from `palette` into the palette
/// words of the texture memory: the commands of `gDPLoadTLUT_pal16` and
/// `gDPLoadTLUT_pal256` after the look-up table mode, which the caller sets.
pub(super) fn push_palette_load(list: &mut DisplayList, palette: Address, colors: u16) {
    list.push(Command::SetTextureImage {
        format: ImageFormat::Rgba,
        size: PixelSize::Bits16,
        width: 1,
        image: palette,
    });
    list.push(Command::TileSync);
    list.push(Command::SetTile {
        format: ImageFormat::Rgba,
        size: PixelSize::Bits4,
        line: 0,
        memory_offset: PALETTE_MEMORY,
        tile: TileIndex::LOAD,
        palette: 0,
        t: TileWrap::default(),
        s: TileWrap::default(),
    });
    list.push(Command::LoadSync);
    list.push(Command::LoadTlut {
        tile: TileIndex::LOAD,
        count: colors,
    });
    list.push(Command::PipeSync);
}

/// Writes the commands that load `frame` of `sprite` into the texture memory
/// at word `texture_memory` and describe it as `render_tile` with the wrap
/// modes `wrap_s` and `wrap_t`, and returns the frame's size
/// (`func_800AF614`).
///
/// # Panics
///
/// If the frame's entry is not inside the asset, or the frame's width or
/// height is 0 or a negative multiple of 8 (the original does not return
/// there, see the module doc).
#[doc(alias = "func_800AF614")]
pub fn load_frame_texture(
    list: &mut DisplayList,
    sprite: &SpriteAsset,
    frame: i32,
    texture_memory: u16,
    render_tile: TileIndex,
    wrap_s: WrapMode,
    wrap_t: WrapMode,
) -> FrameSize {
    let header = sprite.header();
    let entry = sprite.frame_entry(frame);
    let image = header.segment_2_offset().wrapping_add(entry.image_offset);
    let (width, height) = header.size_in_quarters();
    let size = FrameSize { width, height };
    let flags = i32::from(header.format_flags());
    if let Some(colors) = palette_colors(flags) {
        list.push(Command::SetTextureLut(TextureLut::Rgba16));
        let palette = sprite.address(image.wrapping_add(i32::from(entry.palette_offset)));
        push_palette_load(list, palette, colors);
    }
    let s = wrap_s.with_mask(mask_of(width));
    let t = wrap_t.with_mask(mask_of(height));
    let Some(format) = Format::describe(flags, width, height) else {
        return size;
    };
    list.push(Command::SetTextureImage {
        format: format.load_format,
        size: format.load_size,
        width: 1,
        image: sprite.address(image),
    });
    list.push(Command::SetTile {
        format: format.load_format,
        size: format.load_size,
        line: 0,
        memory_offset: texture_memory,
        tile: TileIndex::LOAD,
        palette: 0,
        t,
        s,
    });
    list.push(Command::LoadSync);
    list.push(Command::load_block(
        TileIndex::LOAD,
        0,
        0,
        format.last_texel,
        format.dxt,
    ));
    list.push(Command::PipeSync);
    list.push(Command::SetTile {
        format: format.render_format,
        size: format.render_size,
        line: format.line as u16,
        memory_offset: texture_memory,
        tile: render_tile,
        palette: 0,
        t,
        s,
    });
    list.push(Command::SetTileSize {
        tile: render_tile,
        left: TexelCoord::from_texels(0),
        top: TexelCoord::from_texels(0),
        right: TexelCoord::from_texels(width.wrapping_sub(1)),
        bottom: TexelCoord::from_texels(height.wrapping_sub(1)),
    });
    size
}

/// The format of an 8-bit frame by its flag (CI 8, IA 8, I 8, in that
/// order); a frame with the flag of a 16-bit or 32-bit format has been
/// handled before.
fn eight_bit_format(flags: i32) -> Option<ImageFormat> {
    if flags & FORMAT_CI8 != 0 {
        Some(ImageFormat::ColorIndex)
    } else if flags & FORMAT_IA8 != 0 {
        Some(ImageFormat::IntensityAlpha)
    } else if flags & FORMAT_I8 != 0 {
        Some(ImageFormat::Intensity)
    } else {
        None
    }
}

/// The load format and the render format of a 4-bit frame by its flag (CI 4,
/// IA 4, I 4, in that order). The load tile is RGBA for CI 4 and takes the
/// frame's format otherwise; the render tile of CI 4 is RGBA too (see the
/// module doc).
fn four_bit_formats(flags: i32) -> Option<(ImageFormat, ImageFormat)> {
    if flags & FORMAT_CI4 != 0 {
        Some((ImageFormat::Rgba, ImageFormat::Rgba))
    } else if flags & FORMAT_IA4 != 0 {
        Some((ImageFormat::IntensityAlpha, ImageFormat::IntensityAlpha))
    } else if flags & FORMAT_I4 != 0 {
        Some((ImageFormat::Intensity, ImageFormat::Intensity))
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use bt_assets::cache::AssetData;

    use super::*;
    use crate::gfx::display_list::AssetId;

    /// A sprite with the header fields set and one frame entry.
    fn sprite(flags: i16, width: i16, height: i16) -> SpriteAsset {
        let mut bytes = vec![0u8; 0x80];
        bytes[2..4].copy_from_slice(&flags.to_be_bytes());
        bytes[8..10].copy_from_slice(&width.to_be_bytes());
        bytes[10..12].copy_from_slice(&height.to_be_bytes());
        bytes[0x12..0x14].copy_from_slice(&0x20i16.to_be_bytes());
        // Frame 0: palette offset 4, image offset 0x10.
        bytes[0x22..0x24].copy_from_slice(&4i16.to_be_bytes());
        bytes[0x24..0x28].copy_from_slice(&0x10i32.to_be_bytes());
        SpriteAsset::new(AssetId(7), AssetData::from_vec(bytes))
    }

    fn load(flags: i16, width: i16, height: i16) -> (Vec<Command>, FrameSize) {
        let mut list = DisplayList::new();
        let size = load_frame_texture(
            &mut list,
            &sprite(flags, width, height),
            0,
            0x100,
            TileIndex::new(1),
            WrapMode::CLAMP,
            WrapMode::CLAMP,
        );
        (list.commands().to_vec(), size)
    }

    #[test]
    fn a_frame_of_each_format_writes_seven_commands_and_reports_its_size() {
        for flags in [0x800, 0x400, 0x200, 0x100, 0x40, 0x80, 0x20] {
            let (commands, size) = load(flags, 16, 8);
            assert_eq!(commands.len(), 7, "flags {flags:#x}");
            assert_eq!(
                size,
                FrameSize {
                    width: 16,
                    height: 8
                }
            );
            assert!(matches!(commands[0], Command::SetTextureImage { .. }));
            assert!(matches!(commands[6], Command::SetTileSize { .. }));
        }
        // No format flag: nothing but the size.
        let (commands, size) = load(0, 16, 8);
        assert!(commands.is_empty());
        assert_eq!(size.width, 16);
    }

    #[test]
    fn a_colour_indexed_frame_loads_its_palette_first() {
        let (commands, _) = load(0x4, 8, 8);
        assert_eq!(commands.len(), 14);
        assert_eq!(commands[0], Command::SetTextureLut(TextureLut::Rgba16));
        let Command::SetTextureImage { image, .. } = commands[1] else {
            panic!("{:?}", commands[1]);
        };
        // The palette: image base 0x20, frame's image 0x10, palette offset 4.
        assert_eq!(
            image,
            Address::Asset {
                asset: AssetId(7),
                offset: 0x34
            }
        );
        assert_eq!(
            commands[5],
            Command::LoadTlut {
                tile: TileIndex::LOAD,
                count: 255
            }
        );
        let (commands, _) = load(0x1, 8, 8);
        assert_eq!(
            commands[5],
            Command::LoadTlut {
                tile: TileIndex::LOAD,
                count: 15
            }
        );
    }

    #[test]
    fn the_masks_are_the_logarithm_of_sizes_that_are_multiples_of_eight() {
        assert_eq!(mask_of(8), 3);
        assert_eq!(mask_of(16), 4);
        assert_eq!(mask_of(24), 5);
        assert_eq!(mask_of(7), 0);
        assert_eq!(mask_of(1), 0);
    }

    #[test]
    #[should_panic(expected = "never ends")]
    fn a_width_of_zero_would_hang_the_original() {
        let _ = load(0x400, 0, 8);
    }

    #[test]
    fn the_block_load_is_limited_to_2047_texels() {
        // 64 texels of 16 bits are 16 words a line: dxt = 2048 / 16.
        let (commands, _) = load(0x400, 64, 64);
        assert_eq!(
            commands[3],
            Command::load_block(TileIndex::LOAD, 0, 0, 4095, 128)
        );
        let Command::LoadBlock { last_texel, .. } = commands[3] else {
            panic!();
        };
        assert_eq!(last_texel, 2047);
    }
}
