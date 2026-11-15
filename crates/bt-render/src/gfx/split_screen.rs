//! The split screen: the panes the picture is divided into, their
//! viewports and the camera views bound to them.
//!
//! Ported from the last part of `core2/1E80A70.c` (decomp `dd255b2`): 25 of
//! the 29 functions of that file the mapping gives to this module. The rest
//! of the file is the game's core loop (`bt_game::session`).
//!
//! # What the original does
//!
//! The picture has up to four *panes*, one per player, and a fifth that
//! always covers the whole render target (the single-player picture, the
//! HUD and everything drawn over the split picture). A pane has a viewport
//! handle of the pool ([`viewport`](super::viewport)), the camera view that
//! is drawn into it, and a field of view. Where a pane lies follows from
//! the number of panes in use: a table of the build gives the rectangle of
//! each arrangement in half screens, and the panes are laid out again
//! whenever that number or the size of the render target changes.
//!
//! One pane is the *current* one: its view is the active view of the
//! camera code, and [`Screen::bind_current_pane`] makes its rectangle the
//! frame scissor and its viewport the RSP's. The frame driver goes through
//! the player panes with it and ends with the full-screen pane.
//!
//! | Original | Rust |
//! |---|---|
//! | `func_800A8380` | [`SplitScreen::layout_index`] |
//! | `func_800A8424` | [`SplitScreen::layout_rect`] |
//! | `func_800A84EC` | [`SplitScreen::rebuild_pane`] |
//! | `func_800A85A8` | [`SplitScreen::rebuild_panes`] |
//! | `func_800A861C` | [`SplitScreen::init`] |
//! | `func_800A8670` | [`SplitScreen::update_lenses`] |
//! | `func_800A86D8` | not ported: defragmentation (porting guide §6.6) |
//! | `func_800A8710` | [`SplitScreen::shutdown`] |
//! | `func_800A877C` | [`SplitScreen::add_pane`] |
//! | `func_800A87FC` | [`SplitScreen::remove_pane`] |
//! | `func_800A88C4` | [`SplitScreen::bind_view`] |
//! | `func_800A8948` | [`SplitScreen::unbind_view`] |
//! | `func_800A8984` | [`SplitScreen::view`] |
//! | `func_800A89A0` | [`SplitScreen::viewport`] |
//! | `func_800A89BC` | [`SplitScreen::set_current`] |
//! | `func_800A89F8` | [`SplitScreen::current`](method@SplitScreen::current) |
//! | `func_800A8A04` | [`SplitScreen::pane_rect`] |
//! | `func_800A8A44` | [`SplitScreen::pane_layout_rect`] |
//! | `func_800A8A88` | [`SplitScreen::set_field_of_view`] |
//! | `func_800A8AD4` | [`SplitScreen::field_of_view`] |
//! | `func_800A8AF0` | [`SplitScreen::aspect_ratio`] |
//! | `func_800A8B24` | [`Screen::bind_current_pane`] |
//! | `func_800A8BA8` | [`Screen::begin_frame`] |
//! | `func_800A8BD4` | [`Screen::step_to_next_pane`] |
//! | `func_800A8CCC` | [`Screen::bind_full_screen_pane`] |
//! | `func_800A8D00` | [`SplitScreen::set_screen_size`] |
//!
//! `func_800A7180` of the same file is
//! [`FrameArenas::current`](super::arena::FrameArenas::current).
//!
//! | Original global | Rust |
//! |---|---|
//! | `D_80127670` (+0x0) | [`SplitScreen::player_panes`] |
//! | `D_80127674` (`D_80127670` +0x4) | [`SplitScreen::current`](field@SplitScreen::current) |
//! | `D_80127678` (`D_80127670` +0x8) | [`SplitScreen::layout_variant`] |
//! | `D_80127670` +0xC, +0x10 | [`SplitScreen::half_width`], [`SplitScreen::half_height`] |
//! | `D_80127688` (5 entries of 12 bytes; `D_801276BC` is the view of the fifth) | [`SplitScreen::panes`] |
//! | `D_8011A420` (10 entries, ROM content) | [`SplitScreen::layouts`] |
//!
//! # Deferred
//!
//! - `func_800A73F4` and `func_800A7840`, the drawing of a frame, call
//!   [`Screen::step_to_next_pane`] and a dozen functions of the game that
//!   write into the list.
//!
//! Both are in `mapping/deferred.toml`.
//!
//! # Equivalence decisions
//!
//! - **The camera views.** A pane's view is an object of
//!   `bt_render::camera` that the original holds by its pointer. The port
//!   holds a [`ViewHandle`] and passes it on without looking at it; what
//!   the functions ask of the camera code goes through [`ViewEnvironment`],
//!   in the original's order.
//! - **RspViewport handles** are [`HandleId`]s where the original holds
//!   pointers into the pool, and `None` where it holds NULL.
//! - **The layout table** is initialised data of the build (ROM content,
//!   R-1.10): the port is given it ([`SplitScreen::new`]) and never names a
//!   value of it. An arrangement past its end is a panic; the original
//!   reads the data behind the table.
//! - **Panes are indexed** by `usize`; the original takes an `s32` and
//!   reads outside the table for anything but 0 to 4. The frame set-up
//!   stores -1 as the current pane ([`Screen::begin_frame`]): the port's
//!   current pane is `None` then, and binding it is a panic, where the
//!   original reads the words before the table.
//! - **[`SplitScreen::layout_index`]** keeps the original's `s32` pane and
//!   entry: its verification probes panes outside 0 to 4 and the extremes,
//!   where the sums wrap (DECISIONS_CATALOG D20). The functions of the
//!   file that use it convert a pane once ([`SplitScreen::pane_layout_rect`]).
//! - **A pane without a viewport.** `func_800A8A04` and `func_800A8AF0`
//!   read the handle without a test, at address 0 if there is none, where
//!   the console stops. The port panics.
//! - **`func_800A87FC`** counts the panes still in use after it has removed
//!   the last one, but it reads the pane it has just cleared four times
//!   instead of the four panes, so the count is always 0. The port stores
//!   0 (docs/DEVIATIONS.md §1).
//! - **`func_800A877C`** returns 1 on both paths and no caller reads it;
//!   the port returns nothing.
//! - **`func_800A8AF0`** is declared `void`; it leaves the result of its
//!   last call, the aspect ratio, in the float return register, and every
//!   caller reads it from there. The port returns it.
//! - **`func_800A8B24`, `func_800A8BA8` and `func_800A8CCC`** take a second
//!   argument that they do not use.
//! - **`func_800A8A88`** passes the view a second time as a third argument
//!   of `func_800CA558`, which takes two.
//! - **`func_800A8A44`** is declared to return an `int` and returns
//!   nothing; `func_800A8A04` and `func_800A8424` fill four `s32`. The port
//!   returns the rectangles.
//! - **Sums and products** of the layout wrap in 32 bits, as the
//!   original's do.
//! - **`func_800A8BD4`**, the step to the next player pane, takes the
//!   frame's cursor, a first pane (negative: go on from the current pane)
//!   and a second argument that only `func_800A8B24` receives and ignores.
//!   The port takes the first pane as an `Option` (the original's
//!   `start >= 0`) and drops the second. The letterbox bars of the pane it
//!   leaves are drawn by [`Letterbox::draw`], which runs for real; the
//!   bars, the fog flag and the bars' colour are arguments, as they are
//!   state of other files. The draw asks the panes for their viewport only,
//!   which is [`SplitScreen::pane_rect`] here. When no pane is left the
//!   current pane stays at the index where the search ended (4, or more if
//!   it began there), which is not a pane to bind; a later use of it
//!   panics where the original reads past its table. A current pane of 5
//!   or more, and a pane with bars in motion and a view but no viewport,
//!   are not reached in the game: the first would read past the table, the
//!   second would make the original read at address 0 (the views of the
//!   player panes stay bound after `func_800A8710`, but no frame is drawn
//!   then). The port panics in both.
//!
//! # Functions without a caller
//!
//! None: what is not called from outside is called inside the file.

