//! The potion bottle [Klungo](super) throws (`overlays/ch/klungo/phial.c`) and the sprites it
//! leaves behind.
//!
//! The **phial** aims at the point the player is going to be at, tumbles, and breaks at a wall or
//! when it is shot. The **trail** is an actor of its own, the first phial spawns it: it keeps up to
//! [`TRAIL_CAPACITY`] sprites, of the flight and of the splash, which rise and run through their
//! frames. Once Klungo dismisses it, it goes with its last sprite.
//!
//! | Original | Rust |
//! |---|---|
//! | `chklungophial_entrypoint_0` | [`phial_entry`] |
//! | `chklungophial_entrypoint_1` | [`trail_entry`] |
//! | `func_80800018_chklungophial` | [`first_update`] |
//! | `func_80800204_chklungophial` | [`update`] |
//! | `func_8080038C_chklungophial` | [`on_message`] |
//! | `func_808003C8_chklungophial` | [`shatter`] |
//! | `func_808006B4_chklungophial` | [`impact_surface`] |
//! | `func_80800820_chklungophial` | [`trail_first_update`] |
//! | `func_80800828_chklungophial` | [`trail_update`] |
//! | `func_80800980_chklungophial` | [`trail_on_message`] |
//! | `func_808009BC_chklungophial` | [`trail_draw`] |
//! | `func_80800AEC_chklungophial` | [`add_trail_sprite`] |
//!
//! - **The spawn hook** of the descriptors is the framework's own (`func_80107C2C`); the kinds set
//!   the others.
//! - **The local block is a [`Motion`]**, as the move steps want it; no step of the phial reads the
//!   speed, which holds the time of its flight ([`PhialMotion`]).
//! - **The degrees it tumbles in a second** are in the actor's target angles, crosswise: the yaw's
//!   in the target pitch, the pitch's in the target yaw (`Tumble`).

use super::shared::{KlungoPartsWorld, light_or_none};
use crate::actor_ids::{KLUNGO_PHIAL, KLUNGO_PHIAL_TRAIL};
use crate::interactables::kind_data;
use crate::kind::{
    ActorInfo, KindBlock, KindDataRef, KindEntry, KindState, block, block_mut, local, local_mut,
};
use bt_core::math::angle::{yaw_and_tilt_of_vector, yaw_between_points};
use bt_core::math::color::IntRgb;
use bt_core::math::float::truncate_to_i32;
use bt_core::math::scalar::abs_f32;
use bt_core::math::trig::normalize_degrees;
use bt_core::math::vec3::{
    Vec3, add_assign, add_assign_scaled, add_assign_xz_direction, set_xz_direction,
};
use bt_game_core::actors::framework::animation::playback::AnimationIndex;
use bt_game_core::actors::framework::array::{Actor, ActorIndex};
use bt_game_core::actors::framework::draw::DrawHook;
use bt_game_core::actors::framework::kind::{ActorHook, MessageHook};
use bt_game_core::actors::framework::kit::audio::SoundDesc;
use bt_game_core::actors::framework::kit::find::first_of_id;
use bt_game_core::actors::framework::markers::{HandlersRef, set_collidable};
use bt_game_core::actors::framework::messages::Message;
use bt_game_core::actors::framework::world::{ActorWorld, ParticleScriptRef};
use bt_game_core::subsystems::physics::steps::{Motion, MoveResult, MoveSteps};
use bt_game_core::world::spatial::SurfaceFlags;
use bt_render::gfx::display_list::DisplayList;
use bt_render::lighting::light_list::LightId;
use bt_render::particles::manager::EmitterId;

#[cfg(test)]
mod tests;

/// The overlay's number, and the descriptors of the phial and of its trail
/// (`D_80800C30_chklungophial`, `D_80800C78_chklungophial`).
const OVERLAY: u16 = 317;
pub const PHIAL_DESCRIPTOR: KindDataRef = kind_data(OVERLAY, 0x8080_0C30);
pub const TRAIL_DESCRIPTOR: KindDataRef = kind_data(OVERLAY, 0x8080_0C78);

