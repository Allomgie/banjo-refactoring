//! The player's shadow: the blit of the off-screen shadow image to the
//! screen and the set-up of the model renderer for it.
//!
//! Ported from `core2/1E7F6A0.c` (decomp `dd255b2`): 2 of the 6 functions
//! of the file that the mapping gives to the effects. The other four are
//! deferred (below). The shadow actor and its setters are
//! `bt_game::actors::player::effects`.
//!
//! # What the original does
//!
//! The game draws the player's shadow in two ways. A cheap *blob* shadow
//! draws a flat model of a disc, scaled by the height above the floor. The
//! *projected* shadow draws the player's own model (and the backpack's)
//! squashed onto the floor along the light's direction, but not into the
//! frame: into a separate 8-bit image of the screen's size. Then it works out
//! the screen rectangle that the squashed model covers and blits that
//! rectangle of the image to the screen as a translucent black overlay
//! ([`blit_shadow_image`]), a strip of at most 4096 texels at a time, because
//! the RDP's texture memory holds no more. Before it draws the model into
//! the image, it sets the model renderer up so that the model is drawn in
//! plain black ([`begin_shadow_model_draw`]).
//!
//! | Original | Rust |
//! |---|---|
//! | `func_800A5EC4` | [`blit_shadow_image`] |
//! | `func_800A61D4` | [`begin_shadow_model_draw`] |
//!
//! | Original global | Rust |
//! |---|---|
//! | `D_8011A2F8`, `D_8011A350` (lists of the build) | [`StaticData::ShadowBlitSetup`], [`StaticData::ShadowBlitEnd`] |
//! | `D_8011A380`, `D_8011A390` (two blocks of four words) | the arguments `environment` and `primitive` of [`begin_shadow_model_draw`] |
//!
//! # Deferred
//!
//! `func_800A5DB0` (the blob shadow), `func_800A6250` (the projected shadow),
//! `func_800A69F0` (one projected shadow along a light) and `func_800A6B24`
//! (the shadows of a frame): they all call `func_800DE448`, the model draw of
//! `core2/1EB5E70.c`, which appends the model's commands to the list. A
//! callee that writes into the list cannot be a stub (porting guide §6.9),
//! and the draw entry is not ported (`mapping/deferred.toml`).
//!
//! # Equivalence decisions
//!
//! - **The picture's address** is the image the platform owns
//!   ([`Address::Image`]); the original passes `osVirtualToPhysical` of it.
//! - **The alpha** is scaled to 0 to 128 by `(alpha << 7) / 255` in 32-bit
//!   arithmetic and the low byte is kept, for alpha values outside 0 to 255
//!   too.
//! - **The rectangle** is `x`, `y`, `width`, `height` as `s32`; the edges of
//!   the texture rectangle and of the tile are sums that wrap, kept in 12
//!   bits ([`ScreenCoord::from_quarters_wrapping`],
//!   [`TexelCoord::from_texels`]) as the original's masks do.
//! - **The width** is rounded up to a multiple of 16 in 16 bits
//!   (`(width + 15) & 0xFFF0`): a width of 65521 or more and a negative one
//!   give 0, where the original divides by zero and the port panics.
//! - **A width over 4096 texels** gives a strip of 0 rows: the original's
//!   loop never advances and fills the buffer and the memory behind it. The
//!   port panics (a bug of the game, latent: the caller passes a width up to
//!   304; DEVIATIONS §1).
//! - **An empty rectangle:** a width of 0 or a height of 0 writes nothing.

use crate::gfx::display_list::{
    Address, Command, DisplayList, ImageFormat, ImageHandle, PixelSize, ScreenCoord, StaticData,
    TexelCoord, TileIndex, TileWrap,
};
use crate::model::settings::DrawSettings;
use bt_core::math::color::Rgba8;

/// The width of the shadow image in pixels: the screen's (a literal of the
/// C).
const IMAGE_WIDTH: u16 = 304;
/// The texels the texture memory holds for a strip (a literal of the C).
const STRIP_TEXELS: i32 = 4096;
/// The step of the texture coordinates of the strips' rectangles, in 1/1024
/// texels per pixel (a literal of the C).
const TEXTURE_STEP: i16 = 0x400;
/// The render mode the shadow's model is drawn in (a literal of the C).
const SHADOW_RENDER_MODE: i32 = 3;

