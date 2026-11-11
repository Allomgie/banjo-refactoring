//! The falling weather of the core: up to 100 particles that fall around the
//! player and are drawn with one model each.
//!
//! Ported from `core2/1E91790.c` (decomp `dd255b2`): the 9 functions of its
//! second half. The first half of that file is the text printer
//! (`bt_render::sprite`).
//!
//! # What the original does
//!
//! One emitter owns a block of 100 particles. While it spawns, every frame
//! adds a particle at a random place 100 to 1300 units from the player, a
//! little above and in front of the camera's view direction (more widely
//! spread while the player stands almost still), pushes it up out of the
//! ground where the ground lies above it, and gives it a random downward
//! velocity. Every frame all particles move by their velocity, one of the
//! horizontal velocities (x on even frames, z on odd ones) is jittered, and
//! one particle (a different one each frame) is removed if it is more than
//! 1300 units from the player. The drawing places a billboard model at each
//! particle that is within the frustum and removes the ones that are below
//! the lowest height (300 below the player) and not drawn.
//!
//! # Shape of the port
//!
//! | Original | Rust |
//! |---|---|
//! | `D_80127128` (the emitter, its pointer, 0x20 bytes) | [`FallingWeather::emitter`], a [`WeatherEmitter`] |
//! | `D_8012712C` (the live count) | [`WeatherEmitter::count`] |
//! | `D_80127134` (the cursor of the removal check) | [`FallingWeather::cursor`] |
//! | `D_80127138` (the position the effect is centred on) | [`FallingWeather::focus`] |
//! | `D_80127144` (the lowest height) | [`FallingWeather::height`] |
//! | `D_80127148` to `D_80127184` (the drawing's working storage) | [`DrawScratch`] |
//!
//! | Original | Rust |
//! |---|---|
//! | `func_800B8FE0` | [`FallingWeather::clear_particles`] |
//! | `func_800B8FEC` | [`FallingWeather::free`] |
//! | `func_800B9038` | [`FallingWeather::allocate`] |
//! | `func_800B90C8` | [`FallingWeather::start_spawning`] |
//! | `func_800B90E8` | [`FallingWeather::stop_spawning`] |
//! | `func_800B9108` | [`WeatherEmitter::remove_particle`] |
//! | `func_800B9170` | [`FallingWeather::update`] |
//! | `func_800B956C` | [`FallingWeather::draw`] |
//! | `func_800B97A4` | [`FallingWeather::draw_particle`] |
//!
//! What the functions ask of the rest of the game goes through
//! [`WeatherEnvironment`].
//!
//! # Equivalence decisions
//!
//! - **One block, four views.** The original reads the global through four
//!   struct views, one per function; the port has one struct. The word at
//!   `+0x04` is the live count (at
//!   most [`MAX_PARTICLES`]). With no emitter the count is 0 in every state
//!   the game reaches (freeing sets it); the port's count is the emitter's
//!   ([`WeatherEmitter::count`]).
//! - **The count of `func_800B9038`.** The decomp's view of the block for the
//!   allocation names the word at `+0x0C` `count`; it is the cursor of the
//!   distance check (the live count is the word at `+0x04`). The allocation
//!   resets the cursor, not the count (category D of the report).
//! - **The particle block.** The original allocates 0x960 bytes (100
//!   particles of 24 bytes) and keeps a removed particle's bytes in the slot
//!   past the count (the slot of the last particle, which the removal
//!   copies but does not clear). The port has the same block, so that the
//!   state after an update is the original's; only the live particles are
//!   read.
//! - **Removing a particle** moves the last one into its slot; with the
//!   count already reduced, an index at or past it removes the last
//!   particle without a copy ([`WeatherEmitter::remove_particle`]). The
//!   callers pass an index below the count. The original does not check the
//!   count: removing from an empty emitter would make it negative; the
//!   port requires a live particle.
//! - **The working storage of the drawing** is kept in [`DrawScratch`] so
//!   that the state after a draw is the original's; nothing outside the
//!   drawing reads it.
//! - **Return of `func_800B8FE0`.** Declared `int`, it returns nothing.
//! - **The asset** (`0x9F4`) is a model whose header holds four offsets: the
//!   particle's pivot, the second data segment, the display list and the
//!   model data. The port reads them from the asset's bytes
//!   ([`ASSET_ID`]); the commands name places in the asset
//!   ([`Address::Asset`]), not addresses.
//! - **The unused first matrix.** `func_800B97A4` converts the matrix of the
//!   particle's position into the matrix buffer and overwrites it with the
//!   final matrix. The port does not store the first; it still converts it,
//!   because the conversion stops the game for a translation beyond the
//!   fixed-point range ([`top_as_fixed_point`]).
//! - **Camera yaw and the frustum.** The camera's yaw, the visibility tests
//!   and the position the effect is centred on are the environment's
//!   (`bt_render::camera`, the player).

use bt_assets::cache::AssetData;
use bt_core::math::matrix_stack::MatrixStack;
use bt_core::math::rng::Rng;
use bt_core::math::vec3::{self, Vec3};

use crate::gfx::arena::FrameBuffers;
use crate::gfx::display_list::{
    Address, AssetId, Command, FrameBuffer, GeometryMode, MatrixOperation, MatrixTarget, Segment,
    StaticData,
};
use crate::gfx::matrix::top_as_fixed_point;

