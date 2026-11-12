//! The particle emitter: its data, the spawning of a particle with random
//! parameters, and the setters that configure it.
//!
//! Ported from `core2/1E93440.c` (decomp `dd255b2`), the part that is not the
//! script interpreter ([`script`](super::script)): `func_800B9B50`,
//! `func_800BA198` to `func_800BA2E8` and the setters `func_800BA3FC` to
//! `func_800BABA0`. The two functions that disappear are listed under
//! "Not ported".
//!
//! # What the original does
//!
//! An emitter is a heap block of `0xD4` bytes of settings followed by room
//! for a fixed number of particles of `0x3C` bytes each. Three pointers in
//! the settings delimit the particles: the start of the array (`+0x8C`), the
//! end of the live particles (`+0x90`) and the end of the room (`+0x94`).
//! Spawning takes the particle at the live end and moves the end on; a
//! particle that dies is replaced by the last live one.
//!
//! # Shape of the port
//!
//! The settings are [`EmitterSettings`], the particles a `Vec<Particle>` of
//! the emitter's capacity ([`Emitter`]). The live range is `0..live_end`
//! (the start never moves: only the defragmenter re-bases the pointers, and
//! Rust allocations do not move) and `spawn_limit` is the end of the room,
//! which shrinks when a particle of a finite batch dies. Spawning a particle
//! takes the settings and the particle separately ([`spawn_particle`]), as
//! the original takes the two pointers.
//!
//! | Original | Rust |
//! |---|---|
//! | `func_800B9B50` | [`spawn_particle`] |
//! | `func_800BA198` | [`Emitter::live_particle_count`] |
//! | `func_800BA1D0` | [`Emitter::spawn_in_box`] |
//! | `func_800BA22C` | [`Emitter::spawn`] |
//! | `func_800BA28C` | [`Emitter::is_finished`] |
//! | `func_800BA2C4` | [`Emitter::free`] |
//! | `func_800BA2E8` | [`Emitter::new`] |
//! | `func_800BA3FC` | [`EmitterSettings::set_asset`] |
//! | `func_800BA450` | [`EmitterSettings::set_acceleration_range`] |
//! | `func_800BA4B0` | [`EmitterSettings::set_alpha`] |
//! | `func_800BA4B8` | [`EmitterSettings::set_bounce_sound`] |
//! | `func_800BA4C4` | [`EmitterSettings::set_restitution`] |
//! | `func_800BA4D0` | [`EmitterSettings::set_min_y`] |
//! | `func_800BA544` | [`EmitterSettings::set_last_bounce_callback`] |
//! | `func_800BA54C` | [`EmitterSettings::set_bounce_count`] |
//! | `func_800BA554` | [`EmitterSettings::set_bounce_pitch_range`] |
//! | `func_800BA568` | [`EmitterSettings::set_max_y`] |
//! | `func_800BA574` | [`EmitterSettings::copy_spare_vector`] |
//! | `func_800BA594` | [`EmitterSettings::set_fade`] |
//! | `func_800BA5A8` | [`EmitterSettings::set_flags`] |
//! | `func_800BA5B0` | [`EmitterSettings::set_initial_frame_range`] |
//! | `func_800BA5BC` | [`EmitterSettings::set_frame_rate_range`] |
//! | `func_800BA5D0` | [`Emitter::set_origin_height`] |
//! | `func_800BA610` | [`EmitterSettings::set_vertical_acceleration_range`] |
//! | `func_800BA660` | [`EmitterSettings::set_water_source`] |
//! | `func_800BA670` | [`EmitterSettings::set_asset_type_from`] |
//! | `func_800BA6B0` | [`EmitterSettings::set_box_range`] |
//! | `func_800BA714` | [`EmitterSettings::set_sphere_radius_range`] |
//! | `func_800BA730` | [`EmitterSettings::set_cylinder_range`] |
//! | `func_800BA75C` | [`EmitterSettings::set_origin`] |
//! | `func_800BA77C` | [`EmitterSettings::set_initial_rotation`] |
//! | `func_800BA7C4` | [`EmitterSettings::set_start_size_range`] |
//! | `func_800BA7FC` | [`EmitterSettings::set_end_size_range`] |
//! | `func_800BA834` | [`EmitterSettings::set_angular_velocity_range`] |
//! | `func_800BA894` | [`EmitterSettings::set_interval_range`] |
//! | `func_800BA8F8` | [`EmitterSettings::set_lifetime_range`] |
//! | `func_800BA930` | [`EmitterSettings::set_velocity_box`] |
//! | `func_800BA994` | [`EmitterSettings::set_velocity_cone`] |
//! | `func_800BAA60` | [`EmitterSettings::set_velocity_radial`] |
//! | `func_800BAA9C` | [`EmitterSettings::set_size_range_same`] |
//! | `func_800BAAE4` | [`EmitterSettings::set_pulse_amplitude`] |
//! | `func_800BAB1C` | [`EmitterSettings::set_pulse_phase`] |
//! | `func_800BAB54` | [`EmitterSettings::set_pulse_period`] |
//! | `func_800BAB60` | [`EmitterSettings::set_color_rgb`] |
//! | `func_800BAB80` | [`EmitterSettings::set_color`] |
//! | `func_800BABA0` | [`EmitterSettings::start_for`] |
//!
//! # Not ported
//!
//! `func_800BABB0` is an empty function without a caller. `func_800BA2C4`
//! hands a block to the heap (`heap_free`): [`Emitter::free`] consumes the
//! value. The script interpreter `func_800BABB8` and the wrappers
//! `func_800BBCB8` and `func_800BBD18` are in [`script`](super::script).
//!
//! # Equivalence decisions
//!
//! - **Field names.** The decomp names the settings by offset (`unk_52`). The
//!   port names what each field does, from the functions that read it
//!   ([`spawn_particle`], the update in [`manager`](super::manager) and the
//!   drawing in [`draw`](super::draw)). The byte at `+0x06` and the two at
//!   `+0xA6` are never read or written by any function and are not modelled
//!   (the three pointers are the live range of [`Emitter`]).
//! - **Fixed point.** Sizes, lifetimes and frames are 8.8 fixed point in
//!   `i16`; positions and velocities are `i16`; the port keeps the integer
//!   types, since the truncations and wraps are behaviour. A float that is
//!   stored into an `i16` is converted to a 32-bit integer first
//!   ([`truncate_to_i32`], which stops where the console does) and then
//!   narrowed; a sum of integers is narrowed with `as i16`.
//! - **The `active` flag** of a particle is the top bit (`0x80`) of the byte
//!   at `+0x39` (the C declares a bit field, which IDO fills from the most
//!   significant bit). The other seven bits are kept ([`Particle::flags_low`]).
//! - **Callbacks.** The settings hold a function pointer (`+0xC0`, called when
//!   the last bounce of a particle ends). It is an [`Option`] of a Rust
//!   function ([`BounceCallback`]).
//! - **Missing arguments.** `func_800BA574`, `func_800BA75C`, `func_800BAB60`
//!   and `func_800BAB80` take the emitter and pass `emitter + offset` to a
//!   copy as the destination, leaving the source out; the register still
//!   holds the caller's second argument (category D of the report). The
//!   port takes the source explicitly. `func_800BA574` has no caller in the
//!   game (decomp `dd255b2`).
//! - **Multiplications by one.** `func_800BA5BC` stores the first argument
//!   times `1.0f` (a leftover of the matching C); the product is the operand
//!   for every float the running game can hold, so the port stores the
//!   operand.
//! - **Return values of K&R functions.** `func_800BA28C` has no `return` for a
//!   non-empty emitter; the register presumably holds the zero of the
//!   emptiness test, so the port returns `false` (category A: the oracle runs
//!   emitters without live particles only). The setters declared `int` without a return
//!   (`func_800BA4B0`, `func_800BA54C`, `func_800BA554`, `func_800BA574`,
//!   `func_800BA5A8`, `func_800BA5BC`, `func_800BA610`, `func_800BA6B0`,
//!   `func_800BA75C`, `func_800BAB60`, `func_800BAB80`) leave a callee's value
//!   or the stored value in `$v0`; no caller reads it (decomp `dd255b2`), so
//!   the ports return nothing.

