//! `subsystems::camera::modes::pivot` (TU `nc/ba/pivot.c`), row 19 of the mode table: an orbit with the
//! roll component's yaw offset, routed through the camera's waypoints. Component 16 is a
//! [`ReservedWord`](super::ReservedWord) (its size function is dropped, D-20). Unit `l1/modes_placed` of
//! wave 4d (`l1/modes_placed.md`, C7).
//!
//! Provenance: `ncbapivot_entrypoint_0` (the size) is dropped; `ncbapivot_entrypoint_2` is the empty hook; the
//! forward `func_80800008_ncbapivot` (the target's focus) is merged into the update's calls.

use super::waypoint::route;
use super::{ModeWorld, dynamic_mut, look_from, orbit_point};
use crate::subsystems::camera::CameraRef;
use crate::subsystems::camera::collision::{avoid_walls, escape_behind};
use crate::subsystems::camera::components::{PitchBand, TargetMode, clamp_pitch, set_target_mode};
use crate::subsystems::camera::dynamic::{
    follow_flat_with_collision, notify_player_record, report_distance, set_profile, set_spring,
};
use bt_core::math::angle::pitch_and_yaw_of_vector;
use bt_core::math::vec3::{self, Vec3};

/// The profile of the orbit.
const PROFILE: (f32, f32, f32) = (2000.0, 4000.0, -4000.0);
/// The spring of the orbit.
const SPRING: (f32, f32) = (4.0, 8.0);
/// The slope offset.
const SLOPE_OFFSET: f32 = 5.0;

/// F42. The default profile, the spring, target mode 1, band 1, slope 5.
#[doc(alias = "ncbapivot_entrypoint_1")]
pub fn enter<W: ModeWorld>(world: &mut W, camera: CameraRef) {
    set_profile(world, camera, PROFILE.0, PROFILE.1, PROFILE.2);
    set_spring(world, camera, SPRING.0, SPRING.1);
    set_target_mode(world, camera, TargetMode(1));
    dynamic_mut(world, camera).pitch.set_band_mode(PitchBand(1));
    dynamic_mut(world, camera)
        .pitch
        .set_slope_offset(SLOPE_OFFSET);
}

/// F43. The sway on; the avoidance; the look point is the focus routed through the waypoints; orbit from it,
/// the distance clamped with the waypoints' length added and taken off again; the yaw plus the roll
/// component's offset; the flat follow; when moved: blocked long, then escape and report; else too far from
/// the look point or from the focus, then escape and report; look from the focus; with waypoints, the player
/// record's note.
#[doc(alias = "ncbapivot_entrypoint_3")]
#[doc(alias = "func_80800008_ncbapivot")]
pub fn update<W: ModeWorld>(world: &mut W, camera: CameraRef) {
    dynamic_mut(world, camera).sway.set_enabled(1);
    avoid_walls(world, camera, true, false);
    let target = dynamic_mut(world, camera).target.focus();
    let position = dynamic_mut(world, camera).position();
    let mut look = target;
    let waypoint_distance = if dynamic_mut(world, camera).waypoint.count != 0 {
        route(world, camera, &mut look, &position)
    } else {
        0.0
    };
    let mut offset = Vec3::ZERO;
    vec3::subtract(&mut offset, &position, &look);
    let total_distance = vec3::length(&offset) + waypoint_distance;
    let mut angles = Vec3::ZERO;
    pitch_and_yaw_of_vector(&offset, &mut angles);
    let distance = dynamic_mut(world, camera).distance.clamp(total_distance);
    angles.x = clamp_pitch(world, camera, angles.x);
    angles.y = dynamic_mut(world, camera).yaw.clamp(angles.y);
    angles.y += dynamic_mut(world, camera).roll.roll();
    let distance = distance - waypoint_distance;
    let position = orbit_point(&look, &angles, distance);
    if follow_flat_with_collision(world, camera, &position) {
        let blocked = dynamic_mut(world, camera).collision.blocked_long();
        let obstructed = blocked || {
            let dynamic = dynamic_mut(world, camera);
            let current = dynamic.position();
            dynamic.distance.is_too_far(&current, &look) || {
                let current = dynamic.position();
                dynamic.distance.is_too_far(&current, &target)
            }
        };
        if obstructed && escape_behind(world, camera) {
            report_distance(world, camera);
        }
    }
    look_from(world, camera, &target);
    if waypoint_distance != 0.0 {
        notify_player_record(world, camera);
    }
}
