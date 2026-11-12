//! Piecewise-linear curves: the value of a table of `(x, y)` points at any
//! `x`, used for the tuning curves of actors and animations (a speed scale
//! over the progress of an animation, a fade over time).
//!
//! Ports `core2/1ECD070.c` (the mapping calls the unit `ml_curve_lookup`),
//! its one function `func_800F3780`, as [`evaluate`]. The table is a slice of
//! [`CurvePoint`]; the original takes a pointer and an `s16` count, which the
//! slice holds as its length. The tables of the callers are static data of the
//! actors (ROM content, read at run time into `CurvePoint`s; they are not in
//! this module), between 2 and 44 points long.
//!
//! The module sits next to [`crate::math::scalar`], whose clamped remap
//! [`remap_clamped`] it calls, and is a module of its own because the
//! operation (a curve over a table) is a concept of its own, with a type for
//! the points.
//!
//! # How the lookup works
//!
//! The points must be sorted by `x`. For an `x` inside the table, a binary
//! search finds the two neighbouring points, and the result is the clamped
//! linear remap between them. For an `x` outside the table the original
//! picks the last point as the start and the first as the end of the
//! segment; the clamped remap then returns the end value of the table that
//! lies on the side of `x`: the first `y` for an `x` below the table, the
//! last `y` above it. An `x` on a point returns that point's `y`.
//!
//! # Equivalence decisions
//!
//! - **The count.** The original passes the count as an `s16` next to the
//!   pointer; the port takes the slice. A count of 0 or less makes the
//!   original read before the table; the port panics for an empty slice
//!   instead. No caller passes fewer than 2 points. [`evaluate`] with one
//!   point returns that point's `y` for every `x`, as the original does (the
//!   remap of a zero-width segment gives its end value).
//! - **Subnormal results (B-10), a deviation.** The result is the clamped
//!   remap's, so it has the remap's deviation: with an `x` just above the
//!   `x` of the point before it, a product in the remap can be subnormal,
//!   which the console flushes and the host keeps (`docs/DEVIATIONS.md`,
//!   section 5, the entry of `remap_clamped`).
//! - **Name.** The callers (31 TUs, among them the animation controller and
//!   many actors) pass a progress or a timer and use the result as a scale;
//!   `evaluate` names the operation, `ml_curve_lookup` is the mapping's name
//!   of the unit.

use crate::math::scalar::remap_clamped;

/// One point of a piecewise-linear curve: the value `y` at the position `x`.
/// The original's table is an array of pairs of `f32` (8 bytes each); the
/// decomp calls the local struct `LocalEntry` in `core2/1ECD070.c`.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
#[doc(alias = "LocalEntry")]
pub struct CurvePoint {
    /// The position along the curve; the table is sorted by it.
    pub x: f32,
    /// The value of the curve at `x`.
    pub y: f32,
}

impl CurvePoint {
    /// The point `(x, y)`.
    pub fn new(x: f32, y: f32) -> CurvePoint {
        CurvePoint { x, y }
    }
}

/// The value of the piecewise-linear curve through `table` at `x`: a binary
/// search for the two points around `x`, then the remap of `x` from their
/// `x` range to their `y` range, clamped to the `y` range. Outside the table
/// the result is the `y` of the first point (below it) or of the last (above
/// it).
///
/// Called from 31 TUs with a progress, a timer or a distance.
///
/// # Panics
///
/// If `table` is empty (the original would read before the table).
#[doc(alias = "func_800F3780")]
#[doc(alias = "ml_curve_lookup")]
pub fn evaluate(table: &[CurvePoint], x: f32) -> f32 {
    assert!(!table.is_empty(), "a curve needs at least one point");
    let last = table.len() - 1;
    let (mut lo, mut hi) = (0, last);
    if x < table[0].x || table[last].x < x {
        // Outside the table: the segment runs from the last point back to the
        // first, and the clamped remap returns the end value on x's side.
        lo = last;
        hi = 0;
    } else {
        while lo + 1 < hi {
            let mid = (hi - lo) / 2 + lo;
            if table[mid].x <= x {
                lo = mid;
            } else {
                hi = mid;
            }
        }
    }
    remap_clamped(x, table[lo].x, table[hi].x, table[lo].y, table[hi].y)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn curve() -> Vec<CurvePoint> {
        vec![
            CurvePoint::new(0.0, 0.0),
            CurvePoint::new(0.5, 10.0),
            CurvePoint::new(0.75, 10.0),
            CurvePoint::new(1.0, 2.0),
        ]
    }

    #[test]
    fn interpolates_between_the_neighbours() {
        let table = curve();
        assert_eq!(evaluate(&table, 0.25), 5.0);
        assert_eq!(evaluate(&table, 0.625), 10.0);
        assert_eq!(evaluate(&table, 0.875), 6.0);
    }

    #[test]
    fn a_point_gives_its_value() {
        let table = curve();
        assert_eq!(evaluate(&table, 0.0), 0.0);
        assert_eq!(evaluate(&table, 0.5), 10.0);
        assert_eq!(evaluate(&table, 0.75), 10.0);
        assert_eq!(evaluate(&table, 1.0), 2.0);
    }

    #[test]
    fn outside_the_table_the_end_values_hold() {
        let table = curve();
        assert_eq!(evaluate(&table, -3.0), 0.0);
        assert_eq!(evaluate(&table, 7.0), 2.0);
    }

    #[test]
    fn one_point_is_a_constant() {
        let table = [CurvePoint::new(2.0, 9.0)];
        assert_eq!(evaluate(&table, 1.0), 9.0);
        assert_eq!(evaluate(&table, 2.0), 9.0);
        assert_eq!(evaluate(&table, 3.0), 9.0);
    }

    #[test]
    fn two_points_are_a_line() {
        let table = [CurvePoint::new(0.0, 1.0), CurvePoint::new(4.0, 3.0)];
        assert_eq!(evaluate(&table, 2.0), 2.0);
        assert_eq!(evaluate(&table, 4.0), 3.0);
    }

    #[test]
    fn a_long_table_finds_every_segment() {
        let table: Vec<CurvePoint> = (0..44)
            .map(|k| CurvePoint::new(k as f32, (k * k) as f32))
            .collect();
        for k in 0..43 {
            let middle = evaluate(&table, k as f32 + 0.5);
            assert_eq!(
                middle,
                (k * k + (k + 1) * (k + 1)) as f32 / 2.0,
                "segment {k}"
            );
        }
    }

    #[test]
    #[should_panic(expected = "at least one point")]
    fn an_empty_table_is_refused() {
        evaluate(&[], 0.0);
    }
}