use bt_core::math::color::{self, Rgb8, Rgba8};
use bt_core::math::float::truncate_to_i32;
use bt_core::math::rng::Rng;
use bt_core::math::scalar::wrap_angle_degrees;
use bt_core::math::vec3::{self, ShortVec3, Vec3};

/// The size of the room one particle takes in an emitter's block, in bytes.
pub const PARTICLE_SIZE: usize = 0x3C;

/// The size of an emitter's settings, in bytes.
pub const SETTINGS_SIZE: usize = 0xD4;

/// The asset type of a sprite: the emitter animates the frames of its sprite.
pub const ASSET_TYPE_SPRITE: u8 = 7;

/// The asset type of a model.
pub const ASSET_TYPE_MODEL: u8 = 0;

/// The `spawn_mode` of an emitter that spawns on an interval until it is
/// told to stop.
pub const SPAWN_CONTINUOUS: u8 = 0;
/// The `spawn_mode` of an emitter that spawns the room it has, one particle
/// per interval, and then stops.
pub const SPAWN_BATCH: u8 = 1;
/// The `spawn_mode` of an emitter that does not spawn (the state after
/// [`Emitter::new`]).
pub const SPAWN_STOPPED: u8 = 2;

/// The `animation_mode` that leaves the frame of a particle as it is.
pub const ANIMATION_NONE: u8 = 0;
/// The `animation_mode` that advances the frame and starts again at the
/// end.
pub const ANIMATION_LOOP: u8 = 1;
/// The `animation_mode` that advances the frame and stays on the last one.
pub const ANIMATION_HOLD_LAST: u8 = 2;

/// The `velocity_mode` whose velocity is drawn per axis between two vectors.
pub const VELOCITY_BOX: u8 = 0;
/// The `velocity_mode` whose velocity points in a direction drawn from a
/// cone of angles.
pub const VELOCITY_CONE: u8 = 1;
/// The `velocity_mode` whose velocity points away from (or towards) a point.
pub const VELOCITY_RADIAL: u8 = 2;

/// The [`EmitterSettings::min_y`] of an emitter without a floor.
pub const NO_FLOOR: i16 = i16::MIN;
/// The [`EmitterSettings::max_y`] of an emitter without a ceiling.
pub const NO_CEILING: i16 = i16::MAX;

/// The spawn shape of a box: a position drawn per axis.
pub const SHAPE_BOX: u8 = 0;
/// The spawn shape of a sphere.
pub const SHAPE_SPHERE: u8 = 1;
/// The spawn shape of a cylinder.
pub const SHAPE_CYLINDER: u8 = 2;

/// Flags of [`EmitterSettings::flags`].
pub mod flag {
    /// The sprite particles are drawn flat (rotated 90 degrees about x).
    pub const FLAT: u16 = 0x1;
    /// A particle that bounces keeps its size.
    pub const KEEP_SIZE_ON_BOUNCE: u16 = 0x2;
    /// The emitter is drawn in the second pass.
    pub const SECOND_PASS: u16 = 0x4;
    /// Every spawn clears `animation_mode`.
    pub const CLEAR_ANIMATION_MODE_ON_SPAWN: u16 = 0x8;
    /// Every spawn clears `render_mode`.
    pub const CLEAR_RENDER_MODE_ON_SPAWN: u16 = 0x10;
    /// The sprites are drawn with their own colour only.
    pub const IGNORE_COLOR: u16 = 0x20;
    /// A box spawn interpolates between the two corners with one random
    /// number, in absolute coordinates.
    pub const SPAWN_ABSOLUTE: u16 = 0x40;
    /// A bounce also damps the horizontal velocity.
    pub const DAMP_HORIZONTAL_ON_BOUNCE: u16 = 0x80;
    /// The floor test is a raycast against the map with the second flag set.
    pub const RAYCAST_WITH_WATER: u16 = 0x100;
    /// Sprites are drawn with the second sprite flag.
    pub const SPRITE_FLAG_B: u16 = 0x200;
    /// The particles spawn with a random rotation.
    pub const RANDOM_ROTATION: u16 = 0x400;
    /// The sprites are drawn with the first sprite flag (set by chance).
    pub const SPRITE_FLAG_A: u16 = 0x800;
    /// A particle that was not drawn since the last update is removed.
    pub const REMOVE_WHEN_NOT_DRAWN: u16 = 0x1000;
    /// The velocity of a particle is damped every update.
    pub const DAMP_VELOCITY: u16 = 0x2000;
    /// The rotation of a particle is damped every update.
    pub const DAMP_ROTATION: u16 = 0x4000;
    /// A radial velocity points towards the point.
    pub const VELOCITY_INWARD: u16 = 0x8000;
}

