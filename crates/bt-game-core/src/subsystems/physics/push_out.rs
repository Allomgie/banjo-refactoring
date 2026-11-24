//! Pushing the players out of an actor's cylinder or sphere
//! (`core2/1EE5DF0.c`; plan `g2/physics.md` F16 to F22, step `rest_physics`).
//!
//! An actor with a solid body keeps the players out of it: each frame its kind
//! asks the players (through 4c's service traits) to leave the cylinder or the
//! sphere of the actor. The push itself is the player's.
//!
//! | Original | Rust |
//! |---|---|
//! | `func_8010C788` | [`push_players_out_of_cylinder`] (F16) |
//! | `func_8010C820` | [`push_players_out_of_actor_column`] (F17) |
//! | `func_8010C878`, `func_8010C93C` | [`push_players_out_of_actor`] (F18; the second passes its arguments on) |
//! | `func_8010C908` | [`push_players_out_of_actor_scaled`] (F19) |
//! | `func_8010C964` | [`push_main_player_out_of_actor_sphere`] (F20) |
//! | `func_8010D690` | [`push_players_out_of_actor_sphere`] (F21) |
//! | `func_8010D6E0` | [`push_players_out_of_sphere`] (F22) |
//!
//! # Equivalence decisions
//!
//! * `func_8010C908` and `func_8010C964` ask the actor's collision scale
//!   with `func_8010A40C()` / `func_8010A40C(actor)`: the first is a K&R call
//!   without an argument (\[D\]); the register still holds the actor (the
//!   assembly shows it), so the port passes the actor.
//! * `func_8010C820` takes its two numbers as `int`; the call converts the
//!   top and the radius plus 30 (an integer sum) to floats.
//! * The original reads the actor's model height from two `s16` words of the
//!   actor (+0x88, +0x8A) and its radius as an unsigned halfword (+0x62); the
//!   port reads [`Actor::model_min_y`], [`Actor::model_max_y`] and
//!   [`Actor::model_radius`] the same way. The three are the model's, measured
//!   by the framework: the push does not measure the model (the caller has
//!   drawn or measured the actor already).
//! * `func_8010D6E0` asks the actor for its ignored hit sources
//!   ([`LifecycleFlags::ignored_hit_sources_among`], `func_80109EE0`) only for
//!   a player that can be interrupted (`PlayerWorld::can_be_interrupted`).

use super::carry::PhysicsEnv;
use crate::actors::framework::array::{Actor, ActorIndex};
use crate::actors::framework::flags::LifecycleFlags;
use crate::actors::framework::metrics::sphere_centre;
use crate::actors::framework::world::ActorWorld;
use crate::actors::player::PartyMode;
use crate::actors::player::PlayerSlot;
use crate::actors::player::TransformationId;
use bt_core::math::vec3::Vec3;

/// How much smaller than the caller's radius the players' push cylinder is.
const CYLINDER_MARGIN: f32 = 30.0;

/// The party mode with a second player (Banjo and Kazooie apart).
const PARTY_MODE_SPLIT: PartyMode = PartyMode(3);

/// The transformation of the partner whose player is pushed first (0xA).
const PARTNER_TRANSFORMATION: TransformationId = TransformationId(0xA);

/// The hit source of a player that decides whether the actor lets an
/// interruptible player pass (source 1).
const PASSING_HIT_SOURCE: u32 = 1;

/// F16. The partner (the player of transformation 0xA, in party mode 3, first)
/// and then the main player out of the cylinder; the radius 30 smaller. The
/// slot of the main player is asked before the party's mode, as the original
/// does; a main player of -1 is passed on as it is.
#[doc(alias = "func_8010C788")]
pub fn push_players_out_of_cylinder<W: PhysicsEnv>(
    world: &mut W,
    centre: &Vec3,
    top: f32,
    bottom: f32,
    radius: f32,
) {
    let player = world.main_player();
    let radius = radius - CYLINDER_MARGIN;
    if world.party_mode() == PARTY_MODE_SPLIT {
        let partner = world.slot_of_transformation(PARTNER_TRANSFORMATION);
        if partner.0 >= 0 {
            world.push_out_of_cylinder(partner, centre, top, bottom, radius);
        }
    }
    world.push_out_of_cylinder(player, centre, top, bottom, radius);
}

