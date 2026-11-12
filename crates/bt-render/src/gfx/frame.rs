//! The set-up of a frame's display list: the scissor, the colour and depth
//! image, the clears, the face culling, and the end of the list.
//!
//! Ported from `core2/1EC1380.c` (decomp `dd255b2`), all 17 functions, and
//! `func_80014DD4` of `core1/1E2B840.c`, the one function of the scheduler's
//! file that writes a list. The callers are the frame driver (`core2/1E80A70.c`), the
//! off-screen target (`core2/1EC1990.c`) and a few overlays that draw
//! into a target of their own.
//!
//! # What the original does
//!
//! At the start of a frame the driver calls `func_800E7E70`: a static list
//! sets the RSP and RDP state, back-face culling is selected, the depth
//! image is set and cleared, the colour image is set and cleared to black,
//! and the scissor of the frame is applied. The depth image is cleared by
//! binding it as the colour image and filling it with the farthest depth
//! ([`fill`](super::fill)). While the game is paused the depth image is
//! not set, and it is cleared only if the world is still drawn.
//!
//! The scissor is kept twice: the *frame scissor* is what the driver asks
//! for, the *active scissor* is what the RDP was last told. A scissor
//! command is written only if the rectangle differs from the active one.
//!
//! Face culling goes through an RSP segment: its base is a static list
//! that turns back-face or front-face culling on, and lists that changed
//! the culling call the segment to get the current one back.
//!
//! # Shape of the port
//!
//! The globals `D_8012D5D0` (the two scissors) and `D_8012D5E0` (the
//! geometry mode last selected) are the owned [`FrameState`]. Functions
//! that use them are its methods; the others are free functions. All
//! append to the [`DisplayList`] they are given.
//!
//! The functions that read the render target (`core2/1E82660.c`) take
//! its [`RenderTarget`]. What they ask of the platform (the frame buffer
//! and the depth image) and of the game, which lies above this crate, goes
//! through [`FrameEnvironment`]; its methods are called in the original's
//! order and only where the original calls. [`end_frame`] makes the frame
//! buffer the render target again through the function it is given, which
//! is [`Screen::reset_render_target`](super::screen::Screen::reset_render_target).
//!
//! | Original | Rust |
//! |---|---|
//! | `func_800E7A90` | [`FrameState::set_scissor`] |
//! | `func_800E7B88` | [`FrameState::load_base_state`] |
//! | `func_800E7BC8` | [`set_depth_image`] |
//! | `func_800E7C28` | [`FrameState::clear_depth_image`] |
//! | `func_800E7CF4` | [`set_color_image`] |
//! | `func_800E7D4C` | [`FrameState::clear_color_image`] |
//! | `func_800E7DAC` | [`FrameState::apply_frame_scissor`] |
//! | `func_800E7DE4` | [`clear_depth_rectangle`] |
//! | `func_800E7E70` | [`FrameState::begin_frame`] |
//! | `func_800E7EC0` | [`FrameState::sync_and_apply_frame_scissor`] |
//! | `func_800E7EF4` | [`end_frame`] |
//! | `func_800E7F40`, `func_80014DD4` | [`end_list`] |
//! | `func_800E7F60` | [`FrameState::reset_scissor`] |
//! | `func_800E7FB0` | [`FrameState::set_frame_scissor`] |
//! | `func_800E7FCC` | [`FrameState::active_scissor`](method@FrameState::active_scissor) |
//! | `func_800E7FF8` | [`FrameState::set_face_culling`] |
//! | `func_800E8078` | [`restore_face_culling`] |
//!
//! | Original global | Rust |
//! |---|---|
//! | `D_8012D5D0.frame_scissor` (+0x0) | [`FrameState::frame_scissor`] |
//! | `D_8012D5D0.active_scissor` (+0x8) | [`FrameState::active_scissor`](field@FrameState::active_scissor) |
//! | `D_8012D5E0` | [`FrameState::face_culling`] |
//! | `D_80127750`, `D_80127752` (of `core2/1E82660.c`) | [`RenderTarget::width`], [`RenderTarget::height`] |
//!
//! Nothing is deferred.
//!
//! # Equivalence decisions
//!
//! - **Addresses.** The original turns the pointers it gets into physical
//!   addresses (`OS_K0_TO_PHYSICAL`, `osVirtualToPhysical`). The port has
//!   no addresses: an image is the platform's [`ImageHandle`], a static
//!   list is named ([`StaticData`]).
//! - **A depth image that is not there** is `None` where the original
//!   tests the pointer for NULL.
//! - **The pause test.** The original compares the game's mode
//!   (`func_800A8184`) with 4, the paused mode. The game's modes are not
//!   this crate's, so the trait asks [`FrameEnvironment::game_is_paused`].
//! - **The scissor's integers.** `func_800E7A90` takes 32-bit values,
//!   compares them with the 16-bit fields and stores their low 16 bits; a
//!   value outside the 16-bit range therefore never compares equal and is
//!   stored truncated. The port does the same. The edges go through a
//!   float (`gDPSetScissor` multiplies by 4.0 and truncates): where the
//!   console stops in that conversion (an edge of 2^29 pixels or more)
//!   the port panics, before it has changed anything. Every caller passes
//!   16-bit values, for which the conversion is exact.
//! - **The geometry mode** of `func_800E7FF8` is a word of flags in the
//!   original, of which the callers pass `G_CULL_FRONT` or `G_CULL_BACK`;
//!   the port takes the set of flags, any set.
//! - **The reset of the scissor** (`func_800E7F60`) writes the four zeros
//!   in an order of its own; the result is four zeros.
//! - **`func_800E7FCC`** fills an array of four `s32`; the port returns
//!   the rectangle.
//! - **`func_800E8078`** is called with a second argument by
//!   `core2/1EBB4F0.c` that the function does not take.
//! - **`func_800E7F40`** only calls `func_80014DD4` with its cursor; the
//!   two are one function (porting guide §6.7).
//! - **`face_culling`** (`D_8012D5E0`) is written by
//!   [`FrameState::set_face_culling`] and read by nothing in the game
//!   (decomp `dd255b2`); it is kept because it is state the original has.
//!
//! # Functions without a caller
//!
//! [`end_list`] as `func_800E7F40`; as `func_80014DD4` its one caller is
//! `func_800E7F40`. `func_800E7A90`, `func_800E7B88`, `func_800E7BC8` and
//! `func_800E7DAC` are called inside the file only.

