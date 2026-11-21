//! The typed collision list of a model and the queries' reads of it: cells,
//! triangles and the triangle the last query hit (`core2/1E83B90.c`,
//! `D_80127938`, `D_8012795C`).
//!
//! Wave 4b's step K0-D declared the record `g1/spatial_collision_list.md` T5
//! ([`LastHit`], which [`Spatial::last_hit`](super::Spatial::last_hit) holds);
//! step K0-world (the level-0 core) ports from this plan:
//!
//! | Original | Rust |
//! |---|---|
//! | `func_800AA3B4` | [`LastHit::remember`] (F2) |
//! | `func_800AA4D4` | [`CollisionList::cells_in_box`] (F3) |
//! | `func_800AA7FC` | [`CollisionList::cells_in_int_box`] (F4) |
//!
//! and declares the list itself (T4: [`CollisionList`], [`CollisionCell`]),
//! which the two cell queries need; the plan's rest ports `parse` (the
//! asset's byte layout, checked against the ROM's models), F1, F7 and F8.
//!
//! Original globals: `D_80127938` and `D_8012795C` are [`LastHit`] (state);
//! `D_801277A0`, the scratch list of cell pointers that the two cell queries
//! fill, has no counterpart: the queries return the cells (O6), as indices
//! into [`CollisionList::cells`] (the original's pointer is the list's
//! address plus 0x18 plus four times the index).
//!
//! Equivalence decisions:
//!
//! * A query visits at most [`QUERY_CELL_CAPACITY`] cells (the scratch list's
//!   room); the original goes on walking the box and leaves the rest out, as
//!   the port does (R-4.11: the original checks).
//! * The original's cell index is a 32-bit sum; the plan keeps the indices as
//!   `u16` (the header's cell count is one). An index that does not fit (a
//!   list whose header is corrupt: negative or huge strides, or a lowest
//!   cell above the highest) panics with a message of its own; no list of
//!   the game reaches it. See the report, "narrowed domains".

use super::{CollisionTriangle, TriangleHit};
use bt_assets::model::VertexList;
use bt_core::math::float::truncate_to_i32;
use bt_core::math::vec3::{IntVec3, ShortVec3, Vec3, short_to_float};

/// T5 \[fixed, 4b\]. The triangle the last query hit (`D_80127938`, `D_8012795C`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct LastHit {
    /// `D_80127938`.
    pub vertices: [Vec3; 3],
    /// `D_8012795C`: the vertices' colours as floats (0 to 255 from the one writer).
    pub colours: [[f32; 4]; 3],
}

impl LastHit {
    /// F2 \[fixed\]. Remembers a hit triangle's vertices and colours; nothing
    /// for no hit.
    ///
    /// # Panics
    ///
    /// If the triangle names a vertex beyond the vertex list (the original
    /// reads the memory behind the list; a glitch candidate, no model of the
    /// game does it).
    #[doc(alias = "func_800AA3B4")]
    pub fn remember(&mut self, hit: Option<&TriangleHit>, vertices: &VertexList) {
        let Some(hit) = hit else {
            return;
        };
        for (i, &index) in hit.triangle.vertices.iter().enumerate() {
            let vertex = vertices
                .vertices()
                .get(usize::from(index))
                .expect("last hit: a triangle names a vertex beyond the vertex list");
            short_to_float(
                &mut self.vertices[i],
                &ShortVec3::new(vertex.position[0], vertex.position[1], vertex.position[2]),
            );
            for (colour, &byte) in self.colours[i].iter_mut().zip(&vertex.color) {
                *colour = f32::from(byte);
            }
        }
    }
}

/// A cell of a collision list (4 bytes): a run of triangles.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CollisionCell {
    /// The first triangle of the run.
    pub first: u16,
    /// The number of triangles in the run.
    pub count: u16,
}

/// T4 \[fixed; home: Q-4b1-10\]. A model's collision list, parsed from the
/// model's section (ROM content, R-4.8): the header, the cells, the triangles.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CollisionList {
    /// +0x00, +0x06: the lowest and highest cell coordinates.
    pub min: ShortVec3,
    pub max: ShortVec3,
    /// +0x0C, +0x0E: the strides of y and of z, in cells.
    pub strides: [u16; 2],
    /// +0x12: the edge of a cell; 0 for a list of one cell.
    pub cell_size: i16,
    /// +0x18; the header's count is +0x10.
    pub cells: Vec<CollisionCell>,
    /// After the cells; the header's count is +0x14.
    pub triangles: Vec<CollisionTriangle>,
}

