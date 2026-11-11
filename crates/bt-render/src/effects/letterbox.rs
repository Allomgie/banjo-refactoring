//! The cinematic letterbox: black bars that close in on a view from the
//! top and the bottom.
//!
//! Ported from `core2/1E9E480.c` (decomp `dd255b2`): the four functions of
//! the file that the mapping gives to the effects. The rest of the file,
//! the lenses of the views, is `bt_render::camera::lens`.
//!
//! # What the original does
//!
//! A cutscene asks for the bars of a view slot to open (`func_800C52F4`) or
//! to close (`func_800C53EC`), with a step in pixels per frame. Each of the
//! five slots has a small state machine: off, opening, open, closing. While
//! the bars open, the height of each bar grows by the step every frame
//! until it reaches the full height, which makes the picture 16 by 9
//! (`width * 0.5625` rows, rounded up to an even number, the rest is
//! split between the two bars). When the bars are fully in, the viewport of
//! the slot is made lower by the height of both bars and the view gets the
//! aspect ratio and the field of view of the lower viewport
//! (`func_800C524C`); the bars are not drawn any more, because the viewport
//! does not show that part of the screen. While the bars move (opening or
//! closing), `func_800C5668` draws them as two translucent rectangles whose
//! alpha is the fraction of the full height that is in.
//!
//! The per-frame advance of the bars lives in `func_800C54F0`, which the
//! mapping gives to the camera (`bt_render::camera::lens`, deferred); it
//! reads and writes [`Letterbox::bars`] and calls [`set_bar_height`].
//!
//! | Original | Rust |
//! |---|---|
//! | `func_800C524C` | [`set_bar_height`] |
//! | `func_800C52F4` | [`Letterbox::start_opening`] |
//! | `func_800C53EC` | [`Letterbox::start_closing`] |
//! | `func_800C5668` | [`Letterbox::draw`] |
//!
//! | Original global | Rust |
//! |---|---|
//! | `D_8012A9A0.bars` (+0x00, five entries of 16 bytes) | [`Letterbox::bars`] |
//! | `D_8011A880` (16 bytes of the build, three `s32` are read) | the argument `color` of [`Letterbox::draw`] |
//!
//! Nothing is deferred.
//!
//! # Equivalence decisions
//!
//! - **The state byte** holds 0 to 3 in the original (nothing else is ever
//!   written to it); [`BarState`] has those four values. The tests of the
//!   original (`== 1`, `== 2`, `== 0`, `== 3`) are matches on the enum.
//! - **The view index** is not checked by the original (an index of 5 or
//!   more reads and writes the neighbouring fields of the block). The port's
//!   array has five elements and a larger index panics. The callers pass the
//!   index of a slot.
//! - **The frame driver** (`core2/1E80A70.c`, not ported yet) is reached
//!   through [`LetterboxSlots`], which adds to
//!   [`ViewSlots`] the viewport and the view of a slot and the two
//!   functions of other modules that [`set_bar_height`] calls with them. A
//!   slot without a viewport or a view is not handled: the original passes
//!   the NULL on to callees that read through it, which the port does not
//!   model; the tokens of the port are never missing.
//! - **The colour of the bars** is the build's 16 zero bytes `D_8011A880`
//!   (ROM content, R-1.10): the three `s32` the tint reads are an argument.
//! - **Types of the C** (matching artefacts): the original reads the same
//!   block as three differently named structs (`LocalView`, `EntryC54F0`
//!   and `LocalEntry`); the bar is one struct here, with the names of what
//!   the fields do.

use bt_core::math::float::truncate_to_i32;

use super::fog::FogState;
use super::tint::tint_rectangle;
use crate::camera::lens::{VIEW_COUNT, ViewLenses, ViewSlots, ViewportRect};
use crate::gfx::display_list::DisplayList;

/// The height of the picture inside the bars as a fraction of its width: 9
/// over 16 as a float (a literal of the C).
const PICTURE_HEIGHT_PER_WIDTH: f32 = 0.5625;
/// The alpha of a fully closed bar as a float: the fraction of the bar that
/// is in times this is the alpha of the rectangle (a literal of the C).
const FULL_ALPHA: f32 = 255.0;

