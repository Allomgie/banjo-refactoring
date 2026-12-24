//! The egg shot of the [dragon brothers](super) (`ch/dragonbrothers.c`, actor 0x37A, a sprite): an
//! egg of the player's that a [pod](super::arena_pod) throws on at the dragon. It flies in an arc,
//! with the trail of its type, until it hits the dragon or the arena, or is lost below it.
//!
//! | Original | Rust |
//! |---|---|
//! | `chdragonbrothers_entrypoint_3` | [`entry`] |
//! | `func_8080449C_chdragonbrothers` | [`first_update`] |
//! | `func_80804610_chdragonbrothers` | [`advance_frame`] |
//! | `func_808046CC_chdragonbrothers` | [`leave_trail`] |
//! | `func_808048A4_chdragonbrothers` | [`on_remove`] |
//! | `func_808048AC_chdragonbrothers` | [`hit_dragon`] |
//! | `func_808049D4_chdragonbrothers` | [`burst`] |
//! | `func_80804AA4_chdragonbrothers` | [`update`] |
//! | `func_80804C6C_chdragonbrothers` | [`on_message`] |
//! | `func_80804C90_chdragonbrothers` | [`draw`] |
//!
//! \[O1\] The spin is random only until the first frame of the flight: from then on the original
//! stores the egg's position in its words each frame, and adds that to the rotation. The product
//! with the frame's time goes into a vector it never reads (dropped, O5), as does the sum of
//! position and velocity on a hit.

use super::shared::{
    DragonPartsServices, dragon_of, join_dragon, partner, random_spin, spin, take_brother_from_map,
};
use super::{OVERLAY, dragon_mut, marker, messages, pods_open, position, state};
use crate::interactables::kind_data;
use crate::kind::{
    ActorInfo, KindBlock, KindDataRef, KindEntry, KindState, block, block_mut, local, local_mut,
};
use bt_core::math::float::truncate_to_i32;
use bt_core::math::scalar::{fmod, remap_clamped};
use bt_core::math::vec3::{Vec3, add, add_assign, scale_into, set_direction_from_angles};
use bt_game_core::actors::framework::animation::playback::AnimationIndex;
use bt_game_core::actors::framework::array::ActorIndex;
use bt_game_core::actors::framework::deferred::marker_word;
use bt_game_core::actors::framework::kind::ActorId;
use bt_game_core::actors::framework::kit::audio::SoundDesc;
use bt_game_core::actors::framework::markers::set_collidable;
use bt_game_core::actors::framework::messages::{Message, send_to_marker};
use bt_game_core::actors::framework::world::{ActorWorld, ParticleScriptRef};
use bt_game_core::subsystems::physics::steps::Motion;
use bt_game_core::world::spatial::SurfaceFlags;
use bt_render::gfx::display_list::DisplayList;
use bt_render::particles::manager::EmitterId;

/// The actor id the egg shots are registered under.
pub const EGG_SHOT: ActorId = ActorId(0x37A);
/// Where the descriptor lies: `D_80805A08_chdragonbrothers`.
pub const EGG_SHOT_DATA: KindDataRef = kind_data(OVERLAY, 0x8080_5A08);

/// The only state in which it flies.
const FLYING: AnimationIndex = AnimationIndex(1);

/// The types of the player's eggs, as the egg shot keeps them, that it treats on their own.
mod egg_types {
    pub const BLUE: u32 = 1;
    pub const FIRE: u32 = 2;
    pub const ICE: u32 = 3;
    pub const GRENADE: u32 = 4;
    pub const CLOCKWORK: u32 = 5;
    pub const GOLDEN: u32 = 7;
}

/// The speed it leaves the pod with, in units per second, and what its climb loses in a frame.
const SPEED: f32 = 2500.0;
const FALL: f32 = 25.0;
/// The first part of the flight, in seconds, in which it hits nothing: it leaves the pod.
const HARMLESS_TIME: f32 = 0.5;
const SCALE: f32 = 1.5;
/// The radius it hits the dragon with.
const RADIUS: f32 = 90.0;
/// The height below which it is lost.
const LOST_BELOW: f32 = -1000.0;
/// The sprite's frames in a second.
const FRAME_RATE: f32 = 30.0;
/// The seconds between two puffs of the trail: they grow from the first to the second in the time.
const TRAIL_INTERVALS: [f32; 2] = [0.0333, 0.1];
const TRAIL_THINS_FOR: f32 = 2.0;
/// The flag of the trail's emitters.
const TRAIL_FLAGS: u32 = 0x200;
/// The channel category of the grenade egg's blast, whatever surrounds the listener.
const BLAST_CATEGORY: usize = 6;
const UNAFFECTED: i32 = -1;

