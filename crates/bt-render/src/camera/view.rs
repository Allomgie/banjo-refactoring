//! The view: one camera of the renderer, with its position, rotation and
//! lens, the matrices and frustum planes derived from them, the frustum
//! tests and the perspective matrix.
//!
//! Ported from `core2/1EA3AA0.c` (decomp `dd255b2`): 48 of its 49
//! functions. The thin accessors of `core2/1EBCFC0.c`, which pass the
//! current view on to these functions, are the same methods (their names
//! are doc aliases too; see [`current`](super::current)).
//!
//! # What the original does
//!
//! A view is a heap block of 0x168 bytes. Its *inputs* are the position,
//! the rotation (pitch, yaw and roll in degrees), the field of view, the
//! aspect ratio, the near and far distance and a scale. Three steps derive
//! the rest:
//!
//! - **The lens** (`func_800CA218`, `func_800CA2A8`, on a change of the
//!   field of view or the aspect ratio): the normals of the left and the
//!   top frustum plane and two rays along the frustum's edge, all in
//!   camera space (the camera looks down its negative z axis).
//! - **The rebuild** (`func_800CAF34`, called by the owner once per frame
//!   or after a change of position or rotation): the two rotation
//!   matrices, the view direction, the four frustum planes and five rays
//!   in world space. It uses the game's matrix stack as its scratch
//!   matrix and leaves the stack reset to the view's rotation.
//! - **The perspective matrix** (`func_800CB124`), on demand.
//!
//! The setters do not rebuild: a view whose position was set keeps its old
//! planes until the next rebuild. That is behaviour, and the port keeps it.
//!
//! # Shape of the port
//!
//! The block is the struct [`View`] with named fields; the pointer
//! arithmetic and the float-array views of the C become field accesses.
//! Setters and getters are methods. A getter returns its value where the
//! original writes through pointers; the functions that store component by
//! component before a possible stop of the console keep a destination
//! argument, so that a partial result is the original's.
//!
//! | Original | Rust |
//! |---|---|
//! | `func_800CA1B0` | [`View::refresh_left_normal`] |
//! | `func_800CA218` | [`View::set_plane_normals`] |
//! | `func_800CA2A8` | [`View::set_edge_rays`] |
//! | `func_800CA314` | [`View::copy_from`] |
//! | `func_800CA334` | [`View::new`] |
//! | `func_800CA364` | dropping a [`View`] |
//! | `func_800CA3A4`, `func_800E3900` | [`View::advance`] |
//! | `func_800CA3F4`, `func_800E4244` | [`move_towards`] |
//! | `func_800CA440`, `func_800E3B88` | [`View::reset`] |
//! | `func_800CA510` | [`View::set_aspect`] |
//! | `func_800CA558` | [`View::set_fov`] |
//! | `func_800CA5B8`, `func_800E3BAC` | [`View::set_position_from`] |
//! | `func_800CA5D8`, `func_800E3BD4` | [`View::set_position_from_int`] |
//! | `func_800CA5F8`, `func_800E3BFC` | [`View::set_position`] |
//! | `func_800CA628`, `func_800E39D8` | [`View::set_position_and_rotation`] |
//! | `func_800CA668`, `func_800E3C30` | [`View::set_rotation_from`] |
//! | `func_800CA688`, `func_800E3C58` | [`View::set_rotation`] |
//! | `func_800CA6C0`, `func_800E3C8C` | [`View::set_clip_range`] |
//! | `func_800CA6D4`, `func_800E3CB8` | [`View::clip_range`] |
//! | `func_800CA6E8`, `func_800E42C0` | [`View::scale`](method@View::scale) |
//! | `func_800CA6F0` | [`View::set_scale`] |
//! | `func_800CA6FC`, `func_800E4064` | [`View::aspect`](method@View::aspect) |
//! | `func_800CA704`, `func_800E3928` | [`View::depth_of`] |
//! | `func_800CA740`, `func_800E3958` | [`View::forward`](method@View::forward) |
//! | `func_800CA768` | [`View::distance_to`] |
//! | `func_800CA794` | [`View::fov`](method@View::fov) |
//! | `func_800CA79C` | [`View::cot_half_fov`](method@View::cot_half_fov) |
//! | `func_800CA7A4`, `func_800E401C` | [`View::camera_to_world`](method@View::camera_to_world) |
//! | `func_800CA7AC`, `func_800E4040` | [`View::world_to_camera`](method@View::world_to_camera) |
//! | `func_800CA7B4`, `func_800E4088` | [`View::near`](method@View::near) |
//! | `func_800CA7BC` | [`View::lens`] |
//! | `func_800CA7E4`, `func_800E3980` | [`View::position`](method@View::position) |
//! | `func_800CA810`, `func_800E3A08` | [`View::position_on_grid`] |
//! | `func_800CA8B4`, `func_800E39A8` | [`View::position_and_rotation`] |
//! | `func_800CA8F4` | [`View::position_and_forward`] |
//! | `func_800CA934`, `func_800E3A30` | [`View::position_on_grid_short`] |
//! | `func_800CA9D8`, `func_800CAA00`, `func_800E3A58`, `func_800E3B50` | [`View::rotation`](method@View::rotation) |
//! | `func_800CAA1C`, `func_800E3A80` | [`View::yaw`] |
//! | `func_800CAA24` | [`View::box_is_visible`] |
//! | `func_800CAB70` | [`View::short_box_is_visible`] |
//! | `func_800CACEC` | [`View::sphere_is_visible`] |
//! | `func_800CAD9C` | [`View::point_is_visible`] |
//! | `func_800CAEA4` | [`View::point_is_below_top_plane`] |
//! | `func_800CAF00`, `func_800E40AC` | [`View::heading`] |
//! | `func_800CAF34`, `func_800E3CE8` | [`View::rebuild`] |
//! | `func_800CB0E8` | [`View::edge_ray`] |
//! | `func_800CB124` | [`View::perspective`] |
//!
//! # Not ported
//!
//! `func_800CA384` passes the block to the heap's defragmenter and returns
//! where it lies now. Rust allocations do not move (D-20, D-23,
//! ARCHITECTURE §5), so there is nothing to port.
//!
//! # Equivalence decisions
//!
//! - **Allocation.** `func_800CA334` allocates the block and sets the
//!   defaults; [`View::new`] returns the value, and its owner decides where
//!   it lives (D-20). `func_800CA364` frees the block: the owner drops the
//!   value. `func_800CA314` copies the 0x168 bytes: [`View::copy_from`]
//!   assigns every field, and the struct has no other bytes.
//! - **The matrix stack.** `func_800CAF34` sets the game's matrix stack to
//!   the view's rotation and transforms through it. The stack is state of
//!   the caller ([`MatrixStack`]), passed in; it is left as the original
//!   leaves it (emptied, with the camera-to-world rotation on it). The
//!   same holds for [`View::new`] and [`View::reset`], which rebuild.
//! - **Aliasing.** The original rotates the plane normals in place and
//!   transforms the view direction in place. The port copies the source
//!   first, which gives the same result (module doc of
//!   [`bt_core::math::vec3`]).
//! - **`far * 1.0`.** `func_800CA6C0` stores the far distance times 1.0
//!   (a leftover of the matching C); the product is the operand for every
//!   float the running game can hold, so the port stores the operand.
//! - **Return values.** Several functions are declared `int` or `void`
//!   and leave their callee's result in the result register:
//!   `func_800CA704` (a float, which its callers read), `func_800CA768`
//!   and `func_800CAF00`. The port returns those values. The functions
//!   that return nothing the callers use return nothing.
//! - **Wrong or loose types of the C** (matching artefacts): the pitch
//!   and yaw of `func_800CA3A4` are declared `s32` and are floats; the
//!   third argument of `func_800CA3F4` is declared `f32[3]` and is one
//!   float; the first argument of `func_800CA3F4` is the target and the
//!   second the position that moves, not a view.
//! - **Indices.** `func_800CB0E8` computes the address of the ray from the
//!   index without a check; [`View::edge_ray`] takes an index below
//!   [`EDGE_RAY_COUNT`] and panics for another. The one caller passes 0 to
//!   4 at most (`core2/1EED8E0.c`, its own index minus one).

