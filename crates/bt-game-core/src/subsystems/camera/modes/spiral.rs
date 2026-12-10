//! `subsystems::camera::modes::spiral` (TU `nc/ba/spiral.c`), row 18 of the mode table: an orbit whose yaw
//! stays within 10 degrees of the direction from a centre prop (spiral volumes, node kind 7). Component 18 is
//! [`SpiralCamera`]. Unit `l1/modes_placed` of wave 4d (`l1/modes_placed.md`, C8).
//!
//! Provenance: `ncbaspiral_entrypoint_0` (the size) is dropped (D-20); `ncbaspiral_entrypoint_2` is the empty
//! hook; the forwards `func_80800008_ncbaspiral` and `func_80800028_ncbaspiral` (the target's focus) are merged
//! into the update's calls. The start is reached through 4b-3's `CameraWorld::start_spiral`.

use super::{ModeWorld, dynamic_mut, look_from, obstructed, orbit, orbit_point, yaw_or_zero};
use super::{PlacedModeWorld, node_field};
use crate::subsystems::camera::CameraRef;
use crate::subsystems::camera::collision::escape_behind;
use crate::subsystems::camera::components::{
    PitchBand, TargetMode, YawLimit, clamp_pitch, set_target_mode,
};
use crate::subsystems::camera::dynamic::{follow_with_collision, report_distance, set_spring};
use bt_core::math::angle::yaw_towards_point;
use bt_core::math::vec3::Vec3;

/// The spring of the orbit.
const SPRING: (f32, f32) = (4.0, 8.0);
/// The slope offset.
const SLOPE_OFFSET: f32 = 5.0;
/// How far the yaw may leave the direction from the centre.
const YAW_WINDOW: f32 = 10.0;
/// The panic of a spiral without a centre prop (row V13).
const NO_CENTRE_PROP: &str = "spiral start: no centre prop";
/// The id of the first centre prop: a volume's number is added to it.
const CENTRE_PROP_BASE: i32 = 0x1D1;

/// T8. Component 18 (0x10 bytes).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SpiralCamera {
    /// +0x00: the volume whose centre is held; -1 for none \[O4: the C's -1 is compared with the volume
    /// ids\].
    pub volume: i32,
    /// +0x04: the centre prop's position.
    pub centre: Vec3,
}

/// F44. The spring, target mode 1, band 1, slope 5; no centre.
#[doc(alias = "ncbaspiral_entrypoint_1")]
pub fn enter<W: ModeWorld>(world: &mut W, camera: CameraRef) {
    set_spring(world, camera, SPRING.0, SPRING.1);
    set_target_mode(world, camera, TargetMode(1));
    dynamic_mut(world, camera).pitch.set_band_mode(PitchBand(1));
    dynamic_mut(world, camera)
        .pitch
        .set_slope_offset(SLOPE_OFFSET);
    let spiral = &mut dynamic_mut(world, camera).spiral;
    spiral.centre = Vec3::ZERO;
    spiral.volume = -1;
}

/// F45. Orbit, the yaw within 10 of the yaw from the centre to the focus (0 for the same x and z); the follow
/// with the collision; the escape and the report as the ledge.
#[doc(alias = "ncbaspiral_entrypoint_3")]
#[doc(alias = "func_80800008_ncbaspiral")]
#[doc(alias = "func_80800028_ncbaspiral")]
pub fn update<W: ModeWorld>(world: &mut W, camera: CameraRef) {
    let focus = dynamic_mut(world, camera).target.focus();
    let (_, distance, mut angles) = orbit(world, camera, &focus);
    let distance = dynamic_mut(world, camera).distance.clamp(distance);
    angles.x = clamp_pitch(world, camera, angles.x);
    let centre = dynamic_mut(world, camera).spiral.centre;
    let centre_yaw = yaw_or_zero(yaw_towards_point(&centre, &focus));
    let yaw = &mut dynamic_mut(world, camera).yaw;
    yaw.set_limit(
        YawLimit(5),
        centre_yaw - YAW_WINDOW,
        centre_yaw + YAW_WINDOW,
    );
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

/// F46. The centre from `centre`, no volume \[D: K&R, the vector passes through in the second register\]. No
/// caller in the game (decomp `dd255b2`).
#[doc(alias = "ncbaspiral_entrypoint_4")]
pub fn set_centre<W: ModeWorld>(world: &mut W, camera: CameraRef, centre: &Vec3) {
    let spiral = &mut dynamic_mut(world, camera).spiral;
    spiral.centre = *centre;
    spiral.volume = -1;
}

/// F47. For a new volume: its node's number `n`, the prop with id `n + 0x1D1` nearest the player first, its
/// position as the centre; the volume kept \[4b-3's `start_spiral`\].
///
/// # Panics
///
/// "spiral start: node without its number" for a node of another kind (row V12) and "spiral start: no centre
/// prop" without a prop (the original reads the prop's position through NULL; row V13), both glitch
/// candidates.
#[doc(alias = "ncbaspiral_entrypoint_5")]
pub fn start<W: ModeWorld + PlacedModeWorld>(world: &mut W, camera: CameraRef, volume: i32) {
    if volume == dynamic_mut(world, camera).spiral.volume {
        return;
    }
    world.select_node(volume);
    let number = node_field(world.node_number(), "spiral", "its number");
    let player = dynamic_mut(world, camera).player();
    let position = world.player_position_of(player);
    let prop = world
        .first_prop_near(number + CENTRE_PROP_BASE, &position)
        .unwrap_or_else(|| panic!("{NO_CENTRE_PROP}"));
    let centre = world.prop_place(prop);
    let spiral = &mut dynamic_mut(world, camera).spiral;
    spiral.centre = centre;
    spiral.volume = volume;
}
