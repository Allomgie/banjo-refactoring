//! The rain: a weather overlay whose instance holds up to 30 raindrops that
//! fall around the camera, a looping rain sound with fade, and a cycle of
//! rain phases.
//!
//! Ported from `overlays/fx/rain.c` (decomp `dd255b2`): all 12 functions.
//! The dispatcher that creates the instance, updates and draws it is
//! [`WeatherEffects`](super::WeatherEffects); this module is the overlay behind
//! its [`WeatherOverlays`](super::WeatherOverlays) methods.
//!
//! # What the original does
//!
//! The rain system (0x4C bytes, [`RainSystem`]) owns a `core2/vector.c` vector
//! of drops (0x1C bytes each, [`RainDrop`]). Every update moves the drops by
//! their velocity (1500 to 1600 units per second down), removes a drop that is
//! more than 500 units below the camera unless the last draw showed it, and
//! removes one drop per update (a different one each time) that is more than
//! 2200 units from the camera. The rain sound is a sound source that is
//! created when there is a drop and released when there is none. A timer
//! adds a drop while the rain is on and the camera does not hold the effect
//! back: 50 to 2000 units from the camera, in the direction it looks (all
//! around while the camera stands almost still), 200 to 300 units up, and
//! lifted by 100 units per step (at most ten) out of the ground when it is
//! closer than 1000 units.
//!
//! The rain can also run in a cycle of four phases (ramp up, full, ramp down,
//! pause), each with its own length; the timer's interval follows the phase:
//! longer while the rain ramps up or down, a hundredth of a second in the full
//! phase and in the pause, in which no drop is added at all.
//!
//! # Shape of the port
//!
//! | Original | Rust |
//! |---|---|
//! | the rain system (`heap_alloc(0x4C)`) | [`RainSystem`] |
//! | its vector of drops (`vector_new(0x1C, n)`) | [`RainSystem::drops`], a [`SlotVector`] |
//! | a drop (0x1C bytes) | [`RainDrop`] |
//! | the mode word | [`RainMode`] |
//!
//! | Original | Rust |
//! |---|---|
//! | `func_80800000_fxrain` | [`RainSystem::spawn_drop`] |
//! | `func_808001E8_fxrain` | [`RainSystem::set_mode`] |
//! | `fxrain_entrypoint_0` | [`RainSystem::clear`] |
//! | `fxrain_entrypoint_1` | [`RainSystem::draw`] |
//! | `fxrain_entrypoint_2` | [`RainSystem::is_finished`] |
//! | `fxrain_entrypoint_3` | [`RainSystem::is_raining`] |
//! | `fxrain_entrypoint_4` | [`RainSystem::free`] |
//! | `fxrain_entrypoint_5` | [`RainSystem::new`] |
//! | `fxrain_entrypoint_6` | [`RainSystem::start_cycle`] |
//! | `fxrain_entrypoint_7` | [`RainSystem::start`] |
//! | `fxrain_entrypoint_8` | [`RainSystem::stop`] |
//! | `fxrain_entrypoint_9` | [`RainSystem::update`] |
//!
//! What the functions ask of the rest of the game goes through
//! [`RainEnvironment`]: the camera, the ground test, the model renderer and
//! the sound sources; the time step and the random stream are arguments.
//!
//! # Equivalence decisions
//!
//! - **The vector** is a [`SlotVector`], as for the leaves (see
//!   [`leaves`](super::leaves) for the argument): a new drop keeps the
//!   `drawn` byte its slot held.
//! - **The sound sources** (`bt_audio::sfx`, `core2/1E9A960.c`) are behind
//!   [`RainEnvironment`], with plain numbers for the handle. The original
//!   keeps the source's number in the first byte of the rain system, 0 for
//!   none, also when the allocation returned the source 0, whose set-up
//!   calls are still made; [`RainSystem::sound`] is that byte as an
//!   `Option<NonZeroU8>` \[A\]. A world of
//!   sources (the pool, the voices, the wave cache) does not fit a case
//!   about drops, so the oracle answers these calls with stubs and compares
//!   the log; the sources themselves are verified in `bt_audio::sfx`.
//! - **Arguments the C passes oddly.** `func_800C316C` is called without a
//!   prototype with the drift as the integer `0x40A00000`; the callee reads
//!   the register as a float, which is 5.0 (category D). `fxrain_entrypoint_4`
//!   calls `func_800C2FDC` with three arguments where it takes one; the other
//!   two are what the registers held (category D). The port passes the
//!   source and the value 5.0.
//! - **A new rain system** has its block zeroed except the fields the creation
//!   writes (the heap block of the original holds whatever was there). The
//!   phase fields (`+0x34` to `+0x4C`) are only read after `fxrain_entrypoint_6`
//!   has set them.
//! - **The phase** is the original's byte 0 to 4: `None` for 0 (no cycle), else
//!   a [`Phase`]. The creation and the cycle write no other byte; for one
//!   beyond 4 the original's update would read past the system, and
//!   [`Phase::from_byte`] panics \[A\].
//! - **The index of the distance check** is a byte that grows and is reset to
//!   0 once it reaches the number of drops; the game's vector holds 30 drops
//!   at most, so it never wraps around \[A\].
//! - **Return values.** `fxrain_entrypoint_0` is declared `int` and returns
//!   nothing; no caller reads a value.
//! - **Freeing** (`fxrain_entrypoint_4`) releases the sound, then frees the
//!   vector and the system; in Rust the system is consumed.
//! - **The model renderer** (`core2/1EB5E70.c`) is behind the environment as
//!   for the leaves; the drop's position is the first argument of its draw
//!   (the original passes the address of the drop, whose position is its
//!   first field) and the rotation and the fourth argument are NULL.

