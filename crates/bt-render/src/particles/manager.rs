//! The list of emitters, the per-frame update of their particles and the
//! draw passes.
//!
//! Ported from `core2/1E8DFA0.c` (decomp `dd255b2`): 15 functions of its 17.
//! The two that are not ported, `func_800B5548` and `func_800B562C`, defrag
//! an emitter and the list through the heap (`none::replaced_by_std`,
//! ARCHITECTURE §5): Rust allocations do not move.
//!
//! # What the original does
//!
//! Emitters are created by `func_800B53A4` and kept in a heap array of
//! pointers (`D_80127F10`, the count `D_80127F18`). The game loop calls the
//! update (`func_800B50F0`) and the draw passes (`func_800B525C`,
//! `func_800B52EC`, `func_800B537C`) once per frame. The update ages,
//! fades, animates and moves every particle of every emitter
//! (`func_800B4790`), lets them bounce on the floor (`func_800B46B0`),
//! spawns new ones, and frees the emitters that have run out. A shared
//! cooldown keeps the bounce sounds of one frame from piling up.
//!
//! # Shape of the port
//!
//! | Original global | Rust |
//! |---|---|
//! | `D_80127F10`, `D_80127F18` | [`EmitterManager::emitters`] (`None` is a NULL array) |
//! | `D_80127F14` | [`EmitterManager::bounce_sound_cooldown`] |
//! | `D_80127F1C` | [`EmitterManager::update_enabled`] |
//! | `D_80127F1D`, `D_80127F1A` | [`EmitterManager::reflection_plane`] |
//!
//! | Original | Rust |
//! |---|---|
//! | `func_800B46B0` | [`floor_hit`] |
//! | `func_800B4790` | [`update_emitter`] |
//! | `func_800B5028` | [`EmitterManager::create_list`] |
//! | `func_800B5054` | [`EmitterManager::free_all`] |
//! | `func_800B50F0` | [`EmitterManager::update`] |
//! | `func_800B525C` | [`EmitterManager::draw_second_pass`] |
//! | `func_800B52EC` | [`EmitterManager::draw_first_pass`] |
//! | `func_800B537C` | [`EmitterManager::draw`] |
//! | `func_800B53A4` | [`EmitterManager::add`] |
//! | `func_800B5450` | [`EmitterManager::remove`] |
//! | `func_800B5534` | [`EmitterManager::keep_when_finished`] |
//! | `func_800B553C` | [`EmitterManager::free_when_finished`] |
//! | `func_800B5654` | [`EmitterManager::set_update_state`] |
//! | `func_800B5680` | [`EmitterManager::set_reflection_plane`] |
//! | `func_800B5698` | [`EmitterManager::reflection_plane`] |
//!
//! An emitter is addressed by an [`EmitterId`], which stands for the
//! pointer of the original: it stays the same while the array is
//! rearranged. The array keeps the order of the original, including the
//! rearrangement of a removal (the last emitter moves into the hole), so
//! that the update and the draw passes visit the emitters in the
//! original's order (R-4.10).
//!
//! # Equivalence decisions
//!
//! - **The heap.** The array grows by one element per emitter through
//!   `heap_realloc` and shrinks the same way; the emitters are heap blocks.
//!   They are a `Vec` of owned emitters here (D-20).
//! - **The delta time** (`func_800D8FF8`) is an argument, read once by the
//!   caller: the function only reads the frame time, and it returns the same
//!   value in a frame.
//! - **Callbacks.** The floor test, the sound of a bounce, the height of
//!   the water and the last-bounce callback of an emitter go through
//!   [`ParticleEnvironment`] and [`BounceCallback`](super::emitter::BounceCallback).
//! - **`func_800B5450`** compares the pointer with the array element at
//!   `i` before it tests `i` against the count, so it reads one element past
//!   the array when the emitter is not in it; the value is not used.
//! - **Unverified loops.** The loops over the live particles
//!   ([`update_emitter`], [`EmitterManager::update`]'s removal of finished
//!   emitters through the particle range) walk raw pointers into the
//!   emitter's block. The harness cannot build such a state (a pointer into
//!   the middle of an object is not covered), so these functions are
//!   ported, and compared only where the live range is empty (category A); see the
//!   report.
//! - **No caller.** `func_800B537C`, `func_800B553C` (decomp `dd255b2`).

use bt_core::math::float::truncate_to_i32;
use bt_core::math::rng::Rng;
use bt_core::math::scalar::abs_f32;
use bt_core::math::vec3::{self, ShortVec3, Vec3};

