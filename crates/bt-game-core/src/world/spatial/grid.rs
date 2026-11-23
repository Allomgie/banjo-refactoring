//! The cube grid: building it, the cube of a position and an id, the cubes
//! around a position, the grid's shape and the node counts per grid layer
//! (`core2/1E96E60.c`, `core2/1EAC200.c`).
//!
//! Wave 4b's step K0-D declared the record `g1/spatial_grid.md` T4, the grid's
//! shape as the culling and the leaves read it ([`GridLayout`]); the records
//! [`Cube`] and [`CubeGrid`] are declared in the module root, with
//! [`CubeRef`] (whose three small functions `func_800BD948`, `func_800BDB9C`
//! and `func_800BDC44` are there too). The plan's rest `rest_spatial_grid_a`
//! (this part) ports, from `core2/1E96E60.c`:
//!
//! | Original | Rust |
//! |---|---|
//! | `func_800BD570`, `func_800BD5DC` | [`init_cube_grid`], [`free_cube_grid`] (F3, F17: the leaf's steps) |
//! | `func_800BD594` | [`fill_draw_lists`] (F16) |
//! | `func_800BD64C` | [`CubeGrid::clamped_coordinates`] (F4) |
//! | `func_800BD708` | [`CubeGrid::cube_range`] (F5), with [`CubeGrid::cube_range_into`] |
//! | `func_800BD860` | [`CubeGrid::coordinates_of`] (F6) |
//! | `func_800BD948`, `func_800BDB9C`, `func_800BDC44` | [`CubeRef::id`] (F7), [`CubeRef::from_id`] (F9), [`CubeRef::OUTSIDE`] and [`CubeGrid::outside_cube`] (F13): in the module root, compared here |
//! | `func_800BD97C` | [`CubeGrid::cube_id_at`] (F8) |
//! | `func_800BDAD4` | [`CubeGrid::cube_at_coordinates`] (F10) |
//! | `func_800BDBC4`, `func_800BDBEC` | [`CubeGrid::cube_at`] (F11), [`CubeGrid::cube_at_point`] (F12) |
//! | `func_800BDC50`, `func_800BDC5C` | [`CubeGrid::cube_count`] (F14), [`CubeGrid::cube_size`] (F15) |
//! | `func_800BDC68`, `func_800BDC90` | [`read_cubes`], [`read_cube_extras`] (F18, F19: the leaf's steps) |
//! | `func_800BDCB8`, `func_800BDCDC` | [`spawn_placed_actors`], [`finish_cube_setup`] (F20: the leaf's steps) |
//!
//! and the accessors [`CubeGrid::cube`] and [`CubeGrid::cube_mut`] (the 4b
//! pattern, case 4: a cube's two ranges). `func_800BD600` (the grid's
//! defragmentation) is dropped (D-20: the arrays are owned vectors).
//!
//! The plan's rest `rest_spatial_grid_b` (this file's second part) ports the
//! neighbourhood queries, the shape getters, the zones' registration and the
//! node counts per layer:
//!
//! | Original | Rust |
//! |---|---|
//! | `func_800BDD00` | [`register_cube_zones`] (F20: the leaf's step) |
//! | `func_800BDD24` | [`Spatial::find_cubes_with_nodes_around`] (F21) |
//! | `func_800BE09C` | [`CubeGrid::cubes_with_props_around`] (F22) |
//! | `func_800BE3F8`, `func_800BE444` | [`CubeGrid::cubes_around`], [`CubeGrid::cubes_around_and_outside`] (F23, F24) |
//! | `func_800BE52C` | [`CubeGrid::all_cubes`] (F26) |
//! | `func_800BE554`, `func_800BE58C` | [`CubeGrid::coordinate_bounds`], [`CubeGrid::dimensions_and_strides`] (F27, F28) |
//! | `func_800BE5C4` | [`CubeGrid::plain_node_count_mut`] (F29) |
//! | `func_800D2CD0` | [`count_layer_nodes`] (F31) |
//! | `func_800D2E4C`, `func_800D2E90` | [`Spatial::free_layer_counts`], [`Spatial::layer_has_nodes`] (F32, F33) |
//!
//! `func_800BE4C4` (the re-pointing of the markers after the prop array moved,
//! C17) and `func_800D2EE4` (the defragmentation of the layer counts, C22) are
//! dropped (D-20, 4b §5.4). The prop search (`core2/1EC4CC0.c`) is in
//! [`nearest_prop`](super::nearest_prop).
//!
//! Original globals: `D_80128410` (0x48 bytes, five views) and `D_80128454`
//! are [`Spatial::grid`](super::Spatial::grid); the original's `D_80128450`
//! (the inverse cube size) is its field `inverse_cube_size`, `D_80128434` the
//! cube count, `D_8012844C` the cube size, `D_80128444` the outside cube.
//!
//! Equivalence decisions:
//!
//! * **A cube is its id.** The original hands out and takes pointers into the
//!   grid's array (or `D_80128444`, the outside cube); the port uses
//!   [`CubeRef`], the index (-1 for the outside cube). The original's pointer
//!   is the array's address plus 8 times the index, in 32-bit arithmetic: the
//!   port's index is the same sum in 32 bits, which differs from the pointer
//!   only for an index beyond 2^29 (no grid of the game has 2^29 cubes).
//! * **Stops leave earlier stores.** [`CubeGrid::clamped_coordinates`] stores
//!   each axis before it converts the next, and [`CubeGrid::cube_range_into`]
//!   each corner (`g1/spatial_grid.md` X1, Q-4b1-5); a conversion that stops
//!   the game is a panic of `truncate_to_i32`, with the earlier axes stored.
//!   [`CubeGrid::cube_range`] (the plan's form: a returned pair) is
//!   `cube_range_into` on locals, so the pair is gone with the panic.
//! * **The divisions of [`CubeGrid::coordinates_of`]** by the two strides are
//!   Rust's `/`: a stride of 0 (or the minimum divided by -1) panics, as the
//!   original's checked divisions stop the game (Q-4b1-6: the callers' grids
//!   have strides of 1 or more).
//! * **Narrowed domain:** [`CubeGrid::coordinates_of`] panics for the outside
//!   cube: the original computes with the outside cube's address, which lies
//!   wherever the data segment put it, and its caller does not exist (no
//!   caller in the game).
//! * **The neighbourhood's two orders are the original's two loops.** With the
//!   query's centre at least one cube from each face of the grid the 27 cubes
//!   come z outermost, then y, then x, without a test of the bounds; at the
//!   edge x outermost, then y, then z, each coordinate tested against the
//!   grid (`CubeGrid::neighbours`). The centre is the position times the
//!   inverse cube size **less the lowest cube's coordinate as a float**, then
//!   truncated: no step down for a negative coordinate, and not the
//!   truncation of F8 followed by the subtraction (`g1/spatial_grid.md` H2
//!   says "truncated, less the lowest coordinate"; the assembly subtracts in
//!   the float). All indices are sums in 32 bits.
//! * **The lists are returned.** The original's three static lists
//!   (`D_80128458`, `D_801284C8`, `D_80128538`: pointers and a terminating
//!   zero) are the returned `Vec`s; only the node query's is state
//!   ([`Spatial::nearby_node_cubes`], which the trigger walk reads while a
//!   handler may ask again, Q-4b1-8).
//! * **A cube counts when its count is not 0** (`func_800E9DC4`,
//!   `func_800E9DCC`: the halfword, sign-extended: a negative count counts).
//!   The layer count adds a cube's node count only if its node range has a
//!   first element (a start other than 0), as the original tests the
//!   pointer `func_800E9D68` gives; each layer's sum is a halfword and
//!   wraps. A grid with a negative number of layers panics (the original asks
//!   the heap for a negative size).
//! * **`func_800BE58C` copies three words** from the strides on (the third is
//!   the cube count); [`CubeGrid::dimensions_and_strides`] hands out the two
//!   strides, the only ones a caller reads.
//! * **Reads beside the arrays panic** with a message of their own: a walk to
//!   an index beside the cube array, a plain-node byte beside its array, a
//!   layer beside the counts (a grid that was built has no such index; the
//!   original would read beside a block).
//! * **\[D\] K&R and `int` without a result:** `func_800BDBC4` is declared
//!   without parameters and passes the position through the register (its
//!   caller `func_800BDBEC` builds the whole-unit position in a local);
//!   `func_800BD594`, `func_800BDC68` and `func_800BDC90` are declared `int`
//!   and return nothing a caller reads. The port's `cube_at` takes the
//!   position, and the three functions return nothing.
//! * **`func_800BD594`'s argument** is the draw list the callees fill; the
//!   port's callees reach the frame's lists through the world, and the
//!   argument only passes through ([`fill_draw_lists`]).
//! * **`func_800D2E4C` frees and clears.** The counts are `None` and the layer
//!   count 0 (the original frees the block if there is one and clears the
//!   pointer and the count; the heap's free is the vector's drop).