use std::num::NonZeroU8;

use bt_core::math::rng::Rng;
use bt_core::math::vec3::{self, Vec3};
use bt_core::time::countdown_step;

use super::SlotVector;

/// The asset of the raindrop model.
pub const DROP_MODEL_ID: i32 = 0x9EC;

/// The sound of the rain.
pub const RAIN_SOUND: i32 = 0x465;

/// The seconds between two drops when a system is created, and the
/// interval of the full phase and the pause.
const SPAWN_INTERVAL: f32 = 0.1;
/// The shortest interval between two drops in a cycle.
const SHORTEST_INTERVAL: f32 = 0.01;
/// A drop more than this far below the camera is removed (unless it was drawn
/// in the last draw).
const REMOVE_BELOW: f32 = 500.0;
/// The distance from the camera beyond which the checked drop is removed.
const REMOVE_DISTANCE: f32 = 2200.0;
/// The squared speed of the camera below which drops appear all around.
const STILL_SPEED_SQUARED: f32 = 25.0;
/// The half angle of the spread in front of the camera, in degrees.
const MOVING_SPREAD: f32 = 70.0;
/// A new drop nearer than this is lifted out of the ground.
const GROUND_TEST_DISTANCE: f32 = 1000.0;
/// The most steps up out of the ground.
const GROUND_TEST_STEPS: u32 = 10;
/// The height of a step up out of the ground.
const GROUND_STEP: f32 = 100.0;
/// The render mode a drop is drawn in.
const DROP_RENDER_MODE: i32 = 2;
/// The release policy of the rain's sound source.
const SOUND_RELEASE_POLICY: i32 = 3;
/// The listener mode of the rain's sound source.
const SOUND_LISTENER_MODE: i32 = 2;
/// The lower bound of the sound's volume envelope.
const SOUND_VOLUME_MINIMUM: i32 = 0x1388;
/// The upper bound of the sound's volume envelope.
const SOUND_VOLUME_MAXIMUM: i32 = 0x1770;
/// The drift of the sound's volume envelope, per second.
const SOUND_VOLUME_DRIFT: f32 = 5.0;

/// One raindrop (0x1C bytes in the original).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
#[repr(C)]
pub struct RainDrop {
    /// The position in the world.
    pub position: Vec3,
    /// The velocity in units per second.
    pub velocity: Vec3,
    /// What the model renderer said of the drop at the last draw (non-zero:
    /// it was drawn). A new drop does not set it.
    pub drawn: u8,
    /// The three padding bytes of the original's element, carried with the
    /// slot (see [`Leaf::padding`](super::leaves::Leaf::padding)).
    pub padding: [u8; 3],
}

