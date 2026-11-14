//! The lenses of the views: the field of view and the zoom of each of the
//! five view slots, and how they reach the view.
//!
//! Ported from `core2/1E9E480.c` (decomp `dd255b2`): the 12 functions the
//! mapping gives to the camera (the update of a frame joined the other 11 in
//! the wave 3 tail); the letterbox bars of the same TU are
//! `bt_render::effects::letterbox`.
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
//! The TU also projects a point of the world to the screen of a slot and
//! back, with the slot's view and viewport, and collects what the camera
//! shakes of a frame add to the field of view and the aspect ratio.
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
//! | `func_800C4B90` | [`ViewLenses::add_shake`] |
//! | `func_800C4C34` | [`project_to_screen`] |
//! | `func_800C4E58` | [`unproject_from_screen`] |
//! | `func_800C5008` | [`scale_to_viewport`] |
//! | `func_800C5094` | [`apply_fov`] |
//! | `func_800C5148` | [`ViewLenses::set_fov`] |
//! | `func_800C517C` | [`ViewLenses::fov`](method@ViewLenses::fov) |
//! | `func_800C5190` | [`ViewLenses::zoom`](method@ViewLenses::zoom) |
//! | `func_800C51A4` | [`ViewLenses::set_zoom`] |
//! | `func_800C5464` | [`ViewLenses::reset`] |
//! | `func_800C54CC` | [`ViewLenses::store`] |
//! | `func_800C54F0` | [`ViewLenses::update`] |
//!
//! | Original global | Rust |
//! |---|---|
//! | `D_8012A9A0.fov` (+0x50, five floats) | [`ViewLenses::fov`](field@ViewLenses::fov) |
//! | `D_8012A9A0.zoom` (+0x64, also `D_8012AA04`) | [`ViewLenses::zoom`](field@ViewLenses::zoom) |
//! | `D_8012A9A0.aspect_offset` (+0x78) | [`ViewLenses::aspect_offset`] |
//! | `D_8012A9A0.fov_offset` (+0x7C) | [`ViewLenses::fov_offset`] |
//! | `D_8012A9A0.bars` (+0x00) | the letterbox bars, [`Letterbox`] (`bt_render::effects::letterbox`) |
//!
//! # The update of a frame
//!
//! `func_800C54F0` advances the letterbox bar of its slot in place (an
//! opening bar by its step, and when it reaches its full height the
//! viewport is made lower, [`set_bar_height`]; a closing bar by its step,
//! off once it is below 0) and then, for a slot that has a viewport and a
//! view, gives the view the viewport's aspect ratio
//! ([`WidescreenSetting::apply_viewport_aspect`], `func_80015CE8`), the
//! slot's zoom as its scale, and the field of view and the aspect ratio of
//! the slot with the two shake offsets added; it rebuilds the view and
//! clears the offsets in any case. It is the reader of the two shake
//! offsets. What it asks of the frame driver goes through
//! [`ViewUpdateSlots`], which adds to [`LetterboxSlots`] the handles of the
//! viewport and the view (each may be missing) and the view behind a handle.
//!
//! # Equivalence decisions
//!
//! - **The view and the viewport of a slot** are pointers in the original
//!   (`func_800A8984`, `func_800A89A0`), NULL for a slot without one. The
//!   port gets a borrow of the view and the size of the viewport, each as
//!   an `Option` ([`ViewSlots::view`], [`ViewSlots::viewport_size`]).
//!   `func_800C4B90` tests both pointers; the two projections do not, and
//!   a slot without a view stops the console at address 0, where the port
//!   panics. The projections read the view before and after they ask for
//!   the viewport; the port reads what it needs first, since nothing in
//!   between writes the view.
//! - **Arguments the C leaves out** (matching artefacts): `func_800C4B90`
//!   calls `func_800A8984` without an argument; the register still holds
//!   the view index, which the port passes.
//! - **Aliasing.** `func_800C4E58` writes the depth into the result and
//!   reads it back for the other two components, so a caller that passed
//!   one vector as both the screen position and the result would get
//!   another x and y. Its one caller (`func_800E40DC`) passes two, and the
//!   port's two borrows cannot alias. The in-place transformations
//!   (`func_800F23D0` with one vector as source and result) are copies, as
//!   in `bt_core::math::matrix`.
//! - **The view index** is not checked by the original (an index of 5 or
//!   more reads and writes the neighbouring fields of the block). The
//!   port's arrays have five elements and a larger index panics. The
//!   callers pass the index of a slot.
//! - **The update's call of `func_800A89A0`** has no argument in the C; the
//!   register still holds the view index, which the port passes (the same
//!   K&R artefact as `func_800C4B90`'s). It asks for the viewport before the
//!   view, `func_800C4B90` the other way round; the port keeps each order.
//! - **The zoom as the view's scale** is passed to `func_800CA6F0` as the
//!   `s32` of the array's declaration (the callee takes a float; the call
//!   has no prototype, so the word travels in an integer register and arrives
//!   as the float). The port passes the float.
//! - **A bar that completes while the slot has no viewport or no view**
//!   hands the missing handle on to callees that read through it; the
//!   port's [`LetterboxSlots`] has no missing handle and panics there
//!   (\[A\]: assumed, not shown: that no slot opens bars without a
//!   viewport or a view).
//! - **Types of the C** (matching artefacts): `func_800C5094` declares the
//!   x, y and width it does not use as floats and passes their addresses
//!   to a callee that stores integers; the zoom array is declared `s32`
//!   in the block and `float` as `D_8012AA04`. The zoom is a float.