/// What the letterbox asks of the frame driver's view slots
/// (`core2/1E80A70.c`, not ported yet), on top of the questions of
/// [`ViewSlots`].
pub trait LetterboxSlots: ViewSlots {
    /// What the driver hands out for the viewport of a slot (the original
    /// passes a pointer to the viewport handle on).
    type Viewport: Copy;
    /// What the driver hands out for the view of a slot (the original passes
    /// a pointer to the view on).
    type View: Copy;

    /// The viewport handle of a slot. The original's `func_800A89A0`; once
    /// the frame driver is ported, the Rust item that ports it.
    fn viewport_handle(&mut self, view_index: usize) -> Self::Viewport;
    /// The view bound to a slot. The original's `func_800A8984`.
    fn view_handle(&mut self, view_index: usize) -> Self::View;
    /// Moves and resizes a viewport handle to a rectangle of the screen. The
    /// original's `func_80015B34` (`bt_render::gfx::viewport::ViewportPool::move_handle`).
    fn move_viewport(&mut self, viewport: Self::Viewport, rect: ViewportRect);
    /// Gives the view the aspect ratio of the viewport. The original's
    /// `func_80015CE8` (`bt_render::camera::aspect::WidescreenSetting::apply_viewport_aspect`).
    fn apply_viewport_aspect(&mut self, viewport: Self::Viewport, view: Self::View);
}

/// Where the bars of a slot are in their cycle.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum BarState {
    /// No bars.
    #[default]
    Off,
    /// The bars grow towards their full height.
    Opening,
    /// The bars are fully in; the viewport has been made lower.
    Open,
    /// The bars shrink towards nothing.
    Closing,
}

impl BarState {
    /// The state of the original's byte, `None` for a value the original
    /// never writes.
    pub const fn from_code(code: u8) -> Option<BarState> {
        match code {
            0 => Some(BarState::Off),
            1 => Some(BarState::Opening),
            2 => Some(BarState::Open),
            3 => Some(BarState::Closing),
            _ => None,
        }
    }

    /// The original's byte.
    pub const fn code(self) -> u8 {
        match self {
            BarState::Off => 0,
            BarState::Opening => 1,
            BarState::Open => 2,
            BarState::Closing => 3,
        }
    }
}

/// The bars of one view slot (16 bytes in the original).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct LetterboxBar {
    /// How high each bar is now, in pixels.
    pub height: i32,
    /// How much the height changes per frame, in pixels; 0 changes it at
    /// once.
    pub step: i32,
    /// The full height of a bar, in pixels.
    pub target: i32,
    /// Where the bars are in their cycle.
    pub state: BarState,
}

/// The bars of the five view slots.
#[doc(alias = "D_8012A9A0")]
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Letterbox {
    /// The bars of each slot (the first 0x50 bytes of the block).
    pub bars: [LetterboxBar; VIEW_COUNT],
}

/// Makes the viewport of a slot lower by `bar_height` rows at the top and at
/// the bottom of the slot's full rectangle, gives the view the aspect ratio
/// of the lower viewport, and applies the slot's field of view again, which
/// depends on the viewport's height.
///
/// # Panics
///
/// If `view_index` is [`VIEW_COUNT`] or more, and as
/// [`ViewLenses::set_fov`].
#[doc(alias = "func_800C524C")]
pub fn set_bar_height<S: LetterboxSlots>(
    slots: &mut S,
    lenses: &mut ViewLenses,
    view_index: usize,
    bar_height: i32,
) {
    let viewport = slots.viewport_handle(view_index);
    let view = slots.view_handle(view_index);
    let full = slots.full_viewport(view_index);
    slots.move_viewport(
        viewport,
        ViewportRect {
            x: full.x,
            y: full.y.wrapping_add(bar_height),
            width: full.width,
            height: full.height.wrapping_sub(bar_height.wrapping_mul(2)),
        },
    );
    slots.apply_viewport_aspect(viewport, view);
    let fov = lenses.fov(view_index);
    lenses.set_fov(slots, view_index, fov);
}

impl Letterbox {
    /// No bars on any slot.
    pub const fn new() -> Letterbox {
        Letterbox {
            bars: [LetterboxBar {
                height: 0,
                step: 0,
                target: 0,
                state: BarState::Off,
            }; VIEW_COUNT],
        }
    }

