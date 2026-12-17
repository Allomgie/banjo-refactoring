//! The flamer (`ch/flamer.c`, overlay `chflamer`, actor 0x3A2; plan `4d/l5/fire.md` C14 to C25): the flames of an
//! actor that was set on fire, on its hit volumes, with a light that follows it.

use super::{FLAMER_FLAMES, FireBounds, FireFlame, age_flames, marker_of};
use crate::actors::framework::array::ActorIndex;
use crate::actors::framework::kind::{ActorId, ActorInfo};
use crate::actors::framework::markers::MarkerId;
use crate::actors::framework::messages::Message;
use bt_core::math::color::{IntRgb, scale_int_rgb};
use bt_core::math::float::truncate_to_i32;
use bt_core::math::scalar::remap_clamped;
use bt_core::math::vec3::{self, Vec3};
use bt_render::gfx::display_list::DisplayList;

/// The flamer's actor id.
pub const FLAMER: ActorId = ActorId(0x3A2);

/// The behaviour bit (+0x74, the word's bit 24) of an actor that burns.
const BURNING_BIT: u32 = 1 << 24;
/// The radius of the light when it is made without a victim.
const DEFAULT_RADIUS: i16 = 400;
/// The most flames the flamer wants (the end of its ramp).
const MAX_TIMER: i16 = 20;
/// The states of the flamer: ramping up, burning, dying.
const STATE_RAMP: u32 = 1;
const STATE_BURN: u32 = 2;
const STATE_DIE: u32 = 3;
/// The sprite of the flames and the alpha they are drawn with.
const FLAME_SPRITE: i32 = 0x9CE;
const FLAME_ALPHA: i32 = 0xC0;
/// The flames' push and rise (per second), and the bound (squared) beyond which they are pushed.
const RISE: f32 = 300.0;
const PUSH: f32 = 50.0;
const BOUND_SQUARED: f32 = 1600.0;
/// The points of the victim's volumes the flamer asks for at a time.
const POINTS_PER_VOLUME: i32 = 2;

/// What the flamer asks of the rest of the game besides [`FireServices`](super::FireServices) (R-reach).
pub trait FlamerServices {
    /// `func_800BF8E4` (more than zero): whether the lights are on.
    fn lights_on(&mut self) -> bool;
    /// `func_801072A8`: whether the victim is dying.
    fn victim_dying(&mut self, victim: ActorIndex) -> bool;
    /// `func_80103F38(victim, NULL)`: the radius of the victim's sphere.
    fn victim_radius(&mut self, victim: ActorIndex) -> f32;
    /// `func_80103F38(victim, &centre)`: the radius of the victim's sphere, and where its centre is.
    fn victim_sphere(&mut self, victim: ActorIndex, centre: &mut Vec3) -> f32;
    /// `_subaddieaudioloop_entrypoint_5`: starts or moves a loop sound of the actor with the sounds of a
    /// table (`D_80800B68`), within the range (none).
    fn loop_sound_in_range(&mut self, actor: ActorIndex, position: &Vec3);
    /// `func_800FFA88`: removes the actor of a marker.
    fn remove_marker_actor(&mut self, marker: MarkerId);
    /// `_subaddievolume_entrypoint_0`: the surface points of the victim's volumes (or none): up to `wanted`
    /// points at `density` per volume, from the cursor (the flamer's, in its block); how many there are, or a
    /// negative number.
    fn surface_points(
        &mut self,
        actor: ActorIndex,
        victim: Option<ActorIndex>,
        density: i32,
        wanted: i32,
        cursor: &mut i32,
        points: &mut Vec<Vec3>,
    ) -> i32;
    /// `func_8010108C`: sends a message to an actor.
    fn send_message(&mut self, actor: ActorIndex, message: Message, argument: i32);
    /// `func_8010114C`: sends a message to the actor of a marker.
    fn send_message_to_marker(&mut self, marker: MarkerId, message: Message, argument: i32);
    /// `func_80106790`: the actor of a marker.
    fn actor_of_marker(&mut self, marker: MarkerId) -> Option<ActorIndex>;
    /// `func_801084B0`: spawns an actor of an id at another actor; the new one.
    fn spawn_actor_at(&mut self, id: ActorId, at: ActorIndex) -> Option<ActorIndex>;
    /// `func_800E3E8C(&block.centre, radius)`: whether a sphere at the light's centre in the flamer's block may be
    /// visible.
    fn block_sphere_visible(&mut self, actor: ActorIndex, centre: &Vec3, radius: f32) -> bool;
    /// `D_80800B7C_chflamer` (ROM content): the colour of the flamer's light.
    fn flamer_light_colour(&self) -> IntRgb;
}