/// The most particles the weather holds.
pub const MAX_PARTICLES: usize = 100;

/// The asset of the particle model (`func_800D674C(0x9F4)`).
pub const ASSET_ID: u16 = 0x9F4;

/// How far from the focus a particle may be before it is removed.
const REMOVE_DISTANCE: f32 = 1300.0;
/// The nearest and farthest distance a new particle is placed at.
const SPAWN_DISTANCE_RANGE: (f32, f32) = (100.0, 1300.0);
/// A new particle nearer than this is pushed up out of the ground.
const GROUND_TEST_DISTANCE: f32 = 650.0;
/// The most a particle is pushed up out of the ground (5 steps of 200).
const GROUND_TEST_STEPS: u32 = 5;
/// A step up out of the ground.
const GROUND_STEP: f32 = 200.0;
/// The squared speed of the focus below which particles spread widely.
const STILL_SPEED_SQUARED: f32 = 25.0;
/// The half angle of the spread while the focus is almost still, in degrees.
const STILL_SPREAD: f32 = 100.0;
/// The half angle of the spread while the focus moves, in degrees.
const MOVING_SPREAD: f32 = 70.0;
/// How far below the focus the lowest height is.
const HEIGHT_BELOW_FOCUS: f32 = 300.0;
/// A particle further than this from the camera (per horizontal axis) is not
/// drawn.
const VIEW_LIMIT: f32 = 17_000.0;
/// A particle below this height is not drawn.
const LOWEST_DRAWN_HEIGHT: f32 = -200.0;

/// Whether the emitter adds particles.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Spawning {
    /// Not started (0): a new emitter.
    Idle,
    /// Adds a particle every frame (1).
    Active,
    /// Stopped (2): the remaining particles fall out.
    Stopped,
}

impl Spawning {
    /// The state byte of the original: 0, 1 or 2.
    pub const fn raw(self) -> u8 {
        match self {
            Spawning::Idle => 0,
            Spawning::Active => 1,
            Spawning::Stopped => 2,
        }
    }

    /// The state of a byte of the original; `None` for a value the game
    /// never writes.
    pub const fn from_raw(raw: u8) -> Option<Spawning> {
        match raw {
            0 => Some(Spawning::Idle),
            1 => Some(Spawning::Active),
            2 => Some(Spawning::Stopped),
            _ => None,
        }
    }
}

/// One falling particle (24 bytes in the original).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
#[repr(C)]
pub struct WeatherParticle {
    /// The position in the world.
    pub position: Vec3,
    /// The velocity in units per second.
    pub velocity: Vec3,
}

/// The emitter of the falling weather (the original's 0x20-byte block and
/// the 0x960 bytes of particles it points to).
#[derive(Debug, Clone, PartialEq)]
pub struct WeatherEmitter {
    /// The position of the focus at the last update.
    pub position: Vec3,
    /// How far the focus moved in the last update.
    pub movement: Vec3,
    /// Whether it adds particles.
    pub spawning: Spawning,
    /// The block of particles; the first [`count`](WeatherEmitter::count)
    /// are live and the others keep what they held.
    pub particles: [WeatherParticle; MAX_PARTICLES],
    /// How many particles are live (the word at `+0x04` of the original's
    /// block).
    pub count: usize,
}

impl WeatherEmitter {
    /// A new emitter: at the origin, not spawning, no particle live, the
    /// block of particles zeroed.
    pub fn new() -> WeatherEmitter {
        WeatherEmitter {
            position: Vec3::ZERO,
            movement: Vec3::ZERO,
            spawning: Spawning::Idle,
            particles: [WeatherParticle::default(); MAX_PARTICLES],
            count: 0,
        }
    }

    /// The live particles.
    pub fn live(&self) -> &[WeatherParticle] {
        &self.particles[..self.count]
    }

    /// Removes a particle by moving the last one into its slot
    /// (`func_800B9108`).
    ///
    /// # Panics
    ///
    /// If there is no particle (the original's count would go negative).
    #[doc(alias = "func_800B9108")]
    pub fn remove_particle(&mut self, index: usize) {
        assert!(
            self.count > 0,
            "a particle is removed from an emitter that has none"
        );
        self.count -= 1;
        if index < self.count {
            self.particles[index] = self.particles[self.count];
        }
    }
}

impl Default for WeatherEmitter {
    fn default() -> WeatherEmitter {
        WeatherEmitter::new()
    }
}

/// The working storage of the drawing: what the original keeps in globals
/// between its functions.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct DrawScratch {
    /// The camera's position at the last draw (`D_80127148`).
    pub camera_position: Vec3,
    /// The camera's rotation in degrees, pitch first (`D_80127154`).
    pub camera_rotation: Vec3,
    /// The last tested particle's position relative to the camera
    /// (`D_80127160`).
    pub view_offset: Vec3,
    /// The pivot of the last drawn particle in the world (`D_8012716C`).
    pub pivot_world: Vec3,
    /// The radius of the model for the visibility test, from the asset.
    pub radius: f32,
    /// Where the model's display list lies in the asset, once a draw has
    /// found it.
    pub model_list: Option<u32>,
    /// Where the particle's pivot block lies in the asset, once a draw has
    /// found it.
    pub pivot_block: Option<u32>,
}

