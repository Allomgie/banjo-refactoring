//! The current view of the renderer: which view is drawn with, the frustum
//! tests that also look into a mirror, and the commands that load the
//! view's matrices.
//!
//! Ported from `core2/1EBCFC0.c` (decomp `dd255b2`): 48 of the 51
//! functions the mapping gives to the camera. Three are deferred (below);
//! the two box helpers at the start of that TU are
//! `bt_core::math::spatial`.
//!
//! # What the original does
//!
//! The TU keeps a pointer to the *current view* (`D_8012D500`, a view of
//! [`view`](super::view)) that the frame driver sets before it draws a
//! view slot. Most of its functions pass that pointer on to a function of
//! the view. On top of that it has:
//!
//! - **a saved view** (`D_8012D504`): a copy of the current view, made
//!   and put back by the few places that draw with a camera of their own
//!   in between (the credits, the transition, some minigames);
//! - **frustum tests that know the mirror**: a box, sphere or point that
//!   is outside the frustum is tested again at its mirror image while a
//!   mirror is active (`core2/1E95F80.c`), since it may be seen in the
//!   mirror;
//! - **the projection**: the commands that load an orthographic
//!   projection, or the perspective view-projection of the current view,
//!   and an identity model matrix. The view matrix goes to the RSP's
//!   projection stack (the comments of the C explain it: lighting then
//!   works in world space). The matrices are written to the frame's pool
//!   of fixed-point matrices;
//! - **the projection override**: while the mirror draws, the projection
//!   is not reloaded from the remembered matrix but through a list in
//!   RSP segment 8.
//!
//! # Shape of the port
//!
//! The globals are the fields of [`ViewContext`]. A view lives where its
//! owner keeps it (the frame driver's slots), so the context holds the
//! owner's [`ViewHandle`] for the current view and not the view: the
//! caller resolves the handle and passes the view to the functions that
//! work on it. The functions of the original that only pass the pointer on
//! are therefore the methods of [`View`] themselves (their names are doc
//! aliases there; the table in [`view`](super::view) lists them).
//!
//! | Original | Rust |
//! |---|---|
//! | `func_800E3AA4` | [`yaw_relative_to`] |
//! | `func_800E3D0C` | [`box_is_visible`] |
//! | `func_800E3DC0` | [`short_box_is_visible`] |
//! | `func_800E3E8C` | [`sphere_is_visible`] |
//! | `func_800E3EFC` | [`point_is_visible`] |
//! | `func_800E3F8C` | [`point_is_below_top_plane`] |
//! | `func_800E40DC` | [`unproject_from_current_screen`] |
//! | `func_800E4140` | [`is_on_current_screen`] |
//! | `func_800E4190` | [`project_to_current_screen`] |
//! | `func_800E41CC` | [`ViewContext::save`] |
//! | `func_800E4208` | [`ViewContext::restore`] |
//! | `func_800E4278`, `func_800E4290` | [`ViewContext::clear`] |
//! | `func_800E42A8` | [`ViewContext::current`](method@ViewContext::current) |
//! | `func_800E42B4` | [`ViewContext::set_current`] |
//! | `func_800E42E4` | [`ViewContext::set_projection_override`] |
//! | `func_800E42F0` | [`ViewContext::load_orthographic`] |
//! | `func_800E443C` | [`compose_view_projection`] |
//! | `func_800E44FC` | [`ViewContext::load_perspective`] |
//! | `func_800E4628` | [`ViewContext::forget_matrices`] |
//! | `func_800E4640` | [`ViewContext::reload_projection`] |
//! | `func_800E46A4` | [`ViewContext::transform_by_clip_matrix`] |
//! | `func_800E46D4` | [`ViewContext::perspective_normalisation`](method@ViewContext::perspective_normalisation) |
//! | `func_800E46E0` | [`set_projection_segment`] |
//! | the 27 functions that pass the current view on | methods of [`View`], and [`move_towards`](super::view::move_towards) |
//!
//! | Original global | Rust |
//! |---|---|
//! | `D_8012D500` | [`ViewContext::current`](field@ViewContext::current) |
//! | `D_8012D504` | [`ViewContext::saved`] |
//! | `D_8012D508` | [`ViewContext::projection_override`] |
//! | `D_8012D510` | [`ViewContext::clip_matrix`] |
//! | `D_8012D550` | [`ViewContext::perspective_normalisation`](field@ViewContext::perspective_normalisation) |
//! | `D_8012D554` | [`ViewContext::orthographic_matrix`] |
//! | `D_8012D558` | [`ViewContext::view_projection_matrix`] |
//!
//! What the functions ask of code that is not ported yet goes through two
//! traits, called in the original's order and only where the original
//! calls: [`Mirror`] (`core2/1E95F80.c`) and [`MatrixPool`] (the frame's
//! matrix pool with the conversion to fixed point: `mlMtxApply` and
//! `func_80018BC4` of `core1/mlmtx.c`, which belong to `bt_render::gfx`,
//! and libultra's `guOrtho` and `guMtxIdent`).
//!
//! Three functions project for the slot the frame driver works on now
//! (`func_800A89F8`), with the projections of the lens unit
//! ([`lens::project_to_screen`], [`lens::unproject_from_screen`]); they
//! ask the frame driver through [`ViewSlots`]. The view they project with
//! is the slot's, which need not be the current view of this unit.
//!
//! # Equivalence decisions
//!
//! - **No current view.** With `D_8012D500` NULL the original's
//!   forwarding functions read or write through a NULL pointer and the
//!   console stops. The port's functions take the view, so there is no
//!   such call.
//! - **The saved view.** `func_800E41CC` allocates a view, which sets its
//!   defaults and rebuilds it (and so resets the matrix stack), and then
//!   copies the current view over it; [`ViewContext::save`] does the
//!   same, and keeps the copy in a `Box`. A second save without a restore
//!   loses the first copy; the original leaks its block, the port drops
//!   it. `func_800E4208` with no saved view copies from a NULL pointer,
//!   where the console stops; [`ViewContext::restore`] panics.
//!   [`ViewContext::clear`] drops a saved view where the original only
//!   forgets the pointer.
//! - **Matrices are places in the pool.** The original keeps the address
//!   of a matrix it wrote; the port keeps its [`MatrixSlot`], and a
//!   command points to it as a place in the frame's matrix pool.
//!   `func_800E4640` with no remembered matrix writes the physical form
//!   of a NULL pointer into the command; [`ViewContext::reload_projection`]
//!   panics instead (DEVIATIONS §1).
//! - **The override flag** is a `bool`; the original stores the word and
//!   tests it for zero, and its two callers pass 0 and 1.
//! - **Physical addresses.** `OS_K0_TO_PHYSICAL` and `osVirtualToPhysical`
//!   disappear: a command holds an [`Address`].
//! - **Return values.** The forwarding functions are declared `s32` or
//!   `void` whatever their callee returns; the port's methods return the
//!   callee's value where a caller reads it.

