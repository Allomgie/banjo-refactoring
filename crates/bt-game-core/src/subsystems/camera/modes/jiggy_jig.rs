//! `subsystems::camera::modes::jiggy_jig` (TU `nc/ba/jig.c`): an orbit at a fixed distance and pitch, probably
//! the camera of the Jiggy dance. Component 11 is [`JigCamera`]; the mode table has no row for it and nothing
//! in the game calls it (decomp `dd255b2`). Unit `l1/modes_placed` of wave 4d (`l1/modes_placed.md`, C5).
//!
//! Provenance: `ncbajig_entrypoint_0` (the size) is dropped (D-20); `ncbajig_entrypoint_2` is the empty hook;
//! the forwards `func_80800008_ncbajig` and `func_80800028_ncbajig` (the target's focus) are merged into the
//! update's calls.

use super::{ModeWorld, dynamic_mut, look_from, orbit, orbit_point};
use crate::subsystems::camera::CameraRef;
use crate::subsystems::camera::collision::escape_behind;
use crate::subsystems::camera::components::{PitchBand, TargetMode, clamp_pitch, set_target_mode};
use crate::subsystems::camera::dynamic::{follow_with_collision, report_distance, set_spring};

/// The spring of the orbit.
const SPRING: (f32, f32) = (1.8, 14.0);
/// The farthest distance of the orbit.
const MAX_DISTANCE: f32 = 290.0;
/// The pitch the orbit keeps.
const PITCH: f32 = 12.0;
/// The slope offset.
const SLOPE_OFFSET: f32 = 5.0;

/// T6. Component 11 (0xC bytes).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct JigCamera {
    pub max_distance: f32,
    pub pitch: f32,
    /// +0x08: nothing reads or writes it.
    pub unused: u32,
}

/// F37. The spring, distance 290 and pitch 12, band 0, slope 5, target mode 5.
#[doc(alias = "ncbajig_entrypoint_1")]
pub fn enter<W: ModeWorld>(world: &mut W, camera: CameraRef) {
    set_spring(world, camera, SPRING.0, SPRING.1);
    let jig = &mut dynamic_mut(world, camera).jig;
    jig.max_distance = MAX_DISTANCE;
    jig.pitch = PITCH;
    dynamic_mut(world, camera).pitch.set_band_mode(PitchBand(0));
    dynamic_mut(world, camera)
        .pitch
        .set_slope_offset(SLOPE_OFFSET);
    set_target_mode(world, camera, TargetMode(5));
}

/// F38. Orbit, the distance at most `max_distance`, the pitch limits at `pitch`; the follow with the
/// collision; when moved, blocked long and escaped: the report.
#[doc(alias = "ncbajig_entrypoint_3")]
#[doc(alias = "func_80800008_ncbajig")]
#[doc(alias = "func_80800028_ncbajig")]
pub fn update<W: ModeWorld>(world: &mut W, camera: CameraRef) {
    let focus = dynamic_mut(world, camera).target.focus();
    let (_, distance, mut angles) = orbit(world, camera, &focus);
    let mut distance = dynamic_mut(world, camera).distance.clamp(distance);
    let jig = dynamic_mut(world, camera).jig;
    if jig.max_distance < distance {
        distance = jig.max_distance;
    }
    dynamic_mut(world, camera)
        .pitch
        .set_limits(jig.pitch, jig.pitch);
    angles.x = clamp_pitch(world, camera, angles.x);
    angles.y = dynamic_mut(world, camera).yaw.clamp(angles.y);
    let position = orbit_point(&focus, &angles, distance);
    if follow_with_collision(world, camera, &position)
        && dynamic_mut(world, camera).collision.blocked_long()
        && escape_behind(world, camera)
    {
        report_distance(world, camera);
    }
    let focus = dynamic_mut(world, camera).target.focus();
    look_from(world, camera, &focus);
}
