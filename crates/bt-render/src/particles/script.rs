//! The emitter script interpreter: a list of 16-bit words, each an opcode
//! with its operands, that configures an emitter (and can create one).
//!
//! Ported from `core2/1E93440.c` (decomp `dd255b2`): `func_800BABB8` (the
//! interpreter, 52 opcodes) and its two wrappers `func_800BBCB8` (create an
//! emitter, run a script, spawn) and `func_800BBD18` (run a script on an
//! emitter, then update it).
//!
//! # What the original does
//!
//! A script is a sequence of `s16` words ending with a zero word. A word
//! holds the opcode in its low byte (1 to `0x34`) and a one-byte operand in
//! its high byte (a count, a flag); further operands, if the opcode has
//! them, are the words that follow. The interpreter reads the script from a
//! pointer and advances it. It works on one emitter, the *target*, which
//! starts as the emitter it is given and which three opcodes replace by a new
//! emitter: `0x10` and `0x11` add an emitter to the manager's list (the
//! latter spawns its particles when the script ends), `0x1C` makes one that
//! the caller owns. Many opcodes scale their operands by a factor the
//! caller passes, or by a factor that opcode `0x13` switches on and off.
//!
//! # Shape of the port
//!
//! [`run_script`] takes the script as a slice of words and the target as a
//! [`ScriptTarget`]: an emitter of the manager (by id) or one the caller
//! owns. It returns the final target. Each opcode is a match arm that does
//! what the C does, in the original's order of stores and conversions. The
//! other functions:
//!
//! | Original | Rust |
//! |---|---|
//! | `func_800BABB8` | [`run_script`] |
//! | `func_800BBCB8` | [`create_from_script`] |
//! | `func_800BBD18` | [`run_script_then_update`] |
//!
//! # Equivalence decisions
//!
//! - **Reading past the script.** The original reads the words after the
//!   last one if a script is not terminated; the port panics (an index out
//!   of the slice, R-2.3). Every script of the game ends with a zero word.
//! - **Operands.** A float operand is `(f32) word * 0.00390625f` (8.8 fixed
//!   point); a value stored into an `s16` is converted to a 32-bit integer
//!   first (`truncate_to_i32`) and narrowed. The scaling factor of a
//!   vector operand is the caller's `scale`, or the factor of opcode `0x13`,
//!   as each opcode does.
//! - **Opcodes that take a position or a point.** `0x06` reads the height of
//!   the position the caller passed; `0x2D` reads the point. Both pointers
//!   may be NULL in the original, which stops at address 0 when an opcode
//!   uses it: the port takes an `Option` and panics likewise.
//! - **The asset opcode (`0x1D`)** compares the operand, sign-extended, with
//!   the asset id; an id of `0x8000` or more is never equal, so it is set
//!   again. It asks the catalogue for the asset type and, for a sprite, the
//!   frame count; a script that sets two different assets asks for two
//!   different ones.
//! - **No caller in the game** for `func_800BBD18` outside
//!   `overlays/ch/inflatableboss.c`.
//! - **Missing arguments.** None: the callers pass every argument.

use bt_core::math::color::{self, Rgb8};
use bt_core::math::rng::Rng;
use bt_core::math::vec3::{self, ShortVec3, Vec3};

use super::emitter::{
    ASSET_TYPE_SPRITE, AssetCatalogue, Emitter, SHAPE_BOX, SHAPE_CYLINDER, SHAPE_SPHERE,
    SPAWN_BATCH, VELOCITY_BOX, VELOCITY_CONE, VELOCITY_RADIAL, truncate_to_i16,
};
use super::manager::{EmitterId, EmitterManager, ParticleEnvironment, update_emitter};

/// 1/256: converts 8.8 fixed point to a float.
const FIXED_POINT_UNIT: f32 = 0.003_906_25;

/// The sprite flag the opcode `0x17` sets by chance.
const SPRITE_FLAG_A: u16 = 0x800;

/// The emitter a script works on.
#[derive(Debug, Clone)]
pub enum ScriptTarget {
    /// An emitter of the manager's list.
    Managed(EmitterId),
    /// An emitter the caller owns (opcode `0x1C` makes one).
    Standalone(Box<Emitter>),
}