    /// Starts opening the bars of a slot, growing by `step` pixels per frame.
    /// A step of 0 opens them at once. Returns `false` and changes nothing
    /// if they are opening or open already.
    ///
    /// The full height of a bar is what is left of the slot's full height
    /// when the picture is 16 by 9 (its height rounded up to an even number
    /// of rows), shared between the two bars.
    ///
    /// # Panics
    ///
    /// If `view_index` is [`VIEW_COUNT`] or more, as
    /// [`truncate_to_i32`] for a width the console could not convert, and
    /// as [`set_bar_height`].
    #[doc(alias = "func_800C52F4")]
    pub fn start_opening<S: LetterboxSlots>(
        &mut self,
        slots: &mut S,
        lenses: &mut ViewLenses,
        view_index: usize,
        step: i32,
    ) -> bool {
        let bar = &mut self.bars[view_index];
        if matches!(bar.state, BarState::Opening | BarState::Open) {
            return false;
        }
        bar.state = BarState::Opening;
        bar.height = 0;
        bar.step = step;
        let full = slots.full_viewport(view_index);
        let mut picture_height = truncate_to_i32(full.width as f32 * PICTURE_HEIGHT_PER_WIDTH);
        if picture_height & 1 != 0 {
            picture_height = picture_height.wrapping_add(1);
        }
        bar.target = full.height.wrapping_sub(picture_height) / 2;
        if step == 0 {
            bar.height = bar.target;
            bar.state = BarState::Open;
            let target = bar.target;
            set_bar_height(slots, lenses, view_index, target);
        }
        true
    }

    /// Starts closing the bars of a slot, shrinking by `step` pixels per
    /// frame. The slot's viewport gets its full height back at once; a step
    /// of 0 also takes the bars away at once. Returns `false` and changes
    /// nothing if they are off or closing already.
    ///
    /// # Panics
    ///
    /// If `view_index` is [`VIEW_COUNT`] or more, and as [`set_bar_height`].
    #[doc(alias = "func_800C53EC")]
    pub fn start_closing<S: LetterboxSlots>(
        &mut self,
        slots: &mut S,
        lenses: &mut ViewLenses,
        view_index: usize,
        step: i32,
    ) -> bool {
        let bar = &mut self.bars[view_index];
        if matches!(bar.state, BarState::Off | BarState::Closing) {
            return false;
        }
        bar.state = BarState::Closing;
        bar.step = step;
        set_bar_height(slots, lenses, view_index, 0);
        if step == 0 {
            self.bars[view_index].height = 0;
        }
        true
    }

