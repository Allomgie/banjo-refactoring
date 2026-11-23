//! The segment query against a collision list and the wrappers for a placed
//! model (`func_800AB0BC` and its neighbours, `core2/1E83B90.c`).
//!
//! Wave 4b's step K0-world (the level-0 core) ports [`segment_bounds`]
//! (`func_800AAFEC`, F9); step k1_world ports [`segment_hit`]
//! (`func_800AB0BC`, F10) with the helpers H2 (`corners_in_bounds`), H3
//! (`segment_crossing`) and H4 (`plane_weights`, which the sweep and the
//! sphere query of `sphere_query` use too). Step rest_spatial_collision_list
//! ports [`model_segment_hit`] (`func_800AB868`, F11) with the placed-model
//! helpers of all three wrappers (H5: `enter_model_space`,
//! `leave_model_space`) and the wrappers' bound [`ModelQueryWorld`].
//!
//! Original globals: the last hit (`D_80127938`, `D_8012795C`) is the
//! caller's [`LastHit`]; the list of cells the query walks (`D_801277A0`) is
//! the `Vec` of `CollisionList::cells_in_int_box`.
//!
//! Equivalence decisions:
//!
//! * The wrappers for a placed model work through the engine's matrix stack
//!   (`D_8007B4F0`, which `EngineWorld::matrix_stack_mut` hands out): the
//!   stack is reset to the identity and holds the model's inverse placement
//!   while the query's ends are moved, then its placement while the hit is
//!   moved back; the query itself runs on the model's own lists, which the
//!   world lends by their handles (`ModelQueryWorld`), with the last hit
//!   copied out of the state and stored back. A miss changes the stack and
//!   nothing else. A scale of 0 stops the original in the inverse scale (a
//!   division by 0); `enter_model_space` says so.
//! * The query shortens the segment after each accepted hit (`to` becomes the
//!   hit point, the box and the direction are made anew), so that later
//!   triangles are tested against the shorter segment and the nearest
//!   crossing wins. A triangle that lies in two cells is tested twice; the
//!   second time the segment ends on its plane, and a crossing at the end is
//!   not strictly between the ends (up to the rounding of the crossing point).
//! * The original divides by the plane's determinant without a test
//!   (`plane_weights` with `guard_zero` off). A zero determinant means a
//!   zero normal, which the plane tests have passed over before, so the
//!   division is not reached with one (assumption \[A\]: the weights of a
//!   degenerate triangle are never compared; the console's compare of a
//!   not-a-number weight would stop the game, the port's would not).

use super::collision_list::{CollisionList, LastHit, ModelGeometry, axes, vertex_of};
use super::{CollisionTriangle, PlacedModel, SpatialState, SurfaceFlags, TriangleHit};
use crate::actors::framework::world::{EngineWorld, ModelSectionRef, VertexBufferRef};
use bt_assets::model::VertexList;
use bt_core::math::float::{float_trap, truncate_to_i32};
use bt_core::math::matrix_stack::MatrixStack;
use bt_core::math::scalar::abs_f32;
use bt_core::math::vec3::{IntVec3, Vec3, cross, dot, normalize, set, subtract};

/// The whole-unit box of a segment and its direction.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SegmentBounds {
    /// The lowest corner, one unit below the segment's.
    pub low: IntVec3,
    /// The highest corner, one unit above the segment's.
    pub high: IntVec3,
    /// `to - from`.
    pub delta: Vec3,
}

