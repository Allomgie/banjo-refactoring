//! The cube grid: building it, the cube of a position and an id, the cubes
//! around a position and the node counts per grid layer (`core2/1E96E60.c`,
//! `core2/1EAC200.c`).
//!
//! Skeleton of wave 4b's step K0-D: the record `g1/spatial_grid.md` T4, the
//! grid's shape as the culling and the leaves read it. The functions (F3 to F33:
//! the grid and the layer counts, which are four short functions over the grid
//! and have no file of their own) are ported by the rest of that plan; the
//! records [`Cube`](super::Cube) and [`CubeGrid`](super::CubeGrid) are declared
//! in the module root.

use bt_core::math::vec3::IntVec3;

/// T4 \[fixed\]. The grid's shape, as the culling and the leaves read it (copies; state, not a call).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GridLayout {
    pub min: IntVec3,
    pub max: IntVec3,
    pub dimensions: IntVec3,
    pub strides: [i32; 2],
    pub cube_count: i32,
}
