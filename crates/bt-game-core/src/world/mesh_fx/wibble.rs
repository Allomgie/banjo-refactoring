//! `world::mesh_fx::wibble` (TU `id/wibble.c`; wave 4d, unit `l6/water`): the wibble of a map mesh, a radial ripple that moves
//! the heights of the vertices, modulates their brightness and shifts their texture. The settings row comes from the mesh id; the
//! environments (Dippy's pool, the lake, the toxic pools) add a height offset.
//!
//! | Original | Rust |
//! |---|---|
//! | `func_80800324_idwibble`, `func_80800000_vpwibble` | [`WibbleSettingsTable::find`] |
//! | `func_80800000_idwibble`, `func_808003F0_vpwibble` | [`ripple_at`] |
//! | `idwibble_entrypoint_0` (kernel, over a run of vertices) | [`wibble_vertices`] |
//! | `idwibble_entrypoint_1` (release hook, an empty function) | `light::release_nothing` (unit `l6/light`, G7) |
//! | `idwibble_entrypoint_2` | [`init_wibble`] |
//! | `idwibble_entrypoint_3` | [`update_wibble`] |
//! | `idwibble_entrypoint_4` | [`update_wibble_unculled`] |
//! | `idwibble_entrypoint_5` | [`WibbleEffect::set_height_offset`] |
//!
//! `func_80800000_vpwibble` and `func_808003F0_vpwibble` (`vp/wibble.c`) are byte-identical copies of the first two over their own
//! table (G5): the wave is vp's [`VertexWibbleWave`] (the same +0..+0x33 bytes, on main since vp), the row vp's
//! [`WibblePreset`], the ripple vp's [`WibbleRipple`]; the table is [`WibbleSettingsTable`]. The derivation of the wave and the
//! kernel stay separate in the two units (the copies differ: the guard against a zero amplitude, the test of the shade flag,
//! the lists the kernel works on). The plan's names `shades`/`shifts_texture` are vp's `shades`/`wobbles`.
//!
//! Original globals: `D_80800770_idwibble` (six rows of 16 bytes: initialised data, ROM content) is
//! [`WibbleSettingsTable`], read through [`LeafEffectsWorld::wibble_settings`]; no value of it is written here.
//!
//! # Equivalence decisions
//!
//! - **The wave's flags are `bool`s** (O1): the init writes only 0 and 1. The shade flag is tested with `== 1` and the texture
//!   flag with "nonzero" in the original; the two agree for such bytes.
//! - **The height mode is an enum** (O2): the init writes only 0, 1 and 2.
//! - **The copies of the bounds** the update makes (`func_800EE7F8` into two locals, then the height offset added to their
//!   heights) feed nothing: the visibility test gets the wave's own bounds, unmodified (see the glitch candidate below).
//! - **The unculled update has no caller in the game** and passes the state to the kernel as the culled one does (the
//!   wibble itself).
//! - **The ripple is returned** (O6): the original writes the texture shift through a pointer, only for a wave that shifts
//!   its texture, and the caller reads it only then.
//!
//! # Glitch candidates (DEVIATIONS §1)
//!
//! - **The height offset does not move the tested box** (`idwibble_entrypoint_3`, a bug reproduced): the update adds the height
//!   offset to copies of the bounds and then tests the original bounds, so a wibble whose water the environments raise or
//!   lower (Dippy's pool, the lake, the toxic pools) is culled by the box it had before. The port tests the unmodified bounds.

use super::MeshEffectHost;
use super::registry::LeafKernel;
use super::vp::truncate_to_i16;
use super::vp::wibble::{VertexWibbleWave, WibbleDisplacement, WibblePreset, WibbleRipple};
use super::water::LeafEffectsWorld;
use crate::actors::framework::world::MeshGroupsRef;
use bt_assets::model::N64Vertex;
use bt_core::math::float::truncate_to_i32;
use bt_core::math::trig::{normalize_radians, sin_cos_radians};
use bt_core::math::vec3::{Vec3, length};

/// How many rows the table of settings has.
pub const WIBBLE_ROWS: usize = 6;

/// The six rows of settings (`D_80800770_idwibble`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct WibbleSettingsTable {
    /// The rows, in the table's order.
    pub rows: [WibblePreset; WIBBLE_ROWS],
}