/// What the flamer's functions need of the world.
pub trait FlamerBounds: FireBounds + FlamerServices {}

impl<W> FlamerBounds for W where W: FireBounds + FlamerServices {}

/// F17. The flamer's descriptor (`chflamer_entrypoint_0`): its id and its hooks. The rest of the descriptor is
/// initialised data of the build.
#[doc(alias = "chflamer_entrypoint_0")]
pub fn flamer_entry<W: FlamerBounds>() -> ActorInfo<W> {
    ActorInfo {
        actor_id: FLAMER,
        update: Some(flamer_update::<W>),
        draw: Some(flamer_draw::<W>),
        first_update: Some(flamer_first_update::<W>),
        on_message: Some(flamer_on_message::<W>),
        ..ActorInfo::default()
    }
}

/// F18. The flamer's first update (`chflamer_entrypoint_1`): nothing counted, the light's radius when the lights
/// are on.
#[doc(alias = "func_8080000C_chflamer")]
pub fn flamer_first_update<W: FlamerBounds>(world: &mut W, actor: ActorIndex) {
    let lights = world.lights_on();
    let state = world.flamer_state(actor);
    state.flames.clear();
    state.timer = 0;
    state.cursor = 0;
    if lights {
        state.radius = DEFAULT_RADIUS;
    }
}

/// F19. A frame of the flamer (`chflamer_entrypoint_2`): follows the victim, steps through its states
/// (ramp, burn, die), spawns and ages the flames and keeps the light.
#[doc(alias = "func_80800050_chflamer")]
pub fn flamer_update<W: FlamerBounds>(world: &mut W, actor: ActorIndex) {
    let mut link = world.flamer_state(actor).victim;
    let mut victim = link.actor(world.framework());
    world.flamer_state(actor).victim = link;
    if let Some(found) = victim.filter(|&found| !world.victim_dying(found)) {
        let radius = world.victim_radius(found);
        world.flamer_state(actor).victim_radius = radius;
        let source = world.actors().get(found);
        let (position, rotation, scale) = (source.position, source.rotation, source.scale);
        let record = world.actors_mut().get_mut(actor);
        record.position = position;
        record.rotation = rotation;
        record.scale = scale;
    }
    update_flamer_sound(world, actor);
    let state = world.actors().get(actor).territory.kind_state();
    let burning = |world: &W, victim: Option<ActorIndex>| {
        victim.is_some_and(|found| world.actors().get(found).behaviour.0 & BURNING_BIT != 0)
    };
    match state {
        STATE_RAMP => {
            if !burning(world, victim) {
                extinguish(world, actor);
                victim = None;
            }
            let mut timer = world.flamer_state(actor).timer + 2;
            if timer >= MAX_TIMER {
                timer = MAX_TIMER;
                world
                    .actors_mut()
                    .get_mut(actor)
                    .territory
                    .set_kind_state(STATE_BURN);
            }
            world.flamer_state(actor).timer = timer;
        }
        STATE_BURN => {
            let mut timer = world.actors().get(actor).timer;
            let ran_out = world.frame_time().step_timer(&mut timer);
            world.actors_mut().get_mut(actor).timer = timer;
            if ran_out || !burning(world, victim) {
                extinguish(world, actor);
                victim = None;
            }
        }
        STATE_DIE => {
            let state = world.flamer_state(actor);
            state.timer -= 1;
            if state.timer <= 0 {
                state.timer = 0;
                if state.flames.is_empty() {
                    if world.lights_on() {
                        let light = world.flamer_state(actor).light;
                        let faded = world.fade_out_light(light, 1.0, 2);
                        world.flamer_state(actor).light = faded;
                    }
                    let marker = marker_of(world, actor);
                    world.remove_marker_actor(marker);
                    return;
                }
            }
        }
        _ => {}
    }
    if spawn_flamer_flames(world, actor, victim) != 0 {
        let delta = world.frame_time().delta();
        let centre = world.actors().get(actor).position;
        let mut flames = std::mem::take(&mut world.flamer_state(actor).flames);
        let retired = age_flames(
            &mut flames,
            &centre,
            delta,
            RISE * delta,
            PUSH * delta,
            BOUND_SQUARED,
        );
        let state = world.flamer_state(actor);
        state.flames = flames;
        state.retired = retired;
    }
    if world.lights_on() {
        update_flamer_light(world, actor, victim);
    }
}

