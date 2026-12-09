//! `subsystems::camera::modes::climb` (TU `nc/ba/climb.c`), row 12 of the mode table: the orbit while the
//! player climbs. Component 3 is a [`ReservedWord`](super::ReservedWord) (its size function is dropped, D-20).
//! Unit `l1/modes` of wave 4d (`l1/modes.md`, C2).
//!
//! Provenance: `ncbaclimb_entrypoint_2` is the empty hook; the two forwards `func_80800008_ncbaclimb` and
//! `func_80800028_ncbaclimb` (the target's focus) are merged into the update's calls.

use super::{ModeWorld, dynamic_mut, look_from, obstructed, orbit, orbit_point};
use crate::actors::player::movement::climb_target::ClimbKind;
use crate::subsystems::camera::CameraRef;
use crate::subsystems::camera::collision::{avoid_walls, escape_behind};
use crate::subsystems::camera::components::{
    PitchBand, TargetMode, YawLimit, clamp_pitch, set_target_mode,
};
use crate::subsystems::camera::dynamic::{
    back_yaw_of, follow_with_collision, report_distance, set_spring,
};
use bt_core::math::angle::signed_angle_difference;

/// F7. The spring (4, 8), target mode 2, pitch band 0, slope 0.
#[doc(alias = "ncbaclimb_entrypoint_1")]
pub fn enter<W: ModeWorld>(world: &mut W, camera: CameraRef) {
    set_spring(world, camera, 4.0, 8.0);
    set_target_mode(world, camera, TargetMode(2));
    dynamic_mut(world, camera).pitch.set_band_mode(PitchBand(0));
    dynamic_mut(world, camera).pitch.set_slope_offset(0.0);
}

/// F8. Orbit: the wall avoidance unless the climb kind is 2 (a wall); distance, pitch, yaw clamped; the pitch
/// limits -60 to 60, clamped again; on a wall the yaw limited to 45 either side of the back yaw; the follow
/// with the collision; when moved and (blocked long or too far): the escape, and when it escaped the report.
#[doc(alias = "ncbaclimb_entrypoint_3")]
#[doc(alias = "func_80800008_ncbaclimb")]
#[doc(alias = "func_80800028_ncbaclimb")]
pub fn update<W: ModeWorld>(world: &mut W, camera: CameraRef) {
    let player = dynamic_mut(world, camera).player();
    let on_wall = world.climb_kind(player) == ClimbKind::WALL;
    if !on_wall {
        avoid_walls(world, camera, true, false);
    }
    let focus = dynamic_mut(world, camera).target.focus();
    let (_, distance, mut angles) = orbit(world, camera, &focus);
    let distance = dynamic_mut(world, camera).distance.clamp(distance);
    angles.x = clamp_pitch(world, camera, angles.x);
    angles.y = dynamic_mut(world, camera).yaw.clamp(angles.y);
    dynamic_mut(world, camera).pitch.set_limits(-60.0, 60.0);
    angles.x = clamp_pitch(world, camera, angles.x);
    if on_wall {
        let centre = signed_angle_difference(back_yaw_of(world, player), 180.0);
        let yaw = &mut dynamic_mut(world, camera).yaw;
        yaw.set_limit(YawLimit(5), centre - 45.0, centre + 45.0);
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
