//! The sweep and sphere queries against a collision list
//! (`func_800AC978` and its neighbours, `core2/1E83B90.c`).
//!
//! Wave 4b's step K0-world (the level-0 core) ports [`swept_bounds`]
//! (`func_800ABC58`, F12); step k1_world ports the record
//! [`SweepCandidate`] (T7), [`gather_sweep_candidates`] (`func_800ABCE0`,
//! F13), [`sphere_touches`] (`func_800AC100`, F14), [`sweep_hit`]
//! (`func_800AC638`, F15) and [`sphere_hit`] (`func_800AC978`, F17) with
//! the helpers H6 (`sphere_touches_rim`) and H7 (`sphere_touch_normal`).
//! Step rest_spatial_collision_list ports the sweep against a placed model
//! ([`model_sweep_hit`], `func_800AC848`, F16) and the sphere against one
//! ([`model_sphere_hit`], `func_800AD1AC`, F18), which share the placed-model
//! helpers of `segment_query`.
//!
//! `func_800AB980`, `func_800AB9D0`, `func_800ABB34` and `func_800ABC0C`
//! maintain the chunk list `D_8012798C` that holds the sweep's candidates (the
//! plan's C10): a linked list of heap blocks of 15, then 50 candidates, grown
//! one block at a time and walked by cursor. The port keeps the candidates in
//! a `Vec` (D-20, Q-4b1-16), so the four functions have no item: the first
//! allocates the list (`Vec::new`), the second frees it (the drop), the third
//! advances the writing cursor and allocates the next block when the block is
//! full (`Vec::push`), the fourth advances the reading cursor to the next
//! block (the slice's iteration).
//!
//! Equivalence decisions:
//!
//! * The sweep keeps its candidates in a `Vec` that [`gather_sweep_candidates`]
//!   returns and [`sphere_touches`] reads, where the original passes the end
//!   pointer of the chunk list. The original writes a triangle's data into
//!   the next free slot before it knows whether the triangle is a candidate
//!   (the slot is overwritten by the next triangle); the port builds a
//!   candidate and keeps it only when it passes: the same list, since nothing
//!   reads the slot behind the end.
//! * The sweep's sphere test ([`sphere_touches`]) and the sphere query
//!   ([`sphere_hit`]) share the face test of
//!   `plane_weights` of `segment_query` and the corner and edge test
//!   `sphere_touches_rim`; they differ in the determinant's guard (the
//!   sweep's test passes a zero determinant over, the sphere query divides),
//!   in where the normal's sum goes and in the half unit the sweep's gather
//!   adds to the radius.
//! * `func_800ABB34` allocates the next block of the chunk list (50 more
//!   candidates) as soon as the first is full, when the fifteenth candidate
//!   is stored, not only when a sixteenth follows. The port's `Vec` grows
//!   without blocks: the list of candidates is the same.

use super::collision_list::{LastHit, ModelGeometry, axes, vertex_of};
use super::segment_query::{ModelQueryWorld, enter_model_space, leave_model_space, plane_weights};
use super::{PlacedModel, SurfaceFlags, TriangleHit};
use bt_assets::model::VertexList;
use bt_core::math::scalar::abs_f32;
use bt_core::math::vec3::{
    ShortVec3, Vec3, add_assign, clear, copy, cross, dot, length_squared, normalize,
    normalize_into, short_to_float, subtract,
};

/// T7 \[fixed\]. A triangle a sweep may touch (the original's 0x4C-byte
/// entry of the chunk list `D_8012798C`, which a `Vec` replaces, D-20).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SweepCandidate {
    /// The first corner to the second.
    pub edge_ab: Vec3,
    /// The first corner to the third.
    pub edge_ac: Vec3,
    /// The unit normal, turned to the sweep's start for a two-sided triangle.
    pub normal: Vec3,
    /// The triangle and its place in the list.
    pub hit: TriangleHit,
    /// The corners as floats.
    pub corners: [Vec3; 3],
}

/// F12 \[fixed; O6: returned\]. The box of a segment grown by a radius: the
/// lower of the two ends less the radius, the higher plus it, per axis (equal
/// ends count as the second end being the lower). \[D\]: the original is
/// declared without a result and returns nothing.
#[doc(alias = "func_800ABC58")]
pub fn swept_bounds(from: &Vec3, to: &Vec3, radius: f32) -> (Vec3, Vec3) {
    let (from_axes, to_axes) = ([from.x, from.y, from.z], [to.x, to.y, to.z]);
    let mut low = [0.0; 3];
    let mut high = [0.0; 3];
    for axis in 0..3 {
        if from_axes[axis] < to_axes[axis] {
            low[axis] = from_axes[axis];
            high[axis] = to_axes[axis];
        } else {
            low[axis] = to_axes[axis];
            high[axis] = from_axes[axis];
        }
        low[axis] -= radius;
        high[axis] += radius;
    }
    (
        Vec3 {
            x: low[0],
            y: low[1],
            z: low[2],
        },
        Vec3 {
            x: high[0],
            y: high[1],
            z: high[2],
        },
    )
}

