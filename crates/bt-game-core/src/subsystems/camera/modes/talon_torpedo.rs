//! `subsystems::camera::modes::talon_torpedo` (TU `nc/ba/kaztorp.c`), row 26 of the mode table: the Talon
//! Torpedo's camera. No component. Unit `l1/modes` of wave 4d (`l1/modes.md`, C10).
//!
//! Provenance: `ncbakaztorp_entrypoint_0` is the empty hook.

use super::submarine::fold_right_angle;
use super::{ModeWorld, dynamic_mut, look_from, orbit, orbit_point};
use crate::subsystems::camera::CameraRef;
use crate::subsystems::camera::collision::{avoid_walls, escape_behind};
use crate::subsystems::camera::components::{PitchBand, TargetMode, clamp_pitch, set_target_mode};
use crate::subsystems::camera::dynamic::{follow_flat_with_collision, set_profile, set_spring};
use bt_core::math::angle::signed_angle_difference;
use bt_core::math::trig::normalize_degrees_signed;

/// The tilt of the camera per unit of the thrust: `thrust / 225 * 0.4`.
const THRUST_REFERENCE: f32 = 225.0;
const TILT_FACTOR: f32 = 0.4;

/// F28. The default profile (2000, 4000, -4000), the spring (4, 8), target mode 1, band 2, slope 0.
#[doc(alias = "ncbakaztorp_entrypoint_1")]
pub fn enter<W: ModeWorld>(world: &mut W, camera: CameraRef) {
    set_profile(world, camera, 2000.0, 4000.0, -4000.0);
    set_spring(world, camera, 4.0, 8.0);
    set_target_mode(world, camera, TargetMode(1));
    dynamic_mut(world, camera).pitch.set_band_mode(PitchBand(2));
    dynamic_mut(world, camera).pitch.set_slope_offset(0.0);
}

/// F29. As the submarine (F23) with the thrust tilt `thrust / 225 * 0.4`, the yaw tilt always, the flat
/// follow and the escape when it moved; no band change.
#[doc(alias = "ncbakaztorp_entrypoint_2")]
pub fn update<W: ModeWorld>(world: &mut W, camera: CameraRef) {
    let focus = dynamic_mut(world, camera).target.focus();
    let (_, distance, mut angles) = orbit(world, camera, &focus);
    avoid_walls(world, camera, true, true);
    let distance = dynamic_mut(world, camera).distance.clamp(distance);
    let player = dynamic_mut(world, camera).player();
    let rotation = dynamic_mut(world, camera).rotation();
    let motion = world.thrust_motion(player);
    let player_pitch = signed_angle_difference(180.0, motion.pitch);
    let yaw_difference =
        fold_right_angle(normalize_degrees_signed(rotation.y - motion.yaw - 180.0));
    let pitch_difference = fold_right_angle(normalize_degrees_signed(rotation.x - player_pitch));
    let tilt = motion.speed / THRUST_REFERENCE * TILT_FACTOR;
    angles.x -= tilt * pitch_difference;
    angles.y -= tilt * yaw_difference;
    angles.x = clamp_pitch(world, camera, angles.x);
    angles.y = dynamic_mut(world, camera).yaw.clamp(angles.y);
    let position = orbit_point(&focus, &angles, distance);
    if follow_flat_with_collision(world, camera, &position) {
        escape_behind(world, camera);
    }
    look_from(world, camera, &focus);
}
