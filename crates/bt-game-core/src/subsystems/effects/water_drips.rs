//! `subsystems::effects::water_drips` (TU `overlays/ch/drips.c`, overlay `chdrips`; plan
//! `4d/l5/ambient_kinds.md`, F28 to F33): the water drips (actor 0x371), an ambient emitter that, at
//! random intervals, releases a drop from one of its drip points; where it lands it makes a ripple and a
//! sound in water, or a small splash and a sound on the floor.
//!
//! | Original | Item |
//! |---|---|
//! | `chdrips_entrypoint_0`, `D_80800610_chdrips` | [`water_drips_entry`] |
//! | `chdrips_entrypoint_1` | [`drip_into_water`] |
//! | `chdrips_entrypoint_2` | [`drip_onto_ground`] |
//! | `func_80800260_chdrips` | [`release_drip`] |
//! | `func_80800394_chdrips` | [`place_drip_points`] |
//! | `func_808005CC_chdrips` | [`free_drip_points`] |
//!
//! - **\[D\]** The descriptor's data is initialised data of the build; [`water_drips_entry`] sets the
//!   actor id and the update, removal and first update hooks.
//! - **\[D\]** The landing callbacks are [`LandingHook`](super::ambient_kit::LandingHook)s and drop the first argument the original
//!   declares and never reads. `func_80800260_chdrips` and `func_808005CC_chdrips` are K&R.
//! - **\[D\]** The hooks are `pub` so that the oracle's adapters reach them.
//! - **\[G\]** A kind value past the drip points (the original reads beside the block) panics "drip point
//!   outside the block".

use super::ambient_kit::{AmbientBounds, AmbientScript, DripPoint};
use crate::actors::framework::array::ActorIndex;
use crate::actors::framework::kind::{ActorId, ActorInfo};
use bt_core::math::float::{truncate_to_i32, truncate_to_u32};
use bt_core::math::vec3::{Vec3, add_assign, set_xz_direction};

/// The water drips' actor id.
pub const WATER_DRIPS: ActorId = ActorId(0x371);
/// The scale of the chance per frame from the actor's yaw.
const CHANCE_FIRST: f32 = 0.333;
/// The second scale (a degree in turns).
const CHANCE_SECOND: f32 = 0.002_777_777_8;
/// The pitches of the landing sounds: 1 up to 1.4 (before the 1023 scale).
const PITCH_LOW: f32 = 1.0;
/// See [`PITCH_LOW`].
const PITCH_HIGH: f32 = 1.4;
/// The scale of a pitch (ten bits).
const PITCH_SCALE: f32 = 1023.0;
/// The bits a pitch is shifted up in the sound word.
const PITCH_SHIFT: u32 = 21;
/// The sound of a drop in water.
const WATER_SOUND: u32 = 0xBBD53;
/// The sound of a drop on the floor.
const GROUND_SOUND: u32 = 0xBBD52;
/// The volume word of both sounds.
const VOLUME_WORD: u32 = 0x05DC_012C;
/// The splash's emitter size.
const SPLASH_CAPACITY: i32 = 5;
/// The splash's box of velocities: half an edge.
const SPLASH_HALF: i16 = 50;
/// The drops' emitter size.
const DROP_CAPACITY: i32 = 1;
/// The most drip points an instance number below this asks for (the lowest the original keeps).
const MIN_INSTANCE: u32 = 51;
/// The number of points an actor with a small instance number gets, before the 50 are taken off.
const DEFAULT_COUNT: u32 = 60;
/// What is taken off the instance number to make the number of points.
const COUNT_OFFSET: u32 = 50;
/// The largest angle of a point's direction.
const MAX_ANGLE: f32 = 359.0;
/// The depth the floor and the water are searched to.
const SEARCH_DEPTH: f32 = -5000.0;
/// How far below the floor the water is when there is none found.
const NO_WATER_DROP: f32 = 50.0;

/// F28. The water drips' descriptor.
#[doc(alias = "chdrips_entrypoint_0")]
pub fn water_drips_entry<W: AmbientBounds>() -> ActorInfo<W> {
    ActorInfo {
        actor_id: WATER_DRIPS,
        update: Some(release_drip::<W>),
        on_remove: Some(free_drip_points::<W>),
        first_update: Some(place_drip_points::<W>),
        ..ActorInfo::default()
    }
}

/// A random pitch of a landing sound, as it goes into the sound word.
fn drip_pitch<W: AmbientBounds>(world: &mut W) -> u32 {
    let scaled = world.random_float(PITCH_LOW, PITCH_HIGH) * PITCH_SCALE;
    u32::from(truncate_to_u32(scaled) as u16)
}

/// The sound word of a pitch and a sound.
fn sound_word(pitch: u32, sound: u32) -> u32 {
    (pitch << PITCH_SHIFT).wrapping_add(sound)
}

/// F29. The callback of a drop that lands in water: its sound at the position with a random pitch, and
/// a ripple of the size 0.
///
/// # Panics
///
/// If the pitch does not fit a `u32` (the console stops at the conversion).
#[doc(alias = "chdrips_entrypoint_1")]
pub fn drip_into_water<W: AmbientBounds>(world: &mut W, position: &Vec3) {
    let pitch = drip_pitch(world);
    world.play_packed_sound(sound_word(pitch, WATER_SOUND), position, VOLUME_WORD);
    world.spawn_ripple(0, position);
}