use super::draw::{self, ParticleRenderer};
use super::emitter::{
    ASSET_TYPE_SPRITE, AnimationMode, Emitter, EmitterSettings, NO_CEILING, NO_FLOOR, Particle,
    SpawnMode, flag, truncate_to_i16,
};
use crate::gfx::display_list::DisplayList;

/// The pointer of the original that names an emitter: it stays the same for
/// the emitter's life and is never reused.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct EmitterId(pub u32);

/// An emitter in the list, with its id.
#[derive(Debug, Clone)]
pub struct ManagedEmitter {
    /// The pointer of the original.
    pub id: EmitterId,
    /// The emitter.
    pub emitter: Emitter,
}

/// The time the bounce sound is suppressed for after one has played, in
/// seconds.
pub const BOUNCE_SOUND_COOLDOWN: f32 = 0.25;

/// The raycast flags of a floor test (mask of the map's collision
/// categories); with [`flag::RAYCAST_WITH_WATER`] one more category.
pub const FLOOR_RAYCAST_MASK: u32 = 0x40_0000;
/// The mask of a floor test of an emitter with [`flag::RAYCAST_WITH_WATER`].
pub const FLOOR_RAYCAST_MASK_WITH_WATER: u32 = 0x42_0021;

/// The map in which the particle update runs: the next map of the world's
/// map change (`gsworldDll_entrypoint_3` passes the current and the next).
pub const UPDATE_MAP: i32 = 2;

/// The height above a particle's position from which its floor test starts.
const FLOOR_PROBE_HEIGHT: f32 = 50.0;

/// 1/256: converts 8.8 fixed point to a float.
const FIXED_POINT_UNIT: f32 = 0.003_906_25;

/// What the particles ask of the rest of the game.
pub trait ParticleEnvironment {
    /// The height of the water of a source: the original's
    /// `_idwater_entrypoint_1` (an overlay entry point).
    fn water_height(&mut self, source: i32) -> i32;

    /// Plays the sound of a bounce: the original's `func_800C3FC0`
    /// (`bt_audio`).
    fn play_bounce_sound(&mut self, sound: i16, pitch: f32, volume: i32);

    /// Casts a ray from `from` to `to` against the map: the original's
    /// `func_800BEF00` (`bt_game::world`). It also writes the point of the
    /// hit, which the callers do not read.
    fn raycast(&mut self, from: &Vec3, to: &Vec3, mask: u32) -> bool;
}

/// The emitters and the state of the particle system.
#[derive(Debug, Clone, Default)]
pub struct EmitterManager {
    /// The emitters in the array's order; `None` while there is no array.
    pub emitters: Option<Vec<ManagedEmitter>>,
    next_id: u32,
    /// The time left before another bounce sound may play, in seconds.
    pub bounce_sound_cooldown: f32,
    /// Whether the update runs (`func_800B5654`).
    pub update_enabled: bool,
    /// The height of the reflection plane while one is active.
    reflection_plane: Option<i16>,
}

impl EmitterManager {
    /// The state of the game's `.bss` (no array, zeros).
    pub fn new() -> EmitterManager {
        EmitterManager::default()
    }

    /// Creates the empty array of emitters.
    #[doc(alias = "func_800B5028")]
    pub fn create_list(&mut self) {
        self.emitters = Some(Vec::new());
    }

    /// Frees all emitters and the array, and deactivates the reflection
    /// plane.
    #[doc(alias = "func_800B5054")]
    pub fn free_all(&mut self) {
        self.emitters = None;
        self.reflection_plane = None;
    }

    /// The emitter with the id, if it is in the list.
    pub fn get(&self, id: EmitterId) -> Option<&Emitter> {
        self.emitters
            .as_ref()?
            .iter()
            .find(|entry| entry.id == id)
            .map(|entry| &entry.emitter)
    }

    /// The emitter with the id, if it is in the list.
    pub fn get_mut(&mut self, id: EmitterId) -> Option<&mut Emitter> {
        self.emitters
            .as_mut()?
            .iter_mut()
            .find(|entry| entry.id == id)
            .map(|entry| &mut entry.emitter)
    }

    /// Adds an emitter with room for `capacity` particles to the array and
    /// returns its id. The emitter is freed when it has run out.
    ///
    /// # Panics
    ///
    /// Without an array (the original reallocates a NULL block, which the
    /// heap treats as an allocation; the game creates the array first).
    #[doc(alias = "func_800B53A4")]
    pub fn add(&mut self, capacity: i32, rng: &mut Rng) -> EmitterId {
        let plane = self.reflection_plane();
        let mut emitter = Emitter::new(capacity, plane, rng);
        emitter.settings.free_when_finished = true;
        let id = EmitterId(self.next_id);
        self.next_id += 1;
        self.emitters
            .as_mut()
            .expect("the emitter list was not created")
            .push(ManagedEmitter { id, emitter });
        id
    }