use super::display_list::{
    Address, Command, DisplayList, GeometryMode, ImageFormat, ImageHandle, PixelSize, ScissorMode,
    ScreenCoord, Segment, SegmentAddress, StaticData,
};
use super::fill::{fill_rectangle_black, fill_rectangle_farthest_depth};
use super::render_target::RenderTarget;

/// A rectangle of the screen in pixels: its top left corner and its size
/// (catalogue entry `ScreenRect`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ScreenRect {
    /// The left edge.
    pub x: i16,
    /// The top edge.
    pub y: i16,
    /// The width.
    pub width: i16,
    /// The height.
    pub height: i16,
}

/// A rectangle in pixels in 32 bits (catalogue entry `LayoutRect`): the
/// four `s32` the original's functions take for a rectangle, and what the
/// split screen computes. [`ScreenRect`] is its 16-bit store.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct LayoutRect {
    /// The left edge.
    pub x: i32,
    /// The top edge.
    pub y: i32,
    /// The width.
    pub width: i32,
    /// The height.
    pub height: i32,
}

impl LayoutRect {
    /// The rectangle with this top left corner and size.
    pub const fn new(x: i32, y: i32, width: i32, height: i32) -> LayoutRect {
        LayoutRect {
            x,
            y,
            width,
            height,
        }
    }

    /// The rectangle as the 16-bit fields of the original keep it: the low
    /// 16 bits of each value.
    pub const fn truncated(self) -> ScreenRect {
        ScreenRect {
            x: self.x as i16,
            y: self.y as i16,
            width: self.width as i16,
            height: self.height as i16,
        }
    }
}

