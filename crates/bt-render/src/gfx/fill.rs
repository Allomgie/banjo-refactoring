//! Filled rectangles: a colour, black, or the farthest depth.
//!
//! Ported from the last four functions of `core2/1E95650.c` (decomp
//! `dd255b2`); the rest of that file draws particles
//! (`bt_render::particles`).
//!
//! # What the original does
//!
//! Each helper writes three commands: a call of a static list that puts
//! the RDP into fill mode, the fill colour, and the rectangle. The
//! rectangle is given by its corner, width and height; the command takes
//! the two corners inclusive, each clamped to 0 from below. The frame
//! set-up clears the colour image with the black fill and the depth image
//! with the depth fill, for which it binds the depth image as the colour
//! image first ([`frame`](super::frame)).
//!
//! | Original | Rust |
//! |---|---|
//! | `func_800BC410` | [`fill_active_scissor`] |
//! | `func_800BC474` | [`fill_rectangle`] |
//! | `func_800BC580` | [`fill_rectangle_black`] |
//! | `func_800BC5B0` | [`fill_rectangle_farthest_depth`] |
//!
//! Nothing is deferred.
//!
//! # Equivalence decisions
//!
//! - **One body.** `func_800BC5B0` is a copy of `func_800BC474` with
//!   another fill colour (the word `0xFFFCFFFC`, two depth pixels of the
//!   largest depth). Both go through one private function that takes the
//!   fill.
//! - **The colour** of `func_800BC474` is three `s32`. `GPACK_RGBA5551`
//!   keeps bits 3 to 7 of each, so only the low byte of each argument
//!   counts, and the port takes an [`Rgb8`]. The alpha bit is always set.
//! - **The edges** are computed in 32-bit integers that wrap, as the
//!   original's do, and the command keeps the low 10 bits of each
//!   ([`ScreenCoord::from_whole_pixels`]).
//! - **Declared types.** `func_800BC410` and `func_800BC580` declare the
//!   cursor as `s32`, and `func_800BC474` is a K&R definition; the
//!   arguments are what the bodies use them as.
//!
//! # Functions without a caller
//!
//! [`fill_active_scissor`] (`func_800BC410`).

use bt_core::math::color::Rgb8;

use super::display_list::{Address, Command, DisplayList, FillColor, ScreenCoord, StaticData};
use super::frame::FrameState;
use super::modes::{DepthPixel, Rgba5551};

/// The three commands of a fill: the fill-mode list, the fill, and the
/// rectangle from `(x, y)` to `(x + width - 1, y + height - 1)`, each
/// coordinate at least 0.
fn fill(list: &mut DisplayList, x: i32, y: i32, width: i32, height: i32, color: FillColor) {
    list.push(Command::CallList(Address::Static(
        StaticData::FillRectangleSetup,
    )));
    list.push(Command::SetFillColor(color));
    let right = x.wrapping_add(width).wrapping_sub(1);
    let bottom = y.wrapping_add(height).wrapping_sub(1);
    list.push(Command::FillRectangle {
        left: ScreenCoord::from_whole_pixels(x.max(0)),
        top: ScreenCoord::from_whole_pixels(y.max(0)),
        right: ScreenCoord::from_whole_pixels(right.max(0)),
        bottom: ScreenCoord::from_whole_pixels(bottom.max(0)),
    });
}

/// Fills the active scissor rectangle with an opaque colour.
///
/// No caller in the game (decomp `dd255b2`).
#[doc(alias = "func_800BC410")]
pub fn fill_active_scissor(list: &mut DisplayList, frame: &FrameState, color: Rgb8) {
    let scissor = frame.active_scissor();
    fill_rectangle(
        list,
        i32::from(scissor.x),
        i32::from(scissor.y),
        i32::from(scissor.width),
        i32::from(scissor.height),
        color,
    );
}

