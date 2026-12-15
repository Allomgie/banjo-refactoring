//! `world::mesh_fx::water` (TU `id/water.c`; wave 4d, unit `l6/water`): the water surface of a map mesh. It bobs the mesh up and
//! down, drifts the texture and can raise its level over a duration; the level is also the floor for particles.
//!
//! | Original | Rust |
//! |---|---|
//! | `idwater_entrypoint_0` (per vertex kernel) | [`shift_water_vertex`] |
//! | `idwater_entrypoint_1` | [`WaterEffect::height`] |
//! | `idwater_entrypoint_2` (release hook, an empty function) | `light::release_nothing` (unit `l6/light`, G7) |
//! | `idwater_entrypoint_3` | [`init_water`] |
//! | `idwater_entrypoint_4` | [`update_water`] |
//!
//! The texture drift (the block the water and the wave repeat, H1) is `texture_shift_at` (crate-private); `wave` calls it too.
//!
//! This module also declares what the four leaves of the unit (`water`, `wave`, `wibble`, `flame`) need of the engine: the
//! narrow trait [`LeafEffectsWorld`] (the frame time, the secondary random stream, the bounds and the vertex count of a
//! mesh group, the box test and the run of a vertex kernel over a mesh group) and the kernels it runs ([`LeafKernel`]); the
//! plan's `ModelRenderWorld::run_leaf_kernel` (T8) is this trait's method, as a narrow trait of its own (a method on the widely
//! implemented `ModelRenderWorld` would reach every implementation of it).
//!
//! Original globals: the effect's data is the 0x20 bytes of [`WaterEffect`] (the rise's fields are written by nothing in the
//! game but its init, which zeroes them; the oracle sets them, so they stay).
//!
//! # Equivalence decisions
//!
//! - **The rounding of the shifts and of the height** is "half away from zero" by adding or subtracting a half before the
//!   truncating conversion to `i16` (a conversion to a 32-bit integer, then the low 16 bits), as the original does; the
//!   conversion stops (a panic that starts with [`bt_core::math::float::FLOAT_TRAP`]) for a value outside the 32-bit range,
//!   with the time, the rise's fields and the shift already stored.
//! - **The vertex kernel adds in 16 bits** (`wrapping_add`).

use super::registry::LeafKernel;
use super::vp::truncate_to_i16;
use super::wibble::WibbleSettingsTable;
use crate::actors::framework::world::MeshGroupsRef;
use bt_assets::model::N64Vertex;
use bt_core::math::float::float_trap;
use bt_core::math::trig::{cos_degrees, sin_degrees};
use bt_core::math::vec3::{ShortVec3, Vec3};

/// The water's state (the 0x20 bytes of `WaterState`/`WaterEffectState`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct WaterEffect {
    /// The texture's drift along S and T, in 16 bits (+0, +2).
    pub texture_offset: [i16; 2],
    /// The effect's time (+4).
    pub time: f32,
    /// The height of the bobbing (+8): the effect's local id.
    pub amplitude: f32,
    /// The level the rise starts from (+0xC).
    pub rise_from: i16,
    /// The level the rise ends at (+0xE).
    pub rise_to: i16,
    /// The water's current height (+0x10): the vertex kernel adds it, the particles read it ([`WaterEffect::height`]).
    pub height: i16,
    /// How far the rise is (+0x14), in seconds.
    pub rise_time: f32,
    /// How far it was the frame before (+0x18).
    pub rise_previous: f32,
    /// The rise's duration (+0x1C); the game never sets it, its init writes 0.
    pub rise_duration: f32,
}