impl From<ScreenRect> for LayoutRect {
    fn from(rect: ScreenRect) -> LayoutRect {
        LayoutRect {
            x: i32::from(rect.x),
            y: i32::from(rect.y),
            width: i32::from(rect.width),
            height: i32::from(rect.height),
        }
    }
}

/// What the frame set-up asks of the platform (`bt_platform::gfx_backend`)
/// and of the game, which lies above this crate (R-3.2). The render target
/// asks the frame buffer of it too
/// ([`RenderTarget::color_image`]).
///
/// The methods stand for functions of other modules, so they carry no
/// `#[doc(alias)]` (porting guide §5); each names its original in its doc.
pub trait FrameEnvironment {
    /// The frame buffer the picture of this frame is drawn into.
    ///
    /// The original's `func_80014F00`.
    fn frame_buffer(&mut self) -> ImageHandle;

    /// The depth image, if the platform has one.
    ///
    /// The original's `func_8001A0A8` (`bt_platform::gfx_backend`).
    fn depth_image(&mut self) -> Option<ImageHandle>;

    /// Whether the game is paused (the original's game mode 4).
    ///
    /// The original's `func_800A8184` (the game's mode, `bt_game::session`).
    fn game_is_paused(&mut self) -> bool;

    /// Whether the world is drawn this frame.
    ///
    /// The original's `func_800EA358` (`bt_game::world::manager`).
    fn world_is_drawn(&mut self) -> bool;
}

/// The state of the frame set-up (catalogue entry `FrameState`): the two
/// scissors and the face culling last selected. It starts zeroed, as the
/// original's memory does.
#[doc(alias = "D_8012D5D0")]
#[doc(alias = "D_8012D5E0")]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct FrameState {
    /// The scissor of the frame as a whole, which
    /// [`apply_frame_scissor`](Self::apply_frame_scissor) applies.
    pub frame_scissor: ScreenRect,
    /// The scissor the RDP was last given.
    pub active_scissor: ScreenRect,
    /// The geometry mode [`set_face_culling`](Self::set_face_culling) last
    /// set; read by nothing.
    pub face_culling: GeometryMode,
}

impl FrameState {
    /// The state before anything was set: zeroed.
    pub const fn new() -> FrameState {
        let zero = ScreenRect {
            x: 0,
            y: 0,
            width: 0,
            height: 0,
        };
        FrameState {
            frame_scissor: zero,
            active_scissor: zero,
            face_culling: GeometryMode::NONE,
        }
    }

    /// Sets the scissor to the rectangle, unless it is the active one.
    ///
    /// # Panics
    ///
    /// Where the console stops the game: if four times an edge does not
    /// fit an `i32` ([`ScreenCoord::from_pixels`]). Nothing is written
    /// then.
    #[doc(alias = "func_800E7A90")]
    pub fn set_scissor(&mut self, list: &mut DisplayList, rect: LayoutRect) {
        if rect != LayoutRect::from(self.active_scissor) {
            list.push(Command::SetScissor {
                mode: ScissorMode::NonInterlace,
                left: ScreenCoord::from_pixels(rect.x as f32),
                top: ScreenCoord::from_pixels(rect.y as f32),
                right: ScreenCoord::from_pixels(rect.x.wrapping_add(rect.width) as f32),
                bottom: ScreenCoord::from_pixels(rect.y.wrapping_add(rect.height) as f32),
            });
            self.active_scissor = rect.truncated();
        }
    }

    /// Calls the static list that sets the frame's RSP and RDP state, and
    /// selects back-face culling.
    #[doc(alias = "func_800E7B88")]
    pub fn load_base_state(&mut self, list: &mut DisplayList) {
        list.push(Command::CallList(Address::Static(StaticData::FrameSetup)));
        self.set_face_culling(list, GeometryMode::CULL_BACK);
    }

    /// Clears the whole depth image, if there is one and the game is not
    /// paused or the world is drawn all the same: binds it as the colour
    /// image, opens the scissor to the whole target and fills it with the
    /// farthest depth. The colour image stays bound to the depth image.
    #[doc(alias = "func_800E7C28")]
    pub fn clear_depth_image(
        &mut self,
        list: &mut DisplayList,
        target: &RenderTarget,
        env: &mut impl FrameEnvironment,
    ) {
        let Some(depth_image) = env.depth_image() else {
            return;
        };
        if !env.game_is_paused() || env.world_is_drawn() {
            list.push(color_image_command(i32::from(target.width), depth_image));
            self.set_scissor(list, target.rect());
            fill_rectangle_farthest_depth(list, target.rect());
        }
    }

