//! `actors::transformations::snowball::component` (TU `ba/snowll.c`, overlay `basnowball`): the
//! snowball's block ([`SnowballForm`], at +0x110 of the player): the size levels and their
//! transitions, the melting and the growing, the roll angle, the boost and the snow the ball
//! throws.
//!
//! The size function `basnowball_entrypoint_0` is dropped (G9); [`SnowballForm`] carries its
//! alias. The states' update (`update_snowball_session`) sets the roll speed and the settling and
//! calls [`update_snowball_form`] once a frame.
//!
//! Equivalence decisions:
//! - The tables of the overlay (the scale, the collision size and the camera's zoom scales per
//!   level, the debris' offsets) are the world's, read by symbol through [`super::states::SnowballServices`]
//!   (G10); the module keeps no table value. A level outside the six rows stops the game
//!   ("snowball level out of range"): the original reads past the table (the health of a
//!   snowball is 0 to 5).
//! - The collision size and the camera's zoom scales of a level are returned as pairs (O6): the
//!   original writes two out-pointers. The pair is `(lift, radius)` in the names of
//!   `PlayerCollision::set_size`; the first element is also the probe's top.
//! - The size transition stores its mode between the two switches (O7): the old mode's actions
//!   read the old byte, the new mode's the new.
//! - `basnowball_entrypoint_5` is declared `void` but the callers read the value: the port
//!   returns it \[D\] ([`size_for_health`]).
//! - The wobble's update, the model's bone overrides, the map's options, the surface's kind, the
//!   wall probe, the camera's zoom and the hit are services of other owners' code
//!   ([`super::states::SnowballServices`]); the wobble's other functions are [`Wobble`]'s methods.
//! - The divisions by the scale cannot stop the game on the table's scales (at least 1, or a remap
//!   between two of them); only a block whose scale and settling speed are both 0 makes the
//!   settling's `0 / 0` an invalid operation, which stops the game like the original (a float
//!   trap; the oracle found it); the float-to-`s16` conversions are of values in range.
//!
//! Glitch candidates (a panic, one row each in DEVIATIONS): the level out of the table's rows
//! and the settling's `0 / 0`.
//!
//! [`Wobble`]: crate::actors::player::appearance::wobble::Wobble

use super::states::{
    BOOST_TRACK, GROW_JINGLE, GROW_SOUND, ROLL_BONE, SHRINK_SOUND, SnowballBounds, scripts,
};
use super::{SnowballBoostMode, SnowballForm, SnowballRollState, SnowballSizeMode};
use crate::actors::framework::world::EmitterSetting;
use crate::actors::player::{PlayerFlagId, PlayerSlot, StateTraits};
use bt_core::math::float::{float_trap, truncate_to_i32};
use bt_core::math::scalar::{max_f32, min_f32, remap_clamped};
use bt_core::math::trig::normalize_degrees;
use bt_core::math::vec3::{self, Vec3};

/// The rows of the level tables (the health 0 to 5).
const LEVEL_ROWS: i32 = 6;
/// The health at which the snowball is at its full size.
const FULL_HEALTH: i32 = 5;
/// The seconds one level takes to melt.
const MELT_SECONDS: f32 = 7.5;
/// The distance rolled on snow that grows the snowball by one level.
const GROW_DISTANCE: f32 = 1000.0;
/// The rolling speed above which the ball throws snow and grows.
const SNOW_SPEED: f32 = 100.0;
/// The seconds of a size transition.
const TRANSITION_SECONDS: f32 = 1.0;
/// The radius of the first hit sphere per unit of scale.
const SPHERE_RADIUS_PER_SCALE: f32 = 50.0;
/// The floor of the speed the roll angle settles with.
const SETTLE_SPEED_FLOOR: f32 = 300.0;
/// The least step of the angle's last turn, in degrees.
const SETTLE_STEP_FLOOR: f32 = 1.5;
/// The factor of the settling's deceleration per degree left.
const SETTLE_DECELERATION: f32 = 7.0;
/// The player's state trait that keeps the snowball from melting.
const NO_MELT: StateTraits = StateTraits::NO_MELT;

