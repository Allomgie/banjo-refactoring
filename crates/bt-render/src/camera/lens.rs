//! The lenses of the views: the field of view and the zoom of each of the
//! five view slots, and how they reach the view.
//!
//! Ported from `core2/1E9E480.c` (decomp `dd255b2`): 8 of the 12 functions
//! the mapping gives to the camera. The other four are deferred (below);
//! the letterbox bars of the same TU are `bt_render::effects`.
//!
//! # What the original does
//!
//! The frame driver (`core2/1E80A70.c`) has five view slots, each with a
//! view, a viewport and a field of view. This TU keeps a *base* field of
//! view and a zoom per slot. Setting either computes the field of view the
//! slot really gets and hands it to the driver (`func_800A8A88`):
//!
//! - a zoom other than 1 narrows the field of view to
//!   `2 · atan(tan(fov / 2) / zoom)`;
//! - a viewport that is lower than the slot's full rectangle (the
//!   letterbox bars shrink it) gets the field of view that shows the same
//!   picture height per pixel: `2 · atan(height / (full height / tan(fov
//!   / 2)))`.
//!
//! # Shape of the port
//!
//! The parallel arrays in the global block `D_8012A9A0` are the fields of
//! [`ViewLenses`]. What the functions ask of the frame driver, which is
//! not ported yet, goes through [`ViewSlots`]; its methods are called in
//! the original's order.
//!
//! | Original | Rust |
//! |---|---|
//! | `func_800C5008` | [`scale_to_viewport`] |
//! | `func_800C5094` | [`apply_fov`] |
//! | `func_800C5148` | [`ViewLenses::set_fov`] |
//! | `func_800C517C` | [`ViewLenses::fov`](method@ViewLenses::fov) |
//! | `func_800C5190` | [`ViewLenses::zoom`](method@ViewLenses::zoom) |
//! | `func_800C51A4` | [`ViewLenses::set_zoom`] |
//! | `func_800C5464` | [`ViewLenses::reset`] |
//! | `func_800C54CC` | [`ViewLenses::store`] |
//!
//! | Original global | Rust |
//! |---|---|
//! | `D_8012A9A0.fov` (+0x50, five floats) | [`ViewLenses::fov`](field@ViewLenses::fov) |
//! | `D_8012A9A0.zoom` (+0x64, also `D_8012AA04`) | [`ViewLenses::zoom`](field@ViewLenses::zoom) |
//! | `D_8012A9A0.aspect_offset` (+0x78) | [`ViewLenses::aspect_offset`] |
//! | `D_8012A9A0.fov_offset` (+0x7C) | [`ViewLenses::fov_offset`] |
//! | `D_8012A9A0.bars` (+0x00) | the letterbox bars, `bt_render::effects` |
//!
//! # Deferred
//!
//! `func_800C4B90` (the shake offsets), `func_800C4C34` and
//! `func_800C4E58` (the projection to the screen and back) and
//! `func_800C54F0` (the update of a frame) read the view or the viewport
//! handle of a slot through a pointer that the frame driver returns
//! (`func_800A8984`, `func_800A89A0`). The oracle cannot hand out such a
//! pointer from a stub, so they wait for the frame driver
//! (`mapping/deferred.toml`). The two offsets they use are fields here
//! already, so that the block has its final shape.
//!
//! # Equivalence decisions
//!
//! - **The view index** is not checked by the original (an index of 5 or
//!   more reads and writes the neighbouring fields of the block). The
//!   port's arrays have five elements and a larger index panics. The
//!   callers pass the index of a slot.
//! - **Types of the C** (matching artefacts): `func_800C5094` declares the
//!   x, y and width it does not use as floats and passes their addresses
//!   to a callee that stores integers; the zoom array is declared `s32`
//!   in the block and `float` as `D_8012AA04`. The zoom is a float.

use bt_core::math::trig;

/// The number of view slots.
pub const VIEW_COUNT: usize = 5;

/// The base field of view after a reset, in degrees.
pub const DEFAULT_FOV: f32 = 40.0;
/// The zoom after a reset.
pub const DEFAULT_ZOOM: f32 = 1.0;

