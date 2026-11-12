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
//! owns. It returns the final target. The opcodes have names (the private
//! module `opcode`); one decode step, the `Instructions` iterator, owns all
//! advancing through the script: it splits off each instruction word with
//! the operand words its opcode takes (`operand_words`). `run_script`
//! handles the four opcodes that change the interpreter's own state (the
//! target, the factor) and hands every other instruction to `configure`,
//! which sets the target's settings. `configure` calls the setters of
//! [`EmitterSettings`](super::emitter::EmitterSettings) wherever their stores and conversions are the
//! original's, in the same order; the opcodes that store between their
//! conversions keep that order inline (see below). The other functions:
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
//! - **One conversion, one store.** Where the original converts and stores
//!   one value after the other (the ranges of `0x01` and `0x0A`, the spawn
//!   shapes `0x0B` and `0x0E`, `0x1B`, the velocities `0x2C` and `0x2D`), the
//!   port does too, and does not call a setter that converts all its
//!   arguments before it stores: a conversion that stops the console (out
//!   of range) leaves the stores before it, which the verification compares.
//! - **Opcode `0x12`** reads three words and skips six: its operand words
//!   are six, of which it uses the first three.
//! - **Opcodes that take a position or a point.** `0x06` reads the height of
//!   the position the caller passed; `0x2D` reads the point. Both pointers
//!   may be NULL in the original, which stops at address 0 when an opcode
//!   uses it: the port takes an `Option` and panics likewise.
//! - **The asset opcode (`0x1D`)** compares the operand, sign-extended, with
//!   the asset id; an id of `0x8000` or more is never equal, so it is set
//!   again. It asks the catalogue for the asset type and, for a sprite, the
//!   frame count; a script that sets two different assets asks for two
//!   different ones. ([`set_asset_type_from`] compares the ids unsigned, so
//!   the opcode does not call it.)
//! - **Opcode `0x29`** is the original's `func_800B5534`
//!   ([`EmitterManager::keep_when_finished`]) on the target, which may be an
//!   emitter the caller owns: the port clears the flag on the target itself.
//! - **No caller in the game** for `func_800BBD18` outside
//!   `overlays/ch/inflatableboss.c`.
//! - **Missing arguments.** None: the callers pass every argument.
//!
//! [`set_asset_type_from`]: super::emitter::EmitterSettings::set_asset_type_from

use std::array;

use bt_core::math::color::{Rgb8, Rgba8};
use bt_core::math::rng::Rng;
use bt_core::math::vec3::{self, ShortVec3, Vec3};

use super::emitter::{
    ASSET_TYPE_SPRITE, AnimationMode, AssetCatalogue, Emitter, SpawnMode, SpawnShape, VelocityMode,
    flag, truncate_to_i16,
};
use super::manager::{EmitterId, EmitterManager, ParticleEnvironment};

/// 1/256: converts 8.8 fixed point to a float.
const FIXED_POINT_UNIT: f32 = 0.003_906_25;

/// The message of a script that runs past its end.
const UNTERMINATED: &str = "the script ends with a zero word";

