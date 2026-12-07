//! `subsystems::effects::rain_ripples` (TU `overlays/ch/rainripples.c`, overlay `chrainripples`; plan
//! `4d/l5/ambient_kinds.md`, F24 to F27): the rain ripples (actor 0x3DF), an ambient emitter that, while
//! it rains, spawns ripples at the points of its territory, as many per second as its instance number.
//!
//! | Original | Item |
//! |---|---|
//! | `chrainripples_entrypoint_0`, `D_80800290_chrainripples` | [`rain_ripples_entry`] |
//! | `func_8080000C_chrainripples` | [`rain_ripples_first_update`] |
//! | `func_80800040_chrainripples` | [`spawn_rain_ripples`] |
//! | `func_808001FC_chrainripples` | [`ground_height`] |
//!
//! - **\[D\]** The descriptor's data is initialised data of the build; [`rain_ripples_entry`] sets the
//!   actor id and the update and first update hooks.
//! - **\[D\]** `func_808001FC_chrainripples` is K&R.
//! - **\[D\]** The hooks are `pub` so that the oracle's adapters reach them.

use super::ambient_kit::{
    AmbientBounds, AmbientScript, local_float, local_word, set_local_float, set_local_word,
};
use crate::actors::framework::array::ActorIndex;
use crate::actors::framework::kind::{ActorId, ActorInfo};
use bt_core::math::float::truncate_to_i32;
use bt_core::math::vec3::{Vec3, add_assign_xz_direction};

/// The rain ripples' actor id.
pub const RAIN_RIPPLES: ActorId = ActorId(0x3DF);
/// The shared emitter of the ripples.
const RIPPLE_SLOT: i32 = 3;
/// The largest angle of a ripple's direction.
const MAX_ANGLE: f32 = 359.0;
/// How far above and below the actor the ground is searched.
const CAST_RANGE: f32 = 100.0;
/// The collision filter of the ground cast.
const GROUND_FILTER: u32 = 0x1F00;
/// How far above the ground the ripples spawn.
const SURFACE_OFFSET: f32 = 4.0;
/// The local word of the next point (+0x28).
const NEXT_WORD: usize = 4;
/// The local word of the ripples' height (+0x2C).
const HEIGHT_WORD: usize = 5;

/// F24. The rain ripples' descriptor.
#[doc(alias = "chrainripples_entrypoint_0")]
pub fn rain_ripples_entry<W: AmbientBounds>() -> ActorInfo<W> {
    ActorInfo {
        actor_id: RAIN_RIPPLES,
        update: Some(spawn_rain_ripples::<W>),
        first_update: Some(rain_ripples_first_update::<W>),
        ..ActorInfo::default()
    }
}

/// F25. The first update: the ripples' height is the ground's plus 4.
#[doc(alias = "func_8080000C_chrainripples")]
pub fn rain_ripples_first_update<W: AmbientBounds>(world: &mut W, actor: ActorIndex) {
    let height = ground_height(world, actor) + SURFACE_OFFSET;
    set_local_float(world.actors_mut().get_mut(actor), HEIGHT_WORD, height);
}

/// F26. The update: while it rains (the weather exists and rains), as many ripples as the instance
/// number times the frame's time (truncated), each at a random spot around the next point of the
/// territory (a random direction and distance within the point's radius), at the ripples' height; the
/// next point wraps at the territory's number of points.
///
/// # Panics
///
/// If the count does not fit an `i32` (the console stops at the conversion).
#[doc(alias = "func_80800040_chrainripples")]
pub fn spawn_rain_ripples<W: AmbientBounds>(world: &mut W, actor: ActorIndex) {
    let weather = world.rain_weather();
    if weather == 0 || !world.is_raining(weather) {
        return;
    }
    let delta = world.frame_delta();
    let this = world.actors().get(actor);
    let (instance, group) = (
        this.behaviour.instance_number(),
        this.territory.territory_group(),
    );
    let count = truncate_to_i32(instance as f32 * delta);
    let point_count = world.territory_volume_count(group);
    let emitter = if count != 0 {
        Some(world.slot_emitter(RIPPLE_SLOT))
    } else {
        None
    };
    for _ in 0..count {
        let next = local_word(world.actors().get(actor), NEXT_WORD);
        let node = world.territory_volume(group, next as i32);
        let mut position = node.centre;
        let angle = world.random_float(0.0, MAX_ANGLE);
        let distance = world.random_float(0.0, f32::from(node.whole_radius));
        add_assign_xz_direction(&mut position, angle, distance);
        let this = world.actors_mut().get_mut(actor);
        position.y = local_float(this, HEIGHT_WORD);
        world.run_script(emitter, &position, None, 1.0, AmbientScript::RainRipple);
        let this = world.actors_mut().get_mut(actor);
        let next = next.wrapping_add(1);
        set_local_word(this, NEXT_WORD, next);
        if next as i32 >= point_count as i32 {
            set_local_word(this, NEXT_WORD, 0);
        }
    }
}

/// F27. The ground under the actor: a cast from 100 above to 100 below; the height it hit, else the
/// actor's own.
#[doc(alias = "func_808001FC_chrainripples")]
pub fn ground_height<W: AmbientBounds>(world: &mut W, actor: ActorIndex) -> f32 {
    let position = world.actors().get(actor).position;
    let start = Vec3::new(position.x, position.y + CAST_RANGE, position.z);
    let end = Vec3::new(position.x, position.y - CAST_RANGE, position.z);
    match world.ray_cast(&start, &end, GROUND_FILTER) {
        Some(hit) => hit.y,
        None => position.y,
    }
}
