//! `subsystems::camera::modes::bee` (TU `nc/ba/bee.c`), row 22 of the mode table: the bee's chase camera
//! (behind the player, the pitch from the player, the distance range's first value). No component. Unit
//! `l1/modes` of wave 4d (`l1/modes.md`, C1).
//!
//! Provenance: `ncbabee_entrypoint_1` is the empty hook ([`empty_hook`](super::empty_hook)); the forward
//! `func_80800070_ncbabee` (the player's target sphere, the radius dropped) is merged into the update's call.

use super::{ModeWorld, dynamic_mut, look_from};
use crate::subsystems::camera::CameraRef;
use crate::subsystems::camera::collision::escape_behind;
use crate::subsystems::camera::components::{
    PitchBand, TargetMode, clamp_pitch, player_target_sphere, set_target_mode,
};
use crate::subsystems::camera::dynamic::{
    back_yaw_of, follow_flat_with_collision, set_profile, set_spring,
};
use bt_core::math::angle::pitch_and_yaw_of_vector;
use bt_core::math::trig::{normalize_degrees, normalize_degrees_signed};
use bt_core::math::vec3::{self, Vec3};

/// F5. The profile (2000, 4000, -4000), the spring (4, 8), the pitch band 0 and slope 0, target mode 1.
#[doc(alias = "ncbabee_entrypoint_0")]
pub fn enter<W: ModeWorld>(world: &mut W, camera: CameraRef) {
    set_profile(world, camera, 2000.0, 4000.0, -4000.0);
    set_spring(world, camera, 4.0, 8.0);
    dynamic_mut(world, camera).pitch.set_band_mode(PitchBand(0));
    dynamic_mut(world, camera).pitch.set_slope_offset(0.0);
    set_target_mode(world, camera, TargetMode(1));
}

/// F6. Behind the player (its back yaw plus 180), the pitch limits at the player's pitch, the distance
/// range's first value; the flat follow with the collision, then the escape behind when it moved; look from
/// the target's focus.
#[doc(alias = "ncbabee_entrypoint_2")]
#[doc(alias = "func_80800070_ncbabee")]
pub fn update<W: ModeWorld>(world: &mut W, camera: CameraRef) {
    let dynamic = dynamic_mut(world, camera);
    let player = dynamic.player();
    dynamic.sway.set_enabled(1);
    let mut position = dynamic.position();
    let (_, target) = player_target_sphere(world, player);
    let (distance, _) = dynamic_mut(world, camera).distance.current_range();
    let pitch = normalize_degrees_signed(world.pitch_of(player));
    dynamic_mut(world, camera).pitch.set_limits(pitch, pitch);
    let mut offset = Vec3::ZERO;
    vec3::subtract(&mut offset, &position, &target);
    let mut angles = Vec3::ZERO;
    pitch_and_yaw_of_vector(&offset, &mut angles);
    angles.x = clamp_pitch(world, camera, angles.x);
    angles.y = normalize_degrees(back_yaw_of(world, player) + 180.0);
    vec3::set_direction_from_angles(&mut offset, &angles, distance);
    vec3::add(&mut position, &target, &offset);
    if follow_flat_with_collision(world, camera, &position) {
        escape_behind(world, camera);
    }
    let focus = dynamic_mut(world, camera).target.focus();
    look_from(world, camera, &focus);
}