/// The index of a level in the tables.
///
/// # Panics
///
/// "snowball level out of range" for a level outside 0 to 5 (the original reads past the table).
fn level_index(level: i32) -> usize {
    if !(0..LEVEL_ROWS).contains(&level) {
        panic!("snowball level out of range");
    }
    level as usize
}

impl SnowballForm {
    /// Asks for the boost (`basnowball_entrypoint_7`): the next update starts it.
    #[doc(alias = "basnowball_entrypoint_7")]
    #[doc(alias = "_basnowball_entrypoint_7")]
    pub fn request_boost(&mut self) {
        self.boost_requested = true;
    }

    /// Sets the rolling speed the angle follows (`basnowball_entrypoint_9`).
    #[doc(alias = "basnowball_entrypoint_9")]
    #[doc(alias = "_basnowball_entrypoint_9")]
    pub fn set_roll_speed(&mut self, speed: f32) {
        self.roll_speed = speed;
    }

    /// Settles the roll angle or lets it follow the speed (`basnowball_entrypoint_8`).
    #[doc(alias = "basnowball_entrypoint_8")]
    #[doc(alias = "_basnowball_entrypoint_8")]
    pub fn set_settling(&mut self, settling: bool) {
        self.set_roll_state(if settling {
            SnowballRollState::Settling
        } else {
            SnowballRollState::Rolling
        });
    }

    /// Changes the roll state (`func_80800150_basnowball`): settling takes the rolling speed (at
    /// least 300) as its speed; the state is stored.
    #[doc(alias = "func_80800150_basnowball")]
    pub fn set_roll_state(&mut self, state: SnowballRollState) {
        if state as u8 != self.roll_state {
            if state == SnowballRollState::Settling {
                self.settle_speed = max_f32(self.roll_speed, SETTLE_SPEED_FLOOR);
            }
            self.roll_state = state as u8;
        }
    }

    /// The roll angle (`basnowball_entrypoint_3`).
    #[doc(alias = "basnowball_entrypoint_3")]
    #[doc(alias = "_basnowball_entrypoint_3")]
    pub fn roll_angle(&self) -> f32 {
        self.roll_angle
    }

    /// The size factor (`basnowball_entrypoint_4`; `TransformationsWorld::snowball_scale`).
    #[doc(alias = "basnowball_entrypoint_4")]
    #[doc(alias = "_basnowball_entrypoint_4")]
    pub fn scale(&self) -> f32 {
        self.scale
    }
}

/// Sets the boost mode (`func_80800008_basnowball`): leaving the boost clears the flag 0x3C and
/// stops the track; the mode is stored; entering it sets the flag and starts the track.
#[doc(alias = "func_80800008_basnowball")]
pub fn set_boost_mode<W: SnowballBounds>(
    world: &mut W,
    player: PlayerSlot,
    mode: SnowballBoostMode,
) {
    let block = world.player_mut(player);
    if SnowballBoostMode::of(block.snowball.boost_mode) == Some(SnowballBoostMode::Boosting) {
        block.flags.clear(PlayerFlagId::SNOWBALL_BOOST);
        world.stop_track(BOOST_TRACK);
    }
    world.player_mut(player).snowball.boost_mode = mode as u8;
    if mode == SnowballBoostMode::Boosting {
        world
            .player_mut(player)
            .flags
            .set(PlayerFlagId::SNOWBALL_BOOST);
        world.start_track(BOOST_TRACK);
    }
}

/// The scale of a level (`func_80800084_basnowball`).
///
/// # Panics
///
/// "snowball level out of range".
#[doc(alias = "func_80800084_basnowball")]
pub fn scale_for_level<W: SnowballBounds>(world: &mut W, level: i32) -> f32 {
    world.level_scale(level_index(level))
}

/// The collision size of a level, `(lift, radius)` (`func_80800098_basnowball`; O6: the original
/// writes the pair through two out-pointers).
///
/// # Panics
///
/// "snowball level out of range".
#[doc(alias = "func_80800098_basnowball")]
pub fn collision_for_level<W: SnowballBounds>(world: &mut W, level: i32) -> (f32, f32) {
    world.level_collision(level_index(level))
}

