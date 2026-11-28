//! The hit spline.
//!
//! Declared by wave 4c's step K0-D; the plan `4c/g4/collision_contact.md` fills it in step by step.
//! Step K0-b (core, level 0) ported the two entry points that do nothing (`bahitspline_entrypoint_1`,
//! `_2`); the push out (`bahitspline_entrypoint_0`) is wave 4c's step K1a.

use crate::actors::player::{PlayerSlot, PlayersState};
use crate::subsystems::collision::CollisionWorld;
use bt_core::math::vec3::{self, Vec3};

/// Leaves the collision mode 10 (the hit spline): sweeps a sphere from the player's centre and, when it
/// touches the geometry, moves the player out along the normal (`bahitspline_entrypoint_0`).
#[doc(alias = "bahitspline_entrypoint_0")]
pub fn push_out_of_spline<W: PlayersState + CollisionWorld>(world: &mut W, player: PlayerSlot) {
    let (lift, radius) = world.player(player).collision.size();
    let skip = world.player(player).collision.skip();
    let mut position = world.player(player).position.get();
    let centre = Vec3::new(position.x, position.y + lift, position.z);
    let mut sweep_to = centre;
    let mut normal = Vec3::ZERO;
    if world
        .sphere_hit(&mut sweep_to, radius, &mut normal, skip)
        .is_none()
    {
        return;
    }
    let mut offset = Vec3::ZERO;
    vec3::scale_into(&mut offset, &normal, radius * 1.01);
    let mut sweep_from = Vec3::ZERO;
    vec3::add(&mut sweep_from, &sweep_to, &offset);
    if world
        .segment_hit_with_margin(&sweep_from, &mut sweep_to, &mut normal, skip, radius)
        .is_some()
    {
        vec3::subtract(&mut offset, &sweep_to, &centre);
        vec3::add_assign(&mut position, &offset);
        let target = &mut world.player_mut(player).position;
        target.set(&position);
        target.shift_history();
    }
}

/// Enters the collision mode 10 (the hit spline): the original does nothing
/// (`bahitspline_entrypoint_1`; kept as the entry point, the mode setter calls it).
#[doc(alias = "bahitspline_entrypoint_1")]
pub fn enter_hit_spline() {}

/// The update of the collision mode 10: the original does nothing (`bahitspline_entrypoint_2`; the
/// mode's work is in its leave function).
#[doc(alias = "bahitspline_entrypoint_2")]
pub fn update_hit_spline() {}
