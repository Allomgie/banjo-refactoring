//! The cube grid: building it, the cube of a position and an id, the cubes
//! around a position and the node counts per grid layer (`core2/1E96E60.c`,
//! `core2/1EAC200.c`).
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
//! defragmentation) is dropped (D-20: the arrays are owned vectors). The rest
//! of the plan (the neighbourhood queries, the shape getters, the zones'
//! registration `func_800BDD00`, the node counts per layer) is ported by the
//! next part.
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
//! * **\[D\] K&R and `int` without a result:** `func_800BDBC4` is declared
//!   without parameters and passes the position through the register (its
//!   caller `func_800BDBEC` builds the whole-unit position in a local);
//!   `func_800BD594`, `func_800BDC68` and `func_800BDC90` are declared `int`
//!   and return nothing a caller reads. The port's `cube_at` takes the
//!   position, and the three functions return nothing.
//! * **`func_800BD594`'s argument** is the draw list the callees fill; the
//!   port's callees reach the frame's lists through the world, and the
//!   argument only passes through ([`fill_draw_lists`]).

use super::{Cube, CubeGrid, CubeRef, GridWorld};
use crate::actors::framework::world::FrameworkWorld;
use crate::world::manager::{ManagerWorld, MapOptions};
use crate::world::scene::SceneWorld;
use bt_assets::level::stream::Reader;
use bt_core::math::float::truncate_to_i32;
use bt_core::math::vec3::{IntVec3, Vec3, subtract_int};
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

#[cfg(test)]
mod tests {
    use super::*;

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
}