/// F9 \[fixed; O6: returned\]. The box of a segment, one unit wider on each
/// side, and `to - from`. \[D\]: the original is declared `int` and returns
/// nothing; its callers read the outputs.
///
/// The ends are cut to whole units (towards 0) before the box is widened by
/// one in each direction (a wrapping step).
///
/// # Panics
///
/// With the console's floating-point exception if a coordinate is not a
/// number or does not fit an `i32`. The original has stored the axes before
/// it by then; its callers keep the boxes in locals (Q-4b1-6: no stopping
/// input as an entry).
#[doc(alias = "func_800AAFEC")]
pub fn segment_bounds(from: &Vec3, to: &Vec3) -> SegmentBounds {
    let (from_axes, to_axes) = ([from.x, from.y, from.z], [to.x, to.y, to.z]);
    let mut low = [0; 3];
    let mut high = [0; 3];
    for axis in 0..3 {
        if from_axes[axis] < to_axes[axis] {
            low[axis] = truncate_to_i32(from_axes[axis]);
            high[axis] = truncate_to_i32(to_axes[axis]);
        } else {
            low[axis] = truncate_to_i32(to_axes[axis]);
            high[axis] = truncate_to_i32(from_axes[axis]);
        }
        low[axis] = low[axis].wrapping_sub(1);
        high[axis] = high[axis].wrapping_add(1);
    }
    let mut delta = Vec3::ZERO;
    subtract(&mut delta, to, from);
    SegmentBounds {
        low: IntVec3::new(low[0], low[1], low[2]),
        high: IntVec3::new(high[0], high[1], high[2]),
        delta,
    }
}

/// F10 \[fixed\]. The nearest triangle a segment crosses from its front:
/// `to` becomes the hit point, `normal` the unit normal; the hit is
/// remembered in `last_hit` (nothing is remembered on a miss). Triangles
/// with a flag of `skip` are left out.
///
/// The segment is shortened after each accepted crossing, so a later
/// triangle must cross the shorter segment; the cells and their triangles
/// are walked once, in the list's order, with the cells of the first box.
///
/// # Panics
///
/// With the console's floating-point exception if an end does not fit an
/// `i32` (the start of the query, before anything is written; and the new
/// box after an accepted hit, whose point lies between the ends: it cannot
/// stop if the first did not). A triangle that names a vertex beyond the
/// vertex list panics too, as `corners_in_bounds` says.
#[doc(alias = "func_800AB0BC")]
pub fn segment_hit(
    last_hit: &mut LastHit,
    geometry: &ModelGeometry<'_>,
    from: &Vec3,
    to: &mut Vec3,
    normal: &mut Vec3,
    skip: SurfaceFlags,
) -> Option<TriangleHit> {
    let extent = geometry.vertices.draw_radius();
    let mut bounds = segment_bounds(from, to);
    // A segment outside the vertex list's extent misses the whole model.
    for (low, high) in [
        (bounds.low.x, bounds.high.x),
        (bounds.low.y, bounds.high.y),
        (bounds.low.z, bounds.high.z),
    ] {
        if high as f32 <= -extent || extent <= low as f32 {
            return None;
        }
    }
    let mut hit = None;
    for cell in geometry.list.cells_in_int_box(&bounds.low, &bounds.high) {
        for candidate in geometry.list.triangles_of(cell) {
            if candidate.triangle.flags.intersects(skip) {
                continue;
            }
            let Some(corners) = corners_in_bounds(geometry.vertices, &candidate.triangle, &bounds)
            else {
                continue;
            };
            let two_sided = candidate.triangle.flags.intersects(SurfaceFlags::TWO_SIDED);
            let Some((point, crossing_normal)) =
                segment_crossing(&corners, two_sided, from, to, &bounds.delta)
            else {
                continue;
            };
            hit = Some(candidate);
            *to = point;
            *normal = crossing_normal;
            bounds = segment_bounds(from, to);
        }
    }
    if hit.is_some() {
        normalize(normal);
    }
    last_hit.remember(hit.as_ref(), geometry.vertices);
    hit
}

/// The bound of the three wrappers for a placed model (`model_segment_hit`,
/// `model_sweep_hit`, `model_sphere_hit`): the state of `world::spatial`, the
/// engine's matrix stack and the two lists a placed model names.
///
/// `collision_list` and `vertex_list` are data of the asset cache, not calls
/// (plan `g1/manager.md`, which lists them as additions to `ModelWorld`; they
/// are declared here, on the wrappers' own bound, so that no other trait
/// changes: the world that implements `ModelWorld` implements these two over
/// the same cache).
pub trait ModelQueryWorld: SpatialState + EngineWorld {
    /// The collision list behind a model's collision section, parsed (data).
    fn collision_list(&self, section: ModelSectionRef) -> &CollisionList;
    /// The vertex list behind a vertex buffer (data).
    fn vertex_list(&self, vertices: VertexBufferRef) -> &VertexList;
}

