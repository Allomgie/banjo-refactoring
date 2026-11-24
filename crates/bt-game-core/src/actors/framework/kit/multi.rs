//! `su/baddie/multi.c` (one request for every player of the party): wave 4a,
//! group 3 (`navigation.md`, functions F41 to F47, step "rest navigation").
//!
//! The seven entry points loop over the roster of eight player slots
//! ([`PlayerSlot::COUNT`]) and make up-calls into the player's subsystem
//! ([`PlayerWorld`]), the cube search ([`SpatialWorld`]) and the camera
//! ([`CameraWorld`]); none of them owns state. Each skips the slots that hold
//! no player (`PlayerWorld::is_present`, the original's `func_800F6438`).
//!
//! **Equivalence decisions.**
//!
//! - The original's `int` slot counter becomes [`PlayerSlot`] values `0..8`;
//!   the up-calls take them as the original's integers.
//! - [`place_players_at_props`] counts the prop id up for every slot, present
//!   or not, with a wrapping `i32` increment, as the original's `s32` does.
//!   A missing prop (the search finds none) makes the original read through
//!   NULL; the port panics (a glitch candidate, G, `DEVIATIONS.md`).
//! - [`owner_of`] returns the slot as it comes (the original's `u32`; O5):
//!   an egg's owner, the actor index of a player's marker, or the main
//!   player. The original's chain of masks in front of the shift is a
//!   matching artefact and has no counterpart.
//! - [`keep_players_within`] takes the square root of the radius, which the
//!   console's `sqrt.s` stops on for a negative operand: the port stops there
//!   likewise (a float trap, [`float_trap`]).

use crate::actors::framework::markers::MarkerId;
use crate::actors::framework::world::{ActorWorld, CameraWorld, PlayerWorld, SpatialWorld};
use crate::actors::player::ControlLock;
use crate::actors::player::PlayerSlot;
use crate::actors::player::abilities::AbilitiesWorld;
use crate::actors::player::party::PartyWorld;
use crate::actors::player::state_machine::StateMachineWorld;
use bt_core::math::angle::yaw_between_points;
use bt_core::math::float::float_trap;
use bt_core::math::vec3::{Vec3, add_assign, set_xz_direction, short_to_float};

/// The mode [`PlayerWorld::set_control_lock`] gets to take a player's control
/// away (the original passes the literal 2).
pub const CONTROL_LOCKED: ControlLock = ControlLock::LISTENING;

/// The mode [`PlayerWorld::set_control_lock`] gets to give a player's control
/// back (the original passes the literal 0).
pub const CONTROL_FREE: ControlLock = ControlLock::NONE;

/// The slots of the roster, in the original's loop order.
fn slots() -> impl Iterator<Item = PlayerSlot> {
    (0..PlayerSlot::COUNT).map(PlayerSlot)
}

/// Locks the control of every player in play; for a `state` other than 0 it
/// also forces that state on them.
#[doc(alias = "subaddiemulti_entrypoint_0")]
pub fn lock_players<W: PlayerWorld + StateMachineWorld>(world: &mut W, state: i32) {
    for slot in slots() {
        if world.is_present(slot) {
            world.set_control_lock(slot, CONTROL_LOCKED);
            if state != 0 {
                world.force_state(slot, state);
            }
        }
    }
}

/// As [`lock_players`], passing `argument` on to the lock
/// ([`PlayerWorld::set_control_lock_at`]); `None` is the NULL pointer.
#[doc(alias = "subaddiemulti_entrypoint_1")]
pub fn lock_players_with<W: PlayerWorld + StateMachineWorld>(
    world: &mut W,
    state: i32,
    target: Option<&Vec3>,
) {
    for slot in slots() {
        if world.is_present(slot) {
            world.set_control_lock_at(slot, CONTROL_LOCKED, target);
            if state != 0 {
                world.force_state(slot, state);
            }
        }
    }
}