/// F20. Puts the fire out (`func_80800738_chflamer`): the victim (looked up from the link) no longer burns and is told so, the
/// link is let go and the flamer dies.
#[doc(alias = "func_80800738_chflamer")]
pub fn extinguish<W: FlamerBounds>(world: &mut W, actor: ActorIndex) {
    let mut link = world.flamer_state(actor).victim;
    let victim = link.actor(world.framework());
    world.flamer_state(actor).victim = link;
    if let Some(found) = victim {
        world.actors_mut().get_mut(found).behaviour.0 &= !BURNING_BIT;
        world.send_message(found, Message::BURNING, 0);
    }
    world.flamer_state(actor).victim.clear();
    world
        .actors_mut()
        .get_mut(actor)
        .territory
        .set_kind_state(STATE_DIE);
}

/// F21. The flamer's flames on the victim's surface (`func_80800050_chflamer`): while there are fewer than the
/// timer wants, the victim's volumes give points to put them on. Answers how many batches it asked for (1 when
/// there was nothing to add).
#[doc(alias = "func_808007A8_chflamer")]
pub fn spawn_flamer_flames<W: FlamerBounds>(
    world: &mut W,
    actor: ActorIndex,
    victim: Option<ActorIndex>,
) -> i32 {
    let want = |world: &mut W| i32::from(world.flamer_state(actor).timer);
    let have = |world: &mut W| {
        i32::try_from(world.flamer_state(actor).flames.len()).expect("fire: flames fit an int")
    };
    if have(world) >= want(world) {
        return 1;
    }
    let mut batches = 0;
    while have(world) < want(world) {
        let wanted = (want(world) - have(world)).min(i32::try_from(FLAMER_FLAMES).unwrap_or(20));
        let mut cursor = world.flamer_state(actor).cursor;
        let mut points = Vec::new();
        let found = world.surface_points(
            actor,
            victim,
            POINTS_PER_VOLUME,
            wanted,
            &mut cursor,
            &mut points,
        );
        world.flamer_state(actor).cursor = cursor;
        if found >= 0 {
            batches += 1;
        }
        if found <= 0 {
            break;
        }
        for point in points.iter_mut().take(usize::try_from(found).unwrap_or(0)) {
            add_flamer_flame(world, actor, point);
        }
    }
    batches
}

/// F22. Adds a flame at a point of the world (`func_808007A8_chflamer`), when the timer wants one more: a rise
/// speed, a size and a flip drawn, the point relative to the actor. The original makes the caller's point relative
/// in place (its scratch array); the point is left relative, but not when no flame is wanted.
#[doc(alias = "func_808008C0_chflamer")]
pub fn add_flamer_flame<W: FlamerBounds>(world: &mut W, actor: ActorIndex, point: &mut Vec3) {
    let state = world.flamer_state(actor);
    if state.flames.len() >= usize::try_from(state.timer).unwrap_or(0) {
        return;
    }
    let rng = world.rng_mut();
    let rise = rng.next_int_in(30, 40) as i16;
    let size = rng.next_float_in(0.8, 1.2);
    let flip = i16::from(rng.chance(0.5));
    let position = world.actors().get(actor).position;
    let absolute = *point;
    vec3::subtract(point, &absolute, &position);
    let mut short = vec3::ShortVec3::default();
    vec3::float_to_short(&mut short, point);
    world.flamer_state(actor).flames.push(FireFlame {
        frame: 0.0,
        rise_speed: rise,
        flip,
        point: short,
        size,
    });
}

/// F23. Draws the flamer (`func_80800434_chflamer`): every flame as a sprite,
/// sized by the victim.
#[doc(alias = "func_80800434_chflamer")]
pub fn flamer_draw<W: FlamerBounds>(world: &mut W, actor: ActorIndex, gfx: &mut DisplayList) {
    let sprite = world.sprite(FLAME_SPRITE);
    world.set_combine_mode(1);
    world.begin_batch(gfx, sprite);
    let radius = world.flamer_state(actor).victim_radius;
    let base = remap_clamped(radius, 50.0, 200.0, 0.6, 1.6) * 0.5;
    let position = world.actors().get(actor).position;
    let flames = world.flamer_state(actor).flames.clone();
    for flame in &flames {
        let size = flame.size * base;
        let mut at = Vec3::default();
        vec3::short_to_float(&mut at, &flame.point);
        vec3::add_assign(&mut at, &position);
        let scale = Vec3::new(size, size, size);
        world.draw_billboard(
            gfx,
            truncate_to_i32(flame.frame),
            flame.flip,
            &at,
            &scale,
            FLAME_ALPHA,
        );
    }
    world.end_batch(gfx);
}