/// F11 \[fixed, 4b\]. The segment query against a placed model: the segment
/// is moved into the model's space; on a hit the end, the remembered vertices
/// and the normal are moved back. A miss leaves `to` and the last hit as the
/// query left them (the end is only changed on a hit).
///
/// # Panics
///
/// As [`segment_hit`]; where the matrix stack's rotations panic (a model
/// rotation that is not a number or does not fit the angle conversion); and
/// for a scale of exactly 0 (see `enter_model_space`): the stack has been
/// changed by then, as the original's, and nothing else.
#[doc(alias = "func_800AB868")]
pub fn model_segment_hit<W: ModelQueryWorld>(
    world: &mut W,
    model: &PlacedModel<'_>,
    from: &Vec3,
    to: &mut Vec3,
    normal: &mut Vec3,
    skip: SurfaceFlags,
) -> Option<TriangleHit> {
    let (mut local_from, mut local_to) = (Vec3::default(), Vec3::default());
    let stack = world.matrix_stack_mut();
    enter_model_space(stack, model);
    stack.transform_point(&mut local_from, from);
    stack.transform_point(&mut local_to, to);
    let mut last_hit = world.spatial().last_hit;
    let geometry = ModelGeometry {
        list: world.collision_list(model.collision),
        vertices: world.vertex_list(model.vertices),
    };
    let hit = segment_hit(
        &mut last_hit,
        &geometry,
        &local_from,
        &mut local_to,
        normal,
        skip,
    );
    world.spatial_mut().last_hit = last_hit;
    if hit.is_some() {
        leave_model_space(world, model, &local_to, to, normal);
    }
    hit
}

/// H5 \[preferred\]. Puts a placed model's matrix on the stack as the
/// inverse of its placement (position, rotation, scale), from the identity:
/// the stack then moves world points into the model's space.
///
/// # Panics
///
/// With the console's floating-point exception for a scale of exactly 0: the
/// original divides 1 by the scale (the inverse scale) and stops there, after
/// it has reset the stack to the identity. (The plan says a scale of 0 gives
/// an infinite radius and no stop; the first division stops the game before
/// the radius is divided. `MatrixStack::apply_inverse_transform` itself
/// yields an infinite scale there; the guard is here, in the wrappers' own
/// file, and the finding is in the report.)
pub(super) fn enter_model_space(stack: &mut MatrixStack, model: &PlacedModel<'_>) {
    stack.reset_to_identity();
    if model.scale == 0.0 {
        float_trap(format_args!(
            "division of 1 by a model scale of 0 (the inverse placement)"
        ));
    }
    stack.apply_inverse_transform(
        Some(model.position),
        Some(model.rotation),
        model.scale,
        None,
    );
}

/// H5 \[preferred\]. The end of the three wrappers after a hit: the stack
/// takes the model's placement, `point` becomes `local_point` moved into the
/// world, the remembered vertices are moved into the world, and `normal` is
/// turned by the model's rotation alone (scale 1, no position).
pub(super) fn leave_model_space<W: ModelQueryWorld>(
    world: &mut W,
    model: &PlacedModel<'_>,
    local_point: &Vec3,
    point: &mut Vec3,
    normal: &mut Vec3,
) {
    let mut vertices = world.spatial().last_hit.vertices;
    let stack = world.matrix_stack_mut();
    leave_with(stack, model, local_point, point, &mut vertices, normal);
    world.spatial_mut().last_hit.vertices = vertices;
}

/// [`leave_model_space`] over a stack and the remembered vertices.
pub(super) fn leave_with(
    stack: &mut MatrixStack,
    model: &PlacedModel<'_>,
    local_point: &Vec3,
    point: &mut Vec3,
    vertices: &mut [Vec3; 3],
    normal: &mut Vec3,
) {
    stack.reset_to_identity();
    stack.apply_transform(
        Some(model.position),
        Some(model.rotation),
        model.scale,
        None,
    );
    stack.transform_point(point, local_point);
    for vertex in vertices.iter_mut() {
        let local = *vertex;
        stack.transform_point(vertex, &local);
    }
    stack.reset_to_identity();
    stack.apply_transform(None, Some(model.rotation), 1.0, None);
    let local = *normal;
    stack.transform_point(normal, &local);
}

