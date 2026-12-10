//! `subsystems::camera::modes::dolly` (TU `nc/ba/dolly.c`), row 13 of the mode table: a camera on a horizontal
//! track from a dolly volume (node kind 3). Component 7 is [`DollyCamera`]. Unit `l1/modes_placed` of wave 4d
//! (`l1/modes_placed.md`, C1, C2).
//!
//! Provenance: `ncbadolly_entrypoint_0` (the component's size) is dropped (D-20); `ncbadolly_entrypoint_2` is
//! the empty hook ([`empty_hook`](super::empty_hook)). The start is reached through 4b-3's
//! `CameraWorld::start_dolly`, which the world forwards here. \[D\]: the C's `DollyCameraData` is the
//! component record, a pointer in the camera's word; here the component is a field.

use super::{ModeWorld, dynamic_mut, look_from};
use super::{PlacedModeWorld, node_field};
use crate::subsystems::camera::CameraRef;
use crate::subsystems::camera::collision::resolve_frame;
use crate::subsystems::camera::components::{TargetMode, set_target_mode};
use crate::subsystems::camera::dynamic::{follow, set_spring};
use bt_core::math::vec3::{self, Vec3};

/// The distance of the node's target the camera's extra point is stored with.
const EXTRA_VALUE: f32 = 150.0;

/// T4. Component 7 (0x2C bytes) \[`dolly.c:DollyCameraData`\].
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct DollyCamera {
    /// +0x00: the track's point (the node's position; its height is the camera's).
    pub track: Vec3,
    /// +0x0C: the node's target.
    pub target: Vec3,
    /// +0x18, +0x1C: the distance's upper and lower bound.
    pub far: f32,
    pub near: f32,
    /// +0x20: the node's flag 1: resolve the frame's collisions \[O1: the 0/1 of a test, only tested\].
    pub resolve: u8,
    /// +0x21: set by the enter, cleared by the start; the update waits for it.
    pub idle: u8,
    /// +0x24, +0x28: the node's alternate spring (stored, never read).
    pub alternate_spring: [f32; 2],
}

impl DollyCamera {
    /// The flat distance the camera keeps from the focus: `distance` raised to `near`, lowered to `far`, then
    /// to the track's own flat distance `track_distance`.
    pub fn keep_distance(&self, distance: f32, track_distance: f32) -> f32 {
        let mut distance = distance;
        if distance < self.near {
            distance = self.near;
        }
        if self.far < distance {
            distance = self.far;
        }
        if track_distance < distance {
            distance = track_distance;
        }
        distance
    }
}

/// F30. Idle; target mode 1.
#[doc(alias = "ncbadolly_entrypoint_1")]
pub fn enter<W: ModeWorld>(world: &mut W, camera: CameraRef) {
    dynamic_mut(world, camera).dolly.idle = 1;
    set_target_mode(world, camera, TargetMode(1));
}

/// F31. Unless idle: the flat distance from the focus clamped to near, then far, then to the track's flat
/// distance; the point at that distance towards the track, at the track's height; the spring's follow; with
/// `resolve` the frame's resolve; look from the focus.
#[doc(alias = "ncbadolly_entrypoint_3")]
pub fn update<W: ModeWorld>(world: &mut W, camera: CameraRef) {
    if dynamic_mut(world, camera).dolly.idle != 0 {
        return;
    }
    let dynamic = dynamic_mut(world, camera);
    let (focus, position, dolly) = (dynamic.target.focus(), dynamic.position(), dynamic.dolly);
    let mut offset = Vec3::ZERO;
    vec3::subtract(&mut offset, &position, &focus);
    offset.y = 0.0;
    let distance = vec3::length_xz(&offset);
    let mut to_track = Vec3::ZERO;
    vec3::subtract(&mut to_track, &dolly.track, &focus);
    to_track.y = 0.0;
    let distance = dolly.keep_distance(distance, vec3::length_xz(&to_track));
    vec3::set_length_into(&mut offset, &to_track, distance);
    vec3::add_assign(&mut offset, &focus);
    offset.y = dolly.track.y;
    follow(world, camera, &offset);
    if dolly.resolve != 0 {
        resolve_frame(world, camera);
    }
    let focus = dynamic_mut(world, camera).target.focus();
    look_from(world, camera, &focus);
}

/// F32. From the volume's node: flag 1, target, position, spring (set), alternate spring, near, far; not idle;
/// the target's extra point (the node's target, 150) \[4b-3's `start_dolly`\].
///
/// # Panics
///
/// "dolly start: node without `field`" for a node that has no such field (the original reads an
/// uninitialised local; DEVIATIONS row V12, glitch candidate).
#[doc(alias = "ncbadolly_entrypoint_4")]
pub fn start<W: ModeWorld + PlacedModeWorld>(world: &mut W, camera: CameraRef, node: i32) {
    world.select_node(node);
    let resolve = node_field(world.node_flag(1), "dolly", "flag 1");
    dynamic_mut(world, camera).dolly.resolve = resolve as u8;
    let target = node_field(world.node_target(), "dolly", "target");
    dynamic_mut(world, camera).dolly.target = target;
    let track = node_field(world.node_position(), "dolly", "position");
    dynamic_mut(world, camera).dolly.track = track;
    let (stiffness, damping) = node_field(world.node_spring(), "dolly", "spring");
    set_spring(world, camera, stiffness, damping);
    let (first, second) = node_field(world.node_alternate_spring(), "dolly", "alternate spring");
    dynamic_mut(world, camera).dolly.alternate_spring = [first, second];
    let near = node_field(world.node_near(), "dolly", "near distance");
    dynamic_mut(world, camera).dolly.near = near;
    let far = node_field(world.node_far(), "dolly", "far distance");
    let dolly = &mut dynamic_mut(world, camera).dolly;
    dolly.far = far;
    dolly.idle = 0;
    let target = dolly.target;
    dynamic_mut(world, camera)
        .target
        .set_extra(&target, EXTRA_VALUE);
}

#[cfg(test)]
mod tests {
    use super::DollyCamera;

    fn dolly(near: f32, far: f32) -> DollyCamera {
        DollyCamera {
            near,
            far,
            ..DollyCamera::default()
        }
    }

    #[test]
    fn the_distance_stays_within_near_and_far() {
        assert_eq!(dolly(100.0, 500.0).keep_distance(50.0, 1000.0), 100.0);
        assert_eq!(dolly(100.0, 500.0).keep_distance(100.0, 1000.0), 100.0);
        assert_eq!(dolly(100.0, 500.0).keep_distance(300.0, 1000.0), 300.0);
        assert_eq!(dolly(100.0, 500.0).keep_distance(500.0, 1000.0), 500.0);
        assert_eq!(dolly(100.0, 500.0).keep_distance(700.0, 1000.0), 500.0);
        assert_eq!(
            dolly(100.0, 500.0).keep_distance(500.0f32.next_up(), 1000.0),
            500.0
        );
        assert_eq!(
            dolly(100.0, 500.0).keep_distance(100.0f32.next_down(), 1000.0),
            100.0
        );
    }

    #[test]
    fn the_track_limits_the_distance_last() {
        assert_eq!(dolly(100.0, 500.0).keep_distance(300.0, 200.0), 200.0);
        assert_eq!(dolly(100.0, 500.0).keep_distance(300.0, 300.0), 300.0);
        // Below near the track still wins (the order is near, far, track).
        assert_eq!(dolly(100.0, 500.0).keep_distance(50.0, 20.0), 20.0);
        // A near above far leaves far in the end.
        assert_eq!(dolly(600.0, 500.0).keep_distance(10.0, 1000.0), 500.0);
    }
}