/// Gives the control back to every player in play.
#[doc(alias = "subaddiemulti_entrypoint_2")]
pub fn release_players<W: PlayerWorld>(world: &mut W) {
    for slot in slots() {
        if world.is_present(slot) {
            world.set_control_lock(slot, CONTROL_FREE);
        }
    }
}

/// Puts each player in play at one of the node props with consecutive ids
/// from `first_id` (the id counts up for every slot, also the empty ones),
/// facing the yaw the prop holds, and snaps the player's camera behind.
///
/// # Panics
///
/// If no prop has the id of a player in play (the original reads through
/// NULL; glitch candidate).
#[doc(alias = "subaddiemulti_entrypoint_3")]
pub fn place_players_at_props<W>(world: &mut W, first_id: i32)
where
    W: ActorWorld + PlayerWorld + SpatialWorld + CameraWorld,
{
    let mut rotation = Vec3::ZERO;
    let mut id = first_id;
    for slot in slots() {
        if world.is_present(slot) {
            let prop = world.first_prop_with_id(id, None).expect(
                "multi: a player's start prop is missing (the original reads through NULL)",
            );
            let node = world.framework().props.node(prop);
            let mut position = Vec3::ZERO;
            short_to_float(&mut position, &node.position);
            rotation.y = node.parameter.high() as f32;
            world.place(slot, &position);
            world.set_rotation(slot, &rotation);
            world.snap_player_camera(slot);
        }
        id = id.wrapping_add(1);
    }
}

/// Gives every player in play the fixed camera `place` (the camera of the
/// player's slot, [`CameraWorld::fix_camera`]).
#[doc(alias = "subaddiemulti_entrypoint_4")]
pub fn fix_cameras<W: PlayerWorld + CameraWorld>(world: &mut W, place: i32) {
    for slot in slots() {
        if world.is_present(slot) {
            let camera = world.camera_of(slot);
            world.fix_camera(camera, place);
        }
    }
}

/// The player an egg or projectile belongs to: the owner the egg code keeps
/// while eggs have owners; else, for a marker of kind 0 (a player's marker),
/// the slot in its actor index; else the main player.
#[doc(alias = "subaddiemulti_entrypoint_5")]
pub fn owner_of<W: ActorWorld + PlayerWorld + AbilitiesWorld + PartyWorld>(
    world: &mut W,
    marker: MarkerId,
) -> PlayerSlot {
    if world.is_egg(marker) {
        return world.egg_owner(marker);
    }
    let held = world.markers().get(marker);
    if held.packed.kind() == 0 {
        return PlayerSlot(held.actor_index().0 as i32);
    }
    world.main_player()
}

/// Pushes every player in play that is farther from `centre` than the radius
/// (given squared) in the ground plane onto the circle of that radius, at the
/// player's own height.
///
/// # Panics
///
/// With the console's float trap for a negative `radius_squared` when a
/// player lies outside (`sqrtf` of a negative number), and as
/// [`yaw_between_points`].
#[doc(alias = "subaddiemulti_entrypoint_6")]
pub fn keep_players_within<W: PlayerWorld>(world: &mut W, centre: &Vec3, radius_squared: f32) {
    for slot in slots() {
        if world.is_present(slot) {
            let mut position = world.player_position_of(slot);
            if radius_squared < bt_core::math::vec3::distance_squared_xz(centre, &position) {
                let height = position.y;
                let angle = yaw_between_points(centre, &position);
                if radius_squared < 0.0 {
                    float_trap(format_args!(
                        "sqrt of the negative radius {radius_squared:e}"
                    ));
                }
                set_xz_direction(&mut position, angle, radius_squared.sqrt());
                add_assign(&mut position, centre);
                position.y = height;
                world.move_to(slot, &position);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_modes_are_the_literals_of_the_original() {
        assert_eq!((CONTROL_LOCKED.0, CONTROL_FREE.0), (2, 0));
    }

    #[test]
    fn the_roster_is_eight_slots_in_order() {
        let all: Vec<i32> = slots().map(|slot| slot.0).collect();
        assert_eq!(all, [0, 1, 2, 3, 4, 5, 6, 7]);
    }
}
