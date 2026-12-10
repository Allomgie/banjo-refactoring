//! `world::mesh_fx::wave` (TU `id/wave.c`; wave 4d, unit `l6/water`): two travelling waves over x and z that raise and shade each
//! vertex of a map mesh while its texture drifts.
//!
//! | Original | Rust |
//! |---|---|
//! | `idwave_entrypoint_0` (kernel, over a run of vertices) | [`wave_vertices`] |
//! | `idwave_entrypoint_1` (release hook, an empty function) | `light::release_nothing` (unit `l6/light`, G7) |
//! | `idwave_entrypoint_2` | [`init_wave`] |
//! | `idwave_entrypoint_3` | [`update_wave`] |
//!
//! The drift of the texture is `texture_shift_at` of the water module, the block the water repeats (H1).
//!
//! Original globals: none. The state is the 0x30 bytes of [`WaveEffect`]; the eight bytes at +0x18 are no field (O10): the
//! original's init does not write them and nothing reads them.
//!
//! # Equivalence decisions
//!
//! - **The kernel reads the destination's x and z for the angles** (the original's pointer choice): with a destination that
//!   differs from the source, the result differs from one that reads the source.
//! - **A flat mesh** (`span` 0) divides 0 by 0 when the height is 0: an invalid operation, where the console stops (a panic
//!   that starts with [`bt_core::math::float::FLOAT_TRAP`]) after the vertex's height is stored. Every other division by
//!   0 gives an infinity, as on the console.

use super::registry::LeafKernel;
use super::vp::truncate_to_i16;
use super::water::{LeafEffectsWorld, divide, texture_shift_at};
use crate::actors::framework::world::MeshGroupsRef;
use bt_assets::model::N64Vertex;
use bt_core::math::float::truncate_to_i32;
use bt_core::math::trig::{cos_radians, normalize_radians, sin_radians};

/// The wave's state (the 0x30 bytes of `IdWave30`/`WaveState48`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct WaveEffect {
    /// The wave's strength (+0): 1, or the id within its range times a tenth.
    pub strength: f32,
    /// The phase of the wave over x (+4), advanced by the update.
    pub phase_x: f32,
    /// The phase of the wave over z (+8).
    pub phase_z: f32,
    /// The height the waves rise from (+0xC): the middle of the mesh's height.
    pub base_height: f32,
    /// The x the waves are measured from (+0x10): the mesh's lowest x.
    pub origin_x: f32,
    /// The z the waves are measured from (+0x14): the mesh's lowest z.
    pub origin_z: f32,
    /// The height of the waves (+0x20): a quarter of the mesh's height.
    pub amplitude: f32,
    /// The height the shade is measured against (+0x24): twice the amplitude.
    pub span: f32,
    /// The texture's drift along S and T (+0x28, +0x2A).
    pub texture_offset: [i16; 2],
    /// The effect's time (+0x2C).
    pub time: f32,
}

/// F7. `idwave_entrypoint_0`: the kernel for a run of vertices. The height of a vertex is the base plus the amplitude times the
/// sum of a sine over x and a cosine over z (the angles from the destination's x and z), the colour is scaled by the height's
/// share of the span (from 155 to 255 per 255), and the texture coordinates are shifted by the drift.
///
/// # Panics
///
/// `src` and `dst` have the same length. At a float conversion where the console stops ([`truncate_to_i32`]), and at a division
/// of 0 by 0 (the shade of a vertex of a flat mesh at height 0, after the vertex's height is stored).
#[doc(alias = "idwave_entrypoint_0")]
pub fn wave_vertices(wave: &WaveEffect, src: &[N64Vertex], dst: &mut [N64Vertex]) {
    assert_eq!(src.len(), dst.len(), "wave: a run of two lengths");
    for (input, output) in src.iter().zip(dst.iter_mut()) {
        let angle_x = normalize_radians(
            (f32::from(output.position[0]) - wave.origin_x) * 200.0 + wave.phase_x,
        );
        let angle_z = normalize_radians(
            (f32::from(output.position[2]) - wave.origin_z) * 200.0 + wave.phase_z,
        );
        let sine = sin_radians(angle_x);
        let height = wave.amplitude * (cos_radians(angle_z) + sine);
        output.position[1] = truncate_to_i16(wave.base_height + height);
        let shade = truncate_to_i32(divide(height, wave.span) * 50.0 + 205.0);
        for channel in 0..3 {
            output.color[channel] =
                (i32::from(input.color[channel]).wrapping_mul(shade) / 255) as u8;
        }
        output.texture[0] = input.texture[0].wrapping_add(wave.texture_offset[0]);
        output.texture[1] = input.texture[1].wrapping_add(wave.texture_offset[1]);
    }
}

