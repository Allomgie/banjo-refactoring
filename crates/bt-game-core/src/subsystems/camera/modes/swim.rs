//! `subsystems::camera::modes::swim` (TU `nc/ba/swim.c`), row 2 of the mode table: the swimming camera.
//! Component 21 is a [`ReservedWord`](super::ReservedWord) (its size function is dropped, D-20). Unit
//! `l1/modes` of wave 4d (`l1/modes.md`, C9).
//!
//! Provenance: `ncbaswim_entrypoint_1` is the empty hook; the submarine's enter (`ncbasub_entrypoint_1`) is the
//! same computation as [`enter`] and carries its alias here.

use super::submarine::fold_right_angle;
use super::waypoint::route;
use super::{ModeWorld, dynamic_mut, look_from, orbit_point};
use crate::subsystems::camera::CameraRef;
use crate::subsystems::camera::collision::{avoid_walls, escape_behind};
use crate::subsystems::camera::components::{PitchBand, TargetMode, clamp_pitch, set_target_mode};
use crate::subsystems::camera::dynamic::{follow_with_collision, report_distance};
use bt_core::math::angle::{pitch_and_yaw_of_vector, signed_angle_difference};
use bt_core::math::trig::normalize_degrees_signed;
use bt_core::math::vec3::{self, Vec3};

/// The tilt of the camera per unit of the swim speed: `speed / 900 * 0.2`.
/// Whether the far limit lies below the distance the camera would keep.
fn is_beyond(far_limit: f32, total_distance: f32) -> bool {
    far_limit < total_distance
}

const SPEED_REFERENCE: f32 = 900.0;
const TILT_FACTOR: f32 = 0.2;

/// F26. Target mode 1, band 2, slope 0 \[merged: the submarine's enter is the same computation\].
#[doc(alias = "ncbaswim_entrypoint_2")]
#[doc(alias = "ncbasub_entrypoint_1")]
pub fn enter<W: ModeWorld>(world: &mut W, camera: CameraRef) {
    set_target_mode(world, camera, TargetMode(1));
    dynamic_mut(world, camera).pitch.set_band_mode(PitchBand(2));
    dynamic_mut(world, camera).pitch.set_slope_offset(0.0);
}

/// F27. With waypoints: the focus routed through them (their added distance); orbit; the avoidance's pitch
/// nudge added to the pitch; tilted by the swim speed (`speed / 900 * 0.2`) as the submarine; the follow with
/// the collision; when moved: blocked long, then escape and report; else too far and the far limit below the
/// total distance, then escape; look from the focus.
#[doc(alias = "ncbaswim_entrypoint_3")]
pub fn update<W: ModeWorld>(world: &mut W, camera: CameraRef) {
    let mut focus = dynamic_mut(world, camera).target.focus();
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
    angles.x += avoid_walls(world, camera, true, true);
    let distance = dynamic_mut(world, camera).distance.clamp(total_distance);
    let player = dynamic_mut(world, camera).player();
    let rotation = dynamic_mut(world, camera).rotation();
    let motion = world.swim_motion(player);
    let player_pitch = signed_angle_difference(180.0, motion.pitch);
    let yaw_difference =
        fold_right_angle(normalize_degrees_signed(rotation.y - motion.yaw - 180.0));
    let pitch_difference = fold_right_angle(normalize_degrees_signed(rotation.x - player_pitch));
    let tilt = (motion.speed / SPEED_REFERENCE) * TILT_FACTOR;
    angles.x -= tilt * pitch_difference;
    angles.y -= tilt * yaw_difference;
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
            let current = dynamic.position();
            if dynamic.distance.is_too_far(&current, &focus)
                && is_beyond(dynamic.distance.far_limit(), total_distance)
            {
                escape_behind(world, camera);
            }
        }
    }
    let focus = dynamic_mut(world, camera).target.focus();
    look_from(world, camera, &focus);
}

#[cfg(test)]
mod tests {
    use super::is_beyond;

    #[test]
    fn the_far_limit_is_beyond_only_when_strictly_below() {
        assert!(is_beyond(99.0, 100.0));
        assert!(!is_beyond(100.0, 100.0));
        assert!(!is_beyond(101.0, 100.0));
    }
}