/// H2 \[preferred\]. The three corners of a triangle as floats, or `None`
/// when all three lie on one side of the box on some axis (tested axis by
/// axis, x first, in whole units: the first axis that rejects ends the test).
///
/// # Panics
///
/// If the triangle names a vertex beyond the vertex list.
fn corners_in_bounds(
    vertices: &VertexList,
    triangle: &CollisionTriangle,
    bounds: &SegmentBounds,
) -> Option<[Vec3; 3]> {
    let positions = triangle
        .vertices
        .map(|index| vertex_of(vertices, index).position);
    let (low, high) = (
        [bounds.low.x, bounds.low.y, bounds.low.z],
        [bounds.high.x, bounds.high.y, bounds.high.z],
    );
    let mut corners = [[0.0; 3]; 3];
    for axis in 0..3 {
        let c = positions.map(|position| i32::from(position[axis]));
        if c.iter().all(|&value| value < low[axis]) || c.iter().all(|&value| high[axis] < value) {
            return None;
        }
        for (corner, &value) in corners.iter_mut().zip(&c) {
            corner[axis] = value as f32;
        }
    }
    Some(corners.map(|[x, y, z]| Vec3 { x, y, z }))
}

/// H3 \[preferred\]. Where the segment crosses a triangle from its front:
/// the point and the normal turned to the start (not normalised; scaled
/// down by 1e-5 when a component beyond 100000 would make the products
/// large).
///
/// No crossing when both ends lie on one side of the plane (zero counts for
/// both sides), when the segment runs along the normal (`normal . delta` not
/// below 0 after a two-sided triangle's normal was turned to the start), when
/// the crossing is not strictly between the ends, or when its weights fall
/// outside the triangle (the edges count).
#[allow(clippy::manual_range_contains)] // the original's comparisons as written
fn segment_crossing(
    corners: &[Vec3; 3],
    two_sided: bool,
    from: &Vec3,
    to: &Vec3,
    delta: &Vec3,
) -> Option<(Vec3, Vec3)> {
    let mut edge_ab = Vec3::ZERO;
    let mut edge_ac = Vec3::ZERO;
    subtract(&mut edge_ab, &corners[1], &corners[0]);
    subtract(&mut edge_ac, &corners[2], &corners[0]);
    let mut normal = Vec3::ZERO;
    cross(&mut normal, &edge_ab, &edge_ac);
    if abs_f32(normal.x) > 100_000.0
        || abs_f32(normal.y) > 100_000.0
        || abs_f32(normal.z) > 100_000.0
    {
        normal.x *= 0.00001;
        normal.y *= 0.00001;
        normal.z *= 0.00001;
    }
    let mut start_side = Vec3::ZERO;
    let mut end_side = Vec3::ZERO;
    subtract(&mut start_side, from, &corners[0]);
    subtract(&mut end_side, to, &corners[0]);
    let start_distance = dot(&start_side, &normal);
    let end_distance = dot(&end_side, &normal);
    if start_distance >= 0.0 && end_distance >= 0.0 {
        return None;
    }
    if start_distance <= 0.0 && end_distance <= 0.0 {
        return None;
    }
    // A two-sided triangle seen from behind faces the start.
    if two_sided && start_distance < 0.0 {
        normal.x = -normal.x;
        normal.y = -normal.y;
        normal.z = -normal.z;
    }
    let plane_offset = -dot(&corners[0], &normal);
    let along = dot(&normal, delta);
    if along >= 0.0 {
        return None;
    }
    let fraction = -(dot(&normal, from) + plane_offset) / along;
    if fraction <= 0.0 || 1.0 <= fraction {
        return None;
    }
    let mut point = Vec3::ZERO;
    set(
        &mut point,
        from.x + delta.x * fraction,
        from.y + delta.y * fraction,
        from.z + delta.z * fraction,
    );
    let (u, v) = plane_weights(&point, &corners[0], &edge_ab, &edge_ac, &normal, false)?;
    if u < 0.0 || 1.0 < u {
        return None;
    }
    if v < 0.0 || 1.0 < v || 1.0 < u + v {
        return None;
    }
    Some((point, normal))
}