/// F13 \[fixed; O6: the flag and the end pointer become the list\]. The
/// triangles near a swept sphere that do not face along its direction, in
/// the cells' order (a triangle in two cells comes twice). Empty when the
/// box misses the model's extent. `radius` is the sphere's radius as the
/// caller grows it (the sweep adds half a unit).
///
/// A triangle is left out when its flags meet `skip`, when its box misses the
/// box of the swept sphere, or when its normal (turned to `from` for a
/// two-sided triangle) has a positive product with `direction`.
///
/// # Panics
///
/// With the console's floating-point exception if the swept box does not fit
/// the 32-bit integers (nothing is returned then), and for a triangle that
/// names a vertex beyond the vertex list.
#[doc(alias = "func_800ABCE0")]
pub fn gather_sweep_candidates(
    geometry: &ModelGeometry<'_>,
    from: &Vec3,
    to: &Vec3,
    direction: &Vec3,
    radius: f32,
    skip: SurfaceFlags,
) -> Vec<SweepCandidate> {
    let (low, high) = swept_bounds(from, to, radius);
    let extent = geometry.vertices.draw_radius();
    let (low_axes, high_axes) = (axes(&low), axes(&high));
    for axis in 0..3 {
        if high_axes[axis] <= -extent || extent <= low_axes[axis] {
            return Vec::new();
        }
    }
    let mut candidates = Vec::new();
    for cell in geometry.list.cells_in_box(&low, &high) {
        for hit in geometry.list.triangles_of(cell) {
            if hit.triangle.flags.intersects(skip) {
                continue;
            }
            let corners = float_corners(geometry.vertices, &hit.triangle.vertices);
            if !boxes_meet(&corners, &low_axes, &high_axes) {
                continue;
            }
            let mut edge_ab = Vec3::ZERO;
            let mut edge_ac = Vec3::ZERO;
            subtract(&mut edge_ab, &corners[1], &corners[0]);
            subtract(&mut edge_ac, &corners[2], &corners[0]);
            let mut normal = Vec3::ZERO;
            cross(&mut normal, &edge_ab, &edge_ac);
            normalize(&mut normal);
            if hit.triangle.flags.intersects(SurfaceFlags::TWO_SIDED) {
                let mut to_start = Vec3::ZERO;
                subtract(&mut to_start, from, &corners[0]);
                if dot(&to_start, &normal) < 0.0 {
                    normal = negated(&normal);
                }
            }
            if dot(&normal, direction) > 0.0 {
                continue;
            }
            candidates.push(SweepCandidate {
                edge_ab,
                edge_ac,
                normal,
                hit,
                corners,
            });
        }
    }
    candidates
}

/// The three corners of a triangle as floats.
///
/// # Panics
///
/// If a corner names a vertex beyond the vertex list.
fn float_corners(vertices: &VertexList, indices: &[u16; 3]) -> [Vec3; 3] {
    indices.map(|index| {
        let position = vertex_of(vertices, index).position;
        let mut corner = Vec3::ZERO;
        short_to_float(
            &mut corner,
            &ShortVec3::new(position[0], position[1], position[2]),
        );
        corner
    })
}

/// Whether the box of three corners meets a box (the edges count as meeting),
/// tested axis by axis, x first.
fn boxes_meet(corners: &[Vec3; 3], low: &[f32; 3], high: &[f32; 3]) -> bool {
    let corner_axes = corners.map(|corner| axes(&corner));
    for axis in 0..3 {
        let mut smallest = corner_axes[0][axis];
        let mut largest = corner_axes[0][axis];
        for corner in &corner_axes[1..] {
            if corner[axis] < smallest {
                smallest = corner[axis];
            }
            if largest < corner[axis] {
                largest = corner[axis];
            }
        }
        if high[axis] < smallest || largest < low[axis] {
            return false;
        }
    }
    true
}

/// A vector with each component negated.
fn negated(vector: &Vec3) -> Vec3 {
    Vec3 {
        x: -vector.x,
        y: -vector.y,
        z: -vector.z,
    }
}

