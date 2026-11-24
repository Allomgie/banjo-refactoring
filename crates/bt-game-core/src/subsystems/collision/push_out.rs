//! The push-outs of the player out of solid actor volumes: a turned box, a
//! box, a cylinder and a sphere (`core2/1E78BF0.c`, wave 4b's rest of
//! `g2/collision_volumes.md`: F11 to F15).
//!
//! | Original | Rust |
//! |---|---|
//! | `func_8009F440` | [`push_player_out_of_turned_box`] (F11) |
//! | `func_8009F678` | [`push_player_out_of_box`] (F12) |
//! | `func_8009F860` | [`push_player_out_of_cylinder`] (F14) |
//! | `func_8009FA20` | [`push_player_out_of_sphere`] (F15) |
//!
//! Each reads the player's extent and next position through
//! [`PlayerWorld`] (4c ports the callees), decides whether the player overlaps
//! the volume and, if so, moves the player's next move to a point `speed`
//! times the frame time further out ([`PlayerWorld::move_to`]); the answer is
//! whether the player was pushed. The box tests share `box_push` (F13).
//!
//! Equivalence decisions:
//!
//! - The player's position the push works on is [`PartyWorld::next_position_of`]
//!   (the position plus the pending displacement), and the push moves the
//!   *next* position (the original's `func_800F4648`).
//! - The turned box's test runs in the box's own frame: the matrix stack is
//!   reset and set to the inverse of the box's placement, the player's box and
//!   position are taken through it, and the result is taken back through the
//!   placement (the stack is reset and set twice, as the original does; it is
//!   left holding the placement).
//! - A player standing exactly in the middle of a cylinder or a sphere (distance
//!   0) is pushed in a random direction: the cylinder draws two numbers of the
//!   primary stream (x, then z), the sphere three (x, y, z).
//! - \[A\] Touching is a miss for the box (`0 <= gap` and `gap <= 0` return),
//!   equality pushes for the round volumes (`reach² < d²` returns).

use crate::actors::framework::world::{EngineWorld, PlayerWorld};
use crate::actors::player::PlayerSlot;
use crate::actors::player::lifecycle::LifecycleWorld;
use crate::actors::player::party::PartyWorld;
use bt_core::math::scalar::{clamp_symmetric, is_magnitude_greater, min_f32};
use bt_core::math::vec3::{Vec3, add_assign, set, set_length};

/// F13 \[preferred\]. The push of a player's box out of a box: the overlap per
/// axis and the push along the shallower one, `None` when they do not overlap
/// (the boxes are in one frame, the player's relative to the box's).
///
/// The player's box has to be above the box's lower face and below its upper
/// one, and to overlap the box's extent on both horizontal axes; the
/// overlap on each axis is the smaller push-out (the signed gap to the
/// nearer face), and the push is that overlap on the shallower axis clamped
/// to `step`.
fn box_push(
    player_min: &Vec3,
    player_max: &Vec3,
    min: &Vec3,
    max: &Vec3,
    step: f32,
) -> Option<Vec3> {
    if player_max.y <= min.y || max.y <= player_min.y {
        return None;
    }
    let gap_max = max.x - player_min.x;
    let gap_min = min.x - player_max.x;
    if 0.0 <= gap_min || gap_max <= 0.0 {
        return None;
    }
    let overlap_x = if gap_max < -gap_min { gap_max } else { gap_min };
    let gap_max = max.z - player_min.z;
    let gap_min = min.z - player_max.z;
    if 0.0 <= gap_min || gap_max <= 0.0 {
        return None;
    }
    let overlap_z = if gap_max < -gap_min { gap_max } else { gap_min };
    let mut push = Vec3::ZERO;
    if is_magnitude_greater(overlap_x, overlap_z) {
        set(&mut push, 0.0, 0.0, clamp_symmetric(overlap_z, step));
    } else {
        set(&mut push, clamp_symmetric(overlap_x, step), 0.0, 0.0);
    }
    Some(push)
}