/// Puts the collision's size and the probe's top to the health's level
/// (`func_808000C0_basnowball`; declared `int` without a `return`: nothing).
#[doc(alias = "func_808000C0_basnowball")]
pub fn apply_collision_size<W: SnowballBounds>(world: &mut W, player: PlayerSlot) {
    let level = world.health(player);
    let (lift, radius) = collision_for_level(world, level);
    let collision = &mut world.player_mut(player).collision;
    collision.set_size(lift, radius);
    collision.set_probe_top(lift);
}

/// Puts the camera's zoom scales to the health's level (`func_80800110_basnowball`; declared
/// `s32` without a `return`: nothing).
///
/// # Panics
///
/// "snowball level out of range".
#[doc(alias = "func_80800110_basnowball")]
pub fn apply_zoom_scales<W: SnowballBounds>(world: &mut W, player: PlayerSlot) {
    let level = world.health(player);
    let (flat, height) = world.level_zoom(level_index(level));
    world.set_zoom_scales(player, flat, height);
}

/// The pitch of the grow's and the shrink's sound for the scale the transition ends in: 1.2 at a
/// scale of 1, 0.95 at 3.
fn transition_pitch(to_scale: f32) -> f32 {
    remap_clamped(to_scale, 1.0, 3.0, 0.0, -0.5) + 1.2
}

/// Starts or ends a size transition (`func_808001B8_basnowball`; K&R): leaving the first mode
/// takes the level's scale as the target, leaving the transition lets the wobble ramp out, sets
/// the first hit sphere and restarts the rolling and the melting; the mode is stored (O7);
/// entering the steady mode takes the target as the scale, entering the transition starts the
/// second, the wobble and the sound.
#[doc(alias = "func_808001B8_basnowball")]
pub fn set_size_mode<W: SnowballBounds>(world: &mut W, player: PlayerSlot, mode: SnowballSizeMode) {
    let old = world.player(player).snowball.size_mode;
    if old == 0 {
        let level = world.health(player);
        let target = scale_for_level(world, level);
        world.player_mut(player).snowball.to_scale = target;
    } else if SnowballSizeMode::of(old) == Some(SnowballSizeMode::Changing) {
        let block = world.player_mut(player);
        block.wobble.ramp_out_when_full();
        let scale = block.snowball.scale;
        block
            .hit_spheres
            .set_radius(0, scale * SPHERE_RADIUS_PER_SCALE);
        block.snowball.rolled_distance = 0.0;
        block.snowball.melt_timer = MELT_SECONDS;
    }
    world.player_mut(player).snowball.size_mode = mode as u8;
    match mode {
        SnowballSizeMode::Steady => {
            let form = &mut world.player_mut(player).snowball;
            form.scale = form.to_scale;
        }
        SnowballSizeMode::Changing => start_transition(world, player),
    }
}

/// The second mode's start: the time, the scales, the wobble and the sound.
fn start_transition<W: SnowballBounds>(world: &mut W, player: PlayerSlot) {
    let level = world.health(player);
    let target = scale_for_level(world, level);
    let block = world.player_mut(player);
    let form = &mut block.snowball;
    form.size_time = TRANSITION_SECONDS;
    form.from_scale = form.scale;
    form.to_scale = target;
    let (from, to) = (form.from_scale, form.to_scale);
    block.wobble.reset();
    block.wobble.set_ramp_times(0.2, 0.2);
    let pitch = transition_pitch(to);
    if from < to {
        world.player_mut(player).wobble.set_scale_range(1.0, 1.2);
        world.play_sound(player, GROW_SOUND, pitch, 14000);
    } else {
        world.player_mut(player).wobble.set_scale_range(1.0, 0.8);
        world.play_sound(player, SHRINK_SOUND, pitch, 14000);
    }
    world.player_mut(player).wobble.start();
    apply_collision_size(world, player);
    apply_zoom_scales(world, player);
}

