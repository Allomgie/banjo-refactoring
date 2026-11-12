//! The flame: a small component in an actor's local data whose sprite
//! particles rise from a point, shrink, and start again.
//!
//! Ported from `overlays/su/flamefx.c` (decomp `dd255b2`): 8 of its 9
//! functions. The drawing (`suflamefx_entrypoint_3`) is deferred; see
//! the end of this section.
//!
//! # What the original does
//!
//! The component is a block in the actor's local data: a header of 0x20
//! bytes, then the particles of 0x30 bytes ([`FlameParticle`]). The caller
//! (the static torch, `overlays/ch/statictor.c`) creates the component with a
//! particle count and a sprite, starts it with a position and the ranges of
//! the particles, updates it every frame, draws it, and frees it. Every
//! particle starts at the position, gets a random rise speed, scale, frame and
//! a random offset sideways, rises while it shrinks (the shrink rate, a negative number, is added to its scale each frame), and, once it is too small (0.05), starts again
//! unless the flame was told to stop, in which case its scale is set to 0 and
//! it stays away. A flame with the frame 255 cycles the particles through the
//! sprite's frames.
//!
//! # Shape of the port
//!
//! | Original | Rust |
//! |---|---|
//! | the header (0x20 bytes) | [`FlameSettings`] |
//! | the block (header and particles) | [`FlameParticles`] |
//! | a particle (0x30 bytes) | [`FlameParticle`] |
//! | the actor's local data (`func_80100074`, `func_80100094`) | [`ActorComponents`] |
//!
//! | Original | Rust |
//! |---|---|
//! | `suflamefx_entrypoint_0` | [`FlameParticles::create`] |
//! | `suflamefx_entrypoint_1` | [`FlameParticles::free`] |
//! | `suflamefx_entrypoint_2` | [`FlameParticles::update`] |
//! | `suflamefx_entrypoint_4` | [`FlameSettings::stop`] |
//! | `suflamefx_entrypoint_5` | [`FlameSettings::set_rise_range`] |
//! | `suflamefx_entrypoint_6` | [`FlameSettings::set_shrink_rate`] |
//! | `suflamefx_entrypoint_7` | [`FlameParticles::start`] |
//! | `func_80800428_suflamefx` | [`spawn_particle`] |
//!
//! What the functions ask of the rest of the game goes through
//! [`FlameEnvironment`] (the camera, the sprite assets) and [`ActorComponents`]
//! (the actor's local data); the time step, the position and the random
//! stream are arguments.
//!
//! # Equivalence decisions
//!
//! - **The component is a struct the caller owns.** The original lets the actor
//!   framework allocate the block (`func_80100074` with the size, zeroed) and
//!   asks for its address (`func_80100094`). [`ActorComponents`] stands for
//!   both; the block it hands out is the [`FlameParticles`] with room for the
//!   particles it was sized for ([`FlameParticles::particles`]), of which the
//!   first [`FlameSettings::count`] are in use. The creation sets the sprite
//!   and the count of the block the framework returned and writes nothing
//!   else, as the original does; the block holds zeroes when the framework
//!   allocated it.
//! - **A count beyond 255** is stored as a byte in the header while the
//!   allocation is sized for the whole count; the port does the same.
//! - **The flags** at `+0x1A` (the fixed frame, 255 for the cycling one) and
//!   `+0x1C` (stopping, set to 1 by `suflamefx_entrypoint_4` and cleared to 0
//!   by the start) are kept as a byte and a `bool`; the game writes no other
//!   value to the second.
//! - **The conversion to `s16`** in `suflamefx_entrypoint_5` (`(s16) rise_min`)
//!   is a float-to-int conversion followed by a halfword store: the port
//!   converts with `truncate_to_i32` (a stop of the console is a panic) and
//!   keeps the low 16 bits. Both values are converted before either is
//!   stored (the oracle shows the compiler's order: a stop of the second
//!   conversion leaves the first field as it was).
//! - **The last frame** `+0x1D` is the sprite's frame count minus 1, as a byte
//!   (`func_800AF5A0` is `SpriteHeader::frame_count`).
//! - **Arguments the C leaves out.** None. `suflamefx_entrypoint_5`'s first
//!   argument is declared `s32 *` and `suflamefx_entrypoint_6`'s `Actor *`; both
//!   are the flame's block (category D). The position of `suflamefx_entrypoint_2`
//!   is declared `s32` and is a pointer to the actor's position.
//! - **Return values.** None of the functions returns a value.
//! - **Not ported.** `suflamefx_entrypoint_3`, which draws the particles as
//!   billboards through the sprite renderer's batch (`func_800E2588`,
//!   `func_800E2594`, `func_800E2720`, `func_800E2A14`), is deferred.

