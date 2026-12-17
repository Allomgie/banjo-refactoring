//! The fire (`ch/fire/fx.c`, overlay `chfirefx`, actor 0x3AC; plan `4d/l5/fire.md` C1 to C10, C33, C34): a pool
//! of flame sprites, a flickering point light and a loop sound; the sound limiter's own functions are in
//! [`super::limiter`].

use super::limiter::LIMITER_ID;
use super::{FireBounds, FireFlags, FireFlame, age_flames, halfword, unsigned_halfword};
use crate::actors::framework::array::ActorIndex;
use crate::actors::framework::kind::{ActorId, ActorInfo};
use crate::actors::framework::messages::Message;
use bt_audio::sfx::SourceId;
use bt_core::math::color::{IntRgb, scale_int_rgb};
use bt_core::math::float::{truncate_to_i32, truncate_to_u32};
use bt_core::math::scalar::max_f32;
use bt_core::math::vec3::{self, Vec3};
use bt_render::gfx::display_list::DisplayList;

/// The fire's actor id.
pub const FIRE: ActorId = ActorId(0x3AC);

/// The map in which the fire's sound waits for a progress flag (the special map, N3).
const SPECIAL_MAP: i32 = 0xED;
/// The lifecycle bit 20: the fire is in the special map.
const IN_SPECIAL_MAP: u32 = 1 << 20;
/// The behaviour bit (+0x74) of a fire that was placed with the "hot" option: it adds the scalding bit.
const HOT_SPAWN: u32 = 1 << 6;
/// The behaviour bit (+0x74) that keeps the light where it is.
const LIGHT_STAYS: u32 = 1 << 5;
/// The flags of a placed fire, and with the hot option.
const PLACED_FLAGS: u16 = 0xD;
const HOT_FLAGS: u16 = 0x2D;

/// How many flames the fire may add in one frame.
const SPAWNS_PER_FRAME: usize = 2;
/// The seconds between two spawns of a slow fire.
const SLOW_SPAWN_DELAY: f32 = 0.06;
/// A size up to which the flag 8 makes the spawn slow.
const SLOW_SIZE: f32 = 70.0;
/// The flames the limit grows or shrinks by in a frame.
const LIMIT_STEP: i16 = 2;
/// The state in which a fire burns (1 puts it out, any other leaves it).
const STATE_BURNING: u32 = 2;
const STATE_DYING: u32 = 1;
/// The sprite of the flames and the alpha they are drawn with.
const FLAME_SPRITE: i32 = 0x9CE;
const FLAME_ALPHA: i32 = 0xC0;
/// The query of the player's state that scalds.
const SCALD_QUERY: i32 = 0x51;
const SCALD_ANSWER: i32 = 2;
/// The scale of the steam burst.
const STEAM_SCALE: f32 = 0.75;
/// The smallest size the light and the view test use.
const MIN_LIGHT_SIZE: f32 = 75.0;

/// F1. The fire's descriptor (`chfirefx_entrypoint_0`, `D_80801200_chfirefx`): its id and its hooks. The rest of
/// the descriptor is initialised data of the build.
#[doc(alias = "chfirefx_entrypoint_0")]
pub fn fire_entry<W: FireBounds>() -> ActorInfo<W> {
    ActorInfo {
        actor_id: FIRE,
        update: Some(update_fire::<W>),
        draw: Some(draw_fire::<W>),
        first_update: Some(fire_first_update::<W>),
        on_message: Some(fire_on_message::<W>),
        ..ActorInfo::default()
    }
}

/// F3. The fire's first update (`func_80800018_chfirefx`): the placement gives the flags, the scale, the size and
/// the capacity (the yaw).
#[doc(alias = "func_80800018_chfirefx")]
pub fn fire_first_update<W: FireBounds>(world: &mut W, actor: ActorIndex) {
    let record = world.actors_mut().get_mut(actor);
    let flags = if record.behaviour.0 & HOT_SPAWN != 0 {
        HOT_FLAGS
    } else {
        PLACED_FLAGS
    };
    record.behaviour.0 &= !HOT_SPAWN;
    let scale = record.scale;
    let size = ((record.behaviour.0 >> 7) & 0x1FF) as f32;
    let capacity = truncate_to_i32(record.rotation.y);
    init_fire(world, actor, scale, size, capacity, FireFlags(flags));
}

