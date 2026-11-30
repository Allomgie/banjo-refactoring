//! The plain eggs (blue, fire, ice, golden, grenade): their descriptors, launches, updates and
//! trails (`overlays/ch/egg/{normal,fire,ice,golden,grenade}.c`).
//!
//! Step K1b ported the ten launch functions; wave 4c's rest of `g6/egg_kinds` ports the rest: the
//! five descriptors ([`plain_entry`]), the five updates ([`update`]), the trails, fire's first
//! update and the grenade's deferred burst ([`burst_later`]).
//!
//! Which original global became which field: the egg's data block 0 is
//! [`EggState`](super::common::EggState) (the trail's timer at +0x28, the age at +0x30, the
//! flags at +0x39); the actor's state is the six bits of `territory` at +0x70.
//!
//! Equivalence decisions:
//! - The five updates differ in the trail they call, in golden's bounce sound and in what the
//!   grenade does when it is finished; they are one function over the kind ([`update`]).
//! - The ice egg's trail is the blue egg's without the velocity variant. The blue egg reads the
//!   `VELOCITY_TRAIL` flag and the ice egg does not; [`sparkle_trail`] takes the answer as an
//!   argument, so an ice egg with the flag set behaves as the original (no launch sets it).
//! - The original's descriptors (initialised data of the overlay) are ROM content: [`plain_entry`]
//!   gives the hooks and the actor id, the build's registration the rest.
//! - The grenade's update ends by queueing the deferred burst ([`burst_later`]) for a finished
//!   egg that is not quiet; the other kinds finish the egg ([`finish`]). It is declared `int`
//!   without a `return` in the original (a hook).
//! - The ten launches differ in the actor id and in what the normal egg stores besides; they are one
//!   function over the kind and the way (the plan's F7).
//! - The original clips the end point in place in the caller's buffer; the port takes the point by
//!   reference and does not write the clip back (no caller reads the buffer afterwards).

use super::common::{
    EggActorBounds, EggBurstWorld, EggFlags, EggHitBounds, EggHomingWorld, EggLaunchBounds,
    EggSparkleWorld, HomingMode, LightColour, attach_light, bounce_sound, collect, expired, finish,
    hit_test, near_collect_point, remove, set_sprite_speed, settled, spawn_egg, update as step,
    velocity,
};
use super::explosion::spawn_at_actor;
use super::motion::{clip_launch, contact, set_bounces, set_fall, set_velocity};
use super::spawn::LaunchWay;
use crate::actors::framework::array::ActorIndex;
use crate::actors::framework::kind::{ActorId, ActorInfo};
use crate::actors::framework::markers::MarkerId;
use crate::actors::framework::world::{DeferredWorld, MusicWorld};
use crate::actors::player::PlayerSlot;
use crate::subsystems::collision::CollisionState;
use bt_core::math::scalar::remap_clamped;
use bt_core::math::vec3::{Vec3, is_zero, scale_into};

/// The five plain egg kinds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlainEgg {
    Normal,
    Fire,
    Ice,
    Golden,
    Grenade,
}

impl PlainEgg {
    /// The kind's actor id.
    pub fn actor_id(self) -> ActorId {
        ActorId(match self {
            PlainEgg::Normal => 0x15A,
            PlainEgg::Fire => 0x15B,
            PlainEgg::Ice => 0x15C,
            PlainEgg::Grenade => 0x15D,
            PlainEgg::Golden => 0x15F,
        })
    }
}