impl WibbleSettingsTable {
    /// F1. `func_80800324_idwibble`, `func_80800000_vpwibble`: the row for a mesh id: the one whose id is the mesh id rounded down
    /// to the hundred, or the first row.
    #[doc(alias = "func_80800324_idwibble")]
    #[doc(alias = "func_80800000_vpwibble")]
    pub fn find(&self, id: i32) -> &WibblePreset {
        let rounded = id - id % 100;
        self.rows
            .iter()
            .find(|row| i32::from(row.id) == rounded)
            .unwrap_or(&self.rows[0])
    }
}

/// F2. `func_80800000_idwibble`, `func_808003F0_vpwibble`: the ripple of a wave at a position: the height is the amplitude times
/// the sine of the distance from the origin (less the phase) in wave numbers; for a wave that wobbles, the shift is the
/// distance's direction times the cosine's share.
///
/// # Panics
///
/// Where the console stops: at the sine of an angle whose turns do not fit an `i32` ([`sin_cos_radians`]).
#[doc(alias = "func_80800000_idwibble")]
#[doc(alias = "func_808003F0_vpwibble")]
pub fn ripple_at(wave: &VertexWibbleWave, position: &[i16; 3]) -> WibbleRipple {
    let at = Vec3 {
        x: f32::from(position[0]),
        y: f32::from(position[1]),
        z: f32::from(position[2]),
    };
    let distance = length(&at);
    let angle = normalize_radians((distance - wave.phase) * wave.wave_number);
    let sin_cos = sin_cos_radians(angle);
    let mut ripple = WibbleRipple {
        height: f32::from(wave.amplitude) * sin_cos.sin,
        uv: [0.0, 0.0],
    };
    if wave.wobbles {
        let length_of_shift = wave.wave_number * (f32::from(wave.amplitude) * sin_cos.cos);
        if distance > 0.0001 {
            let scale = length_of_shift / distance;
            ripple.uv = [at.x * scale, at.z * scale];
        } else {
            ripple.uv = [at.x * length_of_shift, at.z * length_of_shift];
        }
    }
    ripple
}

/// The state of a wibble (0x38 bytes: the wave, the height offset and the flag).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct WibbleEffect {
    /// The wave (+0 to +0x33).
    pub wave: VertexWibbleWave,
    /// What the environments add to the wave's height (+0x34).
    pub height_offset: i16,
    /// Whether the update runs without the visibility test (+0x37): set unless the host is a map model or a map section.
    pub always_on: bool,
}

impl WibbleEffect {
    /// F14. `idwibble_entrypoint_5`: sets the height offset the environments give (Dippy's pool, the lake, the toxic pools).
    #[doc(alias = "idwibble_entrypoint_5")]
    pub fn set_height_offset(&mut self, offset: i16) {
        self.height_offset = offset;
    }
}

/// F10. `idwibble_entrypoint_0`: the kernel for a run of vertices: the height by the wave's mode (the middle or the vertex's own
/// height, plus the ripple, plus the offset), the colour scaled by the brightness for a wave that shades, and the texture
/// coordinates shifted for one that shifts its texture; each vertex in that order.
///
/// # Panics
///
/// `src` and `dst` have the same length. At a float conversion where the console stops ([`truncate_to_i32`]), with the vertices
/// before the one it stops at and its earlier fields stored.
#[doc(alias = "idwibble_entrypoint_0")]
pub fn wibble_vertices(wibble: &WibbleEffect, src: &[N64Vertex], dst: &mut [N64Vertex]) {
    assert_eq!(src.len(), dst.len(), "wibble: a run of two lengths");
    let wave = &wibble.wave;
    for (input, output) in src.iter().zip(dst.iter_mut()) {
        let ripple = ripple_at(wave, &input.position);
        match wave.displacement {
            WibbleDisplacement::Centered => {
                output.position[1] = truncate_to_i16(
                    f32::from(wibble.height_offset) + (f32::from(wave.center) + ripple.height),
                );
            }
            WibbleDisplacement::Relative => {
                output.position[1] = truncate_to_i16(
                    f32::from(wibble.height_offset)
                        + (f32::from(input.position[1]) + ripple.height),
                );
            }
            WibbleDisplacement::None => {}
        }
        if wave.shades {
            let brightness =
                truncate_to_i32(ripple.height * wave.shade_scale + f32::from(wave.shade_base));
            for channel in 0..3 {
                output.color[channel] =
                    (i32::from(input.color[channel]).wrapping_mul(brightness) >> 8) as u8;
            }
        }
        if wave.wobbles {
            for axis in 0..2 {
                output.texture[axis] = truncate_to_i16(
                    f32::from(input.texture[axis]) + wave.uv_scale * ripple.uv[axis],
                );
            }
        }
    }
}