/// F4. Makes a fire (`chfirefx_entrypoint_2`): the pool, the counts, the sound's radii and the link to the
/// sound limiter; whether the map is the special one.
///
/// # Panics
///
/// For a negative capacity (the original's block would be too small).
#[doc(alias = "chfirefx_entrypoint_2")]
pub fn init_fire<W: FireBounds>(
    world: &mut W,
    actor: ActorIndex,
    scale: f32,
    size: f32,
    capacity: i32,
    flags: FireFlags,
) {
    let capacity_count = usize::try_from(capacity).expect("fire: a negative capacity");
    world.allocate_fire_state(actor, capacity_count);
    let slow =
        (flags.has(FireFlags::SLOW_WHEN_SMALL) && size <= SLOW_SIZE) || flags.has(FireFlags::SLOW);
    let limiter = world.first_actor_of_id(i32::from(LIMITER_ID.0));
    let mut link = world.fire_state(actor).limiter;
    link.track(world.framework(), limiter);
    let state = world.fire_state(actor);
    state.capacity = capacity as i16;
    state.flames.clear();
    state.limit = 0;
    state.slow_spawn = false;
    state.scale = scale;
    state.flags = flags;
    state.size = truncate_to_i32(size) as i16;
    state.sound_near = unsigned_halfword(truncate_to_u32(scale * 150.0));
    state.sound_far = unsigned_halfword(truncate_to_u32(scale * 850.0));
    state.slow_spawn = slow;
    state.limiter = link;
    let special = world.current_map() == SPECIAL_MAP;
    let lifecycle = &mut world.actors_mut().get_mut(actor).lifecycle;
    if special {
        lifecycle.0 |= IN_SPECIAL_MAP;
    } else {
        lifecycle.0 &= !IN_SPECIAL_MAP;
    }
}

/// F5. A frame of the fire (`chfirefx_entrypoint_3`): the timer, the limit's ramp (and the steam of a scalding
/// fire), the new flames, the ageing, the light and the sound.
#[doc(alias = "chfirefx_entrypoint_3")]
pub fn update_fire<W: FireBounds>(world: &mut W, actor: ActorIndex) {
    let player = world.main_player();
    let mut timer = world.actors().get(actor).timer;
    world.frame_time().step_timer(&mut timer);
    world.actors_mut().get_mut(actor).timer = timer;
    ramp_fire_limit(world, actor, player);
    if spawn_fire_flames(world, actor) {
        let delta = world.frame_time().delta();
        let centre = world.actors().get(actor).position;
        let state = world.fire_state(actor);
        let scaled = state.scale * delta;
        let push = scaled * 50.0;
        let rise = scaled * 400.0;
        let reach = 0.4 * f32::from(state.size);
        let mut flames = std::mem::take(&mut state.flames);
        let retired = age_flames(&mut flames, &centre, delta, rise, push, reach * reach);
        let state = world.fire_state(actor);
        state.flames = flames;
        state.retired = retired;
    }
    if world.fire_state(actor).flags.has(FireFlags::LIGHT) {
        update_fire_light(world, actor);
    }
    route_fire_sound(world, actor);
}

/// The ramp of the limit by the actor's state: up by two while the fire burns (and the steam of a scalding
/// fire next to a player in the pool), down by two while it dies.
pub(super) fn ramp_fire_limit<W: FireBounds>(world: &mut W, actor: ActorIndex, player: i32) {
    let burning = world.actors().get(actor).territory.kind_state();
    if burning == STATE_BURNING {
        let state = world.fire_state(actor);
        state.limit = state.limit.wrapping_add(LIMIT_STEP);
        if state.limit >= state.capacity {
            state.limit = state.capacity;
        }
        let (flags, size) = (state.flags, state.size);
        if flags.has(FireFlags::SCALDS)
            && world.player_in_pool(player)
            && !world.player_under_water(player)
            && world.player_wading(player)
            && world.player_near_actor(actor, i32::from(size))
            && world.player_state_query(player, SCALD_QUERY) == SCALD_ANSWER
        {
            world.steam_burst(actor, STEAM_SCALE);
        }
    } else if burning == STATE_DYING {
        let state = world.fire_state(actor);
        state.limit = state.limit.wrapping_sub(LIMIT_STEP);
        if state.limit < 0 {
            state.limit = 0;
        }
    }
}