use bt_core::math::float::truncate_to_i32;
use bt_core::math::matrix::{self, Mat4};
use bt_core::math::matrix_stack::MatrixStack;
use bt_core::math::quaternion::{self, Quat};
use bt_core::math::trig;
use bt_core::math::vec3::{self, IntVec3, ShortVec3, Vec3};

/// The field of view of a new view, in degrees.
pub const DEFAULT_FOV: f32 = 40.0;
/// The aspect ratio of a new view: 4 to 3.
pub const DEFAULT_ASPECT: f32 = 1.333_333_4;
/// The near distance of a new view.
pub const DEFAULT_NEAR: f32 = 1.0;
/// The far distance of a new view.
pub const DEFAULT_FAR: f32 = 10000.0;
/// The scale of a new view.
pub const DEFAULT_SCALE: f32 = 1.0;

/// The number of frustum planes of a view: the near and far distance are
/// not planes of it.
pub const PLANE_COUNT: usize = 4;
/// The index of the left plane in [`View::planes`].
pub const PLANE_LEFT: usize = 0;
/// The index of the right plane.
pub const PLANE_RIGHT: usize = 1;
/// The index of the top plane.
pub const PLANE_TOP: usize = 2;
/// The index of the bottom plane.
pub const PLANE_BOTTOM: usize = 3;

/// The number of world-space rays of a view ([`View::edge_rays`]).
pub const EDGE_RAY_COUNT: usize = 5;

/// The steps per unit of the grid that [`View::position_on_grid`]
/// truncates to.
const GRID_STEPS_PER_UNIT: f32 = 500.0;

/// The smallest near distance of the perspective matrix.
const MIN_NEAR: f32 = 1.0;
/// The smallest distance between near and far in the perspective matrix.
const MIN_DEPTH_RANGE: f32 = 100.0;
/// The largest magnitude of the matrix's depth translation after the
/// halving: the largest value of the integer part of a fixed-point matrix
/// element.
const MAX_DEPTH_TRANSLATION: f32 = 32767.0;
/// The numerator of the perspective normalisation: `2.0 * 65536.0`.
const PERSP_NORM_NUMERATOR: f32 = 2.0 * 65536.0;

/// A plane of the frustum in world space. A point `p` is on the outer
/// side where `normal · p + distance` is positive.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Plane {
    /// The normal, pointing out of the frustum.
    pub normal: Vec3,
    /// The fourth coefficient: minus the normal's product with a point of
    /// the plane (the view's position).
    pub distance: f32,
}