/// F11. `idwibble_entrypoint_2`: starts the wibble from the mesh group's bounds and the settings row of the mesh id. The wave is
/// the row's: the amplitude from its height (a fixed one, one added to the vertices' own, or half the mesh's height; a zero
/// amplitude becomes 1), the brightness scale, the wave number and the speed. The update runs without the visibility test unless
/// the host is a map model or a map section.
///
/// # Panics
///
/// At a float conversion where the console stops ([`truncate_to_i32`]). The wave number of a row of wavelength 0 is an
/// infinity, not a stop.
#[doc(alias = "idwibble_entrypoint_2")]
pub fn init_wibble<W: LeafEffectsWorld>(
    world: &mut W,
    wibble: &mut WibbleEffect,
    mesh_id: i32,
    groups: MeshGroupsRef,
    mesh: i16,
    host: MeshEffectHost,
) {
    let settings = *world.wibble_settings().find(mesh_id);
    let local_id = mesh_id % 100;
    let (low, high) = world.mesh_group_bounds(groups, mesh);
    let wave = &mut wibble.wave;
    wave.center = ((i32::from(low.y) + i32::from(high.y)) / 2) as i16;
    wave.min = [f32::from(low.x), f32::from(low.y), f32::from(low.z)];
    wave.max = [f32::from(high.x), f32::from(high.y), f32::from(high.z)];
    wave.uv_scale = (i32::from(settings.wobble) << 6) as f32;
    wave.wobbles = settings.wobble != 0;
    let height = settings.height;
    if height < 0.0 {
        wave.amplitude = truncate_to_i16(-height);
        wave.displacement = WibbleDisplacement::Relative;
    } else if height > 0.0 {
        wave.displacement = WibbleDisplacement::None;
        wave.amplitude = truncate_to_i16(height);
    } else {
        wave.displacement = WibbleDisplacement::Centered;
        wave.amplitude = truncate_to_i16((wave.max[1] - wave.min[1]) * 0.5);
    }
    let mut amplitude = f32::from(wave.amplitude);
    if amplitude == 0.0 {
        wave.amplitude = 1;
        amplitude = f32::from(wave.amplitude);
    }
    wave.shade_scale = f32::from(settings.shade) / amplitude;
    wave.shade_base = (255 - i32::from(settings.shade)) as u8;
    wave.shades = settings.shade != 0;
    wave.phase = 0.0;
    wave.wave_number = std::f32::consts::TAU / settings.wavelength;
    let speed = settings.speed;
    wave.speed = if speed < 0.0 {
        -speed
    } else {
        local_id as f32 * speed
    };
    wibble.height_offset = 0;
    wibble.always_on = host != MeshEffectHost::MAP_MODEL && host != MeshEffectHost::MAP_SECTION;
}

/// F12. `idwibble_entrypoint_3`: the frame's update: the phase moves on, and the kernel runs over the mesh group, unless the
/// wibble is not always on and its bounds are out of view.
#[doc(alias = "idwibble_entrypoint_3")]
pub fn update_wibble<W: LeafEffectsWorld>(
    world: &mut W,
    wibble: &mut WibbleEffect,
    groups: MeshGroupsRef,
    mesh: i16,
) {
    wibble.wave.phase += world.frame_time() * wibble.wave.speed;
    let corner = |c: &[f32; 3]| Vec3 {
        x: c[0],
        y: c[1],
        z: c[2],
    };
    if wibble.always_on
        || world.box_is_visible(&corner(&wibble.wave.min), &corner(&wibble.wave.max))
    {
        world.run_leaf_kernel(groups, mesh, LeafKernel::WibbleRun(wibble));
    }
}

/// F13. `idwibble_entrypoint_4`: the update without the visibility test. No caller in the game (decomp dd255b2).
#[doc(alias = "idwibble_entrypoint_4")]
pub fn update_wibble_unculled<W: LeafEffectsWorld>(
    world: &mut W,
    wibble: &mut WibbleEffect,
    groups: MeshGroupsRef,
    mesh: i16,
) {
    wibble.wave.phase += world.frame_time() * wibble.wave.speed;
    world.run_leaf_kernel(groups, mesh, LeafKernel::WibbleRun(wibble));
}