    /// Draws the bars of a slot while they open or close: two rectangles of
    /// the bar's height at the top and the bottom of the slot's viewport,
    /// with the colour `color` (three `s32`, the low byte of each is used)
    /// and the fraction of the full height that is in as their alpha. Bars
    /// that are off or fully open draw nothing.
    ///
    /// # Panics
    ///
    /// If `view_index` is [`VIEW_COUNT`] or more, and as [`truncate_to_i32`]
    /// when the fraction is not a number the console converts (a full
    /// height of 0 with a bar of 0 or of any height).
    #[doc(alias = "func_800C5668")]
    pub fn draw(
        &self,
        list: &mut DisplayList,
        fog: &mut FogState,
        slots: &mut impl ViewSlots,
        color: [i32; 3],
        view_index: usize,
    ) {
        let bar = &self.bars[view_index];
        if matches!(bar.state, BarState::Closing | BarState::Opening) {
            let viewport = slots.viewport(view_index);
            let bar_height = bar.height;
            let progress = bar.height as f32 / bar.target as f32;
            let alpha = truncate_to_i32(progress * FULL_ALPHA);
            tint_rectangle(
                list,
                fog,
                alpha,
                color,
                viewport.x,
                viewport.y,
                viewport.width,
                bar_height,
            );
            tint_rectangle(
                list,
                fog,
                alpha,
                color,
                viewport.x,
                viewport
                    .y
                    .wrapping_add(viewport.height)
                    .wrapping_sub(bar_height),
                viewport.width,
                bar_height,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::camera::lens::{ViewSlots, ViewportSize};
    use crate::camera::view::View;

    /// A frame driver with one rectangle for every slot and a log.
    struct Slots {
        full: ViewportRect,
        fov: f32,
        log: Vec<String>,
    }

    impl ViewSlots for Slots {
        fn viewport(&mut self, _view_index: usize) -> ViewportRect {
            self.full
        }
        fn full_viewport(&mut self, _view_index: usize) -> ViewportRect {
            self.full
        }
        fn set_fov(&mut self, view_index: usize, fov: f32) {
            self.log.push(format!("fov {view_index} {fov}"));
        }
        fn fov(&mut self, _view_index: usize) -> f32 {
            self.fov
        }
        fn current(&mut self) -> usize {
            0
        }
        fn view(&mut self, _view_index: usize) -> Option<&View> {
            None
        }
        fn viewport_size(&mut self, _view_index: usize) -> Option<ViewportSize> {
            None
        }
    }

    impl LetterboxSlots for Slots {
        type Viewport = u8;
        type View = u8;
        fn viewport_handle(&mut self, _view_index: usize) -> u8 {
            1
        }
        fn view_handle(&mut self, _view_index: usize) -> u8 {
            2
        }
        fn move_viewport(&mut self, viewport: u8, rect: ViewportRect) {
            self.log.push(format!("move {viewport} {rect:?}"));
        }
        fn apply_viewport_aspect(&mut self, viewport: u8, view: u8) {
            self.log.push(format!("aspect {viewport} {view}"));
        }
    }

    fn slots() -> Slots {
        Slots {
            full: ViewportRect {
                x: 0,
                y: 0,
                width: 304,
                height: 228,
            },
            fov: 40.0,
            log: Vec::new(),
        }
    }

    #[test]
    fn the_full_height_of_a_bar_leaves_a_picture_of_sixteen_by_nine() {
        let (mut letterbox, mut lenses, mut slots) = (Letterbox::new(), ViewLenses::new(), slots());
        assert!(letterbox.start_opening(&mut slots, &mut lenses, 2, 3));
        // 304 * 9/16 = 171, rounded up to 172; (228 - 172) / 2 = 28.
        let bar = letterbox.bars[2];
        assert_eq!((bar.height, bar.step, bar.target), (0, 3, 28));
        assert_eq!(bar.state, BarState::Opening);
        assert!(slots.log.is_empty());
        assert!(!letterbox.start_opening(&mut slots, &mut lenses, 2, 3));
    }

    #[test]
    fn a_step_of_zero_opens_at_once_and_closes_at_once() {
        let (mut letterbox, mut lenses, mut slots) = (Letterbox::new(), ViewLenses::new(), slots());
        assert!(letterbox.start_opening(&mut slots, &mut lenses, 0, 0));
        assert_eq!(letterbox.bars[0].state, BarState::Open);
        assert_eq!(letterbox.bars[0].height, 28);
        assert!(slots.log[0].contains("height: 172"));
        assert!(letterbox.start_closing(&mut slots, &mut lenses, 0, 0));
        assert_eq!(letterbox.bars[0].state, BarState::Closing);
        assert_eq!(letterbox.bars[0].height, 0);
        assert!(!letterbox.start_closing(&mut slots, &mut lenses, 0, 0));
        assert!(!letterbox.start_closing(&mut slots, &mut lenses, 1, 0));
    }

    #[test]
    fn bars_that_are_off_or_open_draw_nothing() {
        let (mut letterbox, mut slots) = (Letterbox::new(), slots());
        let mut list = DisplayList::new();
        let mut fog = FogState::new();
        letterbox.draw(&mut list, &mut fog, &mut slots, [0; 3], 0);
        letterbox.bars[0].state = BarState::Open;
        letterbox.draw(&mut list, &mut fog, &mut slots, [0; 3], 0);
        assert_eq!(list.len(), 0);
        letterbox.bars[0] = LetterboxBar {
            height: 14,
            step: 1,
            target: 28,
            state: BarState::Opening,
        };
        letterbox.draw(&mut list, &mut fog, &mut slots, [0; 3], 0);
        assert_eq!(list.len(), 6);
    }
}