/// What the falling weather asks of the rest of the game.
///
/// The methods stand for functions of other modules; they name the
/// originals and, where those are ported, the Rust item.
pub trait WeatherEnvironment {
    /// Whether the current player's camera holds the effect back: the
    /// original's `func_800A5490` (`func_8010FFD8` of `func_8008FFE8`).
    /// While it is true the update clears all particles.
    fn particles_held_back(&mut self) -> bool;

    /// The position the effect is centred on: the original's
    /// `func_8008FE68`.
    fn focus_position(&mut self) -> Vec3;

    /// The camera's yaw in degrees: the original's `func_800E3A80`
    /// ([`View::yaw`](crate::camera::view::View::yaw)).
    fn camera_yaw(&mut self) -> f32;

    /// Whether a point is below the camera's top plane: the original's
    /// `func_800E3F8C`
    /// ([`point_is_below_top_plane`](crate::camera::current::point_is_below_top_plane)).
    fn point_is_below_top_plane(&mut self, x: f32, y: f32, z: f32) -> bool;

    /// Whether a sphere may be visible: the original's `func_800E3E8C`
    /// ([`sphere_is_visible`](crate::camera::current::sphere_is_visible)).
    /// `center` is the position of a particle the caller holds.
    fn sphere_is_visible(&mut self, center: &Vec3, radius: f32) -> bool;

    /// The camera's position and rotation: the original's `func_800E39A8`
    /// ([`View::position_and_rotation`](crate::camera::view::View::position_and_rotation)).
    fn camera_position_and_rotation(&mut self) -> (Vec3, Vec3);

    /// The asset of the particle model, [`ASSET_ID`]: the original's
    /// `func_800D674C(0x9F4)`.
    fn model_asset(&mut self) -> AssetData;

    /// The buffers of the frame in progress: the original's `func_800A7180`
    /// ([`FrameArenas::current`](crate::gfx::arena::FrameArenas::current)).
    /// It hands out the same buffers each time it is asked.
    fn frame_buffers(&mut self) -> FrameBuffers<'_>;
}

/// The falling weather (`D_80127128` and the words after it).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FallingWeather {
    /// The emitter; `None` while it is not allocated.
    pub emitter: Option<WeatherEmitter>,
    /// Which particle the next update checks for distance (`D_80127134`).
    pub cursor: i32,
    /// The position the effect is centred on, as of the last update
    /// (`D_80127138`).
    pub focus: Vec3,
    /// The height below which a particle that is not drawn is removed
    /// (`D_80127144`).
    pub height: f32,
    /// The working storage of the drawing.
    pub scratch: DrawScratch,
}

impl FallingWeather {
    /// Sets the live count to 0 without freeing anything (`func_800B8FE0`).
    #[doc(alias = "func_800B8FE0")]
    pub fn clear_particles(&mut self) {
        if let Some(emitter) = &mut self.emitter {
            emitter.count = 0;
        }
    }

    /// Frees the emitter and its particles (`func_800B8FEC`).
    #[doc(alias = "func_800B8FEC")]
    pub fn free(&mut self) {
        self.emitter = None;
    }

    /// Frees the emitter, if there is one, and allocates a new one with no
    /// particles that does not spawn yet; the cursor of the distance check
    /// starts again at 0 (`func_800B9038`).
    #[doc(alias = "func_800B9038")]
    pub fn allocate(&mut self) {
        self.free();
        self.cursor = 0;
        self.emitter = Some(WeatherEmitter::new());
    }

    /// Starts spawning, if there is an emitter (`func_800B90C8`).
    #[doc(alias = "func_800B90C8")]
    pub fn start_spawning(&mut self) {
        if let Some(emitter) = &mut self.emitter {
            emitter.spawning = Spawning::Active;
        }
    }

    /// Stops spawning, if there is an emitter (`func_800B90E8`).
    #[doc(alias = "func_800B90E8")]
    pub fn stop_spawning(&mut self) {
        if let Some(emitter) = &mut self.emitter {
            emitter.spawning = Spawning::Stopped;
        }
    }

    /// Updates the emitter, if there is one (`func_800B9170`): clears it
    /// while the camera holds it back; else moves the particles, checks one
    /// for distance and adds one.
    ///
    /// `frames` is the frame counter (`func_8001211C`) and `delta` the time
    /// step (`func_800D8FF8`).
    ///
    /// # Panics
    ///
    /// Where the console stops the game: in the rotation of a new particle
    /// for an angle beyond the sine table's range.
    #[doc(alias = "func_800B9170")]
    pub fn update(
        &mut self,
        env: &mut impl WeatherEnvironment,
        rng: &mut Rng,
        frames: i32,
        delta: f32,
    ) {
        let Some(emitter) = &mut self.emitter else {
            return;
        };
        if env.particles_held_back() {
            emitter.count = 0;
            return;
        }
        // x on even frames, z on odd ones.
        let jittered_axis = (frames & 1) * 2;
        self.focus = env.focus_position();
        vec3::subtract(&mut emitter.movement, &self.focus, &emitter.position);
        emitter.position = self.focus;
        self.height = self.focus.y - HEIGHT_BELOW_FOCUS;
        for particle in &mut emitter.particles[..emitter.count] {
            particle.position.x += particle.velocity.x * delta;
            particle.position.y += particle.velocity.y * delta;
            particle.position.z += particle.velocity.z * delta;
            let jitter = rng.next_unit() * 30.0 - 15.0;
            if jittered_axis == 0 {
                particle.velocity.x += jitter;
            } else {
                particle.velocity.z += jitter;
            }
        }
        self.cursor = self.cursor.wrapping_add(1);
        if self.cursor >= 0 && (self.cursor as usize) < emitter.count {
            let far = vec3::distance(
                &emitter.particles[self.cursor as usize].position,
                &self.focus,
            ) > REMOVE_DISTANCE;
            if far {
                emitter.remove_particle(self.cursor as usize);
            }
        } else {
            self.cursor = 0;
        }
        if emitter.spawning == Spawning::Active && emitter.count < MAX_PARTICLES {
            emitter.particles[emitter.count] =
                new_particle(env, rng, &emitter.movement, &self.focus);
            emitter.count += 1;
        }
    }