/// One camera of the renderer (the original's block of 0x168 bytes; the
/// offsets are in the field docs).
///
/// A value of zeros ([`View::zeroed`]) is the block as the heap of the
/// oracle hands it out; [`View::new`] is the block after the original's
/// set-up. Dropping the value is the original's free.
#[doc(alias = "func_800CA364")]
#[derive(Debug, Clone, PartialEq)]
pub struct View {
    /// The position in the world (+0x00).
    pub position: Vec3,
    /// The view direction in the world, of length 1 (+0x0C); set by the
    /// rebuild.
    pub forward: Vec3,
    /// The rotation in degrees: pitch, yaw, roll (+0x18).
    pub rotation: Vec3,
    /// The frustum planes in world space, through the position: left,
    /// right, top, bottom (+0x24); set by the rebuild.
    pub planes: [Plane; PLANE_COUNT],
    /// The rotation from camera space to the world (+0x64); set by the
    /// rebuild.
    pub camera_to_world: Mat4,
    /// The inverse rotation, from the world to camera space (+0xA4); set
    /// by the rebuild.
    pub world_to_camera: Mat4,
    /// The vertical field of view in degrees (+0xE4).
    pub fov: f32,
    /// The aspect ratio, width by height (+0xE8).
    pub aspect: f32,
    /// The near distance (+0xEC).
    pub near: f32,
    /// The far distance (+0xF0).
    pub far: f32,
    /// The cotangent of half the field of view (+0xF4).
    pub cot_half_fov: f32,
    /// The normal of the left plane in camera space (+0xF8).
    pub left_normal: Vec3,
    /// The normal of the top plane in camera space (+0x104).
    pub top_normal: Vec3,
    /// The ray through the middle of the lower edge of the picture, in
    /// camera space (+0x110).
    pub bottom_ray: Vec3,
    /// The ray through the upper right corner of the picture, in camera
    /// space, of length 1 (+0x11C).
    pub corner_ray: Vec3,
    /// Five rays in world space (+0x128): through the lower left corner,
    /// the upper right corner, the middle of the lower edge, the upper
    /// left corner and the lower right corner; set by the rebuild.
    pub edge_rays: [Vec3; EDGE_RAY_COUNT],
    /// The scale of the world in this view (+0x164): the projection
    /// divides positions by it. The lens writes its zoom here.
    pub scale: f32,
}

/// Moves `position` towards `target` by `distance`: the offset to the
/// target is scaled to the length `distance` and added. A position that is
/// at the target stays (the offset has no direction).
///
/// `func_800E4244` calls it with the current view's position as the
/// target. No caller of `func_800E4244` in the game (decomp `dd255b2`).
#[doc(alias = "func_800CA3F4")]
#[doc(alias = "func_800E4244")]
pub fn move_towards(position: &mut Vec3, target: &Vec3, distance: f32) {
    let mut offset = Vec3::ZERO;
    vec3::subtract(&mut offset, target, position);
    vec3::set_length(&mut offset, distance);
    vec3::add_assign(position, &offset);
}

/// The lens of a view ([`View::lens`]).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Lens {
    /// The field of view in degrees.
    pub fov: f32,
    /// The aspect ratio.
    pub aspect: f32,
    /// The near distance.
    pub near: f32,
    /// The far distance.
    pub far: f32,
}

impl View {
    /// A view of zeros: the state of a block before the set-up.
    pub fn zeroed() -> View {
        View {
            position: Vec3::ZERO,
            forward: Vec3::ZERO,
            rotation: Vec3::ZERO,
            planes: [Plane::default(); PLANE_COUNT],
            camera_to_world: Mat4::default(),
            world_to_camera: Mat4::default(),
            fov: 0.0,
            aspect: 0.0,
            near: 0.0,
            far: 0.0,
            cot_half_fov: 0.0,
            left_normal: Vec3::ZERO,
            top_normal: Vec3::ZERO,
            bottom_ray: Vec3::ZERO,
            corner_ray: Vec3::ZERO,
            edge_rays: [Vec3::ZERO; EDGE_RAY_COUNT],
            scale: 0.0,
        }
    }

    /// A new view with the defaults of [`View::reset`]. `stack` is left
    /// as the rebuild leaves it.
    ///
    /// # Panics
    ///
    /// If no sine table is installed.
    #[doc(alias = "func_800CA334")]
    pub fn new(stack: &mut MatrixStack) -> View {
        let mut view = View::zeroed();
        view.reset(stack);
        view
    }

    /// Sets the defaults: at the origin without rotation, a field of view
    /// of 40 degrees, 4 to 3, near 1 and far 10000, scale 1; then derives
    /// the lens and rebuilds.
    ///
    /// # Panics
    ///
    /// If no sine table is installed.
    #[doc(alias = "func_800CA440")]
    #[doc(alias = "func_800E3B88")]
    pub fn reset(&mut self, stack: &mut MatrixStack) {
        self.set_position(0.0, 0.0, 0.0);
        self.set_rotation(0.0, 0.0, 0.0);
        self.set_clip_range(DEFAULT_NEAR, DEFAULT_FAR);
        self.set_scale(DEFAULT_SCALE);
        self.fov = DEFAULT_FOV;
        let half_fov = self.fov * 0.5;
        self.cot_half_fov = 1.0 / trig::tan_degrees(half_fov);
        self.aspect = DEFAULT_ASPECT;
        self.set_plane_normals(half_fov);
        self.set_edge_rays(half_fov);
        self.rebuild(stack);
    }

    /// Copies every field of `src`.
    #[doc(alias = "func_800CA314")]
    pub fn copy_from(&mut self, src: &View) {
        self.clone_from(src);
    }

    // ---- The lens ----

    /// Derives the left plane's normal from the field of view and the
    /// aspect ratio the view holds: (-1, 0, 0) turned about the y axis by
    /// the aspect ratio times half the field of view (the horizontal half
    /// angle is taken as proportional to the vertical one).
    ///
    /// # Panics
    ///
    /// As [`trig::sin_cos_degrees`], for the angle. The normal is
    /// (-1, 0, 0) then, as on the console.
    #[doc(alias = "func_800CA1B0")]
    pub fn refresh_left_normal(&mut self) {
        vec3::set(&mut self.left_normal, -1.0, 0.0, 0.0);
        let unturned = self.left_normal;
        vec3::rotate_y(
            &mut self.left_normal,
            &unturned,
            self.aspect * (self.fov * 0.5),
        );
    }

