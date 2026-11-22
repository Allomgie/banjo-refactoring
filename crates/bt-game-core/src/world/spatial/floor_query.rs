//! The floor search for the player: the triangles under a point
//! (`func_800AD2C8`, `func_800AD894`, `core2/1E83B90.c`).
//!
//! Wave 4b's step K0-D declared the record `g1/spatial_collision_list.md` T8
//! ([`FloorTriangle`]), which
//! [`GeometryWorld::gather_map_floor_triangles`](super::GeometryWorld::gather_map_floor_triangles)
//! and its section twin take. Step k1_world ports [`gather_floor_triangles`]
//! (`func_800AD2C8`, F19) and [`path_is_clear`] (`func_800AD894`, F20) with the
//! helper H8 (`int_corners`).
//!
//! Original globals: `D_80127990`, the cache of the triangles one gather has
//! already handed out (64 triangles of nine halfwords and an end pointer),
//! is a local `Vec`, reset at the start of every gather in the original too
//! (R-4.11: the cache holds [`SEEN_TRIANGLE_CAPACITY`] triangles; the original
//! checks, a full cache stops remembering).
//!
//! Equivalence decisions:
//!
//! * The original appends to the caller's cursor (`LocalOutput **out`) and
//!   returns how many it appended; the port appends to the caller's `Vec` and
//!   returns the same count.
//! * The seen-triangle cache is compared by the triangle's corners in whole
//!   units before the origin is added, as the original compares them.
//! * The flags of a triangle are tested for water only ([`SurfaceFlags::WATER`]),
//!   as the original's constant `0x20020`: [`path_is_clear`] does not look at
//!   the flags at all.

use super::collision_list::{ModelGeometry, vertex_of};
use super::{CollisionTriangle, SurfaceFlags};
use bt_assets::model::VertexList;
use bt_core::math::float::truncate_to_i32;
use bt_core::math::vec3::{
    IntVec3, ShortVec3, Vec3, cross_int, dot, equal_int, normalize, short_to_int, subtract_int,
};

/// T8 \[fixed\]. A triangle handed to the player's floor search: three corners in whole units (18 bytes).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FloorTriangle(pub [ShortVec3; 3]);

/// R-4.11: the triangles one gather remembers to tell copies apart; when full,
/// further ones are not remembered (and come twice).
pub const SEEN_TRIANGLE_CAPACITY: usize = 64;

/// F19 \[fixed\]. Appends to `found` the up-facing triangles (no water) whose
/// box meets the box of the segment, each once, at most `limit` in this call,
/// moved by `origin`; returns how many. `found` is the caller's list over
/// several gathers \[O6: not a result; the original moves the caller's
/// cursor\].
///
/// The segment and the box are taken relative to `origin` in whole units (each
/// coordinate's difference cut towards 0). A triangle counts when its normal
/// (the integer cross product of two edges) points up (y above 0) and, made a
/// unit vector, has a y of at least `min_normal_y`; a triangle with the same
/// corners as one already handed out in this call is left out (only the first
/// 64 are remembered). The corners are stored as halfwords: the corner plus the
/// origin's whole part, keeping the low 16 bits.
///
/// The limit is tested at the head of each triangle, so the walk goes on to
/// the next cell and stops there at once.
///
/// # Panics
///
/// With the console's floating-point exception if a coordinate of the box or
/// of the origin does not fit an `i32` (nothing is appended then), and for a
/// triangle that names a vertex beyond the vertex list.
#[doc(alias = "func_800AD2C8")]
pub fn gather_floor_triangles(
    geometry: &ModelGeometry<'_>,
    from: &Vec3,
    to: &Vec3,
    origin: &Vec3,
    found: &mut Vec<FloorTriangle>,
    limit: i32,
    min_normal_y: f32,
) -> i32 {
    let (box_low, box_high) = (relative_corner(from, origin), relative_corner(to, origin));
    let origin_whole = IntVec3::new(
        truncate_to_i32(origin.x),
        truncate_to_i32(origin.y),
        truncate_to_i32(origin.z),
    );
    let mut seen: Vec<[IntVec3; 3]> = Vec::new();
    let mut count = 0;
    for cell in geometry.list.cells_in_int_box(&box_low, &box_high) {
        for hit in geometry.list.triangles_of(cell) {
            if count >= limit {
                break;
            }
            if hit.triangle.flags.intersects(SurfaceFlags::WATER) {
                continue;
            }
            let (corners, low, high) = int_corners(geometry.vertices, &hit.triangle);
            if boxes_apart(&low, &high, &box_low, &box_high) {
                continue;
            }
            if seen.contains(&corners) {
                continue;
            }
            let mut edge_ab = IntVec3::default();
            let mut edge_ac = IntVec3::default();
            subtract_int(&mut edge_ab, &corners[1], &corners[0]);
            subtract_int(&mut edge_ac, &corners[2], &corners[0]);
            let mut normal = Vec3::ZERO;
            cross_int(&mut normal, &edge_ab, &edge_ac);
            if normal.y <= 0.0 {
                continue;
            }
            normalize(&mut normal);
            if normal.y < min_normal_y {
                continue;
            }
            if seen.len() < SEEN_TRIANGLE_CAPACITY {
                seen.push(corners);
            }
            found.push(FloorTriangle(corners.map(|corner| {
                ShortVec3::new(
                    corner.x.wrapping_add(origin_whole.x) as i16,
                    corner.y.wrapping_add(origin_whole.y) as i16,
                    corner.z.wrapping_add(origin_whole.z) as i16,
                )
            })));
            count += 1;
        }
    }
    count
}