/// F6. Draws the fire (`chfirefx_entrypoint_4`): not at all out of view; in view, every flame as a sprite.
#[doc(alias = "chfirefx_entrypoint_4")]
pub fn draw_fire<W: FireBounds>(world: &mut W, actor: ActorIndex, gfx: &mut DisplayList) {
    let position = world.actors().get(actor).position;
    let size = world.fire_state(actor).size;
    let radius = max_f32(MIN_LIGHT_SIZE, f32::from(size)) * 2.5 * 0.6;
    if !world.actor_sphere_visible(actor, radius) {
        return;
    }
    world
        .actors_mut()
        .get_mut(actor)
        .activity
        .set_drawn_this_frame(true);
    let flames = world.fire_state(actor).flames.clone();
    if flames.is_empty() {
        return;
    }
    let scale = world.fire_state(actor).scale;
    let sprite = world.sprite(FLAME_SPRITE);
    world.set_combine_mode(1);
    world.begin_batch(gfx, sprite);
    world.set_batch_culling(1);
    for flame in &flames {
        let size = (scale * flame.size) * 0.5;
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

/// F7. The fire's message hook (`chfirefx_entrypoint_5`): the reload message rebinds the sound limiter, forgets
/// the light (it is not freed) and, with a light, updates it; the answer is whether the message was the reload.
#[doc(alias = "chfirefx_entrypoint_5")]
pub fn fire_on_message<W: FireBounds>(
    world: &mut W,
    actor: ActorIndex,
    message: Message,
    _argument: i32,
) -> i32 {
    if message != Message::ACTIVATED {
        return 0;
    }
    let mut link = world.fire_state(actor).limiter;
    link.rebind(world.framework());
    let state = world.fire_state(actor);
    state.limiter = link;
    state.light = 0;
    if state.flags.has(FireFlags::LIGHT) {
        update_fire_light(world, actor);
    }
    1
}

/// F8. Sets the radii of the fire's sound (`chfirefx_entrypoint_6`; the K&R arguments arrive as the caller's
/// `int`s and are stored as halfwords).
#[doc(alias = "chfirefx_entrypoint_6")]
pub fn set_fire_sound_range<W: FireBounds>(world: &mut W, actor: ActorIndex, near: i16, far: i16) {
    let state = world.fire_state(actor);
    state.sound_near = near as u16;
    state.sound_far = far as u16;
}

/// F9. Adds up to two flames while the fire holds fewer than its limit (`func_80800884_chfirefx`); a slow fire
/// does it only when its timer ran out, and then sets the timer. Always true.
#[doc(alias = "func_80800884_chfirefx")]
pub fn spawn_fire_flames<W: FireBounds>(world: &mut W, actor: ActorIndex) -> bool {
    let state = world.fire_state(actor);
    if state.flames.len() >= usize::try_from(state.limit).unwrap_or(0) {
        return true;
    }
    if state.slow_spawn {
        if world.actors().get(actor).timer != 0.0 {
            return true;
        }
        world.actors_mut().get_mut(actor).timer = SLOW_SPAWN_DELAY;
    }
    let camera = world.camera_position();
    let position = world.actors().get(actor).position;
    let mut spawned = 0;
    while spawned < SPAWNS_PER_FRAME {
        let state = world.fire_state(actor);
        let limit = usize::try_from(state.limit).unwrap_or(0);
        if state.flames.len() >= limit {
            break;
        }
        let (scale, size) = (state.scale, f32::from(state.size));
        let rng = world.rng_mut();
        let rise = halfword(truncate_to_i32(scale * rng.next_int_in(30, 40) as f32));
        let flame_size = rng.next_float_in(0.8, 1.2);
        let flip = i16::from(rng.chance(0.5));
        let angle = bt_core::math::angle::yaw_between_points(&position, &camera);
        let jitter = rng.next_float_in(-90.0, 90.0);
        let length = rng.next_float_in(size * 0.25, size);
        let mut offset = Vec3::default();
        vec3::set_xz_direction(&mut offset, jitter + angle, length);
        let mut point = bt_core::math::vec3::ShortVec3::default();
        vec3::float_to_short(&mut point, &offset);
        world.fire_state(actor).flames.push(FireFlame {
            frame: 0.0,
            rise_speed: rise,
            flip,
            point,
            size: flame_size,
        });
        spawned += 1;
    }
    true
}

/// F11. The fire's light (`func_80800C18_chfirefx`): without flames it fades out; with flames it is made
/// (kind 9 or 11, radii `r` and `3r`, `r` = the larger of 75 and the size, times 2.5), follows the fire and
/// flickers while the fire is in view.
#[doc(alias = "func_80800C18_chfirefx")]
pub fn update_fire_light<W: FireBounds>(world: &mut W, actor: ActorIndex) {
    let state = world.fire_state(actor);
    let (has_flames, light, flags, size) = (
        !state.flames.is_empty(),
        state.light,
        state.flags,
        f32::from(state.size),
    );
    if !has_flames {
        if light != 0 {
            let faded = world.fade_out_light(light, 1.6, 1);
            world.fire_state(actor).light = faded;
        }
        return;
    }
    let reach = max_f32(MIN_LIGHT_SIZE, size) * 2.5;
    let position = world.actors().get(actor).position;
    let lifted = |position: &Vec3| Vec3::new(position.x, position.y + size * 0.4, position.z);
    let mut created = false;
    let mut light = light;
    if light == 0 {
        light = world.allocate_light();
        world.fire_state(actor).light = light;
        let kind = if flags.has(FireFlags::LIGHT_KIND_9) {
            9
        } else {
            11
        };
        world.set_light_kind(light, kind);
        world.set_light_radii(light, reach, reach * 3.0);
        world.set_light_position(light, &lifted(&position));
        created = true;
    }
    let record = world.actors().get(actor);
    let (drawn, zone, behaviour) = (
        record.activity.drawn_this_frame(),
        record.presentation.environment_zone(),
        record.behaviour.0,
    );
    let mut visible = drawn || world.player_near_point(actor, truncate_to_i32(reach * 3.0));
    if zone != 0 && !world.zone_shows(actor) {
        visible = false;
    }
    if created || visible {
        if behaviour & LIGHT_STAYS == 0 {
            world.set_light_position(light, &lifted(&position));
        }
        let flicker = world.rng_mut().next_float_in(0.8, 1.0);
        let mut colour = IntRgb::default();
        scale_int_rgb(&mut colour, &world.fire_light_colour(), flicker);
        world.set_light_colour(light, &colour);
    }
}

/// F10. The fire's loop sound (`func_80800AA8_chfirefx`): it plays while the fire burns (in the special map, with
/// the progress flag 0 clear) and the listener is within the far radius; otherwise it stops.
#[doc(alias = "func_80800AA8_chfirefx")]
pub fn update_fire_sound<W: FireBounds>(world: &mut W, actor: ActorIndex) {
    let record = world.actors().get(actor);
    let mut audible = record.territory.kind_state() == STATE_BURNING;
    let (special, position, source) = (
        record.lifecycle.0 & IN_SPECIAL_MAP != 0,
        record.position,
        record.loop_sound,
    );
    if special {
        audible &= world.progress_value(0) == 0;
    }
    let listener = world.listener_position();
    let state = world.fire_state(actor);
    let (near, far) = (state.sound_near, state.sound_far);
    let reach = i32::from(far).wrapping_mul(i32::from(far)) as f32;
    if audible && reach < vec3::distance_squared(&listener, &position) {
        audible = false;
    }
    if !audible {
        world.stop_loop_sound(actor);
        return;
    }
    let mut source = source.map_or(0, |id| id.0);
    if source == 0 {
        source = world.loop_sound_at(actor, source, true);
        world.actors_mut().get_mut(actor).loop_sound =
            Some(SourceId(source)).filter(|id| id.0 != 0);
    }
    if source != 0 {
        world.loop_sound_at(actor, source, false);
        world.set_source_range(source, f32::from(near), f32::from(far));
        world.play_source(source);
    }
}

/// F12. Registers a burning fire with its sound limiter, or lets it handle its sound itself
/// (`func_80800E9C_chfirefx`).
#[doc(alias = "func_80800E9C_chfirefx")]
pub fn route_fire_sound<W: FireBounds>(world: &mut W, actor: ActorIndex) {
    let mut link = world.fire_state(actor).limiter;
    let limiter = link.actor(world.framework());
    world.fire_state(actor).limiter = link;
    let burning = world.actors().get(actor).territory.kind_state() == STATE_BURNING;
    match limiter {
        Some(limiter) if burning => super::limiter::register_with_limiter(world, limiter, actor),
        _ => update_fire_sound(world, actor),
    }
}
