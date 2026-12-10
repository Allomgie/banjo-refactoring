//! `subsystems::camera::modes::target` (TU `nc/ba/target.c`), row 20 of the mode table: frames the player with
//! a point, the yaw locked on the point's direction. Component 22 is [`TargetModeCamera`]. Unit
//! `l1/modes_placed` of wave 4d (`l1/modes_placed.md`, C10).
//!
//! Provenance: `ncbatarget_entrypoint_0` (the size) is dropped (D-20); `ncbatarget_entrypoint_2` is the empty
//! hook; the forward `func_80800058_ncbatarget` (the target's focus) is merged into the update's call. The
//! setters are reached through 4b-3's `CameraWorld::set_target_mode_words`.

use super::{ModeWorld, dynamic_mut, look_from, orbit, orbit_point, yaw_or_zero};
use crate::subsystems::camera::CameraRef;
use crate::subsystems::camera::collision::escape_behind;
use crate::subsystems::camera::components::{
    PitchBand, TargetMode, YawLimit, clamp_pitch, set_target_mode,
};
use crate::subsystems::camera::dynamic::{
    follow_flat_with_collision, report_distance, set_profile, set_spring,
};
use bt_core::math::angle::yaw_towards_point;
use bt_core::math::vec3::{self, Vec3};

/// The profile of the orbit.
const PROFILE: (f32, f32, f32) = (2000.0, 4000.0, -4000.0);
/// The spring of the orbit.
const SPRING: (f32, f32) = (4.0, 8.0);
/// The slope offset.
const SLOPE_OFFSET: f32 = 5.0;
/// The blend the enter starts with.
const DEFAULT_BLEND: f32 = 0.5;

/// T10. Component 22 (0x10 bytes).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TargetModeCamera {
    pub point: Vec3,
    /// +0x0C: how far the look point moves from the focus to the point.
    pub blend: f32,
}

impl TargetModeCamera {
    /// The look point: `focus` moved towards the point by `blend`.
    pub fn look_point(&self, focus: &Vec3) -> Vec3 {
        let mut look = *focus;
        let mut delta = Vec3::ZERO;
        vec3::subtract(&mut delta, &self.point, focus);
        vec3::add_assign_scaled(&mut look, &delta, self.blend);
        look
    }
}

/// F50. The look point: the focus moved towards the point by `blend` ([`TargetModeCamera::look_point`]).
#[doc(alias = "func_80800008_ncbatarget")]
pub fn look_point<W: ModeWorld>(world: &mut W, camera: CameraRef) -> Vec3 {
    let dynamic = dynamic_mut(world, camera);
    dynamic.target_mode.look_point(&dynamic.target.focus())
}

/// F51. The default profile, the spring, target mode 1, band 1, slope 5; the point zeroed, blend 0.5; the
/// sway on.
#[doc(alias = "ncbatarget_entrypoint_1")]
pub fn enter<W: ModeWorld>(world: &mut W, camera: CameraRef) {
    set_profile(world, camera, PROFILE.0, PROFILE.1, PROFILE.2);
    set_spring(world, camera, SPRING.0, SPRING.1);
    set_target_mode(world, camera, TargetMode(1));
    dynamic_mut(world, camera).pitch.set_band_mode(PitchBand(1));
    dynamic_mut(world, camera)
        .pitch
        .set_slope_offset(SLOPE_OFFSET);
    let mode = &mut dynamic_mut(world, camera).target_mode;
    mode.point = Vec3::ZERO;
    mode.blend = DEFAULT_BLEND;
    dynamic_mut(world, camera).sway.set_enabled(1);
}

/// F52. The sway on; orbit from the focus; the yaw locked to the yaw from the point to the focus (0 for the
/// same x and z); the flat follow; when moved, blocked long and escaped: the report; look from the look point.
#[doc(alias = "ncbatarget_entrypoint_3")]
#[doc(alias = "func_80800058_ncbatarget")]
pub fn update<W: ModeWorld>(world: &mut W, camera: CameraRef) {
    dynamic_mut(world, camera).sway.set_enabled(1);
    let focus = dynamic_mut(world, camera).target.focus();
    let look = look_point(world, camera);
    let (_, distance, mut angles) = orbit(world, camera, &focus);
    let distance = dynamic_mut(world, camera).distance.clamp(distance);
    angles.x = clamp_pitch(world, camera, angles.x);
    let point = dynamic_mut(world, camera).target_mode.point;
    let yaw = yaw_or_zero(yaw_towards_point(&point, &focus));
    dynamic_mut(world, camera)
        .yaw
        .set_limit(YawLimit(5), yaw, yaw);
    angles.y = dynamic_mut(world, camera).yaw.clamp(angles.y);
    let position = orbit_point(&focus, &angles, distance);
    if follow_flat_with_collision(world, camera, &position)
        && dynamic_mut(world, camera).collision.blocked_long()
        && escape_behind(world, camera)
    {
        report_distance(world, camera);
    }
    look_from(world, camera, &look);
}

/// F53. The blend \[4b-3's `set_target_mode_words`\].
#[doc(alias = "ncbatarget_entrypoint_4")]
pub fn set_blend<W: ModeWorld>(world: &mut W, camera: CameraRef, blend: f32) {
    dynamic_mut(world, camera).target_mode.blend = blend;
}

/// F54. The point \[D: K&R, the vector passes through in the second register\].
#[doc(alias = "ncbatarget_entrypoint_5")]
pub fn set_point<W: ModeWorld>(world: &mut W, camera: CameraRef, point: &Vec3) {
    dynamic_mut(world, camera).target_mode.point = *point;
}

#[cfg(test)]
mod tests {
    use super::TargetModeCamera;
    use bt_core::math::vec3::Vec3;

    fn mode(blend: f32) -> TargetModeCamera {
        TargetModeCamera {
            point: Vec3 {
                x: 10.0,
                y: 20.0,
                z: -30.0,
            },
            blend,
        }
    }

    #[test]
    fn the_blend_moves_the_focus_towards_the_point() {
        let focus = Vec3 {
            x: 0.0,
            y: 0.0,
            z: 0.0,
        };
        assert_eq!(mode(0.0).look_point(&focus), focus);
        assert_eq!(mode(1.0).look_point(&focus), mode(1.0).point);
        assert_eq!(
            mode(0.5).look_point(&focus),
            Vec3 {
                x: 5.0,
                y: 10.0,
                z: -15.0
            }
        );
        assert_eq!(
            mode(2.0).look_point(&focus),
            Vec3 {
                x: 20.0,
                y: 40.0,
                z: -60.0
            }
        );
    }
}