/// F14 \[fixed\]. The last candidate a sphere touches (its index in the
/// list); `normal` is zeroed and then gets the sum of the touched
/// triangles' normals (not normalised: [`sweep_hit`] normalises its copy).
///
/// A candidate is touched when the sphere's centre is nearer to its plane than
/// `radius - 0.5` (not touching at equal), and either the centre's projection
/// lies in the triangle (the edges count; a triangle whose plane
/// determinant is 0 is passed over), or a corner is nearer than the
/// radius, or an edge's closest point is (`sphere_touches_rim`).
#[allow(clippy::manual_range_contains)] // the original's comparisons as written
#[doc(alias = "func_800AC100")]
pub fn sphere_touches(
    candidates: &[SweepCandidate],
    centre: &Vec3,
    radius: f32,
    normal: &mut Vec3,
) -> Option<usize> {
    let mut hit = None;
    let radius_squared = radius * radius;
    clear(normal);
    for (index, candidate) in candidates.iter().enumerate() {
        let mut to_corner = Vec3::ZERO;
        subtract(&mut to_corner, centre, &candidate.corners[0]);
        let plane_distance = dot(&to_corner, &candidate.normal);
        if radius - 0.5 <= abs_f32(plane_distance) {
            continue;
        }
        let projected = Vec3 {
            x: centre.x - candidate.normal.x * plane_distance,
            y: centre.y - candidate.normal.y * plane_distance,
            z: centre.z - candidate.normal.z * plane_distance,
        };
        let Some((u, v)) = plane_weights(
            &projected,
            &candidate.corners[0],
            &candidate.edge_ab,
            &candidate.edge_ac,
            &candidate.normal,
            true,
        ) else {
            continue;
        };
        let inside = u >= 0.0 && u <= 1.0 && v >= 0.0 && v <= 1.0 && u + v <= 1.0;
        if inside || sphere_touches_rim(centre, radius_squared, &candidate.corners) {
            hit = Some(index);
            add_assign(normal, &candidate.normal);
        }
    }
    hit
}

/// H6 \[preferred; shared by F14 and F17\]. Whether a sphere whose centre
/// projects outside a triangle touches one of its corners or edges
/// (corners first, then edges, each in the order 0, 1, 2): a corner nearer than
/// the radius, or an edge whose closest point to the centre (inside the edge,
/// the ends counting) is. The corners' distances are worked out before the
/// edges are looked at.
fn sphere_touches_rim(centre: &Vec3, radius_squared: f32, corners: &[Vec3; 3]) -> bool {
    let mut to_corner = [Vec3::ZERO; 3];
    for (to, corner) in to_corner.iter_mut().zip(corners) {
        subtract(to, centre, corner);
        if length_squared(to) < radius_squared {
            return true;
        }
    }
    for i in 0..3 {
        let mut edge = Vec3::ZERO;
        subtract(&mut edge, &corners[(i + 1) % 3], &corners[i]);
        let edge_length_squared = length_squared(&edge);
        normalize(&mut edge);
        let along = dot(&edge, &to_corner[i]);
        if along >= 0.0 && along * along <= edge_length_squared {
            let closest = Vec3 {
                x: to_corner[i].x - edge.x * along,
                y: to_corner[i].y - edge.y * along,
                z: to_corner[i].z - edge.z * along,
            };
            if length_squared(&closest) < radius_squared {
                return true;
            }
        }
    }
    false
}

/// F15 \[fixed; O6: the flag and the end pointer become the list\]. A sphere
/// moved along a segment: `None` unless it touches something at the end; else
/// `to` becomes the last free position found by `steps` bisections (the
/// start if none), `normal` the unit normal of the last touch, and the
/// triangle of that touch is remembered in `last_hit` and returned.
///
/// The candidates are those of the sphere grown by half a unit; the touches
/// are tested with `radius` itself. The last touch found is the one of the
/// end or of the last midpoint that touched, not the first triangle along
/// the way. With no step the sphere is put back to `from`.
///
/// # Panics
///
/// As [`gather_sweep_candidates`]; nothing is written then.
#[allow(clippy::too_many_arguments)] // the original's eight arguments
#[doc(alias = "func_800AC638")]
pub fn sweep_hit(
    last_hit: &mut LastHit,
    geometry: &ModelGeometry<'_>,
    from: &Vec3,
    to: &mut Vec3,
    radius: f32,
    normal: &mut Vec3,
    steps: i32,
    skip: SurfaceFlags,
) -> Option<TriangleHit> {
    let mut direction = Vec3::ZERO;
    subtract(&mut direction, to, from);
    let candidates = gather_sweep_candidates(geometry, from, to, &direction, radius + 0.5, skip);
    if candidates.is_empty() {
        return None;
    }
    let mut touched_normal = Vec3::ZERO;
    let mut hit = sphere_touches(&candidates, to, radius, &mut touched_normal)?;
    copy(normal, &touched_normal);
    let mut delta = Vec3::ZERO;
    subtract(&mut delta, to, from);
    copy(to, from);
    let mut low = 0.0_f32;
    let mut high = 1.0_f32;
    for _ in 0..steps {
        let middle = (low + high) * 0.5;
        let position = Vec3 {
            x: from.x + delta.x * middle,
            y: from.y + delta.y * middle,
            z: from.z + delta.z * middle,
        };
        if let Some(touched) = sphere_touches(&candidates, &position, radius, &mut touched_normal) {
            high = middle;
            hit = touched;
            copy(normal, &touched_normal);
        } else {
            low = middle;
            copy(to, &position);
        }
    }
    normalize(normal);
    let touched = candidates[hit].hit;
    last_hit.remember(Some(&touched), geometry.vertices);
    Some(touched)
}