use bt_core::math::float::truncate_to_i32;
use bt_core::math::matrix::{self, Mat4};
use bt_core::math::matrix_stack::MatrixStack;
use bt_core::math::vec3::{self, ShortVec3, Vec3};

use super::aspect::WidescreenSetting;
use super::lens::{self, ScreenProjection, ViewSlots};
use super::view::View;
use crate::gfx::display_list::{
    Address, Command, DisplayList, FrameBuffer, MatrixOperation, MatrixTarget, Segment,
    SegmentAddress,
};

/// The RSP segment that holds the list which loads the projection while
/// the override is on. (Sprites use the same segment number for their
/// own data at other times.)
const PROJECTION_SEGMENT: u8 = 8;

/// A full turn in degrees.
const TURN: f32 = 360.0;

/// Half the width of the orthographic projection: the 304 pixels of the
/// screen, doubled.
const ORTHO_HALF_WIDTH: f32 = 608.0;
/// Half the height of the orthographic projection: the 228 pixels of the
/// screen, doubled.
const ORTHO_HALF_HEIGHT: f32 = 456.0;
/// Half the width for the widescreen picture: 608 times (16/9)/(4/3),
/// truncated to a whole number.
const ORTHO_HALF_WIDTH_WIDESCREEN: f32 = 810.0;
/// The near plane of the orthographic projection.
const ORTHO_NEAR: f32 = -50.0;
/// The far plane of the orthographic projection.
const ORTHO_FAR: f32 = 50.0;
/// The scale of the orthographic projection.
const ORTHO_SCALE: f32 = 1.0;

