//! `subsystems::camera::modes::dive` (TU `nc/ba/dive.c`), row 4 of the mode table: the camera of a dive,
//! pulled back along a stored direction. Unit `l1/modes` of wave 4d (`l1/modes.md`, C4).
//!
//! Provenance: the forward `func_80800080_ncbadive` (the target's focus) is merged into the update's calls;
//! `ncbadive_entrypoint_0` (the component's size) is dropped (D-20).

use super::{ModeWorld, dynamic_mut, look_from};
use crate::subsystems::camera::CameraRef;
use crate::subsystems::camera::collision::{SweepKind, search_free_line};
use crate::subsystems::camera::dynamic::{follow_flat_with_collision, set_profile};
use bt_core::math::scalar::remap_clamped;
use bt_core::math::vec3::{self, Vec3};

/// The time over which the pulled-back distance eases in (seconds), and the distance it eases to.
const EASE_START: f32 = 0.2;
const EASE_END: f32 = 0.5;
const PULL_BACK: f32 = 300.0;

/// T3. Component 6 (0x10 bytes).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct DiveCamera {
    /// +0x00: the direction (normalised by [`set_direction`]).
    pub direction: Vec3,
    /// +0x0C: the time since the enter.
    pub time: f32,
}

/// F13. Clears the component; the long profile (4200, 8400, -8400).
#[doc(alias = "ncbadive_entrypoint_1")]
pub fn enter<W: ModeWorld>(world: &mut W, camera: CameraRef) {
    let dive = &mut dynamic_mut(world, camera).dive;
    vec3::clear(&mut dive.direction);
    dive.time = 0.0;
    set_profile(world, camera, 4200.0, 8400.0, -8400.0);
}

/// F14. The default profile (2000, 4000, -4000).
#[doc(alias = "ncbadive_entrypoint_2")]
pub fn exit<W: ModeWorld>(world: &mut W, camera: CameraRef) {
    set_profile(world, camera, 2000.0, 4000.0, -4000.0);
}

/// F15. The distance eased from the current one to 300 over the time 0.2 to 0.5; the time advances by the
/// frame's delta; the flat follow to the focus minus the direction times that distance; when moved, the
/// free-line search (kind 0); look from the focus.
#[doc(alias = "ncbadive_entrypoint_3")]
#[doc(alias = "func_80800080_ncbadive")]
pub fn update<W: ModeWorld>(world: &mut W, camera: CameraRef) {
    let position = dynamic_mut(world, camera).position();
    let focus = dynamic_mut(world, camera).target.focus();
    let mut to_player = Vec3::ZERO;
    vec3::subtract(&mut to_player, &position, &focus);
    let distance = vec3::length(&to_player);
    let blend = remap_clamped(
        dynamic_mut(world, camera).dive.time,
        EASE_START,
        EASE_END,
        distance,
        PULL_BACK,
    );
    let delta = world.frame_time().delta();
    let dive = &mut dynamic_mut(world, camera).dive;
    dive.time += delta;
    let mut look_at = Vec3::ZERO;
    vec3::scale_into(&mut look_at, &dive.direction, blend);
    let mut target = Vec3::ZERO;
    vec3::subtract(&mut target, &focus, &look_at);
    if follow_flat_with_collision(world, camera, &target) {
        search_free_line(world, camera, SweepKind(0));
    }
    let focus = dynamic_mut(world, camera).target.focus();
    look_from(world, camera, &focus);
}

/// F16. Stores `direction` normalised \[D: K&R, the vector passes through in the second register; Q-4dL1-42\].
#[doc(alias = "ncbadive_entrypoint_4")]
pub fn set_direction<W: ModeWorld>(world: &mut W, camera: CameraRef, direction: &Vec3) {
    vec3::normalize_into(&mut dynamic_mut(world, camera).dive.direction, direction);
}