/// What the four leaves of the unit `l6/water` need of the engine.
pub trait LeafEffectsWorld {
    /// The time step of the frame (`func_800D8FF8`).
    fn frame_time(&self) -> f32;
    /// A float between `low` and `high` from the secondary random stream (`func_800DC264`, `next_secondary_float_in`).
    fn secondary_float_in(&mut self, low: f32, high: f32) -> f32;
    /// Runs a kernel over the vertices of a mesh group (`_glid_entrypoint_0` for the kernels that take a run,
    /// `_glid_entrypoint_2` for the ones that take a vertex).
    fn run_leaf_kernel(&mut self, groups: MeshGroupsRef, mesh: i16, kernel: LeafKernel<'_>);
    /// The table of wibble settings (`D_80800770_idwibble`, ROM content).
    fn wibble_settings(&self) -> &WibbleSettingsTable;
    /// The lowest and the highest corner of a mesh group's bounds (`_glidmake_entrypoint_2`).
    fn mesh_group_bounds(&mut self, groups: MeshGroupsRef, mesh: i16) -> (ShortVec3, ShortVec3);
    /// The number of vertices of a mesh group (`_glidmake_entrypoint_3`).
    fn mesh_group_vertex_count(&mut self, groups: MeshGroupsRef, mesh: i16) -> i16;
    /// Whether the box with these corners is in view (`func_800E3DC0`, `box_is_visible`).
    fn box_is_visible(&mut self, low: &Vec3, high: &Vec3) -> bool;
}

/// F3. `idwater_entrypoint_0`: the kernel for one vertex: the water's height is added to the height and the texture's drift
/// to the texture coordinates (in 16 bits); the other fields stay as the destination has them.
#[doc(alias = "idwater_entrypoint_0")]
pub fn shift_water_vertex(water: &WaterEffect, src: &N64Vertex, dst: &mut N64Vertex) {
    dst.position[1] = water.height.wrapping_add(src.position[1]);
    dst.texture[0] = src.texture[0].wrapping_add(water.texture_offset[0]);
    dst.texture[1] = src.texture[1].wrapping_add(water.texture_offset[1]);
}

impl WaterEffect {
    /// F4. `idwater_entrypoint_1`: the water's current height (the floor of the particles that splash on it).
    #[doc(alias = "idwater_entrypoint_1")]
    pub fn height(&self) -> i16 {
        self.height
    }
}

/// F5. `idwater_entrypoint_3`: starts the water. The time is one draw from the secondary stream (0 to 1), the bobbing's height
/// the effect's id within its kind's range (0 to 99), every other field 0.
#[doc(alias = "idwater_entrypoint_3")]
pub fn init_water<W: LeafEffectsWorld>(world: &mut W, water: &mut WaterEffect, local_id: i32) {
    water.texture_offset = [0, 0];
    water.time = world.secondary_float_in(0.0, 1.0);
    water.amplitude = local_id as f32;
    water.rise_from = 0;
    water.rise_to = 0;
    water.height = 0;
    water.rise_time = 0.0;
    water.rise_previous = 0.0;
    water.rise_duration = 0.0;
}

/// A float stored into an `i16` after the added or subtracted half (the original's rounding away from zero).
pub(crate) fn round_away_to_i16(value: f32) -> i16 {
    if value >= 0.0 {
        truncate_to_i16(value + 0.5)
    } else {
        truncate_to_i16(value - 0.5)
    }
}

/// A division as the console does it: 0 by 0 is an invalid operation, where the console stops (a panic that starts with
/// [`bt_core::math::float::FLOAT_TRAP`]); any other division by 0 gives an infinity.
///
/// # Panics
///
/// For 0 / 0.
pub(crate) fn divide(dividend: f32, divisor: f32) -> f32 {
    if dividend == 0.0 && divisor == 0.0 {
        float_trap(format_args!("the division 0 / 0 is an invalid operation"));
    }
    dividend / divisor
}

/// H1. The drift of the texture at a time (S, then T), the block the water and the wave repeat.
///
/// # Panics
///
/// Never (the values are bounded by 200).
pub(crate) fn texture_shift_at(time: f32) -> [i16; 2] {
    let along =
        (150.0 * cos_degrees(time * 0.2 * 180.0) + sin_degrees(time * 0.08 * 180.0) * 100.0) * 0.8;
    let across =
        (50.0 * sin_degrees(time * 0.5 * 180.0) + cos_degrees(time * 0.22 * 180.0) * 100.0) * 0.8;
    [round_away_to_i16(along), round_away_to_i16(across)]
}

/// F6. `idwater_entrypoint_4`: the frame's update. The time moves on; the texture drifts; the rise moves on and the height is
/// the level of the rise plus the bobbing; then the kernel runs over the mesh group.
///
/// # Panics
///
/// At the conversion of the height where the console stops ([`bt_core::math::float::truncate_to_i32`]): the time, the texture's drift and the rise
/// are stored by then.
#[doc(alias = "idwater_entrypoint_4")]
pub fn update_water<W: LeafEffectsWorld>(
    world: &mut W,
    water: &mut WaterEffect,
    groups: MeshGroupsRef,
    mesh: i16,
) {
    let delta = world.frame_time();
    water.time += delta;
    water.texture_offset = texture_shift_at(water.time);
    let wave = cos_degrees(water.time * 0.5 * 180.0);
    let bob = sin_degrees(water.time * 0.11 * 180.0) * (water.amplitude * 0.25)
        + water.amplitude * 0.75 * wave;
    if water.rise_time < water.rise_duration {
        water.rise_previous = water.rise_time;
        water.rise_time += delta;
        if water.rise_duration < water.rise_time {
            water.rise_time = water.rise_duration;
        }
    }
    let mut level = if water.rise_time < water.rise_duration {
        f32::from(water.rise_from)
            + water.rise_time / water.rise_duration
                * (i32::from(water.rise_to) - i32::from(water.rise_from)) as f32
    } else {
        f32::from(water.rise_to)
    };
    level += bob;
    water.height = round_away_to_i16(level);
    world.run_leaf_kernel(groups, mesh, LeafKernel::WaterShift(water));
}

/// A small world for the unit tests of the four leaves: the frame time, the draws, the bounds and the settings are the test's;
/// what the effects ask of it is recorded.
#[cfg(test)]
pub(crate) mod test_support {
    use super::*;
    use crate::world::mesh_fx::flame::insert_sorted_x;