/// F11 \[fixed\]. The player out of a box turned by `rotation` about
/// `position`, by at most the frame's share of `speed` along the shallower
/// axis; whether the player was pushed.
///
/// # Panics
///
/// As the matrix stack (a rotation beyond the sine's range).
#[doc(alias = "func_8009F440")]
pub fn push_player_out_of_turned_box<W>(
    world: &mut W,
    player: PlayerSlot,
    position: &Vec3,
    rotation: &Vec3,
    min: &Vec3,
    max: &Vec3,
    speed: f32,
) -> bool
where
    W: PlayerWorld + PartyWorld + LifecycleWorld + EngineWorld,
{
    let (mut player_min, mut player_max) = world.extent_box(player);
    let player_position = world.next_position_of(player);
    let stack = world.matrix_stack_mut();
    stack.reset_to_identity();
    stack.apply_inverse_transform(Some(position), Some(rotation), 1.0, None);
    let mut local = Vec3::ZERO;
    stack.transform_point(&mut local, &player_position);
    add_assign(&mut player_min, &local);
    add_assign(&mut player_max, &local);
    let step = world.frame_time().delta() * speed;
    let Some(push) = box_push(&player_min, &player_max, min, max, step) else {
        return false;
    };
    add_assign(&mut local, &push);
    let stack = world.matrix_stack_mut();
    stack.reset_to_identity();
    stack.apply_transform(Some(position), Some(rotation), 1.0, None);
    let mut pushed = Vec3::ZERO;
    stack.transform_point(&mut pushed, &local);
    world.move_to(player, &pushed);
    true
}

/// F12 \[fixed\]. As [`push_player_out_of_turned_box`] for a box in world axes.
#[doc(alias = "func_8009F678")]
pub fn push_player_out_of_box<W>(
    world: &mut W,
    player: PlayerSlot,
    min: &Vec3,
    max: &Vec3,
    speed: f32,
) -> bool
where
    W: PlayerWorld + PartyWorld + LifecycleWorld + EngineWorld,
{
    let (mut player_min, mut player_max) = world.extent_box(player);
    let mut player_position = world.next_position_of(player);
    add_assign(&mut player_min, &player_position);
    add_assign(&mut player_max, &player_position);
    let step = world.frame_time().delta() * speed;
    let Some(push) = box_push(&player_min, &player_max, min, max, step) else {
        return false;
    };
    add_assign(&mut player_position, &push);
    world.move_to(player, &player_position);
    true
}

/// F14 \[fixed\]. The player's cylinder out of the cylinder (`centre` the
/// cylinder's reference point, `top` and `bottom` its extent above it, `radius`
/// its radius): the player is pushed horizontally away from the axis by at
/// most the frame's share of `speed`, and no further than the overlap. A
/// player on the axis draws a random direction (two numbers).
///
/// Whether the player was pushed; no push when the player's vertical extent
/// lies beyond the cylinder's, or the distance is more than the radii's sum.
#[doc(alias = "func_8009F860")]
pub fn push_player_out_of_cylinder<W>(
    world: &mut W,
    player: PlayerSlot,
    centre: &Vec3,
    top: f32,
    bottom: f32,
    radius: f32,
    speed: f32,
) -> bool
where
    W: PlayerWorld + PartyWorld + LifecycleWorld + EngineWorld,
{
    let extent = world.extent(player);
    let mut player_position = world.next_position_of(player);
    let half_height = extent.height * 0.5;
    if (player_position.y + extent.centre_y) + half_height < centre.y + bottom {
        return false;
    }
    if centre.y + top < (player_position.y + extent.centre_y) - half_height {
        return false;
    }
    let mut offset = Vec3::new(
        player_position.x - centre.x,
        0.0,
        player_position.z - centre.z,
    );
    let mut distance = offset.x * offset.x + offset.y * offset.y + offset.z * offset.z;
    let reach = radius + extent.radius;
    if reach * reach < distance {
        return false;
    }
    distance = distance.sqrt();
    let push = min_f32(world.frame_time().delta() * speed, reach - distance);
    if distance == 0.0 {
        let x = world.rng_mut().next_unit();
        let z = world.rng_mut().next_unit();
        set(&mut offset, x, 0.0, z);
    }
    set_length(&mut offset, push);
    add_assign(&mut player_position, &offset);
    world.move_to(player, &player_position);
    true
}