/// The function an emitter calls when the last bounce of one of its
/// particles has happened: the emitter and the particle's position.
pub type BounceCallback = fn(&mut EmitterSettings, &Vec3);

/// One particle (`0x3C` bytes). Positions and velocities are `i16`; sizes,
/// lifetimes and frames are 8.8 fixed point.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Particle {
    /// The acceleration, added to the velocity each update (`+0x00`).
    pub acceleration: [i16; 3],
    /// The position (`+0x06`).
    pub position: [i16; 3],
    /// The fade, from 0 to 1 (`+0x0C`); the alpha when the particle is drawn.
    pub fade: f32,
    /// The rotation in degrees (`+0x10`); the third component turns a sprite.
    pub rotation: [f32; 3],
    /// The age in seconds (`+0x1C`).
    pub age: f32,
    /// The change of the rotation per second (`+0x20`).
    pub angular_velocity: [i16; 3],
    /// The velocity (`+0x26`).
    pub velocity: [i16; 3],
    /// The sprite frame, with the frame number in the high byte (`+0x2C`).
    pub frame: i16,
    /// The change of the frame per second (`+0x2E`).
    pub frame_rate: i16,
    /// The current size (`+0x30`).
    pub size: i16,
    /// The size at birth (`+0x32`).
    pub size_start: i16,
    /// The size at the end of the life minus the size at birth (`+0x34`).
    pub size_delta: i16,
    /// The lifetime (`+0x36`).
    pub lifetime: i16,
    /// The bounces left (`+0x38`).
    pub bounces: u8,
    /// Set when the particle is spawned and when it is drawn; the update
    /// clears it (the top bit of the byte at `+0x39`).
    pub active: bool,
    /// The low seven bits of the byte at `+0x39`, which nothing uses.
    pub flags_low: u8,
    /// The two bytes at `+0x3A`, which nothing uses.
    pub padding: [u8; 2],
}

/// The settings of an emitter (the first `0xD4` bytes of its block, without
/// the three pointers that delimit the particles).
#[derive(Debug, Clone, Copy, Default)]
pub struct EmitterSettings {
    /// The behaviour flags, see [`flag`] (`+0x00`).
    pub flags: u16,
    /// The asset (sprite or model) the particles are drawn with (`+0x02`).
    pub asset_id: u16,
    /// How the velocity of a new particle is chosen: [`VELOCITY_BOX`],
    /// [`VELOCITY_CONE`] or [`VELOCITY_RADIAL`] (`+0x04`).
    pub velocity_mode: u8,
    /// Where a new particle appears: [`SHAPE_BOX`], [`SHAPE_SPHERE`] or
    /// [`SHAPE_CYLINDER`] (`+0x05`).
    pub spawn_shape: u8,
    /// [`SPAWN_CONTINUOUS`], [`SPAWN_BATCH`] or [`SPAWN_STOPPED`] (`+0x07`).
    pub spawn_mode: u8,
    /// Set by the update when the emitter has run out and is to be freed
    /// (`+0x08`).
    pub finished: bool,
    /// The emitter is freed when it has run out (`+0x09`); the shared
    /// emitters of the cache clear it.
    pub free_when_finished: bool,
    /// The type of the asset: [`ASSET_TYPE_MODEL`] or [`ASSET_TYPE_SPRITE`]
    /// (`+0x0A`).
    pub asset_type: u8,
    /// The number of frames of the sprite (`+0x0B`).
    pub frame_count: u8,
    /// A vector that a script opcode and `func_800BA574` set and nothing
    /// reads (`+0x0C`).
    pub spare_vector: ShortVec3,
    /// The position of the emitter (`+0x12`).
    pub origin: ShortVec3,
    /// The fade is zero until this fraction of the life (`+0x18`).
    pub fade_in_end: f32,
    /// The fade starts to decline at this fraction of the life (`+0x1C`).
    pub fade_out_start: f32,
    /// The time until the next particle spawns (`+0x20`).
    pub spawn_timer: f32,
    /// The time the emitter still emits, if positive (`+0x24`).
    pub duration: f32,
    /// The lower corner of the box (or the radii and heights of a sphere or
    /// cylinder) a position is drawn from (`+0x28`). A sphere uses `x` and
    /// `y` as the radius range; a cylinder the radius range in `x` and `y`
    /// and the height range between `spawn_max.x` and `spawn_min.z`.
    pub spawn_min: ShortVec3,
    /// The upper corner of the box (`+0x2E`).
    pub spawn_max: ShortVec3,
    /// The lower bound of the acceleration of a new particle (`+0x34`).
    pub acceleration_min: ShortVec3,
    /// The upper bound of the acceleration of a new particle (`+0x3A`).
    pub acceleration_max: ShortVec3,
    /// The lower bound of the angular velocity of a new particle (`+0x40`).
    pub angular_velocity_min: ShortVec3,
    /// The upper bound of the angular velocity of a new particle (`+0x46`).
    pub angular_velocity_max: ShortVec3,
    /// The rotation of a new particle, unless it is random (`+0x4C`).
    pub initial_rotation: ShortVec3,
    /// How the frames of a sprite particle advance: [`ANIMATION_NONE`],
    /// [`ANIMATION_LOOP`] or [`ANIMATION_HOLD_LAST`] (`+0x52`).
    pub animation_mode: u8,
    /// A flag handed to the renderer as its mode (`+0x53`).
    pub render_mode: u8,
    /// The shortest time between two spawns (`+0x54`).
    pub interval_min: f32,
    /// The longest time between two spawns (`+0x58`).
    pub interval_max: f32,
    /// The period of the pulse of the sprite scale; 0 for no pulse (`+0x5C`).
    pub pulse_period: f32,
    /// The phase of the pulse of each axis (`+0x60`).
    pub pulse_phase: Vec3,
    /// The amplitude of the pulse of each axis (`+0x6C`).
    pub pulse_amplitude: Vec3,
    /// The lowest frame rate of a new particle, in frames per second
    /// (`+0x78`).
    pub frame_rate_min: f32,
    /// The highest frame rate of a new particle (`+0x7C`).
    pub frame_rate_max: f32,
    /// The colour and alpha the particles are drawn with (`+0x80`).
    pub color: Rgba8,
    /// The lowest first frame of a new particle (`+0x84`).
    pub initial_frame_min: i16,
    /// The highest first frame of a new particle (`+0x86`).
    pub initial_frame_max: i16,
    /// The source of the water height the particles are snapped to, 0 for
    /// none (`+0x88`).
    pub water_source: i32,
    /// The offset from the water height (`+0x98`).
    pub water_offset: i16,
    /// The smallest start size, 8.8 fixed point (`+0x9A`).
    pub start_size_min: i16,
    /// The largest start size (`+0x9C`).
    pub start_size_max: i16,
    /// The smallest end size (`+0x9E`).
    pub end_size_min: i16,
    /// The largest end size (`+0xA0`).
    pub end_size_max: i16,
    /// The smallest lifetime, 8.8 fixed point (`+0xA2`).
    pub lifetime_min: i16,
    /// The largest lifetime (`+0xA4`).
    pub lifetime_max: i16,
    /// The bounces of a new particle (`+0xA8`, read as `u16`, stored as
    /// `i16`).
    pub bounce_count: u16,
    /// The sound of a bounce, 0 for none (`+0xAA`).
    pub bounce_sound: i16,
    /// The lowest height a particle falls to; [`NO_FLOOR`] for none
    /// (`+0xAC`).
    pub min_y: i16,
    /// The highest height a particle rises to; [`NO_CEILING`] for none
    /// (`+0xAE`).
    pub max_y: i16,
    /// The factor by which a bounce attenuates the velocity (`+0xB0`).
    pub restitution: f32,
    /// The lowest pitch of the bounce sound (`+0xB4`).
    pub bounce_pitch_min: f32,
    /// The highest pitch of the bounce sound (`+0xB8`).
    pub bounce_pitch_max: f32,
    /// The volume of the bounce sound (`+0xBC`).
    pub bounce_volume: i32,
    /// The function called when the last bounce of a particle is over
    /// (`+0xC0`).
    pub last_bounce_callback: Option<BounceCallback>,
    /// The first velocity parameters (`+0xC4`): per mode the lower velocity
    /// (box), the angles and the first of the speed range (cone) or the speed
    /// range and the first of the point (radial).
    pub velocity_a: ShortVec3,
    /// The second velocity parameters (`+0xCA`).
    pub velocity_b: ShortVec3,
    /// The factor by which an update damps velocity and rotation (`+0xD0`).
    pub damping: f32,
}