/// F8. `idwave_entrypoint_2`: starts the wave from the mesh group's bounds. The strength is 1, or `local_id` times a tenth for an
/// id from 0 to 10; the waves rise from the middle of the mesh's height with a quarter of it as the amplitude.
#[doc(alias = "idwave_entrypoint_2")]
pub fn init_wave<W: LeafEffectsWorld>(
    world: &mut W,
    wave: &mut WaveEffect,
    local_id: i32,
    groups: MeshGroupsRef,
    mesh: i16,
) {
    let (low, high) = world.mesh_group_bounds(groups, mesh);
    let height = (i32::from(high.y) - i32::from(low.y)) as f32;
    wave.phase_x = 0.0;
    wave.phase_z = 0.0;
    wave.strength = 1.0;
    wave.base_height = f32::from(low.y) + height * 0.5;
    wave.origin_x = f32::from(low.x);
    wave.origin_z = f32::from(low.z);
    wave.amplitude = height * 0.25;
    wave.texture_offset = [0, 0];
    wave.time = 0.0;
    wave.span = wave.amplitude + wave.amplitude;
    if (0..11).contains(&local_id) {
        wave.strength = local_id as f32 * 0.1;
    }
}

/// F9. `idwave_entrypoint_3`: the frame's update: the time and the two phases move on, the texture drifts, and the kernel runs
/// over the mesh group.
#[doc(alias = "idwave_entrypoint_3")]
pub fn update_wave<W: LeafEffectsWorld>(
    world: &mut W,
    wave: &mut WaveEffect,
    groups: MeshGroupsRef,
    mesh: i16,
) {
    let delta = world.frame_time();
    wave.time += delta;
    wave.phase_x += delta * wave.strength * 3.0;
    wave.phase_z += delta * (wave.strength + 0.01) * 3.0;
    wave.texture_offset = texture_shift_at(wave.time);
    world.run_leaf_kernel(groups, mesh, LeafKernel::WaveRun(wave));
}

#[cfg(test)]
mod tests {
    use super::super::water::test_support::{TestWorld, install_test_sine_table};
    use super::*;
    use bt_core::math::vec3::ShortVec3;

    fn at(x: i16, z: i16, color: u8, texture: [i16; 2]) -> N64Vertex {
        let mut vertex = N64Vertex::from_bytes(&[0; 16]);
        vertex.position = [x, 0, z];
        vertex.color = [color, color / 2, color / 4, 77];
        vertex.texture = texture;
        vertex
    }

    fn flat_wave() -> WaveEffect {
        WaveEffect {
            base_height: 0.25,
            amplitude: 5.0,
            span: 20.0,
            ..WaveEffect::default()
        }
    }

    #[test]
    fn the_height_adds_a_sine_over_x_and_a_cosine_over_z_of_the_destination() {
        install_test_sine_table();
        // Both angles 0: sin 0 + cos 0 = 1.
        let wave = flat_wave();
        let src = [at(1000, -1000, 255, [0, 0])];
        let mut dst = [at(0, 0, 0, [0, 0])];
        wave_vertices(&wave, &src, &mut dst);
        assert_eq!(dst[0].position, [0, 5, 0]);
        // The phase over x a quarter turn: sin = 1, cos 0 = 1: twice the amplitude.
        let quarter = WaveEffect {
            phase_x: std::f32::consts::FRAC_PI_2,
            ..flat_wave()
        };
        wave_vertices(&quarter, &src, &mut dst);
        assert_eq!(dst[0].position[1], 10);
        // The phase over z half a turn: cos = -1, sin 0 = 0: minus the amplitude (trunc of -4.75).
        let half = WaveEffect {
            phase_z: std::f32::consts::PI,
            ..flat_wave()
        };
        wave_vertices(&half, &src, &mut dst);
        assert_eq!(dst[0].position[1], -4);
        // Cancelling: a quarter turn over x and half over z.
        let both = WaveEffect {
            phase_x: std::f32::consts::FRAC_PI_2,
            phase_z: std::f32::consts::PI,
            ..flat_wave()
        };
        wave_vertices(&both, &src, &mut dst);
        assert_eq!(dst[0].position[1], 0);
    }