/// The width of the screen that [`scale_to_viewport`] takes positions
/// from.
const SCREEN_WIDTH: f32 = 304.0;
/// The height of that screen.
const SCREEN_HEIGHT: f32 = 228.0;

/// A rectangle of a view slot on the screen, in pixels.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ViewportRect {
    /// The left edge.
    pub x: i32,
    /// The top edge.
    pub y: i32,
    /// The width.
    pub width: i32,
    /// The height.
    pub height: i32,
}

/// What the lenses ask of the frame driver's view slots
/// (`core2/1E80A70.c`, not ported yet).
pub trait ViewSlots {
    /// The viewport of a slot as it is drawn now (`func_800A8A04`).
    fn viewport(&mut self, view_index: usize) -> ViewportRect;
    /// The full rectangle of a slot, without the letterbox bars
    /// (`func_800A8A44`).
    fn full_viewport(&mut self, view_index: usize) -> ViewportRect;
    /// Sets the field of view of a slot, in degrees (`func_800A8A88`).
    fn set_fov(&mut self, view_index: usize, fov: f32);
}

/// The base field of view and the zoom of every view slot, and the
/// offsets a frame adds.
#[doc(alias = "D_8012A9A0")]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ViewLenses {
    /// The base field of view of each slot, in degrees.
    pub fov: [f32; VIEW_COUNT],
    /// The zoom of each slot.
    #[doc(alias = "D_8012AA04")]
    pub zoom: [f32; VIEW_COUNT],
    /// What the camera shakes of this frame add to the product of aspect
    /// ratio and field of view. Only the deferred functions use it.
    pub aspect_offset: f32,
    /// What the camera shakes of this frame add to the field of view.
    /// Only the deferred functions use it.
    pub fov_offset: f32,
}

/// Scales a position from the 304 by 228 screen to the viewport of a
/// slot: x by the viewport's width over 304, y by its height over 228.
/// The third component of `scaled` is not written.
#[doc(alias = "func_800C5008")]
pub fn scale_to_viewport(
    slots: &mut impl ViewSlots,
    view_index: usize,
    position: &[f32; 2],
    scaled: &mut [f32; 2],
) {
    let viewport = slots.viewport(view_index);
    scaled[0] = position[0] * (viewport.width as f32 / SCREEN_WIDTH);
    scaled[1] = position[1] * (viewport.height as f32 / SCREEN_HEIGHT);
}

/// Gives a slot the field of view `fov` (degrees), corrected for a
/// viewport whose height differs from the full height of the slot (see
/// the module doc).
///
/// No caller outside its TU in the game (decomp `dd255b2`).
///
/// # Panics
///
/// As [`trig::tan_degrees`] and [`trig::atan2_degrees`], when the heights
/// differ.
#[doc(alias = "func_800C5094")]
pub fn apply_fov(slots: &mut impl ViewSlots, view_index: usize, mut fov: f32) {
    let full_height = slots.full_viewport(view_index).height;
    let height = slots.viewport(view_index).height;
    if full_height != height {
        fov = 2.0
            * trig::atan2_degrees(
                height as f32,
                full_height as f32 / trig::tan_degrees(fov * 0.5),
            );
    }
    slots.set_fov(view_index, fov);
}

impl Default for ViewLenses {
    fn default() -> ViewLenses {
        ViewLenses::new()
    }
}

impl ViewLenses {
    /// The block at start-up: zeros.
    pub const fn new() -> ViewLenses {
        ViewLenses {
            fov: [0.0; VIEW_COUNT],
            zoom: [0.0; VIEW_COUNT],
            aspect_offset: 0.0,
            fov_offset: 0.0,
        }
    }

    /// Sets every slot to a field of view of 40 degrees and a zoom of 1,
    /// without applying them.
    #[doc(alias = "func_800C5464")]
    pub fn reset(&mut self) {
        for view_index in 0..VIEW_COUNT {
            self.store(view_index, DEFAULT_FOV, DEFAULT_ZOOM);
        }
    }

    /// Sets the base field of view and the zoom of a slot without
    /// applying them.
    ///
    /// # Panics
    ///
    /// If `view_index` is [`VIEW_COUNT`] or more (see the module doc).
    #[doc(alias = "func_800C54CC")]
    pub fn store(&mut self, view_index: usize, fov: f32, zoom: f32) {
        self.fov[view_index] = fov;
        self.zoom[view_index] = zoom;
    }