/// F17 \[fixed\]. The last triangle a sphere at rest touches; on a hit
/// `normal` gets the normalised sum of the touched triangles' normals (each
/// turned to the centre when two-sided); the hit is remembered in `last_hit`.
///
/// A triangle is looked at when its flags miss `skip` and its box meets the
/// box of the sphere grown by half a unit; a degenerate triangle (a zero
/// normal) is passed over.
///
/// # Panics
///
/// With the console's floating-point exception if the box does not fit the
/// 32-bit integers (nothing is written then), and for a triangle that names a
/// vertex beyond the vertex list.
#[doc(alias = "func_800AC978")]
pub fn sphere_hit(
    last_hit: &mut LastHit,
    geometry: &ModelGeometry<'_>,
    centre: &Vec3,
    radius: f32,
    normal: &mut Vec3,
    skip: SurfaceFlags,
) -> Option<TriangleHit> {
    let low = Vec3 {
        x: centre.x - (radius + 0.5),
        y: centre.y - (radius + 0.5),
        z: centre.z - (radius + 0.5),
    };
    let high = Vec3 {
        x: centre.x + (radius + 0.5),
        y: centre.y + (radius + 0.5),
        z: centre.z + (radius + 0.5),
    };
    let extent = geometry.vertices.draw_radius();
    let (low_axes, high_axes) = (axes(&low), axes(&high));
    for axis in 0..3 {
        if high_axes[axis] <= -extent || extent <= low_axes[axis] {
            return None;
        }
    }
    let mut hit = None;
    let mut normal_sum = Vec3::ZERO;
    for cell in geometry.list.cells_in_box(&low, &high) {
        for candidate in geometry.list.triangles_of(cell) {
            if candidate.triangle.flags.intersects(skip) {
                continue;
            }
            let corners = float_corners(geometry.vertices, &candidate.triangle.vertices);
            if !boxes_meet(&corners, &low_axes, &high_axes) {
                continue;
            }
            let two_sided = candidate.triangle.flags.intersects(SurfaceFlags::TWO_SIDED);
            if let Some(touched) = sphere_touch_normal(centre, radius, &corners, two_sided) {
                hit = Some(candidate);
                add_assign(&mut normal_sum, &touched);
            }
        }
    }
    if hit.is_some() {
        normalize_into(normal, &normal_sum);
    }
    last_hit.remember(hit.as_ref(), geometry.vertices);
    hit
}

/// F16 \[fixed, 4b\]. The sweep against a placed model: the start and the
/// end are moved into the model's space and the radius is divided by the
/// model's scale; on a hit the end, the remembered vertices and the normal
/// are moved back, as
/// [`model_segment_hit`](super::segment_query::model_segment_hit) does.
///
/// # Panics
///
/// As [`sweep_hit`], where the matrix stack's rotations panic, and for a
/// scale of exactly 0 (the inverse scale divides by it first, as
/// `enter_model_space` says; the radius division is never reached).
#[allow(clippy::too_many_arguments)] // the original's eleven arguments, less the two lists
#[doc(alias = "func_800AC848")]
pub fn model_sweep_hit<W: ModelQueryWorld>(
    world: &mut W,
    model: &PlacedModel<'_>,
    from: &Vec3,
    to: &mut Vec3,
    radius: f32,
    normal: &mut Vec3,
    steps: i32,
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
    let hit = sweep_hit(
        &mut last_hit,
        &geometry,
        &local_from,
        &mut local_to,
        radius / model.scale,
        normal,
        steps,
        skip,
    );
    world.spatial_mut().last_hit = last_hit;
    if hit.is_some() {
        leave_model_space(world, model, &local_to, to, normal);
    }
    hit
}

/// F18 \[fixed, 4b\]. The sphere query against a placed model: the centre is
/// moved into the model's space and the radius divided by the model's scale;
/// on a hit the centre is written back (the local centre moved out through
/// the model's placement, so it may differ from the argument by the rounding
/// of the two transforms), with the remembered vertices and the normal.
///
/// # Panics
///
/// As [`sphere_hit`], where the matrix stack's rotations panic, and for a
/// scale of exactly 0 (as [`model_sweep_hit`]).
#[doc(alias = "func_800AD1AC")]
pub fn model_sphere_hit<W: ModelQueryWorld>(
    world: &mut W,
    model: &PlacedModel<'_>,
    centre: &mut Vec3,
    radius: f32,
    normal: &mut Vec3,
    skip: SurfaceFlags,
) -> Option<TriangleHit> {
    let mut local_centre = Vec3::default();
    let stack = world.matrix_stack_mut();
    enter_model_space(stack, model);
    stack.transform_point(&mut local_centre, centre);
    let mut last_hit = world.spatial().last_hit;
    let geometry = ModelGeometry {
        list: world.collision_list(model.collision),
        vertices: world.vertex_list(model.vertices),
    };
    let hit = sphere_hit(
        &mut last_hit,
        &geometry,
        &local_centre,
        radius / model.scale,
        normal,
        skip,
    );
    world.spatial_mut().last_hit = last_hit;
    if hit.is_some() {
        leave_model_space(world, model, &local_centre, centre, normal);
    }
    hit
}