/// The opcodes: the low byte of an instruction word. "Scaled" operands are
/// multiplied by the factor of [`SCALED_OPERANDS`], "sized" ones by the
/// caller's scale; "fixed" ones are 8.8 fixed point.
mod opcode {
    /// Six scaled words: the acceleration range, minimum x, y, z then
    /// maximum x, y, z.
    pub const ACCELERATION_RANGE: u8 = 0x01;
    /// The immediate byte: the alpha of the colour.
    pub const ALPHA: u8 = 0x02;
    /// Two words: the bounce sound and its volume.
    pub const BOUNCE_SOUND: u8 = 0x03;
    /// One fixed word: the restitution.
    pub const RESTITUTION: u8 = 0x04;
    /// One word: the lowest height of a particle.
    pub const MIN_Y: u8 = 0x05;
    /// One word: the lowest height, relative to the position's height.
    pub const MIN_Y_ABOVE_POSITION: u8 = 0x06;
    /// One word: the number of bounces.
    pub const BOUNCE_COUNT: u8 = 0x07;
    /// Two fixed words: the bounce sound's pitch range.
    pub const BOUNCE_PITCH_RANGE: u8 = 0x08;
    /// One word: the highest height of a particle.
    pub const MAX_Y: u8 = 0x09;
    /// Six sized words: a box to spawn in, its minimum then its maximum.
    pub const SPAWN_BOX: u8 = 0x0A;
    /// Four sized words: a cylinder to spawn in.
    pub const SPAWN_CYLINDER: u8 = 0x0B;
    /// One sized word: a cube to spawn in, the half extent.
    pub const SPAWN_CUBE: u8 = 0x0C;
    /// One sized word: a box to spawn in that starts at the origin's height.
    pub const SPAWN_UPPER_BOX: u8 = 0x0D;
    /// Two sized words: a sphere to spawn in, the radius range.
    pub const SPAWN_SPHERE: u8 = 0x0E;
    /// No operands: spawn in batches; draws the first interval.
    pub const START_BATCH: u8 = 0x0F;
    /// The immediate byte: adds an emitter with that capacity to the
    /// manager's list and makes it the target.
    pub const ADD_EMITTER: u8 = 0x10;
    /// Like [`ADD_EMITTER`], and spawns that many particles on the target
    /// when the script ends.
    pub const ADD_EMITTER_SPAWN_AT_END: u8 = 0x11;
    /// Six words, of which the first three are the spare vector.
    pub const SPARE_VECTOR: u8 = 0x12;
    /// The immediate byte: whether the scaled operands use the caller's
    /// scale (non-zero) or 1.
    pub const SCALED_OPERANDS: u8 = 0x13;
    /// No operands: the settings of bouncing debris.
    pub const BOUNCING_PRESET: u8 = 0x14;
    /// Two fixed words: where the fade in ends and the fade out starts.
    pub const FADE: u8 = 0x15;
    /// One word: the flags.
    pub const FLAGS: u8 = 0x16;
    /// One fixed word: the chance to set the flag `SPRITE_FLAG_A`.
    pub const SPRITE_FLAG_A_BY_CHANCE: u8 = 0x17;
    /// Four words: the initial frame range, then the frame rate range (fixed).
    pub const FRAMES_AND_RATES: u8 = 0x18;
    /// Two words: the initial frame range.
    pub const INITIAL_FRAME_RANGE: u8 = 0x19;
    /// The immediate byte: spawns that many particles.
    pub const SPAWN: u8 = 0x1A;
    /// Two scaled words: the vertical acceleration range.
    pub const VERTICAL_ACCELERATION_RANGE: u8 = 0x1B;
    /// The immediate byte: makes an emitter with that capacity, which the
    /// caller owns, the target.
    pub const NEW_EMITTER: u8 = 0x1C;
    /// One word: the asset.
    pub const ASSET: u8 = 0x1D;
    /// Two words: raises the origin by a sized random height in that range.
    pub const RAISE_ORIGIN: u8 = 0x1E;
    /// Two words: red and green, then blue in the high byte.
    pub const COLOR_RGB: u8 = 0x1F;
    /// Two words: red and green, then blue and alpha.
    pub const COLOR_RGBA: u8 = 0x20;
    /// Three words: the initial rotation.
    pub const INITIAL_ROTATION: u8 = 0x21;
    /// Four fixed sized words: the start size range, then the end size range.
    pub const SIZE_RANGES: u8 = 0x22;
    /// One fixed sized word: every size.
    pub const SIZE: u8 = 0x23;
    /// Two fixed sized words: the start size range.
    pub const START_SIZE_RANGE: u8 = 0x24;
    /// Two fixed sized words: the end size range.
    pub const END_SIZE_RANGE: u8 = 0x25;
    /// Six words: the angular velocity range, minimum then maximum.
    pub const ANGULAR_VELOCITY_RANGE: u8 = 0x26;
    /// Four words: the angular velocity range about x and z (y is 0).
    pub const HORIZONTAL_ANGULAR_VELOCITY_RANGE: u8 = 0x27;
    /// One fixed word: spawns continuously for that long.
    pub const START_FOR: u8 = 0x28;
    /// No operands: the emitter is not freed when it has run out.
    pub const KEEP_WHEN_FINISHED: u8 = 0x29;
    /// Four fixed words: the spawn interval range, then the lifetime range.
    pub const INTERVAL_AND_LIFETIME_RANGES: u8 = 0x2A;
    /// Two fixed words: the lifetime range.
    pub const LIFETIME_RANGE: u8 = 0x2B;
    /// Six scaled words: a box of velocities, minimum then maximum.
    pub const VELOCITY_BOX: u8 = 0x2C;
    /// Two scaled words: the speed range away from the caller's point.
    pub const VELOCITY_RADIAL: u8 = 0x2D;
    /// Six words, two of them scaled: a cone of velocities.
    pub const VELOCITY_CONE: u8 = 0x2E;
    /// Seven fixed words: the pulse amplitude and phase (sized), then the
    /// pulse period.
    pub const PULSE: u8 = 0x2F;
    /// One fixed word: the damping.
    pub const DAMPING: u8 = 0x30;
    /// Two words: adds a sized random whole number in that range to the
    /// second velocity's x.
    pub const RANDOM_VELOCITY_OFFSET: u8 = 0x31;
    /// One word, its low byte: the animation mode.
    pub const ANIMATION_MODE: u8 = 0x32;
    /// One word, its low byte: the render mode.
    pub const RENDER_MODE: u8 = 0x33;
    /// No operands: a white colour and no velocity, acceleration or
    /// rotation.
    pub const RESET_MOTION: u8 = 0x34;
}