/// H4 \[preferred\]. The two barycentric weights of a point of a triangle's
/// plane, worked out in the plane without the normal's largest axis (x
/// against y with a strict comparison, then z against the winner, strict;
/// the other two axes follow in cyclic order): the weight of the first edge,
/// then of the second. `None` when the determinant is 0 and `guard_zero` asks
/// for the test; without it the division goes on (an infinity or a
/// not-a-number, as the original's).
pub(super) fn plane_weights(
    point: &Vec3,
    corner: &Vec3,
    edge_ab: &Vec3,
    edge_ac: &Vec3,
    normal: &Vec3,
    guard_zero: bool,
) -> Option<(f32, f32)> {
    let normal = axes(normal);
    let mut dropped = if abs_f32(normal[0]) > abs_f32(normal[1]) {
        0
    } else {
        1
    };
    if abs_f32(normal[2]) > abs_f32(normal[dropped]) {
        dropped = 2;
    }
    let (point, corner, edge_ab, edge_ac) =
        (axes(point), axes(corner), axes(edge_ab), axes(edge_ac));
    let along = |axis: usize| [point[axis] - corner[axis], edge_ab[axis], edge_ac[axis]];
    let first = along((dropped + 1) % 3);
    let second = along((dropped + 2) % 3);
    let determinant = first[1] * second[2] - second[1] * first[2];
    if guard_zero && determinant == 0.0 {
        return None;
    }
    let inverse = 1.0 / determinant;
    let u = (first[0] * second[2] - second[0] * first[2]) * inverse;
    let v = (first[1] * second[0] - second[1] * first[0]) * inverse;
    Some((u, v))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::spatial::collision_list::CollisionList;
    use crate::world::spatial::collision_list::test_support::{one_cell, triangle, v, vertex_list};

    fn placed<'a>(position: &'a Vec3, rotation: &'a Vec3, scale: f32) -> PlacedModel<'a> {
        PlacedModel {
            collision: ModelSectionRef(0),
            vertices: VertexBufferRef(0),
            position,
            rotation,
            scale,
        }
    }

    #[test]
    fn a_placed_model_moves_points_into_its_space_and_back() {
        let (position, rotation) = (v(100.0, 20.0, -5.0), Vec3::ZERO);
        let model = placed(&position, &rotation, 2.0);
        let mut stack = MatrixStack::new();
        enter_model_space(&mut stack, &model);
        let mut local = Vec3::ZERO;
        stack.transform_point(&mut local, &v(104.0, 22.0, -1.0));
        assert_eq!(local, v(2.0, 1.0, 2.0));
        let (mut point, mut vertices, mut normal) =
            (Vec3::ZERO, [v(1.0, 0.0, 0.0); 3], v(0.0, 1.0, 0.0));
        vertices[2] = v(0.0, 0.0, 3.0);
        leave_with(
            &mut stack,
            &model,
            &local,
            &mut point,
            &mut vertices,
            &mut normal,
        );
        assert_eq!(point, v(104.0, 22.0, -1.0));
        // The vertices go through the placement (scale 2 and the position).
        assert_eq!(vertices[0], v(102.0, 20.0, -5.0));
        assert_eq!(vertices[2], v(100.0, 20.0, 1.0));
        // The normal is turned by the rotation alone: no scale, no position.
        assert_eq!(normal, v(0.0, 1.0, 0.0));
    }

    /// A triangle in the plane y = 0 whose normal points up: the corners
    /// (0,0,0), (0,0,10) and (10,0,0).
    fn floor() -> (CollisionList, VertexList) {
        (
            one_cell(vec![triangle([0, 1, 2], 0)]),
            vertex_list(&[[0, 0, 0], [0, 0, 10], [10, 0, 0]], 1000),
        )
    }

    fn query(
        geometry: &(CollisionList, VertexList),
        from: Vec3,
        to: Vec3,
        skip: u32,
    ) -> (Option<TriangleHit>, Vec3, Vec3, LastHit) {
        let (mut to, mut normal, mut last) = (to, Vec3::ZERO, LastHit::default());
        let model = ModelGeometry {
            list: &geometry.0,
            vertices: &geometry.1,
        };
        let hit = segment_hit(
            &mut last,
            &model,
            &from,
            &mut to,
            &mut normal,
            SurfaceFlags(skip),
        );
        (hit, to, normal, last)
    }

    #[test]
    fn a_segment_crossing_the_front_hits_and_ends_at_the_crossing() {
        let (hit, to, normal, last) = query(&floor(), v(2.0, 5.0, 2.0), v(2.0, -5.0, 2.0), 0);
        assert_eq!(hit.map(|h| h.index), Some(0));
        assert_eq!(to, v(2.0, 0.0, 2.0));
        assert_eq!(normal, v(0.0, 1.0, 0.0));
        assert_eq!(last.vertices[2], v(10.0, 0.0, 0.0));
    }

    #[test]
    fn a_segment_from_behind_misses_unless_the_triangle_is_two_sided() {
        let from = v(2.0, -5.0, 2.0);
        let to = v(2.0, 5.0, 2.0);
        let (hit, end, normal, last) = query(&floor(), from, to, 0);
        assert_eq!(
            (hit, end, normal, last),
            (None, to, Vec3::ZERO, LastHit::default())
        );
        let two_sided = (
            one_cell(vec![triangle([0, 1, 2], SurfaceFlags::TWO_SIDED.0)]),
            floor().1,
        );
        let (hit, end, normal, _) = query(&two_sided, from, to, 0);
        assert!(hit.is_some());
        assert_eq!(end, v(2.0, 0.0, 2.0));
        assert_eq!(normal, v(0.0, -1.0, 0.0));
    }

    #[test]
    fn an_end_on_the_plane_is_not_a_crossing() {
        let (hit, ..) = query(&floor(), v(2.0, 5.0, 2.0), v(2.0, 0.0, 2.0), 0);
        assert!(hit.is_none());
    }

    #[test]
    fn the_edges_and_the_corners_of_the_triangle_count() {
        for (x, z) in [(0.0, 0.0), (5.0, 5.0), (0.0, 10.0), (10.0, 0.0), (0.0, 4.0)] {
            let (hit, ..) = query(&floor(), v(x, 5.0, z), v(x, -5.0, z), 0);
            assert!(hit.is_some(), "({x}, {z})");
        }
        for (x, z) in [(5.1, 5.1), (-0.1, 4.0), (4.0, -0.1)] {
            let (hit, ..) = query(&floor(), v(x, 5.0, z), v(x, -5.0, z), 0);
            assert!(hit.is_none(), "({x}, {z})");
        }
    }

    #[test]
    fn the_nearest_triangle_wins_in_either_order() {
        let vertices = vertex_list(
            &[
                [0, 0, 0],
                [0, 0, 10],
                [10, 0, 0],
                [0, -3, 0],
                [0, -3, 10],
                [10, -3, 0],
            ],
            1000,
        );
        for order in [[0, 1], [1, 0]] {
            let triangles = order
                .map(|i| triangle([3 * i, 3 * i + 1, 3 * i + 2], 0))
                .to_vec();
            let (hit, to, ..) = query(
                &(one_cell(triangles.clone()), vertices.clone()),
                v(2.0, 4.0, 2.0),
                v(2.0, -12.0, 2.0),
                0,
            );
            // The far triangle first: the segment ends at y = -3, and the near
            // triangle then crosses the shortened segment (about y = 0).
            assert!(to.y.abs() < 1e-5, "order {order:?}: {to:?}");
            assert_eq!(hit.unwrap().triangle.vertices[0], 0);
        }
    }

    #[test]
    fn a_skipped_flag_leaves_the_triangle_out() {
        let geometry = (one_cell(vec![triangle([0, 1, 2], 0x20)]), floor().1);
        let (from, to) = (v(2.0, 5.0, 2.0), v(2.0, -5.0, 2.0));
        assert!(query(&geometry, from, to, 0x20).0.is_none());
        assert!(query(&geometry, from, to, 0x10).0.is_some());
    }

    #[test]
    fn a_segment_outside_the_extent_misses_the_whole_model() {
        // A triangle around x = 100 to 110: the box of the segment at x = 101
        // starts at 100, which the extent 100 excludes (strictly) and 101 does not.
        let vertices = |extent| vertex_list(&[[100, 0, 0], [100, 0, 10], [110, 0, 0]], extent);
        let (from, to) = (v(101.0, 5.0, 2.0), v(101.0, -5.0, 2.0));
        let list = one_cell(vec![triangle([0, 1, 2], 0)]);
        assert!(
            query(&(list.clone(), vertices(100)), from, to, 0)
                .0
                .is_none()
        );
        assert!(query(&(list, vertices(101)), from, to, 0).0.is_some());
        // The same at the negative end: the box ends at -100.
        let vertices = |extent| vertex_list(&[[-110, 0, 0], [-110, 0, 10], [-90, 0, 0]], extent);
        let (from, to) = (v(-101.0, 5.0, 2.0), v(-101.0, -5.0, 2.0));
        let list = one_cell(vec![triangle([0, 1, 2], 0)]);
        assert!(
            query(&(list.clone(), vertices(100)), from, to, 0)
                .0
                .is_none()
        );
        assert!(query(&(list, vertices(101)), from, to, 0).0.is_some());
    }

    #[test]
    fn a_miss_leaves_the_last_hit_alone() {
        let (_, _, _, last) = query(&floor(), v(50.0, 5.0, 50.0), v(50.0, -5.0, 50.0), 0);
        assert_eq!(last, LastHit::default());
    }

    #[test]
    #[should_panic(expected = "floating-point exception")]
    fn an_end_beyond_the_integers_stops_before_anything_is_written() {
        let _ = query(&floor(), v(0.0, 3.0e9, 0.0), v(0.0, 0.0, 0.0), 0);
    }

    #[test]
    #[should_panic(expected = "a triangle names a vertex beyond the vertex list")]
    fn a_vertex_beyond_the_list_panics() {
        let geometry = (one_cell(vec![triangle([0, 1, 9], 0)]), floor().1);
        let _ = query(&geometry, v(2.0, 5.0, 2.0), v(2.0, -5.0, 2.0), 0);
    }

    #[test]
    fn the_weights_of_a_point_in_the_plane() {
        let (corner, ab, ac) = (v(0.0, 0.0, 0.0), v(0.0, 0.0, 8.0), v(8.0, 0.0, 0.0));
        let up = v(0.0, 64.0, 0.0);
        let weights = plane_weights(&v(2.0, 0.0, 4.0), &corner, &ab, &ac, &up, false);
        assert_eq!(weights, Some((0.5, 0.25)));
        // A flat triangle (a zero determinant): the guard passes it over.
        let flat = v(0.0, 0.0, 0.0);
        assert_eq!(
            plane_weights(&v(1.0, 0.0, 1.0), &corner, &flat, &flat, &up, true),
            None
        );
        let (u, v) = plane_weights(&v(1.0, 0.0, 1.0), &corner, &flat, &flat, &up, false).unwrap();
        assert!(u.is_nan() && v.is_nan());
    }

    #[test]
    fn the_box_is_one_unit_wider_than_the_cut_ends() {
        let from = Vec3 {
            x: 3.9,
            y: -2.5,
            z: 0.0,
        };
        let to = Vec3 {
            x: -1.5,
            y: 7.0,
            z: 0.0,
        };
        let bounds = segment_bounds(&from, &to);
        assert_eq!(bounds.low, IntVec3::new(-2, -3, -1));
        assert_eq!(bounds.high, IntVec3::new(4, 8, 1));
        assert_eq!(
            bounds.delta,
            Vec3 {
                x: -5.4,
                y: 9.5,
                z: 0.0
            }
        );
    }

    #[test]
    fn equal_ends_take_the_second_one_as_the_lower() {
        let point = Vec3 {
            x: 5.0,
            y: 5.0,
            z: 5.0,
        };
        let bounds = segment_bounds(&point, &point);
        assert_eq!(bounds.low, IntVec3::new(4, 4, 4));
        assert_eq!(bounds.high, IntVec3::new(6, 6, 6));
    }

    #[test]
    #[should_panic(expected = "floating-point exception")]
    fn an_end_beyond_the_integers_stops_like_the_console() {
        let far = Vec3 {
            x: 3.0e9,
            y: 0.0,
            z: 0.0,
        };
        let _ = segment_bounds(&Vec3::ZERO, &far);
    }
}