/// The whole-unit position of a point relative to an origin: each
/// coordinate's float difference cut towards 0.
///
/// # Panics
///
/// With the console's floating-point exception if a difference does not fit an `i32`.
fn relative_corner(point: &Vec3, origin: &Vec3) -> IntVec3 {
    IntVec3::new(
        truncate_to_i32(point.x - origin.x),
        truncate_to_i32(point.y - origin.y),
        truncate_to_i32(point.z - origin.z),
    )
}

/// Whether two boxes of whole units miss each other on some axis (x first;
/// touching edges meet).
fn boxes_apart(low: &IntVec3, high: &IntVec3, other_low: &IntVec3, other_high: &IntVec3) -> bool {
    high.x < other_low.x
        || other_high.x < low.x
        || high.y < other_low.y
        || other_high.y < low.y
        || high.z < other_low.z
        || other_high.z < low.z
}

/// H8 \[preferred; shared by F19 and F20\]. A triangle's corners in whole units
/// and their box (the lowest and the highest value of each axis).
///
/// # Panics
///
/// If the triangle names a vertex beyond the vertex list.
fn int_corners(
    vertices: &VertexList,
    triangle: &CollisionTriangle,
) -> ([IntVec3; 3], IntVec3, IntVec3) {
    let corners = triangle.vertices.map(|index| {
        let position = vertex_of(vertices, index).position;
        let mut corner = IntVec3::default();
        short_to_int(
            &mut corner,
            &ShortVec3::new(position[0], position[1], position[2]),
        );
        corner
    });
    let mut low = corners[0];
    let mut high = corners[0];
    for corner in &corners[1..] {
        low.x = low.x.min(corner.x);
        low.y = low.y.min(corner.y);
        low.z = low.z.min(corner.z);
        high.x = high.x.max(corner.x);
        high.y = high.y.max(corner.y);
        high.z = high.z.max(corner.z);
    }
    (corners, low, high)
}