use super::{Cube, CubeGrid, CubeRef, GridWorld, Spatial, SpatialState};
use crate::actors::framework::props::storage::{node_count, prop_count};
use crate::actors::framework::world::FrameworkWorld;
use crate::world::manager::{ManagerWorld, MapOptions};
use crate::world::scene::SceneWorld;
use bt_assets::level::stream::Reader;
use bt_core::math::float::truncate_to_i32;
use bt_core::math::vec3::{IntVec3, Vec3, float_to_int, subtract_int};
use bt_render::gfx::display_list::DisplayList;

/// T4 \[fixed\]. The grid's shape, as the culling and the leaves read it (copies; state, not a call).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct GridLayout {
    pub min: IntVec3,
    pub max: IntVec3,
    pub dimensions: IntVec3,
    pub strides: [i32; 2],
    pub cube_count: i32,
}

/// One axis of a vector of whole numbers (0 is x, 1 is y, 2 is z).
fn axis_of(vector: &IntVec3, axis: usize) -> i32 {
    match axis {
        0 => vector.x,
        1 => vector.y,
        _ => vector.z,
    }
}

/// Stores one axis of a vector of whole numbers.
fn set_axis(vector: &mut IntVec3, axis: usize, value: i32) {
    match axis {
        0 => vector.x = value,
        1 => vector.y = value,
        _ => vector.z = value,
    }
}

impl CubeGrid {
    /// A cube's two ranges (4b's pattern, case 4): the cube of the array, or
    /// the outside cube.
    ///
    /// # Panics
    ///
    /// For an id that is no cube of the array (negative but not the outside
    /// cube, or beyond the array), and for a grid without an array.
    pub fn cube(&self, cube: CubeRef) -> &Cube {
        if cube == CubeRef::OUTSIDE {
            return &self.outside;
        }
        let index =
            usize::try_from(cube.0).expect("cube: a negative id that is not the outside cube");
        &self
            .cubes
            .as_ref()
            .expect("cube: the grid has no cube array")[index]
    }

    /// As [`CubeGrid::cube`], to change.
    ///
    /// # Panics
    ///
    /// As [`CubeGrid::cube`].
    pub fn cube_mut(&mut self, cube: CubeRef) -> &mut Cube {
        if cube == CubeRef::OUTSIDE {
            return &mut self.outside;
        }
        let index =
            usize::try_from(cube.0).expect("cube_mut: a negative id that is not the outside cube");
        &mut self
            .cubes
            .as_mut()
            .expect("cube_mut: the grid has no cube array")[index]
    }

    /// F4 \[fixed; O6 exception X1\]. The cube coordinates of a position,
    /// clamped to the grid; one less than the quotient for a negative
    /// coordinate. Each axis is stored before the next is converted.
    ///
    /// # Panics
    ///
    /// With the console's floating-point exception if an axis' product does
    /// not fit an `i32` (or the position is not a number); the axes before it
    /// are stored in `coordinates`.
    #[doc(alias = "func_800BD64C")]
    pub fn clamped_coordinates(&self, coordinates: &mut IntVec3, position: &Vec3) {
        let position = [position.x, position.y, position.z];
        for (axis, value) in position.into_iter().enumerate() {
            // The step down for a negative value is made on the float, before
            // the conversion (the original adds -1.0 to the product).
            let converted = if value >= 0.0 {
                truncate_to_i32(self.inverse_cube_size * value)
            } else {
                truncate_to_i32(self.inverse_cube_size * value + -1.0)
            };
            let mut cube = converted;
            if cube < axis_of(&self.min, axis) {
                cube = axis_of(&self.min, axis);
            }
            if axis_of(&self.max, axis) < cube {
                cube = axis_of(&self.max, axis);
            }
            set_axis(coordinates, axis, cube);
        }
    }

    /// F5 \[fixed, 4b; Q-4b1-5\]. The lowest and highest cube coordinates of
    /// the box around both points grown by the margin; the low corner
    /// clamped from below, the high corner from above only, as the original.
    ///
    /// # Panics
    ///
    /// As [`CubeGrid::cube_range_into`]; the pair is lost with the panic.
    #[doc(alias = "func_800BD708")]
    pub fn cube_range(&self, from: &Vec3, to: &Vec3, margin: f32) -> (IntVec3, IntVec3) {
        let mut low = IntVec3::default();
        let mut high = IntVec3::default();
        self.cube_range_into(from, to, margin, &mut low, &mut high);
        (low, high)
    }