/// The egg shot's data block.
const EGG_BLOCK: usize = 0;

/// The ROM content of the egg shot.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct EggShotData {
    /// The sprite of each type of egg (`D_808058F0`).
    pub sprites: [u16; 8],
    /// It hits the dragon (`D_80805900`).
    pub hit_sound: SoundDesc,
    /// The grenade egg's blast: the particles (`D_80805918`, `D_80805960`, `D_808059A8`) and the
    /// sound (`D_808059D8`).
    pub blast: [ParticleScriptRef; 3],
    pub blast_sound: SoundDesc,
    /// The loop of a flying fire egg (`D_808059EC`).
    pub fire_sound: SoundDesc,
}

/// The egg shot's data block 0 (0x14 bytes).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct EggShot {
    /// Never read or written.
    pub unused_0: i32,
    /// Where the sprite's animation is, in frames.
    pub frame_position: f32,
    /// The seconds since it was thrown.
    pub age: f32,
    pub frame_count: i32,
    /// The time to the next puff of the trail.
    pub trail_timer: f32,
}

impl KindState for EggShot {}

/// The egg shot's descriptor.
pub fn info<W: DragonPartsServices>() -> ActorInfo<W> {
    ActorInfo {
        actor_id: EGG_SHOT,
        update: Some(update::<W>),
        alternative_update: Some(|world, actor| world.follow_path(actor)),
        draw: Some(draw::<W>),
        on_remove: Some(on_remove::<W>),
        first_update: Some(first_update::<W>),
        on_message: Some(on_message::<W>),
        data_blocks: [Some(egg_block), None],
        ..ActorInfo::default()
    }
}

/// The registry's entry of the egg shots.
#[doc(alias = "chdragonbrothers_entrypoint_3")]
pub fn entry<W: DragonPartsServices>() -> KindEntry<W> {
    KindEntry {
        data: EGG_SHOT_DATA,
        info: info::<W>,
    }
}

/// The egg shot's block 0, made when the actor is.
fn egg_block() -> KindBlock {
    let mut block = KindBlock::default();
    block.set(EggShot::default());
    block
}

fn egg_mut<W: ActorWorld>(world: &mut W, actor: ActorIndex) -> &mut EggShot {
    block_mut(world, actor, EGG_BLOCK)
}

/// The type of the egg that the pod has thrown on.
fn egg_type<W: ActorWorld>(world: &W, actor: ActorIndex) -> u32 {
    world.actors().get(actor).presentation.kind_index()
}

/// The egg leaves its pod, as the sprite of its type.
#[doc(alias = "func_8080449C_chdragonbrothers")]
pub fn first_update<W: DragonPartsServices>(world: &mut W, actor: ActorIndex) {
    let this = world.actors_mut().get_mut(actor);
    this.timer = HARMLESS_TIME;
    let rotation = this.rotation;
    let motion = local_mut::<W, Motion>(world, actor);
    set_direction_from_angles(&mut motion.velocity, &rotation, SPEED);
    set_collidable(world, actor, true);
    let marker = marker(world, actor);
    let packed = &mut world.markers_mut().get_mut(marker).packed;
    packed.set_touches_triggers(true);
    let dragon = join_dragon(world, actor);
    take_brother_from_map(world, actor);

    let sprites = world.content().bosses.dragon_brothers.egg_shot.sprites;
    let sprite = sprites[egg_type(world, actor) as usize];
    world.markers_mut().get_mut(marker).model = sprite;
    let random = random_spin(world);
    *spin(local_mut(world, actor)) = random;
    let frame_count = world.sprite_frame_count(marker);
    let egg = egg_mut(world, actor);
    egg.frame_position = 0.0;
    egg.frame_count = frame_count;
    let this = world.actors_mut().get_mut(actor);
    this.lifecycle.set_kind_latch(true);
    this.scale = SCALE;
    let flying = &mut dragon_mut(world, dragon).eggs_in_flight;
    *flying = flying.wrapping_add(1);
}

