//! `subsystems::camera::modes::suck` (TU `nc/ba/suck.c`), row 25 of the mode table: the orbit while the
//! player sucks. No component. Unit `l1/modes` of wave 4d (`l1/modes.md`, C8).
//!
//! Provenance: `ncbasuck_entrypoint_1` is the empty hook; the forwards `func_80800000_ncbasuck` and
//! `func_80800020_ncbasuck` (the target's focus) and `func_80800094_ncbasuck`, `func_808000C4_ncbasuck` (the
//! player's yaw-override flag and angle: \[D\] K&R, the camera passes through to the player's lookup) are
//! merged into the update's calls.

use super::{ModeWorld, dynamic_mut, look_from, obstructed, orbit, orbit_point};
use crate::subsystems::camera::CameraRef;
use crate::subsystems::camera::collision::{avoid_walls, escape_behind};
use crate::subsystems::camera::components::{
    PitchBand, TargetMode, YawLimit, clamp_pitch, set_target_mode,
};
use crate::subsystems::camera::dynamic::{follow_with_collision, report_distance, set_spring};

/// F24. The spring (4, 8), target mode 1, band 0, slope 0.
#[doc(alias = "ncbasuck_entrypoint_0")]
pub fn enter<W: ModeWorld>(world: &mut W, camera: CameraRef) {
    set_spring(world, camera, 4.0, 8.0);
    set_target_mode(world, camera, TargetMode(1));
    dynamic_mut(world, camera).pitch.set_band_mode(PitchBand(0));
    dynamic_mut(world, camera).pitch.set_slope_offset(0.0);
}

/// F25. With the player's yaw override off: the wall avoidance; orbit, pitch limits -60 to 60; with it on:
/// the yaw limited to 45 either side of the override's angle; the follow with the collision; the escape and
/// the report as the ledge.
#[doc(alias = "ncbasuck_entrypoint_2")]
#[doc(alias = "func_80800000_ncbasuck")]
#[doc(alias = "func_80800020_ncbasuck")]
#[doc(alias = "func_80800094_ncbasuck")]
#[doc(alias = "func_808000C4_ncbasuck")]
pub fn update<W: ModeWorld>(world: &mut W, camera: CameraRef) {
    let player = dynamic_mut(world, camera).player();
    let locked = world.yaw_override_on(player) != 0;
    let focus = dynamic_mut(world, camera).target.focus();
    let (_, distance, mut angles) = orbit(world, camera, &focus);
    if !locked {
        avoid_walls(world, camera, true, false);
    }
    let distance = dynamic_mut(world, camera).distance.clamp(distance);
    angles.x = clamp_pitch(world, camera, angles.x);
    angles.y = dynamic_mut(world, camera).yaw.clamp(angles.y);
    dynamic_mut(world, camera).pitch.set_limits(-60.0, 60.0);
    angles.x = clamp_pitch(world, camera, angles.x);
    if locked {
        let stored = world.yaw_override(player);
        let yaw = &mut dynamic_mut(world, camera).yaw;
        yaw.set_limit(YawLimit(5), stored - 45.0, stored + 45.0);
        angles.y = yaw.clamp(angles.y);
    }
    let position = orbit_point(&focus, &angles, distance);
    if follow_with_collision(world, camera, &position)
        && obstructed(world, camera, &focus)
        && escape_behind(world, camera)
    {
        report_distance(world, camera);
    }
    let focus = dynamic_mut(world, camera).target.focus();
    look_from(world, camera, &focus);
}