use super::display_list::DisplayList;
use super::frame::{FrameEnvironment, FrameState, LayoutRect, ScreenRect};
use super::screen::Screen;
use super::viewport::{HandleId, ViewportPool};
use crate::camera::lens::{ViewSlots, ViewportRect, ViewportSize};
use crate::camera::view::View;
use crate::effects::fog::FogState;
use crate::effects::letterbox::Letterbox;

/// The number of panes: four player panes and the full-screen pane.
pub const PANE_COUNT: usize = 5;
/// The number of player panes.
pub const PLAYER_PANE_COUNT: usize = 4;
/// The pane that covers the whole render target.
pub const FULL_SCREEN_PANE: usize = 4;

/// The field of view a pane starts with, in degrees.
const DEFAULT_FIELD_OF_VIEW: f32 = 40.0;
/// The zoom a pane's lens starts with.
const DEFAULT_ZOOM: f32 = 1.0;

/// The name of a camera view (`bt_render::camera`): the object that holds
/// the projection of what is drawn into a pane. The original passes its
/// address; the port passes this handle on without looking at it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ViewHandle(pub u32);

/// What the split screen asks of the camera code (`bt_render::camera`,
/// which is ported separately; its types implement this then).
pub trait ViewEnvironment {
    /// Creates a view.
    ///
    /// The original's `func_800CA334`.
    fn create_view(&mut self) -> Option<ViewHandle>;

    /// Frees a view.
    ///
    /// The original's `func_800CA364`.
    fn free_view(&mut self, view: Option<ViewHandle>);

    /// Makes a view the one the camera code works on.
    ///
    /// The original's `func_800E42B4`.
    fn set_active_view(&mut self, view: Option<ViewHandle>);

    /// Gives a view the aspect ratio of a viewport.
    ///
    /// The original's `func_80015CE8`.
    fn fit_view_to_viewport(&mut self, viewport: HandleId, view: ViewHandle);

    /// The aspect ratio of a viewport, as the perspective uses it.
    ///
    /// The original's `func_80015D14`.
    fn viewport_aspect_ratio(&mut self, viewport: HandleId) -> f32;

    /// Sets the field of view of a view, in degrees.
    ///
    /// The original's `func_800CA558`.
    fn set_view_field_of_view(&mut self, view: ViewHandle, field_of_view: f32);

    /// Sets the field of view and the zoom of a pane's lens, which are
    /// applied to its view with the next update.
    ///
    /// The original's `func_800C54CC`.
    fn set_pane_lens(&mut self, pane: usize, field_of_view: f32, zoom: f32);

    /// Sets the lens of every pane to the default field of view and zoom.
    ///
    /// The original's `func_800C5464`.
    fn reset_pane_lenses(&mut self);

    /// The update of a pane's lens for the frame: its letterbox bars, and
    /// the field of view and aspect ratio of its view.
    ///
    /// The original's `func_800C54F0`.
    fn update_pane_lens(&mut self, pane: usize);
}

/// Where a pane lies in one arrangement of the split screen, in half
/// render targets (catalogue entry `PaneLayout`): the corner is 0 or 1 half
/// from the left and the top, the size is 1 or 2 halves.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PaneLayout {
    /// The left edge.
    pub x: i16,
    /// The top edge.
    pub y: i16,
    /// The width.
    pub width: i16,
    /// The height.
    pub height: i16,
}