/// Leaves the form (`basnowball_entrypoint_1`): the boost off, the hit spheres back, the flag
/// 0x3C clear, the model's scale 1, the collision's size and the probe's top back, the wobble
/// cleared and the camera's zoom scales 1.
#[doc(alias = "basnowball_entrypoint_1")]
#[doc(alias = "_basnowball_entrypoint_1")]
pub fn leave_snowball_form<W: SnowballBounds>(world: &mut W, player: PlayerSlot) {
    set_boost_mode(world, player, SnowballBoostMode::Off);
    let block = world.player_mut(player);
    block.hit_spheres.restore();
    block.flags.clear(PlayerFlagId::SNOWBALL_BOOST);
    block.model.set_scale(1.0);
    block.collision.reset_size();
    block.collision.set_probe_top(0.0);
    block.wobble.clear();
    world.set_zoom_scales(player, 1.0, 1.0);
}

/// Enters the form (`basnowball_entrypoint_2`): the wobble stopped, the counters and the boost's
/// bytes reset, the boost mode 1, the rolling speed and angle 0, the roll state settling, the
/// size mode steady, the model's scale, the hit spheres saved and sized, the collision's size and
/// the camera's zoom scales.
#[doc(alias = "basnowball_entrypoint_2")]
#[doc(alias = "_basnowball_entrypoint_2")]
pub fn enter_snowball_form<W: SnowballBounds>(world: &mut W, player: PlayerSlot) {
    let block = world.player_mut(player);
    block.wobble.stop();
    let form = &mut block.snowball;
    form.rolled_distance = 0.0;
    form.melt_timer = MELT_SECONDS;
    form.boost_mode = 0;
    form.boost_requested = false;
    set_boost_mode(world, player, SnowballBoostMode::Cruising);
    let form = &mut world.player_mut(player).snowball;
    form.roll_speed = 0.0;
    form.roll_angle = 0.0;
    form.roll_state = 0;
    form.set_roll_state(SnowballRollState::Settling);
    form.size_mode = 0;
    set_size_mode(world, player, SnowballSizeMode::Steady);
    let block = world.player_mut(player);
    let scale = block.snowball.scale;
    block.model.set_scale(scale);
    block.hit_spheres.save();
    block
        .hit_spheres
        .set_radius(0, scale * SPHERE_RADIUS_PER_SCALE);
    block.hit_spheres.set_radius(1, 0.0);
    apply_collision_size(world, player);
    apply_zoom_scales(world, player);
}

/// The roll angle (`basnowball_entrypoint_3`).
#[doc(alias = "basnowball_entrypoint_3")]
pub fn roll_angle<W: SnowballBounds>(world: &W, player: PlayerSlot) -> f32 {
    world.player(player).snowball.roll_angle()
}

/// The size factor (`basnowball_entrypoint_4`).
#[doc(alias = "basnowball_entrypoint_4")]
pub fn snowball_scale<W: SnowballBounds>(world: &W, player: PlayerSlot) -> f32 {
    world.player(player).snowball.scale()
}

/// Whether the snowball is at its full size (`basnowball_entrypoint_6`; no caller in the game).
#[doc(alias = "basnowball_entrypoint_6")]
pub fn at_full_size<W: SnowballBounds>(world: &mut W, player: PlayerSlot) -> bool {
    world.health(player) >= FULL_HEALTH
}

/// The health from 1..5 to 0..1 (`basnowball_entrypoint_5`; `TransformationsWorld::
/// snowball_size_for_health`). The original is declared `void` and the callers read the value
/// it leaves in `$f0` \[D\]: the port returns it.
#[doc(alias = "basnowball_entrypoint_5")]
pub fn size_for_health<W: SnowballBounds>(world: &mut W, player: PlayerSlot) -> f32 {
    remap_clamped(world.health(player) as f32, 1.0, 5.0, 0.0, 1.0)
}

/// The deferred call that melts the last level away (`basnowball_entrypoint_11`): the word is the
/// slot of the player; it takes a hit of the kind 3.
#[doc(alias = "basnowball_entrypoint_11")]
pub fn melt_away<W: SnowballBounds>(world: &mut W, slot: i32) {
    world.hit_by_slot(PlayerSlot(slot), 3);
}