/// The owner's name for a view: the frame driver hands it out and resolves
/// it. The original keeps the view's address; the port passes this handle
/// on without looking at it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ViewHandle(pub u32);

/// The place of a matrix in the frame's pool of fixed-point matrices: its
/// offset from the pool's start in bytes (64 per matrix).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct MatrixSlot(pub u32);

impl MatrixSlot {
    /// The address a command uses for this matrix.
    pub const fn address(self) -> Address {
        Address::Frame {
            buffer: FrameBuffer::Matrices,
            offset: self.0,
        }
    }
}

/// The mirror of the map (`core2/1E95F80.c`, not ported yet).
pub trait Mirror {
    /// Whether a mirror is active (`func_800BCC58`).
    fn is_active(&mut self) -> bool;
    /// The mirror image of a point (`func_800BCC28`).
    fn reflect(&mut self, point: &Vec3) -> Vec3;
}

/// The frame's pool of fixed-point matrices and what fills it. Each
/// method that writes a matrix takes the next place of the pool and
/// returns it.
pub trait MatrixPool {
    /// Writes an orthographic projection (libultra's `guOrtho`).
    #[allow(clippy::too_many_arguments)]
    fn write_orthographic(
        &mut self,
        left: f32,
        right: f32,
        bottom: f32,
        top: f32,
        near: f32,
        far: f32,
        scale: f32,
    ) -> MatrixSlot;
    /// Writes the identity (libultra's `guMtxIdent`).
    fn write_identity(&mut self) -> MatrixSlot;
    /// Writes the top of the matrix stack, converted to fixed point
    /// (`mlMtxApply`).
    fn write_stack_top(&mut self, stack: &MatrixStack) -> MatrixSlot;
    /// Whether the translation of the stack's top is outside the range of
    /// a fixed-point matrix (`func_80018BC4`).
    fn stack_top_exceeds_fixed_point(&mut self, stack: &MatrixStack) -> bool;
}

/// The current view and what is remembered of its projection.
#[derive(Debug, Clone, PartialEq)]
pub struct ViewContext {
    /// The view that is drawn with, if one is set.
    #[doc(alias = "D_8012D500")]
    pub current: Option<ViewHandle>,
    /// The copy of the current view that [`ViewContext::save`] made.
    #[doc(alias = "D_8012D504")]
    pub saved: Option<Box<View>>,
    /// Whether the projection is reloaded through the list in segment 8
    /// instead of the remembered matrix.
    #[doc(alias = "D_8012D508")]
    pub projection_override: bool,
    /// A matrix that [`ViewContext::transform_by_clip_matrix`] reads. No
    /// decompiled code writes it: it is zero.
    #[doc(alias = "D_8012D510")]
    pub clip_matrix: Mat4,
    /// A perspective normalisation that
    /// [`ViewContext::perspective_normalisation`](method@ViewContext::perspective_normalisation)
    /// returns. No decompiled code writes it: it is zero.
    #[doc(alias = "D_8012D550")]
    pub perspective_normalisation: u16,
    /// The orthographic projection last written. Nothing reads it.
    #[doc(alias = "D_8012D554")]
    pub orthographic_matrix: Option<MatrixSlot>,
    /// The view-projection matrix last written, for
    /// [`ViewContext::reload_projection`].
    #[doc(alias = "D_8012D558")]
    pub view_projection_matrix: Option<MatrixSlot>,
}

/// The depth, behind the near plane, at which
/// [`unproject_from_current_screen`] places its point (a literal of the
/// C).
const UNPROJECT_DEPTH: f32 = 200.0;

