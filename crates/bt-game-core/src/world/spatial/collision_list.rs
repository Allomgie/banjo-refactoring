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
//! which the two cell queries need. Step rest_spatial_collision_list ports
//! the rest of the plan's file:
//!
//! | Original | Rust |
//! |---|---|
//! | `func_800AA2A0` | [`CollisionList::cell_of`] (F1) |
//! | `func_800AAAE0` | [`LastHit::colours`] (F5) |
//! | `func_800AAD28` | [`LastHit::vertices`] (F6) |
//! | `func_800AAD80` | [`CollisionList::water_triangle_count`] (F7) |
//! | `func_800AADE4` | [`CollisionList::triangle_count`] (F8) |
//!
//! and [`CollisionList::parse`] (the section's byte layout; it has no
//! original function: the game keeps the section in memory and reads it
//! through pointers).
//!
//! Step k1_world adds what the queries of `segment_query`, `sphere_query` and
//! `floor_query` read: [`ModelGeometry`] (T6, the list with its vertex list),
//! the two tests of [`SurfaceFlags`] (T1, which K0-D left without methods;
//! the flag word itself stays in the root file) and
//! [`CollisionList::triangles_of`] (the run of triangles of one cell).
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

use super::{CollisionTriangle, SurfaceFlags, TriangleHit};
use bt_assets::model::{N64Vertex, VertexList};
use bt_core::math::float::{truncate_to_i32, truncate_to_u32};
use bt_core::math::vec3::{IntVec3, ShortVec3, Vec3, short_to_float};

impl SurfaceFlags {
    /// T1 \[fixed\]. Whether any bit of `other` is set (the original's
    /// `flags & mask` tested against 0: a query's skip mask, the water bits).
    pub fn intersects(self, other: SurfaceFlags) -> bool {
        self.0 & other.0 != 0
    }

    /// T1 \[fixed\]. Whether every bit of `other` is set.
    pub fn contains(self, other: SurfaceFlags) -> bool {
        self.0 & other.0 == other.0
    }
}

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

    /// F5 \[fixed, 4b; Q-4b1-5\]. The three vertex colours of the last hit,
    /// each float converted to unsigned and cut to its low byte (the original
    /// stores byte by byte, so the earlier bytes are in place when a later
    /// float stops it; the one writer, [`remember`](Self::remember), stores
    /// bytes, so 0 to 255).
    ///
    /// # Panics
    ///
    /// With the console's floating-point exception if a colour is not a number
    /// or does not fit an `i32` (its range of 0 to 255 never does).
    #[doc(alias = "func_800AAAE0")]
    pub fn colours(&self) -> [[u8; 4]; 3] {
        self.colours
            .map(|vertex| vertex.map(|colour| truncate_to_u32(colour) as u8))
    }

    /// F6 \[fixed, 4b\]. The three vertices of the last hit.
    #[doc(alias = "func_800AAD28")]
    pub fn vertices(&self) -> [Vec3; 3] {
        self.vertices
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

/// T6 \[fixed\]. The data a query runs against: a model's collision list and
/// the vertex list its triangles index.
#[derive(Clone, Copy, Debug)]
pub struct ModelGeometry<'a> {
    /// The collision list (the original's `coll`).
    pub list: &'a CollisionList,
    /// The vertices the list's triangles index (the original's `vtx_list`);
    /// its extent is [`VertexList::draw_radius`].
    pub vertices: &'a VertexList,
}

/// R-4.11: a query visits at most this many cells; further cells are left
/// out, as the original (the scratch list `D_801277A0` has room for 100).
pub const QUERY_CELL_CAPACITY: usize = 100;

impl CollisionList {
    /// T4. The collision list of a model's collision section (ROM content,
    /// big-endian): the header, the cells (4 bytes each, from +0x18) and the
    /// triangles (12 bytes each) behind them. The only place with the
    /// list's offsets.
    ///
    /// # Panics
    ///
    /// If the section is shorter than its header's counts say (the original
    /// reads the memory behind it; no model of the game is cut short).
    pub fn parse(bytes: &[u8]) -> CollisionList {
        let short = |at: usize| i16::from_be_bytes(field(bytes, at));
        let word = |at: usize| u16::from_be_bytes(field(bytes, at));
        let cell_count = usize::from(word(0x10));
        let triangle_count = usize::from(word(0x14));
        let triangles_at = 0x18 + 4 * cell_count;
        CollisionList {
            min: ShortVec3::new(short(0x00), short(0x02), short(0x04)),
            max: ShortVec3::new(short(0x06), short(0x08), short(0x0A)),
            strides: [word(0x0C), word(0x0E)],
            cell_size: short(0x12),
            cells: (0..cell_count)
                .map(|i| CollisionCell {
                    first: word(0x18 + 4 * i),
                    count: word(0x1A + 4 * i),
                })
                .collect(),
            triangles: (0..triangle_count)
                .map(|i| {
                    let at = triangles_at + 12 * i;
                    CollisionTriangle {
                        vertices: [word(at), word(at + 2), word(at + 4)],
                        unknown_06: short(at + 6),
                        flags: SurfaceFlags(u32::from_be_bytes(field(bytes, at + 8))),
                    }
                })
                .collect(),
        }
    }