/// F24. The flamer's message hook (`func_80800738_chflamer`): the reload message finds the victim again and, with
/// the lights on, takes a new light; the answer is whether the message was the reload.
#[doc(alias = "func_80800594_chflamer")]
pub fn flamer_on_message<W: FlamerBounds>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    _argument: i32,
) -> i32 {
    if message != Message::ACTIVATED {
        return 0;
    }
    let mut link = world.flamer_state(actor).victim;
    link.rebind(world.framework());
    world.flamer_state(actor).victim = link;
    if world.lights_on() {
        let light = world.allocate_light();
        let state = world.flamer_state(actor);
        state.light = light;
        state.placed = false;
    }
    1
}

/// F25. The flamer's loop sound (`func_8080098C_chflamer`).
#[doc(alias = "func_8080098C_chflamer")]
pub fn update_flamer_sound<W: FlamerBounds>(world: &mut W, actor: ActorIndex) {
    let position = world.actors().get(actor).position;
    world.loop_sound_in_range(actor, &position);
}

/// F26. The flamer's light (`func_808009C0_chflamer`): follows the victim's sphere (three quarters of its
/// radius) or stays where it is; it is set only while it may be seen (or the first time) and flickers.
#[doc(alias = "func_808009C0_chflamer")]
pub fn update_flamer_light<W: FlamerBounds>(
    world: &mut W,
    actor: ActorIndex,
    victim: Option<ActorIndex>,
) {
    let (radius, centre) = if let Some(found) = victim {
        let mut centre = Vec3::default();
        let sphere = world.victim_sphere(found, &mut centre);
        let radius = sphere * 0.75;
        world.flamer_state(actor).radius = truncate_to_i32(radius) as i16;
        (radius, centre)
    } else {
        let state = world.flamer_state(actor);
        (f32::from(state.radius), state.centre)
    };
    let (placed, block_centre) = {
        let state = world.flamer_state(actor);
        (state.placed, state.centre)
    };
    let wide = radius * 3.0;
    if !placed
        || world.actor_sphere_visible(actor, wide)
        || world.block_sphere_visible(actor, &block_centre, wide)
    {
        let flicker = world.rng_mut().next_float_in(0.8, 1.0);
        let mut colour = IntRgb::default();
        scale_int_rgb(&mut colour, &world.flamer_light_colour(), flicker);
        let light = world.flamer_state(actor).light;
        world.flamer_state(actor).centre = centre;
        world.set_light_position(light, &centre);
        world.set_light_colour(light, &colour);
        world.set_light_radii(light, radius, wide);
    }
    world.flamer_state(actor).placed = true;
}

/// F27. Sets an actor alight (`chflamer_entrypoint_1`): when it is not about to
/// be deleted and does not burn already, the source (when it has an actor) is told, the victim burns and is told so,
/// and a flamer is spawned for it by a deferred call.
#[doc(alias = "chflamer_entrypoint_1")]
pub fn set_on_fire<W: FlamerBounds>(world: &mut W, victim: ActorIndex, source: Option<MarkerId>) {
    let record = world.actors().get(victim);
    if record.lifecycle.pending_delete() || record.behaviour.0 & BURNING_BIT != 0 {
        return;
    }
    if let Some(marker) = source.filter(|&marker| world.markers().get(marker).has_actor()) {
        world.send_message_to_marker(marker, Message::IGNITED_BY, 0);
    }
    world.actors_mut().get_mut(victim).behaviour.0 |= BURNING_BIT;
    world.send_message(victim, Message::BURNING, 1);
    let marker = marker_of(world, victim);
    world
        .deferred_mut()
        .push(spawn_flamer::<W>, &[u32::from(marker.0), 0]);
}

/// F28. The deferred spawn of a flamer for a victim (`chflamer_entrypoint_2`): the flamer starts
/// ramping up with a timer of four to six seconds.
#[doc(alias = "chflamer_entrypoint_2")]
pub fn spawn_flamer<W: FlamerBounds>(world: &mut W, words: &[u32]) {
    let marker = MarkerId(words[0] as _);
    let Some(victim) = world.actor_of_marker(marker) else {
        return;
    };
    if world.actors().get(victim).lifecycle.pending_delete() {
        return;
    }
    let Some(flamer) = world.spawn_actor_at(FLAMER, victim) else {
        return;
    };
    let mut link = world.flamer_state(flamer).victim;
    link.track(world.framework(), Some(marker));
    world.flamer_state(flamer).victim = link;
    let timer = world.rng_mut().next_float_in(4.0, 6.0);
    let record = world.actors_mut().get_mut(flamer);
    record.timer = timer;
    record.territory.set_kind_state(STATE_RAMP);
}
