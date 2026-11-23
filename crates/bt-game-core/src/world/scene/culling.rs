//! The cubes' culling for a frame's draw: which cubes of the grid lie in the
//! view (`func_800D3104`, `core2/1EAC810.c` part).
//!
//! Plan `g1/scene_draw.md`, F9 to F11 and the helper H4 (the rest of step
//! `rest_scene_draw`):
//!
//! | Original | Rust |
//! |---|---|
//! | `func_800D2F20` | [`far_distance`] (F9) |
//! | `func_800D2F44` | [`cube_is_visible`] (F10) |
//! | `func_800D3104` | [`collect_visible_cubes`] (F11, with `visible_span`, H4) |
//!
//! Original globals: `D_80125B00` is a float literal of the code (the square
//! root of two, in a rodata object of 16 bytes whose other three words are
//! alignment): the private constant `SQRT_2` (Q-4b1-18).
//!
//! Equivalence decisions:
//!
//! * The original's first parameter of `func_800D3104` is the display list
//!   (given on to the cubes' collection, which does not read it) and its
//!   second the grid (`D_80128410`): neither is ported, the grid is read
//!   through [`GridWorld::grid_layout`] (state) and the cubes through the
//!   service calls. The first parameter of `func_800D2F44` (the cube) is
//!   not used and not ported.
//! * The grid's cubes are walked by their id (`x + y * strides[0] + z *
//!   strides[1]`, the original's pointer arithmetic over the cubes), the
//!   sums in 32 bits (wrapping); the cube's world coordinates are the
//!   grid's lowest plus the span's (wrapping).
//! * A float difference stored in an integer is the truncation of
//!   [`truncate_to_i32`]: a value
//!   outside the `i32` range (the console stops the game) panics there.

use super::draw_lists::collect_cube_props;
use super::{SceneState, SceneWorld};
use crate::actors::framework::props::storage::prop_count;
use crate::actors::framework::world::{ActorWorld, ScreenEffectWorld};
use crate::subsystems::camera::ViewWorld;
use crate::world::spatial::{CubeRef, GridWorld};
use bt_core::math::float::truncate_to_i32;
use bt_core::math::scalar::{abs_f32, max_i32};
use bt_core::math::vec3::{self, IntVec3, Vec3};

/// `D_80125B00`: the square root of two, as the f32 the original's code
/// holds.
const SQRT_2: f32 = std::f32::consts::SQRT_2;

/// F9 \[fixed, 4b\]. Four times the cube's edge (a shift in 32 bits).
#[doc(alias = "func_800D2F20")]
pub fn far_distance<W: GridWorld>(world: &mut W) -> i32 {
    world.cube_size().wrapping_shl(2)
}

/// F10 \[fixed\]. Whether a cube is drawn: its centre within the view's
/// range (the view's scale times four cube diagonals), then the view's test
/// of the cube's box grown by 150 on each side. The view's scale is asked
/// first; the box is tested only for a cube in range.
#[doc(alias = "func_800D2F44")]
pub fn cube_is_visible<W: ViewWorld>(
    world: &mut W,
    coordinates: &IntVec3,
    cube_size: i32,
    camera: &Vec3,
) -> bool {
    let scale = world.view_scale();
    let half = cube_size / 2;
    let centre = |coordinate: i32| coordinate.wrapping_mul(cube_size).wrapping_add(half) as f32;
    let offset = Vec3 {
        x: centre(coordinates.x) - camera.x,
        y: centre(coordinates.y) - camera.y,
        z: centre(coordinates.z) - camera.z,
    };
    let radius = scale * 4.0 * (SQRT_2 * cube_size as f32);
    if radius * radius < offset.x * offset.x + offset.y * offset.y + offset.z * offset.z {
        return false;
    }
    let low = |coordinate: i32| coordinate.wrapping_mul(cube_size).wrapping_sub(150) as f32;
    let grown = cube_size.wrapping_add(300) as f32;
    let low = Vec3 {
        x: low(coordinates.x),
        y: low(coordinates.y),
        z: low(coordinates.z),
    };
    let high = Vec3 {
        x: low.x + grown,
        y: low.y + grown,
        z: low.z + grown,
    };
    world.box_is_visible(&low, &high)
}

/// The range of grid-relative cube coordinates the culling walks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CubeSpan {
    pub low: IntVec3,
    pub high: IntVec3,
}

/// The components of a vector as an array, to index them by axis.
fn components(v: &Vec3) -> [f32; 3] {
    [v.x, v.y, v.z]
}

