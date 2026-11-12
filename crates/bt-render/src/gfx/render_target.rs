//! The render target: the image the frame is drawn into, and its size.
//!
//! Ported from the end of `core2/1E82660.c` (decomp `dd255b2`): the three
//! functions of that file the mapping gives to this module. The rest of the
//! file binds the players' cameras to the panes of the split screen
//! (`bt_game::subsystems::camera`).
//!
//! # What the original does
//!
//! The game usually draws into the frame buffer of the platform, 304 by
//! 228 pixels. For some pictures it draws into a buffer of its own instead
//! ([`offscreen`](super::offscreen)): `func_800A9828` makes an image of a
//! given size the target, and with no image and no size goes back to the
//! frame buffer. A change of the target forgets the active scissor, makes
//! the frame scissor the whole target, and lays the panes of the split
//! screen out for the target's size.
//!
//! | Original | Rust |
//! |---|---|
//! | `func_800A9800` | [`Screen::reset_render_target`] |
//! | `func_800A9828` | [`Screen::set_render_target`] |
//! | `func_800A989C` | [`RenderTarget::color_image`] |
//!
//! | Original global | Rust |
//! |---|---|
//! | `D_80127750` | [`RenderTarget::width`] |
//! | `D_80127752` | [`RenderTarget::height`] |
//! | `D_80127754` | [`RenderTarget::image`] |
//!
//! Nothing is deferred.
//!
//! # Shape of the port
//!
//! [`RenderTarget`] is the three globals; the frame set-up
//! ([`frame`](super::frame)) takes it where the original reads them. What
//! the target asks of the platform is a [`FrameEnvironment`] (the frame
//! buffer); a [`TargetEnvironment`] creates and frees the images of the
//! targets as well.
//!
//! # Equivalence decisions
//!
//! - **The image** is an [`ImageHandle`], and `None` where the original
//!   holds NULL: the frame buffer, which the platform names
//!   ([`FrameEnvironment::frame_buffer`]).
//! - **The size** is stored in 16 bits. A width or height of 0 selects the
//!   default; any other value is stored as its low 16 bits, so 65536
//!   selects a width of 0 and not the default.
//! - **`func_800A9828`** is a K&R definition with three `s32`, and
//!   `func_800A9800` is declared to return an `int` and returns nothing.
//! - **Pixel sizes** are `i32` at the interface, as the original's
//!   parameters are; the 16-bit fields of [`RenderTarget`] are where they
//!   are truncated.

use super::display_list::ImageHandle;
use super::frame::{FrameEnvironment, LayoutRect};
use super::screen::{SCREEN_HEIGHT, SCREEN_WIDTH, Screen};
use super::split_screen::ViewEnvironment;

/// What the targets of their own ask of the platform
/// (`bt_platform::gfx_backend`) on top of the frame set-up's questions.
pub trait TargetEnvironment: FrameEnvironment {
    /// Creates a 16-bit colour image of this size in pixels for the game
    /// to draw into (the original takes it from the heap).
    fn create_color_image(&mut self, width: i32, height: i32) -> ImageHandle;

    /// Frees an image of [`create_color_image`](Self::create_color_image).
    fn free_color_image(&mut self, image: ImageHandle);
}

/// The render target (catalogue entry `RenderTarget`). It starts zeroed,
/// as the original's memory does; the first reset gives it the size of the
/// frame buffer.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct RenderTarget {
    /// The width in pixels.
    #[doc(alias = "D_80127750")]
    pub width: i16,
    /// The height in pixels.
    #[doc(alias = "D_80127752")]
    pub height: i16,
    /// The image that is drawn into; `None` for the platform's frame
    /// buffer.
    #[doc(alias = "D_80127754")]
    pub image: Option<ImageHandle>,
}

impl RenderTarget {
    /// The target before anything was set: zeroed.
    pub const fn new() -> RenderTarget {
        RenderTarget {
            width: 0,
            height: 0,
            image: None,
        }
    }

    /// The whole target: from the origin, of its width and height.
    pub fn rect(&self) -> LayoutRect {
        LayoutRect::new(0, 0, i32::from(self.width), i32::from(self.height))
    }