/// The point of the world 200 units behind the near plane at the position
/// (`x`, `y`) of the current slot's screen
/// ([`lens::unproject_from_screen`]). `rotation` gets the rotation of the
/// current view `view` before anything else: it stays an out-parameter
/// because the original stores it before the projection, which stops the
/// console for a slot without a view. The original returns the constant
/// 1, which the port leaves out.
///
/// # Panics
///
/// As [`lens::unproject_from_screen`], after `rotation` is written.
#[doc(alias = "func_800E40DC")]
pub fn unproject_from_current_screen(
    view: &View,
    slots: &mut impl ViewSlots,
    x: f32,
    y: f32,
    rotation: &mut Vec3,
) -> Vec3 {
    *rotation = view.rotation();
    let screen = Vec3::new(x, y, UNPROJECT_DEPTH);
    let view_index = slots.current();
    lens::unproject_from_screen(slots, view_index, &screen)
}

/// Projects a point of the world to the screen of the current slot
/// ([`lens::project_to_screen`]): whether it is on the screen, and the
/// position ([`ScreenProjection::position`]).
///
/// # Panics
///
/// As [`lens::project_to_screen`].
#[doc(alias = "func_800E4140")]
pub fn is_on_current_screen(slots: &mut impl ViewSlots, world: &Vec3) -> (bool, [f32; 2]) {
    let found = project_to_current_screen(slots, world);
    (found.on_screen && found.in_front, found.position)
}

/// Projects a point of the world to the screen of the current slot
/// ([`lens::project_to_screen`]). The original returns nothing and writes
/// only the flag "in front of the camera"; the port returns the whole
/// result.
///
/// # Panics
///
/// As [`lens::project_to_screen`].
#[doc(alias = "func_800E4190")]
pub fn project_to_current_screen(slots: &mut impl ViewSlots, world: &Vec3) -> ScreenProjection {
    let view_index = slots.current();
    lens::project_to_screen(slots, view_index, world)
}

/// The current view's yaw minus `angle`, truncated to whole degrees and
/// wrapped into `[0, 360)`.
///
/// # Panics
///
/// If the difference is outside the `i32` range (the console stops in the
/// conversion).
#[doc(alias = "func_800E3AA4")]
pub fn yaw_relative_to(view: &View, angle: f32) -> i32 {
    let mut difference = truncate_to_i32(view.yaw() - angle) as f32;
    while difference < 0.0 {
        difference += TURN;
    }
    while difference >= TURN {
        difference -= TURN;
    }
    // In [0, 360) here.
    truncate_to_i32(difference)
}

/// Whether the box from `min` to `max` may be visible, directly
/// ([`View::box_is_visible`]) or, while a mirror is active, as its mirror
/// image: the two corners are mirrored and put in order component by
/// component.
#[doc(alias = "func_800E3D0C")]
pub fn box_is_visible(view: &View, mirror: &mut impl Mirror, min: &Vec3, max: &Vec3) -> bool {
    let direct = view.box_is_visible(min, max);
    or_in_mirror(mirror, direct, |mirror| {
        let mut mirror_min = mirror.reflect(min);
        let mut mirror_max = mirror.reflect(max);
        order_corners(&mut mirror_min, &mut mirror_max);
        view.box_is_visible(&mirror_min, &mirror_max)
    })
}

/// As [`box_is_visible`], for a box with integer corners
/// ([`View::short_box_is_visible`]); the mirror image is tested as a float
/// box.
#[doc(alias = "func_800E3DC0")]
pub fn short_box_is_visible(
    view: &View,
    mirror: &mut impl Mirror,
    min: &ShortVec3,
    max: &ShortVec3,
) -> bool {
    let direct = view.short_box_is_visible(min, max);
    or_in_mirror(mirror, direct, |mirror| {
        let mut min_vec = Vec3::ZERO;
        let mut max_vec = Vec3::ZERO;
        vec3::short_to_float(&mut min_vec, min);
        vec3::short_to_float(&mut max_vec, max);
        min_vec = mirror.reflect(&min_vec);
        max_vec = mirror.reflect(&max_vec);
        order_corners(&mut min_vec, &mut max_vec);
        view.box_is_visible(&min_vec, &max_vec)
    })
}

