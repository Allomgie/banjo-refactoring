//! The separation steps: moving an actor out of another actor's cylinder or
//! sphere, and the turn-then-move form (`g2/physics_steps.md` F22 to F28;
//! `core2/1EE4270.c`).
//!
//! # Part `rest_physics_steps_b`
//!
//! | Original | Rust |
//! |---|---|
//! | `func_8010BB5C` | [`push_point_out_of_cylinder`] (F22; the original's unused first argument, an actor, is dropped) |
//! | `func_8010BCC8` | [`push_out_of_actor_cylinder`] (F23) |
//! | `func_8010BDB0` | [`separate_cylinder_step`] (F24) |
//! | `func_8010BF4C` | [`turn_and_move`] (F25) |
//! | `func_8010BFA4` | [`slide_out_of_circle`] (F26) |
//! | `func_8010C100` | [`separate_sphere_step`] (F27) |
//! | `func_8010C2D8` | [`push_out_of_actor_sphere`] (F28) |
//!
//! The scan of the cubes and the spread of fire both separation steps share
//! are `first_pushing_actor` and `spread_fire` in the steps' file
//! ([`steps`](super::steps), the plan's F34 and F35).
//!
//! Equivalence decisions:
//!
//! * The actor and the point to push are one place in the original: the
//!   separation steps pass the actor's own position as the point the cylinder
//!   push moves, while the actor is also an argument. The cylinder push reads
//!   only the mover's height range and collision scale, so the port copies the
//!   position out, pushes the copy and writes it back (the plan's O8).
//! * `func_8010BB5C` draws its two random numbers (the first is also stored in
//!   the distance, which nothing reads afterwards) only for a point on the
//!   cylinder's axis, `x` first and then `z`.
//! * `func_8010BF4C` and `func_8010C3A8` are declared `void` and leave the
//!   result of the move in the return register, which callers use (\[D\]); the
//!   port returns it ([`turn_and_move`]).

use super::steps::{
    Motion, MoveResult, MoveSteps, StepOutcome, StepsEnv, first_pushing_actor, move_actor,
};
use crate::actors::framework::array::ActorIndex;
use crate::actors::framework::markers::MarkerId;
use crate::actors::framework::metrics::sphere_centre;
use crate::actors::framework::rotation::turn_towards_and_animate;
use bt_core::math::angle::{signed_angle_difference, yaw_between_points, yaw_of_xz_vector};
use bt_core::math::scalar::min_f32;
use bt_core::math::trig::{cos_degrees, normalize_degrees};
use bt_core::math::vec3::{
    Vec3, add_assign, add_assign_xz_direction, copy, length, length_squared, set, set_length,
    subtract,
};

/// The most a point is pushed out of a cylinder in a second.
const PUSH_SPEED: f32 = 400.0;

/// F22 \[fixed\]. Pushes a point out of a cylinder: a point whose height is
/// from `margin` above `base.y` up to `height` above it, and whose horizontal
/// distance to `base` is at most `radius`, moves away from the axis by the
/// smaller of the radius less its distance and 400 per second (times the
/// frame's delta time); on the axis the direction is random (two draws, `x`
/// first). Answers whether the point was inside.
#[doc(alias = "func_8010BB5C")]
pub fn push_point_out_of_cylinder<W: StepsEnv>(
    world: &mut W,
    position: &mut Vec3,
    base: &Vec3,
    height: f32,
    margin: f32,
    radius: f32,
) -> bool {
    if position.y < base.y + margin {
        return false;
    }
    if base.y + height < position.y {
        return false;
    }
    let mut offset = Vec3::ZERO;
    set(&mut offset, position.x - base.x, 0.0, position.z - base.z);
    let distance_squared = offset.x * offset.x + offset.y * offset.y + offset.z * offset.z;
    if radius * radius < distance_squared {
        return false;
    }
    let distance = distance_squared.sqrt();
    let push = min_f32(world.frame_time().delta() * PUSH_SPEED, radius - distance);
    if distance == 0.0 {
        let x = world.rng_mut().next_unit();
        let z = world.rng_mut().next_unit();
        set(&mut offset, x, 0.0, z);
    }
    set_length(&mut offset, push);
    add_assign(position, &offset);
    true
}