    /// Opens the scissor to the whole target and fills it with black.
    #[doc(alias = "func_800E7D4C")]
    pub fn clear_color_image(&mut self, list: &mut DisplayList, target: &RenderTarget) {
        self.set_scissor(list, target.rect());
        fill_rectangle_black(list, target.rect());
    }

    /// Sets the scissor to the frame scissor, unless it is the active one.
    #[doc(alias = "func_800E7DAC")]
    pub fn apply_frame_scissor(&mut self, list: &mut DisplayList) {
        self.set_scissor(list, self.frame_scissor.into());
    }

    /// Starts the frame's list: the base state and back-face culling, the
    /// depth image and its clear, the colour image and its clear, and the
    /// frame scissor.
    #[doc(alias = "func_800E7E70")]
    pub fn begin_frame(
        &mut self,
        list: &mut DisplayList,
        target: &RenderTarget,
        env: &mut impl FrameEnvironment,
    ) {
        self.load_base_state(list);
        set_depth_image(list, env);
        self.clear_depth_image(list, target, env);
        set_color_image(list, target, env);
        self.clear_color_image(list, target);
        self.apply_frame_scissor(list);
    }

    /// Writes a pipe sync and sets the scissor to the frame scissor,
    /// unless that is the active one.
    #[doc(alias = "func_800E7EC0")]
    pub fn sync_and_apply_frame_scissor(&mut self, list: &mut DisplayList) {
        list.push(Command::PipeSync);
        self.apply_frame_scissor(list);
    }

    /// Forgets the active scissor (an empty rectangle at the origin, so
    /// that the next scissor is written) and makes the frame scissor the
    /// whole render target.
    #[doc(alias = "func_800E7F60")]
    pub fn reset_scissor(&mut self, target: &RenderTarget) {
        self.active_scissor = ScreenRect::default();
        self.set_frame_scissor(target.rect());
    }

    /// Sets the frame scissor; the fields keep the low 16 bits of each
    /// value. Nothing is written to a list until
    /// [`apply_frame_scissor`](Self::apply_frame_scissor).
    #[doc(alias = "func_800E7FB0")]
    pub fn set_frame_scissor(&mut self, rect: LayoutRect) {
        self.frame_scissor = rect.truncated();
    }

    /// The scissor the RDP was last given.
    #[doc(alias = "func_800E7FCC")]
    pub fn active_scissor(&self) -> ScreenRect {
        self.active_scissor
    }

    /// Sets the given geometry-mode flags and points the face-culling
    /// segment to the list for them: the back-face list if the flags are
    /// exactly [`GeometryMode::CULL_BACK`], the front-face list otherwise.
    #[doc(alias = "func_800E7FF8")]
    pub fn set_face_culling(&mut self, list: &mut DisplayList, mode: GeometryMode) {
        self.face_culling = mode;
        list.push(Command::GeometryMode {
            clear: GeometryMode::NONE,
            set: mode,
        });
        let culling_list = if mode == GeometryMode::CULL_BACK {
            StaticData::BackFaceCulling
        } else {
            StaticData::FrontFaceCulling
        };
        list.push(Command::SetSegment {
            segment: Segment::FACE_CULLING,
            base: Address::Static(culling_list),
        });
    }
}

/// The command that binds `image` as a 16-bit RGBA colour image `width`
/// pixels wide (the frame copy binds its images with it too).
pub(super) fn color_image_command(width: i32, image: ImageHandle) -> Command {
    Command::SetColorImage {
        format: ImageFormat::Rgba,
        size: PixelSize::Bits16,
        // The command keeps 12 bits of the width minus one.
        width: width as u16,
        image: Address::Image(image),
    }
}

