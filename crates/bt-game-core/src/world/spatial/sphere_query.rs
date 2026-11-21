//! The sweep and sphere queries against a collision list
//! (`func_800AC978` and its neighbours, `core2/1E83B90.c`).
//!
//! Wave 4b's step K0-world (the level-0 core) ports [`swept_bounds`]
//! (`func_800ABC58`, F12); the rest of `g1/spatial_collision_list.md` (the
//! record T7, F13 to F18 with the helpers H6, H7) is ported by the plan's rest.
//!
//! `func_800AB980`, `func_800AB9D0`, `func_800ABB34` and `func_800ABC0C`
//! maintain the chunk list `D_8012798C` that holds the sweep's candidates (the
//! plan's C10): a linked list of heap blocks of 15, then 50 candidates, grown
//! one block at a time and walked by cursor. The port keeps the candidates in
//! a `Vec` (D-20, Q-4b1-16), so the four functions have no item: the first
//! allocates the list (`Vec::new`), the second frees it (the drop), the third
//! advances the writing cursor and allocates the next block when the block is
//! full (`Vec::push`), the fourth advances the reading cursor to the next
//! block (the slice's iteration).

use bt_core::math::vec3::Vec3;

/// F12 \[fixed; O6: returned\]. The box of a segment grown by a radius: the
/// lower of the two ends less the radius, the higher plus it, per axis (equal
/// ends count as the second end being the lower). \[D\]: the original is
/// declared without a result and returns nothing.
#[doc(alias = "func_800ABC58")]
pub fn swept_bounds(from: &Vec3, to: &Vec3, radius: f32) -> (Vec3, Vec3) {
    let (from_axes, to_axes) = ([from.x, from.y, from.z], [to.x, to.y, to.z]);
    let mut low = [0.0; 3];
    let mut high = [0.0; 3];
    for axis in 0..3 {
        if from_axes[axis] < to_axes[axis] {
            low[axis] = from_axes[axis];
            high[axis] = to_axes[axis];
        } else {
            low[axis] = to_axes[axis];
            high[axis] = from_axes[axis];
        }
        low[axis] -= radius;
        high[axis] += radius;
    }
    (
        Vec3 {
            x: low[0],
            y: low[1],
            z: low[2],
        },
        Vec3 {
            x: high[0],
            y: high[1],
            z: high[2],
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_box_is_the_segments_grown_by_the_radius() {
        let from = Vec3 {
            x: 1.0,
            y: 5.0,
            z: -3.0,
        };
        let to = Vec3 {
            x: -1.0,
            y: 5.0,
            z: 4.0,
        };
        let (low, high) = swept_bounds(&from, &to, 0.5);
        assert_eq!(
            low,
            Vec3 {
                x: -1.5,
                y: 4.5,
                z: -3.5
            }
        );
        assert_eq!(
            high,
            Vec3 {
                x: 1.5,
                y: 5.5,
                z: 4.5
            }
        );
    }

    #[test]
    fn a_negative_radius_shrinks_the_box() {
        let end = Vec3 {
            x: 2.0,
            y: 2.0,
            z: 2.0,
        };
        let (low, high) = swept_bounds(&end, &end, -1.0);
        assert_eq!(
            low,
            Vec3 {
                x: 3.0,
                y: 3.0,
                z: 3.0
            }
        );
        assert_eq!(
            high,
            Vec3 {
                x: 1.0,
                y: 1.0,
                z: 1.0
            }
        );
    }
}