/// The mode word of the rain system: 1 adds drops, 2 lets the remaining ones
/// fall out, 0 is a new system. The setter stores any word.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct RainMode(pub i32);

impl RainMode {
    /// A new system.
    pub const IDLE: RainMode = RainMode(0);
    /// Adds drops.
    pub const ON: RainMode = RainMode(1);
    /// Adds no drops; the system is finished once the last one is gone.
    pub const STOPPING: RainMode = RainMode(2);
}

/// A phase of the rain's cycle.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    /// The phase byte 1: drops come faster and faster.
    RampUp = 1,
    /// 2: drops come at the shortest interval.
    Full = 2,
    /// 3: drops come slower and slower.
    RampDown = 3,
    /// 4: no drop comes.
    Pause = 4,
}

impl Phase {
    /// The phase of the original's phase byte; `None` for 0 (no cycle).
    ///
    /// # Panics
    ///
    /// For a byte beyond 4: the original's update reads past the system.
    pub fn from_byte(byte: u8) -> Option<Phase> {
        match byte {
            0 => None,
            1 => Some(Phase::RampUp),
            2 => Some(Phase::Full),
            3 => Some(Phase::RampDown),
            4 => Some(Phase::Pause),
            _ => panic!("the phase byte {byte} is beyond 4"),
        }
    }

    /// The original's phase byte.
    pub const fn byte(self) -> u8 {
        self as u8
    }

    /// The phase after this one: the pause is followed by a ramp up.
    pub const fn next(self) -> Phase {
        match self {
            Phase::RampUp => Phase::Full,
            Phase::Full => Phase::RampDown,
            Phase::RampDown => Phase::Pause,
            Phase::Pause => Phase::RampUp,
        }
    }

    /// The index of the phase's length in [`RainSystem::phase_lengths`].
    const fn index(self) -> usize {
        self as usize - 1
    }
}

/// What the rain asks of the rest of the game. The methods stand for
/// functions of other modules and name the originals.
pub trait RainEnvironment {
    /// The model asset: what `func_800D674C` returns.
    type Asset: Copy;

    /// Whether the player's camera holds the effect back: the original's
    /// `func_800A5490`. While it is true the update clears all drops.
    fn particles_held_back(&mut self) -> bool;

    /// The camera's position: the original's `func_800E3980`
    /// (`bt_render::camera::view::View::position`).
    fn camera_position(&mut self) -> Vec3;

    /// The camera's view direction: the original's `func_800E3958`.
    fn camera_forward(&mut self) -> Vec3;

    /// The camera's rotation, pitch first, in degrees: the original's
    /// `func_800E3A58`.
    fn camera_rotation(&mut self) -> Vec3;

    /// Whether a point is below the camera's top plane: the original's
    /// `func_800E3F8C` (`bt_render::camera::current::point_is_below_top_plane`).
    fn point_is_below_top_plane(&mut self, x: f32, y: f32, z: f32) -> bool;

    /// Loads (or finds) an asset: the original's `func_800D674C`.
    fn load_asset(&mut self, asset_id: i32) -> Self::Asset;

    /// Sets the render mode of the next model: the original's `func_800DF830`.
    fn set_model_mode(&mut self, mode: i32);

    /// Draws a model at `position` with `scale`: the original's
    /// `func_800DE448`. Its rotation and fourth argument are NULL in every call
    /// of the rain.
    fn draw_model(&mut self, position: &Vec3, scale: f32, model: Self::Asset);

    /// The result of the last model draw: the original's `func_800DF350`.
    fn model_draw_result(&mut self) -> i32;

    /// Allocates a sound source and returns its number (0: none): the
    /// original's `func_800C2E04` (`bt_audio::sfx::SoundSources::allocate_source`).
    fn allocate_sound_source(&mut self) -> u8;

    /// Sets the source's release policy: the original's `func_800C330C`.
    fn set_sound_release_policy(&mut self, source: u8, policy: i32);

    /// Sets the source's sound: the original's `func_800C301C`.
    fn set_sound(&mut self, source: u8, sound: i32);

    /// Starts a pitch wobble between two pitches with a step per second: the
    /// original's `func_800C37E0`.
    fn set_sound_pitch_wobble(&mut self, source: u8, low: f32, high: f32, step: f32);