/// R-4.11: a query visits at most this many cells; further cells are left
/// out, as the original (the scratch list `D_801277A0` has room for 100).
pub const QUERY_CELL_CAPACITY: usize = 100;

impl CollisionList {
    /// F3 \[fixed; O6: the begin and end outputs become the list\]. The cells
    /// a box of floats covers: z outermost, x fastest; at most
    /// [`QUERY_CELL_CAPACITY`].
    ///
    /// # Panics
    ///
    /// With the console's floating-point exception if a corner is not a
    /// number or does not fit an `i32` (the original converts each of the six
    /// floats before it stores anything), and as the equivalence decisions of
    /// the module say for an index beyond 16 bits.
    #[doc(alias = "func_800AA4D4")]
    pub fn cells_in_box(&self, low: &Vec3, high: &Vec3) -> Vec<u16> {
        if self.cell_size == 0 {
            return vec![0];
        }
        let size = i32::from(self.cell_size);
        let (low, high) = ([low.x, low.y, low.z], [high.x, high.y, high.z]);
        let mut first = [0; 3];
        let mut last = [0; 3];
        for axis in 0..3 {
            first[axis] = self.clamped_cell(axis, cell_coordinate(low[axis], size));
            last[axis] = self.clamped_cell(axis, cell_coordinate(high[axis], size));
        }
        self.cells_between(first, last)
    }

    /// F4 \[fixed\]. As F3 for a box of whole units.
    #[doc(alias = "func_800AA7FC")]
    pub fn cells_in_int_box(&self, low: &IntVec3, high: &IntVec3) -> Vec<u16> {
        if self.cell_size == 0 {
            return vec![0];
        }
        let size = i32::from(self.cell_size);
        let (low, high) = ([low.x, low.y, low.z], [high.x, high.y, high.z]);
        let mut first = [0; 3];
        let mut last = [0; 3];
        for axis in 0..3 {
            first[axis] = self.clamped_cell(axis, whole_cell_coordinate(low[axis], size));
            last[axis] = self.clamped_cell(axis, whole_cell_coordinate(high[axis], size));
        }
        self.cells_between(first, last)
    }

    /// H1 \[preferred\]. The cell coordinate of one axis kept inside the list
    /// (lowest first, then highest, as the original tests them) and counted
    /// from the list's lowest cell.
    fn clamped_cell(&self, axis: usize, coordinate: i32) -> i32 {
        let lowest = i32::from(shorts(&self.min)[axis]);
        let highest = i32::from(shorts(&self.max)[axis]);
        let mut cell = coordinate;
        if cell < lowest {
            cell = lowest;
        }
        if cell > highest {
            cell = highest;
        }
        cell - lowest
    }

    /// H1 \[preferred\]. The shared end of F3 and F4: the cells between two
    /// corners, as indices (z outermost, y, x fastest), the first
    /// [`QUERY_CELL_CAPACITY`] of them.
    fn cells_between(&self, first: [i32; 3], last: [i32; 3]) -> Vec<u16> {
        let [stride_y, stride_z] = self.strides.map(i32::from);
        let mut cells = Vec::new();
        for z in first[2]..=last[2] {
            for y in first[1]..=last[1] {
                for x in first[0]..=last[0] {
                    if cells.len() < QUERY_CELL_CAPACITY {
                        let index = stride_z
                            .wrapping_mul(z)
                            .wrapping_add(x)
                            .wrapping_add(y.wrapping_mul(stride_y));
                        cells.push(
                            u16::try_from(index)
                                .expect("collision list: a cell index beyond 16 bits"),
                        );
                    }
                }
            }
        }
        cells
    }
}

/// A header's three halfwords as an array.
fn shorts(v: &ShortVec3) -> [i16; 3] {
    [v.x, v.y, v.z]
}

/// The cell of a float coordinate before the clamp: the truncated value over
/// the cell's edge, one cell lower below 0 (the original tests the float, so
/// -0.5 is already below).
fn cell_coordinate(value: f32, size: i32) -> i32 {
    let quotient = truncate_to_i32(value) / size;
    if value >= 0.0 {
        quotient
    } else {
        quotient.wrapping_sub(1)
    }
}

