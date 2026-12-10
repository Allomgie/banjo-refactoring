//! `subsystems::camera::modes::pan` (TU `nc/ba/pan.c`), row 8 of the mode table: an orbit that keeps its yaw
//! until a collision or the yaw limits move the camera. Component 14 is [`PanCamera`]. Unit
//! `l1/modes_placed` of wave 4d (`l1/modes_placed.md`, C6).
//!
//! Provenance: `ncbapan_entrypoint_0` (the size) is dropped (D-20); `ncbapan_entrypoint_2` is the empty hook;
//! the forwards `func_80800008_ncbapan` and `func_80800028_ncbapan` (the target's focus) are merged into the
//! callers' calls.

use super::{ModeWorld, dynamic_mut, look_from, obstructed, orbit, orbit_point, yaw_or_zero};
use crate::subsystems::camera::CameraRef;
use crate::subsystems::camera::collision::{avoid_walls, escape_behind};
use crate::subsystems::camera::components::{PitchBand, TargetMode, clamp_pitch, set_target_mode};
use crate::subsystems::camera::dynamic::{
    follow_flat_with_collision, report_distance, set_profile, set_spring,
};
use bt_core::math::angle::yaw_of_xz_vector;
use bt_core::math::vec3::{self, Vec3};

/// The profile of the orbit.
const PROFILE: (f32, f32, f32) = (2000.0, 4000.0, -4000.0);
/// The spring of the orbit.
const SPRING: (f32, f32) = (4.0, 8.0);
/// The slope offset.
const SLOPE_OFFSET: f32 = 5.0;

/// T7. Component 14 (4 bytes): the kept yaw.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PanCamera {
    pub yaw: f32,
}

/// F39. The yaw of the position's flat offset from the focus into the component (0 for a zero offset, as
/// the C's `yaw_of_xz_vector`).
#[doc(alias = "func_80800048_ncbapan")]
pub fn keep_yaw<W: ModeWorld>(world: &mut W, camera: CameraRef) {
    let dynamic = dynamic_mut(world, camera);
    let (position, focus) = (dynamic.position(), dynamic.target.focus());
    let mut offset = Vec3::ZERO;
    vec3::subtract(&mut offset, &position, &focus);
    dynamic.pan.yaw = yaw_or_zero(yaw_of_xz_vector(&offset));
}

/// F40. The default profile, the spring, target mode 1, band 1, slope 5; F39.
#[doc(alias = "ncbapan_entrypoint_1")]
pub fn enter<W: ModeWorld>(world: &mut W, camera: CameraRef) {
    set_profile(world, camera, PROFILE.0, PROFILE.1, PROFILE.2);
    set_spring(world, camera, SPRING.0, SPRING.1);
    set_target_mode(world, camera, TargetMode(1));
    dynamic_mut(world, camera).pitch.set_band_mode(PitchBand(1));
    dynamic_mut(world, camera)
        .pitch
        .set_slope_offset(SLOPE_OFFSET);
    keep_yaw(world, camera);
}

/// F41. Orbit with the avoidance; the clamped yaw replaces the kept one only when the clamp changed it; the
/// kept yaw is used; the flat follow; when moved: (blocked long or too far) and escaped, the report; F39;
/// look from the focus.
#[doc(alias = "ncbapan_entrypoint_3")]
#[doc(alias = "func_80800008_ncbapan")]
#[doc(alias = "func_80800028_ncbapan")]
pub fn update<W: ModeWorld>(world: &mut W, camera: CameraRef) {
    let focus = dynamic_mut(world, camera).target.focus();
    let (_, distance, mut angles) = orbit(world, camera, &focus);
    avoid_walls(world, camera, true, false);
    let distance = dynamic_mut(world, camera).distance.clamp(distance);
    angles.x = clamp_pitch(world, camera, angles.x);
    let clamped = dynamic_mut(world, camera).yaw.clamp(angles.y);
    if clamped != angles.y {
        dynamic_mut(world, camera).pan.yaw = clamped;
    }
    angles.y = dynamic_mut(world, camera).pan.yaw;
    let position = orbit_point(&focus, &angles, distance);
    if follow_flat_with_collision(world, camera, &position) {
        if obstructed(world, camera, &focus) && escape_behind(world, camera) {
            report_distance(world, camera);
        }
        keep_yaw(world, camera);
    }
    let focus = dynamic_mut(world, camera).target.focus();
    look_from(world, camera, &focus);
}