use bt_assets::cache::AssetData;
use bt_assets::texture::SpriteHeader;
use bt_core::math::angle::yaw_between_points;
use bt_core::math::float::truncate_to_i32;
use bt_core::math::rng::Rng;
use bt_core::math::vec3::{self, Vec3};

/// The bytes of the block's header.
pub const HEADER_BYTES: i32 = 0x20;
/// The bytes of one particle.
pub const PARTICLE_BYTES: i32 = 0x30;

/// The frame setting for particles that cycle through the sprite's frames.
pub const CYCLING_FRAMES: u8 = 0xFF;

/// The last frame a flame with a fixed frame keeps (the original writes it,
/// nothing reads it).
const UNUSED_LAST_FRAME: u8 = 0xFF;

/// A particle whose scale is at or below this starts again (or stays away).
const SMALLEST_SCALE: f32 = 0.05;
/// The range of the particle's initial height above the position.
const HEIGHT_RANGE: (f32, f32) = (0.0, 20.0);
/// The range of the angle off the direction to the camera, in degrees.
const SIDEWAYS_ANGLE: (f32, f32) = (-90.0, 90.0);
/// The rise speeds the start sets.
const START_RISE_RANGE: (i16, i16) = (100, 200);
/// The shrink rate the start sets.
const START_SHRINK_RATE: f32 = -0.03;

/// One particle (0x30 bytes in the original).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
#[repr(C)]
pub struct FlameParticle {
    /// Where the particle started: the flame's position when it was spawned.
    pub origin: Vec3,
    /// How far it has moved from there: up, and slowly sideways.
    pub offset: Vec3,
    /// Where it is: the origin plus the offset.
    pub position: Vec3,
    /// How fast it rises, in units per second.
    pub rise_speed: f32,
    /// Its scale; below the smallest it is gone.
    pub scale: f32,
    /// The sprite frame it shows.
    pub frame: u8,
}

/// The header of the component (0x20 bytes in the original).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct FlameSettings {
    /// How far sideways a new particle starts, in units.
    pub spread: f32,
    /// The largest scale of a new particle.
    pub max_scale: f32,
    /// The smallest scale of a new particle.
    pub min_scale: f32,
    /// The lowest rise speed of a new particle.
    pub rise_min: i16,
    /// The highest rise speed of a new particle.
    pub rise_max: i16,
    /// What the sideways offset is multiplied by each frame.
    pub drag: f32,
    /// What is added to the scale each frame (negative: they shrink).
    pub shrink_rate: f32,
    /// The sprite asset.
    pub sprite_id: i16,
    /// The frame of every particle, or [`CYCLING_FRAMES`].
    pub frame: u8,
    /// How many particles of the block are in use.
    pub count: u8,
    /// Whether particles that are gone stay away.
    pub stopping: bool,
    /// The last frame of the sprite when the frames cycle.
    pub last_frame: u8,
}

impl FlameSettings {
    /// Whether the particles cycle through the sprite's frames: the frame is
    /// [`CYCLING_FRAMES`].
    pub fn cycles(&self) -> bool {
        self.frame == CYCLING_FRAMES
    }
}

/// The component: the header and the block of particles.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct FlameParticles {
    /// The header.
    pub settings: FlameSettings,
    /// The block of particles; the first [`FlameSettings::count`] are in use.
    pub particles: Vec<FlameParticle>,
}

/// The actor's local data, which holds the component: the original's
/// `func_80100074` and `func_80100094` (`core2/1ED8C80.c`, the actor
/// framework).
pub trait ActorComponents {
    /// Sets the size of the actor's local data `slot` to `bytes`: a new block
    /// of that size, zeroed, in place of the one there was, or none for 0: the
    /// original's `func_80100074`.
    fn resize_local_data(&mut self, actor: i32, slot: i32, bytes: i32);

    /// The flame component in the actor's local data `slot`: the original's
    /// `func_80100094`.
    fn flame_component(&mut self, actor: i32, slot: i32) -> &mut FlameParticles;
}

/// What the flame asks of the rest of the game. The methods stand for
/// functions of other modules and name the originals.
pub trait FlameEnvironment {
    /// The camera's position: the original's `func_800E3980`
    /// (`bt_render::camera::view::View::position`).
    fn camera_position(&mut self) -> Vec3;

    /// The sprite asset: the original's `func_800D674C`.
    fn sprite_asset(&mut self, sprite_id: i32) -> AssetData;
}

impl FlameSettings {
    /// Tells the flame to stop: particles that are gone stay away
    /// (`suflamefx_entrypoint_4`).
    #[doc(alias = "suflamefx_entrypoint_4")]
    pub fn stop(&mut self) {
        self.stopping = true;
    }