/// Fills a rectangle of the colour image with an opaque colour, of which
/// the 16-bit pixel keeps the top five bits of each channel.
#[doc(alias = "func_800BC474")]
pub fn fill_rectangle(
    list: &mut DisplayList,
    x: i32,
    y: i32,
    width: i32,
    height: i32,
    color: Rgb8,
) {
    let pixel = Rgba5551::from_rgb8(color, true);
    fill(list, x, y, width, height, FillColor::Color(pixel));
}

/// Fills a rectangle of the colour image with opaque black.
#[doc(alias = "func_800BC580")]
pub fn fill_rectangle_black(list: &mut DisplayList, x: i32, y: i32, width: i32, height: i32) {
    fill_rectangle(list, x, y, width, height, Rgb8::new(0, 0, 0));
}

/// Fills a rectangle with the farthest depth: the clear of the depth
/// image, which the caller has bound as the colour image.
#[doc(alias = "func_800BC5B0")]
pub fn fill_rectangle_farthest_depth(
    list: &mut DisplayList,
    x: i32,
    y: i32,
    width: i32,
    height: i32,
) {
    fill(
        list,
        x,
        y,
        width,
        height,
        FillColor::Depth(DepthPixel::FARTHEST),
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rectangle(x: i32, y: i32, width: i32, height: i32) -> [u16; 4] {
        let mut list = DisplayList::new();
        fill_rectangle_black(&mut list, x, y, width, height);
        match list.commands() {
            [
                Command::CallList(Address::Static(StaticData::FillRectangleSetup)),
                Command::SetFillColor(FillColor::Color(pixel)),
                Command::FillRectangle {
                    left,
                    top,
                    right,
                    bottom,
                },
            ] => {
                assert_eq!(*pixel, Rgba5551::new(0, 0, 0, true));
                [left, top, right, bottom].map(|edge| edge.quarters() / 4)
            }
            other => panic!("{other:?}"),
        }
    }

    #[test]
    fn the_far_corner_is_inclusive() {
        assert_eq!(rectangle(0, 0, 304, 228), [0, 0, 303, 227]);
        assert_eq!(rectangle(10, 20, 1, 1), [10, 20, 10, 20]);
    }

    #[test]
    fn the_edges_are_clamped_to_zero_and_wrap_at_1024() {
        assert_eq!(rectangle(-5, -6, 10, 20), [0, 0, 4, 13]);
        assert_eq!(rectangle(-5, -6, 2, 3), [0, 0, 0, 0]);
        assert_eq!(rectangle(0, 0, 0, 0), [0, 0, 0, 0]);
        assert_eq!(rectangle(1000, 1024, 100, 2), [1000, 0, 75, 1]);
        // The sums wrap in 32 bits before the clamp.
        assert_eq!(rectangle(i32::MAX, 1, 2, i32::MAX), [1023, 1, 0, 1023]);
    }

    #[test]
    fn the_fills_differ_in_the_colour_only() {
        let mut depth = DisplayList::new();
        fill_rectangle_farthest_depth(&mut depth, 1, 2, 3, 4);
        let mut color = DisplayList::new();
        fill_rectangle(&mut color, 1, 2, 3, 4, Rgb8::new(0xFF, 0x80, 0x08));
        assert_eq!(depth.commands()[0], color.commands()[0]);
        assert_eq!(depth.commands()[2], color.commands()[2]);
        assert_eq!(
            depth.commands()[1],
            Command::SetFillColor(FillColor::Depth(DepthPixel::FARTHEST))
        );
        assert_eq!(
            color.commands()[1],
            Command::SetFillColor(FillColor::Color(Rgba5551::new(31, 16, 1, true)))
        );
    }

    #[test]
    fn the_scissor_fill_takes_the_active_scissor() {
        let mut frame = FrameState::new();
        let mut scratch = DisplayList::new();
        frame.set_scissor(&mut scratch, 8, 16, 100, 50);
        let mut list = DisplayList::new();
        fill_active_scissor(&mut list, &frame, Rgb8::new(0, 0, 0));
        let mut expected = DisplayList::new();
        fill_rectangle_black(&mut expected, 8, 16, 100, 50);
        assert_eq!(list, expected);
    }
}