/// F23 \[fixed\]. Pushes a point out of another actor's cylinder: the cylinder
/// stands on the other actor's position, from the mover's lowest model height
/// times the other's scale up by the mover's model height times the other's
/// scale (G9: the mover's heights, the other's scale), with the other's model
/// radius times its scale times the mover's collision scale as its radius
/// (G9), and a margin of 30 below its base. An other actor with a model radius
/// of 0 pushes nothing. `position` is the point (the mover's own position in
/// the separation step).
#[doc(alias = "func_8010BCC8")]
pub fn push_out_of_actor_cylinder<W: StepsEnv>(
    world: &mut W,
    actor: ActorIndex,
    position: &mut Vec3,
    other: ActorIndex,
) -> bool {
    let mover = world.actors().get(actor);
    let (lowest, highest) = (mover.model_min_y, mover.model_max_y);
    let mover_scale = mover.collision_scale();
    let other = world.actors().get(other);
    // The halfword is stored signed and read unsigned.
    let model_radius = other.model_radius as u16;
    if model_radius == 0 {
        return false;
    }
    let mut base = other.position;
    base.y += other.scale * f32::from(lowest);
    let height = (i32::from(highest) - i32::from(lowest)) as f32 * other.scale;
    let radius = mover_scale * (f32::from(model_radius) * other.scale);
    push_point_out_of_cylinder(world, position, &base, height, -30.0, radius)
}

/// F24 \[fixed\]. The cylinder separation: the actor is moved out of the first
/// actor nearby (`first_pushing_actor`) that is solid to actors and whose
/// cylinder holds it ([`push_out_of_actor_cylinder`]); a burning actor among
/// the two sets the other on fire. Answers 1 for a push.
///
/// # Panics
///
/// As `first_pushing_actor`.
#[doc(alias = "func_8010BDB0")]
pub fn separate_cylinder_step<W: StepsEnv>(world: &mut W, actor: ActorIndex) -> StepOutcome {
    let pushed = first_pushing_actor(world, actor, &mut |world, other, _marker| {
        let mut position = world.actors().get(actor).position;
        let pushed = push_out_of_actor_cylinder(world, actor, &mut position, other);
        world.actors_mut().get_mut(actor).position = position;
        pushed
    });
    StepOutcome::of_hit(pushed)
}

/// F25 \[fixed\]. The turn-then-move form: the speed is set, the actor turns
/// towards `target` by at most `max_turn` degrees (no animation), then
/// [`move_actor`] runs the steps. Answers the move's result (the original is
/// declared `void`, \[D\]).
///
/// # Panics
///
/// As [`turn_towards_and_animate`] and [`move_actor`].
#[doc(alias = "func_8010BF4C")]
pub fn turn_and_move<W: StepsEnv>(
    world: &mut W,
    actor: ActorIndex,
    motion: &mut Motion,
    target: &Vec3,
    speed: f32,
    max_turn: i32,
    steps: MoveSteps,
) -> MoveResult {
    motion.speed = speed;
    turn_towards_and_animate(world, actor, max_turn as f32, None, target);
    move_actor(world, actor, motion, steps)
}

/// How far beside the circle the point is put: 2 beyond its radius.
const SLIDE_CLEARANCE: f32 = 2.0;