/// H7 \[preferred\]. One triangle of F17: its unit normal, turned to the
/// centre if the triangle is two-sided, when the sphere touches it (the face,
/// then the rim), `None` otherwise. A triangle with a zero normal is not
/// touched; the face test divides by the plane's determinant without a test.
#[allow(clippy::manual_range_contains)] // the original's comparisons as written
fn sphere_touch_normal(
    centre: &Vec3,
    radius: f32,
    corners: &[Vec3; 3],
    two_sided: bool,
) -> Option<Vec3> {
    let mut edge_ab = Vec3::ZERO;
    let mut edge_ac = Vec3::ZERO;
    subtract(&mut edge_ab, &corners[1], &corners[0]);
    subtract(&mut edge_ac, &corners[2], &corners[0]);
    let mut normal = Vec3::ZERO;
    cross(&mut normal, &edge_ab, &edge_ac);
    normalize(&mut normal);
    if normal.x == 0.0 && normal.y == 0.0 && normal.z == 0.0 {
        return None;
    }
    let mut to_corner = Vec3::ZERO;
    subtract(&mut to_corner, centre, &corners[0]);
    if two_sided && dot(&to_corner, &normal) < 0.0 {
        normal = negated(&normal);
    }
    let plane_distance = dot(&to_corner, &normal);
    if radius - 0.5 <= abs_f32(plane_distance) {
        return None;
    }
    let projected = Vec3 {
        x: centre.x - normal.x * plane_distance,
        y: centre.y - normal.y * plane_distance,
        z: centre.z - normal.z * plane_distance,
    };
    let (u, v) = plane_weights(&projected, &corners[0], &edge_ab, &edge_ac, &normal, false)?;
    if u >= 0.0 && u <= 1.0 && v >= 0.0 && v <= 1.0 && u + v <= 1.0 {
        return Some(normal);
    }
    if sphere_touches_rim(centre, radius * radius, corners) {
        Some(normal)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::spatial::collision_list::CollisionList;
    use crate::world::spatial::collision_list::test_support::{one_cell, triangle, v, vertex_list};

    /// A triangle in the plane y = 0 whose normal points up: the corners
    /// (0,0,0), (0,0,10) and (10,0,0).
    fn floor(flags: u32) -> (CollisionList, VertexList) {
        (
            one_cell(vec![triangle([0, 1, 2], flags)]),
            vertex_list(&[[0, 0, 0], [0, 0, 10], [10, 0, 0]], 1000),
        )
    }

    fn touch(
        geometry: &(CollisionList, VertexList),
        centre: Vec3,
        radius: f32,
        skip: u32,
    ) -> (Option<TriangleHit>, Vec3, LastHit) {
        let (mut normal, mut last) = (Vec3::ZERO, LastHit::default());
        let model = ModelGeometry {
            list: &geometry.0,
            vertices: &geometry.1,
        };
        let hit = sphere_hit(
            &mut last,
            &model,
            &centre,
            radius,
            &mut normal,
            SurfaceFlags(skip),
        );
        (hit, normal, last)
    }

    #[test]
    fn a_sphere_above_the_face_touches_it_and_gets_its_normal() {
        let (hit, normal, last) = touch(&floor(0), v(2.0, 3.0, 2.0), 4.0, 0);
        assert_eq!(hit.map(|h| h.index), Some(0));
        assert_eq!(normal, v(0.0, 1.0, 0.0));
        assert_eq!(last.vertices[1], v(0.0, 0.0, 10.0));
    }

    #[test]
    fn the_plane_distance_is_compared_with_the_radius_less_half_a_unit() {
        let geometry = floor(0);
        // At exactly radius - 0.5 the sphere does not touch; a float step
        // above it does.
        assert!(touch(&geometry, v(2.0, 3.0, 2.0), 3.5, 0).0.is_none());
        assert!(
            touch(&geometry, v(2.0, 3.0, 2.0), 3.500_000_2, 0)
                .0
                .is_some()
        );
        assert!(
            touch(&geometry, v(2.0, 3.0, 2.0), 3.499_999_8, 0)
                .0
                .is_none()
        );
    }

    #[test]
    fn a_sphere_beside_the_face_touches_a_corner_or_an_edge() {
        let geometry = floor(0);
        // Corner (0,0,0) at the distance sqrt(2.04): radius 1.5 touches, 1.4 not.
        assert!(touch(&geometry, v(-1.0, 0.2, -1.0), 1.5, 0).0.is_some());
        assert!(touch(&geometry, v(-1.0, 0.2, -1.0), 1.4, 0).0.is_none());
        // The edge from (0,0,0) to (0,0,10), the closest point inside it.
        assert!(touch(&geometry, v(-0.9, 0.1, 5.0), 1.0, 0).0.is_some());
        assert!(touch(&geometry, v(-1.0, 0.1, 5.0), 1.0, 0).0.is_none());
        // Beyond the edge's end only the corner counts.
        assert!(touch(&geometry, v(-0.5, 0.1, 10.9), 1.0, 0).0.is_none());
    }

    #[test]
    fn a_two_sided_triangle_turns_its_normal_to_the_centre() {
        let below = v(2.0, -3.0, 2.0);
        let (hit, normal, _) = touch(&floor(0), below, 4.0, 0);
        assert!(hit.is_some());
        assert_eq!(normal, v(0.0, 1.0, 0.0));
        let (hit, normal, _) = touch(&floor(SurfaceFlags::TWO_SIDED.0), below, 4.0, 0);
        assert!(hit.is_some());
        assert_eq!(normal, v(0.0, -1.0, 0.0));
    }

    #[test]
    fn a_degenerate_triangle_and_a_skipped_flag_are_passed_over() {
        let vertices = vertex_list(&[[0, 0, 0], [0, 0, 10], [0, 0, 20]], 1000);
        let collinear = (one_cell(vec![triangle([0, 1, 2], 0)]), vertices);
        assert!(touch(&collinear, v(0.0, 0.0, 5.0), 4.0, 0).0.is_none());
        assert!(touch(&floor(0x20), v(2.0, 3.0, 2.0), 4.0, 0x20).0.is_none());
        assert!(touch(&floor(0x20), v(2.0, 3.0, 2.0), 4.0, 0x10).0.is_some());
    }

    #[test]
    fn the_normals_of_all_touched_triangles_are_summed_and_normalised() {
        // Two triangles: up (y = 0) and facing +x (x = 0), both touched.
        let vertices = vertex_list(
            &[
                [0, 0, 0],
                [0, 0, 10],
                [10, 0, 0],
                [0, 0, 0],
                [0, 0, -10],
                [0, 10, 0],
            ],
            1000,
        );
        let both = (
            one_cell(vec![triangle([0, 1, 2], 0), triangle([3, 4, 5], 0)]),
            vertices,
        );
        let (hit, normal, _) = touch(&both, v(1.0, 1.0, -0.5), 2.0, 0);
        assert_eq!(hit.map(|h| h.index), Some(1));
        let half = 0.5_f32.sqrt();
        assert!((normal.x - half).abs() < 1e-6 && (normal.y - half).abs() < 1e-6);
    }

    #[test]
    fn a_sphere_whose_box_is_beyond_the_extent_touches_nothing() {
        // A triangle at x 10 to 30: the sphere's box starts at 14.5 - 4.5 = 10,
        // which the extent 10 excludes (strictly) and 11 does not.
        let list = one_cell(vec![triangle([0, 1, 2], 0)]);
        let vertices = |extent| vertex_list(&[[10, 0, 0], [10, 0, 20], [30, 0, 0]], extent);
        let centre = v(14.5, 3.0, 5.0);
        assert!(
            touch(&(list.clone(), vertices(10)), centre, 4.0, 0)
                .0
                .is_none()
        );
        assert!(touch(&(list, vertices(11)), centre, 4.0, 0).0.is_some());
        // The same below: the box ends at -14.5 + 4.5 = -10.
        let list = one_cell(vec![triangle([0, 1, 2], 0)]);
        let vertices = |extent| vertex_list(&[[-30, 0, 0], [-30, 0, 20], [-10, 0, 0]], extent);
        let centre = v(-14.5, 3.0, 5.0);
        assert!(
            touch(&(list.clone(), vertices(10)), centre, 4.0, 0)
                .0
                .is_none()
        );
        assert!(touch(&(list, vertices(11)), centre, 4.0, 0).0.is_some());
    }

    fn sweep(
        geometry: &(CollisionList, VertexList),
        from: Vec3,
        to: Vec3,
        radius: f32,
        steps: i32,
        skip: u32,
    ) -> (Option<TriangleHit>, Vec3, Vec3, LastHit) {
        let (mut to, mut normal, mut last) = (to, Vec3::ZERO, LastHit::default());
        let model = ModelGeometry {
            list: &geometry.0,
            vertices: &geometry.1,
        };
        let hit = sweep_hit(
            &mut last,
            &model,
            &from,
            &mut to,
            radius,
            &mut normal,
            steps,
            SurfaceFlags(skip),
        );
        (hit, to, normal, last)
    }

    fn candidates(
        geometry: &(CollisionList, VertexList),
        from: Vec3,
        to: Vec3,
        direction: Vec3,
        radius: f32,
    ) -> Vec<SweepCandidate> {
        let model = ModelGeometry {
            list: &geometry.0,
            vertices: &geometry.1,
        };
        gather_sweep_candidates(&model, &from, &to, &direction, radius, SurfaceFlags(0))
    }

    #[test]
    fn the_candidates_are_the_nearby_triangles_that_do_not_face_along_the_direction() {
        let geometry = floor(0);
        let (from, to) = (v(2.0, 4.0, 2.0), v(2.0, 1.0, 2.0));
        let down = candidates(&geometry, from, to, v(0.0, -3.0, 0.0), 2.5);
        assert_eq!(down.len(), 1);
        let candidate = down[0];
        assert_eq!(candidate.hit.index, 0);
        assert_eq!(candidate.normal, v(0.0, 1.0, 0.0));
        assert_eq!(candidate.edge_ab, v(0.0, 0.0, 10.0));
        assert_eq!(candidate.edge_ac, v(10.0, 0.0, 0.0));
        assert_eq!(candidate.corners[1], v(0.0, 0.0, 10.0));
        // Moving up, along the normal, the triangle is no candidate; a zero
        // product still is (not above 0).
        assert!(candidates(&geometry, from, to, v(0.0, 3.0, 0.0), 2.5).is_empty());
        assert_eq!(
            candidates(&geometry, from, to, v(5.0, 0.0, 0.0), 2.5).len(),
            1
        );
        // A two-sided triangle seen from below faces the start.
        let two_sided = floor(SurfaceFlags::TWO_SIDED.0);
        let below = candidates(
            &two_sided,
            v(2.0, -4.0, 2.0),
            v(2.0, -1.0, 2.0),
            v(0.0, 3.0, 0.0),
            2.5,
        );
        assert_eq!(below.len(), 1);
        assert_eq!(below[0].normal, v(0.0, -1.0, 0.0));
        // Far from the swept box, or outside the extent: nothing.
        assert!(
            candidates(
                &geometry,
                v(50.0, 4.0, 2.0),
                v(50.0, 1.0, 2.0),
                v(0.0, -3.0, 0.0),
                2.5
            )
            .is_empty()
        );
    }

    #[test]
    fn a_sweep_that_does_not_touch_at_the_end_changes_nothing() {
        let (hit, to, normal, last) =
            sweep(&floor(0), v(2.0, 10.0, 2.0), v(2.0, -5.0, 2.0), 2.0, 8, 0);
        assert_eq!(
            (hit, to, normal, last),
            (None, v(2.0, -5.0, 2.0), Vec3::ZERO, LastHit::default())
        );
    }

    #[test]
    fn a_sweep_stops_at_the_last_free_position_found_by_the_bisection() {
        let (from, to) = (v(2.0, 10.0, 2.0), v(2.0, 0.5, 2.0));
        let (hit, end, normal, last) = sweep(&floor(0), from, to, 2.0, 8, 0);
        assert_eq!(hit.map(|h| h.index), Some(0));
        assert_eq!(normal, v(0.0, 1.0, 0.0));
        assert_eq!(last.vertices[0], v(0.0, 0.0, 0.0));
        // The sphere of radius 2 touches below a height of 1.5 above the plane;
        // the end is the last midpoint above it, within one step of it.
        assert!(end.y >= 1.5 && end.y < 1.5 + 9.5 / 256.0 + 1e-3, "{end:?}");
        // With no step the sphere goes back to the start.
        let (hit, end, ..) = sweep(&floor(0), from, to, 2.0, 0, 0);
        assert!(hit.is_some());
        assert_eq!(end, from);
    }

    #[test]
    fn the_touches_of_a_candidate_list_sum_their_normals_and_name_the_last() {
        let geometry = floor(0);
        let list = candidates(
            &geometry,
            v(2.0, 4.0, 2.0),
            v(2.0, 1.0, 2.0),
            v(0.0, -3.0, 0.0),
            2.5,
        );
        let twice = [list[0], list[0]];
        let mut normal = v(9.0, 9.0, 9.0);
        assert_eq!(
            sphere_touches(&twice, &v(2.0, 1.0, 2.0), 2.0, &mut normal),
            Some(1)
        );
        assert_eq!(normal, v(0.0, 2.0, 0.0));
        // Nothing touched: no result, and the normal is zeroed anyway.
        assert_eq!(
            sphere_touches(&twice, &v(2.0, 5.0, 2.0), 2.0, &mut normal),
            None
        );
        assert_eq!(normal, Vec3::ZERO);
        // At exactly radius - 0.5 above the plane: not touching.
        assert_eq!(
            sphere_touches(&twice, &v(2.0, 1.5, 2.0), 2.0, &mut normal),
            None
        );
        // A triangle with a zero determinant (flat edges) is passed over.
        let mut flat = list[0];
        flat.edge_ab = Vec3::ZERO;
        flat.edge_ac = Vec3::ZERO;
        assert_eq!(
            sphere_touches(&[flat], &v(2.0, 1.0, 2.0), 2.0, &mut normal),
            None
        );
    }

    #[test]
    fn a_swept_box_that_only_touches_the_triangles_box_still_meets_it() {
        // The triangle lies in y = 0; the box of the swept sphere ends at y = 0
        // (from below) or starts at it (from above): the edges meet.
        let geometry = floor(0);
        let down = v(0.0, -1.0, 0.0);
        assert_eq!(
            candidates(&geometry, v(2.0, -3.0, 2.0), v(2.0, -3.0, 2.0), down, 3.0).len(),
            1
        );
        assert_eq!(
            candidates(&geometry, v(2.0, 3.0, 2.0), v(2.0, 3.0, 2.0), down, 3.0).len(),
            1
        );
        assert!(candidates(&geometry, v(2.0, 3.1, 2.0), v(2.0, 3.1, 2.0), down, 3.0).is_empty());
    }

    #[test]
    fn a_swept_box_beyond_the_extent_has_no_candidates() {
        // A triangle at x 10 to 30: the box starts at 14.5 - 4.5 = 10, which the
        // extent 10 excludes (strictly) and 11 does not; and the same below.
        let list = one_cell(vec![triangle([0, 1, 2], 0)]);
        let down = v(0.0, -1.0, 0.0);
        let at = |vertices: [[i16; 3]; 3], extent, x: f32| {
            let geometry = (list.clone(), vertex_list(&vertices, extent));
            candidates(&geometry, v(x, 3.0, 5.0), v(x, 3.0, 5.0), down, 4.5).len()
        };
        let right = [[10, 0, 0], [10, 0, 20], [30, 0, 0]];
        assert_eq!((at(right, 10, 14.5), at(right, 11, 14.5)), (0, 1));
        let left = [[-30, 0, 0], [-30, 0, 20], [-10, 0, 0]];
        assert_eq!((at(left, 10, -14.5), at(left, 11, -14.5)), (0, 1));
    }

    #[test]
    fn a_corner_or_an_edge_at_exactly_the_radius_does_not_touch() {
        let geometry = floor(0);
        // Beside the corner (0,0,0) at the distance 1 in the plane, along the
        // edge's line: neither the corner nor the edge is nearer than the radius.
        assert!(touch(&geometry, v(-1.0, 0.0, 0.0), 1.0, 0).0.is_none());
        assert!(
            touch(&geometry, v(-1.0, 0.0, 0.0), 1.000_000_1, 0)
                .0
                .is_some()
        );
        // The same through the sweep's sphere test.
        let list = candidates(
            &geometry,
            v(-1.0, 0.0, 0.0),
            v(-1.0, 0.0, 0.0),
            v(0.0, -1.0, 0.0),
            1.5,
        );
        let mut normal = Vec3::ZERO;
        assert_eq!(
            sphere_touches(&list, &v(-1.0, 0.0, 0.0), 1.0, &mut normal),
            None
        );
        assert_eq!(
            sphere_touches(&list, &v(-1.0, 0.0, 0.0), 1.000_000_1, &mut normal),
            Some(0)
        );
    }

    #[test]
    fn the_box_is_the_segments_grown_by_the_radius() {
        let from = Vec3 {
            x: 1.0,
            y: 5.0,
            z: -3.0,
        };
        let to = Vec3 {
            x: -1.0,
            y: 5.0,
            z: 4.0,
        };
        let (low, high) = swept_bounds(&from, &to, 0.5);
        assert_eq!(
            low,
            Vec3 {
                x: -1.5,
                y: 4.5,
                z: -3.5
            }
        );
        assert_eq!(
            high,
            Vec3 {
                x: 1.5,
                y: 5.5,
                z: 4.5
            }
        );
    }

    #[test]
    fn a_negative_radius_shrinks_the_box() {
        let end = Vec3 {
            x: 2.0,
            y: 2.0,
            z: 2.0,
        };
        let (low, high) = swept_bounds(&end, &end, -1.0);
        assert_eq!(
            low,
            Vec3 {
                x: 3.0,
                y: 3.0,
                z: 3.0
            }
        );
        assert_eq!(
            high,
            Vec3 {
                x: 1.0,
                y: 1.0,
                z: 1.0
            }
        );
    }
}