/// The number of operand words that follow an instruction word of the
/// opcode. The immediate byte is not counted.
fn operand_words(opcode: u8) -> usize {
    match opcode {
        opcode::PULSE => 7,
        opcode::ACCELERATION_RANGE
        | opcode::SPAWN_BOX
        | opcode::SPARE_VECTOR
        | opcode::ANGULAR_VELOCITY_RANGE
        | opcode::VELOCITY_BOX
        | opcode::VELOCITY_CONE => 6,
        opcode::SPAWN_CYLINDER
        | opcode::FRAMES_AND_RATES
        | opcode::SIZE_RANGES
        | opcode::HORIZONTAL_ANGULAR_VELOCITY_RANGE
        | opcode::INTERVAL_AND_LIFETIME_RANGES => 4,
        opcode::INITIAL_ROTATION => 3,
        opcode::BOUNCE_SOUND
        | opcode::BOUNCE_PITCH_RANGE
        | opcode::SPAWN_SPHERE
        | opcode::FADE
        | opcode::INITIAL_FRAME_RANGE
        | opcode::VERTICAL_ACCELERATION_RANGE
        | opcode::RAISE_ORIGIN
        | opcode::COLOR_RGB
        | opcode::COLOR_RGBA
        | opcode::START_SIZE_RANGE
        | opcode::END_SIZE_RANGE
        | opcode::LIFETIME_RANGE
        | opcode::VELOCITY_RADIAL
        | opcode::RANDOM_VELOCITY_OFFSET => 2,
        opcode::RESTITUTION
        | opcode::MIN_Y
        | opcode::MIN_Y_ABOVE_POSITION
        | opcode::BOUNCE_COUNT
        | opcode::MAX_Y
        | opcode::SPAWN_CUBE
        | opcode::SPAWN_UPPER_BOX
        | opcode::FLAGS
        | opcode::SPRITE_FLAG_A_BY_CHANCE
        | opcode::ASSET
        | opcode::SIZE
        | opcode::START_FOR
        | opcode::DAMPING
        | opcode::ANIMATION_MODE
        | opcode::RENDER_MODE => 1,
        // ALPHA, START_BATCH, ADD_EMITTER, ADD_EMITTER_SPAWN_AT_END,
        // SCALED_OPERANDS, BOUNCING_PRESET, SPAWN, NEW_EMITTER,
        // KEEP_WHEN_FINISHED and RESET_MOTION take none; an unknown opcode
        // takes none either (the original's switch has no case for it and
        // reads the next word).
        _ => 0,
    }
}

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

/// The instructions of a script, up to the terminating zero word: each
/// instruction word with the operand words its opcode takes. This is the one
/// place that advances through the script.
struct Instructions<'a> {
    rest: &'a [i16],
}