/// An emitter: the settings and the room for particles.
#[derive(Debug, Clone)]
pub struct Emitter {
    /// The settings.
    pub settings: EmitterSettings,
    /// The room: the particles `0..live_end` are live.
    pub particles: Vec<Particle>,
    /// The number of live particles (the end of the live range, `+0x90`).
    pub live_end: usize,
    /// The end of the room that spawning may use (`+0x94`), in particles.
    /// It starts at the capacity and shrinks when a particle of a finite
    /// batch dies.
    pub spawn_limit: usize,
}

impl EmitterSettings {
    /// Sets the asset and, if it differs from the one set, the asset type
    /// and the frame count of the sprite (`asset_type` and `frame_count`
    /// come from the catalogue).
    #[doc(alias = "func_800BA3FC")]
    pub fn set_asset(&mut self, asset_id: u16, catalogue: &mut impl AssetCatalogue) {
        if self.asset_id != asset_id {
            self.asset_id = asset_id;
            self.asset_type = catalogue.asset_type(asset_id);
            self.frame_count = catalogue.frame_count(asset_id);
        }
    }

    /// Sets the range of the acceleration of a new particle.
    #[doc(alias = "func_800BA450")]
    pub fn set_acceleration_range(&mut self, min: [i16; 3], max: [i16; 3]) {
        vec3::set_short(&mut self.acceleration_min, min[0], min[1], min[2]);
        vec3::set_short(&mut self.acceleration_max, max[0], max[1], max[2]);
    }

    /// Sets the alpha the particles are drawn with.
    #[doc(alias = "func_800BA4B0")]
    pub fn set_alpha(&mut self, alpha: u32) {
        self.color.a = alpha as u8;
    }

    /// Sets the sound of a bounce and its volume.
    #[doc(alias = "func_800BA4B8")]
    pub fn set_bounce_sound(&mut self, sound: u32, volume: i32) {
        self.bounce_sound = sound as i16;
        self.bounce_volume = volume;
    }

    /// Sets the factor by which a bounce attenuates the velocity.
    #[doc(alias = "func_800BA4C4")]
    pub fn set_restitution(&mut self, restitution: f32) {
        self.restitution = restitution;
    }

    /// Sets the lowest height a particle falls to. While a reflection plane
    /// is active (`plane` is its height) the floor is at least the plane,
    /// and an emitter without bounces gets two.
    #[doc(alias = "func_800BA4D0")]
    pub fn set_min_y(&mut self, mut min_y: i16, plane: Option<i16>) {
        if let Some(plane_y) = plane {
            if min_y < plane_y {
                min_y = plane_y;
            }
            if self.bounce_count == 0 {
                self.set_bounce_count(2);
            }
        }
        self.min_y = min_y;
    }

    /// Sets the function called when the last bounce is over.
    #[doc(alias = "func_800BA544")]
    pub fn set_last_bounce_callback(&mut self, callback: Option<BounceCallback>) {
        self.last_bounce_callback = callback;
    }

    /// Sets the bounces of a new particle.
    #[doc(alias = "func_800BA54C")]
    pub fn set_bounce_count(&mut self, count: u32) {
        self.bounce_count = count as u16;
    }

    /// Sets the range of the pitch of the bounce sound.
    #[doc(alias = "func_800BA554")]
    pub fn set_bounce_pitch_range(&mut self, min: f32, max: f32) {
        self.bounce_pitch_min = min;
        self.bounce_pitch_max = max;
    }

    /// Sets the highest height a particle rises to.
    #[doc(alias = "func_800BA568")]
    pub fn set_max_y(&mut self, max_y: i16) {
        self.max_y = max_y;
    }

    /// Copies a vector into the spare vector. The original passes the
    /// destination to a copy and leaves the source out (the register still
    /// holds the caller's second argument), which the port takes
    /// explicitly.
    ///
    /// No caller in the game (decomp `dd255b2`).
    #[doc(alias = "func_800BA574")]
    pub fn copy_spare_vector(&mut self, source: &ShortVec3) {
        vec3::copy_short(&mut self.spare_vector, source);
    }