    /// Derives the normals of the top and the left plane in camera space
    /// for half the field of view `half_fov` (degrees) and the aspect
    /// ratio the view holds: (0, 1, 0) turned about the x axis by
    /// `half_fov`, and (-1, 0, 0) turned about the y axis by the aspect
    /// ratio times `half_fov`.
    ///
    /// # Panics
    ///
    /// As [`trig::sin_cos_degrees`], for either angle. A normal whose
    /// angle stops is left unturned, as on the console.
    #[doc(alias = "func_800CA218")]
    pub fn set_plane_normals(&mut self, half_fov: f32) {
        vec3::set(&mut self.top_normal, 0.0, 1.0, 0.0);
        let unturned = self.top_normal;
        vec3::rotate_x(&mut self.top_normal, &unturned, half_fov);
        vec3::set(&mut self.left_normal, -1.0, 0.0, 0.0);
        let unturned = self.left_normal;
        vec3::rotate_y(&mut self.left_normal, &unturned, self.aspect * half_fov);
    }

    /// Derives the two camera-space rays for half the field of view
    /// `half_fov` (degrees) and the aspect ratio the view holds: with `s`
    /// and `c` the sine and cosine of `half_fov`, the ray through the
    /// middle of the lower edge is (0, -s, -c), and the ray through the
    /// upper right corner is (s · aspect, s, -c), normalised.
    ///
    /// # Panics
    ///
    /// As [`trig::sin_cos_degrees`]. The lower ray's x is 0 then and
    /// nothing else is written, as on the console.
    #[doc(alias = "func_800CA2A8")]
    pub fn set_edge_rays(&mut self, half_fov: f32) {
        self.bottom_ray.x = 0.0;
        let angle = trig::sin_cos_degrees(half_fov);
        self.corner_ray.y = angle.sin;
        self.bottom_ray.y = -angle.sin;
        self.corner_ray.z = -angle.cos;
        self.bottom_ray.z = -angle.cos;
        self.corner_ray.x = self.corner_ray.y * self.aspect;
        vec3::normalize(&mut self.corner_ray);
    }

    /// Sets the aspect ratio and derives the left normal and the rays
    /// from it. The top normal does not depend on it.
    ///
    /// # Panics
    ///
    /// As [`View::refresh_left_normal`] and [`View::set_edge_rays`].
    #[doc(alias = "func_800CA510")]
    pub fn set_aspect(&mut self, aspect: f32) {
        self.aspect = aspect;
        self.refresh_left_normal();
        self.set_edge_rays(self.fov * 0.5);
    }

    /// Sets the field of view in degrees and derives its cotangent, the
    /// plane normals and the rays from it.
    ///
    /// A field of view of 0 (or a multiple of 360) has a tangent of 0 and
    /// an infinite cotangent, as in the original. A field of view of 180
    /// degrees has a tangent of 2^127 and a subnormal cotangent, which the
    /// console flushes to zero and this keeps (B-10, DEVIATIONS §5).
    ///
    /// # Panics
    ///
    /// As [`trig::sin_cos_degrees`], for half the field of view; the field
    /// of view itself is stored then.
    #[doc(alias = "func_800CA558")]
    pub fn set_fov(&mut self, fov: f32) {
        let half_fov = fov * 0.5;
        self.fov = fov;
        self.cot_half_fov = 1.0 / trig::tan_degrees(half_fov);
        self.set_plane_normals(half_fov);
        self.set_edge_rays(half_fov);
    }

    /// The field of view in degrees.
    ///
    /// No caller in the game (decomp `dd255b2`).
    #[doc(alias = "func_800CA794")]
    pub fn fov(&self) -> f32 {
        self.fov
    }

    /// The cotangent of half the field of view.
    #[doc(alias = "func_800CA79C")]
    pub fn cot_half_fov(&self) -> f32 {
        self.cot_half_fov
    }

    /// The aspect ratio.
    ///
    /// No caller of `func_800E4064` in the game (decomp `dd255b2`).
    #[doc(alias = "func_800CA6FC")]
    #[doc(alias = "func_800E4064")]
    pub fn aspect(&self) -> f32 {
        self.aspect
    }

    /// The field of view, the aspect ratio, the near and the far
    /// distance.
    ///
    /// No caller in the game (decomp `dd255b2`).
    #[doc(alias = "func_800CA7BC")]
    pub fn lens(&self) -> Lens {
        Lens {
            fov: self.fov,
            aspect: self.aspect,
            near: self.near,
            far: self.far,
        }
    }

    /// Sets the near and the far distance.
    #[doc(alias = "func_800CA6C0")]
    #[doc(alias = "func_800E3C8C")]
    pub fn set_clip_range(&mut self, near: f32, far: f32) {
        self.near = near;
        self.far = far;
    }

    /// The near and the far distance.
    #[doc(alias = "func_800CA6D4")]
    #[doc(alias = "func_800E3CB8")]
    pub fn clip_range(&self) -> (f32, f32) {
        (self.near, self.far)
    }

    /// The near distance.
    ///
    /// No caller of `func_800E4088` in the game (decomp `dd255b2`).
    #[doc(alias = "func_800CA7B4")]
    #[doc(alias = "func_800E4088")]
    pub fn near(&self) -> f32 {
        self.near
    }

    /// The scale of the world in this view.
    #[doc(alias = "func_800CA6E8")]
    #[doc(alias = "func_800E42C0")]
    pub fn scale(&self) -> f32 {
        self.scale
    }

    /// Sets the scale of the world in this view.
    #[doc(alias = "func_800CA6F0")]
    pub fn set_scale(&mut self, scale: f32) {
        self.scale = scale;
    }

    // ---- Position and rotation ----

    /// Sets the position.
    #[doc(alias = "func_800CA5F8")]
    #[doc(alias = "func_800E3BFC")]
    pub fn set_position(&mut self, x: f32, y: f32, z: f32) {
        vec3::set(&mut self.position, x, y, z);
    }