/// A pane of the split screen (catalogue entry `ScreenPane`).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct ScreenPane {
    /// The pane's viewport; `None` while the pane is not in use.
    pub viewport: Option<HandleId>,
    /// The camera view that is drawn into the pane.
    pub view: Option<ViewHandle>,
    /// The field of view in degrees.
    pub field_of_view: f32,
}

/// Which arrangements of the layout table the player panes use
/// (`D_80127678`, an `s32` the game only ever sets to 0).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum LayoutVariant {
    /// The usual arrangements, from entry 1 (the original's 0).
    #[default]
    Usual,
    /// The second set, from entry 7 (any other value of the original).
    Second,
}

impl LayoutVariant {
    /// The entry of the first arrangement for two panes.
    pub const fn first_entry(self) -> i32 {
        match self {
            LayoutVariant::Usual => 1,
            LayoutVariant::Second => 7,
        }
    }
}

/// The split screen (catalogue entry `SplitScreen`). It starts zeroed, as
/// the original's memory does, with the layout table of the build.
#[doc(alias = "D_80127670")]
#[doc(alias = "D_80127674")]
#[doc(alias = "D_80127678")]
#[doc(alias = "D_80127688")]
#[doc(alias = "D_801276BC")]
#[derive(Debug, Clone, PartialEq)]
pub struct SplitScreen {
    /// The number of player panes the arrangement is made for: one more
    /// than the highest pane that was added.
    pub player_panes: usize,
    /// The current pane, 0 to 4; `None` while a frame is set up (the
    /// original's -1).
    pub current: Option<usize>,
    /// Which arrangements the player panes use.
    pub layout_variant: LayoutVariant,
    /// Half the width of the render target in pixels.
    pub half_width: i32,
    /// Half the height of the render target in pixels.
    pub half_height: i32,
    /// The panes.
    pub panes: [ScreenPane; PANE_COUNT],
    /// The arrangements, from the build's table.
    #[doc(alias = "D_8011A420")]
    pub layouts: Vec<PaneLayout>,
}

impl SplitScreen {
    /// The split screen before anything was set up, with the layout table
    /// read from the ROM.
    pub fn new(layouts: Vec<PaneLayout>) -> SplitScreen {
        SplitScreen {
            player_panes: 0,
            current: Some(0),
            layout_variant: LayoutVariant::Usual,
            half_width: 0,
            half_height: 0,
            panes: [ScreenPane::default(); PANE_COUNT],
            layouts,
        }
    }

    /// The entry of the layout table for a player pane: by the number of
    /// player panes (2, 3 or 4) and the layout variant. Any other number of
    /// panes gives entry 0, the whole render target.
    #[doc(alias = "func_800A8380")]
    pub fn layout_index(&self, pane: i32) -> i32 {
        let base = self.layout_variant.first_entry();
        match self.player_panes {
            2 => pane.wrapping_add(base),
            3 if pane == 0 => base,
            3 if base == 1 => pane.wrapping_add(4),
            3 => pane.wrapping_mul(2).wrapping_add(2),
            4 => pane.wrapping_add(3),
            _ => 0,
        }
    }

    /// The rectangle of an entry of the layout table in pixels. Panes that
    /// do not start at the left or the top leave a line of one pixel
    /// between them and their neighbour.
    ///
    /// # Panics
    ///
    /// If the table has no such entry.
    #[doc(alias = "func_800A8424")]
    pub fn layout_rect(&self, layout: usize) -> LayoutRect {
        let entry = self.layouts[layout];
        let scaled = |half: i32, parts: i16| half.wrapping_mul(i32::from(parts));
        // The one-pixel line: the left edge moves right for a pane that
        // starts at the middle, the top edge for any pane not at the top,
        // and a size of one half loses a pixel.
        LayoutRect {
            x: scaled(self.half_width, entry.x).wrapping_add(i32::from(entry.x == 1)),
            y: scaled(self.half_height, entry.y).wrapping_add(i32::from(entry.y != 0)),
            width: scaled(self.half_width, entry.width).wrapping_sub(i32::from(entry.width == 1)),
            height: scaled(self.half_height, entry.height)
                .wrapping_sub(i32::from(entry.height == 1)),
        }
    }

    /// Gives a pane the viewport of an entry of the layout table, in place
    /// of the one it has, and the default field of view and lens. Its view,
    /// if it has one, gets the aspect ratio of the new viewport.
    #[doc(alias = "func_800A84EC")]
    pub fn rebuild_pane(
        &mut self,
        pool: &mut ViewportPool,
        env: &mut impl ViewEnvironment,
        pane: usize,
        layout: usize,
    ) {
        if let Some(old) = self.panes[pane].viewport {
            pool.free_handle(old);
        }
        let viewport = pool.create_handle(self.layout_rect(layout));
        self.panes[pane].viewport = Some(viewport);
        self.panes[pane].field_of_view = DEFAULT_FIELD_OF_VIEW;
        if let Some(view) = self.panes[pane].view {
            env.fit_view_to_viewport(viewport, view);
        }
        env.set_pane_lens(pane, DEFAULT_FIELD_OF_VIEW, DEFAULT_ZOOM);
    }

    /// Lays every player pane in use out again, and the full-screen pane.
    #[doc(alias = "func_800A85A8")]
    pub fn rebuild_panes(&mut self, pool: &mut ViewportPool, env: &mut impl ViewEnvironment) {
        for pane in 0..PLAYER_PANE_COUNT {
            if self.panes[pane].viewport.is_some() {
                let layout = self.player_layout(pane);
                self.rebuild_pane(pool, env, pane, layout);
            }
        }
        self.rebuild_pane(pool, env, FULL_SCREEN_PANE, 0);
    }