    /// Frees an emitter and removes it from the array; the last emitter
    /// moves into its place. Does nothing for an emitter that is not in the
    /// array.
    #[doc(alias = "func_800B5450")]
    pub fn remove(&mut self, id: EmitterId) {
        let Some(list) = self.emitters.as_mut() else {
            return;
        };
        if let Some(index) = list.iter().position(|entry| entry.id == id) {
            list.swap_remove(index);
        }
    }

    /// Updates the emitter with the id once, with the manager's switch and
    /// bounce sound cooldown: the step [`run_script_then_update`] takes
    /// after its script. Unlike [`update`](Self::update), it neither counts
    /// the cooldown down nor frees the emitter.
    ///
    /// [`run_script_then_update`]: super::script::run_script_then_update
    ///
    /// # Panics
    ///
    /// When the emitter is not in the list.
    pub fn update_one(
        &mut self,
        id: EmitterId,
        environment: &mut impl ParticleEnvironment,
        delta: f32,
        rng: &mut Rng,
    ) {
        let entry = self
            .emitters
            .iter_mut()
            .flatten()
            .find(|entry| entry.id == id)
            .expect("the emitter is in the list");
        update_emitter(
            &mut entry.emitter,
            environment,
            self.update_enabled,
            delta,
            &mut self.bounce_sound_cooldown,
            rng,
        );
    }

    /// Clears the flag that makes the emitter free itself when it has run
    /// out (the emitters of the shared cache are freed by their owner).
    #[doc(alias = "func_800B5534")]
    pub fn keep_when_finished(&mut self, id: EmitterId) {
        if let Some(emitter) = self.get_mut(id) {
            emitter.settings.free_when_finished = false;
        }
    }

    /// Sets the flag that makes the emitter free itself when it has run out.
    ///
    /// No caller in the game (decomp `dd255b2`).
    #[doc(alias = "func_800B553C")]
    pub fn free_when_finished(&mut self, id: EmitterId) {
        if let Some(emitter) = self.get_mut(id) {
            emitter.settings.free_when_finished = true;
        }
    }

    /// Counts the bounce sound cooldown down by `delta` seconds, updates
    /// every emitter and frees those that have run out:
    /// [`update_emitters`](Self::update_emitters), then
    /// [`remove_finished`](Self::remove_finished).
    #[doc(alias = "func_800B50F0")]
    pub fn update(
        &mut self,
        environment: &mut impl ParticleEnvironment,
        delta: f32,
        rng: &mut Rng,
    ) {
        self.update_emitters(environment, delta, rng);
        self.remove_finished();
    }

    /// The first step of [`update`](Self::update): counts the cooldown down,
    /// updates every emitter and marks as finished those that have run out
    /// (stopped, no live particle, and freed when finished).
    pub fn update_emitters(
        &mut self,
        environment: &mut impl ParticleEnvironment,
        delta: f32,
        rng: &mut Rng,
    ) {
        if self.bounce_sound_cooldown < delta {
            self.bounce_sound_cooldown = 0.0;
        } else {
            self.bounce_sound_cooldown -= delta;
        }
        let Some(list) = self.emitters.as_mut() else {
            return;
        };
        for entry in list.iter_mut() {
            let emitter = &mut entry.emitter;
            update_emitter(
                emitter,
                environment,
                self.update_enabled,
                delta,
                &mut self.bounce_sound_cooldown,
                rng,
            );
            emitter.settings.finished = emitter.settings.free_when_finished
                && emitter.settings.spawn_mode == SpawnMode::Stopped
                && emitter.live_end == 0;
        }
    }

    /// The second step of [`update`](Self::update): removes the emitters
    /// marked as finished, each by moving the last emitter into its place,
    /// and returns them in the order it removed them, with the state the
    /// update left them in.
    pub fn remove_finished(&mut self) -> Vec<ManagedEmitter> {
        let mut removed = Vec::new();
        let Some(list) = self.emitters.as_mut() else {
            return removed;
        };
        let mut index = 0;
        while index < list.len() {
            if list[index].emitter.settings.finished {
                removed.push(list.swap_remove(index));
            } else {
                index += 1;
            }
        }
        removed
    }

    /// Draws the emitters that are drawn in the second pass.
    #[doc(alias = "func_800B525C")]
    pub fn draw_second_pass(
        &mut self,
        renderer: &mut impl ParticleRenderer,
        list: &mut DisplayList,
    ) {
        self.draw_pass(renderer, list, flag::SECOND_PASS);
    }