/// The one state in which the phial flies.
const FLYING: u32 = 1;
/// The anchor of the player it aims at.
const TARGET_ANCHOR: i32 = 5;
/// Half of the gravity, in units per second squared: the upward speed that brings the phial to its
/// target in the time of its flight.
const HALF_GRAVITY: f32 = 400.0;
const GRAVITY: f32 = 800.0;
/// The degrees it tumbles in a second, either way: about the yaw and about the pitch.
const YAW_TUMBLE: (f32, f32) = (250.0, 350.0);
const PITCH_TUMBLE: (f32, f32) = (150.0, 250.0);
/// The seconds until the sound of the throw.
const CUE_TIME: f32 = 0.15;
const LIGHT_RADII: [f32; 2] = [250.0, 600.0];
const LIGHT_FADE: (f32, i32) = (1.5, 2);
/// The velocity step and the wall sweep.
const FLIGHT: MoveSteps = MoveSteps(0x40_0007);
/// How often a frame of the flight leaves a sprite, and the point of the model it leaves it at.
const TRAIL_CHANCE: f32 = 0.6;
const TRAIL_POINT: i32 = 4;
/// The placement value of the trail's actor.
const TRAIL_PLACEMENT: u32 = 0x32;

/// The splash of a broken phial, for one of scale 1: how far behind the bottle and how far below
/// it, and how many drops.
const SPLASH_BACK: f32 = 60.0;
const SPLASH_DROP: f32 = 40.0;
const SPLASH_PARTICLES: i32 = 10;
/// The id that makes a script take an emitter of its own.
const NEW_EMITTER: EmitterId = EmitterId(0);
const DECAL_SCALE: f32 = 0.25;
const PUFF_PARTICLES: i32 = 2;
/// The sprites of the splash: how many, how far around, when the first comes and how long after
/// it the next.
const SPLASH_SPRITES: usize = 6;
const SPLASH_RADII: (f32, f32) = (5.0, 80.0);
const SPLASH_DELAY: f32 = 0.35;
const SPLASH_DELAY_STEPS: (f32, f32) = (0.1, 0.2);
const ANY_ANGLE: (f32, f32) = (0.0, 359.0);

/// The frames the search for the surface goes back and on along the velocity.
const SEARCH_BACK: f32 = -6.0;
const SEARCH_ON: f32 = 3.0;
/// How far a normal that counts as vertical may be off.
const LEVEL_TOLERANCE: f32 = 0.0001;
const LEAST_VERTICAL: f32 = 0.9999;

/// The most sprites a trail keeps.
pub const TRAIL_CAPACITY: usize = 50;
/// The state of a trail that Klungo has dismissed.
const DISMISSED: AnimationIndex = AnimationIndex(2);
const TRAIL_SPRITE: u16 = 0x9CF;
const FRAMES_PER_SECOND: f32 = 15.0;
const LAST_FRAME: f32 = 11.0;
const HOLD_TIMES: (f32, f32) = (0.55, 1.25);
const SPRITE_SCALES: (f32, f32) = (0.85, 1.15);
const RISE_SPEEDS: (f32, f32) = (40.0, 80.0);

/// The ROM content of the phial.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PhialData {
    /// `D_80800CC0_chklungophial`: the light's colour.
    pub light_colour: IntRgb,
    /// `D_80800CCC_chklungophial`: the throw.
    pub throw_sound: SoundDesc,
    /// `D_80800CDC_chklungophial`: the splash of the bottle.
    pub splash: ParticleScriptRef,
    /// `D_80800D18_chklungophial`, `D_80800D50_chklungophial`: the two sounds of the breaking.
    pub break_sounds: [SoundDesc; 2],
    /// `D_80800D28_chklungophial`: the puff of a phial that was shot.
    pub puff: ParticleScriptRef,
    /// `D_80800D6C_chklungophial`: the stain on the surface it hit.
    pub decal: ParticleScriptRef,
    /// `D_80800D90_chklungophial`: the splash at the surface.
    pub impact_splash: ParticleScriptRef,
    /// `D_80800DCC_chklungophial`: the sound of the impact.
    pub impact_sound: SoundDesc,
}

/// The phial's data block 0 (0x14 bytes).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Phial {
    /// +0x00: where it was thrown.
    pub origin: Vec3,
    /// +0x0C: the light, while the phial has it.
    pub light: Option<LightId>,
    /// +0x10: the time until the sound of the throw.
    pub cue_timer: f32,
}

impl KindState for Phial {}