use bt_core::math::vec3::Vec3;
use bt_core::math::{matrix, scalar, trig, vec3};

use bt_core::math::matrix_stack::MatrixStack;

use super::aspect::WidescreenSetting;
use super::view::View;
use crate::effects::letterbox::{BarState, Letterbox, LetterboxSlots, set_bar_height};
use crate::gfx::frame::ScreenRect;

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

/// The field of view by which a shake of the field of view is scaled, in
/// degrees (a literal of the C, the value of [`DEFAULT_FOV`]).
const SHAKE_REFERENCE_FOV: f32 = 40.0;
/// The aspect ratio by which a shake of the aspect ratio is scaled: 4 by
/// 3 as a float (a literal of the C, `1.3333334f`).
const SHAKE_REFERENCE_ASPECT: f32 = 1.333_333_4;

/// How far in front of the camera a point must be to be projected, and
/// the smallest focal length that is unprojected (a literal of the C,
/// `1e-05f`, in both places).
const PROJECTION_EPSILON: f32 = 1e-05;

/// The size of the viewport of a view slot, in pixels, as the slot's
/// viewport handle holds it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ViewportSize {
    /// The width.
    pub width: i16,
    /// The height.
    pub height: i16,
}

/// Where [`project_to_screen`] found a point of the world.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct ScreenProjection {
    /// The position on the screen: zeros behind the camera, inside the
    /// viewport (without its origin) when outside it, on the screen (with
    /// the viewport's origin) otherwise. The original's `screen`.
    pub position: [f32; 2],
    /// The point is in front of the camera and inside the viewport: the
    /// original's return value.
    pub on_screen: bool,
    /// The point is in front of the camera (the original's `*in_front`).
    pub in_front: bool,
}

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

impl From<ScreenRect> for ViewportRect {
    /// The rectangle with its `s16` values widened.
    fn from(rect: ScreenRect) -> ViewportRect {
        ViewportRect {
            x: i32::from(rect.x),
            y: i32::from(rect.y),
            width: i32::from(rect.width),
            height: i32::from(rect.height),
        }
    }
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
    /// The field of view of a slot, in degrees (`func_800A8AD4`).
    fn fov(&mut self, view_index: usize) -> f32;
    /// The slot that is drawn or updated now (`func_800A89F8`).
    fn current(&mut self) -> usize;
    /// The view bound to a slot, `None` for a slot without one
    /// (`func_800A8984`).
    fn view(&mut self, view_index: usize) -> Option<&View>;
    /// The size of the viewport of a slot, `None` for a slot without a
    /// viewport (`func_800A89A0`, whose handle the original reads the
    /// size from).
    fn viewport_size(&mut self, view_index: usize) -> Option<ViewportSize>;
}

/// What the update of a frame asks of the frame driver, on top of the
/// questions of [`ViewSlots`] and [`LetterboxSlots`]: the handles of a
/// slot's viewport and view, for a slot that may have neither, and the view
/// behind a handle, which the update changes.
pub trait ViewUpdateSlots: LetterboxSlots {
    /// The viewport handle of a slot, `None` for a slot without one. The
    /// original's `func_800A89A0`.
    fn find_viewport(&mut self, view_index: usize) -> Option<Self::Viewport>;
    /// The view bound to a slot, `None` for a slot without one. The
    /// original's `func_800A8984`.
    fn find_view(&mut self, view_index: usize) -> Option<Self::View>;
    /// The size the viewport behind a handle holds (the two halfwords the
    /// viewport's aspect ratio is made of). Not a call of another function.
    fn viewport_size_of(&mut self, viewport: Self::Viewport) -> ViewportSize;
    /// The view behind a handle. Not a call of another function: the
    /// original holds the pointer.
    fn view_mut(&mut self, view: Self::View) -> &mut View;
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
    /// ratio and field of view ([`ViewLenses::add_shake`]). The deferred
    /// update of a frame reads and clears it.
    pub aspect_offset: f32,
    /// What the camera shakes of this frame add to the field of view
    /// ([`ViewLenses::add_shake`]). The deferred update of a frame reads
    /// and clears it.
    pub fov_offset: f32,
}