/// F20 \[fixed, 4b\]. `false` when a triangle that counts (steeper than the
/// limit or facing against the direction) has an edge that runs from the
/// segment's end to its start, corner for corner; `true` otherwise.
///
/// The segment is taken relative to `origin` in whole units; the triangles are
/// those of the cells its box covers whose own box meets it. A triangle is
/// passed over when its unit normal's y is at most `normal_y_limit` and the
/// normal's product with `direction` is positive; the flags are not looked at.
/// The three edges are tested in the order corner 0 to 1, 1 to 2, 2 to 0, each
/// as "the end is the first corner and the start the second".
///
/// # Panics
///
/// With the console's floating-point exception if a coordinate of the
/// segment relative to the origin does not fit an `i32`, and for a triangle
/// that names a vertex beyond the vertex list.
#[doc(alias = "func_800AD894")]
pub fn path_is_clear(
    geometry: &ModelGeometry<'_>,
    from: &Vec3,
    to: &Vec3,
    direction: &Vec3,
    origin: &Vec3,
    normal_y_limit: f32,
) -> bool {
    let start = relative_corner(from, origin);
    let end = relative_corner(to, origin);
    let box_low = IntVec3::new(start.x.min(end.x), start.y.min(end.y), start.z.min(end.z));
    let box_high = IntVec3::new(start.x.max(end.x), start.y.max(end.y), start.z.max(end.z));
    for cell in geometry.list.cells_in_int_box(&box_low, &box_high) {
        for hit in geometry.list.triangles_of(cell) {
            let (corners, low, high) = int_corners(geometry.vertices, &hit.triangle);
            if boxes_apart(&low, &high, &box_low, &box_high) {
                continue;
            }
            let mut edge_ab = IntVec3::default();
            let mut edge_ac = IntVec3::default();
            subtract_int(&mut edge_ab, &corners[1], &corners[0]);
            subtract_int(&mut edge_ac, &corners[2], &corners[0]);
            let mut normal = Vec3::ZERO;
            cross_int(&mut normal, &edge_ab, &edge_ac);
            normalize(&mut normal);
            if normal.y <= normal_y_limit && dot(&normal, direction) > 0.0 {
                continue;
            }
            if (equal_int(&end, &corners[0]) && equal_int(&start, &corners[1]))
                || (equal_int(&end, &corners[1]) && equal_int(&start, &corners[2]))
                || (equal_int(&end, &corners[2]) && equal_int(&start, &corners[0]))
            {
                return false;
            }
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    use crate::world::spatial::collision_list::test_support::{one_cell, triangle, v, vertex_list};
    use crate::world::spatial::collision_list::{CollisionCell, CollisionList};

    /// An up-facing triangle (0,0,0), (0,0,10), (10,0,0) and its flipped twin.
    fn lists(flags: u32) -> (CollisionList, VertexList) {
        (
            one_cell(vec![triangle([0, 1, 2], flags)]),
            vertex_list(&[[0, 0, 0], [0, 0, 10], [10, 0, 0]], 1000),
        )
    }

    fn gather(
        geometry: &(CollisionList, VertexList),
        from: Vec3,
        to: Vec3,
        origin: Vec3,
        limit: i32,
        min_normal_y: f32,
    ) -> (i32, Vec<FloorTriangle>) {
        let model = ModelGeometry {
            list: &geometry.0,
            vertices: &geometry.1,
        };
        let mut found = Vec::new();
        let count =
            gather_floor_triangles(&model, &from, &to, &origin, &mut found, limit, min_normal_y);
        (count, found)
    }

    #[test]
    fn an_up_facing_triangle_is_appended_moved_by_the_origin() {
        let (count, found) = gather(
            &lists(0),
            v(5.0, -1.0, 5.0),
            v(6.0, 1.0, 6.0),
            v(100.0, 20.0, -30.0),
            4,
            0.5,
        );
        // The segment is taken relative to the origin; the triangle's box meets
        // it only where the origin is subtracted back: here it does not.
        assert_eq!((count, found.len()), (0, 0));
        let (count, found) = gather(
            &lists(0),
            v(5.0, -1.0, 5.0),
            v(6.0, 1.0, 6.0),
            Vec3::ZERO,
            4,
            0.5,
        );
        assert_eq!(count, 1);
        assert_eq!(
            found,
            vec![FloorTriangle([
                ShortVec3::new(0, 0, 0),
                ShortVec3::new(0, 0, 10),
                ShortVec3::new(10, 0, 0)
            ])]
        );
        // Moved by the origin's whole part (the segment moves with it).
        let (count, found) = gather(
            &lists(0),
            v(105.0, 19.0, -26.0),
            v(106.0, 21.0, -25.0),
            v(100.5, 20.5, -30.5),
            4,
            0.5,
        );
        assert_eq!(count, 1);
        assert_eq!(found[0].0[1], ShortVec3::new(100, 20, -20));
    }

    #[test]
    fn water_steep_down_facing_triangles_and_the_limit_leave_triangles_out() {
        let (from, to) = (v(5.0, -1.0, 5.0), v(6.0, 1.0, 6.0));
        assert_eq!(gather(&lists(0x20), from, to, Vec3::ZERO, 4, 0.0).0, 0);
        assert_eq!(gather(&lists(0x2_0000), from, to, Vec3::ZERO, 4, 0.0).0, 0);
        assert_eq!(gather(&lists(0x1_0000), from, to, Vec3::ZERO, 4, 0.0).0, 1);
        // A normal with y 1 against the limit 1 (equal counts), above 1 (none).
        assert_eq!(gather(&lists(0), from, to, Vec3::ZERO, 4, 1.0).0, 1);
        assert_eq!(gather(&lists(0), from, to, Vec3::ZERO, 4, 1.000_000_1).0, 0);
        assert_eq!(gather(&lists(0), from, to, Vec3::ZERO, 0, 0.0).0, 0);
        assert_eq!(gather(&lists(0), from, to, Vec3::ZERO, -3, 0.0).0, 0);
        // The same corners in the other order face down.
        let down = (one_cell(vec![triangle([0, 2, 1], 0)]), lists(0).1);
        assert_eq!(gather(&down, from, to, Vec3::ZERO, 4, 0.0).0, 0);
    }

    #[test]
    fn a_triangle_in_two_cells_comes_once_and_the_cache_holds_64() {
        // Seventy distinct up-facing triangles in a row, named by two cells.
        let positions: Vec<[i16; 3]> = (0..70)
            .flat_map(|i| [[i * 20, 0, 0], [i * 20, 0, 10], [i * 20 + 10, 0, 0]])
            .collect();
        let triangles: Vec<_> = (0..70)
            .map(|i| triangle([3 * i, 3 * i + 1, 3 * i + 2], 0))
            .collect();
        let list = CollisionList {
            cells: vec![
                CollisionCell {
                    first: 0,
                    count: 70,
                },
                CollisionCell {
                    first: 0,
                    count: 70,
                },
            ],
            triangles,
            min: ShortVec3::new(0, 0, 0),
            max: ShortVec3::new(1, 0, 0),
            strides: [2, 4],
            cell_size: 1000,
        };
        let geometry = (list, vertex_list(&positions, 30_000));
        let (count, found) = gather(
            &geometry,
            v(0.0, -1.0, 0.0),
            v(1500.0, 1.0, 0.0),
            Vec3::ZERO,
            200,
            0.0,
        );
        // The first cell gives 70, the second gives the 6 the cache did not hold.
        assert_eq!((count, found.len()), (76, 76));
        assert_eq!(found[70], found[64]);
        let (count, _) = gather(
            &geometry,
            v(0.0, -1.0, 0.0),
            v(1500.0, 1.0, 0.0),
            Vec3::ZERO,
            10,
            0.0,
        );
        assert_eq!(count, 10);
    }

    #[test]
    fn a_corner_plus_the_origin_keeps_its_low_16_bits() {
        let (count, found) = gather(
            &lists(0),
            v(32_765.0, -1.0, 5.0),
            v(32_766.0, 1.0, 6.0),
            v(32_760.0, 0.0, 0.0),
            4,
            0.0,
        );
        assert_eq!(count, 1);
        assert_eq!(found[0].0[2], ShortVec3::new(-32_766, 0, 0));
    }

    #[test]
    #[should_panic(expected = "floating-point exception")]
    fn an_origin_beyond_the_integers_stops() {
        let _ = gather(
            &lists(0),
            Vec3::ZERO,
            Vec3::ZERO,
            v(0.0, 0.0, 3.0e9),
            4,
            0.0,
        );
    }

    fn clear(
        geometry: &(CollisionList, VertexList),
        from: Vec3,
        to: Vec3,
        direction: Vec3,
        limit: f32,
    ) -> bool {
        let model = ModelGeometry {
            list: &geometry.0,
            vertices: &geometry.1,
        };
        path_is_clear(&model, &from, &to, &direction, &Vec3::ZERO, limit)
    }

    #[test]
    fn an_edge_equal_to_the_segment_reversed_blocks_the_path() {
        let geometry = lists(0);
        // The edge from corner 0 (0,0,0) to corner 1 (0,0,10): a segment from (0,0,10) to (0,0,0)
        // has its end on corner 0 and its start on corner 1.
        let up = v(0.0, 1.0, 0.0);
        assert!(!clear(
            &geometry,
            v(0.0, 0.0, 10.0),
            v(0.0, 0.0, 0.0),
            up,
            -2.0
        ));
        // The edge direction itself does not block.
        assert!(clear(
            &geometry,
            v(0.0, 0.0, 0.0),
            v(0.0, 0.0, 10.0),
            up,
            -2.0
        ));
        // Edge 1 -> 2 and edge 2 -> 0.
        assert!(!clear(
            &geometry,
            v(10.0, 0.0, 0.0),
            v(0.0, 0.0, 10.0),
            up,
            -2.0
        ));
        assert!(!clear(
            &geometry,
            v(0.0, 0.0, 0.0),
            v(10.0, 0.0, 0.0),
            up,
            -2.0
        ));
    }

    #[test]
    fn a_triangle_facing_along_the_direction_and_flatter_than_the_limit_does_not_count() {
        let geometry = lists(0);
        let (from, to) = (v(0.0, 0.0, 10.0), v(0.0, 0.0, 0.0));
        // The normal (0,1,0) has a y of 1: not above the limit 1 only when the
        // limit is 1 or more, and then its product with the direction decides.
        assert!(clear(&geometry, from, to, v(0.0, 1.0, 0.0), 1.0));
        assert!(!clear(&geometry, from, to, v(0.0, -1.0, 0.0), 1.0));
        assert!(!clear(&geometry, from, to, v(0.0, 0.0, 0.0), 1.0));
        assert!(!clear(&geometry, from, to, v(0.0, 1.0, 0.0), 0.99));
    }

    #[test]
    fn a_path_that_misses_every_triangle_is_clear() {
        assert!(clear(
            &lists(0),
            v(50.0, 0.0, 50.0),
            v(60.0, 0.0, 50.0),
            Vec3::ZERO,
            0.0
        ));
    }
}