/// A sprite of the trail (0x24 bytes).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TrailSprite {
    /// +0x00: where it is.
    pub position: Vec3,
    /// +0x0C: the time it holds its first frame.
    pub hold: f32,
    /// +0x10: its frame, with the fraction.
    pub frame: f32,
    /// +0x14: the time until it shows.
    pub delay: f32,
    /// +0x18: its size.
    pub scale: f32,
    /// +0x1C: the units it rises in a second.
    pub rise: f32,
    /// +0x20: its roll in degrees.
    pub roll: f32,
}

/// The trail's data block 0 (0x70C bytes): at most [`TRAIL_CAPACITY`] sprites.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct PhialTrail {
    /// The sprites, in the order they came, but for those that took a gone one's place.
    pub sprites: Vec<TrailSprite>,
}

impl KindState for PhialTrail {}

/// The phial's own number in the word of its [`Motion`] that no move step of the phial reads.
pub trait PhialMotion {
    /// The seconds the phial flies until it is where it was aimed (the speed). The phial only reads
    /// it: Klungo writes it when he throws.
    fn flight_time(&mut self) -> &mut f32;
}

impl PhialMotion for Motion {
    fn flight_time(&mut self) -> &mut f32 {
        &mut self.speed
    }
}

/// The degrees the phial turns in a second.
trait Tumble {
    /// About the yaw (the target pitch).
    fn yaw_tumble(&mut self) -> &mut f32;
    /// About the pitch (the target yaw).
    fn pitch_tumble(&mut self) -> &mut f32;
}

impl Tumble for Actor {
    fn yaw_tumble(&mut self) -> &mut f32 {
        &mut self.target_pitch
    }

    fn pitch_tumble(&mut self) -> &mut f32 {
        &mut self.target_yaw
    }
}

fn phial_mut<W: ActorWorld>(world: &mut W, actor: ActorIndex) -> &mut Phial {
    block_mut::<W, Phial>(world, actor, 0)
}

fn trail_mut<W: ActorWorld>(world: &mut W, actor: ActorIndex) -> &mut PhialTrail {
    block_mut::<W, PhialTrail>(world, actor, 0)
}

fn data<W: KlungoPartsWorld>(world: &W) -> PhialData {
    world.content().bosses.klungo_parts.phial
}

/// The actor that keeps the sprites, once there is one.
fn trail_of<W: ActorWorld>(world: &W) -> Option<ActorIndex> {
    let found = first_of_id(world.framework(), i32::from(KLUNGO_PHIAL_TRAIL.0));
    found.map(|(trail, _)| trail)
}

/// A number of a range, with either sign.
fn next_either_way<W: KlungoPartsWorld>(world: &mut W, (low, high): (f32, f32)) -> f32 {
    let direction = if world.chance(0.5) { -1.0 } else { 1.0 };
    direction * world.next_float_in(low, high)
}

/// The first update: the phial takes its velocity from the time of its flight and the point the
/// player is going to be at, its tumble and its light, and sees to it that there is a trail.
#[doc(alias = "func_80800018_chklungophial")]
pub fn first_update<W: KlungoPartsWorld>(world: &mut W, actor: ActorIndex) {
    let player = world.main_player();
    let lead = world.actors().get(actor).timer;
    let target = world.predicted_anchor_position(player, lead, TARGET_ANCHOR);
    let position = world.actors().get(actor).position;
    let motion = local_mut::<W, Motion>(world, actor);
    let flight_time = *motion.flight_time();
    motion.velocity = Vec3::new(
        (target.x - position.x) / flight_time,
        (target.y - position.y) / flight_time,
        (target.z - position.z) / flight_time,
    );
    motion.velocity.y += HALF_GRAVITY * flight_time;
    let yaw_tumble = next_either_way(world, YAW_TUMBLE);
    let pitch_tumble = next_either_way(world, PITCH_TUMBLE);
    let this = world.actors_mut().get_mut(actor);
    *this.yaw_tumble() = yaw_tumble;
    *this.pitch_tumble() = pitch_tumble;
    let light = world.allocate_light();
    *phial_mut(world, actor) = Phial {
        origin: position,
        light: light_or_none(light.0),
        cue_timer: CUE_TIME,
    };
    let colour = data(world).light_colour;
    world.set_light_colour(light, &colour);
    let [inner, outer] = LIGHT_RADII;
    world.set_light_radii_pair(light, inner, outer);
    world.set_light_position(light, &position);
    if trail_of(world).is_none() {
        world.defer_spawn(KLUNGO_PHIAL_TRAIL, &Vec3::ZERO, 0.0, TRAIL_PLACEMENT);
    }
}