    #[test]
    fn the_angles_are_measured_from_the_origin_in_steps_of_200() {
        install_test_sine_table();
        // x - origin = 1 gives the angle 200 rad (5.22 after the turns): sin = -0.8733, cos = 0.4872.
        let wave = WaveEffect {
            origin_x: 3.0,
            origin_z: 9.0,
            amplitude: 100.0,
            span: 1000.0,
            ..WaveEffect::default()
        };
        let src = [at(0, 0, 0, [0, 0])];
        let mut dst = [at(4, 9, 0, [0, 0])];
        wave_vertices(&wave, &src, &mut dst);
        // sin(200) = -0.8733, cos(0) = 1: 100 * 0.1267 = 12.67.
        assert_eq!(dst[0].position[1], 12);
        let mut dst = [at(3, 10, 0, [0, 0])];
        wave_vertices(&wave, &src, &mut dst);
        // sin(0) = 0, cos(200) = 0.4872: 48.72.
        assert_eq!(dst[0].position[1], 48);
    }

    #[test]
    fn the_colour_is_scaled_by_the_heights_share_of_the_span() {
        install_test_sine_table();
        let wave = flat_wave();
        let src = [at(0, 0, 255, [0, 0])];
        let mut dst = [at(0, 0, 0, [0, 0])];
        wave_vertices(&wave, &src, &mut dst);
        // height 5 / span 20 * 50 + 205 = 217.5 -> 217; 255 * 217 / 255, 127 * 217 / 255, 63 * 217 / 255.
        assert_eq!(dst[0].color[..3], [217, 108, 53]);
        // The alpha stays the destination's.
        assert_eq!(dst[0].color[3], 77);
    }

    #[test]
    fn the_texture_coordinates_are_shifted_in_16_bits() {
        install_test_sine_table();
        let wave = WaveEffect {
            texture_offset: [5, -7],
            ..flat_wave()
        };
        let src = [at(0, 0, 0, [32767, -32768])];
        let mut dst = [at(0, 0, 0, [9, 9])];
        wave_vertices(&wave, &src, &mut dst);
        assert_eq!(dst[0].texture, [-32764, 32761]);
    }

    #[test]
    fn a_flat_wave_without_height_stops_at_zero_by_zero() {
        install_test_sine_table();
        let wave = WaveEffect {
            base_height: 7.0,
            ..WaveEffect::default()
        };
        // amplitude 0 and span 0: height 0, 0 / 0.
        let src = [at(0, 0, 255, [0, 0])];
        let mut dst = [at(0, 0, 0, [1, 1])];
        let stop = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            wave_vertices(&wave, &src, &mut dst);
        }));
        assert!(stop.is_err());
        // The height was stored before the division; the colour and the texture were not.
        assert_eq!((dst[0].position[1], dst[0].texture), (7, [1, 1]));
    }

    #[test]
    fn the_init_takes_the_bounds_and_the_strength_from_the_id() {
        install_test_sine_table();
        let mut world = TestWorld {
            bounds: (ShortVec3::new(-10, 4, 6), ShortVec3::new(20, 14, 30)),
            ..TestWorld::default()
        };
        let mut wave = WaveEffect {
            strength: 9.0,
            phase_x: 9.0,
            phase_z: 9.0,
            texture_offset: [9, 9],
            time: 9.0,
            ..WaveEffect::default()
        };
        init_wave(&mut world, &mut wave, 3, MeshGroupsRef(1), 2);
        assert_eq!(
            wave,
            WaveEffect {
                strength: 3.0 * 0.1,
                phase_x: 0.0,
                phase_z: 0.0,
                base_height: 9.0,
                origin_x: -10.0,
                origin_z: 6.0,
                amplitude: 2.5,
                span: 5.0,
                texture_offset: [0, 0],
                time: 0.0,
            }
        );
        for (id, strength) in [(0, 0.0), (10, 10.0 * 0.1), (11, 1.0), (-1, 1.0), (99, 1.0)] {
            init_wave(&mut world, &mut wave, id, MeshGroupsRef(1), 2);
            assert_eq!(wave.strength, strength, "{id}");
        }
    }

    #[test]
    fn the_update_advances_the_time_and_the_phases() {
        install_test_sine_table();
        let mut world = TestWorld {
            frame: 0.5,
            ..TestWorld::default()
        };
        let mut wave = WaveEffect {
            strength: 2.0,
            phase_x: 1.0,
            phase_z: 2.0,
            time: 3.0,
            ..WaveEffect::default()
        };
        update_wave(&mut world, &mut wave, MeshGroupsRef(5), 6);
        assert_eq!(wave.time, 3.5);
        assert_eq!(wave.phase_x, 1.0 + 0.5 * 2.0 * 3.0);
        assert_eq!(wave.phase_z, 2.0 + 0.5 * (2.0 + 0.01) * 3.0);
        assert_eq!(wave.texture_offset, texture_shift_at(3.5));
        assert_eq!((world.kernels, world.targets), (vec!["wave"], vec![(5, 6)]));
    }
}