    /// Draws the particles, if there are any (`func_800B956C`): sets the
    /// model's segments and the render state, draws each particle that is in
    /// view and removes those that are below the lowest height and not
    /// drawn.
    ///
    /// # Panics
    ///
    /// Where the console stops the game: in the conversion of a matrix
    /// ([`top_as_fixed_point`]), and in a rotation for an angle beyond the
    /// sine table's range. And if the asset does not hold what its header
    /// points to.
    #[doc(alias = "func_800B956C")]
    pub fn draw(&mut self, env: &mut impl WeatherEnvironment, stack: &mut MatrixStack) {
        if self
            .emitter
            .as_ref()
            .is_none_or(|emitter| emitter.count == 0)
        {
            return;
        }
        let _ = env.frame_buffers();
        let model = env.model_asset();
        let (camera_position, camera_rotation) = env.camera_position_and_rotation();
        self.scratch.camera_position = camera_position;
        self.scratch.camera_rotation = camera_rotation;
        let bytes = model.bytes();
        let header = ModelHeader::of(&bytes);
        self.scratch.model_list = Some(header.display_list.wrapping_add(8));
        self.scratch.radius = f32::from(read_u16(&bytes, header.model_data.wrapping_add(0x14)));
        {
            let buffers = env.frame_buffers();
            let list = buffers.display_list;
            list.push(Command::SetSegment {
                segment: Segment::new(1),
                base: asset_address(header.model_data.wrapping_add(0x18)),
            });
            list.push(Command::SetSegment {
                segment: Segment::new(2),
                base: asset_address(header.second_segment.wrapping_add(0x10)),
            });
            list.push(Command::GeometryMode {
                clear: GeometryMode::NONE,
                set: GeometryMode::Z_BUFFER,
            });
            list.push(Command::CallList(Address::Static(
                StaticData::WeatherParticleSetup,
            )));
            list.push(Command::SetSegment {
                segment: Segment::new(3),
                base: Address::Static(StaticData::WeatherParticleModes),
            });
        }
        self.scratch.pivot_block = Some(header.pivot);
        let mut index = 0;
        while let Some(particle) = self
            .emitter
            .as_ref()
            .and_then(|emitter| emitter.live().get(index))
        {
            let drawn = draw_one(&mut self.scratch, env, stack, &bytes, particle);
            if !drawn && particle.position.y < self.height {
                if let Some(emitter) = &mut self.emitter {
                    emitter.remove_particle(index);
                }
            } else {
                index += 1;
            }
        }
    }

    /// Draws one particle if it is within the view (`func_800B97A4`) and
    /// returns whether it did: its matrix, a call of the model's display list
    /// and the pop of the matrix.
    ///
    /// `asset` is the bytes of the model asset; the scratch's
    /// [`pivot_block`](DrawScratch::pivot_block) and
    /// [`radius`](DrawScratch::radius) are what an earlier draw left.
    ///
    /// # Panics
    ///
    /// As [`FallingWeather::draw`], and if no draw has set the scratch.
    #[doc(alias = "func_800B97A4")]
    pub fn draw_particle(
        &mut self,
        env: &mut impl WeatherEnvironment,
        stack: &mut MatrixStack,
        asset: &[u8],
        particle: &WeatherParticle,
    ) -> bool {
        draw_one(&mut self.scratch, env, stack, asset, particle)
    }
}

/// A new particle: placed in a ring around the focus, pushed up out of the
/// ground, and falling.
fn new_particle(
    env: &mut impl WeatherEnvironment,
    rng: &mut Rng,
    movement: &Vec3,
    focus: &Vec3,
) -> WeatherParticle {
    let distance = rng.next_float_in(SPAWN_DISTANCE_RANGE.0, SPAWN_DISTANCE_RANGE.1);
    let mut place = Vec3::ZERO;
    vec3::set(&mut place, 0.0, rng.next_unit() * 200.0 + 200.0, -distance);
    let spread = if vec3::length_squared(movement) < STILL_SPEED_SQUARED {
        STILL_SPREAD
    } else {
        MOVING_SPREAD
    };
    let angle = env.camera_yaw() + rng.next_float_in(-spread, spread);
    let before = place;
    vec3::rotate_y(&mut place, &before, angle);
    vec3::add_assign(&mut place, focus);
    if distance < GROUND_TEST_DISTANCE {
        let mut step = 0;
        while step < GROUND_TEST_STEPS
            && env.point_is_below_top_plane(place.x, place.y - 10.0, place.z)
        {
            place.y += GROUND_STEP;
            step += 1;
        }
    }
    let mut velocity = Vec3::ZERO;
    vec3::set(&mut velocity, 0.0, rng.next_float_in(-150.0, -50.0), 0.0);
    WeatherParticle {
        position: place,
        velocity,
    }
}