    /// Installs the sine table of the tests (`f32::sin`, the quarter points exact; not the game's table, D-18).
    pub fn install_test_sine_table() {
        use bt_core::math::trig::{SINE_TABLE_LEN, SineTable};
        let words: Vec<u32> = (0..SINE_TABLE_LEN)
            .map(|k| {
                let exact = match k {
                    0 | 1024 => Some(0.0),
                    512 => Some(1.0),
                    1536 => Some(-1.0),
                    _ => None,
                };
                exact
                    .unwrap_or_else(|| {
                        (k as f32 * std::f32::consts::TAU / SINE_TABLE_LEN as f32).sin()
                    })
                    .to_bits()
            })
            .collect();
        SineTable::from_words(&words).expect("2048 words").install();
    }

    /// The recording world.
    #[derive(Default)]
    pub struct TestWorld {
        pub frame: f32,
        /// The values the draws return, in order (the low end of the range once they run out).
        pub draws: Vec<f32>,
        /// The ranges asked of the draws.
        pub asked: Vec<(f32, f32)>,
        pub bounds: (ShortVec3, ShortVec3),
        pub vertex_count: i16,
        pub visible: bool,
        pub boxes: Vec<(Vec3, Vec3)>,
        pub table: WibbleSettingsTable,
        /// The x values the flame's gathering hands to its callback, one per vertex.
        pub gathered: Vec<i16>,
        /// What the kernel runs were, by name.
        pub kernels: Vec<&'static str>,
        /// The mesh and group of each kernel run.
        pub targets: Vec<(u32, i16)>,
    }

    impl LeafEffectsWorld for TestWorld {
        fn frame_time(&self) -> f32 {
            self.frame
        }

        fn secondary_float_in(&mut self, low: f32, high: f32) -> f32 {
            self.asked.push((low, high));
            if self.draws.is_empty() {
                low
            } else {
                self.draws.remove(0)
            }
        }