    /// Sets the fractions of the life at which the fade-in ends and the
    /// fade-out starts.
    #[doc(alias = "func_800BA594")]
    pub fn set_fade(&mut self, fade_in_end: f32, fade_out_start: f32) {
        self.fade_in_end = fade_in_end;
        self.fade_out_start = fade_out_start;
    }

    /// Sets the flags (the original takes an `unsigned int` and stores the
    /// low half).
    #[doc(alias = "func_800BA5A8")]
    pub fn set_flags(&mut self, flags: u32) {
        self.flags = flags as u16;
    }

    /// Sets the range of the first frame of a new particle.
    #[doc(alias = "func_800BA5B0")]
    pub fn set_initial_frame_range(&mut self, min: i32, max: i32) {
        self.initial_frame_min = min as i16;
        self.initial_frame_max = max as i16;
    }

    /// Sets the range of the frame rate of a new particle.
    #[doc(alias = "func_800BA5BC")]
    pub fn set_frame_rate_range(&mut self, min: f32, max: f32) {
        self.frame_rate_min = min;
        self.frame_rate_max = max;
    }

    /// Sets the acceleration range to purely vertical bounds.
    #[doc(alias = "func_800BA610")]
    pub fn set_vertical_acceleration_range(&mut self, min_y: i16, max_y: i16) {
        vec3::set_short(&mut self.acceleration_min, 0, min_y, 0);
        vec3::set_short(&mut self.acceleration_max, 0, max_y, 0);
    }

    /// Sets the source of the water height and the offset from it.
    #[doc(alias = "func_800BA660")]
    pub fn set_water_source(&mut self, source: i32, offset: i16) {
        self.water_source = source;
        self.water_offset = offset;
    }

    /// Sets the asset and, if it differs, the asset type only (the frame
    /// count is left as it is).
    #[doc(alias = "func_800BA670")]
    pub fn set_asset_type_from(&mut self, asset_id: u16, catalogue: &mut impl AssetCatalogue) {
        if self.asset_id != asset_id {
            self.asset_id = asset_id;
            self.asset_type = catalogue.asset_type(asset_id);
        }
    }

    /// Makes the spawn shape a box with the given corners.
    #[doc(alias = "func_800BA6B0")]
    pub fn set_box_range(&mut self, min: [i16; 3], max: [i16; 3]) {
        self.spawn_shape = SHAPE_BOX;
        vec3::set_short(&mut self.spawn_min, min[0], min[1], min[2]);
        vec3::set_short(&mut self.spawn_max, max[0], max[1], max[2]);
    }

    /// Makes the spawn shape a sphere with the given range of radii.
    #[doc(alias = "func_800BA714")]
    pub fn set_sphere_radius_range(&mut self, min: i16, max: i16) {
        self.spawn_shape = SHAPE_SPHERE;
        self.spawn_min.x = min;
        self.spawn_min.y = max;
    }

    /// Makes the spawn shape a cylinder (see [`EmitterSettings::spawn_min`]
    /// for what the four values are).
    #[doc(alias = "func_800BA730")]
    pub fn set_cylinder_range(&mut self, values: [i16; 4]) {
        self.spawn_shape = SHAPE_CYLINDER;
        self.spawn_min.x = values[0];
        self.spawn_min.y = values[1];
        self.spawn_min.z = values[2];
        self.spawn_max.x = values[3];
    }

    /// Sets the position of the emitter from a float vector (each component
    /// is converted to `i16`).
    #[doc(alias = "func_800BA75C")]
    pub fn set_origin(&mut self, position: &Vec3) {
        vec3::float_to_short(&mut self.origin, position);
    }

    /// Sets the rotation of a new particle (when it is not random).
    #[doc(alias = "func_800BA77C")]
    pub fn set_initial_rotation(&mut self, x: i16, y: i16, z: i16) {
        vec3::set_short(&mut self.initial_rotation, x, y, z);
    }

    /// Sets the range of the start size from sizes in world units.
    #[doc(alias = "func_800BA7C4")]
    pub fn set_start_size_range(&mut self, min: f32, max: f32) {
        self.start_size_min = fixed_point(min);
        self.start_size_max = fixed_point(max);
    }

    /// Sets the range of the end size from sizes in world units.
    #[doc(alias = "func_800BA7FC")]
    pub fn set_end_size_range(&mut self, min: f32, max: f32) {
        self.end_size_min = fixed_point(min);
        self.end_size_max = fixed_point(max);
    }

    /// Sets the range of the angular velocity of a new particle.
    #[doc(alias = "func_800BA834")]
    pub fn set_angular_velocity_range(&mut self, min: [i16; 3], max: [i16; 3]) {
        vec3::set_short(&mut self.angular_velocity_min, min[0], min[1], min[2]);
        vec3::set_short(&mut self.angular_velocity_max, max[0], max[1], max[2]);
    }

    /// Sets the range of the interval between spawns, and draws the time to
    /// the next spawn if none is set or it is longer than the new maximum.
    #[doc(alias = "func_800BA894")]
    pub fn set_interval_range(&mut self, min: f32, max: f32, rng: &mut Rng) {
        self.interval_min = min;
        self.interval_max = max;
        if 0.0 == self.spawn_timer || max < self.spawn_timer {
            self.spawn_timer = rng.next_float_in(self.interval_min, self.interval_max);
        }
    }

    /// Sets the range of the lifetime from times in seconds.
    #[doc(alias = "func_800BA8F8")]
    pub fn set_lifetime_range(&mut self, min: f32, max: f32) {
        self.lifetime_min = fixed_point(min);
        self.lifetime_max = fixed_point(max);
    }

    /// Makes the velocity a box: per axis between the two vectors.
    #[doc(alias = "func_800BA930")]
    pub fn set_velocity_box(&mut self, min: [i16; 3], max: [i16; 3]) {
        self.velocity_mode = VELOCITY_BOX;
        vec3::set_short(&mut self.velocity_a, min[0], min[1], min[2]);
        vec3::set_short(&mut self.velocity_b, max[0], max[1], max[2]);
    }

    /// Makes the velocity a cone: the original normalises two of the angles
    /// to `0..360` (through `func_800136E4`) and keeps the others as they
    /// are. `params` are the original's six arguments after the emitter.
    #[doc(alias = "func_800BA994")]
    pub fn set_velocity_cone(&mut self, params: [i16; 6]) {
        self.velocity_mode = VELOCITY_CONE;
        let normalise =
            |angle: i16| truncate_to_i16(bt_core::math::trig::normalize_degrees(f32::from(angle)));
        self.velocity_a.x = normalise(params[1]);
        self.velocity_a.y = normalise(params[4]);
        self.velocity_a.z = normalise(params[0]);
        self.velocity_b.x = normalise(params[3]);
        self.velocity_b.y = params[2];
        self.velocity_b.z = params[5];
    }