    /// Starts a timed volume envelope, attack, hold and decay in seconds: the
    /// original's `func_800C3A40`.
    fn start_sound_envelope(&mut self, source: u8, attack: f32, hold: f32, decay: f32);

    /// Sets how the source's volume depends on the listener being under
    /// water: the original's `func_800C3418`.
    fn set_sound_listener_mode(&mut self, source: u8, mode: i32);

    /// Switches the volume envelope on with its bounds and drift: the
    /// original's `func_800C316C`.
    fn enable_sound_volume_envelope(&mut self, source: u8, minimum: i32, maximum: i32, drift: f32);

    /// Starts the source's voice: the original's `func_800C3BDC`.
    fn play_sound(&mut self, source: u8);

    /// Stops the source and releases it once its voice is gone: the
    /// original's `func_800C2FDC`.
    fn finish_sound(&mut self, source: u8);
}

/// The rain system (0x4C bytes in the original).
#[derive(Debug, Clone, PartialEq)]
pub struct RainSystem {
    /// The rain's sound source.
    pub sound: Option<NonZeroU8>,
    /// The camera's position at the last update.
    pub camera_position: Vec3,
    /// How far the camera moved in the last update.
    pub camera_movement: Vec3,
    /// Which drop the next update checks for distance.
    pub check_index: u8,
    /// The drops.
    pub drops: SlotVector<RainDrop>,
    /// The most drops the system adds.
    pub max_count: i32,
    /// Whether it adds drops.
    pub mode: RainMode,
    /// The seconds until the next drop.
    pub spawn_timer: f32,
    /// The phase of the cycle, if there is one.
    pub phase: Option<Phase>,
    /// The seconds since the phase began.
    pub phase_time: f32,
    /// The interval the timer is set to after a drop in a cycle.
    pub spawn_interval: f32,
    /// The lengths of the four phases: ramp up, full, ramp down, pause.
    pub phase_lengths: [f32; 4],
}

impl RainSystem {
    /// Creates a rain system for up to `max_count` drops
    /// (`fxrain_entrypoint_5`): the vector has room for that many.
    ///
    /// # Panics
    ///
    /// If `max_count` is negative (the original would ask the heap for a
    /// block of a negative size).
    #[doc(alias = "fxrain_entrypoint_5")]
    pub fn new(max_count: i32) -> RainSystem {
        assert!(max_count >= 0, "a vector with a negative capacity");
        RainSystem {
            sound: None,
            camera_position: Vec3::ZERO,
            camera_movement: Vec3::ZERO,
            check_index: 0,
            drops: SlotVector::new(max_count as usize),
            max_count,
            mode: RainMode::IDLE,
            spawn_timer: SPAWN_INTERVAL,
            phase: None,
            phase_time: 0.0,
            spawn_interval: 0.0,
            phase_lengths: [0.0; 4],
        }
    }

    /// Releases the sound, if there is one, and frees the vector and the
    /// system (`fxrain_entrypoint_4`).
    #[doc(alias = "fxrain_entrypoint_4")]
    pub fn free(self, env: &mut impl RainEnvironment) {
        if let Some(sound) = self.sound {
            env.finish_sound(sound.get());
        }
    }

    /// Sets the mode word (`func_808001E8_fxrain`).
    #[doc(alias = "func_808001E8_fxrain")]
    pub fn set_mode(&mut self, mode: i32) {
        self.mode = RainMode(mode);
    }

    /// Starts the rain (`fxrain_entrypoint_7`).
    #[doc(alias = "fxrain_entrypoint_7")]
    pub fn start(&mut self) {
        self.set_mode(RainMode::ON.0);
    }

    /// Stops the rain and fades its sound out (`fxrain_entrypoint_8`).
    #[doc(alias = "fxrain_entrypoint_8")]
    pub fn stop(&mut self, env: &mut impl RainEnvironment) {
        self.set_mode(RainMode::STOPPING.0);
        if let Some(sound) = self.sound.take() {
            env.start_sound_envelope(sound.get(), 0.0, 0.0, 3.0);
        }
    }