impl ScriptTarget {
    fn emitter<'a>(&'a mut self, manager: &'a mut EmitterManager) -> &'a mut Emitter {
        match self {
            ScriptTarget::Managed(id) => manager
                .get_mut(*id)
                .expect("the script's emitter is not in the list"),
            ScriptTarget::Standalone(emitter) => emitter,
        }
    }
}

/// A cursor over the words of a script.
struct Words<'a> {
    words: &'a [i16],
    at: usize,
}

impl Words<'_> {
    /// The word `n` places ahead of the cursor.
    fn get(&self, n: usize) -> i16 {
        self.words[self.at + n]
    }

    /// The word at the cursor as an 8.8 fixed point float.
    fn fixed(&self, n: usize) -> f32 {
        f32::from(self.get(n)) * FIXED_POINT_UNIT
    }

    fn advance(&mut self, n: usize) {
        self.at += n;
    }
}

/// `(s16)(s32)(word * factor)`: an operand scaled and stored into an `i16`.
fn scaled(word: i16, factor: f32) -> i16 {
    truncate_to_i16(f32::from(word) * factor)
}

/// The high byte of an opcode word: the opcode's own operand.
fn operand(word: i16) -> i32 {
    (i32::from(word) & 0xFF00) >> 8
}

/// Sets the red, green and blue of an emitter's colour (the alpha stays).
fn set_color_channels(emitter: &mut Emitter, red: i32, green: i32, blue: i32) {
    let color = &mut emitter.settings.color;
    let mut rgb = Rgb8::new(color.r, color.g, color.b);
    color::set_rgb8(&mut rgb, red, green, blue);
    (color.r, color.g, color.b) = (rgb.r, rgb.g, rgb.b);
}