/// Blits the rectangle `(x, y)` of `width` by `height` of the 8-bit shadow
/// `image` to the screen, with the translucent black of `alpha` (0 to 255),
/// in strips that the texture memory holds.
///
/// # Panics
///
/// If the rounded width is 0 (the console divides by zero), and if it is
/// over 4096 and there is something to draw (the original never ends).
#[doc(alias = "func_800A5EC4")]
pub fn blit_shadow_image(
    list: &mut DisplayList,
    image: ImageHandle,
    x: i32,
    y: i32,
    width: i32,
    height: i32,
    alpha: i32,
) {
    if width == 0 {
        return;
    }
    let width = width.wrapping_add(15) & 0xFFF0;
    if height == 0 {
        return;
    }
    let strip_height = STRIP_TEXELS / width;
    list.push(Command::CallList(Address::Static(
        StaticData::ShadowBlitSetup,
    )));
    list.push(Command::SetBlendColor(Rgba8::new(0, 0, 0, 1)));
    list.push(Command::SetPrimColor {
        min_level: 0,
        lod_fraction: 0,
        color: Rgba8::new(0, 0, 0, ((alpha << 7) / 255) as u8),
    });
    let end = y.wrapping_add(height);
    list.push(Command::SetTextureImage {
        format: ImageFormat::ColorIndex,
        size: PixelSize::Bits8,
        width: IMAGE_WIDTH,
        image: Address::Image(image),
    });
    let line = (((width + 7) >> 3) & 0x1FF) as u16;
    list.push(Command::SetTile {
        format: ImageFormat::ColorIndex,
        size: PixelSize::Bits8,
        line,
        memory_offset: 0,
        tile: TileIndex::LOAD,
        palette: 0,
        t: TileWrap::CLAMP,
        s: TileWrap::CLAMP,
    });
    list.push(Command::SetTile {
        format: ImageFormat::ColorIndex,
        size: PixelSize::Bits8,
        line,
        memory_offset: 0,
        tile: TileIndex::RENDER,
        palette: 0,
        t: TileWrap::CLAMP,
        s: TileWrap::CLAMP,
    });
    // The original shrinks its strip height for the last strip; after that
    // strip the loop ends, so the shorter of the two is the same sequence.
    let mut top = y;
    while top < end {
        let rows = strip_height.min(end.wrapping_sub(top));
        assert!(
            rows > 0,
            "the original's strip height is 0: it never leaves the loop"
        );
        let last_column = x.wrapping_add(width).wrapping_sub(1);
        let last_row = top.wrapping_add(rows).wrapping_sub(1);
        list.push(Command::LoadSync);
        list.push(Command::LoadTile {
            tile: TileIndex::LOAD,
            left: TexelCoord::from_texels(x),
            top: TexelCoord::from_texels(top),
            right: TexelCoord::from_texels(last_column),
            bottom: TexelCoord::from_texels(last_row),
        });
        list.push(Command::SetTileSize {
            tile: TileIndex::RENDER,
            left: TexelCoord::from_texels(x),
            top: TexelCoord::from_texels(top),
            right: TexelCoord::from_texels(last_column),
            bottom: TexelCoord::from_texels(last_row),
        });
        list.push(Command::TextureRectangle {
            tile: TileIndex::RENDER,
            left: ScreenCoord::from_pixels_wrapping(x),
            top: ScreenCoord::from_pixels_wrapping(top),
            right: ScreenCoord::from_pixels_wrapping(x.wrapping_add(width)),
            bottom: ScreenCoord::from_pixels_wrapping(top.wrapping_add(rows)),
            s: x.wrapping_shl(5) as i16,
            t: top.wrapping_shl(5) as i16,
            ds_dx: TEXTURE_STEP,
            dt_dy: TEXTURE_STEP,
        });
        top = top.wrapping_add(rows);
    }
    list.push(Command::CallList(Address::Static(
        StaticData::ShadowBlitEnd,
    )));
}

/// Sets the model renderer up for the shadow's model: the environment and
/// primitive colours from the two blocks of the build (the original copies
/// them to its frame first) and the render mode 3.
#[doc(alias = "func_800A61D4")]
pub fn begin_shadow_model_draw(
    settings: &mut DrawSettings,
    environment: &[i32; 4],
    primitive: &[i32; 4],
) {
    settings.set_colors(environment, primitive);
    settings.set_render_mode(SHADOW_RENDER_MODE);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn blit(width: i32, height: i32) -> DisplayList {
        let mut list = DisplayList::new();
        blit_shadow_image(&mut list, ImageHandle(1), 10, 20, width, height, 255);
        list
    }

    #[test]
    fn an_empty_rectangle_writes_nothing() {
        assert!(blit(0, 5).is_empty());
        assert!(blit(5, 0).is_empty());
    }

    #[test]
    fn a_rectangle_is_drawn_in_strips_of_4096_texels() {
        // 100 wide rounds up to 112: 4096 / 112 = 36 rows a strip, so 100
        // rows are three strips; each strip is a load, a size and a
        // rectangle.
        let list = blit(100, 100);
        let rectangles = list
            .commands()
            .iter()
            .filter(|command| matches!(command, Command::TextureRectangle { .. }))
            .count();
        assert_eq!(rectangles, 3);
        assert_eq!(list.len(), 7 + 3 * 4);
    }

    #[test]
    fn the_alpha_is_scaled_to_the_range_zero_to_128() {
        let list = blit(16, 1);
        assert_eq!(
            list.commands()[2],
            Command::SetPrimColor {
                min_level: 0,
                lod_fraction: 0,
                color: Rgba8::new(0, 0, 0, 128),
            }
        );
    }

    #[test]
    #[should_panic(expected = "never leaves")]
    fn a_width_over_4096_never_ends_in_the_original() {
        let _ = blit(5000, 1);
    }

    #[test]
    #[should_panic(expected = "divide by zero")]
    fn a_width_that_rounds_to_zero_divides_by_zero() {
        let _ = blit(-1, 1);
    }
}