    /// Draws the emitters that are drawn in the first pass.
    #[doc(alias = "func_800B52EC")]
    pub fn draw_first_pass(
        &mut self,
        renderer: &mut impl ParticleRenderer,
        list: &mut DisplayList,
    ) {
        self.draw_pass(renderer, list, 0);
    }

    /// Draws all emitters: the second pass, then the first.
    ///
    /// No caller in the game (decomp `dd255b2`).
    #[doc(alias = "func_800B537C")]
    pub fn draw(&mut self, renderer: &mut impl ParticleRenderer, list: &mut DisplayList) {
        self.draw_second_pass(renderer, list);
        self.draw_first_pass(renderer, list);
    }

    fn draw_pass(
        &mut self,
        renderer: &mut impl ParticleRenderer,
        list: &mut DisplayList,
        pass: u16,
    ) {
        let Some(emitters) = self.emitters.as_mut() else {
            return;
        };
        for entry in emitters.iter_mut() {
            draw::draw_emitter(&mut entry.emitter, renderer, list, pass);
        }
    }

    /// The world's map change (`gsworldDll_entrypoint_3` passes the current
    /// and the next map): enables the update when the next map is
    /// [`UPDATE_MAP`], disables it otherwise. The current map is not used.
    #[doc(alias = "func_800B5654")]
    pub fn set_update_state(&mut self, _current_map: i32, next_map: i32) {
        self.update_enabled = next_map == UPDATE_MAP;
    }

    /// Sets the height of the reflection plane and activates it. The
    /// original's parameter is named for a map; the callers pass a height
    /// (category D of the report).
    #[doc(alias = "func_800B5680")]
    pub fn set_reflection_plane(&mut self, height: i32) {
        self.reflection_plane = Some(height as i16);
    }

    /// The height of the reflection plane, if it is active.
    #[doc(alias = "func_800B5698")]
    pub fn reflection_plane(&self) -> Option<i16> {
        self.reflection_plane
    }
}

/// The floor test of a particle that moved from `probe` to `position`: with
/// no floor and no ceiling set, a raycast against the map; otherwise the
/// position is clamped to the ceiling or the floor. Returns whether the
/// particle hit something (and `position` may have changed).
#[doc(alias = "func_800B46B0")]
pub fn floor_hit(
    settings: &EmitterSettings,
    environment: &mut impl ParticleEnvironment,
    probe: &Vec3,
    position: &mut Vec3,
) -> bool {
    if settings.min_y == NO_FLOOR && settings.max_y == NO_CEILING {
        let mask = if settings.flags & flag::RAYCAST_WITH_WATER != 0 {
            FLOOR_RAYCAST_MASK_WITH_WATER
        } else {
            FLOOR_RAYCAST_MASK
        };
        return environment.raycast(probe, position, mask);
    }
    if settings.max_y != NO_CEILING && f32::from(settings.max_y) < position.y {
        position.y = f32::from(settings.max_y);
        return true;
    }
    if settings.min_y != NO_FLOOR && position.y < f32::from(settings.min_y) {
        position.y = f32::from(settings.min_y);
        return true;
    }
    false
}

/// Removes the particle at `index` from the live range: the last live
/// particle moves into its place. In a finite batch the room shrinks too.
fn remove_particle(emitter: &mut Emitter, index: usize) {
    emitter.live_end -= 1;
    emitter.particles[index] = emitter.particles[emitter.live_end];
    if emitter.settings.spawn_mode == SpawnMode::Batch {
        emitter.spawn_limit -= 1;
    }
}

/// Updates one emitter's particles and spawns new ones: age, fade, size,
/// frame, motion with damping, the water height, the floor test with the
/// bounce, and the emission. `delta` is the frame time; nothing happens
/// while `update_enabled` is false.
#[doc(alias = "func_800B4790")]
pub fn update_emitter(
    emitter: &mut Emitter,
    environment: &mut impl ParticleEnvironment,
    update_enabled: bool,
    delta: f32,
    bounce_sound_cooldown: &mut f32,
    rng: &mut Rng,
) {
    if !update_enabled {
        return;
    }
    let mut index = 0;
    while index < emitter.live_end {
        if update_particle(
            emitter,
            index,
            environment,
            delta,
            bounce_sound_cooldown,
            rng,
        ) {
            index += 1;
        }
    }
    emit(emitter, delta, rng);
}