/// The four offsets of the model asset's header.
struct ModelHeader {
    /// Where the particle's pivot block lies (`+0x04`).
    pivot: u32,
    /// The offset of the second data segment (`+0x08`, a signed halfword).
    second_segment: u32,
    /// Where the model's display list lies, 8 bytes before the call (`+0x0C`).
    display_list: u32,
    /// Where the model data lies (`+0x10`).
    model_data: u32,
}

impl ModelHeader {
    fn of(asset: &[u8]) -> ModelHeader {
        ModelHeader {
            pivot: read_u32(asset, 4),
            second_segment: i32::from(read_u16(asset, 8) as i16) as u32,
            display_list: read_u32(asset, 0xC),
            model_data: read_u32(asset, 0x10),
        }
    }
}

/// The bytes `length` long at `offset` of the asset.
fn asset_bytes(asset: &[u8], offset: u32, length: usize) -> &[u8] {
    let start = offset as usize;
    asset
        .get(start..start.saturating_add(length))
        .expect("the weather asset does not hold what its header points to")
}

fn read_u16(asset: &[u8], offset: u32) -> u16 {
    u16::from_be_bytes(asset_bytes(asset, offset, 2).try_into().expect("two bytes"))
}

fn read_u32(asset: &[u8], offset: u32) -> u32 {
    u32::from_be_bytes(
        asset_bytes(asset, offset, 4)
            .try_into()
            .expect("four bytes"),
    )
}

fn read_f32(asset: &[u8], offset: u32) -> f32 {
    f32::from_bits(read_u32(asset, offset))
}

/// A place in the model asset. The offsets come from the asset's header
/// and are added to its address as words; the address keeps them as the
/// signed offset of [`Address::Asset`] (same bits).
fn asset_address(offset: u32) -> Address {
    Address::Asset {
        asset: AssetId(u32::from(ASSET_ID)),
        offset: offset as i32,
    }
}