fn int_components(v: &IntVec3) -> [i32; 3] {
    [v.x, v.y, v.z]
}

/// H4 \[preferred\]. The span around the camera's cube: the whole grid,
/// trimmed behind the camera along the view's dominant axis (not while a
/// reflection is drawn), then limited to the draw distance per axis. The
/// dominant axis is found with two strict comparisons (y takes over only if
/// larger than x, z only if larger than the larger of the two); for a
/// forward component below 0 the high end of that axis is the camera's
/// cube, otherwise the low end (one cube lower on the y axis, not below 0).
/// The distance clamp compares the view's scale times 4 (a float) with the
/// integer distance and stores the truncated float difference.
fn visible_span<W: ViewWorld + ScreenEffectWorld + GridWorld>(
    world: &mut W,
    camera: &Vec3,
) -> CubeSpan {
    let forward = components(&world.camera_forward());
    let mut cube = IntVec3 { x: 0, y: 0, z: 0 };
    world.clamped_cube_coordinates(&mut cube, camera);
    let layout = world.grid_layout();
    let mut relative = IntVec3 { x: 0, y: 0, z: 0 };
    vec3::subtract_int(&mut relative, &cube, &layout.min);
    let centre = int_components(&relative);
    let mut low = [0; 3];
    let mut high = [
        layout.dimensions.x.wrapping_sub(1),
        layout.dimensions.y.wrapping_sub(1),
        layout.dimensions.z.wrapping_sub(1),
    ];
    if !world.mirror_is_reflecting() {
        let mut axis = 0;
        let mut largest = abs_f32(forward[0]);
        let candidate = abs_f32(forward[1]);
        if largest < candidate {
            largest = candidate;
            axis = 1;
        }
        let candidate = abs_f32(forward[2]);
        if largest < candidate {
            axis = 2;
        }
        if forward[axis] < 0.0 {
            high[axis] = centre[axis];
        } else if axis == 1 {
            low[axis] = max_i32(0, centre[axis].wrapping_sub(1));
        } else {
            low[axis] = centre[axis];
        }
    }
    for axis in 0..3 {
        if world.view_scale() * 4.0 < centre[axis].wrapping_sub(low[axis]) as f32 {
            low[axis] = truncate_to_i32(centre[axis] as f32 - world.view_scale() * 4.0);
        }
        if world.view_scale() * 4.0 < high[axis].wrapping_sub(centre[axis]) as f32 {
            high[axis] = truncate_to_i32(centre[axis] as f32 + world.view_scale() * 4.0);
        }
    }
    CubeSpan {
        low: IntVec3 {
            x: low[0],
            y: low[1],
            z: low[2],
        },
        high: IntVec3 {
            x: high[0],
            y: high[1],
            z: high[2],
        },
    }
}

/// F11 \[fixed\]. Fills the draw lists from the cubes: clears the lists,
/// takes the span, collects the outside cube, then every cube of the span
/// that has props and is visible (x outermost, then y, then z, which is the
/// order the lists are filled in and decides the order of props at equal
/// distances).
///
/// # Panics
///
/// If a float difference of the span does not fit an `i32` (see
/// [`truncate_to_i32`]), or the cube prop array does not exist.
#[doc(alias = "func_800D3104")]
pub fn collect_visible_cubes<W>(world: &mut W)
where
    W: SceneState + SceneWorld + ViewWorld + ScreenEffectWorld + GridWorld + ActorWorld,
{
    world.scene_mut().clear_draw_lists();
    let camera = world.camera_position();
    let span = visible_span(world, &camera);
    collect_cube_props(world, CubeRef::OUTSIDE);
    let cube_size = world.cube_size();
    let layout = world.grid_layout();
    for x in span.low.x..=span.high.x {
        for y in span.low.y..=span.high.y {
            for z in span.low.z..=span.high.z {
                let id = x
                    .wrapping_add(y.wrapping_mul(layout.strides[0]))
                    .wrapping_add(layout.strides[1].wrapping_mul(z));
                let cube = CubeRef(id);
                let coordinates = IntVec3 {
                    x: layout.min.x.wrapping_add(x),
                    y: layout.min.y.wrapping_add(y),
                    z: layout.min.z.wrapping_add(z),
                };
                if prop_count(world.prop_range(cube)) != 0
                    && cube_is_visible(world, &coordinates, cube_size, &camera)
                {
                    collect_cube_props(world, cube);
                }
            }
        }
    }
}