    /// F1 \[fixed; O6 exception X1\]. The cell coordinates of a position,
    /// clamped to the list's lowest and highest cell (not counted from the
    /// lowest, as the box queries' indices are); all 0 for a list of one cell
    /// (cell edge 0, which the original tests first, so the division is never
    /// by 0). No caller in the game (decomp `dd255b2`).
    ///
    /// The original truncates, divides, clamps and stores axis by axis, so
    /// the axes before one that stops it are stored in `cell` (exception X1:
    /// the output stays a `&mut`).
    ///
    /// # Panics
    ///
    /// With the console's floating-point exception if a coordinate is not a
    /// number or does not fit an `i32`; the axes before it have been stored.
    #[doc(alias = "func_800AA2A0")]
    pub fn cell_of(&self, cell: &mut IntVec3, position: &Vec3) {
        if self.cell_size == 0 {
            *cell = IntVec3::new(0, 0, 0);
            return;
        }
        let size = i32::from(self.cell_size);
        let lowest = shorts(&self.min);
        let highest = shorts(&self.max);
        let position = [position.x, position.y, position.z];
        for axis in 0..3 {
            let mut coordinate = cell_coordinate(position[axis], size);
            if coordinate < i32::from(lowest[axis]) {
                coordinate = i32::from(lowest[axis]);
            }
            if coordinate > i32::from(highest[axis]) {
                coordinate = i32::from(highest[axis]);
            }
            match axis {
                0 => cell.x = coordinate,
                1 => cell.y = coordinate,
                _ => cell.z = coordinate,
            }
        }
    }

    /// F7 \[fixed\]. The number of triangles with a water bit (either of
    /// [`SurfaceFlags::WATER`]).
    #[doc(alias = "func_800AAD80")]
    pub fn water_triangle_count(&self) -> i32 {
        let count = self
            .triangles
            .iter()
            .filter(|triangle| triangle.flags.intersects(SurfaceFlags::WATER))
            .count();
        i32::try_from(count).expect("collision list: more triangles than the header can count")
    }

    /// F8 \[fixed\]. The number of triangles (the header's count). No caller
    /// in the game (decomp `dd255b2`).
    #[doc(alias = "func_800AADE4")]
    pub fn triangle_count(&self) -> u16 {
        u16::try_from(self.triangles.len())
            .expect("collision list: more triangles than the header can count")
    }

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