impl<'a> Iterator for Instructions<'a> {
    type Item = (i16, &'a [i16]);

    fn next(&mut self) -> Option<Self::Item> {
        let (&word, rest) = self.rest.split_first().expect(UNTERMINATED);
        if word == 0 {
            return None;
        }
        let count = operand_words(opcode_of(word));
        let operands = rest.get(..count).expect(UNTERMINATED);
        self.rest = &rest[count..];
        Some((word, operands))
    }
}

/// What the opcodes read besides their operands.
#[derive(Clone, Copy)]
struct Context<'a> {
    /// Where the emitter is (opcode `0x06` reads its height).
    position: Option<&'a Vec3>,
    /// The point of the radial velocity (opcode `0x2D`).
    point: Option<&'a Vec3>,
    /// The caller's factor of the sized operands.
    scale: f32,
    /// The factor of the scaled operands: 1, or `scale` while opcode `0x13`
    /// has switched it on.
    factor: f32,
}

/// The opcode of an instruction word: its low byte.
fn opcode_of(word: i16) -> u8 {
    (word & 0xFF) as u8
}

/// The high byte of a word: an instruction's immediate operand, or a colour
/// channel.
fn high_byte(word: i16) -> u8 {
    ((word as u16) >> 8) as u8
}

/// The low byte of a word: a colour channel or a mode.
fn low_byte(word: i16) -> u8 {
    (word & 0xFF) as u8
}

/// An instruction's immediate operand as the original's `s32`.
fn immediate(word: i16) -> i32 {
    i32::from(high_byte(word))
}

/// A word as an 8.8 fixed point float.
fn fixed(word: i16) -> f32 {
    f32::from(word) * FIXED_POINT_UNIT
}

/// `(s16)(s32)(word * factor)`: an operand scaled and stored into an `i16`.
fn scaled(word: i16, factor: f32) -> i16 {
    truncate_to_i16(f32::from(word) * factor)
}

/// Stores six operands `[min x, y, z, max x, y, z]`, each times `factor`,
/// into a range: axis by axis, the minimum's conversion and store, then the
/// maximum's (the original's loop over the axes).
fn set_scaled_range(min: &mut ShortVec3, max: &mut ShortVec3, operands: &[i16], factor: f32) {
    let axes = [
        (&mut min.x, &mut max.x),
        (&mut min.y, &mut max.y),
        (&mut min.z, &mut max.z),
    ];
    for (axis, (low, high)) in axes.into_iter().enumerate() {
        *low = scaled(operands[axis], factor);
        *high = scaled(operands[3 + axis], factor);
    }
}

/// Puts a new target's origin at the position, if there is one.
fn placed(
    manager: &mut EmitterManager,
    mut target: ScriptTarget,
    position: Option<&Vec3>,
) -> ScriptTarget {
    if let Some(position) = position {
        vec3::float_to_short(&mut target.emitter(manager).settings.origin, position);
    }
    target
}

/// Runs a script on an emitter and returns the emitter the script ends on.
///
/// `position` is where the emitter is (the original's `param_1`: the origin of
/// the target, and of an emitter the script creates), `point` the point of
/// the radial velocity (`param_2`), `scale` the factor of the sized
/// operands. With no script the target is returned unchanged.
///
/// # Panics
///
/// For a script without its terminating word, or when an opcode needs the
/// position or the point and there is none.
#[doc(alias = "func_800BABB8")]
#[allow(clippy::too_many_arguments)]
pub fn run_script(
    manager: &mut EmitterManager,
    target: ScriptTarget,
    position: Option<&Vec3>,
    point: Option<&Vec3>,
    scale: f32,
    script: Option<&[i16]>,
    catalogue: &mut impl AssetCatalogue,
    rng: &mut Rng,
) -> ScriptTarget {
    let mut target = placed(manager, target, position);
    let Some(script) = script else {
        return target;
    };
    let mut context = Context {
        position,
        point,
        scale,
        factor: 1.0,
    };
    let mut spawn_at_end = None;
    for (word, operands) in (Instructions { rest: script }) {
        match opcode_of(word) {
            opcode::ADD_EMITTER => {
                let id = manager.add(immediate(word), rng);
                target = placed(manager, ScriptTarget::Managed(id), position);
            }
            opcode::ADD_EMITTER_SPAWN_AT_END => {
                let count = immediate(word);
                spawn_at_end = Some(count);
                let id = manager.add(count, rng);
                target = placed(manager, ScriptTarget::Managed(id), position);
            }
            opcode::NEW_EMITTER => {
                let emitter = Emitter::new(immediate(word), manager.reflection_plane(), rng);
                target = placed(
                    manager,
                    ScriptTarget::Standalone(Box::new(emitter)),
                    position,
                );
            }
            opcode::SCALED_OPERANDS => {
                context.factor = if immediate(word) != 0 { scale } else { 1.0 };
            }
            _ => configure(
                target.emitter(manager),
                word,
                operands,
                context,
                catalogue,
                rng,
            ),
        }
    }
    // A count of 0 spawns nothing, as in the original, which tests for it.
    if let Some(count) = spawn_at_end {
        target.emitter(manager).spawn(count, rng);
    }
    target
}

