//! The fireball the [gargoyle](super) spits (`overlays/ch/lava/gargoyle.c`, the second half): it
//! flies an arc to where the player will be, then falls; it glows, hisses, leaves a trail and
//! bursts on the map, on the player, when it is shot and when its time is up.
//!
//! | Original | Rust |
//! |---|---|
//! | `chlavagargoyle_entrypoint_2` | [`info`] |
//! | `func_808006EC_chlavagargoyle` | [`update`] |
//! | `func_8080099C_chlavagargoyle` | [`flicker`] |
//! | `func_80800A2C_chlavagargoyle` | [`on_message`] |
//! | `func_80800B8C_chlavagargoyle` | [`burst`] |
//! | `chlavagargoyle_entrypoint_1` | [`puff`] |
//!
//! The local block is `Motion` as [`super::lob`] uses it. The actor's target yaw and pitch are the
//! rates it spins at, in degrees per second, and its collision filter word holds its point light,
//! as in the original.
//!
//! - **\[D\] [`burst`] takes one point.** The original's third parameter is read nowhere; its
//!   callers' stores into the local block stay.

use super::{GargoyleWorld, OVERLAY, lob, play_explosion};
use crate::interactables::kind_data;
use crate::kind::{ActorInfo, KindDataRef, KindEntry, local, local_mut};
use bt_core::math::color::IntRgb;
use bt_core::math::scalar::remap_clamped;
use bt_core::math::vec3::{Vec3, reflect, subtract};
use bt_game_core::actors::framework::array::{Actor, ActorIndex};
use bt_game_core::actors::framework::kind::{ActorHook, ActorId, MessageHook};
use bt_game_core::actors::framework::messages::Message;
use bt_game_core::actors::framework::player_sense::distance_to_player;
use bt_game_core::actors::framework::world::{ParticleScriptRef, SoundScriptRef};
use bt_game_core::subsystems::effects::lights::fader::FadeFlags;
use bt_game_core::subsystems::effects::water::BounceHook;
use bt_game_core::subsystems::physics::steps::Motion;
use bt_game_core::world::spatial::SurfaceFlags;
use bt_render::lighting::light_list::LightId;

/// The descriptor of the fireball (`D_80800F20_chlavagargoyle`).
pub const FIREBALL_DATA: KindDataRef = kind_data(OVERLAY, 0x8080_0F20);
/// The fireball's actor id.
pub const FIREBALL: ActorId = ActorId(0x402);

/// The seconds after which a fireball bursts at the latest, and its fall in units per second².
const LIFE: f32 = 3.0;
const GRAVITY: f32 = 2000.0;
/// The distance to the player within which it hisses.
const HISS_RANGE: i32 = 1000;
/// Its scale, and the bounds of its spin in degrees per second.
const SCALE: f32 = 0.5;
const SPIN_MIN: f32 = 180.0;
const SPIN_MAX: f32 = 360.0;
/// The light: its flags, its radii in model radii, how far it flickers, and how high above a burst
/// on the map it stays.
const LIGHT_FLAGS: i32 = 3;
const LIGHT_RADII: [f32; 2] = [10.0, 15.0];
const FLICKER_RANGE: i32 = 10;
const LIGHT_RISE: f32 = 50.0;
/// The seconds the light fades out in, shrinking and flickering.
const LIGHT_FADE_SECONDS: f32 = 1.5;
const LIGHT_FADE: i32 = FadeFlags::RESIZE.0 | FadeFlags::FLICKER.0;
/// The particles of a burst.
const BURST_COUNT: i32 = 6;
const EMBER_COUNT: i32 = 2;

