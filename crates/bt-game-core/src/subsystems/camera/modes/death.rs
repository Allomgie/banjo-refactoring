//! `subsystems::camera::modes::death` (TU `nc/ba/die.c`), row 10 of the mode table: the orbit of the dying
//! player, its pitch derived from a stored height. Unit `l1/modes` of wave 4d (`l1/modes.md`, C3).
//!
//! Provenance: `ncbadie_entrypoint_2` is the empty hook; the forward `func_80800048_ncbadie` (the target's
//! focus) is merged into the update's calls; `ncbadie_entrypoint_0` (the component's size) is dropped (D-20).

use super::{ModeWorld, dynamic_mut, look_from, orbit, orbit_point};
use crate::subsystems::camera::CameraRef;
use crate::subsystems::camera::collision::escape_behind;
use crate::subsystems::camera::components::{PitchBand, TargetMode, clamp_pitch, set_target_mode};
use crate::subsystems::camera::dynamic::{follow_with_collision, report_distance, set_spring};
use bt_core::math::trig::arcsin_degrees;
use bt_core::math::vec3::Vec3;

/// The farthest the dying player's camera stands from the focus.
const DISTANCE_CAP: f32 = 220.0;
/// The height the pitch is measured from (the pitch is the arcsine of `(120 - height) / 220`).
const PITCH_REFERENCE: f32 = 120.0;

/// T2. Component 4 (4 bytes): the height the pitch derives from.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct DeathCamera {
    pub height: f32,
}

/// F9. The focus raised by the height (the look point of [`update`]) (`func_80800008_ncbadie`).
#[doc(alias = "func_80800008_ncbadie")]
pub fn raised_focus<W: ModeWorld>(world: &mut W, camera: CameraRef) -> Vec3 {
    let dynamic = dynamic_mut(world, camera);
    let mut focus = dynamic.target.focus();
    focus.y += dynamic.die.height;
    focus
}

/// F10. The height 30, the spring (1.4, 14), band 0, slope 5, target mode 4.
#[doc(alias = "ncbadie_entrypoint_1")]
pub fn enter<W: ModeWorld>(world: &mut W, camera: CameraRef) {
    set_height(world, camera, 30.0);
    set_spring(world, camera, 1.4, 14.0);
    dynamic_mut(world, camera).pitch.set_band_mode(PitchBand(0));
    dynamic_mut(world, camera).pitch.set_slope_offset(5.0);
    set_target_mode(world, camera, TargetMode(4));
}

/// F11. Stores the height (4c's states; interface F3 `set_death_camera_height`).
#[doc(alias = "ncbadie_entrypoint_3")]
pub fn set_height<W: ModeWorld>(world: &mut W, camera: CameraRef, height: f32) {
    dynamic_mut(world, camera).die.height = height;
}

/// F12. Orbit at most 220 away, the pitch fixed at the arcsine of `(120 - height) / 220` (bt_core stops
/// beyond its table: heights outside -100 to 340); the follow with the collision; when moved, blocked long
/// and escaped: the report; look from the raised focus.
///
/// # Panics
///
/// As [`arcsin_degrees`].
#[doc(alias = "ncbadie_entrypoint_4")]
pub fn update<W: ModeWorld>(world: &mut W, camera: CameraRef) {
    let focus = dynamic_mut(world, camera).target.focus();
    let (_, distance, mut angles) = orbit(world, camera, &focus);
    let mut distance = dynamic_mut(world, camera).distance.clamp(distance);
    if distance > DISTANCE_CAP {
        distance = DISTANCE_CAP;
    }
    let pitch =
        arcsin_degrees((PITCH_REFERENCE - dynamic_mut(world, camera).die.height) / DISTANCE_CAP);
    dynamic_mut(world, camera).pitch.set_limits(pitch, pitch);
    angles.x = clamp_pitch(world, camera, angles.x);
    angles.y = dynamic_mut(world, camera).yaw.clamp(angles.y);
    let position = orbit_point(&focus, &angles, distance);
    if follow_with_collision(world, camera, &position)
        && dynamic_mut(world, camera).collision.blocked_long()
        && escape_behind(world, camera)
    {
        report_distance(world, camera);
    }
    let raised = raised_focus(world, camera);
    look_from(world, camera, &raised);
}