    /// Sets the position from a vector.
    #[doc(alias = "func_800CA5B8")]
    #[doc(alias = "func_800E3BAC")]
    pub fn set_position_from(&mut self, position: &Vec3) {
        vec3::copy(&mut self.position, position);
    }

    /// Sets the position from a vector of integers.
    ///
    /// No caller of `func_800E3BD4` in the game (decomp `dd255b2`).
    #[doc(alias = "func_800CA5D8")]
    #[doc(alias = "func_800E3BD4")]
    pub fn set_position_from_int(&mut self, position: &IntVec3) {
        vec3::int_to_float(&mut self.position, position);
    }

    /// Sets the rotation: pitch, yaw and roll in degrees.
    #[doc(alias = "func_800CA688")]
    #[doc(alias = "func_800E3C58")]
    pub fn set_rotation(&mut self, pitch: f32, yaw: f32, roll: f32) {
        vec3::set(&mut self.rotation, pitch, yaw, roll);
    }

    /// Sets the rotation from a vector (pitch, yaw, roll).
    #[doc(alias = "func_800CA668")]
    #[doc(alias = "func_800E3C30")]
    pub fn set_rotation_from(&mut self, rotation: &Vec3) {
        vec3::copy(&mut self.rotation, rotation);
    }

    /// Sets the position and the rotation.
    #[doc(alias = "func_800CA628")]
    #[doc(alias = "func_800E39D8")]
    pub fn set_position_and_rotation(&mut self, position: &Vec3, rotation: &Vec3) {
        self.position = *position;
        self.rotation = *rotation;
    }

    /// The position.
    #[doc(alias = "func_800CA7E4")]
    #[doc(alias = "func_800E3980")]
    pub fn position(&self) -> Vec3 {
        self.position
    }

    /// The rotation: pitch, yaw and roll in degrees.
    ///
    /// `func_800CA9D8` writes a vector, `func_800CAA00` three floats.
    #[doc(alias = "func_800CA9D8")]
    #[doc(alias = "func_800CAA00")]
    #[doc(alias = "func_800E3A58")]
    #[doc(alias = "func_800E3B50")]
    pub fn rotation(&self) -> Vec3 {
        self.rotation
    }

    /// The yaw in degrees.
    #[doc(alias = "func_800CAA1C")]
    #[doc(alias = "func_800E3A80")]
    pub fn yaw(&self) -> f32 {
        self.rotation.y
    }

    /// The position and the rotation.
    #[doc(alias = "func_800CA8B4")]
    #[doc(alias = "func_800E39A8")]
    pub fn position_and_rotation(&self) -> (Vec3, Vec3) {
        (self.position, self.rotation)
    }

    /// The position and the view direction of the last rebuild.
    #[doc(alias = "func_800CA8F4")]
    pub fn position_and_forward(&self) -> (Vec3, Vec3) {
        (self.position, self.forward)
    }

    /// The view direction of the last rebuild.
    #[doc(alias = "func_800CA740")]
    #[doc(alias = "func_800E3958")]
    pub fn forward(&self) -> Vec3 {
        self.forward
    }

    /// The rotation from camera space to the world, of the last rebuild.
    #[doc(alias = "func_800CA7A4")]
    #[doc(alias = "func_800E401C")]
    pub fn camera_to_world(&self) -> &Mat4 {
        &self.camera_to_world
    }

    /// The rotation from the world to camera space, of the last rebuild.
    ///
    /// No caller of `func_800E4040` in the game (decomp `dd255b2`).
    #[doc(alias = "func_800CA7AC")]
    #[doc(alias = "func_800E4040")]
    pub fn world_to_camera(&self) -> &Mat4 {
        &self.world_to_camera
    }

    /// The yaw plus `offset` plus a quarter turn, wrapped into
    /// `[0, 360]` degrees: the direction of the stick's "up" in the world
    /// (`core2/bastick.c`).
    ///
    /// No caller of `func_800E40AC` in the game (decomp `dd255b2`); its
    /// first argument is not used.
    ///
    /// # Panics
    ///
    /// As [`trig::normalize_degrees`].
    #[doc(alias = "func_800CAF00")]
    #[doc(alias = "func_800E40AC")]
    pub fn heading(&self, offset: f32) -> f32 {
        trig::normalize_degrees(self.rotation.y + offset + 90.0)
    }

    /// Moves the position by `distance` along the view's pitch and yaw:
    /// by the vector (0, 0, `distance`) turned about the x axis by the
    /// pitch and then about the y axis by the yaw. The camera looks down
    /// its negative z axis, so a positive distance moves it backwards.
    ///
    /// # Panics
    ///
    /// As [`vec3::rotate_x_then_y`]; the position is unchanged then.
    #[doc(alias = "func_800CA3A4")]
    #[doc(alias = "func_800E3900")]
    pub fn advance(&mut self, distance: f32) {
        let mut delta = Vec3::ZERO;
        vec3::rotate_x_then_y(
            &mut delta,
            self.rotation.x,
            self.rotation.y,
            0.0,
            0.0,
            distance,
        );
        vec3::add_assign(&mut self.position, &delta);
    }

    /// The offset from the position to `point`, and its length along the
    /// view direction of the last rebuild (the point's depth; negative
    /// behind the camera).
    #[doc(alias = "func_800CA704")]
    #[doc(alias = "func_800E3928")]
    pub fn depth_of(&self, point: &Vec3) -> (Vec3, f32) {
        let mut offset = Vec3::ZERO;
        vec3::subtract(&mut offset, point, &self.position);
        (offset, vec3::dot(&self.forward, &offset))
    }

    /// The distance from the position to `point`.
    ///
    /// No caller in the game (decomp `dd255b2`).
    #[doc(alias = "func_800CA768")]
    pub fn distance_to(&self, point: &Vec3) -> f32 {
        vec3::distance(point, &self.position)
    }