    /// Removes all drops and keeps the vector (`fxrain_entrypoint_0`).
    #[doc(alias = "fxrain_entrypoint_0")]
    pub fn clear(&mut self) {
        self.drops.clear();
    }

    /// Whether the rain is off and every drop is gone
    /// (`fxrain_entrypoint_2`).
    #[doc(alias = "fxrain_entrypoint_2")]
    pub fn is_finished(&self) -> bool {
        self.mode != RainMode::ON && self.drops.is_empty()
    }

    /// Whether it is raining (`fxrain_entrypoint_3`): the rain is on and
    /// the cycle is in a ramp up, in the full phase or in the first nine
    /// tenths of the ramp down; a system without a cycle is not raining.
    #[doc(alias = "fxrain_entrypoint_3")]
    pub fn is_raining(&self) -> bool {
        if self.mode != RainMode::ON {
            return false;
        }
        match self.phase {
            Some(Phase::RampUp | Phase::Full) => true,
            Some(Phase::RampDown) => self.phase_time < self.phase_length(Phase::RampDown) * 0.9,
            Some(Phase::Pause) | None => false,
        }
    }

    /// Starts the cycle with the lengths of its four phases
    /// (`fxrain_entrypoint_6`): the ramp up begins now with the interval of a
    /// new system.
    #[doc(alias = "fxrain_entrypoint_6")]
    pub fn start_cycle(&mut self, up_time: f32, full_time: f32, down_time: f32, pause_time: f32) {
        self.phase = Some(Phase::RampUp);
        self.phase_time = 0.0;
        self.spawn_interval = SPAWN_INTERVAL;
        self.phase_lengths = [up_time, full_time, down_time, pause_time];
    }

    /// Draws every drop with the drop model and remembers whether the
    /// renderer showed it (`fxrain_entrypoint_1`).
    #[doc(alias = "fxrain_entrypoint_1")]
    pub fn draw(&mut self, env: &mut impl RainEnvironment) {
        let model = env.load_asset(DROP_MODEL_ID);
        for drop in self.drops.live_mut() {
            env.set_model_mode(DROP_RENDER_MODE);
            env.draw_model(&drop.position, 1.0, model);
            drop.drawn = env.model_draw_result() as u8;
        }
    }

    /// Adds a drop around the camera, in the direction it looks and lifted
    /// out of the ground (`func_80800000_fxrain`), if the system has room.
    ///
    /// # Panics
    ///
    /// Where the console stops the game: in the rotation of the new drop for
    /// an angle beyond the sine table's range. And if the vector is full
    /// ([`SlotVector::push_back`]).
    #[doc(alias = "func_80800000_fxrain")]
    pub fn spawn_drop(&mut self, env: &mut impl RainEnvironment, rng: &mut Rng) {
        // A negative maximum adds nothing, as the original's signed test.
        if usize::try_from(self.max_count)
            .ok()
            .is_none_or(|max| self.drops.len() >= max)
        {
            return;
        }
        let camera = env.camera_position();
        let _view_direction = env.camera_forward();
        let camera_rotation = env.camera_rotation();
        let still = vec3::length_squared(&self.camera_movement) < STILL_SPEED_SQUARED;
        let drop = self.drops.push_back();
        let distance = rng.next_float_in(50.0, 2000.0);
        let mut place = Vec3::ZERO;
        vec3::set(&mut place, 0.0, rng.next_float_in(200.0, 300.0), -distance);
        let before = place;
        if still {
            vec3::rotate_y(&mut place, &before, rng.next_float_in(0.0, 360.0));
        } else {
            let angle = camera_rotation.y + rng.next_float_in(-MOVING_SPREAD, MOVING_SPREAD);
            vec3::rotate_y(&mut place, &before, angle);
        }
        vec3::add_assign(&mut place, &camera);
        if distance < GROUND_TEST_DISTANCE {
            let mut step = 0;
            while step < GROUND_TEST_STEPS
                && env.point_is_below_top_plane(place.x, place.y - 10.0, place.z)
            {
                place.y += GROUND_STEP;
                step += 1;
            }
        }
        vec3::copy(&mut drop.position, &place);
        vec3::set(
            &mut drop.velocity,
            0.0,
            rng.next_float_in(-1600.0, -1500.0),
            0.0,
        );
    }