#[cfg(test)]
mod tests {
    use super::super::water::test_support::{TestWorld, install_test_sine_table};
    use super::*;
    use bt_core::math::vec3::ShortVec3;

    fn row(id: i16, wavelength: f32) -> WibblePreset {
        WibblePreset {
            wavelength,
            id,
            ..WibblePreset::default()
        }
    }

    fn table() -> WibbleSettingsTable {
        let mut table = WibbleSettingsTable::default();
        for (i, id) in [
            (0, 1200),
            (1, 1300),
            (2, 1400),
            (3, 1500),
            (4, 1600),
            (5, 2100),
        ] {
            table.rows[i] = row(id, 10.0 + i as f32);
        }
        table
    }

    fn vertex(position: [i16; 3], color: u8, texture: [i16; 2]) -> N64Vertex {
        let mut vertex = N64Vertex::from_bytes(&[0; 16]);
        vertex.position = position;
        vertex.color = [color, color, color, 9];
        vertex.texture = texture;
        vertex
    }

    #[test]
    fn the_lookup_rounds_the_id_down_to_the_hundred_and_defaults_to_the_first_row() {
        install_test_sine_table();
        let table = table();
        assert_eq!(table.find(1300).id, 1300);
        assert_eq!(table.find(1399).id, 1300);
        assert_eq!(table.find(1456).id, 1400);
        assert_eq!(table.find(2150).id, 2100);
        assert_eq!(table.find(1600).wavelength, 14.0);
        // No such row: the first.
        assert_eq!(table.find(1700).id, 1200);
        assert_eq!(table.find(0).id, 1200);
        assert_eq!(table.find(1250).id, 1200);
        assert_eq!(table.find(-5).id, 1200);
    }

    fn rippled(wobbles: bool) -> VertexWibbleWave {
        VertexWibbleWave {
            amplitude: 10,
            wave_number: 1.0,
            phase: 0.0,
            wobbles,
            ..VertexWibbleWave::default()
        }
    }

    #[test]
    fn the_ripple_is_the_amplitude_times_the_sine_of_the_distance() {
        install_test_sine_table();
        // The distance of (3, 12, 4) is 13; 13 rad = 0.4336 after the turns: sin = 0.4202, cos = 0.9074.
        let ripple = ripple_at(&rippled(false), &[3, 12, 4]);
        assert!((ripple.height - 4.202).abs() < 0.01, "{}", ripple.height);
        assert_eq!(ripple.uv, [0.0, 0.0]);
        // The phase moves the wave back: 13 - 13 = 0.
        let still = VertexWibbleWave {
            phase: 13.0,
            ..rippled(false)
        };
        assert!(ripple_at(&still, &[3, 12, 4]).height.abs() < 0.001);
        // The wave number scales the distance: 13 * 0.5 = 6.5 rad = 0.2168: sin = 0.2151.
        let slow = VertexWibbleWave {
            wave_number: 0.5,
            ..rippled(false)
        };
        assert!((ripple_at(&slow, &[3, 12, 4]).height - 2.151).abs() < 0.01);
    }

    #[test]
    fn a_distance_of_one_and_a_bit_still_divides_the_shift_by_it() {
        install_test_sine_table();
        // At (1, 1, 0) the distance is the square root of 2, above the near limit: the shift is spread over it.
        let wave = rippled(true);
        let distance = 2.0_f32.sqrt();
        let angle = normalize_radians((distance - wave.phase) * wave.wave_number);
        let length_of_shift =
            wave.wave_number * (f32::from(wave.amplitude) * sin_cos_radians(angle).cos);
        let ripple = ripple_at(&wave, &[1, 1, 0]);
        let expected = length_of_shift / distance;
        assert!(
            (ripple.uv[0] - expected).abs() < 0.001 * expected.abs().max(1.0),
            "{} {expected}",
            ripple.uv[0]
        );
        assert_eq!(ripple.uv[1], 0.0);
    }