/// A frame: the flight, and the end of a phial that left the map.
///
/// # Panics
///
/// If a phial that leaves a sprite has no marker.
#[doc(alias = "func_80800204_chklungophial")]
pub fn update<W: KlungoPartsWorld>(world: &mut W, actor: ActorIndex) {
    let time = *world.frame_time();
    if time.step_timer(&mut phial_mut(world, actor).cue_timer) {
        let position = world.actors().get(actor).position;
        let sound = data(world).throw_sound;
        world.play_one_shot(actor, Some(&position), sound);
    }
    if world.actors().get(actor).territory.kind_state() == FLYING {
        fly(world, actor, time.delta());
    }
    let position = world.actors().get(actor).position;
    if !world.in_map_bounds(&position) {
        world.framework_mut().mark_for_deletion(actor);
        if let Some(light) = phial_mut(world, actor).light.take() {
            world.free_light(light);
        }
    }
    if let Some(light) = phial_mut(world, actor).light {
        world.set_light_position(light, &position);
    }
}

/// Tumbles, falls and moves on; a wall breaks the bottle. Now and then a sprite stays behind.
fn fly<W: KlungoPartsWorld>(world: &mut W, actor: ActorIndex, delta: f32) {
    let trail = trail_of(world);
    let this = world.actors_mut().get_mut(actor);
    this.rotation.y = normalize_degrees(delta * *this.yaw_tumble() + this.rotation.y);
    this.rotation.x = normalize_degrees(delta * *this.pitch_tumble() + this.rotation.x);
    let mut motion = *local::<W, Motion>(world, actor);
    motion.velocity.y -= GRAVITY * delta;
    let moved = world.move_actor(actor, &mut motion, FLIGHT);
    *local_mut::<W, Motion>(world, actor) = motion;
    if moved.any(MoveResult::HIT_WALL) {
        shatter(world, actor, true);
    }
    if world.chance(TRAIL_CHANCE)
        && let Some(trail) = trail
    {
        let marker = world.actors().get(actor).marker;
        let marker = marker.expect("the phial has a marker");
        let point = world.drawn_point_or_position(marker, TRAIL_POINT);
        add_trail_sprite(world, trail, &point, 0.0);
    }
}

/// Answers a shot: the phial breaks in the air.
#[doc(alias = "func_8080038C_chklungophial")]
pub fn on_message<W: KlungoPartsWorld>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    _argument: i32,
) -> i32 {
    if message != Message::SHOT {
        return 0;
    }
    shatter(world, actor, false);
    1
}

/// The phial breaks and is gone: it splashes away from where it was thrown; at a surface it leaves
/// a stain and sprites, in the air only a puff.
#[doc(alias = "func_808003C8_chklungophial")]
pub fn shatter<W: KlungoPartsWorld>(world: &mut W, actor: ActorIndex, by_impact: bool) {
    let data = data(world);
    let mut point = world.model_centre(actor);
    let origin = phial_mut(world, actor).origin;
    let this = world.actors().get(actor);
    let scale = this.scale;
    let mut splash = point;
    let away = yaw_between_points(&this.position, &origin);
    add_assign_xz_direction(&mut splash, away, scale * SPLASH_BACK);
    splash.y -= scale * SPLASH_DROP;
    world.create_from_script(&point, Some(&splash), scale, SPLASH_PARTICLES, data.splash);
    for sound in data.break_sounds {
        world.play_one_shot(actor, Some(&point), sound);
    }
    if by_impact {
        let trail = trail_of(world);
        if let Some((hit, rotation)) = impact_surface(world, actor) {
            point = hit;
            let decal = world.run_particle_script(
                NEW_EMITTER,
                Some(&point),
                None,
                scale * DECAL_SCALE,
                data.decal,
            );
            let [x, y, z] =
                [rotation.x, rotation.y, rotation.z].map(|angle| truncate_to_i32(angle) as i16);
            world.set_initial_rotation(decal, x, y, z);
            world.spawn_particles(decal, 1);
        }
        world.run_particle_script(NEW_EMITTER, Some(&point), None, scale, data.impact_splash);
        world.play_one_shot(actor, Some(&point), data.impact_sound);
        if let Some(trail) = trail {
            add_splash_sprites(world, trail, &point);
        }
    } else {
        world.create_from_script(&point, Some(&point), 1.0, PUFF_PARTICLES, data.puff);
    }
    if let Some(light) = phial_mut(world, actor).light {
        let (duration, flags) = LIGHT_FADE;
        let left = world.fade_out_light(light, duration, flags);
        phial_mut(world, actor).light = light_or_none(left);
    }
    world.framework_mut().mark_for_deletion(actor);
    set_collidable(world, actor, false);
}

