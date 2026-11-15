//! The flame: a small component in an actor's local data whose sprite
//! particles rise from a point, shrink, and start again.
//!
//! Ported from `overlays/su/flamefx.c` (decomp `dd255b2`): all 9 of its
//! functions.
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
//! | `suflamefx_entrypoint_3` | [`FlameParticles::draw`] |
//! | `suflamefx_entrypoint_4` | [`FlameSettings::stop`] |
//! | `suflamefx_entrypoint_5` | [`FlameSettings::set_rise_range`] |
//! | `suflamefx_entrypoint_6` | [`FlameSettings::set_shrink_rate`] |
//! | `suflamefx_entrypoint_7` | [`FlameParticles::start`] |
//! | `func_80800428_suflamefx` | [`spawn_particle`] |
//!
//! What the functions ask of the rest of the game goes through
//! [`FlameEnvironment`] (the camera, the sprite assets) and [`ActorComponents`]
//! (the actor's local data); the time step, the position and the random
//! stream are arguments. The draw also takes the sprite renderer, the frame's
//! [`DrawTarget`] and the current view, which the sprite renderer's batch
//! needs.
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
//! - **The draw** (`suflamefx_entrypoint_3`) tests with the first particle's
//!   position, also for a flame with no particles in use (`count` 0): the
//!   original reads the first slot of the block, which it has room for only
//!   if it was sized for a particle; the port panics when the block holds
//!   none. The test is [`FlameEnvironment::sphere_is_visible`]. The batch is
//!   the sprite renderer's, which runs for real: the combine mode 1 is set
//!   (and stays set: the end of the batch resets the settings), the batch
//!   is opened with the flame's sprite, every particle above the smallest
//!   scale is drawn as a billboard of its frame with the scale in all three
//!   axes, an alpha of 255 and no flip, and the batch is closed. The batch
//!   is closed only if the flame is in view, as in the original (a flame
//!   out of view touches nothing). The sprite's [`AssetId`] is the sprite id
//!   as an unsigned halfword, as for the print queue's icons; the cache is
//!   asked with the id as the `s16` the block holds.

use bt_assets::cache::AssetData;
use bt_assets::texture::SpriteHeader;
use bt_core::math::angle::yaw_between_points;
use bt_core::math::float::truncate_to_i32;
use bt_core::math::rng::Rng;
use bt_core::math::vec3::{self, Vec3};

use crate::camera::view::View;
use crate::gfx::display_list::AssetId;
use crate::sprite::SpriteAsset;
use crate::sprite::renderer::{DrawTarget, SpriteMatrices, SpriteRenderer};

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
/// The radius around the first particle in which the flame is drawn.
const VISIBLE_RADIUS: f32 = 250.0;
/// The combine mode the flame's sprites are drawn in.
const COMBINE_MODE: u32 = 1;
/// The alpha of a particle's sprite.
const PARTICLE_ALPHA: i32 = 255;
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

    /// Whether a sphere may be visible: the original's `func_800E3E8C`
    /// ([`sphere_is_visible`](crate::camera::current::sphere_is_visible)).
    /// `center` is the position of a particle the caller holds.
    fn sphere_is_visible(&mut self, center: &Vec3, radius: f32) -> bool;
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

