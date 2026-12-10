//! `subsystems::camera::modes::fixed_position` (TU `nc/ba/fixpos.c`), row 6 of the mode table: the camera of a
//! fixed-position volume (node kind 1), which sits at the node's position and looks at the player. Component
//! 8 is [`FixedPositionCamera`]. Unit `l1/modes_placed` of wave 4d (`l1/modes_placed.md`, C3, C4).
//!
//! Provenance: `ncbafixpos_entrypoint_0` (the size) is dropped (D-20); `ncbafixpos_entrypoint_2` is the empty
//! hook. The start is reached through 4b-3's `CameraWorld::start_fixed_position`.

use super::{ModeWorld, dynamic_mut, look_from};
use super::{PlacedModeWorld, node_field};
use crate::subsystems::camera::CameraRef;
use crate::subsystems::camera::collision::resolve_frame;
use crate::subsystems::camera::components::{TargetMode, set_target_mode};
use crate::subsystems::camera::dynamic::{follow, set_spring};
use bt_core::math::vec3::Vec3;

/// The value the target's extra point is stored with.
const EXTRA_VALUE: f32 = 100.0;

/// T5. Component 8 (0x1C bytes) \[`fixpos.c:FixedCameraPosition`\].
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FixedPositionCamera {
    /// +0x00: the node's position.
    pub position: Vec3,
    /// +0x0C: the node's target.
    pub target: Vec3,
    /// +0x18: node flag 2 (the height is the node's) \[O1: 0/1, tested\].
    pub fixed_height: u8,
    /// +0x19: node flag 1 (resolve the frame) \[O1\].
    pub resolve: u8,
    /// +0x1A: set by the enter, cleared by the start.
    pub idle: u8,
}

/// F33. Idle; target mode 1.
#[doc(alias = "ncbafixpos_entrypoint_1")]
pub fn enter<W: ModeWorld>(world: &mut W, camera: CameraRef) {
    dynamic_mut(world, camera).fixed_position.idle = 1;
    set_target_mode(world, camera, TargetMode(1));
}

/// F34. The player's floor height read once unused (a 4c call, kept), then the water surface's height when the
/// water byte is set, else the floor's; plus the distance component's height.
#[doc(alias = "func_8080003C_ncbafixpos")]
pub fn player_height<W: ModeWorld + PlacedModeWorld>(world: &mut W, camera: CameraRef) -> f32 {
    let player = dynamic_mut(world, camera).player();
    world.player_floor_height(player);
    let height = if world.player_in_water(player) {
        world.player_surface_height(player)
    } else {
        world.player_floor_height(player)
    };
    dynamic_mut(world, camera).distance.height() + height
}

/// F35. Unless idle: the node's x and z, its height or F34's; the spring's follow; with `resolve` the frame's
/// resolve; look from the focus.
#[doc(alias = "ncbafixpos_entrypoint_3")]
pub fn update<W: ModeWorld + PlacedModeWorld>(world: &mut W, camera: CameraRef) {
    let fixed = dynamic_mut(world, camera).fixed_position;
    if fixed.idle != 0 {
        return;
    }
    let mut point = dynamic_mut(world, camera).position();
    point.x = fixed.position.x;
    point.z = fixed.position.z;
    point.y = if fixed.fixed_height != 0 {
        fixed.position.y
    } else {
        player_height(world, camera)
    };
    follow(world, camera, &point);
    if fixed.resolve != 0 {
        resolve_frame(world, camera);
    }
    let focus = dynamic_mut(world, camera).target.focus();
    look_from(world, camera, &focus);
}

/// F36. From the volume's node: flags 2 and 1, target, position, spring (set), the alternate spring read and
/// dropped; not idle; the target's extra point (the node's target, 100) \[4b-3's `start_fixed_position`\].
///
/// # Panics
///
/// "fixed position start: node without `field`" as [`dolly::start`](super::dolly::start) (row V12).
#[doc(alias = "ncbafixpos_entrypoint_4")]
pub fn start<W: ModeWorld + PlacedModeWorld>(world: &mut W, camera: CameraRef, node: i32) {
    world.select_node(node);
    let fixed_height = node_field(world.node_flag(2), "fixed position", "flag 2");
    dynamic_mut(world, camera).fixed_position.fixed_height = fixed_height as u8;
    let resolve = node_field(world.node_flag(1), "fixed position", "flag 1");
    dynamic_mut(world, camera).fixed_position.resolve = resolve as u8;
    let target = node_field(world.node_target(), "fixed position", "target");
    dynamic_mut(world, camera).fixed_position.target = target;
    let position = node_field(world.node_position(), "fixed position", "position");
    dynamic_mut(world, camera).fixed_position.position = position;
    let (stiffness, damping) = node_field(world.node_spring(), "fixed position", "spring");
    set_spring(world, camera, stiffness, damping);
    node_field(
        world.node_alternate_spring(),
        "fixed position",
        "alternate spring",
    );
    let fixed = &mut dynamic_mut(world, camera).fixed_position;
    fixed.idle = 0;
    let target = fixed.target;
    dynamic_mut(world, camera)
        .target
        .set_extra(&target, EXTRA_VALUE);
}