    /// Sets the range of the rise speeds of new particles, in units per
    /// second as floats converted to halfwords (`suflamefx_entrypoint_5`).
    ///
    /// # Panics
    ///
    /// Where the console stops the game: a value outside the `i32` range,
    /// infinite or NaN. Nothing is stored then: the original converts both
    /// values before it stores either.
    #[doc(alias = "suflamefx_entrypoint_5")]
    pub fn set_rise_range(&mut self, rise_min: f32, rise_max: f32) {
        let low = truncate_to_i32(rise_min) as i16;
        let high = truncate_to_i32(rise_max) as i16;
        self.rise_min = low;
        self.rise_max = high;
    }

    /// Sets what is added to the scale each frame (`suflamefx_entrypoint_6`).
    #[doc(alias = "suflamefx_entrypoint_6")]
    pub fn set_shrink_rate(&mut self, shrink_rate: f32) {
        self.shrink_rate = shrink_rate;
    }
}

/// Starts a particle at `position` with a random rise speed, scale, frame and
/// sideways offset (`func_80800428_suflamefx`).
///
/// # Panics
///
/// Where the console stops the game: in the angle to the camera and in the
/// sideways direction (an angle beyond the sine table's range).
#[doc(alias = "func_80800428_suflamefx")]
pub fn spawn_particle(
    settings: &FlameSettings,
    particle: &mut FlameParticle,
    position: &Vec3,
    rng: &mut Rng,
    env: &mut impl FlameEnvironment,
) {
    particle.offset.y = rng.next_float_in(HEIGHT_RANGE.0, HEIGHT_RANGE.1);
    particle.rise_speed =
        rng.next_float_in(f32::from(settings.rise_min), f32::from(settings.rise_max));
    particle.scale = rng.next_float_in(settings.min_scale, settings.max_scale);
    particle.frame = if settings.cycles() {
        rng.next_int_in(0, i32::from(settings.last_frame)) as u8
    } else {
        settings.frame
    };
    vec3::copy(&mut particle.origin, position);
    let camera = env.camera_position();
    let angle = yaw_between_points(&particle.origin, &camera);
    let sideways = rng.next_float_in(SIDEWAYS_ANGLE.0, SIDEWAYS_ANGLE.1) + angle;
    vec3::set_xz_direction_keep_y(&mut particle.offset, sideways, settings.spread);
}

impl FlameParticles {
    /// Creates the component in the actor's local data `slot` with room for
    /// `count` particles of the sprite (`suflamefx_entrypoint_0`).
    #[doc(alias = "suflamefx_entrypoint_0")]
    pub fn create(
        host: &mut impl ActorComponents,
        actor: i32,
        slot: i32,
        count: i32,
        sprite_id: i16,
    ) {
        host.resize_local_data(
            actor,
            slot,
            count
                .wrapping_mul(PARTICLE_BYTES)
                .wrapping_add(HEADER_BYTES),
        );
        let flame = host.flame_component(actor, slot);
        flame.settings.sprite_id = sprite_id;
        flame.settings.count = count as u8;
    }

    /// Frees the component of the actor's local data `slot`
    /// (`suflamefx_entrypoint_1`).
    #[doc(alias = "suflamefx_entrypoint_1")]
    pub fn free(host: &mut impl ActorComponents, actor: i32, slot: i32) {
        host.resize_local_data(actor, slot, 0);
    }

    /// Sets up the flame at `position` and starts its particles
    /// (`suflamefx_entrypoint_7`): the particles get their random values and a
    /// random scale between 0 and the largest, so that they do not begin
    /// together.
    ///
    /// `frame` is the frame of every particle, or [`CYCLING_FRAMES`].
    ///
    /// # Panics
    ///
    /// As [`spawn_particle`], and if the block holds fewer particles than the
    /// count, or the sprite asset is too short for its header.
    #[doc(alias = "suflamefx_entrypoint_7")]
    #[allow(clippy::too_many_arguments)]
    pub fn start(
        &mut self,
        position: &Vec3,
        min_scale: f32,
        max_scale: f32,
        spread: f32,
        frame: u8,
        drag: f32,
        rng: &mut Rng,
        env: &mut impl FlameEnvironment,
    ) {
        let settings = &mut self.settings;
        settings.min_scale = min_scale;
        settings.max_scale = max_scale;
        settings.spread = spread;
        settings.frame = frame;
        settings.drag = drag;
        settings.rise_min = START_RISE_RANGE.0;
        settings.rise_max = START_RISE_RANGE.1;
        settings.shrink_rate = START_SHRINK_RATE;
        settings.stopping = false;
        settings.last_frame = if settings.cycles() {
            let asset = env.sprite_asset(i32::from(settings.sprite_id));
            let header =
                SpriteHeader::parse(&asset.bytes()).expect("the sprite asset holds its header");
            i32::from(header.frame_count()).wrapping_sub(1) as u8
        } else {
            UNUSED_LAST_FRAME
        };
        let settings = self.settings;
        for particle in &mut self.particles[..usize::from(settings.count)] {
            spawn_particle(&settings, particle, position, rng, env);
            particle.scale = rng.next_float_in(0.0, settings.max_scale);
        }
    }