    #[test]
    fn the_uv_points_away_from_the_centre() {
        install_test_sine_table();
        let ripple = ripple_at(&rippled(true), &[3, 12, 4]);
        // The length: wave number * (amplitude * cos) = 9.074, over the distance 13, times x and z.
        let scale = 9.074 / 13.0;
        assert!((ripple.uv[0] - 3.0 * scale).abs() < 0.01);
        assert!((ripple.uv[1] - 4.0 * scale).abs() < 0.01);
        // The height does not depend on the flag.
        assert_eq!(
            ripple.height,
            ripple_at(&rippled(false), &[3, 12, 4]).height
        );
        // At the centre the direction is the position itself, which is zero.
        let centre = ripple_at(&rippled(true), &[0, 0, 0]);
        assert_eq!(centre.uv, [0.0, 0.0]);
        // A vertical offset only counts for the distance.
        let high = ripple_at(&rippled(true), &[0, 5, 0]);
        assert_eq!(high.uv, [0.0, 0.0]);
    }

    #[test]
    fn the_displacement_chooses_what_the_ripple_is_added_to() {
        install_test_sine_table();
        let src = [vertex([3, 7, 4], 0, [0, 0])];
        let mut wibble = WibbleEffect {
            wave: VertexWibbleWave {
                center: 100,
                ..rippled(false)
            },
            height_offset: 5,
            ..WibbleEffect::default()
        };
        // The distance of (3, 7, 4) is 8.60 = 2.32 rad after... the ripple is 10 * sin(8.6023 - 2 pi) = 10 * 0.7339.
        let ripple = ripple_at(&wibble.wave, &[3, 7, 4]).height;
        assert!((ripple - 7.33).abs() < 0.05, "{ripple}");
        let kept = [vertex([0, 55, 0], 0, [0, 0])];
        let mut dst = kept;
        wibble_vertices(&wibble, &src, &mut dst);
        assert_eq!(dst[0].position[1], 55);
        wibble.wave.displacement = WibbleDisplacement::Centered;
        wibble_vertices(&wibble, &src, &mut dst);
        // 5 + (100 + 7.33) = 112.33.
        assert_eq!(dst[0].position, [0, 112, 0]);
        wibble.wave.displacement = WibbleDisplacement::Relative;
        wibble_vertices(&wibble, &src, &mut dst);
        // 5 + (7 + 7.33) = 19.33; x and z are not touched.
        assert_eq!(dst[0].position, [0, 19, 0]);
    }

    #[test]
    fn the_colour_is_scaled_by_the_brightness_for_a_wave_that_shades() {
        install_test_sine_table();
        let src = [vertex([3, 7, 4], 200, [0, 0])];
        let mut wibble = WibbleEffect {
            wave: VertexWibbleWave {
                shade_scale: 2.0,
                shade_base: 100,
                ..rippled(false)
            },
            ..WibbleEffect::default()
        };
        let mut dst = [vertex([0, 0, 0], 1, [0, 0])];
        wibble_vertices(&wibble, &src, &mut dst);
        // Not shading: the destination's colour stays.
        assert_eq!(dst[0].color, [1, 1, 1, 9]);
        wibble.wave.shades = true;
        wibble_vertices(&wibble, &src, &mut dst);
        // 7.33 * 2 + 100 = 114.66 -> 114; 200 * 114 >> 8 = 89.
        assert_eq!(dst[0].color, [89, 89, 89, 9]);
        // A negative factor: 7.33 * -20 + 100 = -46.6 -> -46; 200 * -46 >> 8 = -36 (rounded down) -> 220.
        wibble.wave.shade_scale = -20.0;
        wibble_vertices(&wibble, &src, &mut dst);
        assert_eq!(dst[0].color[0], 220);
    }

    #[test]
    fn the_texture_moves_by_the_scale_times_the_shift_for_a_wave_that_shifts_it() {
        install_test_sine_table();
        let src = [vertex([3, 12, 4], 0, [100, -100])];
        let mut wibble = WibbleEffect {
            wave: VertexWibbleWave {
                uv_scale: 64.0,
                ..rippled(true)
            },
            ..WibbleEffect::default()
        };
        let mut dst = [vertex([0, 0, 0], 0, [7, 7])];
        wibble_vertices(&wibble, &src, &mut dst);
        let shift = ripple_at(&wibble.wave, &[3, 12, 4]).uv;
        let expected = [
            truncate_to_i16(100.0 + 64.0 * shift[0]),
            truncate_to_i16(-100.0 + 64.0 * shift[1]),
        ];
        assert_eq!(dst[0].texture, expected);
        assert_ne!(expected, [100, -100]);
        wibble.wave.wobbles = false;
        let mut dst = [vertex([0, 0, 0], 0, [7, 7])];
        wibble_vertices(&wibble, &src, &mut dst);
        assert_eq!(dst[0].texture, [7, 7]);
    }