    /// F5's form that stores as the original does (X1, Q-4b1-5): the corners
    /// go into the caller's two vectors one by one, per axis the low corner,
    /// then the high corner, so that a conversion that stops the game leaves
    /// the earlier corners stored. [`CubeGrid::cube_range`] is this on two
    /// locals; the oracle compares the stores of a stop through this form.
    ///
    /// # Panics
    ///
    /// With the console's floating-point exception if a corner does not fit
    /// an `i32` (or a coordinate is not a number); the corners before it are
    /// stored.
    #[doc(alias = "func_800BD708")]
    pub fn cube_range_into(
        &self,
        from: &Vec3,
        to: &Vec3,
        margin: f32,
        low: &mut IntVec3,
        high: &mut IntVec3,
    ) {
        let from = [from.x, from.y, from.z];
        let to = [to.x, to.y, to.z];
        for axis in 0..3 {
            let (a, b) = (from[axis], to[axis]);
            // The lower of the two coordinates, less the margin, converted
            // and clamped from below only.
            let lower = if a <= b { a } else { b };
            let mut low_corner = self.corner_coordinate(lower - margin);
            if low_corner < axis_of(&self.min, axis) {
                low_corner = axis_of(&self.min, axis);
            }
            set_axis(low, axis, low_corner);
            // The higher one, plus the margin, clamped from above only.
            let upper = if b <= a { a } else { b };
            let mut high_corner = self.corner_coordinate(upper + margin);
            if axis_of(&self.max, axis) < high_corner {
                high_corner = axis_of(&self.max, axis);
            }
            set_axis(high, axis, high_corner);
        }
    }

    /// The cube coordinate of a corner of a box (not clamped): the product
    /// with the inverse cube size, one less for a negative corner.
    fn corner_coordinate(&self, bound: f32) -> i32 {
        if bound >= 0.0 {
            truncate_to_i32(bound * self.inverse_cube_size)
        } else {
            truncate_to_i32(bound * self.inverse_cube_size + -1.0)
        }
    }

    /// F6 \[fixed\]. The cube coordinates of a cube of the array (not the
    /// outside cube). No caller in the game (decomp `dd255b2`).
    ///
    /// # Panics
    ///
    /// For the outside cube (a narrowed domain, see the module's equivalence
    /// decisions), and as the original's checked divisions stop the game when
    /// a stride is 0.
    #[doc(alias = "func_800BD860")]
    pub fn coordinates_of(&self, cube: CubeRef) -> IntVec3 {
        assert!(
            cube != CubeRef::OUTSIDE,
            "coordinates_of: the outside cube has no coordinates"
        );
        let index = cube.0;
        let [row, layer] = self.strides;
        let z = index / layer;
        let rest = index.wrapping_sub(z.wrapping_mul(layer));
        let y = rest / row;
        let x = rest.wrapping_sub(y.wrapping_mul(row));
        IntVec3::new(
            x.wrapping_add(self.min.x),
            y.wrapping_add(self.min.y),
            z.wrapping_add(self.min.z),
        )
    }

    /// The cube coordinates of a whole-unit position, as F8 computes them: the
    /// product with the inverse cube size truncated, one less for a negative
    /// coordinate (not clamped).
    ///
    /// # Panics
    ///
    /// With the console's floating-point exception if a product does not fit
    /// an `i32`.
    fn unclamped_coordinates(&self, position: &IntVec3) -> IntVec3 {
        let convert = |coordinate: i32| {
            // The coordinate is converted to a float before the product.
            let scaled = coordinate as f32 * self.inverse_cube_size;
            if coordinate >= 0 {
                truncate_to_i32(scaled)
            } else {
                truncate_to_i32(scaled + -1.0)
            }
        };
        IntVec3::new(
            convert(position.x),
            convert(position.y),
            convert(position.z),
        )
    }

    /// Whether cube coordinates lie inside the grid (the lowest and highest
    /// cube coordinates themselves are inside).
    fn holds(&self, cube: &IntVec3) -> bool {
        (0..3).all(|axis| {
            axis_of(&self.min, axis) <= axis_of(cube, axis)
                && axis_of(cube, axis) <= axis_of(&self.max, axis)
        })
    }

    /// The index of a cube of the grid's coordinates: x fastest, then y, then z
    /// (32-bit arithmetic, as the original's pointer sum).
    fn index_of(&self, cube: &IntVec3) -> i32 {
        let mut relative = IntVec3::default();
        subtract_int(&mut relative, cube, &self.min);
        let [row, layer] = self.strides;
        relative
            .x
            .wrapping_add(relative.y.wrapping_mul(row))
            .wrapping_add(relative.z.wrapping_mul(layer))
    }

    /// F8 \[fixed, 4b\]. The id of the cube a whole-unit position lies in; -1 outside the grid.
    ///
    /// # Panics
    ///
    /// With the console's floating-point exception if a coordinate's product
    /// does not fit an `i32`; the three conversions come before any result.
    #[doc(alias = "func_800BD97C")]
    pub fn cube_id_at(&self, position: &IntVec3) -> i32 {
        let cube = self.unclamped_coordinates(position);
        if !self.holds(&cube) {
            return -1;
        }
        self.index_of(&cube)
    }

    /// F10 \[fixed, 4b\]. The cube of cube coordinates; the outside cube beyond the grid.
    #[doc(alias = "func_800BDAD4")]
    pub fn cube_at_coordinates(&self, coordinates: &IntVec3) -> CubeRef {
        if !self.holds(coordinates) {
            return CubeRef::OUTSIDE;
        }
        CubeRef(self.index_of(coordinates))
    }

    /// F11 \[fixed, 4b\]. The cube of a whole-unit position. \[D\]: K&R, the position passes through.
    ///
    /// # Panics
    ///
    /// As [`CubeGrid::cube_id_at`].
    #[doc(alias = "func_800BDBC4")]
    pub fn cube_at(&self, position: &IntVec3) -> CubeRef {
        CubeRef::from_id(self.cube_id_at(position))
    }

    /// F12 \[fixed\]. The cube of a position, each coordinate truncated. No caller in the game (decomp `dd255b2`).
    ///
    /// # Panics
    ///
    /// With the console's floating-point exception if a coordinate does not
    /// fit an `i32`, and as [`CubeGrid::cube_id_at`].
    #[doc(alias = "func_800BDBEC")]
    pub fn cube_at_point(&self, position: &Vec3) -> CubeRef {
        let whole = IntVec3::new(
            truncate_to_i32(position.x),
            truncate_to_i32(position.y),
            truncate_to_i32(position.z),
        );
        self.cube_at(&whole)
    }

    /// F13 \[fixed, 4b\]. The outside cube.
    #[doc(alias = "func_800BDC44")]
    pub fn outside_cube(&self) -> CubeRef {
        CubeRef::OUTSIDE
    }

