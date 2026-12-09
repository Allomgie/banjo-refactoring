//! `subsystems::camera::modes::fly` (TUs `nc/ba/fly.c` and its copy `glide.c`), rows 3 and 23 of the mode
//! table: the flight's chase camera. Component 9 is a [`ReservedWord`](super::ReservedWord) (its size function
//! is dropped, D-20). Unit `l1/modes` of wave 4d (`l1/modes.md`, C5).
//!
//! Provenance: the glide TU's enter and update are the same computations as fly's (glide's enter lacks the two
//! empty calls), so they are merged here ([`enter`], [`update`]); `ncbafly_entrypoint_2` and
//! `ncbaglide_entrypoint_1` are the empty hook; the forwards `func_808000A4_ncbafly` and
//! `func_8080007C_ncbaglide` (the player's target sphere) are merged into the update's call.
//! `ncbafly_entrypoint_4` and `_5` (K&R, empty) stay functions: 4c's flight states call them with arguments.

use super::{ModeWorld, dynamic_mut, look_from, orbit_point};
use crate::subsystems::camera::CameraRef;
use crate::subsystems::camera::collision::escape_behind;
use crate::subsystems::camera::components::{
    PitchBand, TargetMode, clamp_pitch, player_target_sphere, set_target_mode,
};
use crate::subsystems::camera::dynamic::{back_yaw_of, follow_with_collision, set_spring};
use bt_core::math::angle::pitch_and_yaw_of_vector;
use bt_core::math::scalar::remap_clamped;
use bt_core::math::trig::{normalize_degrees, normalize_degrees_signed};
use bt_core::math::vec3::{self, Vec3};

/// F17. The spring's limits (10, 20, 120, 200), the spring (4, 8), band 0, slope 0, target mode 1 \[merged:
/// glide's enter is the same computation; fly's also calls [`hook_4`] and [`hook_5`], which have no body\].
#[doc(alias = "ncbafly_entrypoint_1")]
#[doc(alias = "ncbaglide_entrypoint_0")]
pub fn enter<W: ModeWorld>(world: &mut W, camera: CameraRef) {
    dynamic_mut(world, camera)
        .spring
        .set_limits([10.0, 20.0, 120.0, 200.0]);
    hook_4(world, camera, 2.0, 800.0, 350.0);
    hook_5(world, camera, 0);
    set_spring(world, camera, 4.0, 8.0);
    dynamic_mut(world, camera).pitch.set_band_mode(PitchBand(0));
    dynamic_mut(world, camera).pitch.set_slope_offset(0.0);
    set_target_mode(world, camera, TargetMode(1));
}

/// F18. As the bee (F6), but a pitch below 0 remapped from -30..-60 to 0..84, and the follow with the
/// collision (not the flat one) \[merged: glide's update is the same; the two target-sphere forwards\].
#[doc(alias = "ncbafly_entrypoint_3")]
#[doc(alias = "ncbaglide_entrypoint_2")]
#[doc(alias = "func_808000A4_ncbafly")]
#[doc(alias = "func_8080007C_ncbaglide")]
pub fn update<W: ModeWorld>(world: &mut W, camera: CameraRef) {
    let dynamic = dynamic_mut(world, camera);
    let player = dynamic.player();
    dynamic.sway.set_enabled(1);
    let position = dynamic.position();
    let (_, target) = player_target_sphere(world, player);
    let (distance, _) = dynamic_mut(world, camera).distance.current_range();
    let pitch = flight_pitch(normalize_degrees_signed(world.pitch_of(player)));
    dynamic_mut(world, camera).pitch.set_limits(pitch, pitch);
    let mut offset = Vec3::ZERO;
    vec3::subtract(&mut offset, &position, &target);
    let mut angles = Vec3::ZERO;
    pitch_and_yaw_of_vector(&offset, &mut angles);
    angles.x = clamp_pitch(world, camera, angles.x);
    angles.y = normalize_degrees(back_yaw_of(world, player) + 180.0);
    let position = orbit_point(&target, &angles, distance);
    if follow_with_collision(world, camera, &position) {
        escape_behind(world, camera);
    }
    let focus = dynamic_mut(world, camera).target.focus();
    look_from(world, camera, &focus);
}

/// The player's pitch, a pitch below 0 remapped from -30..-60 to 0..84 (a zero of either sign stays as it is).
fn flight_pitch(mut pitch: f32) -> f32 {
    if pitch < 0.0 {
        pitch = remap_clamped(pitch, -30.0, -60.0, 0.0, 84.0);
    }
    pitch
}

/// F19. Empty in this build; 4c's flight states call it with three numbers (interface F3
/// `fly_camera_hook_4`).
#[doc(alias = "ncbafly_entrypoint_4")]
pub fn hook_4<W: ModeWorld>(
    _world: &mut W,
    _camera: CameraRef,
    _first: f32,
    _second: f32,
    _third: f32,
) {
}

/// F20. Empty in this build; 4c's flight states call it with a flag (interface F3 `fly_camera_hook_5`).
#[doc(alias = "ncbafly_entrypoint_5")]
pub fn hook_5<W: ModeWorld>(_world: &mut W, _camera: CameraRef, _flag: i32) {}

#[cfg(test)]
mod tests {
    use super::flight_pitch;

    #[test]
    fn a_pitch_below_zero_is_remapped_and_a_zero_stays() {
        assert_eq!(flight_pitch(10.0), 10.0);
        assert_eq!(flight_pitch(-60.0), 84.0);
        assert_eq!(flight_pitch(-30.0), 0.0);
        assert_eq!(flight_pitch(-45.0), 42.0);
        assert_eq!(flight_pitch(-0.0).to_bits(), (-0.0f32).to_bits());
        assert_eq!(flight_pitch(0.0).to_bits(), 0.0f32.to_bits());
    }
}