    /// The position truncated to steps of 1/500 and then to whole units,
    /// component by component into `out`: each component is multiplied by
    /// 500, truncated, divided by 500 and truncated again.
    ///
    /// No caller of `func_800E3A08` in the game (decomp `dd255b2`).
    ///
    /// # Panics
    ///
    /// If a component times 500 is outside the `i32` range (the console
    /// stops in the conversion); the components before it are written.
    #[doc(alias = "func_800CA810")]
    #[doc(alias = "func_800E3A08")]
    pub fn position_on_grid(&self, out: &mut IntVec3) {
        out.x = whole_units_on_grid(self.position.x);
        out.y = whole_units_on_grid(self.position.y);
        out.z = whole_units_on_grid(self.position.z);
    }

    /// As [`View::position_on_grid`], with each component stored as an
    /// `i16`: the low 16 bits of the whole units.
    ///
    /// # Panics
    ///
    /// As [`View::position_on_grid`].
    #[doc(alias = "func_800CA934")]
    #[doc(alias = "func_800E3A30")]
    pub fn position_on_grid_short(&self, out: &mut ShortVec3) {
        out.x = whole_units_on_grid(self.position.x) as i16;
        out.y = whole_units_on_grid(self.position.y) as i16;
        out.z = whole_units_on_grid(self.position.z) as i16;
    }

    // ---- The rebuild ----

    /// Derives everything that depends on the position and the rotation:
    /// the two rotation matrices, the view direction, the four planes and
    /// the five rays in world space.
    ///
    /// `stack` is the game's matrix stack: it is emptied, and the
    /// camera-to-world rotation is left on it.
    ///
    /// # Panics
    ///
    /// As [`quaternion::from_euler_degrees_yxz`], for the rotation;
    /// nothing is written then.
    #[doc(alias = "func_800CAF34")]
    #[doc(alias = "func_800E3CE8")]
    pub fn rebuild(&mut self, stack: &mut MatrixStack) {
        let mut rotation = Quat::IDENTITY;
        quaternion::from_euler_degrees_yxz(&mut rotation, &self.rotation);
        quaternion::to_matrix4(&rotation, &mut self.camera_to_world);
        let mut inverse = Quat::IDENTITY;
        quaternion::conjugate(&mut inverse, &rotation);
        quaternion::to_matrix4(&inverse, &mut self.world_to_camera);
        stack.reset_to(&self.camera_to_world);

        vec3::set(&mut self.forward, 0.0, 0.0, -1.0);
        let camera_forward = self.forward;
        stack.transform_point(&mut self.forward, &camera_forward);

        let left = self.left_normal;
        let top = self.top_normal;
        stack.transform_point(&mut self.planes[PLANE_LEFT].normal, &left);
        stack.transform_point(
            &mut self.planes[PLANE_RIGHT].normal,
            &Vec3::new(-left.x, left.y, left.z),
        );
        stack.transform_point(&mut self.planes[PLANE_TOP].normal, &top);
        stack.transform_point(
            &mut self.planes[PLANE_BOTTOM].normal,
            &Vec3::new(top.x, -top.y, top.z),
        );
        for plane in &mut self.planes {
            plane.distance = -vec3::dot(&self.position, &plane.normal);
        }

        let corner = self.corner_ray;
        stack.transform_point(
            &mut self.edge_rays[0],
            &Vec3::new(-corner.x, -corner.y, corner.z),
        );
        stack.transform_point(&mut self.edge_rays[1], &corner);
        stack.transform_point(&mut self.edge_rays[2], &self.bottom_ray);
        stack.transform_point(
            &mut self.edge_rays[3],
            &Vec3::new(-corner.x, corner.y, corner.z),
        );
        stack.transform_point(
            &mut self.edge_rays[4],
            &Vec3::new(corner.x, -corner.y, corner.z),
        );
    }

    /// One of the five world-space rays of the last rebuild
    /// ([`View::edge_rays`]).
    ///
    /// # Panics
    ///
    /// If `index` is [`EDGE_RAY_COUNT`] or more (see the module doc).
    #[doc(alias = "func_800CB0E8")]
    pub fn edge_ray(&self, index: usize) -> Vec3 {
        self.edge_rays[index]
    }

    // ---- Frustum tests ----

    /// Whether the box from `min` to `max` may be visible: false if it
    /// lies wholly on the outer side of one of the four planes.
    ///
    /// For each plane the corner farthest inside is tested: the component
    /// of `min` where the normal's component is zero or positive, that of
    /// `max` otherwise. The corners are not ordered here: with `min` and
    /// `max` swapped in a component, the corner farthest outside is taken
    /// for it.
    #[doc(alias = "func_800CAA24")]
    pub fn box_is_visible(&self, min: &Vec3, max: &Vec3) -> bool {
        self.corners_inside_planes([min.x, min.y, min.z], [max.x, max.y, max.z])
    }

    /// As [`View::box_is_visible`], for a box with integer corners.
    #[doc(alias = "func_800CAB70")]
    pub fn short_box_is_visible(&self, min: &ShortVec3, max: &ShortVec3) -> bool {
        self.corners_inside_planes([min.x, min.y, min.z], [max.x, max.y, max.z])
    }

    /// The test of [`View::box_is_visible`] for corners of any component
    /// type that converts to `f32`.
    fn corners_inside_planes<T: Copy + Into<f32>>(&self, min: [T; 3], max: [T; 3]) -> bool {
        for plane in &self.planes {
            let normal = [plane.normal.x, plane.normal.y, plane.normal.z];
            let mut terms = normal;
            for axis in 0..3 {
                let corner = if normal[axis] >= 0.0 {
                    min[axis]
                } else {
                    max[axis]
                };
                terms[axis] *= corner.into();
            }
            if plane.distance + (terms[0] + terms[1] + terms[2]) >= 0.0 {
                return false;
            }
        }
        true
    }

