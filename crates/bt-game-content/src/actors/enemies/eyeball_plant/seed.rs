//! The seed an [eyeball plant](super) spits (`overlays/ch/fantasy/eyeball.c`, the second half): it
//! flies an arc to where the player will be, then falls; it hums, spins, leaves a trail and bursts
//! on the map, on the player, when it is struck and when its time is up.
//!
//! | Original | Rust |
//! |---|---|
//! | `chfantasyeyeball_entrypoint_1` | [`info`] |
//! | `func_8080182C_chfantasyeyeball` | [`update`] |
//! | `func_80801A50_chfantasyeyeball` | [`on_message`] |
//! | `func_80801BC4_chfantasyeyeball` | [`burst`] |
//!
//! The local block is `Motion` as [`lob`] uses it. The actor's target yaw and pitch are the rates
//! it spins at, in degrees per second.

use super::{
    DEBRIS_ASSETS, DEBRIS_COUNT, EyeballPlantWorld, FIRST_DEBRIS_ASSET, NEAR_DISTANCES, OVERLAY,
    dress_pieces, lob, mark_marker_for_deletion, prepare_draw,
};
use crate::interactables::kind_data;
use crate::kind::{ActorInfo, KindDataRef, KindEntry, local, local_mut};
use bt_core::math::vec3::{Vec3, reflect, subtract};
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::deferred::word_marker;
use bt_game_core::actors::framework::kind::{ActorHook, ActorId, MessageHook};
use bt_game_core::actors::framework::messages::Message;
use bt_game_core::subsystems::physics::steps::Motion;
use bt_game_core::world::spatial::SurfaceFlags;
use bt_render::particles::manager::EmitterId;

/// The descriptor of the seed (`D_80802008_chfantasyeyeball`).
pub const SEED_DATA: KindDataRef = kind_data(OVERLAY, 0x8080_2008);
/// The seed's actor id.
pub const SEED: ActorId = ActorId(0x483);

/// The seconds after which a seed bursts at the latest, and its fall in units per second².
const LIFE: f32 = 5.0;
const GRAVITY: f32 = 2000.0;
/// Its radius for a scale of 1.
const RADIUS: f32 = 33.0;
/// The bounds of its spin in degrees per second.
const SPIN_MIN: f32 = 180.0;
const SPIN_MAX: f32 = 360.0;
/// How many of the debris' assets the trail draws from.
const TRAIL_ASSETS: i32 = 9;
/// The sound of a burst.
const BURST_SOUND: i32 = 0x7FFF_441F;

/// The seed's entry for the registry.
pub fn entry<W: EyeballPlantWorld>() -> KindEntry<W> {
    KindEntry {
        data: SEED_DATA,
        info: info::<W>,
    }
}

/// The seed's descriptor: the hooks of this module.
#[doc(alias = "chfantasyeyeball_entrypoint_1")]
pub fn info<W: EyeballPlantWorld>() -> ActorInfo<W> {
    ActorInfo {
        update: Some(update::<W> as ActorHook<W>),
        on_message: Some(on_message::<W> as MessageHook<W>),
        ..ActorInfo::default()
    }
}

/// A frame of the flight: the seed bursts when its time is up or when it meets the map.
#[doc(alias = "func_8080182C_chfantasyeyeball")]
pub fn update<W: EyeballPlantWorld>(world: &mut W, actor: ActorIndex) {
    let time = *world.frame_time();
    let mut motion = *local::<W, Motion>(world, actor);
    if time.count_up_to_limit(&mut motion.speed, LIFE) {
        *local_mut::<W, Motion>(world, actor) = motion;
        burst(world, actor, None);
        return;
    }
    let this = world.actors_mut().get_mut(actor);
    let previous = this.position;
    let mut position = lob::step(&mut motion, &previous, this.timer, GRAVITY, time.delta());
    let radius = this.scale * RADIUS;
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
        let mut way = Vec3::ZERO;
        subtract(&mut way, &position, &previous);
        let mut bounced = Vec3::ZERO;
        reflect(&mut bounced, &way, &normal);
        subtract(&mut motion.anchor, &position, &bounced);
        *local_mut::<W, Motion>(world, actor) = motion;
        burst(world, actor, Some(&motion.anchor));
        return;
    }
    *local_mut::<W, Motion>(world, actor) = motion;

    let data = &world.content().enemies.eyeball_plant;
    let (hum, trail) = (data.hum, data.trail_script);
    world.update_loop_sound(actor, &position, true, hum);
    let emitter = world.add_emitter(1);
    let asset = FIRST_DEBRIS_ASSET + world.next_int_in(0, TRAIL_ASSETS) as u16;
    world.set_asset(emitter, asset);
    world.run_particle_script(emitter, Some(&position), None, 1.0, trail);
    let this = world.actors_mut().get_mut(actor);
    this.rotation.x += this.target_pitch * time.delta();
    this.rotation.y += this.target_yaw * time.delta();
}

/// The message hook; 1 for a message the seed handles.
///
/// # Panics
///
/// If it is struck by no marker, if the message of its pieces names no exploder, and if the actor
/// has no marker then.
#[doc(alias = "func_80801A50_chfantasyeyeball")]
pub fn on_message<W: EyeballPlantWorld>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    argument: i32,
) -> i32 {
    match message {
        Message::TOUCHED => {
            let player = world.main_player();
            let touched = world.player_position(player);
            burst(world, actor, Some(&touched));
        }
        Message::STRUCK => {
            let striker = word_marker(argument as u32).expect("eyeball seed: struck by no marker");
            let at = world.markers().get(striker).has_actor().then(|| {
                let striker = world.actors().of_marker(world.markers(), striker);
                world.actors().get(striker).position
            });
            burst(world, actor, at.as_ref());
        }
        Message::SKELETON_EXPLODED => {
            dress_pieces(world);
            mark_marker_for_deletion(world, actor);
        }
        Message::PRE_DRAW => prepare_draw(world, actor),
        Message::ACTIVATED => {
            let yaw_rate = world.next_float_in(SPIN_MIN, SPIN_MAX);
            let pitch_rate = world.next_float_in(SPIN_MIN, SPIN_MAX);
            let this = world.actors_mut().get_mut(actor);
            this.target_yaw = yaw_rate;
            this.target_pitch = pitch_rate;
            let position = this.position;
            let motion = local_mut::<W, Motion>(world, actor);
            motion.anchor = position;
            motion.speed = 0.0;
        }
        _ => return 0,
    }
    1
}

/// The seed bursts into bits that fly from it by way of a point, its own place for none.
#[doc(alias = "func_80801BC4_chfantasyeyeball")]
pub fn burst<W: EyeballPlantWorld>(world: &mut W, actor: ActorIndex, at: Option<&Vec3>) {
    let position = world.actors().get(actor).position;
    let at = at.unwrap_or(&position);
    let script = world.content().enemies.eyeball_plant.debris_script;
    for n in 0..DEBRIS_ASSETS {
        let none = EmitterId::default();
        let emitter = world.run_particle_script(none, Some(&position), Some(at), 1.0, script);
        world.set_asset(emitter, FIRST_DEBRIS_ASSET + n);
        world.spawn_particles(emitter, DEBRIS_COUNT);
    }
    world.explode_skeleton_at(actor, at);
    world.play_packed_positional_sound(BURST_SOUND, &position, NEAR_DISTANCES);
}
