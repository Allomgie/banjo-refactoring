//! `subsystems::effects::electric_sparks` (TU `ch/electricfence.c`, overlay `chelectricfence`, its two shared entries; wave 4d, unit
//! `l5/lights`, plan `l5/lights.md` F18 and F19): the two effects of the electric fence that other actors use. The zap ([`electric_zap`]) is two
//! particle bursts, a sound and a point light that fades out through the light fader; the arc ([`electric_arc`]) is one spark that
//! flies between two random points of a box.
//!
//! | Original | Rust |
//! |---|---|
//! | `chelectricfence_entrypoint_1` | [`electric_zap`] |
//! | `chelectricfence_entrypoint_2` | [`electric_arc`] |
//!
//! The other functions of the TU (the fence's own update, message hook and descriptor) belong to another unit.
//!
//! # Equivalence decisions
//!
//! - **\[D\] The services.** One narrow trait ([`ElectricSparkServices`]) per original callee that the oracle replaces by a stub (the
//!   random draws, the sound, the light's fade); the particle calls are [`ParticleWorld`]'s, the lights [`LightServices`]. The
//!   fade is the light fader's entry ([`fade_out_light`](super::lights::fader::fade_out_light)), which the world forwards to. The
//!   scripts, the sound and the light's colour are ROM content named by symbol and resolved by the world.
//! - **\[D\] Methods of `EffectsWorld`.** The plan makes both entries methods of `EffectsWorld`; they are free functions here (a new
//!   method on that widely implemented trait would break every other world), and the root forwards to them later.
//! - **The arc's random draws** are, in order: the chance 0.5 (which z), then x and y of the start, then x and y of the end.
//!   When the start equals the end the direction has no length: its conversions trap (the original's float exception).

use super::lights::LightServices;
use crate::actors::framework::array::ActorIndex;
use crate::actors::framework::world::{
    ActorWorld, EmitterSetting, ParticleScriptRef, ParticleWorld,
};
use bt_core::math::float::truncate_to_i32;
use bt_core::math::vec3::{Vec3, add_assign, distance, rotate_y, set_length, subtract};
use bt_render::lighting::light_list::LightId;

/// The shared emitter slot of the arc's spark.
pub const ARC_SLOT: u32 = 0x12;
/// The scale of the zap's bursts.
const ZAP_SCALE: f32 = 1.0;
/// The number of particles of the zap's first burst.
const ZAP_FIRST_COUNT: i32 = 3;
/// The number of particles of the zap's second burst.
const ZAP_SECOND_COUNT: i32 = 12;
/// The inner radius of the zap's light.
const ZAP_LIGHT_INNER: f32 = 300.0;
/// The outer radius of the zap's light.
const ZAP_LIGHT_OUTER: f32 = 600.0;
/// How long the zap's light takes to fade.
const ZAP_FADE_SECONDS: f32 = 0.8;
/// What fades: the radii and the colour (flags 1 and 4).
const ZAP_FADE_FLAGS: i32 = 5;
/// The chance that the arc's start is on the near side of the box (z).
const ARC_NEAR_CHANCE: f32 = 0.5;
/// The scale of the arc's script.
const ARC_SCALE: f32 = 1.8;
/// The length of the arc's direction.
const ARC_DIRECTION_LENGTH: f32 = 400.0;
/// The distance the arc's lifetime is measured by.
const ARC_LIFETIME_DISTANCE: f32 = 500.0;

/// A particle script of the electric fence's shared effects (ROM content of its overlay, named by symbol).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ElectricSparkScript {
    /// `D_80800558_chelectricfence`: the zap's first burst.
    ZapBurst,
    /// `D_8080051C_chelectricfence`: the zap's second burst.
    ZapSparks,
    /// `D_808005A4_chelectricfence`: the arc.
    Arc,
}

/// What the electric sparks ask of the world beyond the particles, the lights and the fade, one method per original callee that the
/// oracle replaces by a stub.
pub trait ElectricSparkServices {
    /// `func_800DC298`: true with the given chance.
    fn random_chance(&mut self, chance: f32) -> bool;
    /// `func_800DC178`: a random float between the bounds.
    fn random_float(&mut self, low: f32, high: f32) -> f32;
    /// `_subaddieaudioquick_entrypoint_2` with `D_8080058C_chelectricfence`: plays the zap's sound at a position, from an actor.
    fn play_zap_sound(&mut self, actor: ActorIndex, position: &Vec3);
    /// `func_800C8E84` with `D_80800598_chelectricfence` (ROM content, named by its symbol): colours the zap's light.
    fn set_zap_light_colour(&mut self, light: LightId);
    /// `_chlightfader_entrypoint_1`: fades a light out (see [`fade_out_light`](super::lights::fader::fade_out_light)).
    fn fade_light_out(&mut self, light: LightId, duration: f32, flags: i32);
    /// The script of the overlay's data.
    fn spark_script(&mut self, script: ElectricSparkScript) -> ParticleScriptRef;
}