    /// Makes the velocity point away from a point (or towards it, see
    /// [`flag::VELOCITY_INWARD`]): a range of speeds and the point.
    #[doc(alias = "func_800BAA60")]
    pub fn set_velocity_radial(&mut self, point: &Vec3, speed_min: i16, speed_max: i16) {
        self.velocity_mode = VELOCITY_RADIAL;
        self.velocity_a.x = speed_min;
        self.velocity_a.y = speed_max;
        let mut target = ShortVec3::default();
        vec3::float_to_short(&mut target, point);
        self.velocity_a.z = target.x;
        self.velocity_b.x = target.y;
        self.velocity_b.y = target.z;
    }

    /// Sets the start and the end size range to one size in world units.
    #[doc(alias = "func_800BAA9C")]
    pub fn set_size_range_same(&mut self, size: f32) {
        self.set_start_size_range(size, size);
        self.set_end_size_range(size, size);
    }

    /// Sets the amplitude of the pulse of the sprite scale per axis.
    #[doc(alias = "func_800BAAE4")]
    pub fn set_pulse_amplitude(&mut self, x: f32, y: f32, z: f32) {
        vec3::set(&mut self.pulse_amplitude, x, y, z);
    }

    /// Sets the phase of the pulse per axis.
    #[doc(alias = "func_800BAB1C")]
    pub fn set_pulse_phase(&mut self, x: f32, y: f32, z: f32) {
        vec3::set(&mut self.pulse_phase, x, y, z);
    }

    /// Sets the period of the pulse.
    #[doc(alias = "func_800BAB54")]
    pub fn set_pulse_period(&mut self, period: f32) {
        self.pulse_period = period;
    }

    /// Copies a colour into the red, green and blue of the emitter's colour
    /// (the alpha is left as it is).
    #[doc(alias = "func_800BAB60")]
    pub fn set_color_rgb(&mut self, source: &Rgb8) {
        let mut rgb = Rgb8::new(self.color.r, self.color.g, self.color.b);
        color::copy_rgb8(&mut rgb, source);
        (self.color.r, self.color.g, self.color.b) = (rgb.r, rgb.g, rgb.b);
    }

    /// Copies a colour with its alpha into the emitter's colour.
    #[doc(alias = "func_800BAB80")]
    pub fn set_color(&mut self, source: &Rgba8) {
        color::copy_rgba8(&mut self.color, source);
    }

    /// Makes the emitter emit for `duration` seconds from now on.
    #[doc(alias = "func_800BABA0")]
    pub fn start_for(&mut self, duration: f32) {
        self.duration = duration;
        self.spawn_mode = SPAWN_CONTINUOUS;
    }
}

/// A float stored into an `i16`: converted to a 32-bit integer first
/// ([`truncate_to_i32`], which stops where the console does), then narrowed.
pub(crate) fn truncate_to_i16(value: f32) -> i16 {
    truncate_to_i32(value) as i16
}

/// A size or time in world units as 8.8 fixed point: the float times 256,
/// converted to a 32-bit integer and narrowed to `i16` (`func_800BA7C4` and
/// `func_800BA7FC` both do this, one through a local `s16`, the other
/// through an `s32`).
fn fixed_point(value: f32) -> i16 {
    truncate_to_i16(value * 256.0)
}

/// What the emitters ask of the asset catalogue (`bt_assets`, the sprite
/// and model assets): the type of an asset and the frame count of a sprite.
pub trait AssetCatalogue {
    /// The type of the asset: the original's `func_800D738C`.
    fn asset_type(&mut self, asset_id: u16) -> u8;

    /// The number of frames of the sprite: the original's `func_800AF5A0`
    /// of the asset `func_800D674C` loads.
    fn frame_count(&mut self, asset_id: u16) -> u8;
}