    /// The layout entry of a player pane (0 to 3), as an index.
    fn player_layout(&self, pane: usize) -> usize {
        let pane = i32::try_from(pane).expect("a pane is 0 to 4");
        usize::try_from(self.layout_index(pane)).expect("layout entries are not negative")
    }

    /// Sets the split screen up: creates the view of the full-screen pane
    /// and makes it the active one, lays the pane out, resets every lens
    /// and makes the pane the current one.
    #[doc(alias = "func_800A861C")]
    pub fn init(&mut self, pool: &mut ViewportPool, env: &mut impl ViewEnvironment) {
        self.layout_variant = LayoutVariant::Usual;
        let view = env.create_view();
        self.panes[FULL_SCREEN_PANE].view = view;
        env.set_active_view(view);
        self.rebuild_pane(pool, env, FULL_SCREEN_PANE, 0);
        env.reset_pane_lenses();
        self.set_current(env, FULL_SCREEN_PANE);
    }

    /// Updates the lens of every pane that has a viewport and a view.
    #[doc(alias = "func_800A8670")]
    pub fn update_lenses(&self, env: &mut impl ViewEnvironment) {
        for (index, pane) in self.panes.iter().enumerate() {
            if pane.viewport.is_some() && pane.view.is_some() {
                env.update_pane_lens(index);
            }
        }
    }

    /// Takes the split screen down: frees the view of the full-screen pane
    /// and the viewport of every pane. The views of the player panes stay
    /// bound.
    #[doc(alias = "func_800A8710")]
    pub fn shutdown(&mut self, pool: &mut ViewportPool, env: &mut impl ViewEnvironment) {
        env.free_view(self.panes[FULL_SCREEN_PANE].view);
        self.panes[FULL_SCREEN_PANE].view = None;
        for pane in &mut self.panes {
            if let Some(viewport) = pane.viewport.take() {
                pool.free_handle(viewport);
            }
        }
    }

    /// Puts a pane into use, unless it is: if it is past the panes the
    /// arrangement is made for, the arrangement grows to it and the panes
    /// in use are laid out again; then the pane gets its viewport.
    #[doc(alias = "func_800A877C")]
    pub fn add_pane(
        &mut self,
        pool: &mut ViewportPool,
        env: &mut impl ViewEnvironment,
        pane: usize,
    ) {
        if self.panes[pane].viewport.is_some() {
            return;
        }
        if pane >= self.player_panes {
            self.player_panes = pane + 1;
            self.rebuild_panes(pool, env);
        }
        let layout = self.player_layout(pane);
        self.rebuild_pane(pool, env, pane, layout);
    }

    /// Takes a pane out of use: frees its viewport and unbinds its view.
    /// Returns whether the pane was in use.
    ///
    /// If it was the last pane of the arrangement, the arrangement falls
    /// back to no player panes at all (the original's count of the panes
    /// left reads the removed pane only) and the panes are laid out again.
    /// Without player panes the view of the full-screen pane becomes the
    /// active one.
    #[doc(alias = "func_800A87FC")]
    pub fn remove_pane(
        &mut self,
        pool: &mut ViewportPool,
        env: &mut impl ViewEnvironment,
        pane: usize,
    ) -> bool {
        let Some(viewport) = self.panes[pane].viewport else {
            return false;
        };
        pool.free_handle(viewport);
        self.panes[pane].viewport = None;
        self.panes[pane].view = None;
        if pane + 1 == self.player_panes {
            self.player_panes = 0;
            self.rebuild_panes(pool, env);
        }
        if self.player_panes == 0 {
            env.set_active_view(self.panes[FULL_SCREEN_PANE].view);
        }
        true
    }

    /// Binds a view to a pane in use and gives it the aspect ratio of the
    /// pane's viewport; if the pane is the current one, the view becomes
    /// the active one. Returns the view that was bound before. A pane that
    /// is not in use is left alone, and `None` is returned.
    #[doc(alias = "func_800A88C4")]
    pub fn bind_view(
        &mut self,
        env: &mut impl ViewEnvironment,
        pane: usize,
        view: ViewHandle,
    ) -> Option<ViewHandle> {
        let viewport = self.panes[pane].viewport?;
        let old = self.panes[pane].view.replace(view);
        env.fit_view_to_viewport(viewport, view);
        if self.current == Some(pane) {
            env.set_active_view(Some(view));
        }
        old
    }

    /// Unbinds the view of a pane in use and returns it; `None` for a pane
    /// that is not in use, whose view stays.
    #[doc(alias = "func_800A8948")]
    pub fn unbind_view(&mut self, pane: usize) -> Option<ViewHandle> {
        self.panes[pane].viewport?;
        self.panes[pane].view.take()
    }

    /// The view bound to a pane.
    #[doc(alias = "func_800A8984")]
    pub fn view(&self, pane: usize) -> Option<ViewHandle> {
        self.panes[pane].view
    }

    /// The viewport of a pane; `None` if the pane is not in use.
    #[doc(alias = "func_800A89A0")]
    pub fn viewport(&self, pane: usize) -> Option<HandleId> {
        self.panes[pane].viewport
    }

    /// Makes a pane the current one and its view the active one.
    #[doc(alias = "func_800A89BC")]
    pub fn set_current(&mut self, env: &mut impl ViewEnvironment, pane: usize) {
        self.current = Some(pane);
        env.set_active_view(self.panes[pane].view);
    }

