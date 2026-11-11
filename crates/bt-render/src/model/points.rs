//! The model point buffer: the positions a model's geometry commands store
//! while the model is drawn, and that the actor reads afterwards (the hands
//! of the backpack, the bones of the player model).
//!
//! Ported from `core2/1EB57A0.c` (decomp `dd255b2`): 7 of its 8 functions.
//!
//! # What the original does
//!
//! An actor that wants the points allocates a heap block of 0x118 bytes: a
//! header word, then 23 vectors of three floats, and clears the points. The
//! draw entry's settings name the block for one draw
//! (`D_8012C844`, [`DrawSettings::point_buffer`](super::settings::DrawSettings::point_buffer));
//! the point commands of the model's geometry store the transformed position
//! of their point into it. The actor reads a point back by index, as a
//! copy, as three integers, or as the normalised direction between two
//! points.
//!
//! | Original | Rust |
//! |---|---|
//! | `func_800DBFF8` (allocate and clear) | [`ModelPoints::new`] |
//! | `func_800DBEB0` (clear the 23 points) | [`ModelPoints::clear`] |
//! | `func_800DC028` (store a point) | [`ModelPoints::set`] |
//! | `func_800DBEFC` (copy a point out) | [`ModelPoints::get`] |
//! | `func_800DBF38` (a point as integers) | [`ModelPoints::get_as_int`] |
//! | `func_800DBF74` (the direction between two points) | [`ModelPoints::direction`] |
//! | `func_800DBFD8` (free) | [`ModelPoints::free`] |
//!
//! # Not ported
//!
//! `func_800DC060` returns what `defrag` makes of the block's address (and 0
//! for NULL). The heap defragmentation is replaced by Rust ownership
//! (D-20, ARCHITECTURE §5): a block never moves, so the function has nothing
//! to do and is dropped with the `x = func_800DC060(x)` of its four callers.
//!
//! # Equivalence decisions
//!
//! - **The block is a value.** `heap_alloc`/`heap_free` become the
//!   creation and the dropping of a [`ModelPoints`]; the caller owns it.
//! - **The header word** (the first four bytes of the block) is never read
//!   or written by any function of the game (assumption A): the port has no field for
//!   it. A block of the served heap is zero there.
//! - **The capacity** is [`MODEL_POINT_COUNT`], 23, as the size of the block
//!   (0x118 = 4 + 23 × 12) gives it. The original does not check an index:
//!   one beyond the block reads or writes the heap behind it. The port
//!   panics (a bug of the game, latent: every caller passes a constant or
//!   an index from the model's data, which a valid model keeps below 23).
//! - **Stores before a stop.** `func_800DBF38` stores the three integers one
//!   after the other, so a conversion that stops the game leaves the ones
//!   before it stored; [`ModelPoints::get_as_int`] does the same through its
//!   output.

use bt_core::math::vec3::{self, IntVec3, Vec3};

/// The number of points of a buffer (a block of 0x118 bytes holds a header
/// word and 23 vectors).
pub const MODEL_POINT_COUNT: usize = 23;

/// The points a model's geometry commands store while it is drawn.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ModelPoints {
    /// The points, by the index the model's data gives them.
    pub points: [Vec3; MODEL_POINT_COUNT],
}

impl ModelPoints {
    /// The index as a place in the buffer.
    ///
    /// # Panics
    ///
    /// If the index is outside the buffer, where the original reads or writes
    /// the heap behind the block.
    fn place(index: i32) -> usize {
        match usize::try_from(index) {
            Ok(place) if place < MODEL_POINT_COUNT => place,
            _ => panic!("model point {index} is outside the buffer of {MODEL_POINT_COUNT}"),
        }
    }

    /// A new buffer with every point at the origin (the allocation and the
    /// clearing of the original).
    #[doc(alias = "func_800DBFF8")]
    pub fn new() -> ModelPoints {
        let mut buffer = ModelPoints::default();
        buffer.clear();
        buffer
    }

    /// Sets every point to the origin.
    #[doc(alias = "func_800DBEB0")]
    pub fn clear(&mut self) {
        for point in &mut self.points {
            vec3::clear(point);
        }
    }