/// Sprites around the point of the impact, one after the other.
fn add_splash_sprites<W: KlungoPartsWorld>(world: &mut W, trail: ActorIndex, centre: &Vec3) {
    let mut delay = SPLASH_DELAY;
    for _ in 0..SPLASH_SPRITES {
        let angle = next_in(world, ANY_ANGLE);
        let radius = next_in(world, SPLASH_RADII);
        let mut position = Vec3::ZERO;
        set_xz_direction(&mut position, angle, radius);
        add_assign(&mut position, centre);
        add_trail_sprite(world, trail, &position, delay);
        delay += next_in(world, SPLASH_DELAY_STEPS);
    }
}

fn next_in<W: KlungoPartsWorld>(world: &mut W, (low, high): (f32, f32)) -> f32 {
    world.next_float_in(low, high)
}

/// The surface the phial has met: the point, and the rotation that lays a stain onto it. `None`
/// when there is none on its way, or when its normal has neither a yaw nor is vertical.
#[doc(alias = "func_808006B4_chklungophial")]
pub fn impact_surface<W: KlungoPartsWorld>(
    world: &mut W,
    actor: ActorIndex,
) -> Option<(Vec3, Vec3)> {
    let delta = world.frame_time().delta();
    let velocity = local::<W, Motion>(world, actor).velocity;
    let this = world.actors().get(actor);
    let skip = SurfaceFlags(this.collision_filter);
    let [mut from, mut to] = [this.position; 2];
    add_assign_scaled(&mut from, &velocity, delta * SEARCH_BACK);
    add_assign_scaled(&mut to, &velocity, delta * SEARCH_ON);
    let mut normal = Vec3::ZERO;
    world.segment_hit(&from, &mut to, &mut normal, skip)?;
    if let Some(angles) = yaw_and_tilt_of_vector(&normal) {
        return Some((to, Vec3::new(angles.tilt, angles.yaw, 0.0)));
    }
    let is_vertical = abs_f32(normal.x) < LEVEL_TOLERANCE
        && abs_f32(normal.z) < LEVEL_TOLERANCE
        && abs_f32(normal.y) > LEAST_VERTICAL;
    is_vertical.then_some((to, Vec3::ZERO))
}

/// The trail's first update: nothing to do.
#[doc(alias = "func_80800820_chklungophial")]
pub fn trail_first_update<W: ActorWorld>(_world: &mut W, _actor: ActorIndex) {}

/// A frame of the trail: the sprites that show hold, run through their frames and rise; those at
/// their end go. A dismissed trail goes when it has none left.
#[doc(alias = "func_80800828_chklungophial")]
pub fn trail_update<W: KlungoPartsWorld>(world: &mut W, actor: ActorIndex) {
    let time = *world.frame_time();
    let delta = time.delta();
    let sprites = &mut trail_mut(world, actor).sprites;
    let mut index = 0;
    while let Some(sprite) = sprites.get_mut(index) {
        if time.step_timer_or_expire(&mut sprite.delay) {
            if time.step_timer_or_expire(&mut sprite.hold) {
                sprite.frame += delta * FRAMES_PER_SECOND;
            }
            if sprite.frame > LAST_FRAME {
                // The last sprite takes the place and has its turn next.
                sprites.swap_remove(index);
                continue;
            }
            sprite.position.y += delta * sprite.rise;
        }
        index += 1;
    }
    let is_empty = sprites.is_empty();
    let state = world.actors().get(actor).territory.kind_state();
    if state == DISMISSED.0 && is_empty {
        world.framework_mut().mark_for_deletion(actor);
    }
}