impl FlameParticles {
    /// Draws the particles as billboards through the sprite renderer's
    /// batch (`suflamefx_entrypoint_3`), if the flame is in view: within
    /// 250 units around the position of the first particle, as the
    /// camera's sphere test ([`FlameEnvironment::sphere_is_visible`]) sees
    /// it. A flame out of view draws nothing and changes nothing.
    ///
    /// In view, the combine mode 1 is set, the batch is opened with the
    /// flame's sprite and every particle whose scale is above 0.05 is drawn
    /// with its frame, scaled by its scale in all three axes (the batch's
    /// cull may leave it out); then the batch is closed.
    ///
    /// # Panics
    ///
    /// If the block holds no particle or fewer than `count` (the original
    /// reads past the block), and as the sprite renderer's batch:
    /// the sprite asset is shorter than its header, or a matrix cannot be
    /// converted to fixed point.
    #[doc(alias = "suflamefx_entrypoint_3")]
    pub fn draw<M: SpriteMatrices>(
        &self,
        renderer: &mut SpriteRenderer,
        target: &mut DrawTarget<'_, M>,
        view: &View,
        env: &mut impl FlameEnvironment,
    ) {
        let first = self
            .particles
            .first()
            .expect("the block holds a first particle");
        if !env.sphere_is_visible(&first.position, VISIBLE_RADIUS) {
            return;
        }
        let sprite_id = self.settings.sprite_id;
        let data = env.sprite_asset(i32::from(sprite_id));
        let sprite = SpriteAsset::new(AssetId(u32::from(sprite_id as u16)), data);
        renderer.set_combine_mode(COMBINE_MODE);
        renderer.begin_batch(target.list, &sprite);
        for particle in &self.particles[..usize::from(self.settings.count)] {
            if particle.scale > SMALLEST_SCALE {
                let scale = Vec3::new(particle.scale, particle.scale, particle.scale);
                // Whether the billboard was culled is not asked.
                renderer.draw_batched_billboard(
                    target,
                    view,
                    i32::from(particle.frame),
                    false,
                    &particle.position,
                    Some(&scale),
                    PARTICLE_ALPHA,
                );
            }
        }
        renderer.end_batch(target.list);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::camera::current::{MatrixPool, MatrixSlot};
    use crate::gfx::display_list::DisplayList;
    use bt_core::math::matrix::Mat4;
    use bt_core::math::matrix_stack::MatrixStack;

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

    /// A matrix pool for draws that write no matrix.
    struct NoMatrices;

    impl MatrixPool for NoMatrices {
        fn write_orthographic(
            &mut self,
            _: f32,
            _: f32,
            _: f32,
            _: f32,
            _: f32,
            _: f32,
            _: f32,
        ) -> MatrixSlot {
            unreachable!("the flame writes no projection")
        }

        fn write_identity(&mut self) -> MatrixSlot {
            unreachable!("the flame writes no identity")
        }

        fn write_stack_top(&mut self, _: &MatrixStack) -> MatrixSlot {
            unreachable!("no particle is drawn here")
        }

        fn stack_top_exceeds_fixed_point(&mut self, _: &MatrixStack) -> bool {
            unreachable!("the sprite renderer never asks")
        }
    }

    impl SpriteMatrices for NoMatrices {
        fn write_matrix(&mut self, _: &Mat4) -> MatrixSlot {
            unreachable!("no particle is drawn here")
        }
    }

    /// The camera and the cache as a log of what they were asked.
    struct Asked {
        visible: bool,
        log: Vec<String>,
    }

    impl FlameEnvironment for Asked {
        fn camera_position(&mut self) -> Vec3 {
            unreachable!("the draw does not ask for the camera's position")
        }

        fn sprite_asset(&mut self, sprite_id: i32) -> AssetData {
            self.log.push(format!("sprite {sprite_id}"));
            AssetData::from_vec(vec![0; 0x100])
        }

        fn sphere_is_visible(&mut self, center: &Vec3, radius: f32) -> bool {
            self.log.push(format!("visible {} {radius}", center.x));
            self.visible
        }
    }

    fn flame_with_scales(scales: &[f32]) -> FlameParticles {
        FlameParticles {
            settings: FlameSettings {
                sprite_id: -2,
                count: scales.len() as u8,
                ..FlameSettings::default()
            },
            particles: scales
                .iter()
                .enumerate()
                .map(|(i, &scale)| FlameParticle {
                    position: Vec3::new(i as f32 + 1.0, 0.0, 0.0),
                    scale,
                    ..FlameParticle::default()
                })
                .collect(),
        }
    }

    fn draw(flame: &FlameParticles, visible: bool) -> (DisplayList, SpriteRenderer, Vec<String>) {
        let mut list = DisplayList::new();
        let mut renderer = SpriteRenderer::zeroed();
        let mut stack = MatrixStack::new();
        let mut env = Asked {
            visible,
            log: Vec::new(),
        };
        let mut pool = NoMatrices;
        let mut target = DrawTarget {
            list: &mut list,
            matrices: &mut pool,
            stack: &mut stack,
        };
        flame.draw(&mut renderer, &mut target, &View::zeroed(), &mut env);
        (list, renderer, env.log)
    }

    #[test]
    fn a_flame_out_of_view_touches_nothing() {
        let flame = flame_with_scales(&[0.5, 0.5]);
        let (list, renderer, log) = draw(&flame, false);
        assert!(list.is_empty());
        assert_eq!(renderer.combine_mode, 0);
        assert!(renderer.batch_sprite.is_none());
        // The test uses the first particle and the radius of 250; the
        // sprite is not asked for.
        assert_eq!(log, ["visible 1 250"]);
    }

    #[test]
    fn a_flame_in_view_opens_and_closes_its_batch() {
        // Particles at or below the limit are not drawn: no matrix is
        // written (the matrix pool here stops at one), but the batch is
        // opened and closed. The sprite is asked for with the id as the
        // halfword the block holds.
        let flame = flame_with_scales(&[0.05, 0.0, -1.0]);
        let (list, renderer, log) = draw(&flame, true);
        assert!(!list.is_empty());
        assert!(renderer.batch_sprite.is_none());
        assert_eq!(log, ["visible 1 250", "sprite -2"]);
    }

    #[test]
    fn the_batch_is_the_sprites_with_the_combine_mode_one() {
        let mut flame = flame_with_scales(&[0.0]);
        flame.settings.count = 0;
        let (with_mode, _, _) = draw(&flame, true);
        // The end of the batch resets the settings, so the mode shows only
        // in the render state the batch wrote.
        let mut reference = SpriteRenderer::zeroed();
        let mut expected = DisplayList::new();
        reference.set_combine_mode(1);
        let sprite = SpriteAsset::new(AssetId(0xFFFE), AssetData::from_vec(vec![0; 0x100]));
        reference.begin_batch(&mut expected, &sprite);
        reference.end_batch(&mut expected);
        assert_eq!(with_mode.commands(), expected.commands());
    }

    #[test]
    #[should_panic(expected = "first particle")]
    fn a_block_without_particles_has_no_first_particle() {
        let flame = FlameParticles::default();
        draw(&flame, true);
    }
}