/// Throws four lumps of snow off the ball (`basnowball_entrypoint_10`; `TransformationsWorld::
/// spawn_snowball_debris`): a shared emitter runs the debris' script above the ball, then four
/// lumps start at the table's offsets scaled by the ball's size.
#[doc(alias = "basnowball_entrypoint_10")]
pub fn spawn_snowball_debris<W: SnowballBounds>(world: &mut W, player: PlayerSlot) {
    let shared = world.slot_emitter(7);
    let scale = world.player(player).snowball.scale;
    let mut position = world.player(player).position.get();
    position.y += SPHERE_RADIUS_PER_SCALE * scale;
    let emitter = world.start_particle_script(shared, &position, 1.0, scripts::DEBRIS);
    world.configure_emitter(
        emitter,
        EmitterSetting::StartSizeRange(0.5 * scale, 0.5 * scale),
    );
    world.configure_emitter(
        emitter,
        EmitterSetting::EndSizeRange(1.1 * scale, 1.1 * scale),
    );
    let lifetime = 0.175 * scale + 0.6;
    world.configure_emitter(emitter, EmitterSetting::LifetimeRange(lifetime, lifetime));
    for index in 0..4 {
        let offset = world.debris_offset(index);
        let mut start = Vec3::ZERO;
        vec3::copy(&mut start, &position);
        start.x += offset[0] * scale;
        start.z += offset[1] * scale;
        world.configure_emitter(emitter, EmitterSetting::Origin(start));
        world.set_initial_rotation(emitter, 0, 0, truncate_to_i32(offset[2]) as i16);
        world.spawn_particles(emitter, 1);
    }
}

/// The puffs of the boost's trail (`func_808007CC_basnowball`; K&R): a shared emitter, one puff
/// per level and one, each at a random direction in the cone behind the ball.
#[doc(alias = "func_808007CC_basnowball")]
pub fn spawn_boost_trail<W: SnowballBounds>(world: &mut W, player: PlayerSlot) {
    let emitter = world.slot_emitter(9);
    let scale = world.player(player).snowball.scale;
    let mut position = world.player(player).position.get();
    let height = scale * 58.0;
    position.y += height;
    let size = scale * 0.15 + 0.3;
    world.configure_emitter(emitter, EmitterSetting::StartSizeRange(size, size));
    let yaw = world.player(player).yaw.get() + 90.0;
    let count = (world.health(player) + 1) as f32;
    let mut puff = 0;
    while (puff as f32) < count {
        let mut start = Vec3::ZERO;
        vec3::copy(&mut start, &position);
        let pitch = world.random_in(0.0, 90.0);
        let heading = normalize_degrees(world.random_in(0.0, 180.0) + yaw);
        vec3::add_assign_direction(&mut start, pitch, heading, height);
        world.run_particle_script(emitter, &start, 1.0, scripts::BOOST_PUFF);
        puff += 1;
    }
}

/// The snow the rolling ball throws up (`func_8080099C_basnowball`): a shared emitter, a
/// cylinder and a box of velocities by the ball's size, one random rotation, one script.
#[doc(alias = "func_8080099C_basnowball")]
pub fn spawn_roll_snow<W: SnowballBounds>(world: &mut W, player: PlayerSlot) {
    let emitter = world.slot_emitter(7);
    let position = world.player(player).position.get();
    let scale = world.player(player).snowball.scale;
    let size_min = scale * 30.0 + 5.0;
    let speed_min = scale * 100.0 + 200.0;
    let end_size = scale * 0.5 + 0.6;
    let short = |value: f32| truncate_to_i32(value) as i16; // lint: allow(float-as-int) checked conversion, then the original's narrowing
    world.set_spawn_cylinder(
        emitter,
        [short(size_min), short(size_min + 10.0)],
        [0x3C, 0x41],
    );
    world.configure_emitter(
        emitter,
        EmitterSetting::VelocityBox(
            [-10, short(speed_min), -10],
            [10, short(speed_min + 50.0), 10],
        ),
    );
    world.configure_emitter(emitter, EmitterSetting::EndSizeRange(end_size, end_size));
    let rotation = world.random_in(0.0, 359.0);
    world.set_initial_rotation(emitter, 0, 0, short(rotation));
    world.run_particle_script(emitter, &position, 1.0, scripts::ROLL_SNOW);
}

