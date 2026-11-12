//! The screen: the state of what a frame is drawn onto, in one place.
//!
//! This module ports no function of its own. It holds [`Screen`], the
//! value that the functions which cross the original's files work on: a
//! change of the render target resets the scissors and lays the split
//! screen out, binding a pane sets the frame scissor and the viewport, and
//! the off-screen target does all of it. Each of these functions is a
//! method of [`Screen`] in the module of its original file:
//!
//! | Module | Methods |
//! |---|---|
//! | [`render_target`](super::render_target) (`core2/1E82660.c`) | [`Screen::set_render_target`], [`Screen::reset_render_target`] |
//! | [`split_screen`](super::split_screen) (`core2/1E80A70.c`) | [`Screen::bind_current_pane`], [`Screen::begin_frame`], [`Screen::bind_full_screen_pane`] |
//! | [`offscreen`](super::offscreen) (`core2/1EC1990.c`) | [`Screen::free_offscreen_target`], [`Screen::select_offscreen_target`], [`Screen::begin_offscreen_frame`] |
//!
//! The buffers of the frame ([`arena`](super::arena)) are not part of it:
//! the functions here write into the list they are given, which is
//! usually the one of those buffers.

use super::frame::FrameState;
use super::offscreen::OffscreenTarget;
use super::render_target::RenderTarget;
use super::split_screen::{PaneLayout, SplitScreen};
use super::viewport::ViewportPool;

/// The width of the frame buffer in pixels: the default of the render
/// target, the screen a viewport is clamped to, and the width of the frame
/// copy.
pub const SCREEN_WIDTH: i32 = 304;
/// The height of the frame buffer in pixels.
pub const SCREEN_HEIGHT: i32 = 228;

/// The state of what a frame is drawn onto. Every part starts zeroed, as
/// the original's memory does.
#[derive(Debug, Clone, PartialEq)]
pub struct Screen {
    /// The scissors and the face culling of the frame set-up
    /// (`core2/1EC1380.c`).
    pub frame: FrameState,
    /// The render target (`core2/1E82660.c`).
    pub target: RenderTarget,
    /// The viewport pool (`core1/1E2C940.c`).
    pub viewports: ViewportPool,
    /// The split screen (`core2/1E80A70.c`).
    pub split: SplitScreen,
    /// The off-screen target (`core2/1EC1990.c`).
    pub offscreen: OffscreenTarget,
}

impl Screen {
    /// The screen before anything was set up, with the layout table of the
    /// split screen read from the ROM.
    pub fn new(layouts: Vec<PaneLayout>) -> Screen {
        Screen {
            frame: FrameState::new(),
            target: RenderTarget::new(),
            viewports: ViewportPool::new(),
            split: SplitScreen::new(layouts),
            offscreen: OffscreenTarget::new(),
        }
    }
}

/// An environment and a layout table for the unit tests of this module's
/// siblings.
#[cfg(test)]
pub(crate) mod testing {
    use crate::gfx::display_list::ImageHandle;
    use crate::gfx::frame::FrameEnvironment;
    use crate::gfx::render_target::TargetEnvironment;
    use crate::gfx::split_screen::{PaneLayout, ViewEnvironment, ViewHandle};
    use crate::gfx::viewport::HandleId;

    pub(crate) const FRAME_BUFFER: ImageHandle = ImageHandle(1);
    pub(crate) const DEPTH: ImageHandle = ImageHandle(2);
    pub(crate) const FIRST_IMAGE: ImageHandle = ImageHandle(100);

    /// The camera code, the platform and the game as a log of what they
    /// were asked.
    #[derive(Default)]
    pub(crate) struct Env {
        pub(crate) asked: Vec<String>,
        pub(crate) next_view: u32,
        pub(crate) depth: Option<ImageHandle>,
        pub(crate) paused: bool,
        pub(crate) world_drawn: bool,
    }

    impl ViewEnvironment for Env {
        fn create_view(&mut self) -> Option<ViewHandle> {
            self.next_view += 1;
            self.asked.push(format!("create {}", self.next_view));
            Some(ViewHandle(self.next_view))
        }
        fn free_view(&mut self, view: Option<ViewHandle>) {
            self.asked.push(format!("free {view:?}"));
        }
        fn set_active_view(&mut self, view: Option<ViewHandle>) {
            self.asked
                .push(format!("active {:?}", view.map(|view| view.0)));
        }
        fn fit_view_to_viewport(&mut self, viewport: HandleId, view: ViewHandle) {
            self.asked
                .push(format!("fit {} to {}", view.0, viewport.number()));
        }
        fn viewport_aspect_ratio(&mut self, viewport: HandleId) -> f32 {
            self.asked.push(format!("aspect {}", viewport.number()));
            1.5
        }
        fn set_view_field_of_view(&mut self, view: ViewHandle, field_of_view: f32) {
            self.asked.push(format!("fov {} {field_of_view}", view.0));
        }
        fn set_pane_lens(&mut self, pane: usize, field_of_view: f32, zoom: f32) {
            self.asked
                .push(format!("lens {pane} {field_of_view} {zoom}"));
        }
        fn reset_pane_lenses(&mut self) {
            self.asked.push("reset lenses".to_string());
        }
        fn update_pane_lens(&mut self, pane: usize) {
            self.asked.push(format!("update {pane}"));
        }
    }

    impl FrameEnvironment for Env {
        fn frame_buffer(&mut self) -> ImageHandle {
            self.asked.push("frame buffer".to_string());
            FRAME_BUFFER
        }
        fn depth_image(&mut self) -> Option<ImageHandle> {
            self.asked.push("depth".to_string());
            self.depth
        }
        fn game_is_paused(&mut self) -> bool {
            self.asked.push("paused".to_string());
            self.paused
        }
        fn world_is_drawn(&mut self) -> bool {
            self.asked.push("world".to_string());
            self.world_drawn
        }
    }

    impl TargetEnvironment for Env {
        fn create_color_image(&mut self, width: i32, height: i32) -> ImageHandle {
            self.asked.push(format!("create {width}x{height}"));
            FIRST_IMAGE
        }
        fn free_color_image(&mut self, image: ImageHandle) {
            self.asked.push(format!("free {image:?}"));
        }
    }

    /// A table in the shape of the build's. The values are made up for the
    /// tests: entry 0 the whole target, then halves and quarters.
    pub(crate) fn layouts() -> Vec<PaneLayout> {
        let entry = |x, y, width, height| PaneLayout {
            x,
            y,
            width,
            height,
        };
        vec![
            entry(0, 0, 2, 2),
            entry(0, 0, 2, 1),
            entry(0, 1, 2, 1),
            entry(0, 0, 1, 1),
            entry(1, 0, 1, 1),
            entry(0, 1, 1, 1),
            entry(1, 1, 1, 1),
            entry(0, 0, 1, 2),
            entry(1, 0, 1, 2),
            entry(1, 1, 1, 1),
        ]
    }
}