/// The egg is no longer on its way to the dragon.
fn end_flight<W: ActorWorld>(world: &mut W, actor: ActorIndex) {
    let this = world.actors_mut().get_mut(actor);
    this.lifecycle.set_kind_latch(false);
    let dragon = dragon_of(world, actor);
    let flying = &mut dragon_mut(world, dragon).eggs_in_flight;
    *flying = flying.wrapping_sub(1);
}

/// Shows the sprite's next frame.
///
/// # Panics
///
/// If the sprite has no frames, or the egg's marker no prop.
#[doc(alias = "func_80804610_chdragonbrothers")]
pub fn advance_frame<W: DragonPartsServices>(world: &mut W, actor: ActorIndex) {
    let advance = world.frame_delta() * FRAME_RATE;
    let egg = egg_mut(world, actor);
    egg.frame_position = fmod(advance + egg.frame_position, egg.frame_count as f32);
    let frame = truncate_to_i32(egg.frame_position) % egg.frame_count;
    let marker = marker(world, actor);
    let prop = world.markers().get(marker).prop;
    let prop = prop.expect("the egg shot's marker has a prop");
    world
        .framework_mut()
        .props
        .update_prop(prop, |prop| prop.flags.set_frame(frame as u16));
}

/// Leaves the puffs of the trail that are due, and in every other frame a fire egg's flame.
#[doc(alias = "func_808046CC_chdragonbrothers")]
pub fn leave_trail<W: DragonPartsServices>(world: &mut W, actor: ActorIndex) {
    let delta = world.frame_delta();
    let egg = egg_mut(world, actor);
    egg.trail_timer -= delta;
    let [first, last] = TRAIL_INTERVALS;
    let interval = remap_clamped(egg.age, 0.0, TRAIL_THINS_FOR, first, last);
    while block::<W, EggShot>(world, actor, EGG_BLOCK).trail_timer <= 0.0 {
        egg_mut(world, actor).trail_timer += interval;
        let emitter = puff(world, actor);
        if emitter != EmitterId::default() {
            world.set_emitter_flags(emitter, TRAIL_FLAGS);
        }
    }
    if egg_type(world, actor) == egg_types::FIRE && world.frame_masked(1) == 0 {
        let this = world.actors().get(actor);
        let (position, scale) = (this.position, this.scale);
        world.spawn_fire_egg_flame(&position, scale);
    }
}

/// A puff of the trail, by the egg's type; its emitter, or none.
fn puff<W: DragonPartsServices>(world: &mut W, actor: ActorIndex) -> EmitterId {
    let this = world.actors().get(actor);
    let (position, scale) = (this.position, this.scale);
    let velocity = local::<W, Motion>(world, actor).velocity;
    match egg_type(world, actor) {
        egg_types::BLUE | egg_types::ICE | egg_types::CLOCKWORK => {
            if world.next_unit() < 0.5 {
                world.spawn_egg_trail_slot11(&position, scale)
            } else {
                world.spawn_egg_trail_slot12(&position, scale)
            }
        }
        egg_types::GOLDEN => {
            let mut half = Vec3::default();
            scale_into(&mut half, &velocity, 0.5);
            world.spawn_golden_egg_trail(&position, scale, &half)
        }
        egg_types::GRENADE => world.spawn_egg_smoke(&position, Some(&velocity), scale),
        _ => EmitterId::default(),
    }
}

/// The removal: nothing to do.
#[doc(alias = "func_808048A4_chdragonbrothers")]
pub fn on_remove<W: ActorWorld>(_world: &mut W, _actor: ActorIndex) {}