    fn init_world(row: WibblePreset) -> TestWorld {
        let mut world = TestWorld {
            bounds: (ShortVec3::new(-20, 10, 0), ShortVec3::new(20, 31, 5)),
            ..TestWorld::default()
        };
        world.table.rows[0] = row;
        world.table.rows[1] = WibblePreset { id: 1300, ..row };
        world
    }

    fn settings() -> WibblePreset {
        WibblePreset {
            wavelength: 8.0,
            height: 6.9,
            speed: 0.5,
            shade: 100,
            wobble: 3,
            id: 1200,
        }
    }

    #[test]
    fn the_init_derives_the_wave_from_the_row_and_the_bounds() {
        install_test_sine_table();
        let mut world = init_world(settings());
        let mut wibble = WibbleEffect {
            height_offset: 9,
            ..WibbleEffect::default()
        };
        init_wibble(
            &mut world,
            &mut wibble,
            1234,
            MeshGroupsRef(1),
            2,
            MeshEffectHost(4),
        );
        let wave = &wibble.wave;
        assert_eq!(wave.min, [-20.0, 10.0, 0.0]);
        assert_eq!(wave.max, [20.0, 31.0, 5.0]);
        assert_eq!(wave.center, 20);
        assert_eq!(wave.uv_scale, 192.0);
        assert!(wave.wobbles);
        assert_eq!(
            (wave.displacement, wave.amplitude),
            (WibbleDisplacement::None, 6)
        );
        assert_eq!(wave.shade_scale, 100.0 / 6.0);
        assert_eq!(wave.shade_base, 155);
        assert!(wave.shades);
        assert_eq!(wave.phase, 0.0);
        assert_eq!(wave.wave_number, std::f32::consts::TAU / 8.0);
        // The id 1234: the remainder 34 times the speed.
        assert_eq!(wave.speed, 34.0 * 0.5);
        assert_eq!(wibble.height_offset, 0);
        assert!(wibble.always_on);
    }

    #[test]
    fn a_negative_height_adds_to_the_vertices_and_zero_takes_half_the_mesh() {
        install_test_sine_table();
        let mut wibble = WibbleEffect::default();
        let mut world = init_world(WibblePreset {
            height: -4.5,
            ..settings()
        });
        init_wibble(
            &mut world,
            &mut wibble,
            1200,
            MeshGroupsRef(1),
            2,
            MeshEffectHost(4),
        );
        assert_eq!(
            (wibble.wave.displacement, wibble.wave.amplitude),
            (WibbleDisplacement::Relative, 4)
        );
        let mut world = init_world(WibblePreset {
            height: 0.0,
            ..settings()
        });
        init_wibble(
            &mut world,
            &mut wibble,
            1200,
            MeshGroupsRef(1),
            2,
            MeshEffectHost(4),
        );
        // Half of 31 - 10.
        assert_eq!(
            (wibble.wave.displacement, wibble.wave.amplitude),
            (WibbleDisplacement::Centered, 10)
        );
    }

    #[test]
    fn a_zero_amplitude_becomes_one() {
        install_test_sine_table();
        let mut wibble = WibbleEffect::default();
        let mut world = init_world(WibblePreset {
            height: 0.4,
            shade: 50,
            ..settings()
        });
        init_wibble(
            &mut world,
            &mut wibble,
            1200,
            MeshGroupsRef(1),
            2,
            MeshEffectHost(4),
        );
        assert_eq!(wibble.wave.amplitude, 1);
        assert_eq!(wibble.wave.shade_scale, 50.0);
        // A flat mesh with the height 0: the half of nothing is 0, then 1.
        world.bounds = (ShortVec3::new(0, 4, 0), ShortVec3::new(0, 4, 0));
        world.table.rows[0].height = 0.0;
        init_wibble(
            &mut world,
            &mut wibble,
            1200,
            MeshGroupsRef(1),
            2,
            MeshEffectHost(4),
        );
        assert_eq!((wibble.wave.amplitude, wibble.wave.center), (1, 4));
    }