/// What the plain eggs ask of the lower crates and the camera beyond the egg library: one
/// method per original callee (R-lower, form 2; D-4b-5).
pub trait EggKindWorld {
    /// `_fxegg_entrypoint_1`: a sparkle sprite of the blue and the ice egg's trail.
    fn sparkle_a(&mut self, at: &Vec3, scale: f32);
    /// `_fxegg_entrypoint_2`: the other sparkle sprite of that trail.
    fn sparkle_b(&mut self, at: &Vec3, scale: f32);
    /// `_fxegg_entrypoint_3`: a flame of the fire egg.
    fn flame(&mut self, at: &Vec3, scale: f32);
    /// `_fxegg_entrypoint_4`: a spark of the clockwork egg's trail.
    fn clockwork_spark(&mut self, at: &Vec3, scale: f32);
    /// `_fxegg_entrypoint_5`: a spark of the grenade and proximity eggs, aimed along a direction.
    fn aimed_spark(&mut self, at: &Vec3, direction: &Vec3, scale: f32);
    /// `_fxegg_entrypoint_6`: a spark of the golden egg's trail, with the direction.
    fn gold_spark(&mut self, at: &Vec3, scale: f32, direction: &Vec3);
    /// `_fxegg_entrypoint_7`: a sparkle of the blue egg's trail with a velocity.
    fn moving_sparkle_a(&mut self, at: &Vec3, velocity: &Vec3, scale: f32);
    /// `_fxegg_entrypoint_8`: the other sparkle of that trail.
    fn moving_sparkle_b(&mut self, at: &Vec3, velocity: &Vec3, scale: f32);
    /// `func_800A946C` (`subsystems::camera`): the number of panes.
    fn pane_count(&mut self) -> i32;
    /// `func_800C4140` (`bt_audio::sfx::Sfx::play_packed_positional`): a sound packed in a word at
    /// a position, with its two distances packed in another.
    fn play_packed_sound_at(&mut self, packed_sound: i32, at: &Vec3, packed_distances: i32);
    /// The colour of the fire egg's light (the overlay's record `D_808003B0_cheggfire`, ROM
    /// content).
    fn fire_light_colour(&mut self) -> LightColour;
}

/// What the plain eggs' updates and trails need of the world.
pub trait EggKindBounds:
    EggHitBounds
    + CollisionState
    + EggHomingWorld
    + EggBurstWorld
    + EggSparkleWorld
    + MusicWorld
    + DeferredWorld
    + EggKindWorld
    + super::explosion::ExplosionBounds
{
}

impl<W> EggKindBounds for W where
    W: EggHitBounds
        + CollisionState
        + EggHomingWorld
        + EggBurstWorld
        + EggSparkleWorld
        + MusicWorld
        + DeferredWorld
        + EggKindWorld
        + super::explosion::ExplosionBounds
{
}

/// The descriptor of a plain egg kind (`cheggnormal_entrypoint_0`, `cheggfire_entrypoint_0`,
/// `cheggice_entrypoint_0`, `chegggolden_entrypoint_0`, `chegggrenade_entrypoint_1`): the kind's
/// actor id and its hooks; the rest of the descriptor is initialised data of the build
/// (`bt_game`'s registration).
#[doc(alias = "cheggnormal_entrypoint_0")]
#[doc(alias = "cheggfire_entrypoint_0")]
#[doc(alias = "cheggice_entrypoint_0")]
#[doc(alias = "chegggolden_entrypoint_0")]
#[doc(alias = "chegggrenade_entrypoint_1")]
pub fn plain_entry<W: EggKindBounds>(kind: PlainEgg) -> ActorInfo<W> {
    ActorInfo {
        actor_id: kind.actor_id(),
        update: Some(match kind {
            PlainEgg::Normal => update_normal::<W>,
            PlainEgg::Fire => update_fire::<W>,
            PlainEgg::Ice => update_ice::<W>,
            PlainEgg::Golden => update_golden::<W>,
            PlainEgg::Grenade => update_grenade::<W>,
        }),
        first_update: Some(match kind {
            PlainEgg::Fire => fire_first_update::<W>,
            _ => first_update::<W>,
        }),
        ..ActorInfo::default()
    }
}

/// The blue egg's update hook (the descriptor's `update`).
fn update_normal<W: EggKindBounds>(world: &mut W, actor: ActorIndex) {
    update(world, actor, PlainEgg::Normal);
}

