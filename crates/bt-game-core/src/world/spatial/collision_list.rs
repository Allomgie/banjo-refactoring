//! The typed collision list of a model and the queries' reads of it: cells,
//! triangles and the triangle the last query hit (`core2/1E83B90.c`,
//! `D_80127938`, `D_8012795C`).
//!
//! Skeleton of wave 4b's step K0-D: the record `g1/spatial_collision_list.md`
//! T5, which [`Spatial::last_hit`](super::Spatial::last_hit) holds. The other
//! records of that plan (T4 `CollisionList` and its cells, T6 `ModelGeometry`)
//! and the functions (F1 to F8) are ported by the rest of that plan; the
//! geometry records T1 to T3 are in the module root.

use bt_core::math::vec3::Vec3;

/// T5 \[fixed, 4b\]. The triangle the last query hit (`D_80127938`, `D_8012795C`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct LastHit {
    /// `D_80127938`.
    pub vertices: [Vec3; 3],
    /// `D_8012795C`: the vertices' colours as floats (0 to 255 from the one writer).
    pub colours: [[f32; 4]; 3],
}