/// Updates the live particle at `index`: age, fade, size, frame, motion, the
/// water height, and the floor test with its bounce. Returns whether the
/// particle is still at `index`; when it was removed, the last live particle
/// has taken its place.
fn update_particle(
    emitter: &mut Emitter,
    index: usize,
    environment: &mut impl ParticleEnvironment,
    delta: f32,
    bounce_sound_cooldown: &mut f32,
    rng: &mut Rng,
) -> bool {
    let settings = &emitter.settings;
    let particle = &mut emitter.particles[index];
    particle.age += delta;
    let lifetime = f32::from(particle.lifetime) * FIXED_POINT_UNIT;
    if lifetime <= particle.age {
        remove_particle(emitter, index);
        return false;
    }
    let t = particle.age / lifetime;
    particle.fade = fade_at(t, settings);
    particle.size = i32::from(particle.size_start).wrapping_add(truncate_to_i32(
        ((t * f32::from(particle.size_delta)) * FIXED_POINT_UNIT) * 256.0,
    )) as i16;
    if settings.asset_type == ASSET_TYPE_SPRITE {
        advance_frame(particle, settings, delta);
    }
    move_particle(particle, settings, delta);
    if settings.water_source != 0 {
        particle.position[1] = environment
            .water_height(settings.water_source)
            .wrapping_add(i32::from(settings.water_offset)) as i16;
    }
    let mut position = Vec3::default();
    vec3::short_to_float(&mut position, &to_short(&particle.position));
    if (settings.flags & flag::REMOVE_WHEN_NOT_DRAWN != 0) && !particle.active {
        remove_particle(emitter, index);
        return false;
    }
    particle.active = false;
    if particle.bounces == 0 {
        return true;
    }
    let probe = Vec3::new(
        f32::from(particle.position[0]),
        f32::from(particle.position[1]) + FLOOR_PROBE_HEIGHT,
        f32::from(particle.position[2]),
    );
    let hit = floor_hit(settings, environment, &probe, &mut position);
    let mut moved = ShortVec3::default();
    vec3::float_to_short(&mut moved, &position);
    particle.position = [moved.x, moved.y, moved.z];
    if !hit
        || !bounce(
            particle,
            settings,
            environment,
            &mut position,
            bounce_sound_cooldown,
            rng,
        )
    {
        return true;
    }
    if let Some(callback) = emitter.settings.last_bounce_callback {
        callback(&mut emitter.settings, &position);
    }
    remove_particle(emitter, index);
    false
}

/// The fade at the fraction `t` of a particle's life: rising to 1 until
/// `fade_in_end`, 1 until `fade_out_start`, then falling to 0.
fn fade_at(t: f32, settings: &EmitterSettings) -> f32 {
    if t < settings.fade_in_end {
        t / settings.fade_in_end
    } else if t <= settings.fade_out_start {
        1.0
    } else {
        1.0 - ((t - settings.fade_out_start) / (1.0 - settings.fade_out_start))
    }
}

/// Advances a sprite's frame by its rate. Past the last frame a looping
/// animation starts again and a held one stays on the last frame; other
/// modes do not animate.
fn advance_frame(particle: &mut Particle, settings: &EmitterSettings, delta: f32) {
    let looping = match settings.animation_mode {
        AnimationMode::LOOP => true,
        AnimationMode::HOLD_LAST => false,
        _ => return,
    };
    particle.frame = i32::from(particle.frame)
        .wrapping_add(truncate_to_i32(f32::from(particle.frame_rate) * delta))
        as i16;
    if (i32::from(particle.frame) >> 8) >= i32::from(settings.frame_count) {
        particle.frame = if looping {
            0
        } else {
            ((i32::from(settings.frame_count) << 8) - 0x100) as i16
        };
    }
}

/// Moves and turns a particle by its velocities and accelerates it, axis by
/// axis; then, with the damping flags, damps its velocity and its rotation.
fn move_particle(particle: &mut Particle, settings: &EmitterSettings, delta: f32) {
    for i in 0..3 {
        particle.position[i] = truncate_to_i16(
            f32::from(particle.position[i]) + f32::from(particle.velocity[i]) * delta,
        );
        particle.rotation[i] += f32::from(particle.angular_velocity[i]) * delta;
        particle.velocity[i] = truncate_to_i16(
            f32::from(particle.velocity[i]) + f32::from(particle.acceleration[i]) * delta,
        );
    }
    if settings.flags & flag::DAMP_VELOCITY != 0 {
        for velocity in &mut particle.velocity {
            *velocity = truncate_to_i16(f32::from(*velocity) * settings.damping);
        }
    }
    if settings.flags & flag::DAMP_ROTATION != 0 {
        for rotation in &mut particle.rotation {
            *rotation *= settings.damping;
        }
    }
}