/// The fire egg's update hook.
fn update_fire<W: EggKindBounds>(world: &mut W, actor: ActorIndex) {
    update(world, actor, PlainEgg::Fire);
}

/// The ice egg's update hook.
fn update_ice<W: EggKindBounds>(world: &mut W, actor: ActorIndex) {
    update(world, actor, PlainEgg::Ice);
}

/// The golden egg's update hook.
fn update_golden<W: EggKindBounds>(world: &mut W, actor: ActorIndex) {
    update(world, actor, PlainEgg::Golden);
}

/// The grenade egg's update hook.
fn update_grenade<W: EggKindBounds>(world: &mut W, actor: ActorIndex) {
    update(world, actor, PlainEgg::Grenade);
}

/// The kinds' first update but the fire egg's (`suegg_entrypoint_5`).
fn first_update<W: EggKindBounds>(world: &mut W, actor: ActorIndex) {
    super::common::first_update(world, actor);
}

/// The seconds of a trail's interval: from the first to the second value as the egg's age goes
/// from 0 to the kind's span.
const TRAIL_INTERVAL: (f32, f32) = (0.0333, 0.1);
/// The age the trail's interval reaches its slowest at, for every kind but the golden egg.
const TRAIL_SPAN: f32 = 2.0;
/// The golden egg's own span.
const GOLD_TRAIL_SPAN: f32 = 1.8;
/// The velocity's fraction a sparkle of the blue egg's moving trail gets.
const SPARKLE_VELOCITY: f32 = 0.125;
/// The velocity's fraction the golden egg's trail gets.
const GOLD_DIRECTION: f32 = 0.5;
/// The golden egg's trail stops with this many panes.
const GOLD_TRAIL_PANES: i32 = 3;

/// Counts the trail's timer down by the frame's time and, as long as it is not above 0, adds the
/// interval and runs the effect. The interval is read once, before the loop, from the egg's age
/// (`remap_clamped` over `span`).
pub(super) fn trail_tick<W: EggActorBounds>(
    world: &mut W,
    actor: ActorIndex,
    span: f32,
    mut effect: impl FnMut(&mut W),
) {
    let delta = world.frame_time().delta();
    world.egg_state_mut(actor).trail_timer -= delta;
    let age = world.egg_state(actor).age;
    let interval = remap_clamped(age, 0.0, span, TRAIL_INTERVAL.0, TRAIL_INTERVAL.1);
    while world.egg_state(actor).trail_timer <= 0.0 {
        world.egg_state_mut(actor).trail_timer += interval;
        effect(world);
    }
}

/// The trail of the blue and the ice egg: while the timer is out, one of two sparkles chosen by a
/// draw; with `follows_velocity` the sparkles get the velocity's eighth
/// (`func_80800000_cheggnormal`, `func_80800000_cheggice`). The blue egg passes its
/// `VELOCITY_TRAIL` flag; the ice egg's original does not test one.
#[doc(alias = "func_80800000_cheggnormal")]
#[doc(alias = "func_80800000_cheggice")]
pub fn sparkle_trail<W: EggKindBounds>(world: &mut W, actor: ActorIndex, follows_velocity: bool) {
    trail_tick(world, actor, TRAIL_SPAN, |world| {
        let this = world.actors().get(actor);
        let (at, scale) = (this.position, this.scale);
        if follows_velocity {
            let mut moving = Vec3::ZERO;
            scale_into(&mut moving, &velocity(world, actor), SPARKLE_VELOCITY);
            if world.rng_mut().next_unit() < 0.5 {
                world.moving_sparkle_a(&at, &moving, scale);
            } else {
                world.moving_sparkle_b(&at, &moving, scale);
            }
        } else if world.rng_mut().next_unit() < 0.5 {
            world.sparkle_b(&at, scale);
        } else {
            world.sparkle_a(&at, scale);
        }
    });
}