        fn run_leaf_kernel(&mut self, groups: MeshGroupsRef, mesh: i16, kernel: LeafKernel<'_>) {
            self.targets.push((groups.0, mesh));
            self.kernels.push(match kernel {
                LeafKernel::WaterShift(_) => "water",
                LeafKernel::WaveRun(_) => "wave",
                LeafKernel::WibbleRun(_) => "wibble",
                LeafKernel::FlameSway(_) => "flame",
                LeafKernel::FlameCollect { sorted, .. } => {
                    for &x in &self.gathered {
                        let mut vertex = N64Vertex::from_bytes(&[0; 16]);
                        vertex.position[0] = x;
                        insert_sorted_x(sorted, &vertex);
                    }
                    "collect"
                }
                // The twinkles' kernels have a world of their own (`twinkle::tests`).
                LeafKernel::TwinklePick(_)
                | LeafKernel::TwinkleGather(_)
                | LeafKernel::TwinkleWhiten(_)
                | LeafKernel::TwinkleShow(_)
                | LeafKernel::TwinkleColourPick(_)
                | LeafKernel::TwinkleColourPlace(_)
                | LeafKernel::TwinkleColourTint(_) => "twinkle",
                // The flashes' kernels have a world of their own (`flash::tests`).
                LeafKernel::FlashBrighten(..) | LeafKernel::FlashAlpha(_) => "flash",
                LeafKernel::LightScale(_)
                | LeafKernel::ScrollTexture(_)
                | LeafKernel::GlowScale(_)
                | LeafKernel::GlowAlpha(_) => "light",
            });
        }

        fn wibble_settings(&self) -> &WibbleSettingsTable {
            &self.table
        }

        fn mesh_group_bounds(&mut self, _: MeshGroupsRef, _: i16) -> (ShortVec3, ShortVec3) {
            self.bounds
        }

        fn mesh_group_vertex_count(&mut self, _: MeshGroupsRef, _: i16) -> i16 {
            self.vertex_count
        }

        fn box_is_visible(&mut self, low: &Vec3, high: &Vec3) -> bool {
            self.boxes.push((*low, *high));
            self.visible
        }
    }
}

#[cfg(test)]
mod tests {
    use super::test_support::{TestWorld, install_test_sine_table};
    use super::*;

    fn vertex(y: i16, s: i16, t: i16) -> N64Vertex {
        let mut vertex = N64Vertex::from_bytes(&[0; 16]);
        vertex.position[1] = y;
        vertex.texture = [s, t];
        vertex
    }

    #[test]
    fn the_kernel_adds_the_height_and_the_drift_in_16_bits() {
        install_test_sine_table();
        let water = WaterEffect {
            height: 10,
            texture_offset: [3, -4],
            ..WaterEffect::default()
        };
        let mut dst = vertex(77, 77, 77);
        dst.position[0] = 5;
        shift_water_vertex(&water, &vertex(100, 20, 30), &mut dst);
        assert_eq!((dst.position, dst.texture), ([5, 110, 0], [23, 26]));
        let wrapping = WaterEffect {
            height: 1,
            texture_offset: [1, 1],
            ..WaterEffect::default()
        };
        shift_water_vertex(&wrapping, &vertex(32767, 32767, -32768), &mut dst);
        assert_eq!((dst.position[1], dst.texture), (-32768, [-32768, -32767]));
    }

    #[test]
    fn the_height_is_the_stored_one() {
        install_test_sine_table();
        let water = WaterEffect {
            height: -12,
            rise_to: 99,
            ..WaterEffect::default()
        };
        assert_eq!(water.height(), -12);
    }

    #[test]
    fn the_init_draws_the_time_and_clears_the_rest() {
        install_test_sine_table();
        let mut world = TestWorld {
            draws: vec![0.25],
            ..TestWorld::default()
        };
        let mut water = WaterEffect {
            texture_offset: [1, 2],
            time: 9.0,
            amplitude: 9.0,
            rise_from: 3,
            rise_to: 4,
            height: 5,
            rise_time: 6.0,
            rise_previous: 7.0,
            rise_duration: 8.0,
        };
        init_water(&mut world, &mut water, 42);
        assert_eq!(world.asked, vec![(0.0, 1.0)]);
        assert_eq!(
            water,
            WaterEffect {
                time: 0.25,
                amplitude: 42.0,
                ..WaterEffect::default()
            }
        );
    }

    #[test]
    fn the_rounding_goes_away_from_zero() {
        install_test_sine_table();
        let cases = [
            (0.0, 0),
            (0.49, 0),
            (0.5, 1),
            (1.5, 2),
            (2.49, 2),
            (-0.49, 0),
            (-0.5, -1),
            (-1.5, -2),
            (-2.49, -2),
            (32767.0, 32767),
        ];
        for (value, rounded) in cases {
            assert_eq!(round_away_to_i16(value), rounded, "{value}");
        }
    }

