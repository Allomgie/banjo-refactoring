//! The copy of a frame image into another image, through texture tiles.
//!
//! Ported from `core2/1E99980.c` (decomp `dd255b2`): `func_800C0BC0`, the
//! one function of that file the mapping gives to this module. The rest of
//! the file is the front end of the dialog system and the glue of the
//! pause menu (`bt_game`).
//!
//! # What the original does
//!
//! When the game is paused it keeps the last picture as the background of
//! the pause menu: it has the RDP copy the frame buffer into the memory of
//! the depth image, and while the menu is shown it copies it back every
//! frame. The RDP cannot copy an image as a whole. The function binds the
//! destination as the colour image and draws the source as a texture, in
//! tiles of 32 by 32 texels, which is what fits into texture memory:
//! each tile is loaded and drawn as a texture rectangle of its own size at
//! its own place. Two static lists set the RDP up for it and back, and at
//! the end the frame buffer is the colour image again.
//!
//! | Original | Rust |
//! |---|---|
//! | `func_800C0BC0` | [`copy_frame_image`] |
//!
//! Nothing is deferred, and the function has no state.
//!
//! # Equivalence decisions
//!
//! - **The tiles.** The original runs both loops one step past the whole
//!   tiles (10 columns and 8 rows for 304 by 228 pixels), so the last
//!   column and the last row reach past the image: 16 of their 32 columns
//!   and 28 of their 32 rows lie outside it, where the RDP loads what
//!   follows the image in memory and draws it outside the scissor. The
//!   port writes the same 80 tiles.
//! - **The macros.** `gDPLoadTextureTile` is seven commands and
//!   `gSPScisTextureRectangle` one typed command of three
//!   ([`Command::scissored_texture_rectangle`]); what the macros compute
//!   from their arguments is computed here.
//! - **Addresses.** The original passes the destination through
//!   `OS_PHYSICAL_TO_K0` (which adds where `OS_K0_TO_PHYSICAL` subtracts;
//!   for an address of the first 2 GB the low 32 bits are the same) and
//!   the source through `osVirtualToPhysical`. The port has
//!   [`ImageHandle`]s.

use super::display_list::{
    Address, Command, DisplayList, ImageFormat, ImageHandle, PixelSize, StaticData, TexelCoord,
    TileIndex, TileWrap,
};
use super::render_target::TargetEnvironment;
use super::viewport::{SCREEN_HEIGHT, SCREEN_WIDTH};

/// The edge of a tile in texels.
const TILE_SIZE: i32 = 32;
/// The bytes of a 16-bit texel (`G_IM_SIZ_16b_BYTES`).
const TEXEL_BYTES: i32 = 2;
/// The length of a line of a tile in 64-bit words.
const TILE_LINE: u16 = ((TILE_SIZE * TEXEL_BYTES + 7) >> 3) as u16;
/// One texel per pixel, as the step of a texture rectangle (1/1024
/// texels).
const ONE_TEXEL_PER_PIXEL: i32 = 1 << 10;

/// The command that binds `image` as a 16-bit RGBA colour image of the
/// screen's width.
fn color_image(image: ImageHandle) -> Command {
    Command::SetColorImage {
        format: ImageFormat::Rgba,
        size: PixelSize::Bits16,
        width: SCREEN_WIDTH as u16,
        image: Address::Image(image),
    }
}

/// The seven commands that load one tile of the source and make it the
/// render tile (`gDPLoadTextureTile` for a 16-bit RGBA image of the
/// screen's width, clamped, without mirroring, mask or shift).
fn load_tile(list: &mut DisplayList, source: ImageHandle, left: i32, top: i32) {
    let (right, bottom) = (left + TILE_SIZE - 1, top + TILE_SIZE - 1);
    let tile = |tile| Command::SetTile {
        format: ImageFormat::Rgba,
        size: PixelSize::Bits16,
        line: TILE_LINE,
        memory_offset: 0,
        tile,
        palette: 0,
        t: TileWrap::CLAMP,
        s: TileWrap::CLAMP,
    };
    let [left, top, right, bottom] = [left, top, right, bottom].map(TexelCoord::from_texels);
    list.push(Command::SetTextureImage {
        format: ImageFormat::Rgba,
        size: PixelSize::Bits16,
        width: SCREEN_WIDTH as u16,
        image: Address::Image(source),
    });
    list.push(tile(TileIndex::LOAD));
    list.push(Command::LoadSync);
    list.push(Command::LoadTile {
        tile: TileIndex::LOAD,
        left,
        top,
        right,
        bottom,
    });
    list.push(Command::PipeSync);
    list.push(tile(TileIndex::RENDER));
    list.push(Command::SetTileSize {
        tile: TileIndex::RENDER,
        left,
        top,
        right,
        bottom,
    });
}