    /// Updates the rain (`fxrain_entrypoint_9`): the camera's movement, the
    /// sound, the drops' motion and removal, the distance check of one drop,
    /// the cycle, and the timer that adds a drop.
    ///
    /// `delta` is the time step (`func_800D8FF8`).
    ///
    /// # Panics
    ///
    /// As [`RainSystem::spawn_drop`].
    #[doc(alias = "fxrain_entrypoint_9")]
    pub fn update(&mut self, env: &mut impl RainEnvironment, rng: &mut Rng, delta: f32) {
        let camera = env.camera_position();
        vec3::subtract(&mut self.camera_movement, &camera, &self.camera_position);
        vec3::copy(&mut self.camera_position, &camera);
        if env.particles_held_back() {
            self.drops.clear();
        }
        if !self.drops.is_empty() {
            if self.sound.is_none() {
                let source = env.allocate_sound_source();
                self.sound = NonZeroU8::new(source);
                env.set_sound_release_policy(source, SOUND_RELEASE_POLICY);
                env.set_sound(source, RAIN_SOUND);
                env.set_sound_pitch_wobble(source, 0.95, 1.05, 0.01);
                env.start_sound_envelope(source, 3.0, 12_960_000.0, 0.0);
                env.set_sound_listener_mode(source, SOUND_LISTENER_MODE);
                env.enable_sound_volume_envelope(
                    source,
                    SOUND_VOLUME_MINIMUM,
                    SOUND_VOLUME_MAXIMUM,
                    SOUND_VOLUME_DRIFT,
                );
                env.play_sound(source);
            }
        } else if let Some(sound) = self.sound.take() {
            env.finish_sound(sound.get());
        }
        let mut index = 0;
        while index < self.drops.len() {
            let drop = &mut self.drops.live_mut()[index];
            drop.position.x += drop.velocity.x * delta;
            drop.position.y += drop.velocity.y * delta;
            drop.position.z += drop.velocity.z * delta;
            if drop.position.y < camera.y - REMOVE_BELOW && drop.drawn == 0 {
                self.drops.erase(index);
            } else {
                index += 1;
            }
        }
        self.check_index = self.check_index.wrapping_add(1);
        if usize::from(self.check_index) < self.drops.len() {
            let checked = usize::from(self.check_index);
            if REMOVE_DISTANCE * REMOVE_DISTANCE
                < vec3::distance_squared(&self.drops.live()[checked].position, &camera)
            {
                self.drops.erase(checked);
            }
        } else {
            self.check_index = 0;
        }
        self.advance_cycle(delta);
        if countdown_step(&mut self.spawn_timer, delta) {
            if self.mode == RainMode::ON
                && !env.particles_held_back()
                && self.phase != Some(Phase::Pause)
            {
                self.spawn_drop(env, rng);
            }
            self.spawn_timer = if self.phase.is_some() {
                self.spawn_interval
            } else {
                SHORTEST_INTERVAL
            };
        }
    }

    /// The length of a phase of the cycle.
    fn phase_length(&self, phase: Phase) -> f32 {
        self.phase_lengths[phase.index()]
    }