    /// The triangles of a cell, with their indices in the list, in the list's
    /// order (the original walks `first` to `first + count` of the triangle
    /// array behind the cells).
    ///
    /// # Panics
    ///
    /// If the cell lies beyond the list's cells or names triangles beyond the
    /// list: the original reads the bytes behind the list (a glitch candidate,
    /// no list of the game does it; DEVIATIONS).
    pub fn triangles_of(&self, cell: u16) -> impl Iterator<Item = TriangleHit> + '_ {
        let cell = self
            .cells
            .get(usize::from(cell))
            .expect("collision list: a cell index lies beyond the list's cells");
        let first = usize::from(cell.first);
        let run = self
            .triangles
            .get(first..first + usize::from(cell.count))
            .expect("collision list: a cell names triangles beyond the list's triangles");
        run.iter()
            .enumerate()
            .map(move |(i, &triangle)| TriangleHit {
                index: (first + i) as u32,
                triangle,
            })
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

/// A vertex of a triangle (`vertices[index]`, 16 bytes each behind the
/// header) for the queries that read the triangles' corners.
///
/// # Panics
///
/// If the vertex lies beyond the vertex list: the original reads the bytes
/// behind the list (a glitch candidate, no model of the game does it;
/// DEVIATIONS).
pub(super) fn vertex_of(vertices: &VertexList, index: u16) -> &N64Vertex {
    vertices
        .vertices()
        .get(usize::from(index))
        .expect("collision query: a triangle names a vertex beyond the vertex list")
}

/// A vector's three components as an array (to index them by axis).
pub(super) fn axes(vector: &Vec3) -> [f32; 3] {
    [vector.x, vector.y, vector.z]
}

/// `N` bytes of a collision section at an offset.
fn field<const N: usize>(bytes: &[u8], at: usize) -> [u8; N] {
    bytes
        .get(at..at + N)
        .and_then(|b| b.try_into().ok())
        .expect("collision list: the section is shorter than its header says")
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

/// Builders of the small lists the unit tests of the queries use.
#[cfg(test)]
pub(super) mod test_support {
    use super::*;

    /// A vertex list of the given positions with the given draw extent.
    pub fn vertex_list(positions: &[[i16; 3]], extent: u16) -> VertexList {
        let mut bytes = vec![0; 0x18 + 16 * positions.len()];
        bytes[0x14..0x16].copy_from_slice(&extent.to_be_bytes());
        bytes[0x16..0x18].copy_from_slice(&(2 * positions.len() as u16).to_be_bytes());
        for (i, position) in positions.iter().enumerate() {
            for (j, value) in position.iter().enumerate() {
                let at = 0x18 + 16 * i + 2 * j;
                bytes[at..at + 2].copy_from_slice(&value.to_be_bytes());
            }
        }
        VertexList::parse(&bytes).unwrap()
    }

    /// A triangle of three vertex numbers and flags.
    pub fn triangle(vertices: [u16; 3], flags: u32) -> CollisionTriangle {
        CollisionTriangle {
            vertices,
            flags: SurfaceFlags(flags),
            ..CollisionTriangle::default()
        }
    }

    /// A list of one cell that names all the triangles.
    pub fn one_cell(triangles: Vec<CollisionTriangle>) -> CollisionList {
        CollisionList {
            cells: vec![CollisionCell {
                first: 0,
                count: triangles.len() as u16,
            }],
            triangles,
            ..CollisionList::default()
        }
    }

    /// A vector.
    pub fn v(x: f32, y: f32, z: f32) -> Vec3 {
        Vec3 { x, y, z }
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
    fn a_section_is_parsed_big_endian_with_the_triangles_behind_the_cells() {
        let mut bytes = vec![0u8; 0x18 + 2 * 4 + 2 * 12];
        let put16 = |bytes: &mut Vec<u8>, at: usize, value: u16| {
            bytes[at..at + 2].copy_from_slice(&value.to_be_bytes());
        };
        put16(&mut bytes, 0x00, 0xFFFF); // lowest x: -1
        put16(&mut bytes, 0x0A, 3); // highest z
        put16(&mut bytes, 0x0C, 5);
        put16(&mut bytes, 0x0E, 7);
        put16(&mut bytes, 0x10, 2); // two cells
        put16(&mut bytes, 0x12, 100);
        put16(&mut bytes, 0x14, 2); // two triangles
        put16(&mut bytes, 0x18, 1); // cell 0: first
        put16(&mut bytes, 0x1A, 4); // cell 0: count
        put16(&mut bytes, 0x1E, 9); // cell 1: count
        let triangles = 0x18 + 8;
        put16(&mut bytes, triangles + 12 + 4, 6); // triangle 1: third vertex
        put16(&mut bytes, triangles + 12 + 6, 0xFFFE); // triangle 1: unknown
        bytes[triangles + 12 + 8..triangles + 12 + 12]
            .copy_from_slice(&0x0002_0020u32.to_be_bytes());
        let list = CollisionList::parse(&bytes);
        assert_eq!(list.min, ShortVec3::new(-1, 0, 0));
        assert_eq!(list.max, ShortVec3::new(0, 0, 3));
        assert_eq!((list.strides, list.cell_size), ([5, 7], 100));
        assert_eq!(
            list.cells,
            vec![
                CollisionCell { first: 1, count: 4 },
                CollisionCell { first: 0, count: 9 }
            ]
        );
        assert_eq!(list.triangles.len(), 2);
        assert_eq!(list.triangles[0], CollisionTriangle::default());
        assert_eq!(list.triangles[1].vertices, [0, 0, 6]);
        assert_eq!(list.triangles[1].unknown_06, -2);
        assert_eq!(list.triangles[1].flags, SurfaceFlags::WATER);
        assert_eq!(list.water_triangle_count(), 1);
    }

    #[test]
    #[should_panic(expected = "the section is shorter than its header says")]
    fn a_section_cut_short_panics() {
        let mut bytes = vec![0u8; 0x18];
        bytes[0x10..0x12].copy_from_slice(&1u16.to_be_bytes());
        let _ = CollisionList::parse(&bytes);
    }

    #[test]
    fn cell_of_clamps_each_axis_and_drops_below_zero_one_cell() {
        let mut cell = IntVec3::new(7, 7, 7);
        list().cell_of(
            &mut cell,
            &Vec3 {
                x: 250.0,
                y: -0.5,
                z: 99.0,
            },
        );
        // x: 2 (the highest), y: -1 clamped up to 0, z: 0.
        assert_eq!(cell, IntVec3::new(2, 0, 0));
        list().cell_of(
            &mut cell,
            &Vec3 {
                x: -150.0,
                y: 100.0,
                z: 500.0,
            },
        );
        // x: -1 - 1 = -2 clamped up to -1; y: 1; z: 5 clamped down to 1.
        assert_eq!(cell, IntVec3::new(-1, 1, 1));
    }

    #[test]
    fn cell_of_a_list_of_one_cell_is_all_zero_whatever_the_position() {
        let mut cell = IntVec3::new(1, 2, 3);
        let position = Vec3 {
            x: f32::NAN,
            y: 1e20,
            z: -1e20,
        };
        CollisionList::default().cell_of(&mut cell, &position);
        assert_eq!(cell, IntVec3::new(0, 0, 0));
    }

    #[test]
    fn cell_of_stores_the_axes_before_one_that_stops() {
        let mut cell = IntVec3::new(9, 9, 9);
        let position = Vec3 {
            x: 150.0,
            y: 1e10,
            z: 0.0,
        };
        let stopped = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            list().cell_of(&mut cell, &position);
        }));
        assert!(stopped.is_err());
        assert_eq!(cell, IntVec3::new(1, 9, 9));
    }