/// The fireball's ROM content.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FireballData {
    /// `D_80800DC4_chlavagargoyle`: the loop sound.
    pub hiss: SoundScriptRef,
    /// `D_80800DD0_chlavagargoyle`, `D_80800E08_chlavagargoyle`: the trail.
    pub trail_scripts: [ParticleScriptRef; 2],
    /// `D_80800E44_chlavagargoyle`: the light's colour at its brightest.
    pub light_colour: IntRgb,
    /// `D_80800E50_chlavagargoyle`: the lumps of a burst.
    pub burst_script: ParticleScriptRef,
    /// `D_80800E98_chlavagargoyle`: the embers of a burst.
    pub embers_script: ParticleScriptRef,
    /// `D_80800ED8_chlavagargoyle`: the puff where a lump comes to rest.
    pub puff_script: ParticleScriptRef,
}

/// The point light a fireball keeps in its collision filter word.
fn light(fireball: &Actor) -> LightId {
    LightId(fireball.collision_filter as i32)
}

/// The fireball's entry for the registry.
pub fn entry<W: GargoyleWorld>() -> KindEntry<W> {
    KindEntry {
        data: FIREBALL_DATA,
        info: info::<W>,
    }
}

/// The fireball's descriptor: the hooks of this module.
#[doc(alias = "chlavagargoyle_entrypoint_2")]
pub fn info<W: GargoyleWorld>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(update::<W> as ActorHook<W>),
        on_message: Some(on_message::<W> as MessageHook<W>),
        ..ActorInfo::default()
    }
}

/// A frame of the flight: the fireball bursts when its time is up or when it meets the map.
///
/// # Panics
///
/// If the player is so far away that the squared distance does not fit an `i32` (the console stops
/// there), and as [`burst`].
#[doc(alias = "func_808006EC_chlavagargoyle")]
pub fn update<W: GargoyleWorld>(world: &mut W, actor: ActorIndex) {
    let player_distance = distance_to_player(world.framework(), actor);
    let time = *world.frame_time();
    let previous = world.actors().get(actor).position;
    let mut motion = *local::<W, Motion>(world, actor);
    let burnt_out = time.count_up_to_limit(&mut motion.speed, LIFE);
    if burnt_out {
        *local_mut::<W, Motion>(world, actor) = motion;
        burst(world, actor, &previous);
        return;
    }
    let this = world.actors_mut().get_mut(actor);
    let mut position = lob::step(&mut motion, &previous, this.timer, GRAVITY, time.delta());
    this.position = position;
    let scale = this.scale;
    *local_mut::<W, Motion>(world, actor) = motion;

    flicker(world, actor, &position);
    let data = &world.content().enemies.gargoyle.fireball;
    let (hiss, trails) = (data.hiss, data.trail_scripts);
    world.update_loop_sound(actor, &position, player_distance < HISS_RANGE, hiss);
    let pitch = remap_clamped(player_distance as f32, HISS_RANGE as f32, 0.0, 0.8, 1.1);
    world.set_loop_pitch(actor, pitch);
    if world.frame_masked(1) != 0 {
        for script in trails {
            world.create_from_script(&position, None, scale, 1, script);
        }
    }

    let radius = world.scaled_model_radius(actor);
    let mut normal = Vec3::ZERO;
    let hit = world.map_ray_hit(
        &previous,
        &mut position,
        &mut normal,
        SurfaceFlags::WATER,
        radius,
    );
    world.actors_mut().get_mut(actor).position = position;
    if hit.is_some() {
        let above = Vec3::new(position.x, position.y + LIGHT_RISE, position.z);
        let light = light(world.actors().get(actor));
        world.set_light_position(light, &above);
        let mut way = Vec3::ZERO;
        subtract(&mut way, &position, &previous);
        let mut bounced = Vec3::ZERO;
        reflect(&mut bounced, &way, &normal);
        let anchor = &mut local_mut::<W, Motion>(world, actor).anchor;
        subtract(anchor, &position, &bounced);
        burst(world, actor, &position);
    }
    let this = world.actors_mut().get_mut(actor);
    this.rotation.y += this.target_yaw * time.delta();
    this.rotation.x += this.target_pitch * time.delta();
}