    /// The base field of view of a slot.
    ///
    /// # Panics
    ///
    /// If `view_index` is [`VIEW_COUNT`] or more.
    #[doc(alias = "func_800C517C")]
    pub fn fov(&self, view_index: usize) -> f32 {
        self.fov[view_index]
    }

    /// The zoom of a slot.
    ///
    /// # Panics
    ///
    /// If `view_index` is [`VIEW_COUNT`] or more.
    #[doc(alias = "func_800C5190")]
    pub fn zoom(&self, view_index: usize) -> f32 {
        self.zoom[view_index]
    }

    /// Sets the base field of view of a slot and applies it
    /// ([`apply_fov`]). The zoom is not applied: the slot gets the base
    /// field of view until the zoom is set again.
    ///
    /// # Panics
    ///
    /// If `view_index` is [`VIEW_COUNT`] or more, and as [`apply_fov`].
    #[doc(alias = "func_800C5148")]
    pub fn set_fov(&mut self, slots: &mut impl ViewSlots, view_index: usize, fov: f32) {
        self.fov[view_index] = fov;
        apply_fov(slots, view_index, fov);
    }

    /// Sets the zoom of a slot and applies the base field of view,
    /// narrowed by the zoom if it is not 1.
    ///
    /// # Panics
    ///
    /// If `view_index` is [`VIEW_COUNT`] or more, and as
    /// [`trig::tan_degrees`], [`trig::atan2_degrees`] and [`apply_fov`].
    #[doc(alias = "func_800C51A4")]
    pub fn set_zoom(&mut self, slots: &mut impl ViewSlots, view_index: usize, zoom: f32) {
        self.zoom[view_index] = zoom;
        if zoom != 1.0 {
            let fov = self.fov(view_index);
            let half_fov = trig::atan2_degrees(trig::tan_degrees(fov * 0.5), zoom);
            apply_fov(slots, view_index, half_fov + half_fov);
        } else {
            let fov = self.fov(view_index);
            apply_fov(slots, view_index, fov);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Slots {
        viewport: ViewportRect,
        full: ViewportRect,
        fov: Option<f32>,
    }

    impl ViewSlots for Slots {
        fn viewport(&mut self, _: usize) -> ViewportRect {
            self.viewport
        }
        fn full_viewport(&mut self, _: usize) -> ViewportRect {
            self.full
        }
        fn set_fov(&mut self, _: usize, fov: f32) {
            self.fov = Some(fov);
        }
    }

    fn full_screen() -> ViewportRect {
        ViewportRect {
            x: 0,
            y: 0,
            width: 304,
            height: 228,
        }
    }

    #[test]
    fn a_full_viewport_gets_the_field_of_view_unchanged() {
        let mut slots = Slots {
            viewport: full_screen(),
            full: full_screen(),
            fov: None,
        };
        let mut lenses = ViewLenses::new();
        lenses.reset();
        assert_eq!(lenses.fov, [40.0; VIEW_COUNT]);
        assert_eq!(lenses.zoom, [1.0; VIEW_COUNT]);
        lenses.set_fov(&mut slots, 3, 55.0);
        assert_eq!(lenses.fov(3), 55.0);
        assert_eq!(slots.fov, Some(55.0));
        // A zoom of 1 applies the base field of view as it is.
        lenses.set_zoom(&mut slots, 3, 1.0);
        assert_eq!(lenses.zoom(3), 1.0);
        assert_eq!(slots.fov, Some(55.0));
    }

    #[test]
    fn positions_scale_with_the_viewport() {
        let mut slots = Slots {
            viewport: ViewportRect {
                x: 7,
                y: 9,
                width: 152,
                height: 114,
            },
            full: full_screen(),
            fov: None,
        };
        let mut scaled = [0.0; 2];
        scale_to_viewport(&mut slots, 0, &[100.0, 50.0], &mut scaled);
        assert_eq!(scaled, [50.0, 25.0]);
    }

    #[test]
    #[should_panic]
    fn there_is_no_sixth_slot() {
        let mut lenses = ViewLenses::new();
        lenses.store(5, 40.0, 1.0);
    }
}
