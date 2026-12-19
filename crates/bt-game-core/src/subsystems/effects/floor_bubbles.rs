//! `subsystems::effects::floor_bubbles` (TU `overlays/ch/floorbubbles.c`, overlay `chfloorbubbles`; plan
//! `4d/l5/ambient_kinds.md`, F15 to F18): the floor bubbles (actor 0x2AF), an ambient emitter that
//! releases bubbles from ten random floor points under water.
//!
//! | Original | Item |
//! |---|---|
//! | `chfloorbubbles_entrypoint_0`, `D_808002CC_chfloorbubbles` | [`floor_bubbles_entry`] |
//! | `func_80800000_chfloorbubbles` | [`release_floor_bubbles`] |
//! | `func_8080010C_chfloorbubbles` | [`place_floor_points`] |
//! | `func_80800244_chfloorbubbles` | [`floor_bubbles_on_remove`] |
//!
//! - **\[D\]** The descriptor's data is initialised data of the build; [`floor_bubbles_entry`] sets the
//!   actor id and the update, removal and first update hooks.
//! - **\[D\]** The hooks are `pub` so that the oracle's adapters reach them.
//! - **\[G\]** The point of a burst is the one the actor's kind value names; a value past the ten points
//!   (the original reads beside the block) panics "floor bubbles point outside the ten".

use super::ambient_kit::{AmbientBounds, AmbientScript, local_float, set_local_float};
use crate::actors::framework::array::ActorIndex;
use crate::actors::framework::kind::{ActorId, ActorInfo};
use bt_core::math::float::truncate_to_i32;
use bt_core::math::vec3::{Vec3, add_assign, set_xz_direction};

/// The floor bubbles' actor id.
pub const FLOOR_BUBBLES: ActorId = ActorId(0x2AF);
/// The number of floor points.
const POINTS: usize = 10;
/// The chance per frame of a burst.
const BURST_CHANCE: f32 = 0.1;
/// The chance that the next burst comes from another point.
const MOVE_CHANCE: f32 = 0.75;
/// The bursts' sizes: 0 up to this, not including.
const BURST_SIZES: i32 = 5;
/// The largest angle of a point's direction.
const MAX_ANGLE: f32 = 359.0;
/// The distance of the points from the actor, per instance number.
const REACH_PER_INSTANCE: u32 = 10;
/// The height above and below a point the floor is searched in.
const FLOOR_UP: f32 = 100.0;
/// See [`FLOOR_UP`].
const FLOOR_DOWN: f32 = -100.0;
/// The height above the actor the water surface is searched from.
const WATER_UP: f32 = 500.0;
/// The index of the local word that holds the surface height (+0x1C).
const SURFACE_WORD: usize = 1;

/// F18. The floor bubbles' descriptor.
#[doc(alias = "chfloorbubbles_entrypoint_0")]
pub fn floor_bubbles_entry<W: AmbientBounds>() -> ActorInfo<W> {
    ActorInfo {
        actor_id: FLOOR_BUBBLES,
        update: Some(release_floor_bubbles::<W>),
        on_remove: Some(floor_bubbles_on_remove::<W>),
        first_update: Some(place_floor_points::<W>),
        ..ActorInfo::default()
    }
}

/// F15. The update: with a chance of a tenth a burst of bubbles starts at the point the kind value
/// names (a new emitter of a random size, the script run at the point, the ceiling at the surface
/// height, the particles spawned); then with three chances in four the kind value names another
/// point.
///
/// # Panics
///
/// If the kind value names no point of the ten, or the surface height does not fit an `i32`
/// (the console stops at the conversion).
#[doc(alias = "func_80800000_chfloorbubbles")]
pub fn release_floor_bubbles<W: AmbientBounds>(world: &mut W, actor: ActorIndex) {
    if world.random_unit() < BURST_CHANCE {
        let size = world.random_int(0, BURST_SIZES);
        let emitter = world.add_emitter(size);
        let this = world.actors().get(actor);
        let (index, surface) = (
            this.ids.kind_value() as usize,
            local_float(this, SURFACE_WORD),
        );
        let point = world
            .floor_point(actor, index)
            .expect("floor bubbles point outside the ten");
        world.run_script(
            Some(emitter),
            &point,
            None,
            1.0,
            AmbientScript::FloorBubbles,
        );
        world.set_emitter_max_y(emitter, truncate_to_i32(surface) as i16);
        world.spawn_particles(emitter, size);
        if world.random_unit() < MOVE_CHANCE {
            let next = world.random_int(0, POINTS as i32);
            world
                .actors_mut()
                .get_mut(actor)
                .ids
                .set_kind_value(next as u32);
        }
    }
}

/// F16. The first update: ten random floor points around the actor within its instance number times
/// ten (a random direction and distance, the floor found between 100 above and 100 below), then the
/// water surface above the actor, which goes to the local block; a point or a surface that is not
/// found keeps its value.
#[doc(alias = "func_8080010C_chfloorbubbles")]
pub fn place_floor_points<W: AmbientBounds>(world: &mut W, actor: ActorIndex) {
    let this = world.actors().get(actor);
    let (position, reach) = (
        this.position,
        (this.behaviour.instance_number() * REACH_PER_INSTANCE) as i32 as f32,
    );
    for index in 0..POINTS {
        let angle = world.random_float(0.0, MAX_ANGLE);
        let distance = world.random_float(0.0, reach);
        let mut point = Vec3::ZERO;
        set_xz_direction(&mut point, angle, distance);
        add_assign(&mut point, &position);
        world.set_floor_point(actor, index, &point);
        point.y = world.floor_below(&point, FLOOR_UP, FLOOR_DOWN).height;
        world.set_floor_point(actor, index, &point);
    }
    let surface = world.water_surface(&position, WATER_UP, 0.0).height;
    set_local_float(world.actors_mut().get_mut(actor), SURFACE_WORD, surface);
}

/// F17. The removal: nothing.
#[doc(alias = "func_80800244_chfloorbubbles")]
pub fn floor_bubbles_on_remove<W: AmbientBounds>(_world: &mut W, _actor: ActorIndex) {}