/// F15 \[fixed\]. The player's sphere out of the sphere (`centre` raised by
/// `lift`, `radius`): the player is pushed away from the sphere's centre by at
/// most the frame's share of `speed`, and no further than the overlap. A
/// player at the centre draws a random direction (three numbers).
///
/// Whether the player was pushed.
#[doc(alias = "func_8009FA20")]
pub fn push_player_out_of_sphere<W>(
    world: &mut W,
    player: PlayerSlot,
    centre: &Vec3,
    lift: f32,
    radius: f32,
    speed: f32,
) -> bool
where
    W: PlayerWorld + PartyWorld + LifecycleWorld + EngineWorld,
{
    let sphere = Vec3::new(centre.x, centre.y + lift, centre.z);
    let (player_radius, player_lift) = world.sphere_extent(player);
    let mut player_position = world.next_position_of(player);
    let mut offset = Vec3::new(
        player_position.x - sphere.x,
        player_position.y + player_lift - sphere.y,
        player_position.z - sphere.z,
    );
    let mut distance = offset.x * offset.x + offset.y * offset.y + offset.z * offset.z;
    let reach = radius + player_radius;
    if reach * reach < distance {
        return false;
    }
    distance = distance.sqrt();
    let push = min_f32(world.frame_time().delta() * speed, reach - distance);
    if distance == 0.0 {
        let x = world.rng_mut().next_unit();
        let y = world.rng_mut().next_unit();
        let z = world.rng_mut().next_unit();
        set(&mut offset, x, y, z);
    }
    set_length(&mut offset, push);
    add_assign(&mut player_position, &offset);
    world.move_to(player, &player_position);
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    fn corners(x: f32, y: f32, z: f32) -> (Vec3, Vec3) {
        (Vec3::new(-x, -y, -z), Vec3::new(x, y, z))
    }

    #[test]
    fn a_box_overlap_is_pushed_along_the_shallower_axis_by_at_most_the_step() {
        let (player_min, player_max) = corners(1.0, 2.0, 1.0);
        // The box's x face is 1.5 deep into the player, its z face 1.25.
        let (min, max) = (Vec3::new(-0.5, -1.0, -10.0), Vec3::new(10.0, 1.0, 0.25));
        let push = box_push(&player_min, &player_max, &min, &max, 10.0).expect("overlap");
        assert_eq!(push, Vec3::new(0.0, 0.0, 1.25));
        // The step clamps the push, in either direction.
        let push = box_push(&player_min, &player_max, &min, &max, 0.25).expect("overlap");
        assert_eq!(push, Vec3::new(0.0, 0.0, 0.25));
        // The x face the shallower: the player is pushed towards -x (the box's
        // near face is behind the player's side).
        let (min, max) = (Vec3::new(-0.5, -1.0, -10.0), Vec3::new(10.0, 1.0, 5.0));
        let push = box_push(&player_min, &player_max, &min, &max, 10.0).expect("overlap");
        assert_eq!(push, Vec3::new(-1.5, 0.0, 0.0));
        let push = box_push(&player_min, &player_max, &min, &max, 0.5).expect("overlap");
        assert_eq!(push, Vec3::new(-0.5, 0.0, 0.0));
    }

    #[test]
    fn touching_a_box_is_a_miss_on_every_axis() {
        let (player_min, player_max) = corners(1.0, 2.0, 1.0);
        let inside = (Vec3::new(-5.0, -5.0, -5.0), Vec3::new(5.0, 5.0, 5.0));
        assert!(box_push(&player_min, &player_max, &inside.0, &inside.1, 1.0).is_some());
        // The player's top at the box's bottom face, its bottom at the box's top face.
        let (min, max) = (Vec3::new(-5.0, 2.0, -5.0), Vec3::new(5.0, 9.0, 5.0));
        assert!(box_push(&player_min, &player_max, &min, &max, 1.0).is_none());
        let (min, max) = (Vec3::new(-5.0, -9.0, -5.0), Vec3::new(5.0, -2.0, 5.0));
        assert!(box_push(&player_min, &player_max, &min, &max, 1.0).is_none());
        // On x and z: the box's face at the player's face.
        let (min, max) = (Vec3::new(1.0, -5.0, -5.0), Vec3::new(5.0, 5.0, 5.0));
        assert!(box_push(&player_min, &player_max, &min, &max, 1.0).is_none());
        let (min, max) = (Vec3::new(-5.0, -5.0, -5.0), Vec3::new(5.0, 5.0, -1.0));
        assert!(box_push(&player_min, &player_max, &min, &max, 1.0).is_none());
        let (min, max) = (Vec3::new(-5.0, -5.0, 1.0), Vec3::new(5.0, 5.0, 5.0));
        assert!(box_push(&player_min, &player_max, &min, &max, 1.0).is_none());
        let (min, max) = (Vec3::new(-5.0, -5.0, -5.0), Vec3::new(-1.0, 5.0, 5.0));
        assert!(box_push(&player_min, &player_max, &min, &max, 1.0).is_none());
    }
}