/// Scales a position from the 304 by 228 screen to the viewport of a
/// slot: x by the viewport's width over 304, y by its height over 228.
#[doc(alias = "func_800C5008")]
pub fn scale_to_viewport(
    slots: &mut impl ViewSlots,
    view_index: usize,
    position: &[f32; 2],
) -> [f32; 2] {
    let viewport = slots.viewport(view_index);
    [
        position[0] * (viewport.width as f32 / SCREEN_WIDTH),
        position[1] * (viewport.height as f32 / SCREEN_HEIGHT),
    ]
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

/// Projects a point of the world to the screen of a slot.
///
/// The point is taken relative to the camera of the slot's view and
/// rotated into camera space. If it is not in front of the camera (its
/// depth is not below `-1e-05`), the position is zeros. Otherwise it is
/// the position inside the slot's viewport; if that lies inside the
/// viewport (its edges included), the viewport's origin is added and the
/// point is on the screen.
///
/// # Panics
///
/// If the slot has no view (the console stops at address 0, see the module
/// doc).
#[doc(alias = "func_800C4C34")]
pub fn project_to_screen(
    slots: &mut impl ViewSlots,
    view_index: usize,
    world: &Vec3,
) -> ScreenProjection {
    let view = slots.view(view_index).expect("the slot has no view");
    let camera_position = view.position();
    let mut offset = Vec3::default();
    vec3::subtract(&mut offset, world, &camera_position);
    let mut relative = Vec3::default();
    matrix::transform_point_row_vector(&mut relative, view.world_to_camera(), &offset);
    let (cot_half_fov, view_aspect) = (view.cot_half_fov(), view.aspect());
    let in_front = relative.z < -PROJECTION_EPSILON;
    if !in_front {
        return ScreenProjection {
            position: [0.0; 2],
            on_screen: false,
            in_front,
        };
    }
    let viewport = slots.viewport(view_index);
    let (width, height) = (viewport.width as f32, viewport.height as f32);
    let focal = cot_half_fov * height * 0.5;
    let inverse_depth = 1.0 / relative.z;
    let aspect = width / height / view_aspect;
    let mut position = [
        width * 0.5 - relative.x * focal * inverse_depth * aspect,
        relative.y * focal * inverse_depth + height * 0.5,
    ];
    if position[0] < 0.0 || width < position[0] || position[1] < 0.0 || height < position[1] {
        return ScreenProjection {
            position,
            on_screen: false,
            in_front,
        };
    }
    position[0] += viewport.x as f32;
    position[1] += viewport.y as f32;
    ScreenProjection {
        position,
        on_screen: true,
        in_front,
    }
}

/// The point of the world that lies at a position of the screen of a
/// slot: `screen` holds the position inside the slot's viewport and, as
/// its third component, the distance behind the near plane. A view whose
/// focal length (the cotangent of half the field of view times half the
/// viewport's height) is below `1e-05` gives the origin.
///
/// # Panics
///
/// If the slot has no view (the console stops at address 0, see the module
/// doc).
#[doc(alias = "func_800C4E58")]
pub fn unproject_from_screen(slots: &mut impl ViewSlots, view_index: usize, screen: &Vec3) -> Vec3 {
    let view = slots.view(view_index).expect("the slot has no view");
    let (cot_half_fov, view_aspect, near) = (view.cot_half_fov(), view.aspect(), view.near());
    let (camera_to_world, camera_position) = (*view.camera_to_world(), view.position());
    let viewport = slots.viewport(view_index);
    let (width, height) = (viewport.width as f32, viewport.height as f32);
    let focal = cot_half_fov * height * 0.5;
    if scalar::zero_if_small(focal, PROJECTION_EPSILON) == 0.0 {
        return Vec3::ZERO;
    }
    let inverse_focal = 1.0 / focal;
    let aspect = width / height / view_aspect;
    let depth = -near - screen.z;
    let in_camera = Vec3 {
        x: -(screen.x - width * 0.5) * depth * inverse_focal / aspect,
        y: (screen.y - height * 0.5) * depth * inverse_focal,
        z: depth,
    };
    let mut world = Vec3::ZERO;
    matrix::transform_point_row_vector(&mut world, &camera_to_world, &in_camera);
    vec3::add_assign(&mut world, &camera_position);
    world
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

    /// Adds a camera shake to the offsets of this frame: `fov_delta` times
    /// the slot's field of view over 40 degrees to the field of view, and
    /// `aspect_delta` times the aspect ratio of the slot's viewport
    /// ([`WidescreenSetting::viewport_aspect`]) over 4/3 to the product
    /// of aspect ratio and field of view. A slot without a view or
    /// without a viewport adds nothing.
    #[doc(alias = "func_800C4B90")]
    pub fn add_shake(
        &mut self,
        slots: &mut impl ViewSlots,
        widescreen: &WidescreenSetting,
        view_index: usize,
        fov_delta: f32,
        aspect_delta: f32,
    ) {
        let has_view = slots.view(view_index).is_some();
        let viewport = slots.viewport_size(view_index);
        let (Some(viewport), true) = (viewport, has_view) else {
            return;
        };
        let fov = slots.fov(view_index);
        let aspect_shift =
            aspect_delta * widescreen.viewport_aspect(viewport.width, viewport.height);
        self.fov_offset += (fov_delta * fov) / SHAKE_REFERENCE_FOV;
        self.aspect_offset += aspect_shift / SHAKE_REFERENCE_ASPECT;
    }

    /// The update of a frame for one slot (`func_800C54F0`): advances the
    /// slot's letterbox bar, and, for a slot that has a viewport and a view,
    /// gives the view the viewport's aspect ratio, the slot's zoom as its
    /// scale, and the slot's field of view and aspect ratio with the shake
    /// offsets of the frame added; the offsets are cleared in any case.
    ///
    /// An opening bar grows by its step; when it reaches its full height it
    /// stops there and the viewport is made lower ([`set_bar_height`]). A
    /// closing bar shrinks by its step and is off once it is below 0.
    ///
    /// The field of view the view gets is the slot's field of view as the
    /// frame driver holds it ([`ViewSlots::fov`]: the base field of view
    /// corrected for the zoom and the viewport), plus the offset; the aspect
    /// ratio is the product of the view's aspect ratio and that field of
    /// view, plus its offset, over the final field of view.
    ///
    /// # Panics
    ///
    /// If `view_index` is [`VIEW_COUNT`] or more, and as [`set_bar_height`],
    /// [`View::set_fov`], [`View::set_aspect`] and [`View::rebuild`].
    #[doc(alias = "func_800C54F0")]
    pub fn update<S: ViewUpdateSlots>(
        &mut self,
        letterbox: &mut Letterbox,
        slots: &mut S,
        widescreen: &WidescreenSetting,
        stack: &mut MatrixStack,
        view_index: usize,
    ) {
        let viewport = slots.find_viewport(view_index);
        let view = slots.find_view(view_index);
        let bar = &mut letterbox.bars[view_index];
        match bar.state {
            BarState::Opening => {
                bar.height = bar.height.wrapping_add(bar.step);
                if bar.height >= bar.target {
                    bar.height = bar.target;
                    bar.state = BarState::Open;
                    set_bar_height(slots, self, view_index, bar.height);
                }
            }
            BarState::Closing => {
                bar.height = bar.height.wrapping_sub(bar.step);
                if bar.height < 0 {
                    bar.height = 0;
                    bar.state = BarState::Off;
                }
            }
            BarState::Off | BarState::Open => {}
        }
        if let (Some(viewport), Some(view)) = (viewport, view) {
            let size = slots.viewport_size_of(viewport);
            widescreen.apply_viewport_aspect(slots.view_mut(view), size.width, size.height);
            slots.view_mut(view).set_scale(self.zoom[view_index]);
            let fov = slots.fov(view_index);
            let aspect = slots.view_mut(view).aspect();
            let final_fov = fov + self.fov_offset;
            let aspect_fov = aspect * fov + self.aspect_offset;
            let view = slots.view_mut(view);
            view.set_fov(final_fov);
            view.set_aspect(aspect_fov / final_fov);
            view.rebuild(stack);
        }
        self.fov_offset = 0.0;
        self.aspect_offset = 0.0;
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
        let fov = self.fov(view_index);
        if zoom != 1.0 {
            let half_fov = trig::atan2_degrees(trig::tan_degrees(fov * 0.5), zoom);
            apply_fov(slots, view_index, half_fov + half_fov);
        } else {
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
        view: Option<View>,
        size: Option<ViewportSize>,
    }

    impl Slots {
        fn new(viewport: ViewportRect) -> Slots {
            Slots {
                viewport,
                full: full_screen(),
                fov: None,
                view: None,
                size: None,
            }
        }
    }

    /// A view at `position` that looks along -z, with a field of view of
    /// 90 degrees and an aspect ratio of 4 by 3.
    fn view_at(position: Vec3) -> View {
        let mut view = View::zeroed();
        view.position = position;
        for i in 0..3 {
            view.camera_to_world.rows[i][i] = 1.0;
            view.world_to_camera.rows[i][i] = 1.0;
        }
        view.cot_half_fov = 1.0;
        view.aspect = 304.0 / 228.0;
        view.near = 1.0;
        view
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
        fn fov(&mut self, _: usize) -> f32 {
            self.fov.unwrap()
        }
        fn current(&mut self) -> usize {
            0
        }
        fn view(&mut self, _: usize) -> Option<&View> {
            self.view.as_ref()
        }
        fn viewport_size(&mut self, _: usize) -> Option<ViewportSize> {
            self.size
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
        let mut slots = Slots::new(full_screen());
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
        let mut slots = Slots::new(ViewportRect {
            x: 7,
            y: 9,
            width: 152,
            height: 114,
        });
        let scaled = scale_to_viewport(&mut slots, 0, &[100.0, 50.0]);
        assert_eq!(scaled, [50.0, 25.0]);
    }

    #[test]
    fn a_point_ahead_lands_in_the_middle_of_the_viewport() {
        let mut slots = Slots::new(ViewportRect {
            x: 10,
            y: 20,
            width: 304,
            height: 228,
        });
        slots.view = Some(view_at(Vec3 {
            x: 5.0,
            y: 6.0,
            z: 7.0,
        }));
        let ahead = Vec3 {
            x: 5.0,
            y: 6.0,
            z: -93.0,
        };
        let found = project_to_screen(&mut slots, 0, &ahead);
        assert!(found.on_screen && found.in_front);
        assert_eq!(found.position, [162.0, 134.0]);

        // And back: 99 behind the near plane at the middle of the viewport.
        let middle = Vec3 {
            x: 152.0,
            y: 114.0,
            z: 99.0,
        };
        assert_eq!(unproject_from_screen(&mut slots, 0, &middle), ahead);

        // Behind the camera: zeros, and not in front.
        let behind = Vec3 {
            x: 5.0,
            y: 6.0,
            z: 8.0,
        };
        let found = project_to_screen(&mut slots, 0, &behind);
        assert_eq!(found, ScreenProjection::default());

        // Far to the side: in front, outside the viewport, no origin added.
        let aside = Vec3 {
            x: 505.0,
            y: 6.0,
            z: -93.0,
        };
        let found = project_to_screen(&mut slots, 0, &aside);
        assert!(found.in_front && !found.on_screen);
        assert_eq!(found.position[1], 114.0);
    }

    #[test]
    fn a_flat_lens_unprojects_to_the_origin() {
        let mut slots = Slots::new(full_screen());
        let mut view = view_at(Vec3::default());
        view.cot_half_fov = 0.0;
        slots.view = Some(view);
        assert_eq!(
            unproject_from_screen(&mut slots, 0, &Vec3::default()),
            Vec3::default()
        );
    }

    #[test]
    fn a_shake_needs_a_view_and_a_viewport() {
        let mut slots = Slots::new(full_screen());
        slots.fov = Some(80.0);
        let widescreen = WidescreenSetting::new();
        let mut lenses = ViewLenses::new();
        lenses.add_shake(&mut slots, &widescreen, 0, 1.0, 1.0);
        slots.view = Some(view_at(Vec3::default()));
        lenses.add_shake(&mut slots, &widescreen, 0, 1.0, 1.0);
        assert_eq!((lenses.fov_offset, lenses.aspect_offset), (0.0, 0.0));
        slots.size = Some(ViewportSize {
            width: 304,
            height: 228,
        });
        lenses.add_shake(&mut slots, &widescreen, 0, 1.0, 3.0);
        lenses.add_shake(&mut slots, &widescreen, 0, 0.5, 0.0);
        assert_eq!(lenses.fov_offset, 3.0);
        assert_eq!(lenses.aspect_offset, 3.0 * (304.0f32 / 228.0) / 1.333_333_4);
    }

    #[test]
    #[should_panic]
    fn there_is_no_sixth_slot() {
        let mut lenses = ViewLenses::new();
        lenses.store(5, 40.0, 1.0);
    }
}