    /// F14 \[fixed\]. The number of cubes. No caller in the game (decomp `dd255b2`).
    #[doc(alias = "func_800BDC50")]
    pub fn cube_count(&self) -> i32 {
        self.cube_count
    }

    /// F15 \[fixed, 4b\]. The cube's edge in units.
    #[doc(alias = "func_800BDC5C")]
    pub fn cube_size(&self) -> i32 {
        i32::from(self.cube_size)
    }
}

impl CubeGrid {
    /// The cube of the array at an index: the strides' sum, which is the
    /// cube's place in the array.
    ///
    /// # Panics
    ///
    /// If the grid has no array, or the index lies beside it (a read beside a
    /// block in the original; a grid that was built has strides and
    /// dimensions that agree with its array, so no query reaches this).
    fn cube_in_array(&self, index: i32) -> &Cube {
        let cubes = self
            .cubes
            .as_ref()
            .expect("cube_in_array: a query on a grid without a cube array");
        usize::try_from(index)
            .ok()
            .and_then(|at| cubes.get(at))
            .expect("cube_in_array: an index beside the cube array (strides and dimensions disagree with it)")
    }

    /// H2 \[preferred\]. The centre of a neighbourhood query: per axis the
    /// position times the inverse cube size, less the grid's lowest
    /// coordinate **in floating point**, then truncated (no step down for
    /// negative coordinates, unlike F8, and the truncation after the
    /// subtraction, not before it: the original subtracts the lowest
    /// coordinate as a float).
    ///
    /// # Panics
    ///
    /// With the console's floating-point exception if an axis' value does not
    /// fit an `i32`; nothing is stored before the three conversions are done.
    fn neighbourhood_centre(&self, position: &IntVec3) -> IntVec3 {
        let convert = |coordinate: i32, lowest: i32| {
            truncate_to_i32(coordinate as f32 * self.inverse_cube_size - lowest as f32)
        };
        IntVec3::new(
            convert(position.x, self.min.x),
            convert(position.y, self.min.y),
            convert(position.z, self.min.z),
        )
    }

    /// H1 \[preferred\]. The cubes of the 27 around a centre (grid-relative
    /// cube coordinates) for which `wanted` holds, in the original's order:
    /// with the centre at least one cube from each face of the grid (every
    /// axis strictly between 0 and its dimension less one) z outermost, then
    /// y, then x, without a test of the bounds; otherwise x outermost, then
    /// y, then z, each cube coordinate tested against the grid. Indices are
    /// sums in 32 bits.
    ///
    /// # Panics
    ///
    /// As [`CubeGrid::cube_in_array`], for a cube the walk reaches.
    fn neighbours(&self, centre: &IntVec3, wanted: impl Fn(&Cube) -> bool) -> Vec<CubeRef> {
        let [row, layer] = self.strides;
        let dimensions = &self.dimensions;
        let inside = |centre: i32, dimension: i32| centre > 0 && centre < dimension.wrapping_sub(1);
        let mut found = Vec::new();
        let mut take = |index: i32| {
            if wanted(self.cube_in_array(index)) {
                found.push(CubeRef(index));
            }
        };
        if inside(centre.x, dimensions.x)
            && inside(centre.y, dimensions.y)
            && inside(centre.z, dimensions.z)
        {
            let first = centre
                .x
                .wrapping_sub(1)
                .wrapping_add(centre.y.wrapping_sub(1).wrapping_mul(row))
                .wrapping_add(centre.z.wrapping_sub(1).wrapping_mul(layer));
            for z in 0..3i32 {
                for y in 0..3i32 {
                    for x in 0..3i32 {
                        take(
                            first
                                .wrapping_add(z.wrapping_mul(layer))
                                .wrapping_add(y.wrapping_mul(row))
                                .wrapping_add(x),
                        );
                    }
                }
            }
        } else {
            for x in around(centre.x).filter(|&x| 0 <= x && x < dimensions.x) {
                for y in around(centre.y).filter(|&y| 0 <= y && y < dimensions.y) {
                    for z in around(centre.z).filter(|&z| 0 <= z && z < dimensions.z) {
                        take(
                            x.wrapping_add(y.wrapping_mul(row))
                                .wrapping_add(z.wrapping_mul(layer)),
                        );
                    }
                }
            }
        }
        found
    }

    /// F22 \[fixed\]. The cubes with props among the 27 around a whole-unit
    /// position, in the order of H1 (it differs between the grid's inside
    /// and its edge). The original fills the caller's list and returns the
    /// count; a cube has props when its prop count is not 0.
    ///
    /// # Panics
    ///
    /// With the console's floating-point exception if a coordinate's product
    /// does not fit an `i32`; for a cube the walk reaches that the grid's
    /// array does not hold (a read beside the array in the original).
    #[doc(alias = "func_800BE09C")]
    pub fn cubes_with_props_around(&self, position: &IntVec3) -> Vec<CubeRef> {
        let centre = self.neighbourhood_centre(position);
        self.neighbours(&centre, |cube| prop_count(cube.props) != 0)
    }

    /// F23 \[fixed, 4b\]. As F22 for a position of floats (converted first,
    /// each coordinate truncated: it can stop).
    ///
    /// # Panics
    ///
    /// With the console's floating-point exception if a coordinate does not
    /// fit an `i32`; and as [`CubeGrid::cubes_with_props_around`].
    #[doc(alias = "func_800BE3F8")]
    pub fn cubes_around(&self, position: &Vec3) -> Vec<CubeRef> {
        let mut whole = IntVec3::default();
        float_to_int(&mut whole, position);
        self.cubes_with_props_around(&whole)
    }

    /// F24 \[fixed, 4b\]. As F23, then the outside cube if it has props.
    ///
    /// # Panics
    ///
    /// As [`CubeGrid::cubes_around`].
    #[doc(alias = "func_800BE444")]
    pub fn cubes_around_and_outside(&self, position: &Vec3) -> Vec<CubeRef> {
        let mut cubes = self.cubes_around(position);
        if prop_count(self.outside.props) != 0 {
            cubes.push(CubeRef::OUTSIDE);
        }
        cubes
    }

    /// F26 \[fixed\]. Every cube of the array, by ascending id (the original
    /// hands out the array's start and its end, the start plus the count of
    /// cubes). The count is the grid's field, not the array's length.
    #[doc(alias = "func_800BE52C")]
    pub fn all_cubes(&self) -> impl Iterator<Item = CubeRef> + use<> {
        (0..self.cube_count).map(CubeRef)
    }

    /// F27 \[fixed\]. The lowest and the highest cube coordinates. K&R: the
    /// prop search passes a third argument it does not take.
    #[doc(alias = "func_800BE554")]
    pub fn coordinate_bounds(&self) -> (IntVec3, IntVec3) {
        (self.min, self.max)
    }