    /// Stores `point` at `index`.
    ///
    /// # Panics
    ///
    /// If `index` is not a place of the buffer.
    #[doc(alias = "func_800DC028")]
    pub fn set(&mut self, index: i32, point: &Vec3) {
        vec3::copy(&mut self.points[ModelPoints::place(index)], point);
    }

    /// Copies the point at `index` into `out`.
    ///
    /// # Panics
    ///
    /// If `index` is not a place of the buffer.
    #[doc(alias = "func_800DBEFC")]
    pub fn get(&self, index: i32, out: &mut Vec3) {
        vec3::copy(out, &self.points[ModelPoints::place(index)]);
    }

    /// Converts the point at `index` to integers (truncated towards zero)
    /// into `out`.
    ///
    /// # Panics
    ///
    /// If `index` is not a place of the buffer, or if a component is NaN,
    /// infinite, subnormal or outside the `i32` range, where the console
    /// stops the game ([`vec3::float_to_int`]); the components before it are
    /// stored by then.
    ///
    /// No caller in the game (decomp `dd255b2`).
    #[doc(alias = "func_800DBF38")]
    pub fn get_as_int(&self, index: i32, out: &mut IntVec3) {
        vec3::float_to_int(out, &self.points[ModelPoints::place(index)]);
    }

    /// The direction from the point at `from` to the point at `to`: their
    /// difference, normalised, into `out`.
    ///
    /// # Panics
    ///
    /// If an index is not a place of the buffer.
    ///
    /// No caller in the game (decomp `dd255b2`).
    #[doc(alias = "func_800DBF74")]
    pub fn direction(&self, from: i32, to: i32, out: &mut Vec3) {
        let (from, to) = (
            self.points[ModelPoints::place(from)],
            self.points[ModelPoints::place(to)],
        );
        vec3::subtract(out, &to, &from);
        vec3::normalize(out);
    }

    /// Frees the buffer (drops it).
    #[doc(alias = "func_800DBFD8")]
    pub fn free(self) {
        let _ = self;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_buffer_holds_the_origin_everywhere() {
        let buffer = ModelPoints::new();
        for index in 0..MODEL_POINT_COUNT as i32 {
            let mut out = Vec3::new(1.0, 2.0, 3.0);
            buffer.get(index, &mut out);
            assert_eq!(out, Vec3::ZERO);
        }
    }

    #[test]
    fn a_stored_point_is_read_back_by_its_index_only() {
        let mut buffer = ModelPoints::new();
        buffer.set(22, &Vec3::new(1.0, -2.0, 3.5));
        let mut out = Vec3::ZERO;
        buffer.get(22, &mut out);
        assert_eq!(out, Vec3::new(1.0, -2.0, 3.5));
        buffer.get(21, &mut out);
        assert_eq!(out, Vec3::ZERO);
        buffer.clear();
        buffer.get(22, &mut out);
        assert_eq!(out, Vec3::ZERO);
    }

    #[test]
    fn a_point_as_integers_is_truncated_towards_zero() {
        let mut buffer = ModelPoints::new();
        buffer.set(0, &Vec3::new(1.9, -1.9, 0.0));
        let mut out = IntVec3::new(7, 7, 7);
        buffer.get_as_int(0, &mut out);
        assert_eq!(out, IntVec3::new(1, -1, 0));
    }

    #[test]
    fn the_direction_goes_from_the_first_index_to_the_second() {
        let mut buffer = ModelPoints::new();
        buffer.set(3, &Vec3::new(1.0, 0.0, 0.0));
        buffer.set(5, &Vec3::new(1.0, 0.0, 4.0));
        let mut out = Vec3::ZERO;
        buffer.direction(3, 5, &mut out);
        assert_eq!(out, Vec3::new(0.0, 0.0, 1.0));
        buffer.direction(5, 3, &mut out);
        assert_eq!(out, Vec3::new(0.0, 0.0, -1.0));
    }

    #[test]
    #[should_panic(expected = "outside the buffer")]
    fn an_index_beyond_the_buffer_panics() {
        ModelPoints::new().set(23, &Vec3::ZERO);
    }

    #[test]
    #[should_panic(expected = "outside the buffer")]
    fn a_negative_index_panics() {
        let mut out = Vec3::ZERO;
        ModelPoints::new().get(-1, &mut out);
    }
}