/// `func_800B97A4`.
fn draw_one(
    scratch: &mut DrawScratch,
    env: &mut impl WeatherEnvironment,
    stack: &mut MatrixStack,
    asset: &[u8],
    particle: &WeatherParticle,
) -> bool {
    vec3::subtract(
        &mut scratch.view_offset,
        &particle.position,
        &scratch.camera_position,
    );
    let view = scratch.view_offset;
    let in_view = view.x > -VIEW_LIMIT
        && view.x < VIEW_LIMIT
        && particle.position.y > LOWEST_DRAWN_HEIGHT
        && view.z > -VIEW_LIMIT
        && view.z < VIEW_LIMIT
        && env.sphere_is_visible(&particle.position, scratch.radius);
    if !in_view {
        return false;
    }
    let pivot_block = scratch
        .pivot_block
        .expect("a particle is drawn before the weather has found its asset");
    let model_list = scratch
        .model_list
        .expect("a particle is drawn before the weather has found its asset");
    let position = particle.position;
    stack.reset_to_translation(position.x, position.y, position.z);
    // The original converts this matrix into the buffer and overwrites it
    // below; only the conversion's stop is left of it.
    let _ = top_as_fixed_point(stack);
    let pivot = Vec3::new(
        read_f32(asset, pivot_block.wrapping_add(0xC)),
        read_f32(asset, pivot_block.wrapping_add(0x10)),
        read_f32(asset, pivot_block.wrapping_add(0x14)),
    );
    stack.transform_point(&mut scratch.pivot_world, &pivot);
    let world = scratch.pivot_world;
    stack.reset_to_translation(world.x, world.y, world.z);
    stack.rotate_yaw(scratch.camera_rotation.y);
    stack.rotate_pitch(scratch.camera_rotation.x);
    stack.translate(-pivot.x, -pivot.y, -pivot.z);
    let matrix = top_as_fixed_point(stack);
    let buffers = env.frame_buffers();
    let slot = buffers.matrices.push(matrix);
    buffers.display_list.push(Command::Matrix {
        matrix: Address::Frame {
            buffer: FrameBuffer::Matrices,
            offset: slot as u32 * 64,
        },
        target: MatrixTarget::ModelView,
        operation: MatrixOperation::Load,
        push: true,
    });
    buffers
        .display_list
        .push(Command::CallList(asset_address(model_list)));
    buffers.display_list.push(Command::PopMatrix { count: 1 });
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gfx::arena::Arena;
    use crate::gfx::display_list::DisplayList;
    use crate::gfx::matrix::FixedPointMatrix;
    use bt_assets::model::N64Vertex;
    use bt_core::math::trig::{SINE_TABLE_LEN, SineTable, TWO_PI};

    /// The synthetic sine table of the tests of `trig` (not the game's table).
    fn install_sine_table() {
        let words: Vec<u32> = (0..SINE_TABLE_LEN)
            .map(|k| {
                let exact = match k {
                    0 | 1024 => Some(0.0),
                    512 => Some(1.0),
                    1536 => Some(-1.0),
                    _ => None,
                };
                exact
                    .unwrap_or_else(|| (k as f32 * TWO_PI / SINE_TABLE_LEN as f32).sin())
                    .to_bits()
            })
            .collect();
        SineTable::from_words(&words).unwrap().install();
    }

    struct Fake {
        held_back: bool,
        focus: Vec3,
        yaw: f32,
        ground: bool,
        visible: bool,
        asset: AssetData,
        list: DisplayList,
        matrices: Arena<FixedPointMatrix>,
        vertices: Arena<N64Vertex>,
        asked: Vec<&'static str>,
    }

    /// An asset whose header points to a pivot block at 0x40 (the pivot 1, 2,
    /// 3 at +0x4C), a display list at 0x80 and model data at 0x100.
    fn asset() -> AssetData {
        let mut bytes = vec![0u8; 0x200];
        bytes[4..8].copy_from_slice(&0x40u32.to_be_bytes());
        bytes[8..10].copy_from_slice(&0x20i16.to_be_bytes());
        bytes[0xC..0x10].copy_from_slice(&0x80u32.to_be_bytes());
        bytes[0x10..0x14].copy_from_slice(&0x100u32.to_be_bytes());
        bytes[0x114..0x116].copy_from_slice(&50u16.to_be_bytes());
        for (i, value) in [1.0f32, 2.0, 3.0].into_iter().enumerate() {
            bytes[0x4C + 4 * i..0x50 + 4 * i].copy_from_slice(&value.to_be_bytes());
        }
        AssetData::from_vec(bytes)
    }

    fn fake() -> Fake {
        Fake {
            held_back: false,
            focus: Vec3::new(100.0, 50.0, -20.0),
            yaw: 0.0,
            ground: false,
            visible: true,
            asset: asset(),
            list: DisplayList::new(),
            matrices: Arena::with_capacity(16),
            vertices: Arena::with_capacity(0),
            asked: Vec::new(),
        }
    }

    impl WeatherEnvironment for Fake {
        fn particles_held_back(&mut self) -> bool {
            self.held_back
        }
        fn focus_position(&mut self) -> Vec3 {
            self.focus
        }
        fn camera_yaw(&mut self) -> f32 {
            self.yaw
        }
        fn point_is_below_top_plane(&mut self, _: f32, _: f32, _: f32) -> bool {
            self.ground
        }
        fn sphere_is_visible(&mut self, _: &Vec3, radius: f32) -> bool {
            assert_eq!(radius, 50.0);
            self.visible
        }
        fn camera_position_and_rotation(&mut self) -> (Vec3, Vec3) {
            self.asked.push("camera");
            (Vec3::ZERO, Vec3::ZERO)
        }
        fn model_asset(&mut self) -> AssetData {
            self.asked.push("asset");
            self.asset.clone()
        }
        fn frame_buffers(&mut self) -> FrameBuffers<'_> {
            FrameBuffers {
                display_list: &mut self.list,
                matrices: &mut self.matrices,
                vertices: &mut self.vertices,
            }
        }
    }

    fn weather_with(count: usize) -> FallingWeather {
        let mut weather = FallingWeather::default();
        weather.allocate();
        let emitter = weather.emitter.as_mut().unwrap();
        for (i, particle) in emitter.particles[..count].iter_mut().enumerate() {
            particle.position = Vec3::new(i as f32, 0.0, 0.0);
            particle.velocity = Vec3::new(0.0, -10.0, 0.0);
        }
        emitter.count = count;
        weather
    }

    #[test]
    fn removing_a_particle_moves_the_last_into_its_slot() {
        let mut weather = weather_with(3);
        let emitter = weather.emitter.as_mut().unwrap();
        emitter.remove_particle(0);
        assert_eq!(emitter.count, 2);
        assert_eq!(emitter.particles[0].position.x, 2.0);
        assert_eq!(emitter.particles[1].position.x, 1.0);
        // The slot of the old last particle keeps its bytes.
        assert_eq!(emitter.particles[2].position.x, 2.0);
        // An index at the reduced count copies nothing.
        emitter.remove_particle(1);
        assert_eq!(emitter.count, 1);
        assert_eq!(emitter.particles[0].position.x, 2.0);
    }

    #[test]
    #[should_panic(expected = "has none")]
    fn removing_from_an_empty_emitter_panics() {
        weather_with(0).emitter.as_mut().unwrap().remove_particle(0);
    }

    #[test]
    fn allocating_starts_the_cursor_again_and_the_state_follows_start_and_stop() {
        let mut weather = weather_with(4);
        weather.cursor = 7;
        weather.allocate();
        assert_eq!(weather.cursor, 0);
        assert_eq!(weather.emitter.as_ref().unwrap().count, 0);
        weather.start_spawning();
        assert_eq!(weather.emitter.as_ref().unwrap().spawning, Spawning::Active);
        weather.stop_spawning();
        assert_eq!(
            weather.emitter.as_ref().unwrap().spawning,
            Spawning::Stopped
        );
        weather.free();
        assert!(weather.emitter.is_none());
        // Without an emitter these do nothing.
        weather.start_spawning();
        weather.stop_spawning();
        weather.clear_particles();
        assert!(weather.emitter.is_none());
    }

    #[test]
    fn a_held_back_update_clears_the_particles_and_nothing_else() {
        let mut env = fake();
        env.held_back = true;
        let mut weather = weather_with(5);
        let mut rng = Rng::new();
        weather.update(&mut env, &mut rng, 0, 0.1);
        assert_eq!(weather.emitter.as_ref().unwrap().count, 0);
        assert_eq!(weather.focus, Vec3::ZERO);
        assert_eq!(weather.cursor, 0);
    }

    #[test]
    fn an_update_moves_the_particles_and_removes_a_far_one_at_the_cursor() {
        let mut env = fake();
        let mut weather = weather_with(3);
        // The particle the first update checks (index 1) is far from the focus.
        weather.emitter.as_mut().unwrap().particles[1].position = Vec3::new(5000.0, 0.0, 0.0);
        weather.cursor = 0;
        let mut rng = Rng::new();
        weather.update(&mut env, &mut rng, 2, 0.5);
        let emitter = weather.emitter.as_ref().unwrap();
        assert_eq!(emitter.count, 2);
        // The last particle (2) moved by its velocity and then into slot 1.
        assert_eq!(emitter.particles[1].position, Vec3::new(2.0, -5.0, 0.0));
        assert_eq!(weather.cursor, 1);
        assert_eq!(weather.focus, env.focus);
        assert_eq!(weather.height, 50.0 - 300.0);
        assert_eq!(emitter.position, env.focus);
        assert_eq!(emitter.movement, env.focus);
    }

    #[test]
    fn the_cursor_wraps_to_zero_past_the_count() {
        let mut env = fake();
        let mut weather = weather_with(2);
        weather.cursor = 5;
        let mut rng = Rng::new();
        weather.update(&mut env, &mut rng, 1, 0.1);
        assert_eq!(weather.cursor, 0);
        assert_eq!(weather.emitter.as_ref().unwrap().count, 2);
    }

    #[test]
    fn an_even_frame_jitters_the_x_velocity_and_an_odd_frame_the_z_velocity() {
        for (frames, x, z) in [(0, true, false), (1, false, true), (2, true, false)] {
            let mut env = fake();
            let mut weather = weather_with(1);
            weather.update(&mut env, &mut Rng::new(), frames, 0.0);
            let velocity = weather.emitter.as_ref().unwrap().particles[0].velocity;
            assert_eq!(velocity.x != 0.0, x, "frame {frames}");
            assert_eq!(velocity.z != 0.0, z, "frame {frames}");
            assert_eq!(velocity.y, -10.0);
        }
    }

    #[test]
    fn a_spawning_update_adds_one_particle_100_to_1300_units_from_the_focus() {
        install_sine_table();
        let mut env = fake();
        let mut weather = weather_with(0);
        weather.start_spawning();
        let mut rng = Rng::new();
        rng.primary.seed = 12345;
        weather.update(&mut env, &mut rng, 0, 0.0);
        let emitter = weather.emitter.as_ref().unwrap();
        assert_eq!(emitter.count, 1);
        let particle = emitter.particles[0];
        let horizontal = ((particle.position.x - env.focus.x).powi(2)
            + (particle.position.z - env.focus.z).powi(2))
        .sqrt();
        assert!((99.0..=1301.0).contains(&horizontal), "{horizontal}");
        assert!(particle.position.y >= env.focus.y + 200.0);
        assert!((-150.0..=-50.0).contains(&particle.velocity.y));
        assert_eq!((particle.velocity.x, particle.velocity.z), (0.0, 0.0));
    }

    #[test]
    fn a_full_emitter_adds_nothing() {
        install_sine_table();
        let mut env = fake();
        let mut weather = weather_with(MAX_PARTICLES);
        weather.start_spawning();
        weather.update(&mut env, &mut Rng::new(), 0, 0.0);
        assert_eq!(weather.emitter.as_ref().unwrap().count, MAX_PARTICLES);
    }

    #[test]
    fn ground_above_a_near_particle_pushes_it_up_five_times() {
        install_sine_table();
        let mut weather = weather_with(0);
        weather.start_spawning();
        // Find a seed with a near placement (under 650 units).
        for seed in 1..200u32 {
            let mut rng = Rng::new();
            rng.primary.seed = seed;
            let mut plain = weather.clone();
            plain.update(&mut fake(), &mut rng.clone(), 0, 0.0);
            let particle = plain.emitter.as_ref().unwrap().particles[0];
            let focus = plain.focus;
            let distance = ((particle.position.x - focus.x).powi(2)
                + (particle.position.z - focus.z).powi(2))
            .sqrt();
            if distance < 640.0 {
                let mut env = fake();
                env.ground = true;
                let mut raised = weather.clone();
                raised.update(&mut env, &mut rng, 0, 0.0);
                let lifted = raised.emitter.as_ref().unwrap().particles[0].position.y;
                assert_eq!(lifted, particle.position.y + 1000.0);
                return;
            }
        }
        panic!("no seed placed a particle nearer than 640 units");
    }

    #[test]
    fn drawing_without_particles_asks_for_nothing() {
        let mut env = fake();
        let mut weather = weather_with(0);
        weather.draw(&mut env, &mut MatrixStack::new());
        assert!(env.asked.is_empty());
        assert!(env.list.commands().is_empty());
        FallingWeather::default().draw(&mut env, &mut MatrixStack::new());
        assert!(env.asked.is_empty());
    }

    #[test]
    fn a_visible_particle_is_drawn_with_a_matrix_a_call_and_a_pop() {
        install_sine_table();
        let mut env = fake();
        let mut weather = weather_with(1);
        weather.emitter.as_mut().unwrap().particles[0].position = Vec3::new(10.0, 20.0, 30.0);
        weather.height = -1000.0;
        weather.draw(&mut env, &mut MatrixStack::new());
        let commands = env.list.commands();
        assert_eq!(commands.len(), 5 + 3);
        assert_eq!(
            commands[0],
            Command::SetSegment {
                segment: Segment::new(1),
                base: asset_address(0x118),
            }
        );
        assert_eq!(
            commands[1],
            Command::SetSegment {
                segment: Segment::new(2),
                base: asset_address(0x30),
            }
        );
        assert_eq!(
            commands[2],
            Command::GeometryMode {
                clear: GeometryMode::NONE,
                set: GeometryMode::Z_BUFFER
            }
        );
        assert_eq!(
            commands[3],
            Command::CallList(Address::Static(StaticData::WeatherParticleSetup))
        );
        assert_eq!(
            commands[4],
            Command::SetSegment {
                segment: Segment::new(3),
                base: Address::Static(StaticData::WeatherParticleModes),
            }
        );
        assert_eq!(
            commands[5],
            Command::Matrix {
                matrix: Address::Frame {
                    buffer: FrameBuffer::Matrices,
                    offset: 0
                },
                target: MatrixTarget::ModelView,
                operation: MatrixOperation::Load,
                push: true,
            }
        );
        assert_eq!(commands[6], Command::CallList(asset_address(0x88)));
        assert_eq!(commands[7], Command::PopMatrix { count: 1 });
        assert_eq!(env.matrices.len(), 1);
        assert_eq!(env.asked, ["asset", "camera"]);
        let scratch = weather.scratch;
        assert_eq!(scratch.radius, 50.0);
        assert_eq!(scratch.pivot_world, Vec3::new(11.0, 22.0, 33.0));
        assert_eq!(scratch.model_list, Some(0x88));
        assert_eq!(scratch.pivot_block, Some(0x40));
    }

    #[test]
    fn an_unseen_particle_below_the_lowest_height_is_removed_and_one_above_stays() {
        install_sine_table();
        let mut env = fake();
        env.visible = false;
        let mut weather = weather_with(3);
        {
            let particles = &mut weather.emitter.as_mut().unwrap().particles;
            particles[0].position = Vec3::new(0.0, -500.0, 0.0);
            particles[1].position = Vec3::new(0.0, 500.0, 0.0);
            particles[2].position = Vec3::new(0.0, -600.0, 0.0);
        }
        weather.height = -100.0;
        weather.draw(&mut env, &mut MatrixStack::new());
        let emitter = weather.emitter.as_ref().unwrap();
        // Particle 0 is removed (2 moves into its slot and is removed in turn).
        assert_eq!(emitter.count, 1);
        assert_eq!(emitter.particles[0].position.y, 500.0);
        assert!(env.matrices.is_empty());
    }

    #[test]
    fn a_particle_out_of_the_box_is_not_drawn() {
        install_sine_table();
        let mut env = fake();
        let mut weather = weather_with(1);
        weather.scratch.camera_position = Vec3::ZERO;
        weather.scratch.model_list = Some(0);
        weather.scratch.pivot_block = Some(0x40);
        weather.scratch.radius = 50.0;
        let bytes = env.asset.bytes().clone();
        let mut stack = MatrixStack::new();
        let particle = |x, y, z| WeatherParticle {
            position: Vec3::new(x, y, z),
            velocity: Vec3::ZERO,
        };
        for (particle, drawn) in [
            (particle(0.0, 0.0, 0.0), true),
            (particle(17_000.0, 0.0, 0.0), false),
            (particle(-17_000.0, 0.0, 0.0), false),
            (particle(0.0, 0.0, 17_000.0), false),
            (particle(0.0, 0.0, -17_000.0), false),
            (particle(16_999.0, 0.0, 16_999.0), true),
            (particle(0.0, -200.0, 0.0), false),
            (particle(0.0, -199.0, 0.0), true),
        ] {
            assert_eq!(
                weather.draw_particle(&mut env, &mut stack, &bytes, &particle),
                drawn,
                "{particle:?}"
            );
        }
    }

    #[test]
    #[should_panic(expected = "does not hold")]
    fn an_asset_that_is_too_short_is_refused() {
        let mut env = fake();
        env.asset = AssetData::from_vec(vec![0; 8]);
        let mut weather = weather_with(1);
        weather.draw(&mut env, &mut MatrixStack::new());
    }

    #[test]
    fn the_spawning_states_are_the_bytes_of_the_original() {
        for (state, raw) in [
            (Spawning::Idle, 0),
            (Spawning::Active, 1),
            (Spawning::Stopped, 2),
        ] {
            assert_eq!(state.raw(), raw);
            assert_eq!(Spawning::from_raw(raw), Some(state));
        }
        assert_eq!(Spawning::from_raw(3), None);
    }
}
