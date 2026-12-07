//! `world::mesh_fx::vp::wibble` (TU `overlays/vp/wibble.c`): the wibble of a layer's vertices, a radial ripple (the
//! surface of water) that moves the height of each vertex, modulates its colour and shifts its texture coordinates
//! along the ripple.
//!
//! | Original | Rust |
//! |---|---|
//! | `vpwibble_entrypoint_0` | [`new_wibble`] |
//! | `vpwibble_entrypoint_1` | [`release_vertex_effect`](super::release_vertex_effect) |
//! | `func_808000B0_vpwibble` | the private `derive_wave` |
//! | `vpwibble_entrypoint_2` | [`update_wibble`] |
//! | `vpwibble_entrypoint_3` | [`apply_wibble`] |
//!
//! `func_80800000_vpwibble` (the preset of an id) and `func_808003F0_vpwibble` (the ripple at a vertex) are duplicates
//! of the functions of `id/wibble.c` over a different table and are ported with that unit (`l6/water`); until it is on
//! main, [`WibbleTables`] names them.
//!
//! # Equivalence decisions
//!
//! - **The copy of the wave derivation has no guard** against an amplitude of 0 (the leaf `id/wibble.c` has one): the
//!   division `shade / amplitude` of 0 by 0 is an invalid operation, where the console stops (a panic that starts with
//!   [`bt_core::math::float::FLOAT_TRAP`]); a nonzero shade over an amplitude of 0 gives infinity, as on the console.
//! - **The shade flag is tested as nonzero** (the leaf tests `== 1`); here the byte is only ever 0 or 1.
//! - **The state is a struct** ([`VertexWibbleWave`], the 0x38 bytes of the original's block before the group indices).

use super::truncate_to_i16;
use bt_assets::model::N64Vertex;
use bt_core::math::float::{float_trap, truncate_to_i32};
use bt_core::math::vec3::{Vec3, short_to_float};

use super::{VertexEffectRecord, VertexEffectSection, keyed_groups, mark_dirty};

/// The unit of the texture shift: the byte of the preset is shifted left by this many bits.
const UV_SHIFT: u32 = 6;

/// One row of the table of presets (16 bytes in the original, `D_80800700_vpwibble`: six rows, ROM content).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct WibblePreset {
    /// The wavelength.
    pub wavelength: f32,
    /// The height of the wave: positive for a fixed amplitude, negative for one added to the vertex's own height, zero
    /// for the record's own extent.
    pub height: f32,
    /// The speed: negative for a fixed one, otherwise the id's remainder (of 100) times it.
    pub speed: f32,
    /// How much the colour is modulated by.
    pub shade: u8,
    /// Whether (and how much) the texture coordinates are shifted.
    pub wobble: u8,
    /// The id the row is for (the id rounded down to the hundred).
    pub id: i16,
}

/// How the wave moves a vertex's height.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum WibbleDisplacement {
    /// The height stays.
    #[default]
    None,
    /// The height is the wave's centre plus the wave.
    Centered,
    /// The wave is added to the vertex's own height.
    Relative,
}

/// The ripple at a vertex.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct WibbleRipple {
    /// The height of the wave.
    pub height: f32,
    /// The shift of the texture coordinates (only set where the wave wobbles).
    pub uv: [f32; 2],
}

/// The wave of a wibble: the bounds copied from its record and what the preset gives.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct VertexWibbleWave {
    /// The lowest corner of the record's extent.
    pub min: [f32; 3],
    /// The highest corner.
    pub max: [f32; 3],
    /// The height of the wave's middle.
    pub center: i16,
    /// The amplitude.
    pub amplitude: i16,
    /// The factor of the texture shift.
    pub uv_scale: f32,
    /// The colour's change per unit of height.
    pub shade_scale: f32,
    /// The phase, advanced by the update.
    pub phase: f32,
    /// The radians per unit of distance (`2 pi / wavelength`).
    pub wave_number: f32,
    /// The phase's change per unit of time.
    pub speed: f32,
    /// The colour's factor where the wave is 0.
    pub shade_base: u8,
    /// How the height moves.
    pub displacement: WibbleDisplacement,
    /// Whether the colour is modulated.
    pub shades: bool,
    /// Whether the texture coordinates are shifted.
    pub wobbles: bool,
}

/// The state of a wibble.
#[derive(Clone, Debug, PartialEq)]
pub struct VertexWibble {
    /// The wave.
    pub wave: VertexWibbleWave,
    /// The groups the record keys, in order.
    pub groups: Vec<i16>,
}