/// F30. The callback of a drop that lands on the floor: a small splash (a new emitter of 5, a box of
/// velocities, the floor at the position's height, the script run there) and the floor's sound with a
/// random pitch.
///
/// # Panics
///
/// If the height does not fit an `i32` or the pitch a `u32` (the console stops at the conversion).
#[doc(alias = "chdrips_entrypoint_2")]
pub fn drip_onto_ground<W: AmbientBounds>(world: &mut W, position: &Vec3) {
    let emitter = world.add_emitter(SPLASH_CAPACITY);
    world.set_emitter_box_range(
        emitter,
        [-SPLASH_HALF, 0, -SPLASH_HALF],
        [SPLASH_HALF, 0, SPLASH_HALF],
    );
    world.set_emitter_min_y(emitter, truncate_to_i32(position.y) as i16);
    world.run_script(
        Some(emitter),
        position,
        None,
        1.0,
        AmbientScript::DripSplash,
    );
    let pitch = drip_pitch(world);
    world.play_packed_sound(sound_word(pitch, GROUND_SOUND), position, VOLUME_WORD);
}

/// F31. The update: with a chance that grows with the actor's yaw (zero to one over a turn, a third of
/// it) a drop is released from the point the kind value names (a new emitter of 1 with the landing
/// callback of the point, its floor at the point's landing height, the script run at the point, one
/// particle); the kind value then names a random point.
///
/// # Panics
///
/// If the kind value names no point of the block, or the landing height does not fit an `i32`.
#[doc(alias = "func_80800260_chdrips")]
pub fn release_drip<W: AmbientBounds>(world: &mut W, actor: ActorIndex) {
    let yaw = world.actors().get(actor).rotation.y;
    let probability = (yaw * CHANCE_FIRST) * CHANCE_SECOND;
    if !world.chance(probability) {
        return;
    }
    let index = world.actors().get(actor).ids.kind_value() as usize;
    let point = world
        .drip_point(actor, index)
        .expect("drip point outside the block");
    let emitter = world.add_emitter(DROP_CAPACITY);
    if point.in_water {
        world.set_landing_hook(emitter, drip_into_water::<W>);
    } else {
        world.set_landing_hook(emitter, drip_onto_ground::<W>);
    }
    world.set_emitter_min_y(emitter, truncate_to_i32(point.landing_y) as i16);
    world.run_script(
        Some(emitter),
        &point.position,
        None,
        1.0,
        AmbientScript::DripRelease,
    );
    world.spawn_particles(emitter, 1);
    let count = world.actors().get(actor).behaviour.instance_number();
    let next = world.random_int(0, count as i32);
    world
        .actors_mut()
        .get_mut(actor)
        .ids
        .set_kind_value(next as u32);
}

/// F32. The first update: an actor without a territory is removed. The instance number is the number
/// of drip points plus 50 (60 below 51); it is stored less 50. The block gets that many points, each a
/// random spot within a random volume of the territory, its landing height the floor below it (the
/// volume's height where there is none) and the water surface (50 below the landing where there is
/// none); a landing below the water is the water, in water.
///
/// # Panics
///
/// None of its own; the territory and the probes are the world's.
#[doc(alias = "func_80800394_chdrips")]
pub fn place_drip_points<W: AmbientBounds>(world: &mut W, actor: ActorIndex) {
    let this = world.actors().get(actor);
    if !this.territory.has_territory() {
        world.remove_actor_of_marker(actor);
        return;
    }
    let group = this.territory.territory_group();
    let mut count = this.behaviour.instance_number();
    if count < MIN_INSTANCE {
        count = DEFAULT_COUNT;
    }
    count -= COUNT_OFFSET;
    world
        .actors_mut()
        .get_mut(actor)
        .behaviour
        .set_placement_value(count);
    world.resize_drip_points(actor, count as usize);
    let volumes = world.territory_volume_count(group) as i32;
    for index in 0..count as usize {
        let node_index = world.random_int(0, volumes);
        let node = world.territory_volume(group, node_index);
        let angle = world.random_float(0.0, MAX_ANGLE);
        let distance = world.random_float(0.0, f32::from(node.whole_radius));
        let mut position = Vec3::ZERO;
        set_xz_direction(&mut position, angle, distance);
        add_assign(&mut position, &node.centre);
        let mut point = DripPoint {
            position,
            ..DripPoint::default()
        };
        world.set_drip_point(actor, index, &point);
        let floor = world.floor_below(&position, 0.0, SEARCH_DEPTH);
        point.landing_y = if floor.found {
            floor.height
        } else {
            node.centre.y
        };
        let surface = world.water_surface(&position, 0.0, SEARCH_DEPTH);
        let water = if surface.found {
            surface.height
        } else {
            point.landing_y - NO_WATER_DROP
        };
        if point.landing_y < water {
            point.landing_y = water;
            point.in_water = true;
        }
        world.set_drip_point(actor, index, &point);
    }
}

/// F33. The removal: the block of drip points is freed.
#[doc(alias = "func_808005CC_chdrips")]
pub fn free_drip_points<W: AmbientBounds>(world: &mut W, actor: ActorIndex) {
    world.resize_drip_points(actor, 0);
}