/// Initialises a particle from the settings of its emitter: a position
/// drawn from the spawn shape, a velocity from the velocity mode, and the
/// other values from their ranges. The settings change only by the render
/// modes ([`flag::CLEAR_ANIMATION_MODE_ON_SPAWN`], [`flag::CLEAR_RENDER_MODE_ON_SPAWN`]).
///
/// The random numbers are drawn in the original's order.
#[doc(alias = "func_800B9B50")]
pub fn spawn_particle(settings: &mut EmitterSettings, particle: &mut Particle, rng: &mut Rng) {
    for i in 0..3 {
        particle.acceleration[i] = rng.next_int_in(
            i32::from(short_at(&settings.acceleration_min, i)),
            i32::from(short_at(&settings.acceleration_max, i)),
        ) as i16;
    }
    particle.bounces = settings.bounce_count as u8;
    particle.fade = if settings.fade_in_end == 0.0 {
        1.0
    } else {
        0.0
    };
    particle.frame = truncate_to_i16(
        rng.next_float_in(
            f32::from(settings.initial_frame_min),
            f32::from(settings.initial_frame_max),
        ) * 256.0,
    );
    particle.frame_rate = truncate_to_i16(
        rng.next_float_in(settings.frame_rate_min, settings.frame_rate_max) * 256.0,
    );
    let mut position = ShortVec3::default();
    match settings.spawn_shape {
        SHAPE_BOX => {
            if settings.flags & flag::SPAWN_ABSOLUTE != 0 {
                let (mut low, mut high, mut offset) =
                    (Vec3::default(), Vec3::default(), Vec3::default());
                vec3::short_to_float(&mut low, &settings.spawn_min);
                vec3::short_to_float(&mut high, &settings.spawn_max);
                bt_core::math::geometry::lerp(&mut offset, &low, &high, rng.next_unit());
                vec3::float_to_short(&mut position, &offset);
            } else {
                for i in 0..3 {
                    let drawn = rng.next_int_in(
                        i32::from(short_at(&settings.spawn_min, i)),
                        i32::from(short_at(&settings.spawn_max, i)),
                    );
                    set_short_at(
                        &mut position,
                        i,
                        i32::from(short_at(&settings.origin, i)).wrapping_add(drawn) as i16,
                    );
                }
            }
        }
        SHAPE_SPHERE => {
            let mut sphere = Vec3::default();
            vec3::short_to_float(&mut sphere, &settings.origin);
            let pitch = rng.next_float_in(0.0, 359.0);
            let yaw = rng.next_float_in(0.0, 359.0);
            let radius = rng.next_int_in(
                i32::from(settings.spawn_min.x),
                i32::from(settings.spawn_min.y),
            ) as f32;
            vec3::add_assign_direction(&mut sphere, pitch, yaw, radius);
            vec3::float_to_short(&mut position, &sphere);
        }
        SHAPE_CYLINDER => {
            let mut cylinder = Vec3::default();
            vec3::short_to_float(&mut cylinder, &settings.origin);
            let yaw = rng.next_float_in(0.0, 359.9);
            let radius = rng.next_int_in(
                i32::from(settings.spawn_min.x),
                i32::from(settings.spawn_min.y),
            ) as f32;
            vec3::add_assign_xz_direction(&mut cylinder, yaw, radius);
            vec3::float_to_short(&mut position, &cylinder);
            let height = rng.next_int_in(
                i32::from(settings.spawn_max.x),
                i32::from(settings.spawn_min.z),
            );
            position.y = height.wrapping_add(i32::from(position.y)) as i16;
        }
        _ => {}
    }
    particle.position = [position.x, position.y, position.z];
    particle.size = rng.next_int_in(
        i32::from(settings.start_size_min),
        i32::from(settings.start_size_max),
    ) as i16;
    particle.size_start = particle.size;
    if settings.end_size_min == 0 && settings.end_size_max == 0 {
        particle.size_delta = 0;
    } else {
        particle.size_delta = rng
            .next_int_in(
                i32::from(settings.end_size_min),
                i32::from(settings.end_size_max),
            )
            .wrapping_sub(i32::from(particle.size_start)) as i16;
    }
    if settings.flags & flag::RANDOM_ROTATION != 0 {
        for i in 0..3 {
            particle.rotation[i] = rng.next_float_in(0.0, 360.0);
        }
    } else {
        let mut rotation = Vec3::default();
        vec3::set(
            &mut rotation,
            f32::from(settings.initial_rotation.x),
            f32::from(settings.initial_rotation.y),
            f32::from(settings.initial_rotation.z),
        );
        particle.rotation = [rotation.x, rotation.y, rotation.z];
    }
    for i in 0..3 {
        particle.angular_velocity[i] = rng.next_int_in(
            i32::from(short_at(&settings.angular_velocity_min, i)),
            i32::from(short_at(&settings.angular_velocity_max, i)),
        ) as i16;
    }
    particle.age = 0.0;
    particle.lifetime = rng
        .next_int_in(
            i32::from(settings.lifetime_min),
            i32::from(settings.lifetime_max),
        )
        .wrapping_add(1) as i16;
    match settings.velocity_mode {
        VELOCITY_BOX => {
            for i in 0..3 {
                particle.velocity[i] = rng.next_int_in(
                    i32::from(short_at(&settings.velocity_a, i)),
                    i32::from(short_at(&settings.velocity_b, i)),
                ) as i16;
            }
        }
        VELOCITY_CONE => {
            let (a, b) = (&settings.velocity_a, &settings.velocity_b);
            let first = wrap_angle_degrees((i32::from(a.z)).wrapping_add(rng.next_int_in(
                0,
                wrap_angle_degrees(i32::from(b.x).wrapping_sub(i32::from(a.z))),
            )));
            let second = wrap_angle_degrees((i32::from(a.x)).wrapping_add(rng.next_int_in(
                0,
                wrap_angle_degrees(i32::from(a.y).wrapping_sub(i32::from(a.x))),
            )));
            let mut direction = Vec3::default();
            vec3::rotate_x_then_y(
                &mut direction,
                first as f32,
                second as f32,
                0.0,
                0.0,
                rng.next_int_in(i32::from(b.y), i32::from(b.z)) as f32,
            );
            let mut velocity = ShortVec3::default();
            vec3::float_to_short(&mut velocity, &direction);
            particle.velocity = [velocity.x, velocity.y, velocity.z];
        }
        VELOCITY_RADIAL => {
            let target = ShortVec3 {
                x: settings.velocity_a.z,
                y: settings.velocity_b.x,
                z: settings.velocity_b.y,
            };
            let position = ShortVec3 {
                x: particle.position[0],
                y: particle.position[1],
                z: particle.position[2],
            };
            if !vec3::equal_short(&position, &target) {
                let difference = |a: i16, b: i16| (i32::from(a).wrapping_sub(i32::from(b))) as f32;
                let mut direction = if settings.flags & flag::VELOCITY_INWARD != 0 {
                    Vec3 {
                        x: difference(target.x, position.x),
                        y: difference(target.y, position.y),
                        z: difference(target.z, position.z),
                    }
                } else {
                    Vec3 {
                        x: difference(position.x, target.x),
                        y: difference(position.y, target.y),
                        z: difference(position.z, target.z),
                    }
                };
                let length = rng.next_float_in(
                    f32::from(settings.velocity_a.x),
                    f32::from(settings.velocity_a.y),
                );
                vec3::set_length(&mut direction, length);
                let mut velocity = ShortVec3::default();
                vec3::float_to_short(&mut velocity, &direction);
                particle.velocity = [velocity.x, velocity.y, velocity.z];
            } else {
                particle.velocity = [
                    0,
                    rng.next_int_in(
                        i32::from(settings.velocity_a.x),
                        i32::from(settings.velocity_a.y),
                    ) as i16,
                    0,
                ];
            }
        }
        _ => {}
    }
    particle.active = true;
    if settings.flags & flag::CLEAR_ANIMATION_MODE_ON_SPAWN != 0 {
        settings.animation_mode = ANIMATION_NONE;
    }
    if settings.flags & flag::CLEAR_RENDER_MODE_ON_SPAWN != 0 {
        settings.render_mode = 0;
    }
}

fn short_at(vector: &ShortVec3, index: usize) -> i16 {
    match index {
        0 => vector.x,
        1 => vector.y,
        _ => vector.z,
    }
}

fn set_short_at(vector: &mut ShortVec3, index: usize, value: i16) {
    match index {
        0 => vector.x = value,
        1 => vector.y = value,
        _ => vector.z = value,
    }
}

