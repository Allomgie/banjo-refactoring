//! `subsystems::camera::modes::submarine` (TU `nc/ba/sub.c`), row 24 of the mode table: the submarine's
//! camera. Its enter is the swim mode's ([`swim::enter`](super::swim::enter), a duplicate of
//! `ncbaswim_entrypoint_2`). Unit `l1/modes` of wave 4d (`l1/modes.md`, C7).
//!
//! Provenance: `ncbasub_entrypoint_0` is the empty hook.

use super::{ModeWorld, dynamic_mut, look_from, obstructed, orbit_point};
use crate::subsystems::camera::CameraRef;
use crate::subsystems::camera::collision::{avoid_walls, escape_behind};
use crate::subsystems::camera::components::{PitchBand, clamp_pitch};
use crate::subsystems::camera::dynamic::follow_with_collision;
use bt_core::math::angle::{pitch_and_yaw_of_vector, signed_angle_difference};
use bt_core::math::trig::normalize_degrees_signed;
use bt_core::math::vec3::{self, Vec3};

/// The camera stays within this height of the surface to count as near it.
const NEAR_SURFACE: f32 = 200.0;
/// The tilt of the camera per unit of the thrust: `thrust / 90 * 0.3`.
const THRUST_REFERENCE: f32 = 90.0;
const TILT_FACTOR: f32 = 0.3;

/// Whether the player's height below the surface (the surface's height minus the player's) is under
/// [`NEAR_SURFACE`].
pub(super) fn is_near_surface(surface_height: f32, player_height: f32) -> bool {
    surface_height - player_height < NEAR_SURFACE
}

/// Folds an angle difference in -180..180 into -90..90 (the mirror image beyond a right angle).
pub(super) fn fold_right_angle(angle: f32) -> f32 {
    if angle > 90.0 {
        180.0 - angle
    } else if angle < -90.0 {
        -180.0 - angle
    } else {
        angle
    }
}

/// F23. Orbit with the wall avoidance; pitch and yaw tilted by the thrust (`thrust / 90 * 0.3`) against the
/// camera's difference to the player's pitch and yaw (each folded into -90..90); no yaw tilt within 200 below
/// the surface; the follow with the collision and, when moved and (blocked long or too far), the escape; look
/// from the focus; band 1 near the surface, else 2.
#[doc(alias = "ncbasub_entrypoint_2")]
pub fn update<W: ModeWorld>(world: &mut W, camera: CameraRef) {
    let player = dynamic_mut(world, camera).player();
    let near_surface = is_near_surface(
        world.player_surface_height(player),
        world.player_height(player),
    );
    let focus = dynamic_mut(world, camera).target.focus();
    let position = dynamic_mut(world, camera).position();
    let mut offset = Vec3::ZERO;
    vec3::subtract(&mut offset, &position, &focus);
    let distance = vec3::length(&offset);
    let mut angles = Vec3::ZERO;
    pitch_and_yaw_of_vector(&offset, &mut angles);
    avoid_walls(world, camera, true, true);
    let distance = dynamic_mut(world, camera).distance.clamp(distance);
    let player = dynamic_mut(world, camera).player();
    let rotation = dynamic_mut(world, camera).rotation();
    let motion = world.thrust_motion(player);
    let player_pitch = signed_angle_difference(180.0, motion.pitch);
    let yaw_difference =
        fold_right_angle(normalize_degrees_signed(rotation.y - motion.yaw - 180.0));
    let pitch_difference = fold_right_angle(normalize_degrees_signed(rotation.x - player_pitch));
    let tilt = (motion.speed / THRUST_REFERENCE) * TILT_FACTOR;
    angles.x -= tilt * pitch_difference;
    if !near_surface {
        angles.y -= tilt * yaw_difference;
    }
    angles.x = clamp_pitch(world, camera, angles.x);
    angles.y = dynamic_mut(world, camera).yaw.clamp(angles.y);
    let position = orbit_point(&focus, &angles, distance);
    if follow_with_collision(world, camera, &position) && obstructed(world, camera, &focus) {
        escape_behind(world, camera);
    }
    look_from(world, camera, &focus);
    dynamic_mut(world, camera)
        .pitch
        .set_band_mode(PitchBand(if near_surface { 1 } else { 2 }));
}

#[cfg(test)]
mod tests {
    use super::{fold_right_angle, is_near_surface};

    #[test]
    fn the_surface_is_near_within_200_units() {
        assert!(is_near_surface(300.0, 100.5));
        assert!(!is_near_surface(300.0, 100.0));
        assert!(!is_near_surface(300.5, 100.0));
        assert!(is_near_surface(100.0, 300.0));
    }

    #[test]
    fn the_right_angle_folds_the_far_side_back() {
        assert_eq!(fold_right_angle(0.0), 0.0);
        assert_eq!(fold_right_angle(90.0), 90.0);
        assert_eq!(fold_right_angle(-90.0), -90.0);
        assert_eq!(fold_right_angle(120.0), 60.0);
        assert_eq!(fold_right_angle(-120.0), -60.0);
        assert_eq!(fold_right_angle(180.0), 0.0);
        assert_eq!(fold_right_angle(-180.0), 0.0);
    }
}