/// What the electric sparks need of the world.
pub trait ElectricSparkBounds:
    ActorWorld + ParticleWorld + LightServices + ElectricSparkServices
{
}

impl<W> ElectricSparkBounds for W where
    W: ActorWorld + ParticleWorld + LightServices + ElectricSparkServices
{
}

/// F18. The zap at a position: two bursts of particles (3 and 12), the sound, and a point light of the fence's colour with the
/// radii 300 and 600 that fades out in 0.8 seconds (radii and flicker).
#[doc(alias = "chelectricfence_entrypoint_1")]
pub fn electric_zap<W: ElectricSparkBounds>(world: &mut W, actor: ActorIndex, position: &Vec3) {
    let burst = world.spark_script(ElectricSparkScript::ZapBurst);
    world.create_from_script(position, Some(position), ZAP_SCALE, ZAP_FIRST_COUNT, burst);
    let sparks = world.spark_script(ElectricSparkScript::ZapSparks);
    world.create_from_script(
        position,
        Some(position),
        ZAP_SCALE,
        ZAP_SECOND_COUNT,
        sparks,
    );
    world.play_zap_sound(actor, position);
    let light = world.allocate_light();
    world.set_light_position(light, position);
    world.set_zap_light_colour(light);
    world.set_light_radii_pair(light, ZAP_LIGHT_INNER, ZAP_LIGHT_OUTER);
    world.fade_light_out(light, ZAP_FADE_SECONDS, ZAP_FADE_FLAGS);
}

/// The two random points of the box on one z side: x and y of the start, then x and y of the end.
fn random_point<W: ElectricSparkBounds>(world: &mut W, low: &Vec3, high: &Vec3, z: f32) -> Vec3 {
    let x = world.random_float(low.x, high.x);
    let y = world.random_float(low.y, high.y);
    Vec3::new(x, y, z)
}

/// A point of the box turned by the actor's yaw and moved to its position.
fn place(point: &Vec3, yaw: f32, at: &Vec3) -> Vec3 {
    let mut placed = Vec3::ZERO;
    rotate_y(&mut placed, point, yaw);
    add_assign(&mut placed, at);
    placed
}

/// F19. The arc between two random points of a box: both on the same z side of it (the near one with the chance 0.5), turned by the
/// actor's yaw and moved to its position; one spark of the emitter of slot 0x12 flies from the first along the direction to the
/// second (length 400, as shorts), living `distance / 500` seconds.
///
/// # Panics
///
/// As [`truncate_to_i32`], for a direction without length (the start equals the end: its conversions trap).
#[doc(alias = "chelectricfence_entrypoint_2")]
pub fn electric_arc<W: ElectricSparkBounds>(
    world: &mut W,
    actor: ActorIndex,
    box_min: &Vec3,
    box_max: &Vec3,
) {
    let z = if world.random_chance(ARC_NEAR_CHANCE) {
        box_min.z
    } else {
        box_max.z
    };
    let start = random_point(world, box_min, box_max, z);
    let end = random_point(world, box_min, box_max, z);
    let (yaw, position) = {
        let this = world.actors().get(actor);
        (this.rotation.y, this.position)
    };
    let from = place(&start, yaw, &position);
    let to = place(&end, yaw, &position);
    let mut direction = Vec3::ZERO;
    subtract(&mut direction, &to, &from);
    set_length(&mut direction, ARC_DIRECTION_LENGTH);
    let lifetime = distance(&to, &from) / ARC_LIFETIME_DISTANCE;
    let emitter = world.slot_emitter(ARC_SLOT);
    let script = world.spark_script(ElectricSparkScript::Arc);
    world.run_particle_script(emitter, Some(&from), None, ARC_SCALE, script);
    let x = truncate_to_i32(direction.x) as i16;
    let y = truncate_to_i32(direction.y) as i16;
    let z = truncate_to_i32(direction.z) as i16;
    world.configure_emitter(emitter, EmitterSetting::VelocityBox([x, y, z], [x, y, z]));
    world.configure_emitter(emitter, EmitterSetting::LifetimeRange(lifetime, lifetime));
    world.spawn_particles(emitter, 1);
}
