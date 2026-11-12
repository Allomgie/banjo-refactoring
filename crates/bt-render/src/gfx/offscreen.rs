//! The off-screen target: a small colour image of the game's own that a
//! frame can be drawn into instead of the frame buffer.
//!
//! Ported from `core2/1EC1990.c` (decomp `dd255b2`), all five functions.
//! The one caller of the first four is the special-sequence code of
//! `core2/1E831D0.c`; the image is read by the Jiggywiggy puzzle
//! (`overlays/ch/jiggy/gamenew.c`), which shows the picture on its pieces.
//!
//! # What the original does
//!
//! It allocates 160 by 128 pixels of 16 bits on the heap (with 64 bytes to
//! spare, to start the image at a multiple of 64 bytes), makes the image
//! the render target, and at the start of a frame's drawing sets the frame
//! up for it.
//!
//! | Original | Rust |
//! |---|---|
//! | `func_800E80A0` | [`OffscreenTarget::allocate`] |
//! | `func_800E8104` | [`Screen::free_offscreen_target`] |
//! | `func_800E8144` | [`Screen::select_offscreen_target`] |
//! | `func_800E817C` | [`Screen::begin_offscreen_frame`] |
//! | `func_800E81D0` | [`OffscreenTarget::image`](method@OffscreenTarget::image) |
//!
//! | Original global | Rust |
//! |---|---|
//! | `D_8012D5F0` (the image, at a multiple of 64 bytes) | the handle of [`OffscreenTarget::Live`] and [`OffscreenTarget::Freed`] |
//! | `D_8012D5F4` (the heap block) | [`OffscreenTarget::is_allocated`] |
//!
//! Nothing is deferred.
//!
//! # Equivalence decisions
//!
//! - **The image** is an image of the platform, as the frame buffer is:
//!   the port asks for it ([`TargetEnvironment::create_color_image`]) and
//!   holds its [`ImageHandle`], where the original takes memory from the
//!   heap and passes its address to the RDP. The alignment to 64 bytes is
//!   the platform's business.
//! - **The image after the free.** `func_800E8104` frees the block and
//!   clears its pointer, but not the pointer to the image, which
//!   `func_800E81D0` goes on returning. The port keeps the handle too, in
//!   [`OffscreenTarget::Freed`] (docs/DEVIATIONS.md §1).
//! - **`func_800E817C`** first makes the frame buffer the render target
//!   again, and only then clears and binds: the frame is set up for the
//!   frame buffer in its full size, not for the off-screen image. The port
//!   does what the original does.
//! - **Declared types.** `func_800E8104` and `func_800E817C` are declared
//!   to return an `int` and `func_800E8144` an `s32`; none returns
//!   anything. `func_800E817C` declares the cursor as `s32`, and its one
//!   caller passes no argument at all (`core2/1E831D0.c`,
//!   docs/DECOMP_NOTES.md).

use super::display_list::{DisplayList, ImageHandle};
use super::frame::set_color_image;
use super::render_target::{FrameBridge, TargetEnvironment};
use super::screen::Screen;
use super::split_screen::ViewEnvironment;

/// The width of the off-screen image in pixels.
pub const OFFSCREEN_WIDTH: u16 = 160;
/// The height of the off-screen image in pixels.
pub const OFFSCREEN_HEIGHT: u16 = 128;

/// The off-screen target (catalogue entry `OffscreenTarget`): the image
/// (`D_8012D5F0`) and whether its heap block is allocated (`D_8012D5F4`).
/// It starts zeroed, as the original's memory does: no image.
#[doc(alias = "D_8012D5F0")]
#[doc(alias = "D_8012D5F4")]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum OffscreenTarget {
    /// No image was ever allocated.
    #[default]
    Unallocated,
    /// The image is allocated.
    Live(ImageHandle),
    /// The image was freed; its handle is still handed out.
    Freed(ImageHandle),
}

impl OffscreenTarget {
    /// No image.
    pub const fn new() -> OffscreenTarget {
        OffscreenTarget::Unallocated
    }

    /// Allocates the image, unless it is allocated.
    #[doc(alias = "func_800E80A0")]
    pub fn allocate(&mut self, env: &mut impl TargetEnvironment) {
        if !self.is_allocated() {
            *self =
                OffscreenTarget::Live(env.create_color_image(OFFSCREEN_WIDTH, OFFSCREEN_HEIGHT));
        }
    }

    /// The image, also after it was freed; `None` before the first
    /// allocation.
    #[doc(alias = "func_800E81D0")]
    pub fn image(&self) -> Option<ImageHandle> {
        match *self {
            OffscreenTarget::Unallocated => None,
            OffscreenTarget::Live(image) | OffscreenTarget::Freed(image) => Some(image),
        }
    }

    /// Whether the image is allocated (the original's block pointer is not
    /// 0).
    pub fn is_allocated(&self) -> bool {
        matches!(self, OffscreenTarget::Live(_))
    }
}

impl Screen {
    /// Frees the off-screen image, if it is allocated, and makes the frame
    /// buffer the render target.
    #[doc(alias = "func_800E8104")]
    pub fn free_offscreen_target(&mut self, env: &mut (impl TargetEnvironment + ViewEnvironment)) {
        if let OffscreenTarget::Live(image) = self.offscreen {
            env.free_color_image(image);
            self.offscreen = OffscreenTarget::Freed(image);
        }
        self.reset_render_target(env);
    }