    /// Whether the sphere may be visible: false if its centre lies
    /// `radius` or more on the outer side of one of the four planes. The
    /// centre is taken relative to the position the view holds now, and
    /// only the normals of the planes are used.
    #[doc(alias = "func_800CACEC")]
    pub fn sphere_is_visible(&self, center: &Vec3, radius: f32) -> bool {
        let delta = Vec3::new(
            center.x - self.position.x,
            center.y - self.position.y,
            center.z - self.position.z,
        );
        for plane in &self.planes {
            if radius <= vec3::dot(&delta, &plane.normal) {
                return false;
            }
        }
        true
    }

    /// Whether the point is inside or on all four planes.
    #[doc(alias = "func_800CAD9C")]
    pub fn point_is_visible(&self, x: f32, y: f32, z: f32) -> bool {
        self.planes.iter().all(|plane| {
            plane.normal.x * x + plane.normal.y * y + plane.normal.z * z + plane.distance <= 0.0
        })
    }

    /// Whether the point is below or on the top plane; the other planes
    /// are not tested.
    #[doc(alias = "func_800CAEA4")]
    pub fn point_is_below_top_plane(&self, x: f32, y: f32, z: f32) -> bool {
        let plane = &self.planes[PLANE_TOP];
        plane.normal.x * x + plane.normal.y * y + plane.normal.z * z + plane.distance <= 0.0
    }

    // ---- The perspective matrix ----

    /// Writes the perspective matrix of the lens to `out`, every element
    /// halved, and returns the perspective normalisation for the RSP
    /// (libultra's `guPerspectiveF` with a scale of 0.5 and limits of its
    /// own).
    ///
    /// The near distance is at least 1 and the far distance at least 100
    /// more. If the depth translation of the matrix, halved, would leave
    /// the range of ±32767 that a fixed-point matrix holds, the near
    /// distance is moved so that it is exactly at that limit.
    ///
    /// `out` stays an out-parameter: the matrix is stored before the
    /// normalisation's conversion, which can stop the console.
    ///
    /// # Panics
    ///
    /// Never for the distances a view holds in the game: the
    /// normalisation is at most `131072 / 102`. A NaN distance reaches the
    /// conversion with NaN, after `out` is written.
    #[doc(alias = "func_800CB124")]
    pub fn perspective(&self, out: &mut Mat4) -> u16 {
        let mut near = self.near;
        let mut far = self.far;
        if near < MIN_NEAR {
            near = MIN_NEAR;
        }
        if far < near + MIN_DEPTH_RANGE {
            far = near + MIN_DEPTH_RANGE;
        }
        let depth_translation = ((2.0 * near) * far) / (near - far);
        let limit = if (depth_translation * 0.5) > MAX_DEPTH_TRANSLATION {
            Some(MAX_DEPTH_TRANSLATION)
        } else if (depth_translation * 0.5) < -MAX_DEPTH_TRANSLATION {
            Some(-MAX_DEPTH_TRANSLATION)
        } else {
            None
        };
        if let Some(limit) = limit {
            near = ((-(limit / 0.5)) * far) / ((2.0 * far) - (limit / 0.5));
        }
        matrix::set_identity(out);
        out.rows[0][0] = self.cot_half_fov / self.aspect;
        out.rows[1][1] = self.cot_half_fov;
        out.rows[2][2] = (near + far) / (near - far);
        out.rows[2][3] = -1.0;
        out.rows[3][2] = ((near + near) * far) / (near - far);
        out.rows[3][3] = 0.0;
        for row in &mut out.rows {
            for element in row {
                *element *= 0.5;
            }
        }
        if (near + far) <= 2.0 {
            0xFFFF
        } else {
            // At most 131072 / 102 here (near is at least 1 and far at
            // least 101), so the conversion and the store into 16 bits
            // lose nothing.
            let normalisation = truncate_to_i32(PERSP_NORM_NUMERATOR / (near + far)) as u16;
            if normalisation == 0 { 1 } else { normalisation }
        }
    }
}