    #[test]
    fn the_division_stops_at_zero_by_zero_only() {
        install_test_sine_table();
        assert_eq!(divide(1.0, 0.0), f32::INFINITY);
        assert_eq!(divide(-1.0, 0.0), f32::NEG_INFINITY);
        assert_eq!(divide(0.0, 2.0), 0.0);
        assert_eq!(divide(6.0, 3.0), 2.0);
        let stop = std::panic::catch_unwind(|| divide(0.0, 0.0)).unwrap_err();
        let message = stop
            .downcast_ref::<String>()
            .cloned()
            .or_else(|| stop.downcast_ref::<&str>().map(|s| (*s).to_owned()))
            .unwrap();
        assert!(
            message.starts_with(bt_core::math::float::FLOAT_TRAP),
            "{message}"
        );
    }

    #[test]
    fn the_drift_follows_the_two_waves() {
        install_test_sine_table();
        assert_eq!(texture_shift_at(0.0), [120, 80]);
        // t = 1: cos(36 deg) * 150 + sin(14.4 deg) * 100 = 121.35 + 24.87; sin(90 deg) * 50 + cos(39.6 deg) * 100 = 50 + 77.07.
        assert_eq!(texture_shift_at(1.0), [117, 102]);
    }

    #[test]
    fn an_update_without_a_rise_bobs_around_the_end_level() {
        install_test_sine_table();
        let mut world = TestWorld {
            frame: 0.5,
            ..TestWorld::default()
        };
        let mut water = WaterEffect {
            amplitude: 8.0,
            time: 0.0,
            rise_to: 100,
            ..WaterEffect::default()
        };
        update_water(&mut world, &mut water, MeshGroupsRef(7), 3);
        // time 0.5: sin(9.9 deg) * 2 + 6 * cos(45 deg) = 0.344 + 4.243.
        assert_eq!((water.time, water.height), (0.5, 105));
        assert_eq!(water.texture_offset, texture_shift_at(0.5));
        assert_eq!((water.rise_time, water.rise_previous), (0.0, 0.0));
        assert_eq!(
            (world.kernels, world.targets),
            (vec!["water"], vec![(7, 3)])
        );
    }

    #[test]
    fn a_rise_moves_the_level_and_stops_at_its_duration() {
        install_test_sine_table();
        let mut world = TestWorld {
            frame: 1.0,
            ..TestWorld::default()
        };
        let mut water = WaterEffect {
            rise_from: -100,
            rise_to: 100,
            rise_duration: 4.0,
            ..WaterEffect::default()
        };
        update_water(&mut world, &mut water, MeshGroupsRef(0), 0);
        assert_eq!((water.rise_previous, water.rise_time), (0.0, 1.0));
        // A quarter of the way from -100 to 100, no bobbing (amplitude 0).
        assert_eq!(water.height, -50);
        update_water(&mut world, &mut water, MeshGroupsRef(0), 0);
        update_water(&mut world, &mut water, MeshGroupsRef(0), 0);
        assert_eq!(
            (water.rise_previous, water.rise_time, water.height),
            (2.0, 3.0, 50)
        );
        // The next frame reaches the duration exactly and the one after overshoots: the time is clamped.
        world.frame = 3.0;
        update_water(&mut world, &mut water, MeshGroupsRef(0), 0);
        assert_eq!(
            (water.rise_previous, water.rise_time, water.height),
            (3.0, 4.0, 100)
        );
        // Done: the rise no longer moves.
        update_water(&mut world, &mut water, MeshGroupsRef(0), 0);
        assert_eq!((water.rise_previous, water.rise_time), (3.0, 4.0));
    }

    #[test]
    fn a_zero_duration_rise_is_over() {
        install_test_sine_table();
        let mut world = TestWorld::default();
        let mut water = WaterEffect {
            rise_from: 7,
            rise_to: 20,
            ..WaterEffect::default()
        };
        update_water(&mut world, &mut water, MeshGroupsRef(0), 0);
        assert_eq!(water.height, 20);
    }
}