/// The fire egg's trail: the timer runs out without an effect, then one flame on the frames the
/// counter's lowest bit is clear (`func_80800000_cheggfire`).
#[doc(alias = "func_80800000_cheggfire")]
pub fn flame_trail<W: EggKindBounds>(world: &mut W, actor: ActorIndex) {
    trail_tick(world, actor, TRAIL_SPAN, |_| {});
    if world.frame_counter().masked(1) == 0 {
        let this = world.actors().get(actor);
        let (at, scale) = (this.position, this.scale);
        world.flame(&at, scale);
    }
}

/// The golden egg's trail: only with fewer than three panes, the direction is half the velocity,
/// and every tick of the timer is a gold spark (`func_80800000_chegggolden`).
#[doc(alias = "func_80800000_chegggolden")]
pub fn gold_trail<W: EggKindBounds>(world: &mut W, actor: ActorIndex) {
    if world.pane_count() < GOLD_TRAIL_PANES {
        let mut direction = Vec3::ZERO;
        scale_into(&mut direction, &velocity(world, actor), GOLD_DIRECTION);
        trail_tick(world, actor, GOLD_TRAIL_SPAN, |world| {
            let this = world.actors().get(actor);
            let (at, scale) = (this.position, this.scale);
            world.gold_spark(&at, scale, &direction);
        });
    }
}

/// The trail of the grenade and the proximity egg: a spark aimed along the velocity, which is read
/// after the interval and before the loop (`func_80800000_chegggrenade`,
/// `func_808001CC_cheggproximity`).
#[doc(alias = "func_80800000_chegggrenade")]
#[doc(alias = "func_808001CC_cheggproximity")]
pub fn aimed_trail<W: EggKindBounds>(world: &mut W, actor: ActorIndex) {
    let direction = velocity(world, actor);
    trail_tick(world, actor, TRAIL_SPAN, |world| {
        let this = world.actors().get(actor);
        let (at, scale) = (this.position, this.scale);
        world.aimed_spark(&at, &direction, scale);
    });
}

/// Runs the kind's trail.
fn trail<W: EggKindBounds>(world: &mut W, actor: ActorIndex, kind: PlainEgg) {
    match kind {
        PlainEgg::Normal => {
            let follows = world.egg_state(actor).flags.0 & EggFlags::VELOCITY_TRAIL.0 != 0;
            sparkle_trail(world, actor, follows);
        }
        PlainEgg::Ice => sparkle_trail(world, actor, false),
        PlainEgg::Fire => flame_trail(world, actor),
        PlainEgg::Golden => gold_trail(world, actor),
        PlainEgg::Grenade => aimed_trail(world, actor),
    }
}

/// The scale a flying egg has by its age: from 0.1 at birth to 0.25 at 0.134 seconds.
pub(super) fn laid_scale(world: &mut impl EggActorBounds, actor: ActorIndex) -> f32 {
    remap_clamped(world.egg_state(actor).age, 0.0, 0.134, 0.1, 0.25)
}

/// The packed words of the golden egg's bounce sound and its distances.
const GOLD_BOUNCE: (i32, i32) = (0x7FEB_BC18, 0x04B0_00FA);

