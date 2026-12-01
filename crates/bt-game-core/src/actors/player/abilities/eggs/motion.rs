//! The eggs' motion: the step, the bounce, the launch clip (`overlays/su/eggmove.c`).
//!
//! Declared by wave 4c's step K0-D; the plan `4c/g6/eggs.md` fills it in. Step K0-F ports the
//! level-0 functions: [`record_hit_marker`] (`sueggmove_entrypoint_0`), [`contact`] (`_3`),
//! [`set_bounces`] (`_5`), [`set_fall`] (`_6`), [`set_velocity`] (`_7`), [`set_moving`] (`_8`),
//! [`clip_launch`] (`_10`) and [`next_position`] (`func_80800000_sueggmove`); the bounce's start
//! (`func_80800108_sueggmove`) is [`EggState::start_bounce`](super::common::EggState).
//!
//! Equivalence decisions:
//! - `_7` is a K&R call: its source is the caller's second argument (`[D]`); the port takes the
//!   velocity as a parameter.
//! - `_10` discards the hit of the cast; the end point moves to the hit, as in the original.
//! - The original's functions that return a point through a hidden pointer return it by value.

use super::common::EggActorBounds;
use crate::actors::framework::array::ActorIndex;
use crate::actors::framework::markers::MarkerId;
use crate::subsystems::collision::{
    CollisionState, CollisionWorld, clear_marker_hit_hook, set_marker_hit_hook,
};
use crate::world::spatial::SurfaceFlags;
use bt_core::math::angle::yaw_and_tilt_of_vector;
use bt_core::math::scalar::max_f32;
use bt_core::math::trig::normalize_degrees;
use bt_core::math::vec3::{Vec3, add, reflect, scale_into, subtract};

/// Remembers the marker `hit` as the partner of the actor of the marker `egg`
/// (`sueggmove_entrypoint_0`).
#[doc(alias = "sueggmove_entrypoint_0")]
pub fn record_hit_marker<W: EggActorBounds>(world: &mut W, hit: Option<MarkerId>, egg: MarkerId) {
    let actor = world.actors().of_marker(world.markers(), egg);
    world.actors_mut().get_mut(actor).partner = hit;
}

/// The marker the egg last hit, as the egg of the marker `egg` remembers it
/// (`sueggmove_entrypoint_1`).
#[must_use]
#[doc(alias = "sueggmove_entrypoint_1")]
pub fn egg_hit_marker<W: EggActorBounds>(world: &mut W, egg: MarkerId) -> Option<MarkerId> {
    let actor = world.actors().of_marker(world.markers(), egg);
    world.actors().get(actor).partner
}

/// The surface word of the egg's last hit, for the egg of the marker `egg`
/// (`sueggmove_entrypoint_2`).
#[must_use]
#[doc(alias = "sueggmove_entrypoint_2")]
pub fn egg_surface<W: EggActorBounds>(world: &mut W, egg: MarkerId) -> i32 {
    let actor = world.actors().of_marker(world.markers(), egg);
    world.egg_state(actor).surface
}

/// Whether the egg touched something and the bounce timer has not run out
/// (`sueggmove_entrypoint_3`).
#[must_use]
#[doc(alias = "sueggmove_entrypoint_3")]
pub fn contact<W: EggActorBounds>(world: &mut W, actor: ActorIndex) -> bool {
    world.egg_state(actor).contact
}

/// Sets how often the egg has bounced (`sueggmove_entrypoint_5`).
#[doc(alias = "sueggmove_entrypoint_5")]
pub fn set_bounces<W: EggActorBounds>(world: &mut W, actor: ActorIndex, bounces: u8) {
    world.egg_state_mut(actor).bounces = bounces;
}

/// Sets the egg's gravity and its terminal fall speed (`sueggmove_entrypoint_6`).
#[doc(alias = "sueggmove_entrypoint_6")]
pub fn set_fall<W: EggActorBounds>(world: &mut W, actor: ActorIndex, gravity: f32, terminal: f32) {
    world.motion_mut(actor).vertical = gravity;
    world.actors_mut().get_mut(actor).target_yaw = terminal;
}

/// Sets the egg's velocity (`sueggmove_entrypoint_7`).
#[doc(alias = "sueggmove_entrypoint_7")]
pub fn set_velocity<W: EggActorBounds>(world: &mut W, actor: ActorIndex, velocity: &Vec3) {
    world.motion_mut(actor).velocity = *velocity;
}

/// Sets whether the egg moves by itself (`sueggmove_entrypoint_8`).
#[doc(alias = "sueggmove_entrypoint_8")]
pub fn set_moving<W: EggActorBounds>(world: &mut W, actor: ActorIndex, moving: u8) {
    world.egg_state_mut(actor).moving = moving;
}