    /// The cycle's part of the update, if there is a cycle: time passes, the
    /// phase changes when its length is over, and the interval follows the
    /// phase.
    fn advance_cycle(&mut self, delta: f32) {
        let Some(mut phase) = self.phase else {
            return;
        };
        self.phase_time += delta;
        if self.phase_length(phase) <= self.phase_time {
            self.phase_time = 0.0;
            phase = phase.next();
            self.phase = Some(phase);
        }
        self.spawn_interval = match phase {
            Phase::RampUp => {
                (1.0 - self.phase_time / self.phase_length(Phase::RampUp)) * SPAWN_INTERVAL
            }
            Phase::RampDown => {
                self.phase_time / self.phase_length(Phase::RampDown) * SPAWN_INTERVAL
            }
            Phase::Full | Phase::Pause => SHORTEST_INTERVAL,
        };
        if self.spawn_interval <= SHORTEST_INTERVAL {
            self.spawn_interval = SHORTEST_INTERVAL;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_system_has_no_sound_no_cycle_and_the_timer() {
        let rain = RainSystem::new(30);
        assert_eq!(
            (rain.sound, rain.phase, rain.mode),
            (None, None, RainMode::IDLE)
        );
        assert_eq!(rain.spawn_timer, 0.1);
        assert_eq!(rain.drops.capacity(), 30);
        assert!(rain.is_finished());
        assert!(!rain.is_raining());
    }

    #[test]
    fn it_rains_while_on_in_the_first_three_phases() {
        let mut rain = RainSystem::new(1);
        rain.start();
        assert!(!rain.is_raining());
        rain.start_cycle(1.0, 2.0, 10.0, 4.0);
        assert!(rain.is_raining());
        rain.phase = Some(Phase::Full);
        assert!(rain.is_raining());
        rain.phase = Some(Phase::RampDown);
        rain.phase_time = 8.9;
        assert!(rain.is_raining());
        rain.phase_time = 9.0;
        assert!(!rain.is_raining());
        rain.phase = Some(Phase::Pause);
        assert!(!rain.is_raining());
        rain.phase = Some(Phase::Full);
        rain.stop(&mut Silent);
        assert!(!rain.is_raining());
    }

    #[test]
    fn a_system_is_finished_when_it_is_not_on_and_has_no_drop() {
        let mut rain = RainSystem::new(2);
        rain.start();
        assert!(!rain.is_finished());
        rain.set_mode(2);
        assert!(rain.is_finished());
        rain.drops.push_back();
        assert!(!rain.is_finished());
        rain.clear();
        assert!(rain.is_finished());
    }

    /// An environment that does nothing.
    struct Silent;

    impl RainEnvironment for Silent {
        type Asset = ();
        fn particles_held_back(&mut self) -> bool {
            false
        }
        fn camera_position(&mut self) -> Vec3 {
            Vec3::ZERO
        }
        fn camera_forward(&mut self) -> Vec3 {
            Vec3::ZERO
        }
        fn camera_rotation(&mut self) -> Vec3 {
            Vec3::ZERO
        }
        fn point_is_below_top_plane(&mut self, _: f32, _: f32, _: f32) -> bool {
            false
        }
        fn load_asset(&mut self, _: i32) {}
        fn set_model_mode(&mut self, _: i32) {}
        fn draw_model(&mut self, _: &Vec3, _: f32, _: ()) {}
        fn model_draw_result(&mut self) -> i32 {
            0
        }
        fn allocate_sound_source(&mut self) -> u8 {
            0
        }
        fn set_sound_release_policy(&mut self, _: u8, _: i32) {}
        fn set_sound(&mut self, _: u8, _: i32) {}
        fn set_sound_pitch_wobble(&mut self, _: u8, _: f32, _: f32, _: f32) {}
        fn start_sound_envelope(&mut self, _: u8, _: f32, _: f32, _: f32) {}
        fn set_sound_listener_mode(&mut self, _: u8, _: i32) {}
        fn enable_sound_volume_envelope(&mut self, _: u8, _: i32, _: i32, _: f32) {}
        fn play_sound(&mut self, _: u8) {}
        fn finish_sound(&mut self, _: u8) {}
    }

    #[test]
    fn the_cycle_goes_round_and_the_interval_follows_the_phase() {
        let mut rain = RainSystem::new(1);
        rain.start_cycle(1.0, 1.0, 2.0, 1.0);
        rain.advance_cycle(0.5);
        assert_eq!(
            (rain.phase, rain.spawn_interval),
            (Some(Phase::RampUp), 0.05)
        );
        rain.advance_cycle(0.5);
        assert_eq!((rain.phase, rain.phase_time), (Some(Phase::Full), 0.0));
        assert_eq!(rain.spawn_interval, 0.01);
        rain.advance_cycle(1.0);
        assert_eq!(rain.phase, Some(Phase::RampDown));
        rain.advance_cycle(1.0);
        assert_eq!(rain.spawn_interval, 0.05);
        rain.advance_cycle(1.0);
        assert_eq!(rain.phase, Some(Phase::Pause));
        rain.advance_cycle(1.0);
        assert_eq!(rain.phase, Some(Phase::RampUp));
    }
}