/// The update of a plain egg (`func_80800194_cheggnormal`, `func_808000B8_cheggfire`,
/// `func_80800114_cheggice`, `func_80800110_chegggolden`, `func_80800164_chegggrenade`).
///
/// State 1 (fired): unless the egg hit something, it is finished at once when it does not move,
/// else the trail runs, the egg steps and it is finished when it has expired. State 2 (laid):
/// unless it hit something its scale follows its age, a bounce plays the bounce sound (the golden
/// egg's own), it is finished when it has settled, collected when it lies near the player, else
/// the trail runs and it steps. A finished egg is removed with its burst; the grenade queues the
/// deferred burst instead, unless it is quiet. Other states do nothing but that last step.
///
/// The grenade's original is declared `int` and returns nothing.
#[doc(alias = "func_80800194_cheggnormal")]
#[doc(alias = "func_808000B8_cheggfire")]
#[doc(alias = "func_80800114_cheggice")]
#[doc(alias = "func_80800110_chegggolden")]
#[doc(alias = "func_80800164_chegggrenade")]
pub fn update<W: EggKindBounds>(world: &mut W, actor: ActorIndex, kind: PlainEgg) {
    match world.actors().get(actor).territory.kind_state() {
        1 => {
            if !hit_test(world, actor) {
                if is_zero(&velocity(world, actor)) {
                    mark_finished(world, actor);
                } else {
                    trail(world, actor, kind);
                    step(world, actor);
                    if expired(world, actor) {
                        mark_finished(world, actor);
                    }
                }
            }
        }
        2 if !hit_test(world, actor) => {
            let scale = laid_scale(world, actor);
            world.actors_mut().get_mut(actor).scale = scale;
            if contact(world, actor) {
                if kind == PlainEgg::Golden {
                    let at = world.actors().get(actor).position;
                    world.play_packed_sound_at(GOLD_BOUNCE.0, &at, GOLD_BOUNCE.1);
                } else {
                    bounce_sound(world, actor);
                }
            }
            if settled(world, actor) {
                mark_finished(world, actor);
            } else if near_collect_point(world, actor) {
                collect(world, actor);
            } else {
                trail(world, actor, kind);
                step(world, actor);
            }
        }
        _ => {}
    }
    let flags = world.egg_state(actor).flags;
    if flags.0 & EggFlags::FINISHED.0 != 0 {
        if kind == PlainEgg::Grenade {
            if flags.0 & EggFlags::QUIET.0 == 0 {
                let marker = world
                    .actors()
                    .get(actor)
                    .marker
                    .expect("eggs: the actor has no marker");
                world
                    .deferred_mut()
                    .push(burst_later::<W>, &[u32::from(marker.0) + 1]);
            }
        } else {
            finish(world, actor);
        }
    }
}

/// Sets the egg's finished bit.
fn mark_finished<W: EggKindBounds>(world: &mut W, actor: ActorIndex) {
    let state = world.egg_state_mut(actor);
    state.flags = EggFlags(state.flags.0 | EggFlags::FINISHED.0);
}

/// The fire egg's first update: the shared one, then the egg's light with the colour of the
/// overlay's record (`func_80800228_cheggfire`).
#[doc(alias = "func_80800228_cheggfire")]
pub fn fire_first_update<W: EggKindBounds>(world: &mut W, actor: ActorIndex) {
    super::common::first_update(world, actor);
    let colour = world.fire_light_colour();
    attach_light(world, actor, &colour);
}

/// The deferred call of a finished grenade or proximity egg: the egg of the marker the call
/// carries makes the explosion of the kind its marker id names, at its place, and is removed
/// without its own burst (`chegggrenade_entrypoint_0`, `cheggproximity_entrypoint_2`).
///
/// The original's actor is a local variable whose address goes to the explosion's spawn, which is
/// the spawn at an actor (the explosion takes the egg's place).
///
/// # Panics
/// With "the deferred burst carries no marker" for a call without its word.
#[doc(alias = "chegggrenade_entrypoint_0")]
#[doc(alias = "cheggproximity_entrypoint_2")]
pub fn burst_later<W: EggKindBounds>(world: &mut W, words: &[u32]) {
    let word = *words.first().expect("the deferred burst carries no marker");
    let marker = MarkerId((word - 1) as u8);
    let egg = world.actors().of_marker(world.markers(), marker);
    let owner = world.egg_state(egg).owner;
    let marker_kind = world.markers().get(marker).packed.kind() as i32;
    let kind = world.players().egg_types.kind_of_marker_id(marker_kind);
    spawn_at_actor(world, egg, owner, kind);
    remove(world, egg, false);
}