/// The frame of the mirror-aware tests: the direct result, or, when it is
/// false and a mirror is active, the test of the mirror image. The mirror
/// is asked whether it is active even when the direct test passed, as in
/// the original.
fn or_in_mirror<M: Mirror>(
    mirror: &mut M,
    direct: bool,
    mirrored: impl FnOnce(&mut M) -> bool,
) -> bool {
    if mirror.is_active() && !direct {
        mirrored(mirror)
    } else {
        direct
    }
}

/// Swaps the components in which `max` is below `min`.
fn order_corners(min: &mut Vec3, max: &mut Vec3) {
    if max.x < min.x {
        std::mem::swap(&mut min.x, &mut max.x);
    }
    if max.y < min.y {
        std::mem::swap(&mut min.y, &mut max.y);
    }
    if max.z < min.z {
        std::mem::swap(&mut min.z, &mut max.z);
    }
}

/// Whether the sphere may be visible, directly
/// ([`View::sphere_is_visible`]) or, while a mirror is active, with its
/// centre mirrored.
#[doc(alias = "func_800E3E8C")]
pub fn sphere_is_visible(
    view: &View,
    mirror: &mut impl Mirror,
    center: &Vec3,
    radius: f32,
) -> bool {
    let direct = view.sphere_is_visible(center, radius);
    or_in_mirror(mirror, direct, |mirror| {
        view.sphere_is_visible(&mirror.reflect(center), radius)
    })
}

/// Whether the point is visible, directly ([`View::point_is_visible`])
/// or, while a mirror is active, as its mirror image.
///
/// No caller in the game (decomp `dd255b2`).
#[doc(alias = "func_800E3EFC")]
pub fn point_is_visible(view: &View, mirror: &mut impl Mirror, x: f32, y: f32, z: f32) -> bool {
    let direct = view.point_is_visible(x, y, z);
    or_in_mirror(mirror, direct, |mirror| {
        let mirrored = mirror.reflect(&Vec3::new(x, y, z));
        view.point_is_visible(mirrored.x, mirrored.y, mirrored.z)
    })
}

/// Whether the point is below the top plane
/// ([`View::point_is_below_top_plane`]), directly or, while a mirror is
/// active, as its mirror image.
#[doc(alias = "func_800E3F8C")]
pub fn point_is_below_top_plane(
    view: &View,
    mirror: &mut impl Mirror,
    x: f32,
    y: f32,
    z: f32,
) -> bool {
    let direct = view.point_is_below_top_plane(x, y, z);
    or_in_mirror(mirror, direct, |mirror| {
        let mirrored = mirror.reflect(&Vec3::new(x, y, z));
        view.point_is_below_top_plane(mirrored.x, mirrored.y, mirrored.z)
    })
}

/// Sets the matrix stack to the view-projection of `view`: `base` (the
/// projection), then the rotation from the world to camera space, then
/// the move of the world by minus `translation` and its division by
/// `scale`. The stack is emptied first; the product is its top.
///
/// No caller outside its TU in the game (decomp `dd255b2`).
#[doc(alias = "func_800E443C")]
pub fn compose_view_projection(
    stack: &mut MatrixStack,
    view: &View,
    base: &Mat4,
    translation: &Vec3,
    scale: f32,
) {
    stack.reset_to(base);
    stack.premultiply(view.world_to_camera());
    let inverse_scale = 1.0 / scale;
    let mut world = Mat4::default();
    world.rows[0][0] = inverse_scale;
    world.rows[1][1] = inverse_scale;
    world.rows[2][2] = inverse_scale;
    world.rows[3][0] = -translation.x * inverse_scale;
    world.rows[3][1] = -translation.y * inverse_scale;
    world.rows[3][2] = -translation.z * inverse_scale;
    world.rows[3][3] = 1.0;
    stack.premultiply(&world);
}