/// The melting or the growing of a frame (the first part of `basnowball_entrypoint_12`): on a
/// hot map, in a state that melts, the level's timer runs and a level is lost (the last one
/// melts the ball away, deferred); otherwise rolling on snow throws snow and grows the ball one
/// level per 1000 units.
fn melt_or_grow<W: SnowballBounds>(world: &mut W, player: PlayerSlot, delta: f32) {
    let melts = world.map_melts_snow() && {
        let table = &world.players().state_table;
        !world.player(player).state.current_has(table, NO_MELT)
    };
    if melts {
        let level = world.health(player);
        let form = &mut world.player_mut(player).snowball;
        if level > 0 && SnowballSizeMode::of(form.size_mode) == Some(SnowballSizeMode::Steady) {
            form.melt_timer -= delta;
            if form.melt_timer < 0.0 {
                if level == 1 {
                    let slot = world.player(player).slot.0;
                    world.defer_call(player, melt_away::<W>, slot);
                } else {
                    form.melt_timer = MELT_SECONDS;
                    world.change_health(player, -1);
                }
            }
        }
    } else if world.on_surface_kind(player, 3)
        && world.player(player).is_stable()
        && SNOW_SPEED < world.player(player).snowball.roll_speed
    {
        spawn_roll_snow(world, player);
        let steady = SnowballSizeMode::of(world.player(player).snowball.size_mode)
            == Some(SnowballSizeMode::Steady);
        if world.health(player) < world.max_health(player) && steady {
            let step = world.player(player).collision.displacement();
            let form = &mut world.player_mut(player).snowball;
            form.rolled_distance += vec3::length(&step);
            if GROW_DISTANCE < form.rolled_distance {
                form.rolled_distance = 0.0;
                world.change_health(player, 1);
                world.start_track(GROW_JINGLE);
            }
        }
    }
}

/// The size of a frame (the second part of `basnowball_entrypoint_12`): in the steady mode a
/// level's scale that differs from the ball's starts a transition (a shrinking one at once, a
/// growing one only where the grown ball touches no wall); in a transition the scale follows the
/// time, the first hit sphere follows the scale and the end of the time ends the transition.
fn update_size<W: SnowballBounds>(world: &mut W, player: PlayerSlot) {
    match SnowballSizeMode::of(world.player(player).snowball.size_mode) {
        Some(SnowballSizeMode::Steady) => {
            let level = world.health(player);
            let target = scale_for_level(world, level);
            let scale = world.player(player).snowball.scale;
            if target != scale {
                let (lift, radius) = collision_for_level(world, level);
                let change = if target < scale {
                    true
                } else {
                    !world.touches_wall(player, lift, radius)
                };
                if change {
                    set_size_mode(world, player, SnowballSizeMode::Changing);
                }
            }
        }
        Some(SnowballSizeMode::Changing) => {
            let frame = *world.frame_time();
            let block = world.player_mut(player);
            let form = &mut block.snowball;
            form.scale = remap_clamped(form.size_time, 0.0, 1.0, form.to_scale, form.from_scale);
            let scale = form.scale;
            block
                .hit_spheres
                .set_radius(0, scale * SPHERE_RADIUS_PER_SCALE);
            if frame.step_timer(&mut block.snowball.size_time) {
                set_size_mode(world, player, SnowballSizeMode::Steady);
            }
        }
        None => {}
    }
}

/// The division by the scale stops the game when the scale is 0 (a glitch candidate: the table's
/// scales are at least 1, so only a block that was written otherwise gets there).
#[track_caller]
fn stop_on_zero_scale(speed: f32, scale: f32) {
    if speed == 0.0 && scale == 0.0 {
        float_trap(format_args!("snowball roll angle (settling): 0 / 0"));
    }
}

/// The roll angle while the ball rolls: it follows the speed over the scale.
fn rolling_angle(angle: f32, speed: f32, scale: f32, delta: f32) -> f32 {
    normalize_degrees(angle + speed / scale * delta)
}

/// The roll angle while it settles: none at 0, else it turns on by at least 1.5 degrees, slower
/// the less is left of the turn; a wrap past the start is the completed turn and ends at 0.
fn settling_angle(angle: f32, settle_speed: f32, scale: f32, delta: f32) -> f32 {
    if angle == 0.0 {
        return angle;
    }
    stop_on_zero_scale(settle_speed, scale);
    let start = angle;
    let deceleration = min_f32(settle_speed / scale, (360.0 - start) * SETTLE_DECELERATION);
    let step = max_f32(deceleration * delta, SETTLE_STEP_FLOOR);
    let next = normalize_degrees(step + angle);
    if next < start { 0.0 } else { next }
}