/// Answers Klungo's dismissal.
#[doc(alias = "func_80800980_chklungophial")]
pub fn trail_on_message<W: KlungoPartsWorld>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    _argument: i32,
) -> i32 {
    if message != Message::DISMISS {
        return 0;
    }
    world.start_animation(actor, DISMISSED);
    1
}

/// Draws the sprites whose delay is over, in one batch.
#[doc(alias = "func_808009BC_chklungophial")]
pub fn trail_draw<W: KlungoPartsWorld>(world: &mut W, actor: ActorIndex, list: &mut DisplayList) {
    let this = world.actors_mut().get_mut(actor);
    this.activity.set_drawn_this_frame(true);
    let count = block::<W, PhialTrail>(world, actor, 0).sprites.len();
    if count == 0 {
        return;
    }
    let asset = world.cached_asset(TRAIL_SPRITE);
    world.set_sprite_combine_mode(1);
    world.begin_sprite_batch(list, asset);
    world.set_keep_small(1);
    for index in 0..count {
        let sprite = block::<W, PhialTrail>(world, actor, 0).sprites[index];
        if sprite.delay == 0.0 {
            let scale = Vec3::new(sprite.scale, sprite.scale, sprite.scale);
            world.set_sprite_roll(sprite.roll);
            let frame = truncate_to_i32(sprite.frame);
            world.draw_batched_billboard(list, frame, &sprite.position, &scale, 255);
        }
    }
    world.end_sprite_batch(list);
}

/// Adds a sprite to a trail, which shows after `delay` seconds; whether there was room for it.
#[doc(alias = "func_80800AEC_chklungophial")]
pub fn add_trail_sprite<W: KlungoPartsWorld>(
    world: &mut W,
    trail: ActorIndex,
    position: &Vec3,
    delay: f32,
) -> bool {
    if trail_mut(world, trail).sprites.len() == TRAIL_CAPACITY {
        return false;
    }
    let sprite = TrailSprite {
        position: *position,
        hold: next_in(world, HOLD_TIMES),
        frame: 0.0,
        delay,
        scale: next_in(world, SPRITE_SCALES),
        rise: next_in(world, RISE_SPEEDS),
        roll: next_in(world, ANY_ANGLE),
    };
    trail_mut(world, trail).sprites.push(sprite);
    true
}

fn phial_block() -> KindBlock {
    let mut block = KindBlock::default();
    block.set(Phial::default());
    block
}

fn trail_block() -> KindBlock {
    let mut block = KindBlock::default();
    block.set(PhialTrail::default());
    block
}

/// The phial's descriptor.
pub fn phial_info<W: KlungoPartsWorld>() -> ActorInfo<W> {
    ActorInfo {
        actor_id: KLUNGO_PHIAL,
        update: Some(update::<W> as ActorHook<W>),
        alternative_update: Some(W::follow_path),
        draw: Some(W::set_standard_draw),
        handlers: Some(HandlersRef::DAMAGEABLE),
        data_blocks: [Some(phial_block), None],
        first_update: Some(first_update::<W>),
        on_message: Some(on_message::<W> as MessageHook<W>),
        ..ActorInfo::default()
    }
}

/// The trail's descriptor.
pub fn trail_info<W: KlungoPartsWorld>() -> ActorInfo<W> {
    ActorInfo {
        actor_id: KLUNGO_PHIAL_TRAIL,
        update: Some(trail_update::<W> as ActorHook<W>),
        alternative_update: Some(W::follow_path),
        draw: Some(trail_draw::<W> as DrawHook<W>),
        data_blocks: [Some(trail_block), None],
        first_update: Some(trail_first_update::<W>),
        on_message: Some(trail_on_message::<W> as MessageHook<W>),
        ..ActorInfo::default()
    }
}

/// The registry's entry of the phial: the descriptor and the hooks.
#[doc(alias = "chklungophial_entrypoint_0")]
pub fn phial_entry<W: KlungoPartsWorld>() -> KindEntry<W> {
    KindEntry {
        data: PHIAL_DESCRIPTOR,
        info: phial_info::<W>,
    }
}

/// The registry's entry of the trail: the descriptor and the hooks.
#[doc(alias = "chklungophial_entrypoint_1")]
pub fn trail_entry<W: KlungoPartsWorld>() -> KindEntry<W> {
    KindEntry {
        data: TRAIL_DESCRIPTOR,
        info: trail_info::<W>,
    }
}