/// `value` truncated to steps of 1/500 and then to whole units.
fn whole_units_on_grid(value: f32) -> i32 {
    let steps = truncate_to_i32(value * GRID_STEPS_PER_UNIT);
    truncate_to_i32(steps as f32 / GRID_STEPS_PER_UNIT)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_view() -> View {
        // A view that looks down the negative z axis from the origin, with
        // planes at 45 degrees, without the sine table.
        let mut view = View::zeroed();
        let half = std::f32::consts::FRAC_1_SQRT_2;
        view.planes = [
            Plane {
                normal: Vec3::new(-half, 0.0, half),
                distance: 0.0,
            },
            Plane {
                normal: Vec3::new(half, 0.0, half),
                distance: 0.0,
            },
            Plane {
                normal: Vec3::new(0.0, half, half),
                distance: 0.0,
            },
            Plane {
                normal: Vec3::new(0.0, -half, half),
                distance: 0.0,
            },
        ];
        view.forward = Vec3::new(0.0, 0.0, -1.0);
        view
    }

    #[test]
    fn a_point_in_front_is_visible_and_one_behind_is_not() {
        let view = test_view();
        assert!(view.point_is_visible(0.0, 0.0, -10.0));
        assert!(!view.point_is_visible(0.0, 0.0, 10.0));
        // On a plane counts as visible.
        assert!(view.point_is_visible(0.0, 0.0, 0.0));
        // Above the top plane.
        assert!(!view.point_is_visible(0.0, 20.0, -10.0));
        assert!(!view.point_is_below_top_plane(0.0, 20.0, -10.0));
        // Left of the left plane, but below the top plane.
        assert!(!view.point_is_visible(-20.0, 0.0, -10.0));
        assert!(view.point_is_below_top_plane(-20.0, 0.0, -10.0));
    }

    #[test]
    fn a_box_is_culled_only_when_wholly_outside_one_plane() {
        let view = test_view();
        let visible = |min: [f32; 3], max: [f32; 3]| {
            view.box_is_visible(
                &Vec3::new(min[0], min[1], min[2]),
                &Vec3::new(max[0], max[1], max[2]),
            )
        };
        assert!(visible([-1.0, -1.0, -11.0], [1.0, 1.0, -9.0]));
        // Behind the camera: outside the left and the right plane.
        assert!(!visible([-1.0, -1.0, 9.0], [1.0, 1.0, 11.0]));
        // Straddles the left plane.
        assert!(visible([-12.0, -1.0, -11.0], [-9.0, 1.0, -9.0]));
        // Wholly left of it.
        assert!(!visible([-30.0, -1.0, -11.0], [-20.0, 1.0, -9.0]));
        // The integer box takes the same corners.
        let short = |min: [i16; 3], max: [i16; 3]| {
            view.short_box_is_visible(
                &ShortVec3::new(min[0], min[1], min[2]),
                &ShortVec3::new(max[0], max[1], max[2]),
            )
        };
        assert!(short([-1, -1, -11], [1, 1, -9]));
        assert!(!short([-30, -1, -11], [-20, 1, -9]));
        assert!(short([-12, -1, -11], [-9, 1, -9]));
    }

    #[test]
    fn a_sphere_is_culled_when_its_centre_is_a_radius_outside() {
        let mut view = test_view();
        view.position = Vec3::new(100.0, 0.0, 0.0);
        // Relative to the position: 10 in front.
        assert!(view.sphere_is_visible(&Vec3::new(100.0, 0.0, -10.0), 1.0));
        // 10 behind: about 7.07 outside the side planes.
        assert!(!view.sphere_is_visible(&Vec3::new(100.0, 0.0, 10.0), 7.0));
        assert!(view.sphere_is_visible(&Vec3::new(100.0, 0.0, 10.0), 7.5));
        // Exactly the radius outside is culled.
        assert!(!view.sphere_is_visible(&Vec3::new(100.0, 0.0, 0.0), 0.0));
    }

    #[test]
    fn the_grid_truncates_twice() {
        let mut view = View::zeroed();
        view.position = Vec3::new(1.9999, -1.9999, 70000.5);
        let mut out = IntVec3::new(9, 9, 9);
        view.position_on_grid(&mut out);
        assert_eq!(out, IntVec3::new(1, -1, 70000));
        let mut short = ShortVec3::new(9, 9, 9);
        view.position_on_grid_short(&mut short);
        // 70000 keeps its low 16 bits.
        assert_eq!(short, ShortVec3::new(1, -1, 70000i32 as i16));
    }

    #[test]
    #[should_panic(expected = "float-to-int")]
    fn a_position_beyond_the_grid_range_stops() {
        let mut view = View::zeroed();
        view.position = Vec3::new(0.0, 5.0e6, 0.0);
        let mut out = IntVec3::new(0, 0, 0);
        view.position_on_grid(&mut out);
    }

    #[test]
    fn move_towards_keeps_a_position_at_the_target() {
        let mut position = Vec3::new(3.0, 4.0, 0.0);
        move_towards(&mut position, &Vec3::ZERO, 2.5);
        assert_eq!(position, Vec3::new(1.5, 2.0, 0.0));
        let mut at_target = Vec3::new(1.0, 2.0, 3.0);
        move_towards(&mut at_target, &Vec3::new(1.0, 2.0, 3.0), 5.0);
        assert_eq!(at_target, Vec3::new(1.0, 2.0, 3.0));
    }

    #[test]
    fn the_perspective_matrix_is_halved_and_normalised() {
        let mut view = View::zeroed();
        view.near = 1.0;
        view.far = 10000.0;
        view.cot_half_fov = 2.0;
        view.aspect = 2.0;
        let mut out = Mat4::default();
        let normalisation = view.perspective(&mut out);
        assert_eq!(out.rows[0][0], 0.5);
        assert_eq!(out.rows[1][1], 1.0);
        assert_eq!(out.rows[2][3], -0.5);
        assert_eq!(out.rows[3][3], 0.0);
        assert_eq!(out.rows[2][2], ((1.0f32 + 10000.0) / (1.0 - 10000.0)) * 0.5);
        // 131072 / 10001 = 13.1.
        assert_eq!(normalisation, 13);
        // A near distance below 1 and a far distance too close are raised.
        view.near = -5.0;
        view.far = 0.0;
        let normalisation = view.perspective(&mut out);
        assert_eq!(out.rows[2][2], ((1.0f32 + 101.0) / (1.0 - 101.0)) * 0.5);
        // 131072 / 102 = 1285.02.
        assert_eq!(normalisation, 1285);
    }

    #[test]
    fn a_far_near_distance_is_moved_to_the_fixed_point_limit() {
        let mut view = View::zeroed();
        view.near = 50000.0;
        view.far = 60000.0;
        view.cot_half_fov = 1.0;
        view.aspect = 1.0;
        let mut out = Mat4::default();
        view.perspective(&mut out);
        // The halved depth translation is at the limit, up to rounding.
        assert!(
            (out.rows[3][2] + 32767.0).abs() < 0.01,
            "{}",
            out.rows[3][2]
        );
    }

    #[test]
    fn copy_from_copies_every_field() {
        let mut source = test_view();
        source.scale = 3.0;
        source.edge_rays[4] = Vec3::new(1.0, 2.0, 3.0);
        let mut copy = View::zeroed();
        copy.copy_from(&source);
        assert_eq!(copy, source);
    }
}