/// Whether the egg hits the dragon: then it bursts. A dragon that can be hurt is told, and gives
/// the pod's egg back itself; from another one the egg is taken off here.
#[doc(alias = "func_808048AC_chdragonbrothers")]
pub fn hit_dragon<W: DragonPartsServices>(world: &mut W, actor: ActorIndex) -> bool {
    let target = partner(world, actor);
    let position = position(world, actor);
    if world.sphere_hits_model(target, &position, RADIUS, &mut Vec3::default(), 0) == 0 {
        return false;
    }
    burst(world, actor);
    end_flight(world, actor);
    let sound = world.content().bosses.dragon_brothers.egg_shot.hit_sound;
    world.play_one_shot(actor, Some(&position), sound);
    world.framework_mut().mark_for_deletion(actor);

    let dragon = dragon_of(world, actor);
    if pods_open(world, dragon) {
        let egg = marker_word(marker(world, actor)).cast_signed();
        send_to_marker(world, target, messages::EGG_HIT, egg);
    } else {
        let pod = world.actors().get(actor).behaviour.placement_value() as usize;
        let eggs = &mut dragon_mut(world, dragon).eggs_at_pod[pod];
        if *eggs > 0 {
            *eggs -= 1;
        }
    }
    true
}

/// The egg bursts: a grenade egg with its blast, the others with the burst of their type.
#[doc(alias = "func_808049D4_chdragonbrothers")]
pub fn burst<W: DragonPartsServices>(world: &mut W, actor: ActorIndex) {
    let this = world.actors().get(actor);
    let (position, scale) = (this.position, this.scale);
    let egg_type = egg_type(world, actor);
    if egg_type != egg_types::GRENADE {
        world.spawn_egg_burst(egg_type.cast_signed(), &position, scale);
        return;
    }
    let EggShotData {
        blast, blast_sound, ..
    } = world.content().bosses.dragon_brothers.egg_shot;
    for script in blast {
        world.run_particle_script(EmitterId::default(), Some(&position), None, scale, script);
    }
    world.play_in_channel(BLAST_CATEGORY, UNAFFECTED, &position, blast_sound);
}

/// A frame of the flight.
#[doc(alias = "func_80804AA4_chdragonbrothers")]
pub fn update<W: DragonPartsServices>(world: &mut W, actor: ActorIndex) {
    let delta = world.frame_delta();
    egg_mut(world, actor).age += delta;
    if state(world, actor) != FLYING {
        return;
    }
    if world.actors().get(actor).timer <= 0.0 && hit_dragon(world, actor) {
        return;
    }
    fly(world, actor, delta);
    advance_frame(world, actor);
    leave_trail(world, actor);
    let position = position(world, actor);
    if egg_type(world, actor) == egg_types::FIRE {
        let sound = world.content().bosses.dragon_brothers.egg_shot.fire_sound;
        world.update_loop_sound(actor, &position, true, sound);
    }
    if position.y < LOST_BELOW {
        end_flight(world, actor);
        let this = world.actors_mut().get_mut(actor);
        this.start_fade_out_and_delete();
    }
}

/// Moves the egg on along its arc. Once it is clear of the pod it bursts on what it hits.
fn fly<W: DragonPartsServices>(world: &mut W, actor: ActorIndex, delta: f32) {
    let start = position(world, actor);
    let motion = local_mut::<W, Motion>(world, actor);
    *spin(motion) = start;
    let mut step = Vec3::default();
    scale_into(&mut step, &motion.velocity, delta);
    motion.velocity.y -= FALL;
    let mut next = Vec3::default();
    add(&mut next, &start, &step);

    let timer = &mut world.actors_mut().get_mut(actor).timer;
    if *timer > 0.0 {
        *timer -= delta;
    } else if world
        .segment_hit(&start, &mut next, &mut Vec3::default(), SurfaceFlags::WATER)
        .is_some()
    {
        burst(world, actor);
        world.framework_mut().mark_for_deletion(actor);
    }
    let this = world.actors_mut().get_mut(actor);
    this.position = next;
    add_assign(&mut this.rotation, &start);
}

/// Takes note of an explosion; no other message concerns it.
#[doc(alias = "func_80804C6C_chdragonbrothers")]
pub fn on_message<W: ActorWorld>(
    _world: &mut W,
    _actor: ActorIndex,
    message: Message,
    _argument: i32,
) -> i32 {
    i32::from(message == Message::SKELETON_EXPLODED)
}

/// Draws the egg's sprite, however far it is.
#[doc(alias = "func_80804C90_chdragonbrothers")]
pub fn draw<W: DragonPartsServices>(world: &mut W, actor: ActorIndex, list: &mut DisplayList) {
    world.set_keep_small(1);
    world.draw_billboard(actor, list);
}

#[cfg(test)]
mod tests;