/// The response of a particle that hit the floor or a limit: the bounce
/// sound (at most one per cooldown, louder the faster the particle falls), a
/// lift of two units, the restitution of the velocity, the size and the
/// angular velocity, and one bounce less. Returns whether that was the last
/// bounce.
fn bounce(
    particle: &mut Particle,
    settings: &EmitterSettings,
    environment: &mut impl ParticleEnvironment,
    position: &mut Vec3,
    bounce_sound_cooldown: &mut f32,
    rng: &mut Rng,
) -> bool {
    if settings.bounce_sound != 0 {
        let intensity = (abs_f32(f32::from(particle.velocity[1])) * 0.1).min(1.0);
        if *bounce_sound_cooldown == 0.0 {
            let pitch = rng.next_float_in(settings.bounce_pitch_min, settings.bounce_pitch_max);
            environment.play_bounce_sound(
                settings.bounce_sound,
                pitch,
                truncate_to_i32(settings.bounce_volume as f32 * intensity),
            );
            *bounce_sound_cooldown = BOUNCE_SOUND_COOLDOWN;
        }
    }
    particle.position[1] = particle.position[1].wrapping_add(2);
    position.y += 2.0;
    let restitution = settings.restitution;
    let damped = |value: i16| truncate_to_i16(f32::from(value) * restitution);
    particle.velocity[1] = truncate_to_i16(abs_f32(f32::from(particle.velocity[1])) * restitution);
    if settings.flags & flag::DAMP_HORIZONTAL_ON_BOUNCE != 0 {
        particle.velocity[0] = damped(particle.velocity[0]);
        particle.velocity[2] = damped(particle.velocity[2]);
    }
    if settings.flags & flag::KEEP_SIZE_ON_BOUNCE == 0 {
        particle.size_start = damped(particle.size_start);
        particle.size_delta = damped(particle.size_delta);
    }
    for angular in &mut particle.angular_velocity {
        *angular = damped(*angular);
    }
    particle.bounces = particle.bounces.wrapping_sub(1);
    particle.bounces == 0
}

/// The emission after the particles' update: a duration that runs out
/// stops the emitter; a continuous or batch emitter whose timer has run out
/// draws the next interval and spawns one particle if there is room, and a
/// batch without room stops.
fn emit(emitter: &mut Emitter, delta: f32, rng: &mut Rng) {
    let settings = &mut emitter.settings;
    if settings.duration > 0.0 {
        settings.duration -= delta;
        if settings.duration <= 0.0 {
            settings.spawn_mode = SpawnMode::Stopped;
        }
    }
    let batch = match settings.spawn_mode {
        SpawnMode::Continuous => false,
        SpawnMode::Batch => true,
        SpawnMode::Stopped => return,
    };
    settings.spawn_timer -= delta;
    if settings.spawn_timer <= 0.0 {
        settings.spawn_timer = rng.next_float_in(settings.interval_min, settings.interval_max);
        if emitter.live_end < emitter.spawn_limit {
            spawn_next(emitter, rng);
        } else if batch {
            emitter.settings.spawn_mode = SpawnMode::Stopped;
        }
    }
}

/// Spawns the particle at the live end and moves the end on.
fn spawn_next(emitter: &mut Emitter, rng: &mut Rng) {
    let index = emitter.live_end;
    emitter.live_end += 1;
    super::emitter::spawn_particle(&mut emitter.settings, &mut emitter.particles[index], rng);
}