    /// The image that is drawn into: the target's own, or the frame buffer
    /// of the platform.
    #[doc(alias = "func_800A989C")]
    pub fn color_image(&self, env: &mut impl FrameEnvironment) -> ImageHandle {
        match self.image {
            Some(image) => image,
            None => env.frame_buffer(),
        }
    }
}

impl Screen {
    /// Makes an image the render target, or the frame buffer if `image` is
    /// `None`. A width or height of 0 is the frame buffer's; any other is
    /// stored as its low 16 bits. The active scissor is forgotten, the
    /// frame scissor becomes the whole target, and the split screen is told
    /// the size, which lays its panes out if it changed.
    #[doc(alias = "func_800A9828")]
    pub fn set_render_target(
        &mut self,
        env: &mut impl ViewEnvironment,
        image: Option<ImageHandle>,
        width: i32,
        height: i32,
    ) {
        let width = if width != 0 { width } else { SCREEN_WIDTH };
        let height = if height != 0 { height } else { SCREEN_HEIGHT };
        self.target.image = image;
        // The fields keep the low 16 bits.
        self.target.width = width as i16;
        self.target.height = height as i16;
        self.frame.reset_scissor(&self.target);
        self.split.set_screen_size(
            &mut self.viewports,
            env,
            i32::from(self.target.width),
            i32::from(self.target.height),
        );
    }

    /// Makes the frame buffer in its full size the render target.
    #[doc(alias = "func_800A9800")]
    pub fn reset_render_target(&mut self, env: &mut impl ViewEnvironment) {
        self.set_render_target(env, None, 0, 0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gfx::frame::ScreenRect;
    use crate::gfx::screen::testing::{Env, FRAME_BUFFER, layouts};

    #[test]
    fn the_target_is_its_own_image_or_the_frame_buffer() {
        let mut env = Env::default();
        let mut target = RenderTarget::new();
        assert_eq!(target.color_image(&mut env), FRAME_BUFFER);
        assert_eq!(env.asked, ["frame buffer"]);
        target.image = Some(ImageHandle(9));
        assert_eq!(target.color_image(&mut env), ImageHandle(9));
        assert_eq!(env.asked.len(), 1);
    }

    #[test]
    fn a_reset_selects_the_frame_buffer_and_its_size() {
        let mut env = Env::default();
        let mut screen = Screen::new(layouts());
        screen.frame.active_scissor.width = 5;
        screen.reset_render_target(&mut env);
        assert_eq!(
            screen.target,
            RenderTarget {
                width: 304,
                height: 228,
                image: None
            }
        );
        assert_eq!(screen.frame.active_scissor, ScreenRect::default());
        assert_eq!(
            screen.frame.frame_scissor,
            ScreenRect {
                x: 0,
                y: 0,
                width: 304,
                height: 228
            }
        );
        // The panes were laid out for the new size.
        assert_eq!(
            (screen.split.half_width, screen.split.half_height),
            (152, 114)
        );
        assert_eq!(env.asked, ["lens 4 40 1"]);
        // The same target again lays nothing out.
        screen.reset_render_target(&mut env);
        assert_eq!(env.asked.len(), 1);
    }

    #[test]
    fn a_target_of_another_size_keeps_the_low_16_bits() {
        let mut env = Env::default();
        let mut screen = Screen::new(layouts());
        screen.set_render_target(&mut env, Some(ImageHandle(3)), 160, 128);
        assert_eq!(
            screen.target,
            RenderTarget {
                width: 160,
                height: 128,
                image: Some(ImageHandle(3))
            }
        );
        assert_eq!(screen.frame.frame_scissor.width, 160);
        assert_eq!(screen.split.half_height, 64);
        // 0 is the default for each of the two; 65536 is not 0.
        screen.set_render_target(&mut env, None, 0, 0x1_0000);
        assert_eq!((screen.target.width, screen.target.height), (304, 0));
        screen.set_render_target(&mut env, None, 0x1_0001, -1);
        assert_eq!((screen.target.width, screen.target.height), (1, -1));
    }
}