/// Runs a script on an emitter and returns the emitter the script ends on.
///
/// `position` is where the emitter is (the original's `param_1`: the origin of
/// the target, and of an emitter the script creates), `point` the point of
/// the radial velocity (`param_2`), `scale` the factor of the vector
/// opcodes. With no script the target is returned unchanged.
///
/// # Panics
///
/// For a script without its terminating word, or when an opcode needs the
/// position or the point and there is none.
#[doc(alias = "func_800BABB8")]
#[allow(clippy::too_many_arguments)]
pub fn run_script(
    manager: &mut EmitterManager,
    mut target: ScriptTarget,
    position: Option<&Vec3>,
    point: Option<&Vec3>,
    scale: f32,
    script: Option<&[i16]>,
    catalogue: &mut impl AssetCatalogue,
    rng: &mut Rng,
) -> ScriptTarget {
    let mut factor = 1.0f32;
    let mut spawn_at_end = 0i32;
    if let Some(position) = position {
        vec3::float_to_short(&mut target.emitter(manager).settings.origin, position);
    }
    let Some(script) = script else {
        return target;
    };
    let mut words = Words {
        words: script,
        at: 0,
    };
    let mut word = words.get(0);
    words.advance(1);
    while word != 0 {
        match word & 0xFF {
            0x01 => {
                let settings = &mut target.emitter(manager).settings;
                for j in 0..3 {
                    let low = scaled(words.get(j), factor);
                    let high = scaled(words.get(3 + j), factor);
                    match j {
                        0 => {
                            (settings.acceleration_min.x, settings.acceleration_max.x) = (low, high)
                        }
                        1 => {
                            (settings.acceleration_min.y, settings.acceleration_max.y) = (low, high)
                        }
                        _ => {
                            (settings.acceleration_min.z, settings.acceleration_max.z) = (low, high)
                        }
                    }
                }
                words.advance(6);
            }
            0x02 => target.emitter(manager).settings.color.a = operand(word) as u8,
            0x03 => {
                let settings = &mut target.emitter(manager).settings;
                settings.bounce_sound = words.get(0);
                settings.bounce_volume = i32::from(words.get(1));
                words.advance(2);
            }
            0x04 => {
                target.emitter(manager).settings.restitution = words.fixed(0);
                words.advance(1);
            }
            0x05 => {
                target.emitter(manager).settings.min_y = words.get(0);
                words.advance(1);
            }
            0x06 => {
                let height = position.expect("opcode 0x06 needs the position").y;
                target.emitter(manager).settings.min_y =
                    truncate_to_i16(height + f32::from(words.get(0)));
                words.advance(1);
            }
            0x07 => {
                target.emitter(manager).settings.bounce_count = words.get(0) as u16;
                words.advance(1);
            }
            0x08 => {
                let settings = &mut target.emitter(manager).settings;
                settings.bounce_pitch_min = words.fixed(0);
                settings.bounce_pitch_max = words.fixed(1);
                words.advance(2);
            }
            0x09 => {
                target.emitter(manager).settings.max_y = words.get(0);
                words.advance(1);
            }
            0x0A => {
                let settings = &mut target.emitter(manager).settings;
                for j in 0..3 {
                    let low = scaled(words.get(j), scale);
                    let high = scaled(words.get(3 + j), scale);
                    match j {
                        0 => (settings.spawn_min.x, settings.spawn_max.x) = (low, high),
                        1 => (settings.spawn_min.y, settings.spawn_max.y) = (low, high),
                        _ => (settings.spawn_min.z, settings.spawn_max.z) = (low, high),
                    }
                }
                settings.spawn_shape = SHAPE_BOX;
                words.advance(6);
            }
            0x0B => {
                let settings = &mut target.emitter(manager).settings;
                settings.spawn_shape = SHAPE_CYLINDER;
                settings.spawn_min.x = scaled(words.get(0), scale);
                settings.spawn_min.y = scaled(words.get(1), scale);
                settings.spawn_min.z = scaled(words.get(2), scale);
                settings.spawn_max.x = scaled(words.get(3), scale);
                words.advance(4);
            }
            0x0C => {
                let settings = &mut target.emitter(manager).settings;
                let extent = f32::from(words.get(0));
                settings.spawn_shape = SHAPE_BOX;
                words.advance(1);
                let extent = extent * scale;
                let low = truncate_to_i16(-extent);
                vec3::set_short(&mut settings.spawn_min, low, low, low);
                let high = truncate_to_i16(extent);
                vec3::set_short(&mut settings.spawn_max, high, high, high);
            }
            0x0D => {
                let settings = &mut target.emitter(manager).settings;
                let extent = words.get(0);
                words.advance(1);
                settings.spawn_shape = SHAPE_BOX;
                let extent = truncate_to_i16(f32::from(extent) * scale);
                let negative = (-i32::from(extent)) as i16;
                vec3::set_short(&mut settings.spawn_min, negative, 0, negative);
                vec3::set_short(&mut settings.spawn_max, extent, extent, extent);
            }
            0x0E => {
                let settings = &mut target.emitter(manager).settings;
                settings.spawn_shape = SHAPE_SPHERE;
                settings.spawn_min.x = scaled(words.get(0), scale);
                settings.spawn_min.y = scaled(words.get(1), scale);
                words.advance(2);
            }
            0x0F => {
                let settings = &mut target.emitter(manager).settings;
                settings.spawn_mode = SPAWN_BATCH;
                settings.spawn_timer =
                    rng.next_float_in(settings.interval_min, settings.interval_max);
            }
            0x10 => {
                let id = manager.add(operand(word), rng);
                target = ScriptTarget::Managed(id);
                if let Some(position) = position {
                    vec3::float_to_short(&mut target.emitter(manager).settings.origin, position);
                }
            }
            0x11 => {
                let count = operand(word);
                spawn_at_end = count;
                let id = manager.add(count, rng);
                target = ScriptTarget::Managed(id);
                if let Some(position) = position {
                    vec3::float_to_short(&mut target.emitter(manager).settings.origin, position);
                }
            }
            0x12 => {
                let settings = &mut target.emitter(manager).settings;
                vec3::set_short(
                    &mut settings.spare_vector,
                    words.get(0),
                    words.get(1),
                    words.get(2),
                );
                words.advance(6);
            }
            0x13 => {
                factor = if operand(word) != 0 { scale } else { 1.0 };
            }
            0x14 => {
                let settings = &mut target.emitter(manager).settings;
                settings.flags = 0x586;
                settings.restitution = 0.4;
                settings.fade_in_end = 0.0;
                settings.bounce_count = 4;
                settings.lifetime_min = 0x300;
                settings.lifetime_max = 0x400;
                settings.fade_out_start = 0.8;
                vec3::set_short(&mut settings.angular_velocity_min, 0xC8, 0, 0xC8);
                vec3::set_short(&mut settings.angular_velocity_max, 0x190, 0, 0x190);
                vec3::set_short(&mut settings.acceleration_min, 0, -0x3E8, 0);
                vec3::set_short(&mut settings.acceleration_max, 0, -0x320, 0);
            }
            0x15 => {
                let settings = &mut target.emitter(manager).settings;
                settings.fade_in_end = words.fixed(0);
                settings.fade_out_start = words.fixed(1);
                words.advance(2);
            }
            0x16 => {
                target.emitter(manager).settings.flags = words.get(0) as u16;
                words.advance(1);
            }
            0x17 => {
                let chance = words.fixed(0);
                words.advance(1);
                if rng.chance(chance) {
                    target.emitter(manager).settings.flags |= SPRITE_FLAG_A;
                }
            }
            0x18 => {
                let settings = &mut target.emitter(manager).settings;
                let (rate_min, rate_max) = (words.fixed(2), words.fixed(3));
                settings.initial_frame_max = words.get(1);
                settings.initial_frame_min = words.get(0);
                settings.frame_rate_min = rate_min;
                settings.frame_rate_max = rate_max;
                words.advance(4);
            }
            0x19 => {
                let settings = &mut target.emitter(manager).settings;
                settings.initial_frame_max = words.get(1);
                settings.initial_frame_min = words.get(0);
                words.advance(2);
            }
            0x1A => {
                target.emitter(manager).spawn(operand(word), rng);
            }
            0x1B => {
                let settings = &mut target.emitter(manager).settings;
                vec3::set_short(
                    &mut settings.acceleration_min,
                    0,
                    scaled(words.get(0), factor),
                    0,
                );
                vec3::set_short(
                    &mut settings.acceleration_max,
                    0,
                    scaled(words.get(1), factor),
                    0,
                );
                words.advance(2);
            }
            0x1C => {
                let plane = manager.reflection_plane();
                let mut emitter = Emitter::new(operand(word), plane, rng);
                if let Some(position) = position {
                    vec3::float_to_short(&mut emitter.settings.origin, position);
                }
                target = ScriptTarget::Standalone(Box::new(emitter));
            }
            0x1D => {
                let asset = words.get(0);
                words.advance(1);
                let settings = &mut target.emitter(manager).settings;
                if i32::from(asset) != i32::from(settings.asset_id) {
                    settings.asset_id = asset as u16;
                    settings.asset_type = catalogue.asset_type(asset as u16);
                    if settings.asset_type == ASSET_TYPE_SPRITE {
                        settings.frame_count = catalogue.frame_count(settings.asset_id);
                    }
                }
            }
            0x1E => {
                let settings = &mut target.emitter(manager).settings;
                let drawn = rng.next_float_in(f32::from(words.get(0)), f32::from(words.get(1)));
                let offset = truncate_to_i16(scale * drawn);
                settings.origin.y = settings.origin.y.wrapping_add(offset);
                words.advance(2);
            }
            0x1F => {
                let (first, second) = (words.get(0), words.get(1));
                words.advance(2);
                set_color_channels(
                    target.emitter(manager),
                    operand(first),
                    i32::from(first) & 0xFF,
                    operand(second),
                );
            }
            0x20 => {
                let (first, second) = (words.get(0), words.get(1));
                words.advance(2);
                let color = &mut target.emitter(manager).settings.color;
                color::set_rgba8(
                    color,
                    operand(first),
                    i32::from(first) & 0xFF,
                    operand(second),
                    i32::from(second) & 0xFF,
                );
            }
            0x21 => {
                let settings = &mut target.emitter(manager).settings;
                vec3::set_short(
                    &mut settings.initial_rotation,
                    words.get(0),
                    words.get(1),
                    words.get(2),
                );
                words.advance(3);
            }
            0x22 => {
                let settings = &mut target.emitter(manager).settings;
                let sizes = [
                    words.fixed(0),
                    words.fixed(1),
                    words.fixed(2),
                    words.fixed(3),
                ];
                words.advance(4);
                let fixed = |size: f32| truncate_to_i16((size * scale) * 256.0);
                settings.start_size_min = fixed(sizes[0]);
                settings.start_size_max = fixed(sizes[1]);
                settings.end_size_min = fixed(sizes[2]);
                settings.end_size_max = fixed(sizes[3]);
            }
            0x23 => {
                let settings = &mut target.emitter(manager).settings;
                let size = (words.fixed(0) * scale) * 256.0;
                words.advance(1);
                let size = truncate_to_i16(size);
                settings.start_size_min = size;
                settings.start_size_max = size;
                settings.end_size_min = size;
                settings.end_size_max = size;
            }
            0x24 => {
                let settings = &mut target.emitter(manager).settings;
                let sizes = [words.fixed(0), words.fixed(1)];
                words.advance(2);
                settings.start_size_min = truncate_to_i16((sizes[0] * scale) * 256.0);
                settings.start_size_max = truncate_to_i16((sizes[1] * scale) * 256.0);
            }
            0x25 => {
                let settings = &mut target.emitter(manager).settings;
                let sizes = [words.fixed(0), words.fixed(1)];
                words.advance(2);
                settings.end_size_min = truncate_to_i16((sizes[0] * scale) * 256.0);
                settings.end_size_max = truncate_to_i16((sizes[1] * scale) * 256.0);
            }
            0x26 => {
                let settings = &mut target.emitter(manager).settings;
                vec3::set_short(
                    &mut settings.angular_velocity_min,
                    words.get(0),
                    words.get(1),
                    words.get(2),
                );
                vec3::set_short(
                    &mut settings.angular_velocity_max,
                    words.get(3),
                    words.get(4),
                    words.get(5),
                );
                words.advance(6);
            }
            0x27 => {
                let settings = &mut target.emitter(manager).settings;
                vec3::set_short(
                    &mut settings.angular_velocity_min,
                    words.get(0),
                    0,
                    words.get(1),
                );
                vec3::set_short(
                    &mut settings.angular_velocity_max,
                    words.get(2),
                    0,
                    words.get(3),
                );
                words.advance(4);
            }
            0x28 => {
                let duration = words.fixed(0);
                words.advance(1);
                target.emitter(manager).settings.start_for(duration);
            }
            0x29 => target.emitter(manager).settings.free_when_finished = false,
            0x2A => {
                let settings = &mut target.emitter(manager).settings;
                let (interval_min, interval_max) = (words.fixed(0), words.fixed(1));
                let (lifetime_min, lifetime_max) = (words.fixed(2), words.fixed(3));
                words.advance(4);
                settings.interval_min = interval_min;
                settings.interval_max = interval_max;
                if settings.spawn_timer == 0.0 || interval_max < settings.spawn_timer {
                    settings.spawn_timer = rng.next_float_in(interval_min, interval_max);
                }
                settings.lifetime_min = truncate_to_i16(lifetime_min * 256.0);
                settings.lifetime_max = truncate_to_i16(lifetime_max * 256.0);
            }
            0x2B => {
                let settings = &mut target.emitter(manager).settings;
                let (lifetime_min, lifetime_max) = (words.fixed(0), words.fixed(1));
                words.advance(2);
                settings.lifetime_min = truncate_to_i16(lifetime_min * 256.0);
                settings.lifetime_max = truncate_to_i16(lifetime_max * 256.0);
            }
            0x2C => {
                let settings = &mut target.emitter(manager).settings;
                settings.velocity_mode = VELOCITY_BOX;
                settings.velocity_a.x = scaled(words.get(0), factor);
                settings.velocity_a.y = scaled(words.get(1), factor);
                settings.velocity_a.z = scaled(words.get(2), factor);
                settings.velocity_b.x = scaled(words.get(3), factor);
                settings.velocity_b.y = scaled(words.get(4), factor);
                settings.velocity_b.z = scaled(words.get(5), factor);
                words.advance(6);
            }
            0x2D => {
                let settings = &mut target.emitter(manager).settings;
                settings.velocity_mode = VELOCITY_RADIAL;
                settings.velocity_a.x = scaled(words.get(0), factor);
                settings.velocity_a.y = scaled(words.get(1), factor);
                words.advance(2);
                let point = point.expect("opcode 0x2D needs the point");
                let mut converted = ShortVec3::default();
                vec3::float_to_short(&mut converted, point);
                settings.velocity_a.z = converted.x;
                settings.velocity_b.x = converted.y;
                settings.velocity_b.y = converted.z;
            }
            0x2E => {
                let settings = &mut target.emitter(manager).settings;
                settings.velocity_mode = VELOCITY_CONE;
                settings.velocity_a.z = words.get(0);
                settings.velocity_a.x = words.get(1);
                settings.velocity_b.y = scaled(words.get(2), factor);
                settings.velocity_b.x = words.get(3);
                settings.velocity_a.y = words.get(4);
                settings.velocity_b.z = scaled(words.get(5), factor);
                words.advance(6);
            }
            0x2F => {
                let settings = &mut target.emitter(manager).settings;
                let values: Vec<f32> = (0..7).map(|n| words.fixed(n)).collect();
                words.advance(7);
                vec3::set(
                    &mut settings.pulse_amplitude,
                    values[0] * scale,
                    values[1] * scale,
                    values[2] * scale,
                );
                vec3::set(
                    &mut settings.pulse_phase,
                    values[3] * scale,
                    values[4] * scale,
                    values[5] * scale,
                );
                settings.pulse_period = values[6];
            }
            0x30 => {
                target.emitter(manager).settings.damping = words.fixed(0);
                words.advance(1);
            }
            0x31 => {
                let settings = &mut target.emitter(manager).settings;
                let drawn = rng.next_int_in(i32::from(words.get(0)), i32::from(words.get(1)));
                words.advance(2);
                let offset = truncate_to_i16(scale * drawn as f32);
                settings.velocity_b.x = settings.velocity_b.x.wrapping_add(offset);
            }
            0x32 => {
                target.emitter(manager).settings.animation_mode = (words.get(0) & 0xFF) as u8;
                words.advance(1);
            }
            0x33 => {
                target.emitter(manager).settings.render_mode = (words.get(0) & 0xFF) as u8;
                words.advance(1);
            }
            0x34 => {
                let settings = &mut target.emitter(manager).settings;
                settings.color = bt_core::math::color::Rgba8::new(255, 255, 255, 255);
                settings.set_velocity_box([0; 3], [0; 3]);
                settings.set_acceleration_range([0; 3], [0; 3]);
                settings.set_angular_velocity_range([0; 3], [0; 3]);
            }
            _ => {}
        }
        word = words.get(0);
        words.advance(1);
    }
    if spawn_at_end != 0 {
        target.emitter(manager).spawn(spawn_at_end, rng);
    }
    target
}