/// The roll of a frame (the third part of `basnowball_entrypoint_12`).
fn update_roll<W: SnowballBounds>(world: &mut W, player: PlayerSlot, delta: f32) {
    let form = &mut world.player_mut(player).snowball;
    match SnowballRollState::of(form.roll_state) {
        Some(SnowballRollState::Rolling) => {
            form.roll_angle = rolling_angle(form.roll_angle, form.roll_speed, form.scale, delta);
        }
        Some(SnowballRollState::Settling) => {
            form.roll_angle = settling_angle(form.roll_angle, form.settle_speed, form.scale, delta);
        }
        None => {}
    }
}

/// The boost of a frame (the last part of `basnowball_entrypoint_12`): while boosting, no request
/// ends it (the function returns), a request throws the trail's puffs; otherwise a request starts
/// it; the request is cleared.
fn update_boost<W: SnowballBounds>(world: &mut W, player: PlayerSlot) {
    let form = &world.player(player).snowball;
    let (mode, requested) = (SnowballBoostMode::of(form.boost_mode), form.boost_requested);
    if mode == Some(SnowballBoostMode::Boosting) {
        if !requested {
            set_boost_mode(world, player, SnowballBoostMode::Cruising);
            return;
        }
        spawn_boost_trail(world, player);
        world.player_mut(player).snowball.boost_requested = false;
    } else if requested {
        set_boost_mode(world, player, SnowballBoostMode::Boosting);
        world.player_mut(player).snowball.boost_requested = false;
    }
}

/// One frame of the block (`basnowball_entrypoint_12`): melting or growing, the size, the roll,
/// the roll's bone override, the model's scale, the wobble and the boost, in the original's
/// order.
#[doc(alias = "basnowball_entrypoint_12")]
#[doc(alias = "_basnowball_entrypoint_12")]
pub fn update_snowball_form<W: SnowballBounds>(world: &mut W, player: PlayerSlot) {
    let delta = world.frame_time().delta();
    melt_or_grow(world, player, delta);
    update_size(world, player);
    update_roll(world, player, delta);
    let overrides = world.snowball_bone_overrides(player);
    world.snowball_set_bone_weight(overrides, 1.0);
    let angle = world.player(player).snowball.roll_angle;
    world.snowball_add_bone_rotation(overrides, ROLL_BONE, 1.0, Vec3::new(angle, 0.0, 0.0));
    let scale = world.player(player).snowball.scale;
    world.player_mut(player).model.set_scale(scale);
    world.update_wobble(player);
    update_boost(world, player);
}

#[cfg(test)]
mod tests {
    use super::{
        SnowballBoostMode, SnowballForm, SnowballRollState, level_index, rolling_angle,
        settling_angle, transition_pitch,
    };

    #[test]
    #[should_panic(expected = "snowball level out of range")]
    fn a_level_below_the_table_stops() {
        level_index(-1);
    }

    #[test]
    #[should_panic(expected = "snowball level out of range")]
    fn a_level_above_the_table_stops() {
        level_index(6);
    }

    #[test]
    #[should_panic(expected = "floating-point exception: snowball roll angle (settling)")]
    fn settling_at_a_speed_and_a_scale_of_zero_stops() {
        settling_angle(10.0, 0.0, 0.0, 0.5);
    }

    #[test]
    fn the_six_levels_are_the_rows() {
        for level in 0..6 {
            assert_eq!(level_index(level), level as usize);
        }
    }

    #[test]
    fn a_boost_request_is_kept_until_the_update() {
        let mut form = SnowballForm::default();
        form.request_boost();
        assert!(form.boost_requested);
    }