/// Sets the base of the projection segment (segment 8) to `base`: the
/// list that loads the projection while the override is on.
#[doc(alias = "func_800E46E0")]
pub fn set_projection_segment(list: &mut DisplayList, base: Address) {
    list.push(Command::SetSegment {
        segment: Segment::new(PROJECTION_SEGMENT),
        base,
    });
}

impl Default for ViewContext {
    fn default() -> ViewContext {
        ViewContext::new()
    }
}

impl ViewContext {
    /// The state at start-up: no view, nothing remembered.
    pub fn new() -> ViewContext {
        ViewContext {
            current: None,
            saved: None,
            projection_override: false,
            clip_matrix: Mat4::default(),
            perspective_normalisation: 0,
            orthographic_matrix: None,
            view_projection_matrix: None,
        }
    }

    /// Forgets the current and the saved view. The original has two
    /// functions with this body; the frame driver calls one when it sets
    /// its views up and one when it frees them.
    #[doc(alias = "func_800E4278")]
    #[doc(alias = "func_800E4290")]
    pub fn clear(&mut self) {
        self.saved = None;
        self.current = None;
    }

    /// The current view.
    #[doc(alias = "func_800E42A8")]
    pub fn current(&self) -> Option<ViewHandle> {
        self.current
    }

    /// Makes `view` the current view.
    #[doc(alias = "func_800E42B4")]
    pub fn set_current(&mut self, view: Option<ViewHandle>) {
        self.current = view;
    }

    /// Saves a copy of `current`, the current view. The copy starts as a
    /// new view ([`View::new`]), which leaves `stack` as a rebuild does.
    ///
    /// # Panics
    ///
    /// If no sine table is installed.
    #[doc(alias = "func_800E41CC")]
    pub fn save(&mut self, current: &View, stack: &mut MatrixStack) {
        let mut saved = Box::new(View::new(stack));
        saved.copy_from(current);
        self.saved = Some(saved);
    }

    /// Copies the saved view back into `current`, the current view, and
    /// drops it.
    ///
    /// # Panics
    ///
    /// If no view is saved (see the module doc).
    #[doc(alias = "func_800E4208")]
    pub fn restore(&mut self, current: &mut View) {
        let saved = self
            .saved
            .take()
            .expect("no saved view: the original copies from a NULL pointer here");
        current.copy_from(&saved);
    }

    /// Turns the projection override on or off.
    #[doc(alias = "func_800E42E4")]
    pub fn set_projection_override(&mut self, enabled: bool) {
        self.projection_override = enabled;
    }

    /// Writes an orthographic projection and an identity matrix to the
    /// pool and loads them as the projection and the model-view matrix.
    /// The projection covers ±608 by ±456 units, or ±810 units wide if
    /// `use_widescreen` is set and the widescreen option is on.
    #[doc(alias = "func_800E42F0")]
    pub fn load_orthographic(
        &mut self,
        list: &mut DisplayList,
        matrices: &mut impl MatrixPool,
        use_widescreen: bool,
        widescreen: &WidescreenSetting,
    ) {
        let half_width = if use_widescreen && widescreen.enabled {
            ORTHO_HALF_WIDTH_WIDESCREEN
        } else {
            ORTHO_HALF_WIDTH
        };
        let projection = matrices.write_orthographic(
            -half_width,
            half_width,
            -ORTHO_HALF_HEIGHT,
            ORTHO_HALF_HEIGHT,
            ORTHO_NEAR,
            ORTHO_FAR,
            ORTHO_SCALE,
        );
        list.push(load_matrix(projection, MatrixTarget::Projection));
        self.orthographic_matrix = Some(projection);
        let model = matrices.write_identity();
        list.push(load_matrix(model, MatrixTarget::ModelView));
    }