/// Moves the fireball's light to a point, with a little less red and green at random.
#[doc(alias = "func_8080099C_chlavagargoyle")]
pub fn flicker<W: GargoyleWorld>(world: &mut W, actor: ActorIndex, point: &Vec3) {
    let mut colour = world.content().enemies.gargoyle.fireball.light_colour;
    let dimmer = world.next_int_in(0, FLICKER_RANGE);
    let light = light(world.actors().get(actor));
    world.set_light_position(light, point);
    colour.r -= dimmer;
    colour.g -= dimmer;
    world.set_light_colour(light, &colour);
}

/// The message hook; 1 for a message the fireball handles.
///
/// # Panics
///
/// As [`burst`].
#[doc(alias = "func_80800A2C_chlavagargoyle")]
pub fn on_message<W: GargoyleWorld>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    _: i32,
) -> i32 {
    let position = world.actors().get(actor).position;
    match message {
        Message::TOUCHED => {
            let player = world.main_player();
            let touched = world.player_position(player);
            local_mut::<W, Motion>(world, actor).anchor = touched;
            burst(world, actor, &position);
        }
        Message::SHOT => burst(world, actor, &position),
        Message::ACTIVATED => ignite(world, actor, &position),
        _ => return 0,
    }
    1
}

/// The fireball starts at `position`, spinning at random rates, with a light of its own.
fn ignite<W: GargoyleWorld>(world: &mut W, actor: ActorIndex, position: &Vec3) {
    world.actors_mut().get_mut(actor).scale = SCALE;
    let yaw_rate = world.next_float_in(SPIN_MIN, SPIN_MAX);
    let pitch_rate = world.next_float_in(SPIN_MIN, SPIN_MAX);
    let this = world.actors_mut().get_mut(actor);
    this.target_yaw = yaw_rate;
    this.target_pitch = pitch_rate;
    let motion = local_mut::<W, Motion>(world, actor);
    motion.anchor = *position;
    motion.speed = 0.0;

    let radii = LIGHT_RADII.map(|factor| world.scaled_model_radius(actor) * factor);
    let light = world.allocate_light();
    world.actors_mut().get_mut(actor).collision_filter = light.0 as u32;
    world.set_light_flags(light, LIGHT_FLAGS);
    world.set_light_radii(light, radii);
    world.set_light_lit(light, 1);
    world.set_light_position(light, position);
}

/// The fireball bursts at a point: lumps that end in a [`puff`], embers, the explosion's sounds; its
/// light fades out and it goes.
///
/// # Panics
///
/// If the actor has no marker.
#[doc(alias = "func_80800B8C_chlavagargoyle")]
pub fn burst<W: GargoyleWorld>(world: &mut W, actor: ActorIndex, at: &Vec3) {
    let this = world.actors().get(actor);
    let (position, scale) = (this.position, this.scale);
    let light = light(this);
    let marker = this.marker.expect("the fireball has a marker");
    let data = &world.content().enemies.gargoyle.fireball;
    let (lumps, embers) = (data.burst_script, data.embers_script);

    let emitter = world.add_emitter(BURST_COUNT);
    world.set_bounce_hook(emitter, puff::<W> as BounceHook<W>);
    world.run_particle_script(emitter, Some(at), Some(at), scale, lumps);
    world.spawn_particles(emitter, BURST_COUNT);
    world.create_from_script(at, Some(at), scale, EMBER_COUNT, embers);
    play_explosion(world, &position);
    world.stop_loop_sound(actor);
    world.fade_out_light(light, LIGHT_FADE_SECONDS, LIGHT_FADE);
    world.framework_mut().mark_marker_for_deletion(marker);
}

/// The puff of smoke where a lump of the burst has bounced for the last time.
#[doc(alias = "chlavagargoyle_entrypoint_1")]
pub fn puff<W: GargoyleWorld>(world: &mut W, point: &Vec3) {
    let script = world.content().enemies.gargoyle.fireball.puff_script;
    world.create_from_script(point, None, 1.0, 1, script);
}