fn to_short(position: &[i16; 3]) -> ShortVec3 {
    ShortVec3 {
        x: position[0],
        y: position[1],
        z: position[2],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::particles::emitter::{AssetCatalogue, EmitterSettings, SpawnShape};

    struct Quiet {
        sounds: Vec<(i16, f32, i32)>,
        raycast_hits: bool,
    }

    impl ParticleEnvironment for Quiet {
        fn water_height(&mut self, _: i32) -> i32 {
            100
        }

        fn play_bounce_sound(&mut self, sound: i16, pitch: f32, volume: i32) {
            self.sounds.push((sound, pitch, volume));
        }

        fn raycast(&mut self, _: &Vec3, _: &Vec3, _: u32) -> bool {
            self.raycast_hits
        }
    }

    struct Types;

    impl AssetCatalogue for Types {
        fn asset_type(&mut self, _: u16) -> u8 {
            0
        }

        fn frame_count(&mut self, _: u16) -> u8 {
            0
        }
    }

    fn quiet() -> Quiet {
        Quiet {
            sounds: Vec::new(),
            raycast_hits: false,
        }
    }

    fn emitter_with_one_particle(rng: &mut Rng) -> Emitter {
        let mut emitter = Emitter::new(4, None, rng);
        emitter.settings.spawn_shape = SpawnShape::Box;
        emitter.spawn(1, rng);
        let particle = &mut emitter.particles[0];
        particle.position = [10, 20, 30];
        particle.velocity = [256, -256, 0];
        particle.acceleration = [0, 0, 0];
        particle.lifetime = 256;
        particle.age = 0.0;
        particle.bounces = 0;
        emitter
    }

    #[test]
    fn a_particle_moves_by_its_velocity_times_the_delta() {
        let mut rng = Rng::new();
        let mut emitter = emitter_with_one_particle(&mut rng);
        emitter.settings.spawn_mode = SpawnMode::Stopped;
        let mut cooldown = 0.0;
        update_emitter(
            &mut emitter,
            &mut quiet(),
            true,
            0.5,
            &mut cooldown,
            &mut rng,
        );
        assert_eq!(emitter.particles[0].position, [138, -108, 30]);
        assert_eq!(emitter.particles[0].age, 0.5);
        assert_eq!(emitter.live_end, 1);
    }

    #[test]
    fn nothing_happens_while_the_update_is_disabled() {
        let mut rng = Rng::new();
        let mut emitter = emitter_with_one_particle(&mut rng);
        let before = emitter.particles[0];
        let mut cooldown = 0.0;
        update_emitter(
            &mut emitter,
            &mut quiet(),
            false,
            0.5,
            &mut cooldown,
            &mut rng,
        );
        assert_eq!(emitter.particles[0], before);
    }

    #[test]
    fn a_particle_that_is_too_old_is_replaced_by_the_last_one() {
        let mut rng = Rng::new();
        let mut emitter = emitter_with_one_particle(&mut rng);
        emitter.settings.spawn_mode = SpawnMode::Stopped;
        emitter.spawn(1, &mut rng);
        emitter.particles[1].lifetime = i16::MAX;
        emitter.particles[1].position = [1, 2, 3];
        emitter.particles[1].velocity = [0, 0, 0];
        emitter.particles[0].age = 1.0;
        let mut cooldown = 0.0;
        update_emitter(
            &mut emitter,
            &mut quiet(),
            true,
            0.1,
            &mut cooldown,
            &mut rng,
        );
        assert_eq!(emitter.live_end, 1);
        assert_eq!(emitter.particles[0].position, [1, 2, 3]);
    }

    #[test]
    fn a_bounce_attenuates_the_velocity_and_plays_a_sound_once() {
        let mut rng = Rng::new();
        let mut emitter = emitter_with_one_particle(&mut rng);
        emitter.settings.spawn_mode = SpawnMode::Stopped;
        emitter.settings.bounce_sound = 7;
        emitter.settings.bounce_volume = 100;
        emitter.settings.restitution = 0.5;
        emitter.settings.min_y = 0;
        emitter.particles[0].bounces = 2;
        emitter.particles[0].velocity = [0, -400, 0];
        emitter.particles[0].position = [0, -50, 0];
        let mut environment = quiet();
        let mut cooldown = 0.0;
        update_emitter(
            &mut emitter,
            &mut environment,
            true,
            0.0,
            &mut cooldown,
            &mut rng,
        );
        assert_eq!(environment.sounds.len(), 1);
        assert_eq!(cooldown, BOUNCE_SOUND_COOLDOWN);
        let particle = &emitter.particles[0];
        assert_eq!(particle.velocity[1], 200);
        assert_eq!(particle.bounces, 1);
        assert_eq!(particle.position[1], 2);
        // The cooldown suppresses the next sound.
        emitter.particles[0].position = [0, -50, 0];
        update_emitter(
            &mut emitter,
            &mut environment,
            true,
            0.0,
            &mut cooldown,
            &mut rng,
        );
        assert_eq!(environment.sounds.len(), 1);
    }

    #[test]
    fn the_last_bounce_calls_the_callback_and_removes_the_particle() {
        fn callback(settings: &mut EmitterSettings, _: &Vec3) {
            settings.flags |= 0x1;
        }
        let mut rng = Rng::new();
        let mut emitter = emitter_with_one_particle(&mut rng);
        emitter.settings.spawn_mode = SpawnMode::Stopped;
        emitter.settings.min_y = 0;
        emitter.settings.last_bounce_callback = Some(callback);
        emitter.particles[0].bounces = 1;
        emitter.particles[0].position = [0, -50, 0];
        emitter.particles[0].velocity = [0, 0, 0];
        let mut cooldown = 0.0;
        update_emitter(
            &mut emitter,
            &mut quiet(),
            true,
            0.0,
            &mut cooldown,
            &mut rng,
        );
        assert_eq!(emitter.live_end, 0);
        assert_eq!(emitter.settings.flags & 1, 1);
    }

    #[test]
    fn a_finite_batch_spawns_its_room_and_then_stops() {
        let mut rng = Rng::new();
        let mut emitter = Emitter::new(2, None, &mut rng);
        emitter.settings.spawn_mode = SpawnMode::Batch;
        emitter.settings.spawn_timer = 0.0;
        emitter.settings.interval_min = 0.0;
        emitter.settings.interval_max = 0.0;
        let mut cooldown = 0.0;
        for _ in 0..4 {
            update_emitter(
                &mut emitter,
                &mut quiet(),
                true,
                0.1,
                &mut cooldown,
                &mut rng,
            );
        }
        assert_eq!(emitter.live_end, 2);
        assert_eq!(emitter.settings.spawn_mode, SpawnMode::Stopped);
    }

    #[test]
    fn floor_hit_clamps_to_the_floor_and_the_ceiling() {
        let mut rng = Rng::new();
        let mut emitter = Emitter::new(1, None, &mut rng);
        emitter.settings.min_y = 10;
        emitter.settings.max_y = 100;
        let mut position = Vec3::new(0.0, 5.0, 0.0);
        assert!(floor_hit(
            &emitter.settings,
            &mut quiet(),
            &Vec3::default(),
            &mut position
        ));
        assert_eq!(position.y, 10.0);
        position.y = 500.0;
        assert!(floor_hit(
            &emitter.settings,
            &mut quiet(),
            &Vec3::default(),
            &mut position
        ));
        assert_eq!(position.y, 100.0);
        position.y = 50.0;
        assert!(!floor_hit(
            &emitter.settings,
            &mut quiet(),
            &Vec3::default(),
            &mut position
        ));
    }

    #[test]
    fn the_update_frees_an_emitter_that_has_run_out_and_keeps_the_order() {
        let mut rng = Rng::new();
        let mut manager = EmitterManager::new();
        manager.create_list();
        manager.update_enabled = true;
        let first = manager.add(1, &mut rng);
        let second = manager.add(1, &mut rng);
        let third = manager.add(1, &mut rng);
        manager.get_mut(second).unwrap().settings.spawn_timer = 100.0;
        manager.get_mut(first).unwrap().settings.spawn_timer = 100.0;
        manager.get_mut(third).unwrap().settings.spawn_timer = 100.0;
        manager.get_mut(first).unwrap().settings.free_when_finished = false;
        manager.update_emitters(&mut quiet(), 0.01, &mut rng);
        let freed = manager.remove_finished();
        // The second and the third have run out (stopped, no particle): the second
        // goes first, the third is then at the second's place.
        let ids: Vec<_> = freed.iter().map(|entry| entry.id).collect();
        assert_eq!(ids, vec![second, third]);
        let rest: Vec<_> = manager.emitters.unwrap().iter().map(|e| e.id).collect();
        assert_eq!(rest, vec![first]);
    }

    #[test]
    fn removing_an_emitter_moves_the_last_one_into_its_place() {
        let mut rng = Rng::new();
        let mut manager = EmitterManager::new();
        manager.create_list();
        let a = manager.add(0, &mut rng);
        let b = manager.add(0, &mut rng);
        let c = manager.add(0, &mut rng);
        manager.remove(a);
        let order: Vec<_> = manager
            .emitters
            .as_ref()
            .unwrap()
            .iter()
            .map(|e| e.id)
            .collect();
        assert_eq!(order, vec![c, b]);
        manager.remove(EmitterId(99));
        assert_eq!(manager.emitters.as_ref().unwrap().len(), 2);
    }

    #[test]
    fn a_script_can_create_an_emitter_in_the_list_and_spawn_into_it() {
        use crate::particles::script::{ScriptTarget, create_from_script, run_script};
        let mut rng = Rng::new();
        let mut manager = EmitterManager::new();
        manager.create_list();
        // 0x0116: opcode 0x16 (set the flags) with its operand 0x0042, then the end.
        let script = [0x0016, 0x0042, 0];
        let id = create_from_script(
            &mut manager,
            &Vec3::new(5.0, 6.0, 7.0),
            None,
            1.0,
            3,
            Some(&script),
            &mut Types,
            &mut rng,
        );
        let emitter = manager.get(id).unwrap();
        assert_eq!(emitter.settings.flags, 0x42);
        assert_eq!(emitter.settings.origin.x, 5);
        assert_eq!(emitter.live_end, 3);
        // Opcode 0x10 with the operand 4 makes a new emitter the target.
        let script = [0x0410, 0];
        let target = run_script(
            &mut manager,
            ScriptTarget::Managed(id),
            None,
            None,
            1.0,
            Some(&script),
            &mut Types,
            &mut rng,
        );
        let ScriptTarget::Managed(new) = target else {
            panic!("an emitter of the list");
        };
        assert_ne!(new, id);
        assert_eq!(manager.get(new).unwrap().particles.len(), 4);
    }
}