/// Sets the depth image, if there is one and the game is not paused.
#[doc(alias = "func_800E7BC8")]
pub fn set_depth_image(list: &mut DisplayList, env: &mut impl FrameEnvironment) {
    let Some(depth_image) = env.depth_image() else {
        return;
    };
    if !env.game_is_paused() {
        list.push(Command::SetDepthImage(Address::Image(depth_image)));
    }
}

/// Binds the colour image of the render target.
#[doc(alias = "func_800E7CF4")]
pub fn set_color_image(
    list: &mut DisplayList,
    target: &RenderTarget,
    env: &mut impl FrameEnvironment,
) {
    let image = target.color_image(env);
    list.push(color_image_command(i32::from(target.width), image));
}

/// Clears a rectangle of the depth image, if there is one: binds it as the
/// colour image, fills the rectangle with the farthest depth and binds the
/// render target's colour image again. The scissor is not touched.
#[doc(alias = "func_800E7DE4")]
pub fn clear_depth_rectangle(
    list: &mut DisplayList,
    target: &RenderTarget,
    env: &mut impl FrameEnvironment,
    rect: LayoutRect,
) {
    let Some(depth_image) = env.depth_image() else {
        return;
    };
    list.push(color_image_command(i32::from(target.width), depth_image));
    fill_rectangle_farthest_depth(list, rect);
    set_color_image(list, target, env);
}

/// Ends the frame's list with a full sync and the end command, and makes
/// the frame buffer the render target again: `reset_render_target` is the
/// original's `func_800A9800`, which the caller passes as
/// [`Screen::reset_render_target`](super::screen::Screen::reset_render_target)
/// (the reset changes the scissors and the split screen as well).
#[doc(alias = "func_800E7EF4")]
pub fn end_frame(list: &mut DisplayList, reset_render_target: impl FnOnce()) {
    list.push(Command::FullSync);
    list.push(Command::EndList);
    reset_render_target();
}

/// Ends a list that is not the frame's: a pipe sync and the end command.
///
/// No caller in the game (decomp `dd255b2`).
#[doc(alias = "func_800E7F40")]
#[doc(alias = "func_80014DD4")]
pub fn end_list(list: &mut DisplayList) {
    list.push(Command::PipeSync);
    list.push(Command::EndList);
}