    /// F28 \[fixed\]. The dimensions and the two strides. (The original
    /// copies three words from the strides on, the cube count among them;
    /// no caller reads the third.)
    #[doc(alias = "func_800BE58C")]
    pub fn dimensions_and_strides(&self) -> (IntVec3, [i32; 2]) {
        (self.dimensions, self.strides)
    }

    /// F29 \[fixed, 4b\]. A cube's count of plain node props: the byte of the
    /// plain-node array at the cube's index, or the outside cube's own byte.
    ///
    /// # Panics
    ///
    /// For a cube whose index lies beside the plain-node array (a read beside
    /// a block in the original; the array has a byte per cube).
    #[doc(alias = "func_800BE5C4")]
    pub fn plain_node_count_mut(&mut self, cube: CubeRef) -> &mut u8 {
        if cube == CubeRef::OUTSIDE {
            return &mut self.outside_plain_nodes;
        }
        usize::try_from(cube.0)
            .ok()
            .and_then(|at| self.plain_nodes.get_mut(at))
            .expect("plain_node_count_mut: a cube beside the plain-node array")
    }
}

/// The three cube coordinates around a centre, `centre - 1` up to `centre +
/// 1`, as the original's loop `for (c = centre - 1; c < centre + 2; c++)`
/// runs them (32-bit arithmetic: a centre at the end of the range gives
/// none).
fn around(centre: i32) -> impl Iterator<Item = i32> {
    let first = centre.wrapping_sub(1);
    let end = centre.wrapping_add(2);
    (0..3i32)
        .map(move |step| first.wrapping_add(step))
        .take_while(move |&coordinate| coordinate < end)
}

impl<W> Spatial<W> {
    /// F21 \[fixed; O8\]. Finds the cubes with node props among the 27 around
    /// a whole-unit position, stores them in `nearby_node_cubes` (replacing
    /// the last query's) and returns their number. A cube has node props when
    /// its node count is not 0.
    ///
    /// # Panics
    ///
    /// With the console's floating-point exception if a coordinate's product
    /// does not fit an `i32` (the list stays as it was); for a cube the walk
    /// reaches that the grid's array does not hold.
    #[doc(alias = "func_800BDD24")]
    pub fn find_cubes_with_nodes_around(&mut self, position: &IntVec3) -> usize {
        let centre = self.grid.neighbourhood_centre(position);
        self.nearby_node_cubes = self
            .grid
            .neighbours(&centre, |cube| node_count(cube.nodes) != 0);
        self.nearby_node_cubes.len()
    }

    /// F32 \[fixed\]. Frees the counts; the layer count becomes 0. \[D\]:
    /// `int` without a result.
    #[doc(alias = "func_800D2E4C")]
    pub fn free_layer_counts(&mut self) {
        self.layer_node_counts = None;
        self.layer_count = 0;
    }

    /// F33 \[fixed\]. Whether a layer has node props; `false` outside
    /// `0..layer_count`.
    ///
    /// # Panics
    ///
    /// For a layer inside the layer count that the counts do not hold (no
    /// counts, or fewer: a read beside a block in the original).
    #[doc(alias = "func_800D2E90")]
    pub fn layer_has_nodes(&self, layer: i32) -> bool {
        if layer < 0 || layer >= self.layer_count {
            return false;
        }
        let counts = self
            .layer_node_counts
            .as_ref()
            .expect("layer_has_nodes: a layer of a count that has no counts");
        let count = counts
            .get(layer as usize)
            .expect("layer_has_nodes: a layer beside the counts");
        *count != 0
    }
}

/// F3 \[fixed\]. Builds the grid for the map (the leaf's step).
#[doc(alias = "func_800BD570")]
pub fn init_cube_grid<W: GridWorld>(world: &mut W) {
    world.build_cube_grid();
}

/// F16 \[fixed\]. Fills the frame's draw lists: on a map that draws all
/// actors through the framework's fill, else through the scene's walk over
/// the visible cubes. \[D\]: `int` without a result.
#[doc(alias = "func_800BD594")]
pub fn fill_draw_lists<W: ManagerWorld + FrameworkWorld + SceneWorld>(
    world: &mut W,
    list: &mut DisplayList,
) {
    if world.map_has(MapOptions::DRAWS_ALL_ACTORS) {
        world.fill_draw_lists_with_actors(list);
    } else {
        world.collect_visible_cubes();
    }
}

/// F17 \[fixed\]. Frees the grid (the leaf's step).
#[doc(alias = "func_800BD5DC")]
pub fn free_cube_grid<W: GridWorld>(world: &mut W) {
    world.free_cube_grid_storage();
}

/// F18 \[fixed\]. Reads the cubes' section of the set-up file (the leaf's step).
#[doc(alias = "func_800BDC68")]
pub fn read_cubes<W: GridWorld>(world: &mut W, setup: &mut Reader) {
    world.read_cube_section(setup);
}

/// F19 \[fixed\]. Reads the cubes' second section (the leaf's step). \[D\]: `int` without a result.
#[doc(alias = "func_800BDC90")]
pub fn read_cube_extras<W: GridWorld>(world: &mut W, setup: &mut Reader) {
    world.read_cube_extra_section(setup);
}

/// F20 \[fixed, 4b\]. The leaf's step that spawns the actors the cubes place.
#[doc(alias = "func_800BDCB8")]
pub fn spawn_placed_actors<W: GridWorld>(world: &mut W) {
    world.spawn_actors_in_cubes();
}

/// F20 \[fixed, 4b\]. The leaf's step that finishes the cubes' set-up.
#[doc(alias = "func_800BDCDC")]
pub fn finish_cube_setup<W: GridWorld>(world: &mut W) {
    world.finish_cubes();
}

/// F20 \[fixed, 4b\]. The leaf's step that collects the zones the cubes hold.
#[doc(alias = "func_800BDD00")]
pub fn register_cube_zones<W: GridWorld>(world: &mut W) {
    world.collect_zones_in_cubes();
}

/// F31 \[fixed\]. Counts the node props of every grid layer (y): a zeroed
/// count per layer, then every cube in the order y, x, z. A cube counts when
/// its node range has a first element (a start other than 0); each layer's
/// sum is a halfword (it wraps).
///
/// # Panics
///
/// For a grid with a negative number of layers (the original asks the heap
/// for a negative size), and for a cube the walk reaches that the grid's
/// array does not hold (a read beside the array in the original).
#[doc(alias = "func_800D2CD0")]
pub fn count_layer_nodes<W: SpatialState>(world: &mut W) {
    let grid = &world.spatial().grid;
    let (dimensions, [row, layer]) = grid.dimensions_and_strides();
    let layers = usize::try_from(dimensions.y)
        .expect("count_layer_nodes: a grid with a negative number of layers");
    let mut counts = vec![0i16; layers];
    for (y, sum) in counts.iter_mut().enumerate() {
        for x in 0..dimensions.x {
            for z in 0..dimensions.z {
                let index = (y as i32)
                    .wrapping_mul(row)
                    .wrapping_add(x)
                    .wrapping_add(z.wrapping_mul(layer));
                let nodes = grid.cube_in_array(index).nodes;
                if nodes.start != 0 {
                    *sum = sum.wrapping_add(nodes.count);
                }
            }
        }
    }
    let spatial = world.spatial_mut();
    spatial.layer_count = dimensions.y;
    spatial.layer_node_counts = Some(counts);
}

