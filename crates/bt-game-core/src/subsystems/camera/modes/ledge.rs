//! `subsystems::camera::modes::ledge` (TU `nc/ba/ledge.c`), row 21 of the mode table: the orbit at a ledge.
//! No component. Unit `l1/modes` of wave 4d (`l1/modes.md`, C6).
//!
//! Provenance: `ncbaledge_entrypoint_1` is the empty hook; the forwards `func_80800000_ncbaledge` and
//! `func_80800020_ncbaledge` (the target's focus) are merged into the update's calls; the string mode's enter
//! (`nc/ba/string.c`, no caller of its own) is the same computation as the ledge's and carries its alias here.

use super::{ModeWorld, dynamic_mut, look_from, obstructed, orbit, orbit_point};
use crate::subsystems::camera::CameraRef;
use crate::subsystems::camera::collision::escape_behind;
use crate::subsystems::camera::components::{
    PitchBand, TargetMode, YawLimit, clamp_pitch, set_target_mode,
};
use crate::subsystems::camera::dynamic::{
    back_yaw_of, follow_with_collision, report_distance, set_spring,
};
use bt_core::math::angle::signed_angle_difference;

/// F21. The spring (4, 8), target mode 1, band 1, slope 5 \[merged: the string mode's enter is the same
/// computation\].
#[doc(alias = "ncbaledge_entrypoint_0")]
#[doc(alias = "ncbastring_entrypoint_1")]
pub fn enter<W: ModeWorld>(world: &mut W, camera: CameraRef) {
    set_spring(world, camera, 4.0, 8.0);
    set_target_mode(world, camera, TargetMode(1));
    dynamic_mut(world, camera).pitch.set_band_mode(PitchBand(1));
    dynamic_mut(world, camera).pitch.set_slope_offset(5.0);
}

/// F22. Orbit with the yaw limited to 45 either side of the back yaw; the follow with the collision; when
/// moved and (blocked long or too far) and escaped: the report.
#[doc(alias = "ncbaledge_entrypoint_2")]
#[doc(alias = "func_80800000_ncbaledge")]
#[doc(alias = "func_80800020_ncbaledge")]
pub fn update<W: ModeWorld>(world: &mut W, camera: CameraRef) {
    let focus = dynamic_mut(world, camera).target.focus();
    let (_, distance, mut angles) = orbit(world, camera, &focus);
    let distance = dynamic_mut(world, camera).distance.clamp(distance);
    angles.x = clamp_pitch(world, camera, angles.x);
    angles.y = dynamic_mut(world, camera).yaw.clamp(angles.y);
    let player = dynamic_mut(world, camera).player();
    let centre = signed_angle_difference(back_yaw_of(world, player), 180.0);
    let yaw = &mut dynamic_mut(world, camera).yaw;
    yaw.set_limit(YawLimit(5), centre - 45.0, centre + 45.0);
    angles.y = yaw.clamp(angles.y);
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