/// Calls the list of the face-culling segment, which sets the culling that
/// [`FrameState::set_face_culling`] last selected.
#[doc(alias = "func_800E8078")]
pub fn restore_face_culling(list: &mut DisplayList) {
    list.push(Command::CallList(Address::Segmented(
        SegmentAddress::start_of(Segment::FACE_CULLING),
    )));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gfx::display_list::FillColor;

    /// An environment that answers from its fields and counts the calls.
    struct Env {
        depth: Option<ImageHandle>,
        paused: bool,
        world_drawn: bool,
        asked: Vec<&'static str>,
    }

    const COLOR: ImageHandle = ImageHandle(1);
    const DEPTH: ImageHandle = ImageHandle(2);

    impl Env {
        fn new() -> Env {
            Env {
                depth: Some(DEPTH),
                paused: false,
                world_drawn: false,
                asked: Vec::new(),
            }
        }
    }

    /// The frame buffer in its full size.
    const TARGET: RenderTarget = RenderTarget {
        width: 304,
        height: 228,
        image: None,
    };

    impl FrameEnvironment for Env {
        fn frame_buffer(&mut self) -> ImageHandle {
            self.asked.push("color");
            COLOR
        }
        fn depth_image(&mut self) -> Option<ImageHandle> {
            self.asked.push("depth");
            self.depth
        }
        fn game_is_paused(&mut self) -> bool {
            self.asked.push("paused");
            self.paused
        }
        fn world_is_drawn(&mut self) -> bool {
            self.asked.push("world");
            self.world_drawn
        }
    }

    fn scissor(x: f32, y: f32, right: f32, bottom: f32) -> Command {
        Command::SetScissor {
            mode: ScissorMode::NonInterlace,
            left: ScreenCoord::from_pixels(x),
            top: ScreenCoord::from_pixels(y),
            right: ScreenCoord::from_pixels(right),
            bottom: ScreenCoord::from_pixels(bottom),
        }
    }

    #[test]
    fn a_scissor_is_written_once() {
        let mut frame = FrameState::new();
        let mut list = DisplayList::new();
        frame.set_scissor(&mut list, LayoutRect::new(0, 0, 0, 0));
        assert!(list.is_empty());
        frame.set_scissor(&mut list, LayoutRect::new(8, 16, 100, 50));
        frame.set_scissor(&mut list, LayoutRect::new(8, 16, 100, 50));
        assert_eq!(list.commands(), [scissor(8.0, 16.0, 108.0, 66.0)]);
        assert_eq!(
            frame.active_scissor(),
            ScreenRect {
                x: 8,
                y: 16,
                width: 100,
                height: 50
            }
        );
    }

    #[test]
    fn a_scissor_past_16_bits_is_stored_truncated_and_written_again() {
        let mut frame = FrameState::new();
        let mut list = DisplayList::new();
        frame.set_scissor(&mut list, LayoutRect::new(0x1_0000, 0, 1, 1));
        assert_eq!(frame.active_scissor.x, 0);
        frame.set_scissor(&mut list, LayoutRect::new(0x1_0000, 0, 1, 1));
        assert_eq!(list.len(), 2);
    }

    #[test]
    #[should_panic(expected = "out of range")]
    fn a_scissor_edge_past_the_i32_range_stops() {
        let mut frame = FrameState::new();
        frame.set_scissor(
            &mut DisplayList::new(),
            LayoutRect::new(0x2000_0000, 0, 0, 0),
        );
    }

    #[test]
    fn the_frame_scissor_waits_for_its_apply() {
        let mut frame = FrameState::new();
        let mut list = DisplayList::new();
        frame.set_frame_scissor(LayoutRect::new(1, 2, 0x1_0003, 4));
        assert_eq!(frame.frame_scissor.width, 3);
        assert!(list.is_empty());
        frame.sync_and_apply_frame_scissor(&mut list);
        frame.apply_frame_scissor(&mut list);
        assert_eq!(
            list.commands(),
            [Command::PipeSync, scissor(1.0, 2.0, 4.0, 6.0)]
        );
        frame.reset_scissor(&RenderTarget {
            width: 160,
            height: 128,
            image: None,
        });
        assert_eq!(frame.active_scissor, ScreenRect::default());
        assert_eq!(
            frame.frame_scissor,
            ScreenRect {
                x: 0,
                y: 0,
                width: 160,
                height: 128
            }
        );
    }

    #[test]
    fn face_culling_picks_the_list_of_the_segment() {
        let mut frame = FrameState::new();
        let mut list = DisplayList::new();
        frame.set_face_culling(&mut list, GeometryMode::CULL_BACK);
        frame.set_face_culling(&mut list, GeometryMode::CULL_FRONT);
        let both = GeometryMode::CULL_BACK.union(GeometryMode::CULL_FRONT);
        frame.set_face_culling(&mut list, both);
        restore_face_culling(&mut list);
        let segment = |data| Command::SetSegment {
            segment: Segment::FACE_CULLING,
            base: Address::Static(data),
        };
        let set = |set| Command::GeometryMode {
            clear: GeometryMode::NONE,
            set,
        };
        assert_eq!(
            list.commands(),
            [
                set(GeometryMode::CULL_BACK),
                segment(StaticData::BackFaceCulling),
                set(GeometryMode::CULL_FRONT),
                segment(StaticData::FrontFaceCulling),
                set(both),
                segment(StaticData::FrontFaceCulling),
                Command::CallList(Address::Segmented(SegmentAddress::start_of(
                    Segment::FACE_CULLING
                ))),
            ]
        );
        assert_eq!(frame.face_culling, both);
    }

    #[test]
    fn the_depth_image_is_left_alone_while_paused() {
        let mut list = DisplayList::new();
        let mut env = Env::new();
        set_depth_image(&mut list, &mut env);
        assert_eq!(
            list.commands(),
            [Command::SetDepthImage(Address::Image(DEPTH))]
        );
        env.paused = true;
        set_depth_image(&mut list, &mut env);
        assert_eq!(list.len(), 1);
        env.depth = None;
        set_depth_image(&mut list, &mut env);
        assert_eq!(list.len(), 1);
        // Without a depth image the game is not asked.
        assert_eq!(env.asked, ["depth", "paused", "depth", "paused", "depth"]);
    }

    #[test]
    fn the_depth_clear_runs_while_paused_only_if_the_world_is_drawn() {
        let mut frame = FrameState::new();
        let mut list = DisplayList::new();
        let mut env = Env::new();
        env.paused = true;
        frame.clear_depth_image(&mut list, &TARGET, &mut env);
        assert!(list.is_empty());
        env.world_drawn = true;
        frame.clear_depth_image(&mut list, &TARGET, &mut env);
        assert_eq!(list.len(), 5);
        assert_eq!(
            list.commands()[0],
            Command::SetColorImage {
                format: ImageFormat::Rgba,
                size: PixelSize::Bits16,
                width: 304,
                image: Address::Image(DEPTH),
            }
        );
        assert_eq!(list.commands()[1], scissor(0.0, 0.0, 304.0, 228.0));
        env.paused = false;
        frame.clear_depth_image(&mut list, &TARGET, &mut env);
        // The scissor is the active one now: four commands.
        assert_eq!(list.len(), 9);
        assert_eq!(
            env.asked,
            [
                "depth", "paused", "world", "depth", "paused", "world", "depth", "paused"
            ]
        );
    }

    #[test]
    fn a_frame_begins_with_its_set_up_and_ends_with_the_sync() {
        let mut frame = FrameState::new();
        let mut list = DisplayList::new();
        let mut env = Env::new();
        frame.reset_scissor(&TARGET);
        frame.begin_frame(&mut list, &TARGET, &mut env);
        end_frame(&mut list, || env.asked.push("reset"));
        let kinds: Vec<&str> = list
            .commands()
            .iter()
            .map(|command| match command {
                Command::CallList(Address::Static(StaticData::FrameSetup)) => "base",
                Command::CallList(_) => "fill mode",
                Command::GeometryMode { .. } => "geometry",
                Command::SetSegment { .. } => "segment",
                Command::SetDepthImage(_) => "depth image",
                Command::SetColorImage {
                    image: Address::Image(DEPTH),
                    ..
                } => "depth as colour",
                Command::SetColorImage { .. } => "colour image",
                Command::SetScissor { .. } => "scissor",
                Command::SetFillColor(FillColor::Depth(_)) => "depth fill",
                Command::SetFillColor(FillColor::Color(_)) => "black fill",
                Command::FillRectangle { .. } => "rectangle",
                Command::FullSync => "full sync",
                Command::EndList => "end",
                other => panic!("{other:?}"),
            })
            .collect();
        assert_eq!(
            kinds,
            [
                "base",
                "geometry",
                "segment",
                "depth image",
                "depth as colour",
                "scissor",
                "fill mode",
                "depth fill",
                "rectangle",
                "colour image",
                "fill mode",
                "black fill",
                "rectangle",
                "full sync",
                "end",
            ]
        );
        assert_eq!(
            env.asked,
            ["depth", "paused", "depth", "paused", "color", "reset"]
        );
    }

    #[test]
    fn a_list_ends_with_a_pipe_sync_and_the_end_command() {
        let mut list = DisplayList::new();
        end_list(&mut list);
        assert_eq!(list.commands(), [Command::PipeSync, Command::EndList]);
    }

    #[test]
    fn a_depth_rectangle_is_cleared_between_two_colour_images() {
        let mut list = DisplayList::new();
        let mut env = Env::new();
        clear_depth_rectangle(
            &mut list,
            &TARGET,
            &mut env,
            LayoutRect::new(10, 20, 30, 40),
        );
        assert_eq!(list.len(), 5);
        assert!(matches!(
            list.commands()[4],
            Command::SetColorImage {
                image: Address::Image(COLOR),
                ..
            }
        ));
        env.depth = None;
        clear_depth_rectangle(
            &mut list,
            &TARGET,
            &mut env,
            LayoutRect::new(10, 20, 30, 40),
        );
        assert_eq!(list.len(), 5);
    }
}