    #[test]
    fn the_last_hit_hands_out_its_colours_as_bytes_and_its_vertices() {
        let mut last = LastHit {
            colours: [[0.0, 1.0, 255.0, 128.0], [10.0, 20.0, 30.0, 40.0], [0.0; 4]],
            ..LastHit::default()
        };
        last.vertices[1] = Vec3 {
            x: 1.0,
            y: 2.0,
            z: 3.0,
        };
        assert_eq!(
            last.colours(),
            [[0, 1, 255, 128], [10, 20, 30, 40], [0, 0, 0, 0]]
        );
        assert_eq!(last.vertices(), last.vertices);
    }

    #[test]
    fn the_counts_read_the_triangles() {
        let list = CollisionList {
            triangles: [0, 0x20, 0x2_0000, 0x1_0000, 0x2_0020, 0x1F00]
                .map(|flags| test_support::triangle([0, 0, 0], flags))
                .to_vec(),
            ..CollisionList::default()
        };
        assert_eq!(list.water_triangle_count(), 3);
        assert_eq!(list.triangle_count(), 6);
        assert_eq!(CollisionList::default().water_triangle_count(), 0);
        assert_eq!(CollisionList::default().triangle_count(), 0);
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
    fn a_cell_lists_its_run_of_triangles_with_their_indices() {
        let triangle = |first: u16| CollisionTriangle {
            vertices: [first, 0, 0],
            ..CollisionTriangle::default()
        };
        let list = CollisionList {
            cells: vec![
                CollisionCell { first: 1, count: 2 },
                CollisionCell { first: 0, count: 0 },
            ],
            triangles: (0..4).map(triangle).collect(),
            ..CollisionList::default()
        };
        let hits: Vec<_> = list.triangles_of(0).collect();
        assert_eq!(
            hits,
            vec![
                TriangleHit {
                    index: 1,
                    triangle: triangle(1)
                },
                TriangleHit {
                    index: 2,
                    triangle: triangle(2)
                },
            ]
        );
        assert_eq!(list.triangles_of(1).count(), 0);
    }

    #[test]
    #[should_panic(expected = "a cell names triangles beyond the list's triangles")]
    fn a_run_beyond_the_triangles_panics() {
        let list = CollisionList {
            cells: vec![CollisionCell { first: 1, count: 2 }],
            triangles: vec![CollisionTriangle::default(); 2],
            ..CollisionList::default()
        };
        let _ = list.triangles_of(0);
    }

    #[test]
    #[should_panic(expected = "a cell index lies beyond the list's cells")]
    fn a_cell_beyond_the_cells_panics() {
        let _ = CollisionList::default().triangles_of(0);
    }

    #[test]
    fn the_flag_tests_look_at_any_and_at_all_bits() {
        let flags = SurfaceFlags(0x1_0020);
        assert!(flags.intersects(SurfaceFlags::WATER));
        assert!(!flags.contains(SurfaceFlags::WATER));
        assert!(flags.contains(SurfaceFlags::TWO_SIDED));
        assert!(!SurfaceFlags(0).intersects(SurfaceFlags(u32::MAX)));
        assert!(SurfaceFlags(0).contains(SurfaceFlags(0)));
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