/// Sets the egg's motion to rest: no gravity, no terminal speed, no anchor, no contact, no
/// bounces and no bounce timer; the egg moves by itself (`sueggmove_entrypoint_4`).
#[doc(alias = "sueggmove_entrypoint_4")]
pub fn init_motion<W: EggActorBounds>(world: &mut W, actor: ActorIndex) {
    world.actors_mut().get_mut(actor).target_yaw = 0.0;
    let motion = world.motion_mut(actor);
    motion.vertical = 0.0;
    motion.anchor = Vec3::ZERO;
    let egg = world.egg_state_mut(actor);
    egg.contact = false;
    egg.bounces = 0;
    egg.moving = 0;
    egg.bounce_timer = 0;
    set_moving(world, actor, 1);
}

/// The surfaces a launch passes through.
const LAUNCH_SKIP: SurfaceFlags = SurfaceFlags(0x0242_00A0);
/// How far from a wall a launch stops.
const LAUNCH_MARGIN: f32 = 15.0;

/// Clips a launch from `from` to `to` against the world: the end stops at the wall, 15 short
/// (`sueggmove_entrypoint_10`).
#[must_use]
#[doc(alias = "sueggmove_entrypoint_10")]
pub fn clip_launch<W: CollisionWorld>(world: &mut W, from: &Vec3, to: Vec3) -> Vec3 {
    let mut end = to;
    let mut normal = Vec3::ZERO;
    let _ = world.segment_hit_with_margin(from, &mut end, &mut normal, LAUNCH_SKIP, LAUNCH_MARGIN);
    end
}

/// Where the egg goes this frame from `position`: gravity pulls the vertical speed down to the
/// terminal fall speed, and the step is the velocity times the frame time
/// (`func_80800000_sueggmove`).
///
/// Changes the egg's vertical velocity; the position is the caller's to set.
#[must_use]
#[doc(alias = "func_80800000_sueggmove")]
pub fn next_position<W: EggActorBounds>(world: &mut W, actor: ActorIndex, position: &Vec3) -> Vec3 {
    let delta = world.frame_time().delta();
    let terminal = world.actors().get(actor).target_yaw;
    let motion = world.motion_mut(actor);
    motion.velocity.y += motion.vertical * delta;
    if motion.velocity.y < terminal * delta {
        motion.velocity.y = terminal * delta;
    }
    let velocity = motion.velocity;
    let mut step = Vec3::ZERO;
    scale_into(&mut step, &velocity, delta);
    let mut next = Vec3::ZERO;
    add(&mut next, position, &step);
    next
}

/// The vertical speed a bounce gives an egg at least.
const BOUNCE_LIFT: f32 = 250.0;

/// Moves the egg one step: it falls by the frame's gravity and is stopped by the first surface on
/// the way. An egg that has not bounced yet comes to rest and lies flat on the surface; one that
/// has bounced is reflected, thrown up by at least `BOUNCE_LIFT` and in contact for the bounce's
/// time. The surface it hit is kept (`func_8080012C_sueggmove`).
///
/// # Panics
/// With "eggs: the actor has no marker" for an actor without a marker.
#[doc(alias = "func_8080012C_sueggmove")]
pub fn step<W: EggActorBounds + CollisionState + CollisionWorld>(world: &mut W, actor: ActorIndex) {
    world.egg_state_mut(actor).contact = false;
    let position = world.actors().get(actor).position;
    let mut next = next_position(world, actor, &position);
    let egg = world
        .actors()
        .get(actor)
        .marker
        .expect("eggs: the actor has no marker");
    set_marker_hit_hook(
        world,
        Some(|world: &mut W, hit, egg| record_hit_marker(world, hit, MarkerId(egg as u8))),
        i32::from(egg.0),
    );
    let mut normal = Vec3::ZERO;
    let hit = world.segment_hit_with_margin(
        &position,
        &mut next,
        &mut normal,
        LAUNCH_SKIP,
        LAUNCH_MARGIN,
    );
    clear_marker_hit_hook(world);
    if let Some(hit) = hit {
        if world.egg_state(actor).bounces == 0 {
            world.motion_mut(actor).velocity = Vec3::ZERO;
            // A normal that stands straight up has no yaw: both angles are then 0.
            let angles = yaw_and_tilt_of_vector(&normal).unwrap_or_default();
            let rotation = &mut world.actors_mut().get_mut(actor).rotation;
            rotation.x = normalize_degrees(angles.tilt - 90.0);
            rotation.y = angles.yaw;
        } else {
            let velocity = &mut world.motion_mut(actor).velocity;
            let incident = *velocity;
            reflect(velocity, &incident, &normal);
            velocity.y = max_f32(velocity.y, BOUNCE_LIFT);
            world.egg_state_mut(actor).start_bounce();
        }
        world.egg_state_mut(actor).surface = hit.triangle.flags.0 as i32;
    }
    world.actors_mut().get_mut(actor).position = next;
}