    #[test]
    fn settling_takes_the_rolling_speed_with_a_floor_of_300() {
        let mut form = SnowballForm {
            roll_speed: 120.0,
            ..SnowballForm::default()
        };
        form.set_settling(true);
        assert_eq!(form.roll_state, SnowballRollState::Settling as u8);
        assert_eq!(form.settle_speed, 300.0);
        form.set_settling(false);
        assert_eq!(form.roll_state, SnowballRollState::Rolling as u8);
        form.roll_speed = 500.0;
        form.set_settling(true);
        assert_eq!(form.settle_speed, 500.0);
    }

    #[test]
    fn settling_again_keeps_the_speed_it_took() {
        let mut form = SnowballForm {
            roll_speed: 400.0,
            ..SnowballForm::default()
        };
        form.set_settling(true);
        form.roll_speed = 900.0;
        form.set_settling(true);
        assert_eq!(form.settle_speed, 400.0);
    }

    #[test]
    fn rolling_again_does_not_touch_the_settle_speed() {
        let mut form = SnowballForm {
            roll_state: SnowballRollState::Rolling as u8,
            settle_speed: 77.0,
            ..SnowballForm::default()
        };
        form.set_roll_state(SnowballRollState::Rolling);
        assert_eq!(form.settle_speed, 77.0);
    }

    #[test]
    fn the_getters_read_the_block() {
        let form = SnowballForm {
            roll_angle: 12.5,
            scale: 2.0,
            ..SnowballForm::default()
        };
        assert_eq!(form.roll_angle(), 12.5);
        assert_eq!(form.scale(), 2.0);
    }

    #[test]
    fn the_rolling_speed_is_stored() {
        let mut form = SnowballForm::default();
        form.set_roll_speed(33.0);
        assert_eq!(form.roll_speed, 33.0);
    }

    #[test]
    fn the_rolling_angle_advances_by_speed_over_scale_times_the_step() {
        assert_eq!(rolling_angle(10.0, 200.0, 2.0, 0.5), 60.0);
        // It wraps at 360.
        let wrapped = rolling_angle(350.0, 200.0, 1.0, 0.1);
        assert!((wrapped - 10.0).abs() < 1e-3);
    }

    #[test]
    fn the_settling_angle_rests_at_zero() {
        assert_eq!(settling_angle(0.0, 500.0, 1.0, 0.1), 0.0);
    }

    #[test]
    fn the_settling_angle_turns_by_at_least_one_and_a_half_degrees() {
        // The deceleration is tiny (settle speed 1): the floor of 1.5 degrees applies.
        assert_eq!(settling_angle(10.0, 1.0, 1.0, 0.01), 11.5);
        // A large deceleration moves further.
        assert!(settling_angle(10.0, 3000.0, 1.0, 0.1) > 11.5);
    }

    #[test]
    fn the_settling_angle_ends_at_zero_after_the_wrap() {
        // 359 + at least 1.5 passes 360: the turn is complete.
        assert_eq!(settling_angle(359.0, 1.0, 1.0, 0.01), 0.0);
        // Just short of the wrap it keeps turning.
        let next = settling_angle(350.0, 1.0, 1.0, 0.01);
        assert_eq!(next, 351.5);
    }

    #[test]
    fn the_settling_deceleration_is_limited_by_the_angle_left() {
        // (360 - 355) * 7 = 35 limits the deceleration below settle speed / scale: 3.5 degrees.
        let next = settling_angle(355.0, 3000.0, 1.0, 0.1);
        assert_eq!(next, 358.5);
        let below = settling_angle(300.0, 100.0, 2.0, 0.1);
        // 100 / 2 = 50 deceleration; 50 * 0.1 = 5 degrees.
        assert_eq!(below, 305.0);
    }

    #[test]
    fn the_transition_pitch_falls_with_the_scale() {
        assert_eq!(transition_pitch(1.0), 1.2);
        assert!((transition_pitch(3.0) - 0.7).abs() < 1e-6);
        assert_eq!(transition_pitch(0.5), 1.2);
        assert!((transition_pitch(5.0) - 0.7).abs() < 1e-6);
    }

    #[test]
    fn the_boost_mode_keeps_its_byte() {
        let form = SnowballForm {
            boost_mode: SnowballBoostMode::Boosting as u8,
            ..SnowballForm::default()
        };
        assert_eq!(
            SnowballBoostMode::of(form.boost_mode),
            Some(SnowballBoostMode::Boosting)
        );
    }
}
