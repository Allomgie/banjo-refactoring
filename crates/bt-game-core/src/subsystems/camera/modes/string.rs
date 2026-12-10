//! `subsystems::camera::modes::string` (TU `nc/ba/string.c`), mode 17 of the dynamic camera: the distance held
//! as on a string. The mode table's row 17 has no hooks; the root runs [`update_distance`] each frame in mode
//! 17. Component 20 is [`StringCamera`]. Unit `l1/modes_placed` of wave 4d (`l1/modes_placed.md`, C9).
//!
//! Provenance: `ncbastring_entrypoint_0` (the size) is dropped (D-20); `ncbastring_entrypoint_1` is the
//! ledge's enter ([`ledge::enter`](super::ledge::enter), unit `l1/modes`); `ncbastring_entrypoint_2` is the
//! empty hook; the forwards `func_80800008_ncbastring` (the target's focus) and `func_8080007C_ncbastring` (the
//! player's target sphere) are merged into the callers' calls.

use super::waypoint::route;
use super::{ModeWorld, dynamic_mut, look_from, orbit_point};
use crate::subsystems::camera::CameraRef;
use crate::subsystems::camera::collision::{avoid_walls, escape_behind};
use crate::subsystems::camera::components::{clamp_pitch, player_target_sphere};
use crate::subsystems::camera::dynamic::{follow_with_collision, report_distance};
use bt_core::math::angle::pitch_and_yaw_of_vector;
use bt_core::math::vec3::{self, Vec3};

/// How many times the far limit the camera may be from the focus before it escapes.
const FAR_FACTOR: f32 = 1.5;

/// T9. Component 20 (0xC bytes): written by [`update_distance`]; nothing in the game reads it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct StringCamera {
    pub near: f32,
    pub far: f32,
    /// +0x08: one bound came from the distance range \[O1: 0/1\].
    pub adjusted: u8,
}

/// Whether `far` is below both distances.
fn is_beyond_both(far: f32, first: f32, second: f32) -> bool {
    far < first && far < second
}

impl StringCamera {
    /// The distance as both bounds; a bound outside the distance range `(near, far)` is replaced by the range's
    /// (the near below the range: the far becomes the range's far; else the far above it: the near becomes
    /// the range's near), with `adjusted` set.
    pub fn hold(&mut self, distance: f32, range: (f32, f32)) {
        self.far = distance;
        self.near = distance;
        if self.near < range.0 {
            self.adjusted = 1;
            self.far = range.1;
        } else if range.1 < self.far {
            self.adjusted = 1;
            self.near = range.0;
        } else {
            self.adjusted = 0;
        }
    }
}

/// The centre of the player's target sphere (the string mode looks at it, not at the target's focus).
fn sphere_centre<W: ModeWorld>(world: &mut W, camera: CameraRef) -> Vec3 {
    let player = dynamic_mut(world, camera).player();
    player_target_sphere(world, player).1
}

/// F48. With waypoints: the focus routed through them; orbit (the avoidance without waypoints); the follow
/// with the collision; when moved and not blocked long: when 1.5 times the range's far value lies below both
/// the total distance and the new distance and it escaped, the report; when blocked long and escaped, the
/// report. No caller in the game (decomp `dd255b2`).
#[doc(alias = "ncbastring_entrypoint_3")]
#[doc(alias = "func_80800008_ncbastring")]
#[doc(alias = "func_8080007C_ncbastring")]
pub fn update<W: ModeWorld>(world: &mut W, camera: CameraRef) {
    let mut focus = sphere_centre(world, camera);
    let position = dynamic_mut(world, camera).position();
    let waypoint_distance = if dynamic_mut(world, camera).waypoint.count != 0 {
        route(world, camera, &mut focus, &position)
    } else {
        0.0
    };
    let mut offset = Vec3::ZERO;
    vec3::subtract(&mut offset, &position, &focus);
    let total_distance = vec3::length(&offset) + waypoint_distance;
    let mut angles = Vec3::ZERO;
    pitch_and_yaw_of_vector(&offset, &mut angles);
    if waypoint_distance == 0.0 {
        avoid_walls(world, camera, true, false);
    }
    let distance = dynamic_mut(world, camera).distance.clamp(total_distance);
    angles.x = clamp_pitch(world, camera, angles.x);
    angles.y = dynamic_mut(world, camera).yaw.clamp(angles.y);
    let distance = distance - waypoint_distance;
    let position = orbit_point(&focus, &angles, distance);
    if follow_with_collision(world, camera, &position) {
        if dynamic_mut(world, camera).collision.blocked_long() {
            if escape_behind(world, camera) {
                report_distance(world, camera);
            }
        } else {
            let dynamic = dynamic_mut(world, camera);
            let far = dynamic.distance.current_range().1 * FAR_FACTOR;
            let current = dynamic.position();
            let new_distance = vec3::distance(&current, &focus);
            if is_beyond_both(far, total_distance, new_distance) && escape_behind(world, camera) {
                report_distance(world, camera);
            }
        }
    }
    let focus = dynamic_mut(world, camera).target.focus();
    look_from(world, camera, &focus);
}

/// F49. The distance from the target sphere's centre as both bounds; a bound outside the distance range is
/// replaced by the range's (near below the range: far := the range's far; else far above it: near := the
/// range's near), with `adjusted` \[4b-3's `update_string_distance`\].
#[doc(alias = "ncbastring_entrypoint_4")]
pub fn update_distance<W: ModeWorld>(world: &mut W, camera: CameraRef) {
    let focus = sphere_centre(world, camera);
    let dynamic = dynamic_mut(world, camera);
    let position = dynamic.position();
    let mut offset = Vec3::ZERO;
    vec3::subtract(&mut offset, &position, &focus);
    let range = dynamic.distance.current_range();
    dynamic.string.hold(vec3::length(&offset), range);
}

#[cfg(test)]
mod tests {
    use super::{StringCamera, is_beyond_both};

    fn held(distance: f32) -> StringCamera {
        let mut string = StringCamera {
            adjusted: 7,
            ..StringCamera::default()
        };
        string.hold(distance, (100.0, 400.0));
        string
    }

    #[test]
    fn a_distance_inside_the_range_is_both_bounds() {
        for distance in [100.0, 250.0, 400.0] {
            let string = held(distance);
            assert_eq!(
                (string.near, string.far, string.adjusted),
                (distance, distance, 0)
            );
        }
    }

    #[test]
    fn a_distance_below_the_range_keeps_the_near_and_takes_the_far_of_the_range() {
        let string = held(100.0f32.next_down());
        assert_eq!(
            (string.near, string.far, string.adjusted),
            (100.0f32.next_down(), 400.0, 1)
        );
    }

    #[test]
    fn a_distance_above_the_range_keeps_the_far_and_takes_the_near_of_the_range() {
        let string = held(400.0f32.next_up());
        assert_eq!(
            (string.near, string.far, string.adjusted),
            (100.0, 400.0f32.next_up(), 1)
        );
    }

    #[test]
    fn the_far_bound_must_be_below_both_distances() {
        assert!(is_beyond_both(1.0, 2.0, 3.0));
        assert!(!is_beyond_both(2.0, 2.0, 3.0));
        assert!(!is_beyond_both(2.0, 3.0, 2.0));
        assert!(!is_beyond_both(4.0, 3.0, 5.0));
    }
}