/// F26 \[fixed\]. Obstacle avoidance: a point that moved from `previous` into a
/// circle (`centre`, `radius`) is placed 2 beyond the circle's edge on the side
/// it came from and slides along the edge, on the side its heading was
/// towards, by the length of its move times the cosine of its heading's angle
/// to the edge (its height stays the start's). A point that did not move
/// horizontally is put back to `previous`. Answers whether it steered.
///
/// # Panics
///
/// If an angle is not finite or too large for the sine table and the wrap (the
/// console stops there); `position` has then been set to the circle's centre
/// or beyond (the stores before the stop are made).
#[doc(alias = "func_8010BFA4")]
pub fn slide_out_of_circle(
    position: &mut Vec3,
    previous: &Vec3,
    centre: &Vec3,
    radius: f32,
) -> bool {
    let mut moved = Vec3::ZERO;
    subtract(&mut moved, position, previous);
    let Some(heading) = yaw_of_xz_vector(&moved) else {
        copy(position, previous);
        return false;
    };
    let saved_height = previous.y;
    let yaw = yaw_between_points(previous, centre);
    let side = signed_angle_difference(heading, yaw);
    copy(position, centre);
    add_assign_xz_direction(position, yaw + 180.0, radius + SLIDE_CLEARANCE);
    let turn = if side > 0.0 { 90.0 } else { -90.0 };
    let along = normalize_degrees(yaw + turn);
    let move_length = length(&moved);
    let heading_difference = signed_angle_difference(heading, along);
    let slide = cos_degrees(heading_difference);
    add_assign_xz_direction(position, along, slide * move_length);
    position.y = saved_height;
    true
}

/// F27 \[fixed\]. The sphere separation: as [`separate_cylinder_step`] with
/// spheres: the actor's sphere is centred where [`sphere_centre`] puts it,
/// with 0.7 of its radius times its collision scale as the radius, and the
/// actor is moved out of the first actor nearby that is solid to actors
/// ([`push_out_of_actor_sphere`]).
///
/// # Panics
///
/// As `first_pushing_actor` and [`sphere_centre`].
#[doc(alias = "func_8010C100")]
pub fn separate_sphere_step<W: StepsEnv>(world: &mut W, actor: ActorIndex) -> StepOutcome {
    let mut centre = Vec3::ZERO;
    let base_radius = sphere_centre(world, actor, Some(&mut centre));
    let radius = world.actors().get(actor).collision_scale() * (0.7 * base_radius);
    let pushed = first_pushing_actor(
        world,
        actor,
        &mut |world: &mut W, other: ActorIndex, _marker: MarkerId| {
            push_out_of_actor_sphere(world, actor, &centre, radius, other)
        },
    );
    StepOutcome::of_hit(pushed)
}

/// How far beyond touching an actor is pushed out of another's sphere.
const SPHERE_CLEARANCE: f32 = 4.0;

/// F28 \[fixed\]. Pushes the actor out of another actor's sphere: the sphere
/// is centred where [`sphere_centre`] puts it, with its radius times the
/// other's collision scale; when the squared distance of `centre` to it is
/// less than the squared sum of the radii, the actor's position moves along
/// the offset by the sum of the radii and 4 less the distance. Answers whether
/// it was pushed.
///
/// # Panics
///
/// As [`sphere_centre`].
#[doc(alias = "func_8010C2D8")]
pub fn push_out_of_actor_sphere<W: StepsEnv>(
    world: &mut W,
    actor: ActorIndex,
    centre: &Vec3,
    radius: f32,
    other: ActorIndex,
) -> bool {
    let mut other_centre = Vec3::ZERO;
    let other_radius = sphere_centre(world, other, Some(&mut other_centre))
        * world.actors().get(other).collision_scale();
    let mut offset = Vec3::ZERO;
    subtract(&mut offset, centre, &other_centre);
    let distance_squared = length_squared(&offset);
    if distance_squared < (other_radius + radius) * (other_radius + radius) {
        set_length(
            &mut offset,
            ((other_radius + radius) + SPHERE_CLEARANCE) - distance_squared.sqrt(),
        );
        add_assign(&mut world.actors_mut().get_mut(actor).position, &offset);
        return true;
    }
    false
}
