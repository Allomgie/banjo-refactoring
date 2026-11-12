//! The drawing of particle emitters: model particles, sprite particles with
//! the pulse of their scale, and the dispatch by asset type and pass.
//!
//! Ported from `core2/1E95650.c` (decomp `dd255b2`): 6 of its 10 functions.
//! The other four, the fill-rectangle helpers (`func_800BC410` to
//! `func_800BC5B0`), are `bt_render::gfx::fill`.
//!
//! # What the original does
//!
//! An emitter is drawn in one of two passes (its [`flag::SECOND_PASS`]),
//! by its asset type: a model (type 0) once per live particle with the
//! emitter's colour and the particle's fade as the alpha, a sprite (type 7)
//! with the sprite renderer's state set up once and one billboard per
//! particle. A sprite's scale can pulse: a triangle wave of the particle's age
//! per axis ([`pulse_scale`]).
//!
//! # Shape of the port
//!
//! The model and sprite renderers (`core2/1EB5E70.c` and `core2/1EBB4F0.c`,
//! `bt_render::model` and `bt_render::sprite`, which are not ported here) are
//! [`ParticleRenderer`]; its methods are called in the original's order. The
//! functions that write the display list are those methods: the port's own
//! functions write no command, and the list is passed on to the renderer
//! (the original's `gfx` argument, which these functions only hand on).
//!
//! | Original | Rust |
//! |---|---|
//! | `func_800BBD60` | [`draw_model_particles`] |
//! | `func_800BBED8` | [`pulse_scale`] |
//! | `func_800BBFDC` | [`draw_sprite_particles`] |
//! | `func_800BC358` | [`draw_emitter`] |
//! | `func_800BC3B8` | [`draw_emitter_both_passes`] |
//! | `func_800BC3F0` | [`defrag_emitter`] |
//!
//! # Equivalence decisions
//!
//! - **Arguments the C leaves out.** `func_800BC358` calls `func_800BBD60()`
//!   and `func_800BBFDC()` without arguments; the registers still hold its
//!   own (the emitter and the list). The port passes them (category D).
//! - **The `active` flag.** The model draw ORs a boolean into the particle's
//!   one-bit field; the sprite draws OR the whole `int` the renderer
//!   returns, of which the bit field keeps the lowest bit.
//! - **`func_800BC3F0`** passes the emitter to the heap's defragmenter, which
//!   may move it; Rust allocations do not move (D-20, ARCHITECTURE §5).
//! - **The particle range.** The original walks the pointers `+0x8C` to
//!   `+0x90`, which are the live particles `0..live_end` here. Like the
//!   update, the loops are compared only for an empty range (category A).
//! - **Static functions.** None; every function has a caller in the game
//!   except `func_800BBED8` (its caller is `func_800BBFDC`) and
//!   `func_800BC3B8`, which has none (decomp `dd255b2`).

use bt_core::math::scalar::{abs_f32, fmod, remap_clamped};
use bt_core::math::vec3::{self, Vec3};

use super::emitter::{ASSET_TYPE_MODEL, ASSET_TYPE_SPRITE, Emitter, EmitterSettings, flag};
use crate::gfx::display_list::DisplayList;

/// 1/256: converts 8.8 fixed point to a float.
const FIXED_POINT_UNIT: f32 = 0.003_906_25;

/// The rotation of a flat sprite about the x axis, in degrees.
const FLAT_SPRITE_PITCH: f32 = 90.0;

/// What one sprite particle is drawn with.
#[derive(Debug, Clone, Copy)]
pub struct SpriteInstance<'a> {
    /// The frame of the sprite (the particle's frame without its fraction).
    pub frame: i32,
    /// The emitter's sprite flag ([`flag::SPRITE_FLAG_A`]).
    pub flag: i32,
    /// The position in the world.
    pub position: &'a Vec3,
    /// The scale along the three axes.
    pub scale: &'a [f32; 3],
    /// The alpha.
    pub alpha: i32,
}

/// What the drawing of particles asks of the model and sprite renderers.
///
/// The methods stand for functions of other modules; they name the originals
/// and, where those are ported, the Rust item.
pub trait ParticleRenderer {
    /// The handle of a loaded asset: what `func_800D674C` returns.
    type Asset: Copy;

    /// Loads (or finds) an asset: the original's `func_800D674C`.
    fn load_asset(&mut self, asset_id: u16) -> Self::Asset;

    /// Sets the colour and alpha of the next model: the original's
    /// `func_800DF5D8`.
    fn set_model_color(&mut self, red: u8, green: u8, blue: u8, alpha: i32);

    /// Sets the mode of the next model: the original's `func_800DF830`.
    fn set_model_mode(&mut self, mode: u8);

    /// Draws a model: the original's `func_800DE448`. Returns whether it was
    /// drawn.
    fn draw_model(
        &mut self,
        position: &Vec3,
        rotation: &[f32; 3],
        scale: f32,
        flag: i32,
        model: Self::Asset,
    ) -> bool;