    /// The current pane; `None` while a frame is set up (the original's
    /// -1).
    #[doc(alias = "func_800A89F8")]
    pub fn current(&self) -> Option<usize> {
        self.current
    }

    /// The rectangle of a pane's viewport.
    ///
    /// # Panics
    ///
    /// If the pane is not in use.
    #[doc(alias = "func_800A8A04")]
    pub fn pane_rect(&self, pool: &ViewportPool, pane: usize) -> ScreenRect {
        pool.handle_rect(self.viewport_in_use(pane))
    }

    /// The viewport of a pane that must be in use.
    fn viewport_in_use(&self, pane: usize) -> HandleId {
        self.panes[pane].viewport.expect("the pane is not in use")
    }

    /// The rectangle the arrangement gives a player pane, whether the pane
    /// is in use or not.
    #[doc(alias = "func_800A8A44")]
    pub fn pane_layout_rect(&self, pane: usize) -> LayoutRect {
        self.layout_rect(self.player_layout(pane))
    }

    /// Sets the field of view of a pane, and of its view if it has one.
    #[doc(alias = "func_800A8A88")]
    pub fn set_field_of_view(
        &mut self,
        env: &mut impl ViewEnvironment,
        pane: usize,
        field_of_view: f32,
    ) {
        self.panes[pane].field_of_view = field_of_view;
        if let Some(view) = self.panes[pane].view {
            env.set_view_field_of_view(view, field_of_view);
        }
    }

    /// The field of view of a pane in degrees.
    #[doc(alias = "func_800A8AD4")]
    pub fn field_of_view(&self, pane: usize) -> f32 {
        self.panes[pane].field_of_view
    }

    /// The aspect ratio of a pane's viewport.
    ///
    /// # Panics
    ///
    /// If the pane is not in use.
    #[doc(alias = "func_800A8AF0")]
    pub fn aspect_ratio(&self, env: &mut impl ViewEnvironment, pane: usize) -> f32 {
        env.viewport_aspect_ratio(self.viewport_in_use(pane))
    }

    /// Tells the split screen the size of the render target. If it differs
    /// from twice the halves that are stored, the halves are stored anew
    /// (rounded towards zero) and the panes are laid out again; an odd size
    /// therefore lays them out every time.
    #[doc(alias = "func_800A8D00")]
    pub fn set_screen_size(
        &mut self,
        pool: &mut ViewportPool,
        env: &mut impl ViewEnvironment,
        width: i32,
        height: i32,
    ) {
        if width != self.half_width << 1 || height != self.half_height << 1 {
            self.half_width = width / 2;
            self.half_height = height / 2;
            self.rebuild_panes(pool, env);
        }
    }
}

/// The frame scissor and the viewport of a pane's viewport handle.
fn bind_viewport(
    frame: &mut FrameState,
    pool: &ViewportPool,
    list: &mut DisplayList,
    viewport: HandleId,
) {
    frame.set_frame_scissor(pool.handle_rect(viewport).into());
    frame.sync_and_apply_frame_scissor(list);
    pool.set_viewport(list, viewport);
}

impl Screen {
    /// Makes the rectangle of the current pane the frame scissor, writes a
    /// pipe sync and the scissor (unless it is the active one), and the
    /// pane's viewport.
    ///
    /// # Panics
    ///
    /// If there is no current pane, or it is not in use.
    #[doc(alias = "func_800A8B24")]
    pub fn bind_current_pane(&mut self, list: &mut DisplayList) {
        let pane = self.split.current.expect("there is no current pane");
        let viewport = self.split.viewport_in_use(pane);
        bind_viewport(&mut self.frame, &self.viewports, list, viewport);
    }

    /// Starts the frame's list with the frame set-up
    /// ([`FrameState::begin_frame`]); no pane is the current one until the
    /// first is bound.
    #[doc(alias = "func_800A8BA8")]
    pub fn begin_frame(&mut self, list: &mut DisplayList, env: &mut impl FrameEnvironment) {
        self.split.current = None;
        self.frame.begin_frame(list, &self.target, env);
    }

    /// Makes the full-screen pane the current one and binds it.
    #[doc(alias = "func_800A8CCC")]
    pub fn bind_full_screen_pane(
        &mut self,
        list: &mut DisplayList,
        env: &mut impl ViewEnvironment,
    ) {
        self.split.set_current(env, FULL_SCREEN_PANE);
        self.bind_current_pane(list);
    }
}

/// The panes as the letterbox's draw sees them: it asks for the viewport
/// of a slot and nothing else.
struct PaneViewports<'a> {
    split: &'a SplitScreen,
    pool: &'a ViewportPool,
}

impl ViewSlots for PaneViewports<'_> {
    fn viewport(&mut self, view_index: usize) -> ViewportRect {
        self.split.pane_rect(self.pool, view_index).into()
    }

    fn full_viewport(&mut self, _view_index: usize) -> ViewportRect {
        unreachable!("the letterbox's draw asks for the viewport only")
    }

    fn set_fov(&mut self, _view_index: usize, _fov: f32) {
        unreachable!("the letterbox's draw asks for the viewport only")
    }

    fn fov(&mut self, _view_index: usize) -> f32 {
        unreachable!("the letterbox's draw asks for the viewport only")
    }

    fn current(&mut self) -> usize {
        unreachable!("the letterbox's draw asks for the viewport only")
    }

    fn view(&mut self, _view_index: usize) -> Option<&View> {
        unreachable!("the letterbox's draw asks for the viewport only")
    }

    fn viewport_size(&mut self, _view_index: usize) -> Option<ViewportSize> {
        unreachable!("the letterbox's draw asks for the viewport only")
    }
}