/// Copies the picture of `source` into `destination`, both 16-bit images
/// of the screen's size, and binds the frame buffer as the colour image
/// again: 804 commands of the microcode.
#[doc(alias = "func_800C0BC0")]
pub fn copy_frame_image(
    list: &mut DisplayList,
    env: &mut impl TargetEnvironment,
    destination: ImageHandle,
    source: ImageHandle,
) {
    list.push(Command::CallList(Address::Static(
        StaticData::FrameCopySetup,
    )));
    list.push(color_image(destination));
    for row in 0..SCREEN_HEIGHT / TILE_SIZE + 1 {
        for column in 0..SCREEN_WIDTH / TILE_SIZE + 1 {
            let (left, top) = (column * TILE_SIZE, row * TILE_SIZE);
            load_tile(list, source, left, top);
            // The rectangle in quarter pixels, the texture coordinates in
            // 1/32 texels.
            list.push(Command::scissored_texture_rectangle(
                left * 4,
                top * 4,
                (left + TILE_SIZE) * 4,
                (top + TILE_SIZE) * 4,
                TileIndex::RENDER,
                left << 5,
                top << 5,
                ONE_TEXEL_PER_PIXEL,
                ONE_TEXEL_PER_PIXEL,
            ));
        }
    }
    list.push(Command::CallList(Address::Static(StaticData::FrameCopyEnd)));
    list.push(color_image(env.frame_buffer()));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gfx::display_list::ScreenCoord;
    use crate::gfx::screen::testing::{Env, FRAME_BUFFER};

    const SOURCE: ImageHandle = ImageHandle(21);
    const DESTINATION: ImageHandle = ImageHandle(22);

    fn copied() -> DisplayList {
        let mut env = Env::default();
        let mut list = DisplayList::new();
        copy_frame_image(&mut list, &mut env, DESTINATION, SOURCE);
        // The frame buffer is asked for once, at the end.
        assert_eq!(env.asked, ["frame buffer"]);
        list
    }

    #[test]
    fn the_copy_is_80_tiles_between_two_colour_images() {
        let list = copied();
        let commands = list.commands();
        // Two at each end and eight typed commands per tile; the rectangle
        // is three commands of the microcode.
        assert_eq!(commands.len(), 4 + 80 * 8);
        assert_eq!(list.slots(), 804);
        assert_eq!(
            commands[0],
            Command::CallList(Address::Static(StaticData::FrameCopySetup))
        );
        assert_eq!(commands[1], color_image(DESTINATION));
        assert_eq!(
            commands[commands.len() - 2],
            Command::CallList(Address::Static(StaticData::FrameCopyEnd))
        );
        assert_eq!(commands[commands.len() - 1], color_image(FRAME_BUFFER));
        let rectangles = commands
            .iter()
            .filter(|command| matches!(command, Command::TextureRectangle { .. }))
            .count();
        assert_eq!(rectangles, 80);
    }

    #[test]
    fn a_tile_is_loaded_and_drawn_at_its_own_place() {
        let list = copied();
        // The tile of column 3 in row 2: texels 96 to 127 and 64 to 95.
        let tile = &list.commands()[2 + (2 * 10 + 3) * 8..][..8];
        let edges = [96, 64, 127, 95].map(TexelCoord::from_texels);
        let set_tile = |tile| Command::SetTile {
            format: ImageFormat::Rgba,
            size: PixelSize::Bits16,
            line: 8,
            memory_offset: 0,
            tile,
            palette: 0,
            t: TileWrap::CLAMP,
            s: TileWrap::CLAMP,
        };
        assert_eq!(
            tile,
            [
                Command::SetTextureImage {
                    format: ImageFormat::Rgba,
                    size: PixelSize::Bits16,
                    width: 304,
                    image: Address::Image(SOURCE),
                },
                set_tile(TileIndex::LOAD),
                Command::LoadSync,
                Command::LoadTile {
                    tile: TileIndex::LOAD,
                    left: edges[0],
                    top: edges[1],
                    right: edges[2],
                    bottom: edges[3],
                },
                Command::PipeSync,
                set_tile(TileIndex::RENDER),
                Command::SetTileSize {
                    tile: TileIndex::RENDER,
                    left: edges[0],
                    top: edges[1],
                    right: edges[2],
                    bottom: edges[3],
                },
                Command::TextureRectangle {
                    tile: TileIndex::RENDER,
                    left: ScreenCoord::from_quarters(96 * 4),
                    top: ScreenCoord::from_quarters(64 * 4),
                    right: ScreenCoord::from_quarters(128 * 4),
                    bottom: ScreenCoord::from_quarters(96 * 4),
                    s: 96 * 32,
                    t: 64 * 32,
                    ds_dx: 1024,
                    dt_dy: 1024,
                },
            ]
        );
    }

    #[test]
    fn the_last_tile_reaches_past_the_image() {
        let list = copied();
        let last = list.commands()[list.len() - 3];
        assert_eq!(
            last,
            Command::TextureRectangle {
                tile: TileIndex::RENDER,
                left: ScreenCoord::from_quarters(288 * 4),
                top: ScreenCoord::from_quarters(224 * 4),
                right: ScreenCoord::from_quarters(320 * 4),
                bottom: ScreenCoord::from_quarters(256 * 4),
                s: 288 * 32,
                t: 224 * 32,
                ds_dx: 1024,
                dt_dy: 1024,
            }
        );
    }
}
