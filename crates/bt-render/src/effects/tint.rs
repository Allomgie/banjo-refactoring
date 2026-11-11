//! The screen tint: a translucent rectangle of one colour.
//!
//! Ported from `core2/1E93280.c` (decomp `dd255b2`), three functions. The
//! screen flashes ([`super::screen_flash`]), the underwater view and the
//! cinematic bars draw their rectangles with it.
//!
//! # What the original does
//!
//! The rectangle is a texture rectangle drawn after a fixed list that sets
//! the RDP up (`D_8011A6E0`, data of the build: a [`StaticData`] name here).
//! The list makes the rectangle take its colour from the fog colour of the
//! RDP, so the colour and the alpha of the tint are written as a *fog
//! colour* command, which the fog of [`super::fog`] has to write again
//! afterwards: every function here ends by clearing the fog's flag
//! ([`FogState::invalidate_color`], `func_800D2CC4`).
//!
//! | Original | Rust |
//! |---|---|
//! | `func_800B9990` | [`call_tint_setup`] |
//! | `func_800B99CC` | [`tint_active_scissor`] |
//! | `func_800B9A24` | [`tint_rectangle`] |
//!
//! Nothing is deferred.
//!
//! # Equivalence decisions
//!
//! - **Colour and alpha.** The command packs each with `_SHIFTL(v, s, 8)`,
//!   which keeps the low byte of the `s32`: the port takes the `s32`s and
//!   keeps their low bytes.
//! - **Edges.** The rectangle is given by its corner and size. The four
//!   edges are `s32` sums times 4 that wrap, and the command keeps their
//!   low 12 bits ([`ScreenCoord::from_quarters_wrapping`]); nothing is
//!   clipped. The texture coordinates are 0 and the steps 0x100.
//! - **The scissor** of `func_800B99CC` is read through
//!   [`FrameState::active_scissor`] (`func_800E7FCC`), which the original
//!   fills into four `s32`.
//! - **The cursor.** `func_800B9990` takes the cursor as `u8 **`; the others
//!   as `Gfx **` and `s32`. All are the list.

use crate::gfx::display_list::{Address, Command, DisplayList, ScreenCoord, StaticData, TileIndex};
use crate::gfx::frame::FrameState;
use bt_core::math::color::Rgba8;

use super::fog::FogState;

/// The step of the texture coordinates the original writes, in 1/1024
/// texels per pixel, for both directions.
const TEXTURE_STEP: i16 = 0x100;

/// Calls the tint's set-up list and marks the fog colour as lost.
///
/// Called by the evil spirit and the radar overlays to prepare their own
/// rectangles.
#[doc(alias = "func_800B9990")]
pub fn call_tint_setup(list: &mut DisplayList, fog: &mut FogState) {
    list.push(Command::CallList(Address::Static(StaticData::TintSetup)));
    fog.invalidate_color();
}

/// Tints the area the RDP currently draws into: the active scissor.
#[doc(alias = "func_800B99CC")]
pub fn tint_active_scissor(
    list: &mut DisplayList,
    fog: &mut FogState,
    frame: &FrameState,
    alpha: i32,
    color: [i32; 3],
) {
    let scissor = frame.active_scissor();
    tint_rectangle(
        list,
        fog,
        alpha,
        color,
        i32::from(scissor.x),
        i32::from(scissor.y),
        i32::from(scissor.width),
        i32::from(scissor.height),
    );
}

/// Draws a translucent rectangle from `(x, y)` of the given size.
#[doc(alias = "func_800B9A24")]
#[allow(clippy::too_many_arguments)]
pub fn tint_rectangle(
    list: &mut DisplayList,
    fog: &mut FogState,
    alpha: i32,
    color: [i32; 3],
    x: i32,
    y: i32,
    width: i32,
    height: i32,
) {
    list.push(Command::CallList(Address::Static(StaticData::TintSetup)));
    list.push(Command::SetFogColor(Rgba8::new(
        color[0] as u8,
        color[1] as u8,
        color[2] as u8,
        alpha as u8,
    )));
    let quarters = |pixels: i32| ScreenCoord::from_quarters_wrapping(pixels.wrapping_mul(4));
    list.push(Command::TextureRectangle {
        tile: TileIndex::RENDER,
        left: quarters(x),
        top: quarters(y),
        right: quarters(x.wrapping_add(width)),
        bottom: quarters(y.wrapping_add(height)),
        s: 0,
        t: 0,
        ds_dx: TEXTURE_STEP,
        dt_dy: TEXTURE_STEP,
    });
    fog.invalidate_color();
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gfx::frame::ScreenRect;

    #[test]
    fn a_tint_is_the_setup_the_colour_and_the_rectangle() {
        let mut list = DisplayList::new();
        let mut fog = FogState::new();
        fog.color_sent = true;
        tint_rectangle(&mut list, &mut fog, 0x1_80, [1, 0x1_02, -1], 10, 20, 30, 40);
        assert!(!fog.color_sent);
        assert_eq!(list.len(), 3);
        assert_eq!(
            list.commands()[1],
            Command::SetFogColor(Rgba8::new(1, 2, 255, 0x80))
        );
        assert_eq!(
            list.commands()[2],
            Command::TextureRectangle {
                tile: TileIndex::RENDER,
                left: ScreenCoord::from_quarters(40),
                top: ScreenCoord::from_quarters(80),
                right: ScreenCoord::from_quarters(160),
                bottom: ScreenCoord::from_quarters(240),
                s: 0,
                t: 0,
                ds_dx: 0x100,
                dt_dy: 0x100,
            }
        );
    }

    #[test]
    fn the_edges_wrap_to_twelve_bits() {
        let mut list = DisplayList::new();
        let mut fog = FogState::new();
        tint_rectangle(&mut list, &mut fog, 0, [0; 3], 1024, -1, 0, 0);
        let Command::TextureRectangle { left, top, .. } = list.commands()[2] else {
            panic!()
        };
        assert_eq!((left.quarters(), top.quarters()), (0, 0xFFC));
    }

    #[test]
    fn the_active_scissor_is_tinted() {
        let mut frame = FrameState::new();
        frame.active_scissor = ScreenRect {
            x: 8,
            y: 4,
            width: 304,
            height: 228,
        };
        let mut list = DisplayList::new();
        let mut fog = FogState::new();
        tint_active_scissor(&mut list, &mut fog, &frame, 255, [0; 3]);
        let Command::TextureRectangle { left, right, .. } = list.commands()[2] else {
            panic!()
        };
        assert_eq!((left.quarters(), right.quarters()), (32, 1248));
    }

    #[test]
    fn the_setup_alone_loses_the_fog_colour() {
        let mut list = DisplayList::new();
        let mut fog = FogState::new();
        fog.color_sent = true;
        call_tint_setup(&mut list, &mut fog);
        assert_eq!(list.len(), 1);
        assert!(!fog.color_sent);
    }
}
