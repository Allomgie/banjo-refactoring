//! The segment query against a collision list and the wrappers for a placed
//! model (`func_800AB0BC` and its neighbours, `core2/1E83B90.c`).
//!
//! Wave 4b's step K0-world (the level-0 core) ports [`segment_bounds`]
//! (`func_800AAFEC`, F9); the rest of `g1/spatial_collision_list.md` (F10,
//! F11 with the helpers H2 to H5) is ported by the plan's rest.

use bt_core::math::float::truncate_to_i32;
use bt_core::math::vec3::{IntVec3, Vec3, subtract};

/// The whole-unit box of a segment and its direction.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SegmentBounds {
    /// The lowest corner, one unit below the segment's.
    pub low: IntVec3,
    /// The highest corner, one unit above the segment's.
    pub high: IntVec3,
    /// `to - from`.
    pub delta: Vec3,
}

/// F9 \[fixed; O6: returned\]. The box of a segment, one unit wider on each
/// side, and `to - from`. \[D\]: the original is declared `int` and returns
/// nothing; its callers read the outputs.
///
/// The ends are cut to whole units (towards 0) before the box is widened by
/// one in each direction (a wrapping step).
///
/// # Panics
///
/// With the console's floating-point exception if a coordinate is not a
/// number or does not fit an `i32`. The original has stored the axes before
/// it by then; its callers keep the boxes in locals (Q-4b1-6: no stopping
/// input as an entry).
#[doc(alias = "func_800AAFEC")]
pub fn segment_bounds(from: &Vec3, to: &Vec3) -> SegmentBounds {
    let (from_axes, to_axes) = ([from.x, from.y, from.z], [to.x, to.y, to.z]);
    let mut low = [0; 3];
    let mut high = [0; 3];
    for axis in 0..3 {
        if from_axes[axis] < to_axes[axis] {
            low[axis] = truncate_to_i32(from_axes[axis]);
            high[axis] = truncate_to_i32(to_axes[axis]);
        } else {
            low[axis] = truncate_to_i32(to_axes[axis]);
            high[axis] = truncate_to_i32(from_axes[axis]);
        }
        low[axis] = low[axis].wrapping_sub(1);
        high[axis] = high[axis].wrapping_add(1);
    }
    let mut delta = Vec3::ZERO;
    subtract(&mut delta, to, from);
    SegmentBounds {
        low: IntVec3::new(low[0], low[1], low[2]),
        high: IntVec3::new(high[0], high[1], high[2]),
        delta,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_box_is_one_unit_wider_than_the_cut_ends() {
        let from = Vec3 {
            x: 3.9,
            y: -2.5,
            z: 0.0,
        };
        let to = Vec3 {
            x: -1.5,
            y: 7.0,
            z: 0.0,
        };
        let bounds = segment_bounds(&from, &to);
        assert_eq!(bounds.low, IntVec3::new(-2, -3, -1));
        assert_eq!(bounds.high, IntVec3::new(4, 8, 1));
        assert_eq!(
            bounds.delta,
            Vec3 {
                x: -5.4,
                y: 9.5,
                z: 0.0
            }
        );
    }

    #[test]
    fn equal_ends_take_the_second_one_as_the_lower() {
        let point = Vec3 {
            x: 5.0,
            y: 5.0,
            z: 5.0,
        };
        let bounds = segment_bounds(&point, &point);
        assert_eq!(bounds.low, IntVec3::new(4, 4, 4));
        assert_eq!(bounds.high, IntVec3::new(6, 6, 6));
    }

    #[test]
    #[should_panic(expected = "floating-point exception")]
    fn an_end_beyond_the_integers_stops_like_the_console() {
        let far = Vec3 {
            x: 3.0e9,
            y: 0.0,
            z: 0.0,
        };
        let _ = segment_bounds(&Vec3::ZERO, &far);
    }
}