/// The egg's motion for the frame: the bounce timer runs down, a moving egg takes its step, and
/// the last move is the distance the position changed (`sueggmove_entrypoint_9`).
#[doc(alias = "sueggmove_entrypoint_9")]
pub fn update_motion<W: EggActorBounds + CollisionState + CollisionWorld>(
    world: &mut W,
    actor: ActorIndex,
) {
    let state = world.egg_state_mut(actor);
    state.bounce_timer = state.bounce_timer.saturating_sub(1);
    let before = world.actors().get(actor).position;
    if world.egg_state(actor).moving == 1 {
        step(world, actor);
    }
    let after = world.actors().get(actor).position;
    let mut moved = Vec3::ZERO;
    subtract(&mut moved, &after, &before);
    world.motion_mut(actor).anchor = moved;
}

#[cfg(test)]
mod tests {
    use super::super::common::tests::world_with_one_actor;
    use super::*;

    const EGG: ActorIndex = ActorIndex(0);

    #[test]
    fn the_fall_is_stored_in_the_motion_and_the_header() {
        let mut world = world_with_one_actor();
        set_fall(&mut world, EGG, -2200.0, -100000.0);
        assert_eq!(world.motion.vertical, -2200.0);
        assert_eq!(world.framework.actors.get(EGG).target_yaw, -100000.0);
    }

    #[test]
    fn the_small_setters_store_their_argument() {
        let mut world = world_with_one_actor();
        set_bounces(&mut world, EGG, 1);
        set_moving(&mut world, EGG, 2);
        set_velocity(&mut world, EGG, &Vec3::new(1.0, 2.0, 3.0));
        assert_eq!(world.egg.bounces, 1);
        assert_eq!(world.egg.moving, 2);
        assert_eq!(world.motion.velocity, Vec3::new(1.0, 2.0, 3.0));
        assert!(!contact(&mut world, EGG));
        world.egg.contact = true;
        assert!(contact(&mut world, EGG));
    }

    #[test]
    fn the_hit_marker_is_the_partner_of_the_egg_s_actor() {
        let mut world = world_with_one_actor();
        let egg = world.framework.markers.get_mut(MarkerId(3));
        egg.actor_slot = 0;
        record_hit_marker(&mut world, Some(MarkerId(7)), MarkerId(3));
        assert_eq!(world.framework.actors.get(EGG).partner, Some(MarkerId(7)));
        record_hit_marker(&mut world, None, MarkerId(3));
        assert_eq!(world.framework.actors.get(EGG).partner, None);
    }

    #[test]
    fn gravity_pulls_the_egg_down_to_the_terminal_speed() {
        let mut world = world_with_one_actor();
        world.time = bt_core::time::FrameTime::from_parts(0.5, 0);
        world.motion.vertical = -100.0;
        world.motion.velocity = Vec3::new(10.0, 0.0, -4.0);
        world.framework.actors.get_mut(EGG).target_yaw = -60.0;
        let next = next_position(&mut world, EGG, &Vec3::new(1.0, 1.0, 1.0));
        // The vertical speed is -50 after gravity, above the bound of -30 (terminal speed times
        // the frame time): -30.
        assert_eq!(world.motion.velocity.y, -30.0);
        assert_eq!(next, Vec3::new(6.0, -14.0, -1.0));
    }

    #[test]
    fn the_terminal_speed_does_not_slow_a_rising_egg() {
        let mut world = world_with_one_actor();
        world.time = bt_core::time::FrameTime::from_parts(0.5, 0);
        world.motion.velocity.y = 200.0;
        world.framework.actors.get_mut(EGG).target_yaw = -60.0;
        let _ = next_position(&mut world, EGG, &Vec3::ZERO);
        assert_eq!(world.motion.velocity.y, 200.0);
    }

    #[test]
    fn the_hit_marker_and_the_surface_come_from_the_egg_of_the_marker() {
        let mut world = world_with_one_actor();
        world.framework.markers.get_mut(MarkerId(3)).actor_slot = 0;
        world.framework.actors.get_mut(EGG).partner = Some(MarkerId(9));
        world.egg.surface = 0x1234;
        assert_eq!(egg_hit_marker(&mut world, MarkerId(3)), Some(MarkerId(9)));
        assert_eq!(egg_surface(&mut world, MarkerId(3)), 0x1234);
    }
}