/// Creates an emitter with room for `count` particles in the manager's list,
/// runs a script on it, and spawns `count` particles on the emitter it
/// created (not on the one the script ends on, if the script made another).
/// Returns the id of the emitter it created.
#[doc(alias = "func_800BBCB8")]
#[allow(clippy::too_many_arguments)]
pub fn create_from_script(
    manager: &mut EmitterManager,
    position: &Vec3,
    point: Option<&Vec3>,
    scale: f32,
    count: i32,
    script: Option<&[i16]>,
    catalogue: &mut impl AssetCatalogue,
    rng: &mut Rng,
) -> EmitterId {
    let id = manager.add(count, rng);
    run_script(
        manager,
        ScriptTarget::Managed(id),
        Some(position),
        point,
        scale,
        script,
        catalogue,
        rng,
    );
    manager
        .get_mut(id)
        .expect("the emitter is in the list")
        .spawn(count, rng);
    id
}

/// Runs a script on an emitter and updates it once. Does nothing without an
/// emitter.
#[doc(alias = "func_800BBD18")]
#[allow(clippy::too_many_arguments)]
pub fn run_script_then_update(
    manager: &mut EmitterManager,
    emitter: Option<EmitterId>,
    position: Option<&Vec3>,
    point: Option<&Vec3>,
    scale: f32,
    script: Option<&[i16]>,
    catalogue: &mut impl AssetCatalogue,
    environment: &mut impl ParticleEnvironment,
    delta: f32,
    rng: &mut Rng,
) {
    let Some(id) = emitter else {
        return;
    };
    run_script(
        manager,
        ScriptTarget::Managed(id),
        position,
        point,
        scale,
        script,
        catalogue,
        rng,
    );
    let update_enabled = manager.update_enabled;
    let mut cooldown = manager.bounce_sound_cooldown;
    let emitter = manager.get_mut(id).expect("the emitter is in the list");
    update_emitter(
        emitter,
        environment,
        update_enabled,
        delta,
        &mut cooldown,
        rng,
    );
    manager.bounce_sound_cooldown = cooldown;
}