/// [`cell_coordinate`] for a whole coordinate.
fn whole_cell_coordinate(value: i32, size: i32) -> i32 {
    let quotient = value / size;
    if value >= 0 {
        quotient
    } else {
        quotient.wrapping_sub(1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn list() -> CollisionList {
        CollisionList {
            min: ShortVec3::new(-1, 0, 0),
            max: ShortVec3::new(2, 1, 1),
            strides: [4, 8],
            cell_size: 100,
            ..CollisionList::default()
        }
    }

    #[test]
    fn a_list_of_one_cell_is_the_cell_zero() {
        let one = CollisionList::default();
        let corner = Vec3 {
            x: 1e9,
            y: -1e9,
            z: f32::NAN,
        };
        assert_eq!(one.cells_in_box(&corner, &corner), vec![0]);
        assert_eq!(
            one.cells_in_int_box(&IntVec3::new(1, 2, 3), &IntVec3::new(4, 5, 6)),
            vec![0]
        );
    }

    #[test]
    fn the_cells_run_z_outermost_and_x_fastest() {
        let low = Vec3 {
            x: -50.0,
            y: 0.0,
            z: 0.0,
        };
        let high = Vec3 {
            x: 150.0,
            y: 150.0,
            z: 50.0,
        };
        // x: cells -1 (the -50 is one cell lower), 0, 1; y: 0, 1; z: 0.
        assert_eq!(list().cells_in_box(&low, &high), vec![0, 1, 2, 4, 5, 6]);
    }

    #[test]
    fn a_box_beyond_the_list_is_clamped_to_its_cells() {
        let low = IntVec3::new(-100_000, -100_000, -100_000);
        let high = IntVec3::new(100_000, 100_000, 100_000);
        let cells = list().cells_in_int_box(&low, &high);
        assert_eq!(cells.len(), 4 * 2 * 2);
        assert_eq!(cells[0], 0);
        assert_eq!(*cells.last().unwrap(), 8 + 4 + 3);
    }

    #[test]
    fn a_query_visits_at_most_a_hundred_cells() {
        let big = CollisionList {
            min: ShortVec3::new(0, 0, 0),
            max: ShortVec3::new(9, 9, 9),
            strides: [10, 100],
            cell_size: 10,
            ..CollisionList::default()
        };
        let cells = big.cells_in_int_box(&IntVec3::new(0, 0, 0), &IntVec3::new(99, 99, 99));
        assert_eq!(cells.len(), QUERY_CELL_CAPACITY);
        // The first hundred are z 0, y 0 to 9, x 0 to 9.
        assert_eq!(cells[99], 99);
    }

    #[test]
    #[should_panic(expected = "floating-point exception")]
    fn a_corner_beyond_the_integers_stops_like_the_console() {
        let corner = Vec3 {
            x: 1e12,
            y: 0.0,
            z: 0.0,
        };
        let _ = list().cells_in_box(&corner, &corner);
    }

    #[test]
    #[should_panic(expected = "collision list: a cell index beyond 16 bits")]
    fn a_corrupt_stride_panics() {
        let mut corrupt = list();
        corrupt.strides = [4, 0xFFFF];
        let _ = corrupt.cells_in_int_box(&IntVec3::new(0, 0, 100), &IntVec3::new(0, 0, 100));
    }

    #[test]
    fn a_hit_is_remembered_with_its_colours() {
        let mut bytes = vec![0; 0x18 + 3 * 16];
        bytes[0x16..0x18].copy_from_slice(&6u16.to_be_bytes());
        for v in 0..3usize {
            let at = 0x18 + v * 16;
            bytes[at..at + 2].copy_from_slice(&(v as i16 - 1).to_be_bytes());
            bytes[at + 4..at + 6].copy_from_slice(&(7 * v as i16).to_be_bytes());
            bytes[at + 12..at + 16].copy_from_slice(&[255, v as u8, 0, 128]);
        }
        let vertices = VertexList::parse(&bytes).unwrap();
        let hit = TriangleHit {
            index: 9,
            triangle: CollisionTriangle {
                vertices: [2, 1, 0],
                ..CollisionTriangle::default()
            },
        };
        let mut last = LastHit::default();
        last.remember(None, &vertices);
        assert_eq!(last, LastHit::default());
        last.remember(Some(&hit), &vertices);
        assert_eq!(
            last.vertices[0],
            Vec3 {
                x: 1.0,
                y: 0.0,
                z: 14.0
            }
        );
        assert_eq!(
            last.vertices[2],
            Vec3 {
                x: -1.0,
                y: 0.0,
                z: 0.0
            }
        );
        assert_eq!(last.colours[1], [255.0, 1.0, 0.0, 128.0]);
    }

    #[test]
    #[should_panic(expected = "a triangle names a vertex beyond the vertex list")]
    fn a_vertex_beyond_the_list_panics() {
        let bytes = vec![0; 0x18];
        let vertices = VertexList::parse(&bytes).unwrap();
        let hit = TriangleHit::default();
        LastHit::default().remember(Some(&hit), &vertices);
    }
}