#[cfg(test)]
mod tests {
    use super::*;
    use bt_core::collections::RunHandle;

    /// A grid of 3 x 3 x 3 cubes of edge 500, the lowest cube (-1, -1, -1).
    fn grid() -> CubeGrid {
        CubeGrid {
            cubes: Some(vec![Cube::default(); 27]),
            min: IntVec3::new(-1, -1, -1),
            max: IntVec3::new(1, 1, 1),
            strides: [3, 9],
            cube_count: 27,
            dimensions: IntVec3::new(3, 3, 3),
            cube_size: 500,
            inverse_cube_size: 1.0 / 500.0,
            ..CubeGrid::default()
        }
    }

    #[test]
    fn a_position_is_clamped_to_the_grid() {
        let grid = grid();
        let mut cube = IntVec3::default();
        grid.clamped_coordinates(&mut cube, &Vec3::new(250.0, -250.0, 100_000.0));
        assert_eq!(cube, IntVec3::new(0, -1, 1));
        grid.clamped_coordinates(&mut cube, &Vec3::new(-100_000.0, 499.0, 500.0));
        assert_eq!(cube, IntVec3::new(-1, 0, 1));
    }

    #[test]
    fn a_negative_coordinate_is_one_cube_further_down() {
        let grid = grid();
        let mut cube = IntVec3::default();
        // -0.0 is not below zero; -1 is already in the cube below.
        grid.clamped_coordinates(&mut cube, &Vec3::new(-0.0, -1.0, -500.0));
        assert_eq!(cube, IntVec3::new(0, -1, -1));
    }