/// F17. [`push_players_out_of_cylinder`] at the actor's position, from `top`
/// to 0, the radius 30 larger (the integer sum, as the original adds it).
#[doc(alias = "func_8010C820")]
pub fn push_players_out_of_actor_column<W: PhysicsEnv>(
    world: &mut W,
    actor: ActorIndex,
    top: i32,
    radius: i32,
) {
    let centre = world.actors().get(actor).position;
    push_players_out_of_cylinder(
        world,
        &centre,
        top as f32,
        0.0,
        radius.wrapping_add(30) as f32,
    );
}

/// F18. [`push_players_out_of_cylinder`] with the actor's model height and
/// radius, all scaled by the actor's scale, the radius by `radius_scale` too;
/// nothing for a radius of 0. `centre` is where the cylinder stands.
#[doc(alias = "func_8010C878")]
#[doc(alias = "func_8010C93C")]
pub fn push_players_out_of_actor<W: PhysicsEnv>(
    world: &mut W,
    actor: ActorIndex,
    centre: &Vec3,
    radius_scale: f32,
) {
    let this: &Actor = world.actors().get(actor);
    let top = f32::from(this.model_max_y) * this.scale;
    let bottom = f32::from(this.model_min_y) * this.scale;
    // The halfword is stored signed and read unsigned.
    let radius = this.scale * f32::from(this.model_radius as u16) * radius_scale; // lint: allow(float-as-int) i16 to u16
    if this.model_radius != 0 {
        push_players_out_of_cylinder(world, centre, top, bottom, radius);
    }
}

/// F19. [`push_players_out_of_actor`] with the actor's collision scale.
#[doc(alias = "func_8010C908")]
pub fn push_players_out_of_actor_scaled<W: PhysicsEnv>(
    world: &mut W,
    actor: ActorIndex,
    centre: &Vec3,
) {
    let radius_scale = world.actors().get(actor).collision_scale();
    push_players_out_of_actor(world, actor, centre, radius_scale);
}

/// F20. The main player out of the actor's sphere (the centre and the radius
/// of the actor's model sphere, the radius scaled by the actor's collision
/// scale).
///
/// # Panics
///
/// As [`sphere_centre`].
#[doc(alias = "func_8010C964")]
pub fn push_main_player_out_of_actor_sphere<W: PhysicsEnv>(world: &mut W, actor: ActorIndex) {
    let mut centre = Vec3::ZERO;
    let radius = sphere_centre(world, actor, Some(&mut centre));
    let scale = world.actors().get(actor).collision_scale();
    world.push_main_player_out_of_sphere(&centre, 0.0, scale * radius);
}

/// F21. [`push_players_out_of_sphere`] with the actor's sphere (as
/// [`push_main_player_out_of_actor_sphere`]), no lift.
///
/// # Panics
///
/// As [`sphere_centre`].
#[doc(alias = "func_8010D690")]
pub fn push_players_out_of_actor_sphere<W: PhysicsEnv>(world: &mut W, actor: ActorIndex) {
    let mut centre = Vec3::ZERO;
    let radius = sphere_centre(world, actor, Some(&mut centre));
    let scale = world.actors().get(actor).collision_scale();
    push_players_out_of_sphere(world, actor, &centre, 0.0, scale * radius);
}

/// F22. Every player in play out of the sphere (slots 0 to 7 in order); a
/// player that can be interrupted only if the actor ignores hit source 1.
#[doc(alias = "func_8010D6E0")]
pub fn push_players_out_of_sphere<W: PhysicsEnv>(
    world: &mut W,
    actor: ActorIndex,
    centre: &Vec3,
    lift: f32,
    radius: f32,
) {
    for slot in PlayerSlot::all() {
        if !world.is_present(slot) {
            continue;
        }
        if world.can_be_interrupted(slot) && !ignores_passing_source(world, actor) {
            continue;
        }
        world.push_out_of_sphere(slot, centre, lift, radius);
    }
}

/// Whether the actor ignores the hit source that lets a player through
/// (`func_80109EE0` with source 1).
fn ignores_passing_source<W: ActorWorld>(world: &W, actor: ActorIndex) -> bool {
    let lifecycle: LifecycleFlags = world.actors().get(actor).lifecycle;
    lifecycle.ignored_hit_sources_among(PASSING_HIT_SOURCE) != 0
}