    /// Writes the perspective view-projection of `view`, the current
    /// view, and an identity matrix to the pool and loads them as the
    /// projection and the model-view matrix, after the perspective
    /// normalisation.
    ///
    /// The view-projection is composed on `stack`
    /// ([`compose_view_projection`]) with the view's position and scale.
    /// If its translation does not fit a fixed-point matrix, it is
    /// composed again with twice the scale.
    #[doc(alias = "func_800E44FC")]
    pub fn load_perspective(
        &mut self,
        list: &mut DisplayList,
        matrices: &mut impl MatrixPool,
        stack: &mut MatrixStack,
        view: &View,
    ) {
        let translation = view.position();
        let mut projection = Mat4::default();
        let normalisation = view.perspective(&mut projection);
        list.push(Command::PerspectiveNormalize(normalisation));
        compose_view_projection(stack, view, &projection, &translation, view.scale());
        if matrices.stack_top_exceeds_fixed_point(stack) {
            compose_view_projection(stack, view, &projection, &translation, 2.0 * view.scale());
        }
        let view_projection = matrices.write_stack_top(stack);
        list.push(load_matrix(view_projection, MatrixTarget::Projection));
        self.view_projection_matrix = Some(view_projection);
        let model = matrices.write_identity();
        list.push(load_matrix(model, MatrixTarget::ModelView));
    }

    /// Forgets the two remembered matrices: the pool is the frame's.
    #[doc(alias = "func_800E4628")]
    pub fn forget_matrices(&mut self) {
        self.orthographic_matrix = None;
        self.view_projection_matrix = None;
    }

    /// Loads the projection again: through the list in segment 8 while
    /// the override is on, else the remembered view-projection matrix.
    ///
    /// # Panics
    ///
    /// If the override is off and no view-projection matrix is
    /// remembered (see the module doc).
    #[doc(alias = "func_800E4640")]
    pub fn reload_projection(&self, list: &mut DisplayList) {
        if self.projection_override {
            list.push(Command::CallList(Address::Segmented(
                SegmentAddress::start_of(Segment::new(PROJECTION_SEGMENT)),
            )));
            return;
        }
        let matrix = self.view_projection_matrix.expect(
            "no view-projection matrix of this frame: the original loads a matrix from the \
             physical form of a NULL pointer here",
        );
        list.push(load_matrix(matrix, MatrixTarget::Projection));
    }

    /// Transforms a 4-component row vector by
    /// [`ViewContext::clip_matrix`].
    ///
    /// No caller in the game (decomp `dd255b2`).
    #[doc(alias = "func_800E46A4")]
    pub fn transform_by_clip_matrix(&self, out: &mut [f32; 4], vector: &[f32; 4]) {
        matrix::transform_vec4(out, &self.clip_matrix, vector);
    }

    /// The perspective normalisation this context holds
    /// ([`ViewContext::perspective_normalisation`](field@ViewContext::perspective_normalisation)).
    ///
    /// No caller in the game (decomp `dd255b2`).
    #[doc(alias = "func_800E46D4")]
    pub fn perspective_normalisation(&self) -> u16 {
        self.perspective_normalisation
    }
}