impl Emitter {
    /// Creates an emitter with room for `capacity` particles: all zero, then
    /// the defaults of the original: stopped, opaque white, the fade-out at
    /// the end of the life, no floor and no ceiling (see
    /// [`EmitterSettings::set_min_y`] for the plane), an interval of 0 to 5
    /// seconds (the time to the first spawn is drawn), lifetimes of 0 to 5
    /// seconds, a restitution of 0.9, a pitch and a start size of one, and
    /// the animation looping and the render mode set.
    ///
    /// # Panics
    ///
    /// For a negative capacity (the original allocates a block too small
    /// for the settings).
    #[doc(alias = "func_800BA2E8")]
    pub fn new(capacity: i32, plane: Option<i16>, rng: &mut Rng) -> Emitter {
        let capacity = usize::try_from(capacity).expect("negative particle capacity");
        let mut emitter = Emitter {
            settings: EmitterSettings::default(),
            particles: vec![Particle::default(); capacity],
            live_end: 0,
            spawn_limit: 0,
        };
        let settings = &mut emitter.settings;
        settings.spawn_mode = SPAWN_STOPPED;
        settings.color = Rgba8::new(0xFF, 0xFF, 0xFF, 0xFF);
        settings.fade_out_start = 1.0;
        settings.set_min_y(NO_FLOOR, plane);
        settings.set_max_y(NO_CEILING);
        settings.set_interval_range(0.0, 5.0, rng);
        settings.set_lifetime_range(0.0, 5.0);
        settings.set_restitution(0.9);
        settings.set_bounce_pitch_range(1.0, 1.0);
        settings.set_start_size_range(1.0, 1.0);
        emitter.spawn_limit = capacity;
        emitter.settings.animation_mode = ANIMATION_LOOP;
        emitter.settings.render_mode = 1;
        emitter
    }

    /// Frees the emitter: the heap block goes back (`heap_free`); the value
    /// is consumed.
    #[doc(alias = "func_800BA2C4")]
    pub fn free(self) {
        drop(self);
    }

    /// The number of live particles; 0 for no emitter or an emitter whose
    /// live end is not set.
    ///
    /// The original tests the pointer to the live end for NULL; an emitter
    /// made by [`Emitter::new`] always has one.
    #[doc(alias = "func_800BA198")]
    pub fn live_particle_count(emitter: Option<&Emitter>) -> i32 {
        match emitter {
            Some(emitter) => emitter.live_end as i32,
            None => 0,
        }
    }

    /// Makes the spawn shape a box between two float vectors (in absolute
    /// coordinates, [`flag::SPAWN_ABSOLUTE`]) and spawns `count` particles.
    #[doc(alias = "func_800BA1D0")]
    pub fn spawn_in_box(&mut self, min: &Vec3, max: &Vec3, count: u32, rng: &mut Rng) {
        self.settings.flags |= flag::SPAWN_ABSOLUTE;
        vec3::float_to_short(&mut self.settings.spawn_min, min);
        vec3::float_to_short(&mut self.settings.spawn_max, max);
        self.settings.spawn_shape = SHAPE_BOX;
        self.spawn(count as i32, rng);
    }

    /// Spawns up to `count` particles, as many as the room allows.
    #[doc(alias = "func_800BA22C")]
    pub fn spawn(&mut self, mut count: i32, rng: &mut Rng) {
        while count > 0 {
            if self.live_end < self.spawn_limit {
                let index = self.live_end;
                self.live_end += 1;
                spawn_particle(&mut self.settings, &mut self.particles[index], rng);
            }
            count -= 1;
        }
    }

    /// Whether the emitter has run out: it has no live particle and is
    /// stopped.
    #[doc(alias = "func_800BA28C")]
    pub fn is_finished(&self) -> bool {
        self.live_end == 0 && self.settings.spawn_mode == SPAWN_STOPPED
    }

    /// Sets the height of the origin and of every live particle.
    #[doc(alias = "func_800BA5D0")]
    pub fn set_origin_height(&mut self, y: i16) {
        self.settings.origin.y = y;
        for particle in &mut self.particles[..self.live_end] {
            particle.position[1] = y;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_emitter_is_stopped_with_the_originals_defaults() {
        let mut rng = Rng::new();
        let emitter = Emitter::new(3, None, &mut rng);
        assert_eq!(emitter.particles.len(), 3);
        assert_eq!((emitter.live_end, emitter.spawn_limit), (0, 3));
        let settings = &emitter.settings;
        assert_eq!(settings.spawn_mode, SPAWN_STOPPED);
        assert_eq!(settings.color, Rgba8::new(255, 255, 255, 255));
        assert_eq!((settings.min_y, settings.max_y), (-0x8000, 0x7FFF));
        assert_eq!(settings.restitution, 0.9);
        assert_eq!((settings.lifetime_min, settings.lifetime_max), (0, 1280));
        assert_eq!(
            (settings.start_size_min, settings.start_size_max),
            (256, 256)
        );
        assert_eq!(settings.animation_mode, ANIMATION_LOOP);
        assert!(emitter.is_finished());
    }

    #[test]
    fn a_reflection_plane_raises_the_floor_and_gives_two_bounces() {
        let mut settings = EmitterSettings::default();
        settings.set_min_y(-100, Some(40));
        assert_eq!((settings.min_y, settings.bounce_count), (40, 2));
        settings.set_min_y(100, Some(40));
        assert_eq!(settings.min_y, 100);
        let mut other = EmitterSettings::default();
        other.set_min_y(-100, None);
        assert_eq!((other.min_y, other.bounce_count), (-100, 0));
    }

    #[test]
    fn spawning_stops_when_the_room_is_full() {
        let mut rng = Rng::new();
        let mut emitter = Emitter::new(2, None, &mut rng);
        emitter.spawn(5, &mut rng);
        assert_eq!(emitter.live_end, 2);
        assert!(emitter.particles.iter().all(|p| p.active));
        assert!(!emitter.is_finished());
    }

    #[test]
    fn the_height_of_the_origin_moves_the_live_particles_only() {
        let mut rng = Rng::new();
        let mut emitter = Emitter::new(3, None, &mut rng);
        emitter.spawn(2, &mut rng);
        emitter.set_origin_height(77);
        assert_eq!(emitter.settings.origin.y, 77);
        assert_eq!(emitter.particles[0].position[1], 77);
        assert_eq!(emitter.particles[1].position[1], 77);
        assert_ne!(emitter.particles[2].position[1], 77);
    }
}