    /// Makes the off-screen image the render target, if it is allocated.
    #[doc(alias = "func_800E8144")]
    pub fn select_offscreen_target(&mut self, env: &mut impl ViewEnvironment) {
        if let OffscreenTarget::Live(image) = self.offscreen {
            self.set_render_target(
                env,
                Some(image),
                i32::from(OFFSCREEN_WIDTH),
                i32::from(OFFSCREEN_HEIGHT),
            );
        }
    }

    /// Sets a frame up while the off-screen image is allocated: makes the
    /// frame buffer the render target, clears the depth image, binds and
    /// clears the colour image, and binds the current pane. Without the
    /// image nothing happens.
    ///
    /// # Panics
    ///
    /// If there is no current pane, or it is not in use
    /// ([`Screen::bind_current_pane`]).
    #[doc(alias = "func_800E817C")]
    pub fn begin_offscreen_frame(
        &mut self,
        list: &mut DisplayList,
        env: &mut (impl TargetEnvironment + ViewEnvironment),
    ) {
        if !self.offscreen.is_allocated() {
            return;
        }
        self.reset_render_target(env);
        let mut bridge = FrameBridge::new(&self.target, env);
        self.frame.clear_depth_image(list, &mut bridge);
        set_color_image(list, &mut bridge);
        self.frame.clear_color_image(list, &mut bridge);
        self.bind_current_pane(list);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gfx::display_list::{Address, Command};
    use crate::gfx::render_target::RenderTarget;
    use crate::gfx::screen::testing::{DEPTH, Env, FIRST_IMAGE, FRAME_BUFFER, layouts};
    use crate::gfx::split_screen::FULL_SCREEN_PANE;

    fn screen(env: &mut Env) -> Screen {
        let mut screen = Screen::new(layouts());
        screen.reset_render_target(env);
        screen.split.init(&mut screen.viewports, env);
        env.asked.clear();
        screen
    }

    #[test]
    fn the_image_is_allocated_once() {
        let mut env = Env::default();
        let mut target = OffscreenTarget::new();
        assert_eq!(target.image(), None);
        target.allocate(&mut env);
        target.allocate(&mut env);
        assert_eq!(env.asked, ["create 160x128"]);
        assert_eq!(target.image(), Some(FIRST_IMAGE));
    }

    #[test]
    fn selecting_makes_the_image_the_target_and_freeing_goes_back() {
        let mut env = Env::default();
        let mut screen = screen(&mut env);
        screen.select_offscreen_target(&mut env);
        assert_eq!(screen.target.image, None);
        screen.offscreen.allocate(&mut env);
        screen.select_offscreen_target(&mut env);
        assert_eq!(
            screen.target,
            RenderTarget {
                width: 160,
                height: 128,
                image: Some(FIRST_IMAGE)
            }
        );
        assert_eq!(
            screen
                .split
                .pane_rect(&screen.viewports, FULL_SCREEN_PANE)
                .width,
            160
        );
        env.asked.clear();
        screen.free_offscreen_target(&mut env);
        assert_eq!(env.asked[0], format!("free {FIRST_IMAGE:?}"));
        assert_eq!(screen.target.image, None);
        assert_eq!(screen.target.width, 304);
        // The image is still handed out, and selecting it does nothing.
        assert_eq!(screen.offscreen.image(), Some(FIRST_IMAGE));
        assert!(!screen.offscreen.is_allocated());
        screen.select_offscreen_target(&mut env);
        assert_eq!(screen.target.image, None);
        // Freeing again frees nothing.
        env.asked.clear();
        screen.free_offscreen_target(&mut env);
        assert!(env.asked.is_empty());
    }

    #[test]
    fn the_frame_is_set_up_for_the_frame_buffer() {
        let mut env = Env::default();
        let mut screen = screen(&mut env);
        let mut list = DisplayList::new();
        screen.begin_offscreen_frame(&mut list, &mut env);
        assert!(list.is_empty());
        assert!(env.asked.is_empty());

        env.depth = Some(DEPTH);
        screen.offscreen.allocate(&mut env);
        screen.select_offscreen_target(&mut env);
        env.asked.clear();
        screen.begin_offscreen_frame(&mut list, &mut env);
        // The target is the frame buffer again.
        assert_eq!(screen.target.image, None);
        let images: Vec<Address> = list
            .commands()
            .iter()
            .filter_map(|command| match command {
                Command::SetColorImage { image, width, .. } => {
                    assert_eq!(*width, 304);
                    Some(*image)
                }
                _ => None,
            })
            .collect();
        assert_eq!(
            images,
            [Address::Image(DEPTH), Address::Image(FRAME_BUFFER)]
        );
        // The depth clear (colour image, scissor, three of the fill), the
        // colour image, its clear (three), and the pane (sync and
        // viewport; the scissor is the active one).
        assert_eq!(list.len(), 11);
        assert_eq!(list.commands()[9], Command::PipeSync);
        assert!(matches!(list.commands()[10], Command::SetViewport(_)));
        assert_eq!(
            env.asked,
            [
                "fit 1 to 0",
                "lens 4 40 1",
                "depth",
                "paused",
                "frame buffer"
            ]
        );
    }
}