    #[test]
    fn the_speed_is_fixed_when_negative() {
        install_test_sine_table();
        let mut wibble = WibbleEffect::default();
        let mut world = init_world(WibblePreset {
            speed: -3.0,
            ..settings()
        });
        init_wibble(
            &mut world,
            &mut wibble,
            1250,
            MeshGroupsRef(1),
            2,
            MeshEffectHost(4),
        );
        assert_eq!(wibble.wave.speed, 3.0);
        world.table.rows[0].speed = 0.0;
        init_wibble(
            &mut world,
            &mut wibble,
            1250,
            MeshGroupsRef(1),
            2,
            MeshEffectHost(4),
        );
        assert_eq!(wibble.wave.speed, 0.0);
    }

    #[test]
    fn no_brightness_and_no_uv_switch_those_off() {
        install_test_sine_table();
        let mut wibble = WibbleEffect::default();
        wibble.wave.shades = true;
        wibble.wave.wobbles = true;
        let mut world = init_world(WibblePreset {
            shade: 0,
            wobble: 0,
            ..settings()
        });
        init_wibble(
            &mut world,
            &mut wibble,
            1200,
            MeshGroupsRef(1),
            2,
            MeshEffectHost(4),
        );
        assert!(!wibble.wave.shades);
        assert!(!wibble.wave.wobbles);
        assert_eq!((wibble.wave.shade_base, wibble.wave.uv_scale), (255, 0.0));
    }

    #[test]
    fn only_the_hosts_that_are_maps_are_culled() {
        install_test_sine_table();
        let mut wibble = WibbleEffect::default();
        let mut world = init_world(settings());
        for (host, always_on) in [(0, true), (1, false), (2, false), (3, true), (4, true)] {
            init_wibble(
                &mut world,
                &mut wibble,
                1200,
                MeshGroupsRef(1),
                2,
                MeshEffectHost(host),
            );
            assert_eq!(wibble.always_on, always_on, "{host}");
        }
    }

    fn moving() -> WibbleEffect {
        WibbleEffect {
            wave: VertexWibbleWave {
                phase: 1.0,
                speed: 4.0,
                min: [1.0, 2.0, 3.0],
                max: [4.0, 5.0, 6.0],
                ..VertexWibbleWave::default()
            },
            ..WibbleEffect::default()
        }
    }

    #[test]
    fn the_update_moves_the_phase_and_runs_the_kernel_if_always_on() {
        install_test_sine_table();
        let mut world = TestWorld {
            frame: 0.5,
            ..TestWorld::default()
        };
        let mut wibble = WibbleEffect {
            always_on: true,
            ..moving()
        };
        update_wibble(&mut world, &mut wibble, MeshGroupsRef(8), 9);
        assert_eq!(wibble.wave.phase, 3.0);
        assert_eq!(
            (world.kernels.clone(), world.targets.clone()),
            (vec!["wibble"], vec![(8, 9)])
        );
        // Always on: no visibility test.
        assert!(world.boxes.is_empty());
    }

    #[test]
    fn the_update_tests_the_wibbles_box_unless_always_on() {
        install_test_sine_table();
        let mut world = TestWorld {
            frame: 0.5,
            visible: false,
            ..TestWorld::default()
        };
        let mut wibble = moving();
        update_wibble(&mut world, &mut wibble, MeshGroupsRef(8), 9);
        assert_eq!(wibble.wave.phase, 3.0);
        assert!(world.kernels.is_empty());
        assert_eq!(
            world.boxes,
            vec![(
                Vec3 {
                    x: 1.0,
                    y: 2.0,
                    z: 3.0
                },
                Vec3 {
                    x: 4.0,
                    y: 5.0,
                    z: 6.0
                }
            )]
        );
        world.visible = true;
        update_wibble(&mut world, &mut wibble, MeshGroupsRef(8), 9);
        assert_eq!(world.kernels, vec!["wibble"]);
    }

    #[test]
    fn the_unculled_update_always_runs_the_kernel() {
        install_test_sine_table();
        let mut world = TestWorld {
            frame: 0.25,
            visible: false,
            ..TestWorld::default()
        };
        let mut wibble = moving();
        update_wibble_unculled(&mut world, &mut wibble, MeshGroupsRef(2), 3);
        assert_eq!(wibble.wave.phase, 2.0);
        assert_eq!(
            (world.kernels, world.targets, world.boxes.len()),
            (vec!["wibble"], vec![(2, 3)], 0)
        );
    }

    #[test]
    fn the_height_offset_is_stored() {
        install_test_sine_table();
        let mut wibble = WibbleEffect::default();
        wibble.set_height_offset(-300);
        assert_eq!(wibble.height_offset, -300);
    }
}