/// The command that loads the matrix at `slot` onto `target`, replacing
/// its top without a push.
fn load_matrix(slot: MatrixSlot, target: MatrixTarget) -> Command {
    Command::Matrix {
        matrix: slot.address(),
        target,
        operation: MatrixOperation::Load,
        push: false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A mirror that flips x.
    struct FlipX {
        active: bool,
        asked: u32,
    }

    impl Mirror for FlipX {
        fn is_active(&mut self) -> bool {
            self.asked += 1;
            self.active
        }
        fn reflect(&mut self, point: &Vec3) -> Vec3 {
            Vec3::new(-point.x, point.y, point.z)
        }
    }

    /// A view whose only effective plane cuts off x > 0.
    fn right_half_hidden() -> View {
        let mut view = View::zeroed();
        view.planes[0].normal = Vec3::new(1.0, 0.0, 0.0);
        for plane in &mut view.planes[1..] {
            plane.distance = -1.0;
        }
        view
    }

    #[test]
    fn a_hidden_box_is_tested_again_in_the_mirror() {
        let view = right_half_hidden();
        let min = Vec3::new(2.0, 0.0, 0.0);
        let max = Vec3::new(5.0, 1.0, 1.0);
        let mut off = FlipX {
            active: false,
            asked: 0,
        };
        assert!(!box_is_visible(&view, &mut off, &min, &max));
        assert_eq!(off.asked, 1);
        // The mirror image spans x from -5 to -2: its corners arrive
        // swapped in x and are put in order.
        let mut on = FlipX {
            active: true,
            asked: 0,
        };
        assert!(box_is_visible(&view, &mut on, &min, &max));
        let short_min = ShortVec3::new(2, 0, 0);
        let short_max = ShortVec3::new(5, 1, 1);
        assert!(!short_box_is_visible(
            &view, &mut off, &short_min, &short_max
        ));
        assert!(short_box_is_visible(&view, &mut on, &short_min, &short_max));
        assert!(!sphere_is_visible(
            &view,
            &mut off,
            &Vec3::new(3.0, 0.0, 0.0),
            1.0
        ));
        assert!(sphere_is_visible(
            &view,
            &mut on,
            &Vec3::new(3.0, 0.0, 0.0),
            1.0
        ));
        assert!(!point_is_visible(&view, &mut off, 3.0, 0.0, 0.0));
        assert!(point_is_visible(&view, &mut on, 3.0, 0.0, 0.0));
    }

    #[test]
    fn unordered_mirror_corners_are_swapped_per_component() {
        let mut min = Vec3::new(1.0, 5.0, -3.0);
        let mut max = Vec3::new(0.0, 6.0, -4.0);
        order_corners(&mut min, &mut max);
        assert_eq!(min, Vec3::new(0.0, 5.0, -4.0));
        assert_eq!(max, Vec3::new(1.0, 6.0, -3.0));
    }

    #[test]
    fn the_mirror_is_asked_even_for_a_visible_box() {
        let view = right_half_hidden();
        let mut mirror = FlipX {
            active: true,
            asked: 0,
        };
        assert!(box_is_visible(
            &view,
            &mut mirror,
            &Vec3::new(-5.0, 0.0, 0.0),
            &Vec3::new(-2.0, 1.0, 1.0)
        ));
        assert_eq!(mirror.asked, 1);
    }

    #[test]
    fn the_yaw_difference_is_wrapped_into_a_turn() {
        let mut view = View::zeroed();
        view.rotation.y = 10.0;
        assert_eq!(yaw_relative_to(&view, 30.5), 340);
        assert_eq!(yaw_relative_to(&view, -710.0), 0);
        assert_eq!(yaw_relative_to(&view, 10.0), 0);
        assert_eq!(yaw_relative_to(&view, -349.9), 359);
    }

    #[test]
    fn the_widescreen_width_is_the_truncated_product() {
        let factor = (16.0f32 / 9.0) / (4.0 / 3.0);
        assert_eq!(
            truncate_to_i32(ORTHO_HALF_WIDTH * factor) as f32,
            ORTHO_HALF_WIDTH_WIDESCREEN
        );
    }

    #[test]
    fn the_reload_goes_through_the_segment_while_the_override_is_on() {
        let mut context = ViewContext::new();
        context.view_projection_matrix = Some(MatrixSlot(0x40));
        let mut list = DisplayList::new();
        context.reload_projection(&mut list);
        context.set_projection_override(true);
        context.reload_projection(&mut list);
        assert_eq!(
            list.commands(),
            [
                Command::Matrix {
                    matrix: Address::Frame {
                        buffer: FrameBuffer::Matrices,
                        offset: 0x40
                    },
                    target: MatrixTarget::Projection,
                    operation: MatrixOperation::Load,
                    push: false,
                },
                Command::CallList(Address::Segmented(SegmentAddress::start_of(Segment::new(
                    8
                )))),
            ]
        );
    }

    #[test]
    #[should_panic(expected = "no view-projection matrix")]
    fn a_reload_without_a_matrix_stops() {
        ViewContext::new().reload_projection(&mut DisplayList::new());
    }

    #[test]
    #[should_panic(expected = "no saved view")]
    fn a_restore_without_a_save_stops() {
        ViewContext::new().restore(&mut View::zeroed());
    }
}