/// Applies one instruction to the target: every opcode but the four that
/// change the interpreter's own state. Each arm keeps the original's order
/// of stores and conversions.
fn configure(
    emitter: &mut Emitter,
    word: i16,
    operands: &[i16],
    context: Context<'_>,
    catalogue: &mut impl AssetCatalogue,
    rng: &mut Rng,
) {
    let Context { scale, factor, .. } = context;
    let fixed_at = |n: usize| fixed(operands[n]);
    let settings = &mut emitter.settings;
    match opcode_of(word) {
        opcode::ACCELERATION_RANGE => set_scaled_range(
            &mut settings.acceleration_min,
            &mut settings.acceleration_max,
            operands,
            factor,
        ),
        opcode::ALPHA => settings.set_alpha(u32::from(high_byte(word))),
        // The setter narrows the sound back to the word.
        opcode::BOUNCE_SOUND => {
            settings.set_bounce_sound(operands[0] as u32, i32::from(operands[1]));
        }
        opcode::RESTITUTION => settings.set_restitution(fixed_at(0)),
        opcode::MIN_Y => settings.min_y = operands[0],
        opcode::MIN_Y_ABOVE_POSITION => {
            let height = context.position.expect("opcode 0x06 needs the position").y;
            settings.min_y = truncate_to_i16(height + f32::from(operands[0]));
        }
        opcode::BOUNCE_COUNT => settings.set_bounce_count(operands[0] as u32),
        opcode::BOUNCE_PITCH_RANGE => settings.set_bounce_pitch_range(fixed_at(0), fixed_at(1)),
        opcode::MAX_Y => settings.set_max_y(operands[0]),
        opcode::SPAWN_BOX => {
            set_scaled_range(
                &mut settings.spawn_min,
                &mut settings.spawn_max,
                operands,
                scale,
            );
            settings.spawn_shape = SpawnShape::Box;
        }
        opcode::SPAWN_CYLINDER => {
            settings.spawn_shape = SpawnShape::Cylinder;
            settings.spawn_min.x = scaled(operands[0], scale);
            settings.spawn_min.y = scaled(operands[1], scale);
            settings.spawn_min.z = scaled(operands[2], scale);
            settings.spawn_max.x = scaled(operands[3], scale);
        }
        opcode::SPAWN_CUBE => {
            settings.spawn_shape = SpawnShape::Box;
            let extent = f32::from(operands[0]) * scale;
            let low = truncate_to_i16(-extent);
            vec3::set_short(&mut settings.spawn_min, low, low, low);
            let high = truncate_to_i16(extent);
            vec3::set_short(&mut settings.spawn_max, high, high, high);
        }
        opcode::SPAWN_UPPER_BOX => {
            settings.spawn_shape = SpawnShape::Box;
            let extent = scaled(operands[0], scale);
            let negative = extent.wrapping_neg();
            vec3::set_short(&mut settings.spawn_min, negative, 0, negative);
            vec3::set_short(&mut settings.spawn_max, extent, extent, extent);
        }
        opcode::SPAWN_SPHERE => {
            settings.spawn_shape = SpawnShape::Sphere;
            settings.spawn_min.x = scaled(operands[0], scale);
            settings.spawn_min.y = scaled(operands[1], scale);
        }
        opcode::START_BATCH => {
            settings.spawn_mode = SpawnMode::Batch;
            settings.spawn_timer = rng.next_float_in(settings.interval_min, settings.interval_max);
        }
        opcode::SPARE_VECTOR => {
            vec3::set_short(
                &mut settings.spare_vector,
                operands[0],
                operands[1],
                operands[2],
            );
        }
        opcode::BOUNCING_PRESET => {
            // The original's literal 0x586.
            settings.flags = flag::KEEP_SIZE_ON_BOUNCE
                | flag::SECOND_PASS
                | flag::DAMP_HORIZONTAL_ON_BOUNCE
                | flag::RAYCAST_WITH_WATER
                | flag::RANDOM_ROTATION;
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
        opcode::FADE => settings.set_fade(fixed_at(0), fixed_at(1)),
        opcode::FLAGS => settings.set_flags(operands[0] as u32),
        opcode::SPRITE_FLAG_A_BY_CHANCE => {
            if rng.chance(fixed_at(0)) {
                settings.flags |= flag::SPRITE_FLAG_A;
            }
        }
        opcode::FRAMES_AND_RATES => {
            settings.set_initial_frame_range(i32::from(operands[0]), i32::from(operands[1]));
            settings.set_frame_rate_range(fixed_at(2), fixed_at(3));
        }
        opcode::INITIAL_FRAME_RANGE => {
            settings.set_initial_frame_range(i32::from(operands[0]), i32::from(operands[1]));
        }
        opcode::SPAWN => emitter.spawn(immediate(word), rng),
        opcode::VERTICAL_ACCELERATION_RANGE => {
            vec3::set_short(
                &mut settings.acceleration_min,
                0,
                scaled(operands[0], factor),
                0,
            );
            vec3::set_short(
                &mut settings.acceleration_max,
                0,
                scaled(operands[1], factor),
                0,
            );
        }
        opcode::ASSET => {
            let asset = operands[0];
            if i32::from(asset) != i32::from(settings.asset_id) {
                settings.asset_id = asset as u16;
                settings.asset_type = catalogue.asset_type(asset as u16);
                if settings.asset_type == ASSET_TYPE_SPRITE {
                    settings.frame_count = catalogue.frame_count(settings.asset_id);
                }
            }
        }
        opcode::RAISE_ORIGIN => {
            let drawn = rng.next_float_in(f32::from(operands[0]), f32::from(operands[1]));
            let offset = truncate_to_i16(scale * drawn);
            settings.origin.y = settings.origin.y.wrapping_add(offset);
        }
        opcode::COLOR_RGB => {
            let (first, second) = (operands[0], operands[1]);
            settings.set_color_rgb(&Rgb8::new(
                high_byte(first),
                low_byte(first),
                high_byte(second),
            ));
        }
        opcode::COLOR_RGBA => {
            let (first, second) = (operands[0], operands[1]);
            settings.set_color(&Rgba8::new(
                high_byte(first),
                low_byte(first),
                high_byte(second),
                low_byte(second),
            ));
        }
        opcode::INITIAL_ROTATION => {
            settings.set_initial_rotation(operands[0], operands[1], operands[2]);
        }
        opcode::SIZE_RANGES => {
            settings.set_start_size_range(fixed_at(0) * scale, fixed_at(1) * scale);
            settings.set_end_size_range(fixed_at(2) * scale, fixed_at(3) * scale);
        }
        opcode::SIZE => settings.set_size_range_same(fixed_at(0) * scale),
        opcode::START_SIZE_RANGE => {
            settings.set_start_size_range(fixed_at(0) * scale, fixed_at(1) * scale);
        }
        opcode::END_SIZE_RANGE => {
            settings.set_end_size_range(fixed_at(0) * scale, fixed_at(1) * scale);
        }
        opcode::ANGULAR_VELOCITY_RANGE => settings.set_angular_velocity_range(
            [operands[0], operands[1], operands[2]],
            [operands[3], operands[4], operands[5]],
        ),
        opcode::HORIZONTAL_ANGULAR_VELOCITY_RANGE => settings.set_angular_velocity_range(
            [operands[0], 0, operands[1]],
            [operands[2], 0, operands[3]],
        ),
        opcode::START_FOR => settings.start_for(fixed_at(0)),
        opcode::KEEP_WHEN_FINISHED => settings.free_when_finished = false,
        opcode::INTERVAL_AND_LIFETIME_RANGES => {
            settings.set_interval_range(fixed_at(0), fixed_at(1), rng);
            settings.set_lifetime_range(fixed_at(2), fixed_at(3));
        }
        opcode::LIFETIME_RANGE => settings.set_lifetime_range(fixed_at(0), fixed_at(1)),
        opcode::VELOCITY_BOX => {
            settings.velocity_mode = VelocityMode::Box;
            settings.velocity_a.x = scaled(operands[0], factor);
            settings.velocity_a.y = scaled(operands[1], factor);
            settings.velocity_a.z = scaled(operands[2], factor);
            settings.velocity_b.x = scaled(operands[3], factor);
            settings.velocity_b.y = scaled(operands[4], factor);
            settings.velocity_b.z = scaled(operands[5], factor);
        }
        opcode::VELOCITY_RADIAL => {
            settings.velocity_mode = VelocityMode::Radial;
            settings.velocity_a.x = scaled(operands[0], factor);
            settings.velocity_a.y = scaled(operands[1], factor);
            let point = context.point.expect("opcode 0x2D needs the point");
            let mut target = ShortVec3::default();
            vec3::float_to_short(&mut target, point);
            settings.velocity_a.z = target.x;
            settings.velocity_b.x = target.y;
            settings.velocity_b.y = target.z;
        }
        // Unlike `set_velocity_cone`, the angles are not normalised.
        opcode::VELOCITY_CONE => {
            settings.velocity_mode = VelocityMode::Cone;
            settings.velocity_a.z = operands[0];
            settings.velocity_a.x = operands[1];
            settings.velocity_b.y = scaled(operands[2], factor);
            settings.velocity_b.x = operands[3];
            settings.velocity_a.y = operands[4];
            settings.velocity_b.z = scaled(operands[5], factor);
        }
        opcode::PULSE => {
            let values: [f32; 7] = array::from_fn(fixed_at);
            settings.set_pulse_amplitude(values[0] * scale, values[1] * scale, values[2] * scale);
            settings.set_pulse_phase(values[3] * scale, values[4] * scale, values[5] * scale);
            settings.set_pulse_period(values[6]);
        }
        opcode::DAMPING => settings.damping = fixed_at(0),
        opcode::RANDOM_VELOCITY_OFFSET => {
            let drawn = rng.next_int_in(i32::from(operands[0]), i32::from(operands[1]));
            let offset = truncate_to_i16(scale * drawn as f32);
            settings.velocity_b.x = settings.velocity_b.x.wrapping_add(offset);
        }
        opcode::ANIMATION_MODE => settings.animation_mode = AnimationMode(low_byte(operands[0])),
        opcode::RENDER_MODE => settings.render_mode = low_byte(operands[0]),
        opcode::RESET_MOTION => {
            settings.set_color(&Rgba8::new(255, 255, 255, 255));
            settings.set_velocity_box([0; 3], [0; 3]);
            settings.set_acceleration_range([0; 3], [0; 3]);
            settings.set_angular_velocity_range([0; 3], [0; 3]);
        }
        _ => {}
    }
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
    manager.update_one(id, environment, delta, rng);
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Types;

    impl AssetCatalogue for Types {
        fn asset_type(&mut self, _: u16) -> u8 {
            0
        }

        fn frame_count(&mut self, _: u16) -> u8 {
            0
        }
    }

    fn run(script: &[i16]) -> Emitter {
        let mut manager = EmitterManager::new();
        let mut rng = Rng::new();
        let target = ScriptTarget::Standalone(Box::new(Emitter::new(1, None, &mut rng)));
        match run_script(
            &mut manager,
            target,
            None,
            None,
            1.0,
            Some(script),
            &mut Types,
            &mut rng,
        ) {
            ScriptTarget::Standalone(emitter) => *emitter,
            ScriptTarget::Managed(_) => panic!("the script made no emitter"),
        }
    }

    #[test]
    fn spare_vector_skips_six_words() {
        let alpha = i16::from(opcode::ALPHA) | 0x4000;
        let emitter = run(&[i16::from(opcode::SPARE_VECTOR), 1, 2, 3, 4, 5, 6, alpha, 0]);
        let spare = emitter.settings.spare_vector;
        assert_eq!((spare.x, spare.y, spare.z), (1, 2, 3));
        assert_eq!(emitter.settings.color.a, 0x40);
    }

    #[test]
    fn unknown_opcode_takes_no_operands() {
        let emitter = run(&[0x35, i16::from(opcode::MAX_Y), 77, 0]);
        assert_eq!(emitter.settings.max_y, 77);
    }

    #[test]
    #[should_panic(expected = "the script ends with a zero word")]
    fn unterminated_script_panics() {
        run(&[i16::from(opcode::MAX_Y)]);
    }
}