/// How fast a launched egg's sprite runs.
pub(super) const SPRITE_SPEED: f32 = 30.0;
/// The scale of an egg that is laid, and of a fired one.
const LAID_SCALE: f32 = 0.134;
const FIRED_SCALE: f32 = 0.25;
/// The kind state of a laid egg and of a fired one.
const LAID_STATE: u32 = 2;
const FIRED_STATE: u32 = 1;

/// Launches an egg of a plain kind for a player: the end point is clipped against the map first
/// (`from` to `at`), the egg spawns there with the velocity. A laid egg bounces once, falls at 2200
/// and rests in its second state; a fired one does not bounce or fall and flies in its first. The
/// normal egg's trail follows its velocity when it is fired by a player in the first-person class
/// (`cheggnormal_entrypoint_1`, `_2`, `cheggfire_entrypoint_1`, `_2`, `cheggice_entrypoint_1`,
/// `_2`, `chegggolden_entrypoint_1`, `_2`, `chegggrenade_entrypoint_2`, `_3`).
///
/// # Panics
/// As [`spawn_egg`].
#[doc(alias = "cheggnormal_entrypoint_1")]
#[doc(alias = "cheggnormal_entrypoint_2")]
#[doc(alias = "cheggfire_entrypoint_1")]
#[doc(alias = "cheggfire_entrypoint_2")]
#[doc(alias = "cheggice_entrypoint_1")]
#[doc(alias = "cheggice_entrypoint_2")]
#[doc(alias = "chegggolden_entrypoint_1")]
#[doc(alias = "chegggolden_entrypoint_2")]
#[doc(alias = "chegggrenade_entrypoint_2")]
#[doc(alias = "chegggrenade_entrypoint_3")]
pub fn launch<W: EggLaunchBounds>(
    world: &mut W,
    kind: PlainEgg,
    way: LaunchWay,
    from: &Vec3,
    at: &Vec3,
    velocity: &Vec3,
    owner: PlayerSlot,
) -> ActorIndex {
    let end = clip_launch(world, from, *at);
    let egg = spawn_egg(world, kind.actor_id(), &end, owner);
    match way {
        LaunchWay::Laid => {
            if kind == PlainEgg::Normal {
                world.egg_state_mut(egg).homing_mode = HomingMode::Off;
            }
            world.actors_mut().get_mut(egg).scale = LAID_SCALE;
            set_sprite_speed(world, egg, SPRITE_SPEED);
            set_bounces(world, egg, 1);
            set_fall(world, egg, -2200.0, -22000.0);
            set_velocity(world, egg, velocity);
            world
                .actors_mut()
                .get_mut(egg)
                .territory
                .set_kind_state(LAID_STATE);
            if kind == PlainEgg::Normal {
                set_velocity_trail(world, egg, false);
            }
        }
        LaunchWay::Fired => {
            world.actors_mut().get_mut(egg).scale = FIRED_SCALE;
            set_bounces(world, egg, 0);
            set_fall(world, egg, 0.0, -100_000.0);
            set_sprite_speed(world, egg, SPRITE_SPEED);
            set_velocity(world, egg, velocity);
            world
                .actors_mut()
                .get_mut(egg)
                .territory
                .set_kind_state(FIRED_STATE);
            if kind == PlainEgg::Normal {
                let first_person = world.in_first_person_class_of(owner);
                set_velocity_trail(world, egg, first_person);
            }
        }
    }
    egg
}

/// Sets or clears the egg's flag for a trail that follows the velocity.
fn set_velocity_trail<W: EggLaunchBounds>(world: &mut W, egg: ActorIndex, on: bool) {
    let state = world.egg_state_mut(egg);
    let flag = EggFlags::VELOCITY_TRAIL.0;
    state.flags = EggFlags(if on {
        state.flags.0 | flag
    } else {
        state.flags.0 & !flag
    });
}
