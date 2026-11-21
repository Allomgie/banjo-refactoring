//! The floor search for the player: the triangles under a point
//! (`func_800AD2C8`, `func_800AD894`, `core2/1E83B90.c`).
//!
//! Skeleton of wave 4b's step K0-D: the record `g1/spatial_collision_list.md`
//! T8, which
//! [`GeometryWorld::gather_map_floor_triangles`](super::GeometryWorld::gather_map_floor_triangles)
//! and its section twin take. The functions (F19, F20 with the helper H8) are
//! ported by the rest of that plan.

use bt_core::math::vec3::ShortVec3;

/// T8 \[fixed\]. A triangle handed to the player's floor search: three corners in whole units (18 bytes).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FloorTriangle(pub [ShortVec3; 3]);