/// The two functions of `vp/wibble.c` that `id/wibble.c` has twins of.
pub trait WibbleTables {
    /// The row of the table of presets for an id (`func_80800000_vpwibble`): the one for the id rounded down to the
    /// hundred, or the first row.
    fn wibble_preset(&self, id: i32) -> WibblePreset;
    /// The ripple of a wave at a vertex's position (`func_808003F0_vpwibble`).
    fn wibble_ripple(&self, wave: &VertexWibbleWave, position: [i16; 3]) -> WibbleRipple;
}

/// Derives the wave from a preset, the bounds already in it and the effect's id.
///
/// # Panics
///
/// At a float conversion where the console stops ([`truncate_to_i32`]), and at a division of 0 by 0.
#[doc(alias = "func_808000B0_vpwibble")]
fn derive_wave(wave: &mut VertexWibbleWave, preset: &WibblePreset, id: i32) {
    let id = id % 100;
    wave.uv_scale = (i32::from(preset.wobble) << UV_SHIFT) as f32;
    wave.wobbles = preset.wobble != 0;
    let max_y = wave.max[1];
    let min_y = wave.min[1];
    wave.center = truncate_to_i16((max_y + min_y) / 2.0);
    let value = preset.height;
    if value < 0.0 {
        wave.amplitude = truncate_to_i32(-value) as i16;
        wave.displacement = WibbleDisplacement::Relative;
    } else if value > 0.0 {
        wave.displacement = WibbleDisplacement::None;
        wave.amplitude = truncate_to_i32(value) as i16;
    } else {
        wave.displacement = WibbleDisplacement::Centered;
        wave.amplitude = truncate_to_i16((max_y - min_y) * 0.5);
    }
    if preset.shade == 0 && wave.amplitude == 0 {
        float_trap(format_args!(
            "vertex wibble: the shade over the amplitude is 0 / 0 (the console stops on an invalid operation)"
        ));
    }
    wave.shade_scale = f32::from(preset.shade) / f32::from(wave.amplitude);
    wave.shade_base = (255 - i32::from(preset.shade)) as u8;
    wave.shades = preset.shade != 0;
    wave.phase = 0.0;
    wave.wave_number = std::f32::consts::TAU / preset.wavelength;
    let speed = preset.speed;
    wave.speed = if speed < 0.0 {
        -speed
    } else {
        id as f32 * speed
    };
}

/// A wibble over the groups the record keys, with the wave of the preset (the table's row for the record's id).
///
/// # Panics
///
/// As the wave's derivation.
#[doc(alias = "vpwibble_entrypoint_0")]
pub fn new_wibble(
    section: &VertexEffectSection,
    record: &VertexEffectRecord,
    preset: &WibblePreset,
) -> VertexWibble {
    let groups = keyed_groups(record, section.groups.len());
    let mut wave = VertexWibbleWave::default();
    let (mut low, mut high) = (Vec3::ZERO, Vec3::ZERO);
    short_to_float(&mut low, &record.low);
    short_to_float(&mut high, &record.high);
    wave.min = [low.x, low.y, low.z];
    wave.max = [high.x, high.y, high.z];
    derive_wave(&mut wave, preset, record.id);
    VertexWibble { wave, groups }
}

/// Advances the phase and marks the wibble's groups dirty.
#[doc(alias = "vpwibble_entrypoint_2")]
pub fn update_wibble(
    frame_time: f32,
    wibble: &mut VertexWibble,
    section: &mut VertexEffectSection,
) {
    wibble.wave.phase += frame_time * wibble.wave.speed;
    mark_dirty(section, &wibble.groups);
}

/// Applies the ripple to each vertex: the height, the colour and the texture coordinates.
///
/// # Panics
///
/// At a float conversion where the console stops ([`truncate_to_i32`]).
#[doc(alias = "vpwibble_entrypoint_3")]
pub fn apply_wibble<T: WibbleTables>(
    tables: &T,
    wibble: &VertexWibble,
    vertices: &mut [N64Vertex],
) {
    let wave = &wibble.wave;
    for vertex in vertices {
        let ripple = tables.wibble_ripple(wave, vertex.position);
        match wave.displacement {
            WibbleDisplacement::Centered => {
                vertex.position[1] = truncate_to_i16(f32::from(wave.center) + ripple.height);
            }
            WibbleDisplacement::Relative => {
                vertex.position[1] = truncate_to_i16(f32::from(vertex.position[1]) + ripple.height);
            }
            WibbleDisplacement::None => {}
        }
        if wave.shades {
            let shade =
                truncate_to_i32(ripple.height * wave.shade_scale + f32::from(wave.shade_base));
            for channel in &mut vertex.color[..3] {
                *channel = (i32::from(*channel).wrapping_mul(shade) >> 8) as u8;
            }
        }
        if wave.wobbles {
            for (texture, shift) in vertex.texture.iter_mut().zip(ripple.uv) {
                *texture = truncate_to_i16(f32::from(*texture) + wave.uv_scale * shift);
            }
        }
    }
}