    #[test]
    fn a_stop_leaves_the_axes_before_it_stored() {
        let grid = grid();
        let mut cube = IntVec3::new(9, 9, 9);
        let stopped = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            grid.clamped_coordinates(&mut cube, &Vec3::new(750.0, 1.0e15, 0.0));
        }));
        assert!(stopped.is_err());
        assert_eq!(cube, IntVec3::new(1, 9, 9));
    }

    #[test]
    fn a_range_is_clamped_from_one_side_only() {
        let grid = grid();
        let (low, high) = grid.cube_range(
            &Vec3::new(900.0, 0.0, -10_000.0),
            &Vec3::new(100.0, 10.0, 0.0),
            0.0,
        );
        // x: 100..900 is cubes 0 and 1; y: 0..10 is cube 0; z: -10000..0 is
        // far below the grid: the low corner is clamped, the high one is 0.
        assert_eq!((low, high), (IntVec3::new(0, 0, -1), IntVec3::new(1, 0, 0)));
        // Above the grid the low corner is not clamped, the high one is.
        let (low, high) = grid.cube_range(
            &Vec3::new(5000.0, 0.0, 0.0),
            &Vec3::new(6000.0, 0.0, 0.0),
            0.0,
        );
        assert_eq!((low.x, high.x), (10, 1));
    }

    #[test]
    fn a_stopped_range_keeps_the_corners_before_it() {
        let grid = grid();
        let mut low = IntVec3::new(7, 7, 7);
        let mut high = IntVec3::new(7, 7, 7);
        let stopped = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            grid.cube_range_into(
                &Vec3::new(0.0, 0.0, 0.0),
                &Vec3::new(0.0, 0.0, 1.0e15),
                0.0,
                &mut low,
                &mut high,
            );
        }));
        assert!(stopped.is_err());
        assert_eq!(low, IntVec3::new(0, 0, 0));
        assert_eq!(high, IntVec3::new(0, 0, 7));
    }

    #[test]
    fn a_cube_of_the_array_has_coordinates() {
        let grid = grid();
        assert_eq!(grid.coordinates_of(CubeRef(0)), IntVec3::new(-1, -1, -1));
        assert_eq!(grid.coordinates_of(CubeRef(13)), IntVec3::new(0, 0, 0));
        assert_eq!(grid.coordinates_of(CubeRef(26)), IntVec3::new(1, 1, 1));
        assert_eq!(grid.coordinates_of(CubeRef(5)), IntVec3::new(1, 0, -1));
    }

    #[test]
    #[should_panic(expected = "the outside cube has no coordinates")]
    fn the_outside_cube_has_no_coordinates() {
        let _ = grid().coordinates_of(CubeRef::OUTSIDE);
    }

    #[test]
    fn a_position_names_its_cube_and_outside_is_minus_one() {
        let grid = grid();
        assert_eq!(grid.cube_id_at(&IntVec3::new(0, 0, 0)), 13);
        // Below zero a coordinate is one cube lower than its quotient: the
        // cube below the first spans -499 to -1.
        assert_eq!(grid.cube_id_at(&IntVec3::new(-499, -499, -499)), 0);
        assert_eq!(grid.cube_id_at(&IntVec3::new(-500, 0, 0)), -1);
        assert_eq!(grid.cube_id_at(&IntVec3::new(999, 999, 999)), 26);
        assert_eq!(grid.cube_id_at(&IntVec3::new(1000, 0, 0)), -1);
        assert_eq!(grid.cube_at(&IntVec3::new(0, 0, 0)), CubeRef(13));
        assert_eq!(grid.cube_at(&IntVec3::new(1000, 0, 0)), CubeRef::OUTSIDE);
    }

    #[test]
    fn cube_coordinates_name_a_cube_or_the_outside() {
        let grid = grid();
        assert_eq!(
            grid.cube_at_coordinates(&IntVec3::new(-1, -1, -1)),
            CubeRef(0)
        );
        assert_eq!(
            grid.cube_at_coordinates(&IntVec3::new(1, 0, 1)),
            CubeRef(23)
        );
        assert_eq!(
            grid.cube_at_coordinates(&IntVec3::new(2, 0, 0)),
            CubeRef::OUTSIDE
        );
        assert_eq!(
            grid.cube_at_coordinates(&IntVec3::new(0, 0, -2)),
            CubeRef::OUTSIDE
        );
    }

    #[test]
    fn a_point_is_truncated_before_it_names_a_cube() {
        let grid = grid();
        assert_eq!(
            grid.cube_at_point(&Vec3::new(-0.9, 0.9, 499.9)),
            CubeRef(13)
        );
        assert_eq!(
            grid.cube_at_point(&Vec3::new(-500.9, 0.0, 0.0)),
            CubeRef::OUTSIDE
        );
    }

    #[test]
    fn the_getters_read_the_grid() {
        let mut grid = grid();
        grid.outside.props.start = 5;
        assert_eq!(grid.cube_count(), 27);
        assert_eq!(grid.cube_size(), 500);
        grid.cube_size = -3;
        assert_eq!(grid.cube_size(), -3);
        assert_eq!(grid.outside_cube(), CubeRef::OUTSIDE);
        assert_eq!(grid.cube(CubeRef::OUTSIDE).props.start, 5);
    }

    #[test]
    fn the_outside_cube_and_the_array_have_their_own_ranges() {
        let mut grid = grid();
        grid.cube_mut(CubeRef(4)).nodes.count = 2;
        grid.cube_mut(CubeRef::OUTSIDE).nodes.count = 3;
        assert_eq!(grid.cube(CubeRef(4)).nodes.count, 2);
        assert_eq!(grid.cube(CubeRef(5)).nodes.count, 0);
        assert_eq!(grid.cube(CubeRef::OUTSIDE).nodes.count, 3);
    }

    /// A grid of `dimensions` cubes of edge 500 whose lowest cube is `min`,
    /// with the strides of its shape; the cube at an index has the node count
    /// and the prop count `counts` gives it (both ranges start at 1).
    fn shaped(min: IntVec3, dimensions: IntVec3, counts: impl Fn(i32) -> (i16, i16)) -> CubeGrid {
        let count = dimensions.x * dimensions.y * dimensions.z;
        let cube = |index: i32| {
            let (nodes, props) = counts(index);
            Cube {
                nodes: RunHandle {
                    start: 1,
                    count: nodes,
                },
                props: RunHandle {
                    start: 1,
                    count: props,
                },
            }
        };
        CubeGrid {
            cubes: Some((0..count).map(cube).collect()),
            min,
            max: IntVec3::new(
                min.x + dimensions.x - 1,
                min.y + dimensions.y - 1,
                min.z + dimensions.z - 1,
            ),
            strides: [dimensions.x, dimensions.x * dimensions.y],
            cube_count: count,
            dimensions,
            cube_size: 500,
            inverse_cube_size: 1.0 / 500.0,
            plain_nodes: vec![0; count as usize],
            ..CubeGrid::default()
        }
    }

    fn ids(cubes: &[CubeRef]) -> Vec<i32> {
        cubes.iter().map(|cube| cube.0).collect()
    }

    #[test]
    fn inside_the_grid_the_neighbours_come_z_outermost_then_y_then_x() {
        // A 4 x 4 x 4 grid, every cube with props; the centre (1, 1, 1) is
        // one cube from each face: the order of ascending indices.
        let grid = shaped(IntVec3::new(0, 0, 0), IntVec3::new(4, 4, 4), |_| (0, 1));
        let around = grid.cubes_with_props_around(&IntVec3::new(750, 750, 750));
        let mut expected = Vec::new();
        for z in 0..3 {
            for y in 0..3 {
                for x in 0..3 {
                    expected.push(x + 4 * y + 16 * z);
                }
            }
        }
        assert_eq!(ids(&around), expected);
    }

    #[test]
    fn at_the_edge_the_neighbours_come_x_outermost_then_y_then_z() {
        // The same grid, the centre (1, 1, 0) on a face: x outermost.
        let grid = shaped(IntVec3::new(0, 0, 0), IntVec3::new(4, 4, 4), |_| (0, 1));
        let around = grid.cubes_with_props_around(&IntVec3::new(750, 750, 250));
        let mut expected = Vec::new();
        for x in 0..3 {
            for y in 0..3 {
                for z in 0..2 {
                    expected.push(x + 4 * y + 16 * z);
                }
            }
        }
        assert_eq!(ids(&around), expected);
        let mut sorted = ids(&around);
        sorted.sort_unstable();
        assert_ne!(
            ids(&around),
            sorted,
            "not the ascending order of the inside"
        );
    }

    #[test]
    fn only_cubes_with_a_count_are_listed_and_the_edge_is_cut_off() {
        // Node counts 0 and 1 by the parity of the index, prop counts 0 for
        // the cubes 0 to 3 and 1 for the cubes 4 to 7.
        let grid = shaped(IntVec3::new(0, 0, 0), IntVec3::new(2, 2, 2), |index| {
            ((index % 2) as i16, (index / 4) as i16)
        });
        // The centre (1, 1, 1) of a 2 x 2 x 2 grid is no inside: x outermost.
        let centre = IntVec3::new(500, 500, 500);
        assert_eq!(ids(&grid.cubes_with_props_around(&centre)), [4, 6, 5, 7]);
        let mut spatial = Spatial::<()> {
            grid,
            ..Spatial::default()
        };
        assert_eq!(spatial.find_cubes_with_nodes_around(&centre), 4);
        assert_eq!(ids(&spatial.nearby_node_cubes), [1, 5, 3, 7]);
        // A query far outside the grid finds nothing and replaces the list.
        assert_eq!(
            spatial.find_cubes_with_nodes_around(&IntVec3::new(9000, 0, 0)),
            0
        );
        assert!(spatial.nearby_node_cubes.is_empty());
    }

    #[test]
    fn the_centre_subtracts_the_lowest_cube_before_the_conversion() {
        // 250 units are half a cube; relative to the lowest cube 1 that is
        // -0.5, which truncates to 0 (truncating first and subtracting
        // after would give -1).
        let grid = shaped(IntVec3::new(1, 0, 0), IntVec3::new(2, 1, 1), |_| (1, 1));
        let centre = grid.neighbourhood_centre(&IntVec3::new(250, 0, 0));
        assert_eq!(centre, IntVec3::new(0, 0, 0));
        // No step down below zero (unlike F8): -250 is -0.5 cubes, less the
        // lowest cube 1 on x is -1.5, which truncates to -1; on y and z -0.5
        // truncates to 0.
        let centre = grid.neighbourhood_centre(&IntVec3::new(-250, -250, -250));
        assert_eq!(centre, IntVec3::new(-1, 0, 0));
    }

    #[test]
    #[should_panic(expected = "float-to-int")]
    fn a_position_beyond_the_integers_stops_the_query() {
        let mut grid = shaped(IntVec3::new(0, 0, 0), IntVec3::new(2, 2, 2), |_| (1, 1));
        grid.inverse_cube_size = 1.0;
        let _ = grid.cubes_with_props_around(&IntVec3::new(i32::MAX, 0, 0));
    }

    #[test]
    fn the_outside_cube_follows_the_cubes_around_when_it_has_props() {
        let mut grid = shaped(IntVec3::new(0, 0, 0), IntVec3::new(2, 2, 2), |_| (0, 1));
        // 499.9 truncates to 499, the cube 0 in each axis.
        let position = Vec3::new(499.9, 0.0, 0.0);
        let all = vec![0, 4, 2, 6, 1, 5, 3, 7];
        assert_eq!(ids(&grid.cubes_around(&position)), all);
        assert_eq!(ids(&grid.cubes_around_and_outside(&position)), all);
        grid.outside.props.count = 2;
        let mut with_outside = all.clone();
        with_outside.push(-1);
        assert_eq!(ids(&grid.cubes_around_and_outside(&position)), with_outside);
        assert_eq!(ids(&grid.cubes_around(&position)), all);
    }

    #[test]
    fn the_shape_is_handed_out_as_it_is() {
        let mut grid = shaped(IntVec3::new(-1, -2, 0), IntVec3::new(3, 2, 4), |_| (0, 0));
        assert_eq!(
            grid.coordinate_bounds(),
            (IntVec3::new(-1, -2, 0), IntVec3::new(1, -1, 3))
        );
        assert_eq!(
            grid.dimensions_and_strides(),
            (IntVec3::new(3, 2, 4), [3, 6])
        );
        assert_eq!(grid.all_cubes().count(), 24);
        assert_eq!(grid.all_cubes().last(), Some(CubeRef(23)));
        // The count is the grid's field, not the array's length.
        grid.cube_count = 5;
        assert_eq!(grid.all_cubes().count(), 5);
        grid.cube_count = -3;
        assert_eq!(grid.all_cubes().count(), 0);
    }

    #[test]
    fn a_cube_has_its_own_plain_node_byte_and_the_outside_cube_has_one() {
        let mut grid = shaped(IntVec3::new(0, 0, 0), IntVec3::new(2, 2, 2), |_| (0, 0));
        *grid.plain_node_count_mut(CubeRef(3)) = 7;
        *grid.plain_node_count_mut(CubeRef::OUTSIDE) = 9;
        assert_eq!(grid.plain_nodes, [0, 0, 0, 7, 0, 0, 0, 0]);
        assert_eq!(grid.outside_plain_nodes, 9);
    }

    #[test]
    #[should_panic(expected = "a cube beside the plain-node array")]
    fn a_cube_beyond_the_plain_node_array_is_refused() {
        let mut grid = shaped(IntVec3::new(0, 0, 0), IntVec3::new(2, 2, 2), |_| (0, 0));
        let _ = grid.plain_node_count_mut(CubeRef(8));
    }

    #[test]
    #[should_panic(expected = "a cube beside the plain-node array")]
    fn a_negative_cube_that_is_not_the_outside_cube_is_refused() {
        let mut grid = shaped(IntVec3::new(0, 0, 0), IntVec3::new(2, 2, 2), |_| (0, 0));
        let _ = grid.plain_node_count_mut(CubeRef(-2));
    }

    #[test]
    #[should_panic(expected = "an index beside the cube array")]
    fn a_walk_beyond_the_cube_array_is_refused() {
        // Strides that do not fit the array: the cube 4 + 4 * 6 is not there.
        let mut grid = shaped(IntVec3::new(0, 0, 0), IntVec3::new(2, 2, 2), |_| (0, 1));
        grid.strides = [4, 6];
        let _ = grid.cubes_with_props_around(&IntVec3::new(500, 500, 500));
    }

    /// A world that holds only the state of `world::spatial`.
    struct Counting {
        spatial: Spatial<Counting>,
    }

    impl SpatialState for Counting {
        fn spatial(&self) -> &Spatial<Self> {
            &self.spatial
        }
        fn spatial_mut(&mut self) -> &mut Spatial<Self> {
            &mut self.spatial
        }
    }

    #[test]
    fn the_nodes_are_counted_per_layer_and_a_layer_without_a_start_is_skipped() {
        // 2 x 3 x 2 cubes: x fastest, then y (the layer), then z.
        let mut grid = shaped(IntVec3::new(0, 0, 0), IntVec3::new(2, 3, 2), |index| {
            let layer = (index / 2) % 3;
            (if layer == 1 { 1 } else { 0 }, 0)
        });
        // Layer 0: a count behind the empty handle does not count.
        grid.cubes.as_mut().unwrap()[0].nodes = RunHandle { start: 0, count: 5 };
        // Layer 2: two sums of 32,767 wrap as a halfword (-2).
        for index in [4, 5] {
            grid.cubes.as_mut().unwrap()[index].nodes.count = 32767;
        }
        let mut world = Counting {
            spatial: Spatial {
                grid,
                ..Spatial::default()
            },
        };
        count_layer_nodes(&mut world);
        assert_eq!(world.spatial.layer_count, 3);
        assert_eq!(world.spatial.layer_node_counts, Some(vec![0, 4, -2]));
        let spatial = &mut world.spatial;
        assert!(!spatial.layer_has_nodes(-1));
        assert!(!spatial.layer_has_nodes(0));
        assert!(spatial.layer_has_nodes(1));
        assert!(spatial.layer_has_nodes(2), "a wrapped sum is not 0");
        assert!(!spatial.layer_has_nodes(3));
        spatial.free_layer_counts();
        assert_eq!(
            (spatial.layer_count, &spatial.layer_node_counts),
            (0, &None)
        );
        assert!(!spatial.layer_has_nodes(1));
    }

    #[test]
    #[should_panic(expected = "a negative number of layers")]
    fn a_grid_with_a_negative_number_of_layers_is_refused() {
        let mut grid = shaped(IntVec3::new(0, 0, 0), IntVec3::new(2, 1, 2), |_| (0, 0));
        grid.dimensions.y = -1;
        let mut world = Counting {
            spatial: Spatial {
                grid,
                ..Spatial::default()
            },
        };
        count_layer_nodes(&mut world);
    }

    #[test]
    #[should_panic(expected = "a layer of a count that has no counts")]
    fn a_layer_of_a_count_without_counts_is_refused() {
        let spatial = Spatial::<()> {
            layer_count: 2,
            layer_node_counts: None,
            ..Spatial::default()
        };
        let _ = spatial.layer_has_nodes(1);
    }

    #[test]
    #[should_panic(expected = "a query on a grid without a cube array")]
    fn a_query_before_the_grid_is_built_is_refused() {
        let grid = CubeGrid {
            dimensions: IntVec3::new(2, 2, 2),
            strides: [2, 4],
            ..CubeGrid::default()
        };
        let _ = grid.cubes_with_props_around(&IntVec3::new(0, 0, 0));
    }

    #[test]
    #[should_panic(expected = "a layer beside the counts")]
    fn a_layer_the_counts_do_not_hold_is_refused() {
        let spatial = Spatial::<()> {
            layer_count: 3,
            layer_node_counts: Some(vec![0, 1]),
            ..Spatial::default()
        };
        let _ = spatial.layer_has_nodes(2);
    }
}