impl Screen {
    /// Steps to the next player pane in use and binds it; returns whether
    /// there was one.
    ///
    /// `start` is the pane to go on from: `Some(pane)` makes the pane
    /// before it the current one first (the step then goes on from there),
    /// `None` goes on from the current pane (or from the first pane, after
    /// the frame set-up). If the pane left has a view, the letterbox bars
    /// of its slot are drawn first ([`Letterbox::draw`]) with `bar_color`.
    /// The next pane in use among the four player panes becomes the
    /// current one (its view the active one) and is bound
    /// ([`Screen::bind_current_pane`]); if there is none, the current pane
    /// is left at 4 and nothing is bound.
    ///
    /// # Panics
    ///
    /// If the current pane is 5 or more, if the pane left has bars in
    /// motion and a view but no viewport, and as [`Letterbox::draw`].
    #[doc(alias = "func_800A8BD4")]
    pub fn step_to_next_pane(
        &mut self,
        list: &mut DisplayList,
        letterbox: &Letterbox,
        fog: &mut FogState,
        bar_color: [i32; 3],
        env: &mut impl ViewEnvironment,
        start: Option<usize>,
    ) -> bool {
        if let Some(start) = start {
            // The pane before the first one is the original's -1.
            self.split.current = start.checked_sub(1);
        }
        if let Some(pane) = self.split.current
            && self.split.panes[pane].view.is_some()
        {
            let mut panes = PaneViewports {
                split: &self.split,
                pool: &self.viewports,
            };
            letterbox.draw(list, fog, &mut panes, bar_color, pane);
        }
        let mut next = self.split.current.map_or(0, |pane| pane + 1);
        while next < PLAYER_PANE_COUNT && self.split.panes[next].viewport.is_none() {
            next += 1;
        }
        self.split.current = Some(next);
        if next >= PLAYER_PANE_COUNT {
            return false;
        }
        self.split.set_current(env, next);
        self.bind_current_pane(list);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gfx::display_list::{Address, Command};
    use crate::gfx::screen::testing::{Env as Views, layouts};
    use crate::gfx::viewport::ViewportSlot;
    use crate::gfx::viewport::ViewportSlotState;

    fn set_up() -> (SplitScreen, ViewportPool, Views) {
        let mut split = SplitScreen::new(layouts());
        let mut pool = ViewportPool::new();
        let mut views = Views::default();
        split.set_screen_size(&mut pool, &mut views, 304, 228);
        split.init(&mut pool, &mut views);
        (split, pool, views)
    }

    fn rect(x: i32, y: i32, width: i32, height: i32) -> LayoutRect {
        LayoutRect::new(x, y, width, height)
    }

    #[test]
    fn the_layout_entry_follows_from_the_number_of_panes() {
        let mut split = SplitScreen::new(layouts());
        let entries = |split: &SplitScreen| [0, 1, 2, 3].map(|pane| split.layout_index(pane));
        assert_eq!(entries(&split), [0; 4]);
        split.player_panes = 1;
        assert_eq!(entries(&split), [0; 4]);
        split.player_panes = 2;
        assert_eq!(entries(&split), [1, 2, 3, 4]);
        split.player_panes = 3;
        assert_eq!(entries(&split), [1, 5, 6, 7]);
        split.player_panes = 4;
        assert_eq!(entries(&split), [3, 4, 5, 6]);
        split.player_panes = 5;
        assert_eq!(entries(&split), [0; 4]);
        // The second set of arrangements.
        split.layout_variant = LayoutVariant::Second;
        split.player_panes = 2;
        assert_eq!(entries(&split), [7, 8, 9, 10]);
        split.player_panes = 3;
        assert_eq!(entries(&split), [7, 4, 6, 8]);
        split.player_panes = 4;
        assert_eq!(entries(&split), [3, 4, 5, 6]);
    }

    #[test]
    fn a_layout_is_scaled_by_the_half_target_with_a_line_between_panes() {
        let mut split = SplitScreen::new(layouts());
        split.half_width = 152;
        split.half_height = 114;
        assert_eq!(split.layout_rect(0), rect(0, 0, 304, 228));
        assert_eq!(split.layout_rect(1), rect(0, 0, 304, 113));
        assert_eq!(split.layout_rect(2), rect(0, 115, 304, 113));
        assert_eq!(split.layout_rect(6), rect(153, 115, 151, 113));
        // The top edge gets its line for any part but 0, the others for 1
        // only.
        split.layouts[0] = PaneLayout {
            x: 2,
            y: 2,
            width: 3,
            height: -1,
        };
        assert_eq!(split.layout_rect(0), rect(304, 229, 456, -114));
        // The products wrap in 32 bits.
        split.half_width = i32::MAX;
        assert_eq!(split.layout_rect(0).x, -2);
        assert_eq!(split.layout_rect(0).width, i32::MAX - 2);
    }

    #[test]
    fn the_set_up_creates_the_full_screen_pane() {
        let (split, pool, views) = set_up();
        assert_eq!(split.current(), Some(4));
        assert_eq!(split.view(FULL_SCREEN_PANE), Some(ViewHandle(1)));
        let viewport = split.viewport(FULL_SCREEN_PANE).unwrap();
        // The size was set before the view existed: the pane was laid out
        // once without a view and once with it.
        assert_eq!(viewport.number(), 0);
        assert_eq!(pool.handles[0].slot, ViewportSlot::new(1));
        assert_eq!(pool.slots[0], ViewportSlotState::Released);
        assert_eq!(split.pane_rect(&pool, FULL_SCREEN_PANE).width, 304);
        assert_eq!(split.field_of_view(FULL_SCREEN_PANE), 40.0);
        assert_eq!(
            views.asked,
            [
                "lens 4 40 1",
                "create 1",
                "active Some(1)",
                "fit 1 to 0",
                "lens 4 40 1",
                "reset lenses",
                "active Some(1)",
            ]
        );
    }

    #[test]
    fn adding_panes_grows_the_arrangement() {
        let (mut split, mut pool, mut views) = set_up();
        split.add_pane(&mut pool, &mut views, 0);
        assert_eq!(split.player_panes, 1);
        // One pane: the whole target.
        assert_eq!(split.pane_rect(&pool, 0).height, 228);
        split.add_pane(&mut pool, &mut views, 1);
        assert_eq!(split.player_panes, 2);
        // Two panes: the first one was laid out again.
        assert_eq!(split.pane_rect(&pool, 0).height, 113);
        assert_eq!(split.pane_rect(&pool, 1).y, 115);
        assert_eq!(split.pane_layout_rect(1), rect(0, 115, 304, 113));
        // Adding a pane that is in use changes nothing.
        let before = (split.clone(), pool.clone());
        split.add_pane(&mut pool, &mut views, 1);
        assert_eq!((split.clone(), pool.clone()), before);
    }

    #[test]
    fn removing_the_last_pane_forgets_the_arrangement() {
        let (mut split, mut pool, mut views) = set_up();
        split.add_pane(&mut pool, &mut views, 0);
        split.add_pane(&mut pool, &mut views, 1);
        assert_eq!(split.bind_view(&mut views, 1, ViewHandle(7)), None);
        // A pane in the middle: the arrangement stays.
        assert!(split.remove_pane(&mut pool, &mut views, 0));
        assert_eq!(split.player_panes, 2);
        assert!(!split.remove_pane(&mut pool, &mut views, 0));
        views.asked.clear();
        // The last pane: the count drops to 0, not to the panes left.
        split.add_pane(&mut pool, &mut views, 0);
        views.asked.clear();
        assert!(split.remove_pane(&mut pool, &mut views, 1));
        assert_eq!(split.player_panes, 0);
        assert_eq!(split.view(1), None);
        // ScreenPane 0 is still in use and now covers the whole target.
        assert_eq!(split.pane_rect(&pool, 0).height, 228);
        assert_eq!(
            views.asked,
            ["lens 0 40 1", "fit 1 to 0", "lens 4 40 1", "active Some(1)"]
        );
    }

    #[test]
    fn a_view_is_bound_to_a_pane_in_use_only() {
        let (mut split, mut pool, mut views) = set_up();
        assert_eq!(split.bind_view(&mut views, 0, ViewHandle(5)), None);
        assert_eq!(split.view(0), None);
        split.add_pane(&mut pool, &mut views, 0);
        views.asked.clear();
        assert_eq!(split.bind_view(&mut views, 0, ViewHandle(5)), None);
        assert_eq!(
            split.bind_view(&mut views, 0, ViewHandle(6)),
            Some(ViewHandle(5))
        );
        // The current pane's view becomes the active one.
        split.set_current(&mut views, 0);
        split.bind_view(&mut views, 0, ViewHandle(8));
        assert_eq!(
            views.asked,
            [
                "fit 5 to 1",
                "fit 6 to 1",
                "active Some(6)",
                "fit 8 to 1",
                "active Some(8)"
            ]
        );
        assert_eq!(split.unbind_view(0), Some(ViewHandle(8)));
        assert_eq!(split.unbind_view(0), None);
        // A pane that is not in use keeps a view that was left on it.
        split.panes[2].view = Some(ViewHandle(9));
        assert_eq!(split.unbind_view(2), None);
        assert_eq!(split.view(2), Some(ViewHandle(9)));
    }

    #[test]
    fn the_field_of_view_reaches_the_view_if_there_is_one() {
        let (mut split, mut pool, mut views) = set_up();
        split.add_pane(&mut pool, &mut views, 0);
        views.asked.clear();
        split.set_field_of_view(&mut views, 0, 55.0);
        split.set_field_of_view(&mut views, FULL_SCREEN_PANE, 60.0);
        assert_eq!(split.field_of_view(0), 55.0);
        assert_eq!(views.asked, ["fov 1 60"]);
        assert_eq!(split.aspect_ratio(&mut views, 0), 1.5);
        split.update_lenses(&mut views);
        // ScreenPane 0 has no view.
        assert_eq!(views.asked[1..], ["aspect 1", "update 4"]);
    }

    #[test]
    fn the_size_lays_the_panes_out_only_when_it_changes() {
        let (mut split, mut pool, mut views) = set_up();
        views.asked.clear();
        split.set_screen_size(&mut pool, &mut views, 304, 228);
        assert!(views.asked.is_empty());
        split.set_screen_size(&mut pool, &mut views, 160, 128);
        assert_eq!((split.half_width, split.half_height), (80, 64));
        assert_eq!(views.asked, ["fit 1 to 0", "lens 4 40 1"]);
        // An odd size never equals twice its half.
        split.set_screen_size(&mut pool, &mut views, 161, 128);
        split.set_screen_size(&mut pool, &mut views, 161, 128);
        assert_eq!(views.asked.len(), 6);
        assert_eq!(split.half_width, 80);
        // The halves round towards zero.
        split.set_screen_size(&mut pool, &mut views, -3, -1);
        assert_eq!((split.half_width, split.half_height), (-1, 0));
    }

    #[test]
    fn the_shutdown_frees_the_viewports_and_the_full_screen_view() {
        let (mut split, mut pool, mut views) = set_up();
        split.add_pane(&mut pool, &mut views, 0);
        split.bind_view(&mut views, 0, ViewHandle(5));
        views.asked.clear();
        split.shutdown(&mut pool, &mut views);
        assert_eq!(views.asked, ["free Some(ViewHandle(1))"]);
        assert_eq!(pool.handles_in_use, [false; 8]);
        assert!(split.panes.iter().all(|pane| pane.viewport.is_none()));
        assert_eq!(split.view(FULL_SCREEN_PANE), None);
        assert_eq!(split.view(0), Some(ViewHandle(5)));
    }

    #[test]
    fn binding_a_pane_sets_the_scissor_and_the_viewport() {
        let (split, pool, mut views) = set_up();
        let mut screen = Screen::new(split.layouts.clone());
        screen.split = split;
        screen.viewports = pool;
        screen.split.add_pane(&mut screen.viewports, &mut views, 0);
        screen.split.add_pane(&mut screen.viewports, &mut views, 1);
        screen.split.set_current(&mut views, 1);
        let mut list = DisplayList::new();
        screen.bind_current_pane(&mut list);
        let slot = screen.viewports.handles[2].slot;
        assert_eq!(list.len(), 3);
        assert_eq!(list.commands()[0], Command::PipeSync);
        assert!(matches!(list.commands()[1], Command::SetScissor { .. }));
        assert_eq!(
            list.commands()[2],
            Command::SetViewport(Address::Viewport { slot })
        );
        assert_eq!(screen.frame.frame_scissor.y, 115);
        // The same pane again: the scissor is the active one.
        screen.bind_current_pane(&mut list);
        assert_eq!(list.len(), 5);
        screen.bind_full_screen_pane(&mut list, &mut views);
        assert_eq!(screen.split.current(), Some(4));
        assert_eq!(screen.frame.frame_scissor.height, 228);
        assert_eq!(list.len(), 8);
    }

    /// A screen with the player panes 0 and 2 in use and a view bound to
    /// the first, after the frame set-up.
    fn two_player_panes() -> (Screen, Views) {
        let (split, pool, mut views) = set_up();
        let mut screen = Screen::new(split.layouts.clone());
        screen.split = split;
        screen.viewports = pool;
        screen.split.add_pane(&mut screen.viewports, &mut views, 0);
        screen.split.add_pane(&mut screen.viewports, &mut views, 2);
        screen.split.bind_view(&mut views, 0, ViewHandle(5));
        screen.split.current = None;
        views.asked.clear();
        (screen, views)
    }

    #[test]
    fn stepping_goes_through_the_panes_in_use_and_ends_at_four() {
        use crate::effects::letterbox::{BarState, Letterbox};
        let (mut screen, mut views) = two_player_panes();
        let letterbox = Letterbox::new();
        let mut fog = FogState::new();
        let mut list = DisplayList::new();
        let step = |screen: &mut Screen,
                    views: &mut Views,
                    list: &mut DisplayList,
                    fog: &mut FogState,
                    start| {
            screen.step_to_next_pane(list, &letterbox, fog, [0; 3], views, start)
        };
        // After the frame set-up: the first pane in use.
        assert!(step(&mut screen, &mut views, &mut list, &mut fog, None));
        assert_eq!(screen.split.current(), Some(0));
        assert_eq!(views.asked, ["active Some(5)"]);
        // Pane 1 is not in use and is skipped.
        assert!(step(&mut screen, &mut views, &mut list, &mut fog, None));
        assert_eq!(screen.split.current(), Some(2));
        // Each pane bound three commands: a sync, the scissor, the viewport.
        assert_eq!(list.len(), 6);
        // None is left: the current pane is the full-screen pane's index, and
        // nothing is bound.
        assert!(!step(&mut screen, &mut views, &mut list, &mut fog, None));
        assert_eq!(screen.split.current(), Some(4));
        assert_eq!(list.len(), 6);
        // A first pane starts after the pane before it.
        assert!(step(&mut screen, &mut views, &mut list, &mut fog, Some(1)));
        assert_eq!(screen.split.current(), Some(2));
        assert!(step(&mut screen, &mut views, &mut list, &mut fog, Some(0)));
        assert_eq!(screen.split.current(), Some(0));
        // The bars of the pane left are drawn if it has a view and they move.
        let mut letterbox = Letterbox::new();
        letterbox.bars[0].state = BarState::Opening;
        letterbox.bars[0].height = 7;
        letterbox.bars[0].target = 28;
        let before = list.len();
        assert!(screen.step_to_next_pane(
            &mut list,
            &letterbox,
            &mut fog,
            [1, 2, 3],
            &mut views,
            None
        ));
        // Two rectangles (three commands each) and the binding of pane 2.
        assert_eq!(list.len() - before, 6 + 3);
        // Pane 2 has no view: its bars are not drawn, though they move.
        let mut letterbox = Letterbox::new();
        letterbox.bars[2].state = BarState::Closing;
        letterbox.bars[2].target = 28;
        let before = list.len();
        assert!(
            !screen.step_to_next_pane(&mut list, &letterbox, &mut fog, [0; 3], &mut views, None)
        );
        assert_eq!(list.len(), before);
    }

    #[test]
    #[should_panic(expected = "there is no current pane")]
    fn binding_without_a_current_pane_stops() {
        let (split, pool, _) = set_up();
        let mut screen = Screen::new(split.layouts.clone());
        screen.split = split;
        screen.viewports = pool;
        screen.split.current = None;
        screen.bind_current_pane(&mut DisplayList::new());
    }

    #[test]
    #[should_panic(expected = "the pane is not in use")]
    fn the_rectangle_of_a_pane_that_is_not_in_use_stops() {
        let (split, pool, _) = set_up();
        let _ = split.pane_rect(&pool, 2);
    }
}