    /// Updates the particles (`suflamefx_entrypoint_2`): each rises and
    /// shrinks, or starts again, or stays away once the flame is stopping;
    /// the frames advance; the positions follow.
    ///
    /// `delta` is the time step (`func_800D8FF8`) and `position` the actor's
    /// position.
    ///
    /// # Panics
    ///
    /// As [`spawn_particle`], and if the block holds fewer particles than the
    /// count.
    #[doc(alias = "suflamefx_entrypoint_2")]
    pub fn update(
        &mut self,
        delta: f32,
        position: &Vec3,
        rng: &mut Rng,
        env: &mut impl FlameEnvironment,
    ) {
        let settings = self.settings;
        for particle in &mut self.particles[..usize::from(settings.count)] {
            if particle.scale > SMALLEST_SCALE {
                particle.offset.y += particle.rise_speed * delta;
                particle.offset.x *= settings.drag;
                particle.offset.z *= settings.drag;
                particle.scale += settings.shrink_rate;
            } else if settings.stopping {
                particle.scale = 0.0;
            } else {
                spawn_particle(&settings, particle, position, rng, env);
            }
            if settings.cycles() {
                particle.frame = if particle.frame >= settings.last_frame {
                    0
                } else {
                    particle.frame + 1
                };
            }
            vec3::add(&mut particle.position, &particle.origin, &particle.offset);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Host {
        flame: FlameParticles,
        sizes: Vec<(i32, i32, i32)>,
    }

    impl ActorComponents for Host {
        fn resize_local_data(&mut self, actor: i32, slot: i32, bytes: i32) {
            self.sizes.push((actor, slot, bytes));
            let count = ((bytes - HEADER_BYTES) / PARTICLE_BYTES).max(0) as usize;
            self.flame = FlameParticles {
                settings: FlameSettings::default(),
                particles: vec![FlameParticle::default(); count],
            };
        }

        fn flame_component(&mut self, _: i32, _: i32) -> &mut FlameParticles {
            &mut self.flame
        }
    }

    #[test]
    fn creating_sizes_the_block_and_sets_the_sprite_and_the_count() {
        let mut host = Host {
            flame: FlameParticles::default(),
            sizes: Vec::new(),
        };
        FlameParticles::create(&mut host, 7, 1, 15, 0x9EB);
        assert_eq!(host.sizes, [(7, 1, 15 * 0x30 + 0x20)]);
        assert_eq!(host.flame.settings.sprite_id, 0x9EB);
        assert_eq!(host.flame.settings.count, 15);
        assert_eq!(host.flame.particles.len(), 15);
        FlameParticles::free(&mut host, 7, 1);
        assert_eq!(host.sizes.last(), Some(&(7, 1, 0)));
    }

    #[test]
    fn the_count_byte_is_the_low_byte_of_the_count() {
        let mut host = Host {
            flame: FlameParticles::default(),
            sizes: Vec::new(),
        };
        FlameParticles::create(&mut host, 0, 0, 0x101, 1);
        assert_eq!(host.flame.settings.count, 1);
        assert_eq!(host.sizes, [(0, 0, 0x101 * 0x30 + 0x20)]);
    }

    #[test]
    fn the_rise_range_is_converted_and_truncated_to_halfwords() {
        let mut settings = FlameSettings::default();
        settings.set_rise_range(-3.7, 70_000.5);
        assert_eq!(settings.rise_min, -3);
        assert_eq!(settings.rise_max, (70_000i32 as i16));
    }

    #[test]
    #[should_panic(expected = "")]
    fn a_rise_range_outside_the_integers_stops_the_game() {
        let mut settings = FlameSettings::default();
        settings.set_rise_range(1.0, 3.0e10);
    }

    #[test]
    fn stopping_and_the_shrink_rate_are_plain_setters() {
        let mut settings = FlameSettings::default();
        settings.stop();
        settings.set_shrink_rate(-0.5);
        assert!(settings.stopping);
        assert_eq!(settings.shrink_rate, -0.5);
    }
}