    /// Sets the sprite renderer's mode: the original's `func_800E2588`.
    fn set_sprite_mode(&mut self, mode: i32);

    /// Sets the colour of the sprites: the original's `func_800E24F8`.
    fn set_sprite_color(&mut self, red: i32, green: i32, blue: i32);

    /// Sets the second colour of the sprites: the original's `func_800E2440`.
    fn set_sprite_second_color(&mut self, red: i32, green: i32, blue: i32);

    /// The original's `func_800E24B4`.
    fn set_sprite_blend(&mut self, blend: i32);

    /// The original's `func_800E24D8`.
    fn set_sprite_flag(&mut self, flag: i32);

    /// Starts a sprite batch with the sprite asset: the original's
    /// `func_800E2594`.
    fn begin_sprites(&mut self, list: &mut DisplayList, sprite: Self::Asset);

    /// Sets the rotation of the next billboard: the original's `func_800E2530`.
    fn set_sprite_rotation(&mut self, rotation: f32);

    /// Draws a billboard facing the camera: the original's `func_800E2720`.
    /// Returns the value the renderer returns (its lowest bit says whether the
    /// sprite was drawn).
    fn draw_sprite(&mut self, list: &mut DisplayList, sprite: &SpriteInstance<'_>) -> i32;

    /// Draws a flat sprite with a rotation: the original's `func_800E28A4`.
    /// Returns what the renderer returns, as [`ParticleRenderer::draw_sprite`].
    fn draw_flat_sprite(
        &mut self,
        list: &mut DisplayList,
        sprite: &SpriteInstance<'_>,
        rotation: &[f32; 3],
    ) -> i32;

    /// Ends the sprite batch: the original's `func_800E2A14`.
    fn end_sprites(&mut self, list: &mut DisplayList);
}

/// The position of a particle in the world: its own position plus the
/// emitter's origin (the sums are `int`s, converted to floats).
fn world_position(emitter: &Emitter, index: usize) -> Vec3 {
    let particle = &emitter.particles[index];
    let origin = &emitter.settings.origin;
    Vec3 {
        x: (i32::from(particle.position[0]) + i32::from(origin.x)) as f32,
        y: (i32::from(particle.position[1]) + i32::from(origin.y)) as f32,
        z: (i32::from(particle.position[2]) + i32::from(origin.z)) as f32,
    }
}

/// The alpha a particle is drawn with: the emitter's alpha times the
/// particle's fade, truncated.
fn particle_alpha(settings: &EmitterSettings, fade: f32) -> i32 {
    bt_core::math::float::truncate_to_i32(f32::from(settings.color.a) * fade)
}

/// Draws the model particles of an emitter: every live particle with the
/// emitter's colour, its fade as the alpha, and its rotation and size.
#[doc(alias = "func_800BBD60")]
pub fn draw_model_particles(emitter: &mut Emitter, renderer: &mut impl ParticleRenderer) {
    let model = renderer.load_asset(emitter.settings.asset_id);
    for index in 0..emitter.live_end {
        let world = world_position(emitter, index);
        let color = emitter.settings.color;
        let particle = &emitter.particles[index];
        renderer.set_model_color(
            color.r,
            color.g,
            color.b,
            particle_alpha(&emitter.settings, particle.fade),
        );
        renderer.set_model_mode(emitter.settings.render_mode);
        let drawn = renderer.draw_model(
            &world,
            &particle.rotation,
            f32::from(particle.size) * FIXED_POINT_UNIT,
            0,
            model,
        );
        emitter.particles[index].active |= drawn;
    }
}

/// Pulses the scale of a sprite: for each axis with a nonzero amplitude, a
/// triangle wave of `time` (period [`EmitterSettings::pulse_period`], the axis's
/// phase) between `1 - amplitude` and `1 + amplitude` multiplies the scale.
///
/// # Panics
///
/// Where the console stops the game in [`fmod`]: a quotient that does not
/// convert to an integer, such as with a pulse period of 0.
#[doc(alias = "func_800BBED8")]
pub fn pulse_scale(settings: &EmitterSettings, time: f32, scale: &mut [f32; 3]) {
    let half_period = settings.pulse_period * 0.5;
    let phase = [
        settings.pulse_phase.x,
        settings.pulse_phase.y,
        settings.pulse_phase.z,
    ];
    let amplitude = [
        settings.pulse_amplitude.x,
        settings.pulse_amplitude.y,
        settings.pulse_amplitude.z,
    ];
    for i in 0..3 {
        if amplitude[i] != 0.0 {
            let mut factor = fmod(phase[i] + time, settings.pulse_period);
            factor = abs_f32(factor - half_period);
            factor = remap_clamped(
                factor,
                0.0,
                half_period,
                1.0 - amplitude[i],
                amplitude[i] + 1.0,
            );
            scale[i] *= factor;
        }
    }
}

/// Draws the sprite particles of an emitter: sets the sprite renderer up
/// (the colour only if the emitter's colour is not opaque white and not
/// [`flag::IGNORE_COLOR`]), then one billboard per live particle, flat if
/// [`flag::FLAT`].
#[doc(alias = "func_800BBFDC")]
pub fn draw_sprite_particles(
    emitter: &mut Emitter,
    renderer: &mut impl ParticleRenderer,
    list: &mut DisplayList,
) {
    let settings = emitter.settings;
    let sprite = renderer.load_asset(settings.asset_id);
    let sprite_flag = i32::from(settings.flags & flag::SPRITE_FLAG_A != 0);
    let color = settings.color;
    if settings.flags & flag::IGNORE_COLOR == 0
        && (color.r != 255 || color.g != 255 || color.b != 255 || color.a != 255)
    {
        renderer.set_sprite_mode(i32::from(settings.render_mode));
        renderer.set_sprite_color(i32::from(color.r), i32::from(color.g), i32::from(color.b));
        let darker = |channel: u8| {
            if channel < 8 {
                0
            } else {
                i32::from(channel) - 8
            }
        };
        renderer.set_sprite_second_color(darker(color.r), darker(color.g), darker(color.b));
        renderer.set_sprite_blend(0);
    } else {
        renderer.set_sprite_mode(if settings.render_mode != 0 { 2 } else { 0 });
    }
    renderer.set_sprite_flag(i32::from(settings.flags & flag::SPRITE_FLAG_B != 0));
    renderer.begin_sprites(list, sprite);
    let mut rotation = [0.0f32; 3];
    if settings.flags & flag::FLAT != 0 {
        let mut flat = Vec3::default();
        vec3::set(&mut flat, FLAT_SPRITE_PITCH, 0.0, 0.0);
        rotation = [flat.x, flat.y, flat.z];
    }
    for index in 0..emitter.live_end {
        let world = world_position(emitter, index);
        let particle = &emitter.particles[index];
        let size = f32::from(particle.size) * FIXED_POINT_UNIT;
        let mut scale = [size; 3];
        if settings.pulse_period != 0.0 {
            pulse_scale(&settings, particle.age, &mut scale);
        }
        let instance = SpriteInstance {
            frame: i32::from(particle.frame) >> 8,
            flag: sprite_flag,
            position: &world,
            scale: &scale,
            alpha: particle_alpha(&settings, particle.fade),
        };
        let result = if settings.flags & flag::FLAT != 0 {
            renderer.draw_flat_sprite(list, &instance, &rotation)
        } else {
            renderer.set_sprite_rotation(particle.rotation[2]);
            renderer.draw_sprite(list, &instance)
        };
        emitter.particles[index].active |= result & 1 != 0;
    }
    renderer.end_sprites(list);
}

/// Draws the emitter if its pass (the bit [`flag::SECOND_PASS`] of its flags)
/// is `pass` (4 for the second pass, 0 for the first), by its asset type: a
/// model or a sprite. Other asset types are not drawn.
#[doc(alias = "func_800BC358")]
pub fn draw_emitter(
    emitter: &mut Emitter,
    renderer: &mut impl ParticleRenderer,
    list: &mut DisplayList,
    pass: u16,
) {
    if emitter.settings.flags & flag::SECOND_PASS == pass {
        match emitter.settings.asset_type {
            ASSET_TYPE_MODEL => draw_model_particles(emitter, renderer),
            ASSET_TYPE_SPRITE => draw_sprite_particles(emitter, renderer, list),
            _ => {}
        }
    }
}

/// Draws the emitter in both passes: the second, then the first.
///
/// No caller in the game (decomp `dd255b2`).
#[doc(alias = "func_800BC3B8")]
pub fn draw_emitter_both_passes(
    emitter: &mut Emitter,
    renderer: &mut impl ParticleRenderer,
    list: &mut DisplayList,
) {
    draw_emitter(emitter, renderer, list, flag::SECOND_PASS);
    draw_emitter(emitter, renderer, list, 0);
}

/// Hands the emitter to the heap's defragmenter, which may move it. Nothing
/// moves in Rust, so there is nothing to do.
#[doc(alias = "func_800BC3F0")]
pub fn defrag_emitter(_emitter: &mut Emitter) {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_pulse_scales_only_the_axes_with_an_amplitude() {
        let settings = EmitterSettings {
            pulse_period: 2.0,
            pulse_phase: Vec3::new(0.0, 0.0, 0.0),
            pulse_amplitude: Vec3::new(0.5, 0.0, 0.25),
            ..EmitterSettings::default()
        };
        // At time 0 the wave is at the top of its triangle: |0 - 1| = 1 = half the period.
        let mut scale = [2.0, 2.0, 2.0];
        pulse_scale(&settings, 0.0, &mut scale);
        assert_eq!(scale, [3.0, 2.0, 2.5]);
        // Half a period later the factor is at its lowest.
        let mut scale = [2.0, 2.0, 2.0];
        pulse_scale(&settings, 1.0, &mut scale);
        assert_eq!(scale, [1.0, 2.0, 1.5]);
    }
}
